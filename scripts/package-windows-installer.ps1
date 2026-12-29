<#
.SYNOPSIS
Build the Windows x64 setup package for the current portable app.
.DESCRIPTION
This installer wraps the portable payload produced by scripts/package-windows.ps1.
It is not the Tauri desktop installer. Build the portable ZIP first.
#>
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-CheckedCommand {
    param([string]$Program, [string[]]$Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Program failed with exit code $LASTEXITCODE."
    }
}

function Find-InnoCompiler {
    $candidates = @(
        (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) {
            return $candidate
        }
    }
    $fromPath = Get-Command iscc -ErrorAction SilentlyContinue
    if ($fromPath) {
        return $fromPath.Source
    }
    throw 'Inno Setup 6 (ISCC.exe) is required to build the portable setup package. Install Inno Setup 6 and retry.'
}

function Find-Python {
    foreach ($name in @('python', 'python3', 'py')) {
        $command = Get-Command $name -ErrorAction SilentlyContinue
        if ($command) {
            return $command.Source
        }
    }
    throw 'Python 3 is required to read the workspace version and write checksums.'
}

function Write-ArchiveChecksum {
    param([string]$Path)
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
    $filename = Split-Path -Leaf $Path
    Set-Content -LiteralPath "$Path.sha256" -Encoding ASCII -Value "$hash  $filename"
}

if ($env:OS -ne 'Windows_NT') {
    throw 'Run this installer packaging script on Windows.'
}

$repoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$python = Find-Python
$portableDirectory = Join-Path $repoRoot 'target/portable'
$payloadDirectory = Join-Path $repoRoot 'target/portable-installer-payload'
$version = (Invoke-CheckedCommand $python @((Join-Path $repoRoot 'scripts/check_version.py'), '--print-version')).Trim()
$zipName = "GitHub-Pixel-Studio-$version-windows-x64.zip"
$setupName = "GitHub-Pixel-Studio-$version-windows-x64-setup.exe"
$zipPath = Join-Path $portableDirectory $zipName

if (-not (Test-Path -LiteralPath $zipPath -PathType Leaf)) {
    throw "Build the portable package first. Expected $zipPath."
}

if (Test-Path -LiteralPath $payloadDirectory) {
    Remove-Item -LiteralPath $payloadDirectory -Recurse -Force
}
New-Item -ItemType Directory -Path $payloadDirectory | Out-Null
Expand-Archive -LiteralPath $zipPath -DestinationPath $payloadDirectory -Force

$exe = Join-Path $payloadDirectory 'GitHub-Pixel-Studio.exe'
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw 'The portable ZIP does not contain GitHub-Pixel-Studio.exe at its root.'
}

$compiler = Find-InnoCompiler
$iss = Join-Path $repoRoot 'packaging/windows/GitHub-Pixel-Studio.iss'
$versionInfo = if ($version -match '^\d+\.\d+\.\d+$') { "$version.0" } else { '0.0.0.0' }
Invoke-CheckedCommand $compiler @(
    "/DMyAppVersion=$version",
    "/DMyAppVersionInfo=$versionInfo",
    "/DSourceDir=$payloadDirectory",
    "/DOutputDir=$portableDirectory",
    $iss
)

$setupPath = Join-Path $portableDirectory $setupName
if (-not (Test-Path -LiteralPath $setupPath -PathType Leaf)) {
    throw "Inno Setup did not produce $setupName."
}
Write-ArchiveChecksum -Path $setupPath
Remove-Item -LiteralPath $payloadDirectory -Recurse -Force
Write-Host "Portable setup package: $setupPath"
