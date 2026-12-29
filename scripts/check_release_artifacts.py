#!/usr/bin/env python3
"""Verify packaged artifact names and SHA-256 files against the workspace version."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from release_lib import (
    ReleaseError,
    artifact_names,
    repo_root_from,
    sha256_file,
    workspace_version,
)


def expected_files(version: str, require_installer: bool) -> list[str]:
    names = artifact_names(version)
    files = [
        names["portable_exe"],
        names["portable_zip"],
        names["portable_zip_sha256"],
        names["source_zip"],
        names["source_zip_sha256"],
    ]
    if require_installer:
        files.extend([names["portable_setup"], names["portable_setup_sha256"]])
    return files


def read_checksum_line(path: Path) -> tuple[str, str]:
    line = path.read_text(encoding="ascii").strip()
    parts = line.split()
    if len(parts) != 2:
        raise ReleaseError(f"{path} must contain '<sha256>  <filename>'.")
    return parts[0].lower(), parts[1]


def verify_checksum(directory: Path, filename: str) -> None:
    archive = directory / filename
    checksum_path = directory / f"{filename}.sha256"
    expected_hash, recorded_name = read_checksum_line(checksum_path)
    if recorded_name != filename:
        raise ReleaseError(
            f"{checksum_path} names {recorded_name}, expected {filename}."
        )
    actual = sha256_file(archive)
    if actual != expected_hash:
        raise ReleaseError(f"SHA-256 mismatch for {filename}.")


def write_sha256sums(directory: Path, filenames: list[str]) -> Path:
    lines = []
    for filename in filenames:
        path = directory / filename
        if path.suffix == ".sha256" or filename == "SHA256SUMS":
            continue
        if path.is_file():
            lines.append(f"{sha256_file(path)}  {filename}")
    output = directory / "SHA256SUMS"
    output.write_text("\n".join(lines) + "\n", encoding="ascii")
    return output


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument("--dir", type=Path, default=None)
    parser.add_argument(
        "--require-installer",
        action="store_true",
        help="Also require the portable Inno Setup installer and its checksum.",
    )
    parser.add_argument(
        "--write-sha256sums",
        action="store_true",
        help="Write target/portable/SHA256SUMS after the checks pass.",
    )
    args = parser.parse_args(argv)

    try:
        root = args.root.resolve() if args.root else repo_root_from()
        version = workspace_version(root)
        directory = (args.dir or (root / "target/portable")).resolve()
        if not directory.is_dir():
            raise ReleaseError(f"Artifact directory {directory} does not exist.")
        missing = [
            name
            for name in expected_files(version, args.require_installer)
            if not (directory / name).is_file()
        ]
        if missing:
            raise ReleaseError(
                "Missing release artifacts for version "
                + version
                + ": "
                + ", ".join(missing)
            )
        names = artifact_names(version)
        verify_checksum(directory, names["portable_zip"])
        verify_checksum(directory, names["source_zip"])
        if args.require_installer:
            verify_checksum(directory, names["portable_setup"])
        unexpected = sorted(
            path.name
            for path in directory.iterdir()
            if path.is_file()
            and path.name.startswith("GitHub-Pixel-Studio-")
            and version not in path.name
        )
        if unexpected:
            raise ReleaseError(
                "Found artifacts whose names do not contain workspace version "
                + version
                + ": "
                + ", ".join(unexpected)
            )
        if args.write_sha256sums:
            hashed = [
                names["portable_exe"],
                names["portable_zip"],
                names["source_zip"],
            ]
            if args.require_installer:
                hashed.append(names["portable_setup"])
            write_sha256sums(directory, hashed)
    except ReleaseError as error:
        print(error, file=sys.stderr)
        return 1

    print(f"Release artifacts in {directory} match workspace version {version}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
