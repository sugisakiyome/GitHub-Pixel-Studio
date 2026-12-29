<#
.SYNOPSIS
Build the Windows x64 portable distribution and its corresponding source archive.
.PARAMETER SkipFrontend
Reuse frontend/dist after you have built it from the current checked-out commit.
#>
[CmdletBinding()]
param(
    [switch]$SkipFrontend
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-CheckedCommand {
    param([string]$Program, [string[]]$Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Program failed with exit code $LASTEXITCODE."
    }
}

function Assert-CleanCommit {
    param([string]$ExpectedCommit)
    $commit = (Invoke-CheckedCommand git @('rev-parse', 'HEAD')).Trim()
    if ($ExpectedCommit -and $commit -ne $ExpectedCommit) {
        throw 'HEAD changed during packaging. Build again from a single committed revision.'
    }
    $changes = @(Invoke-CheckedCommand git @('status', '--porcelain', '--untracked-files=all'))
    if ($changes.Count -ne 0) {
        throw 'Commit all source changes before packaging so the corresponding source ZIP matches the executable.'
    }
    return $commit
}

function Assert-WindowsX64Executable {
    param([string]$Path)
    $file = [System.IO.File]::OpenRead($Path)
    $reader = New-Object System.IO.BinaryReader($file)
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw 'The executable has no DOS header.' }
        $file.Position = 0x3C
        $file.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x00004550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw 'The backend executable is not a Windows x64 PE file.'
        }
    }
    finally {
        $reader.Dispose()
    }
}

function Write-ArchiveChecksum {
    param([string]$Path)
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    $filename = Split-Path -Leaf $Path
    Set-Content -LiteralPath "$Path.sha256" -Encoding ASCII -Value "$hash  $filename"
}

function Find-Python {
    foreach ($name in @('python', 'python3', 'py')) {
        $command = Get-Command $name -ErrorAction SilentlyContinue
        if ($command) {
            return $command.Source
        }
    }
    throw 'Python 3 is required to run scripts/check_version.py before packaging.'
}

if ($env:OS -ne 'Windows_NT') {
    throw 'Run this packaging script on Windows with a Windows x64 Rust toolchain.'
}

$repoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$portableDirectory = Join-Path $repoRoot 'target/portable'
$stage = $null

