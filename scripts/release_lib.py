"""Shared helpers for version checks, bumps and release artifact names."""

from __future__ import annotations

import hashlib
import os
import re
import tomllib
from pathlib import Path

SEMVER_RE = re.compile(
    r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$"
)
TAG_RE = re.compile(r"^v(.+)$")
WORKSPACE_PACKAGES = (
    "contribution-core",
    "git-generator",
    "github-pixel-studio",
    "github-pixel-studio-desktop",
    "image-processing",
    "pixel-core",
    "pixel-studio-backend",
)


class ReleaseError(Exception):
    """A version, changelog or artifact check failed."""


def repo_root_from(start: Path | None = None) -> Path:
    here = (start or Path(__file__)).resolve()
    for candidate in [here, *here.parents]:
        if (candidate / "Cargo.toml").is_file() and (candidate / "scripts").is_dir():
            return candidate
    raise ReleaseError("Could not find the repository root from Cargo.toml.")


def read_toml(path: Path) -> dict:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise ReleaseError(f"Could not parse {path}: {error}") from error


def workspace_version(root: Path) -> str:
    data = read_toml(root / "Cargo.toml")
    try:
        version = data["workspace"]["package"]["version"]
    except KeyError as error:
        raise ReleaseError(
            "Cargo.toml must define [workspace.package] version as the single version source of truth."
        ) from error
    if not isinstance(version, str) or not SEMVER_RE.fullmatch(version):
        raise ReleaseError(
            f"Workspace version {version!r} is not a valid Semantic Version."
        )
    return version


def release_tag(version: str) -> str:
    return f"v{version}"


def artifact_names(version: str) -> dict[str, str]:
    prefix = f"GitHub-Pixel-Studio-{version}"
    return {
        "portable_exe": "GitHub-Pixel-Studio.exe",
        "portable_zip": f"{prefix}-windows-x64.zip",
        "portable_zip_sha256": f"{prefix}-windows-x64.zip.sha256",
        "source_zip": f"{prefix}-source.zip",
        "source_zip_sha256": f"{prefix}-source.zip.sha256",
        "portable_setup": f"{prefix}-windows-x64-setup.exe",
        "portable_setup_sha256": f"{prefix}-windows-x64-setup.exe.sha256",
        "checksums": "SHA256SUMS",
        "tauri_nsis": f"{prefix}-windows-x64-desktop-setup.exe",
        "tauri_msi": f"{prefix}-windows-x64-desktop.msi",
    }


def parse_release_tag(tag: str) -> str:
    match = TAG_RE.fullmatch(tag.strip())
    if not match:
        raise ReleaseError(
            f"Release tag {tag!r} must look like v0.1.0 and match the workspace version."
        )
    version = match.group(1)
    if not SEMVER_RE.fullmatch(version):
        raise ReleaseError(f"Release tag {tag!r} does not contain a valid Semantic Version.")
    return version


def github_ref_tag() -> str | None:
    ref_type = os.environ.get("GITHUB_REF_TYPE", "")
    ref_name = os.environ.get("GITHUB_REF_NAME", "")
    ref = os.environ.get("GITHUB_REF", "")
    if ref_type == "tag" and ref_name:
        return ref_name
    if ref.startswith("refs/tags/"):
        return ref.removeprefix("refs/tags/")
    return None


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def changelog_unreleased_body(text: str) -> str:
    match = re.search(
        r"^## \[Unreleased\]\s*\n(.*?)(?=^## |\Z)",
        text,
        flags=re.MULTILINE | re.DOTALL,
    )
    if not match:
        raise ReleaseError("CHANGELOG.md must contain a ## [Unreleased] section.")
    return match.group(1).strip()


def changelog_version_body(text: str, version: str) -> str | None:
    pattern = rf"^## \[{re.escape(version)}\](?:\s+-\s+\d{{4}}-\d{{2}}-\d{{2}})?\s*\n(.*?)(?=^## |\Z)"
    match = re.search(pattern, text, flags=re.MULTILINE | re.DOTALL)
    if not match:
        return None
    return match.group(1).strip()