Push-Location -LiteralPath $repoRoot
try {
    $commit = Assert-CleanCommit
    $python = Find-Python
    $checkedVersion = (Invoke-CheckedCommand $python @((Join-Path $repoRoot 'scripts/check_version.py'), '--print-version')).Trim()
    $metadata = Invoke-CheckedCommand cargo @('metadata', '--locked', '--no-deps', '--format-version', '1') | ConvertFrom-Json
    $backend = @($metadata.packages | Where-Object { $_.name -eq 'pixel-studio-backend' })
    if ($backend.Count -ne 1) { throw 'Expected one pixel-studio-backend Cargo package.' }
    $version = $backend[0].version
    if ($version -ne $checkedVersion) {
        throw "Cargo metadata version $version does not match the workspace version check ($checkedVersion)."
    }
    $name = "GitHub-Pixel-Studio-$version"

    if (-not $SkipFrontend) {
        Push-Location -LiteralPath (Join-Path $repoRoot 'frontend')
        try {
            Invoke-CheckedCommand trunk @('build', '--release', '--locked', '--skip-version-check')
        }
        finally {
            Pop-Location
        }
    }
    else {
        Write-Host "Using existing frontend/dist. It must have been built from commit $commit."
    }

    $dist = Join-Path $repoRoot 'frontend/dist'
    if (-not (Test-Path -LiteralPath (Join-Path $dist 'index.html') -PathType Leaf) -or
        @(Get-ChildItem -LiteralPath $dist -Filter '*.wasm' -File).Count -eq 0 -or
        @(Get-ChildItem -LiteralPath $dist -Filter '*.js' -File).Count -eq 0) {
        throw 'The frontend distribution is incomplete. Build the frontend before packaging.'
    }

    Invoke-CheckedCommand cargo @('build', '--release', '--locked', '-p', 'pixel-studio-backend', '--features', 'portable')
    $exe = Join-Path $metadata.target_directory 'release/pixel-studio-backend.exe'
    Assert-WindowsX64Executable -Path $exe
    $null = Assert-CleanCommit -ExpectedCommit $commit

    New-Item -ItemType Directory -Force -Path $portableDirectory | Out-Null
    $portableDirectory = (Resolve-Path -LiteralPath $portableDirectory).Path
    $stage = Join-Path $portableDirectory ('.staging-' + [Guid]::NewGuid().ToString('N'))
    $payload = Join-Path $stage 'payload'
    New-Item -ItemType Directory -Path $payload | Out-Null

    Copy-Item -LiteralPath $exe -Destination (Join-Path $payload 'GitHub-Pixel-Studio.exe')
    $includedFiles = @(
        'LICENSE',
        'README.md',
        'README.zh-CN.md',
        'CONTRIBUTING.md',
        'CHANGELOG.md',
        'docs/installation.md',
        'docs/troubleshooting.md',
        'docs/architecture.md',
        'docs/brand-guide.md',
        'docs/progress.md',
        'docs/releasing.md',
        'docs/docker.md',
        'examples/pixel-hearts.json'
    )
    foreach ($relativePath in $includedFiles) {
        $destination = Join-Path $payload $relativePath
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $destination) | Out-Null
        Copy-Item -LiteralPath (Join-Path $repoRoot $relativePath) -Destination $destination
    }
    Copy-Item -LiteralPath (Join-Path $repoRoot 'docs/media') -Destination (Join-Path $payload 'docs/media') -Recurse
    Copy-Item -LiteralPath (Join-Path $repoRoot 'assets') -Destination (Join-Path $payload 'assets') -Recurse

    $sourceName = "$name-source.zip"
    $binaryName = "$name-windows-x64.zip"
    Set-Content -LiteralPath (Join-Path $payload 'BUILD-INFO.txt') -Encoding ASCII -Value @(
        'GitHub Pixel Studio',
        "Version: $version",
        "Source commit: $commit",
        "Corresponding source archive: $sourceName",
        "Source repository: https://github.com/sugisakiyome/GitHub-Pixel-Studio/tree/$commit",
        'License: AGPL-3.0-only'
    )

    $sourceZip = Join-Path $stage $sourceName
    Invoke-CheckedCommand git @('archive', '--format=zip', "--prefix=$name/", "--output=$sourceZip", $commit)
    $binaryZip = Join-Path $stage $binaryName
    $archiveItems = @(Get-ChildItem -LiteralPath $payload | ForEach-Object { $_.FullName })
    Compress-Archive -LiteralPath $archiveItems -DestinationPath $binaryZip -CompressionLevel Optimal
    Write-ArchiveChecksum -Path $sourceZip
    Write-ArchiveChecksum -Path $binaryZip
    $null = Assert-CleanCommit -ExpectedCommit $commit

    Copy-Item -LiteralPath (Join-Path $payload 'GitHub-Pixel-Studio.exe') -Destination (Join-Path $portableDirectory 'GitHub-Pixel-Studio.exe') -Force
    foreach ($artifact in @($sourceZip, "$sourceZip.sha256", $binaryZip, "$binaryZip.sha256")) {
        Move-Item -LiteralPath $artifact -Destination (Join-Path $portableDirectory (Split-Path -Leaf $artifact)) -Force
    }
    Write-Host "Portable executable, distribution ZIP, source ZIP and checksums: $portableDirectory"
}
finally {
    if ($stage -and (Test-Path -LiteralPath $stage -PathType Container)) {
        $resolvedStage = (Resolve-Path -LiteralPath $stage).Path
        $expectedPrefix = $portableDirectory + [System.IO.Path]::DirectorySeparatorChar + '.staging-'
        if ($resolvedStage.StartsWith($expectedPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
            Remove-Item -LiteralPath $resolvedStage -Recurse -Force
        }
    }
    Pop-Location
}
