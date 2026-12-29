#!/usr/bin/env python3
"""Bump the workspace version and every documented artifact name that must match it."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

from check_version import collect_errors
from release_lib import SEMVER_RE, ReleaseError, repo_root_from, workspace_version


def replace_once(path: Path, pattern: str, replacement: str, flags: int = 0) -> None:
    text = path.read_text(encoding="utf-8")
    updated, count = re.subn(pattern, replacement, text, count=1, flags=flags)
    if count != 1:
        raise ReleaseError(f"Expected one match for {pattern!r} in {path}.")
    path.write_text(updated, encoding="utf-8")


def replace_all(path: Path, old: str, new: str) -> None:
    text = path.read_text(encoding="utf-8")
    if old not in text:
        raise ReleaseError(f"{path} does not contain {old!r}.")
    path.write_text(text.replace(old, new), encoding="utf-8")


def bump_files(root: Path, old: str, new: str) -> None:
    replace_once(
        root / "Cargo.toml",
        r'(?m)^version = "' + re.escape(old) + r'"$',
        f'version = "{new}"',
    )
    replace_all(root / "desktop/tauri.conf.json", f'"version": "{old}"', f'"version": "{new}"')
    replace_all(root / "README.md", f"workspace-{old}", f"workspace-{new}")
    replace_all(root / "README.md", f"workspace {old}", f"workspace {new}")
    replace_all(root / "README.md", f"workspace version {old}", f"workspace version {new}")
    replace_all(root / "README.zh-CN.md", f"workspace-{old}", f"workspace-{new}")
    replace_all(root / "README.zh-CN.md", f"workspace {old}", f"workspace {new}")
    replace_all(root / "README.zh-CN.md", f"workspace 版本 {old}", f"workspace 版本 {new}")
    replace_all(
        root / "docs/installation.md",
        f"GitHub-Pixel-Studio-{old}-",
        f"GitHub-Pixel-Studio-{new}-",
    )
    replace_all(root / "docs/brand-guide.md", f"version `{old}`", f"version `{new}`")
    replace_all(
        root / "docs/releasing.md",
        f"GitHub-Pixel-Studio-{old}-",
        f"GitHub-Pixel-Studio-{new}-",
    )
    replace_all(root / "docs/releasing.md", f"v{old}", f"v{new}")
    replace_all(root / "docs/releasing.md", f"`{old}`", f"`{new}`")


def refresh_lockfile(root: Path) -> None:
    result = subprocess.run(
        ["cargo", "update", "--workspace"],
        cwd=root,
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise ReleaseError(
            "cargo update --workspace failed after the version bump:\n"
            + (result.stderr or result.stdout)
        )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("new_version", help="Next Semantic Version, for example 0.1.1")
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Show the current and next version without editing files.",
    )
    args = parser.parse_args(argv)

    try:
        root = args.root.resolve() if args.root else repo_root_from()
        current = workspace_version(root)
        new_version = args.new_version.strip()
        if not SEMVER_RE.fullmatch(new_version):
            raise ReleaseError(f"{new_version!r} is not a valid Semantic Version.")
        if new_version == current:
            raise ReleaseError(f"Workspace is already version {current}.")
        if args.dry_run:
            print(f"Would bump workspace version from {current} to {new_version}.")
            print("Would update Cargo.toml, Cargo.lock, README badges, installation artifact names and the brand guide.")
            print("CHANGELOG.md stays on Unreleased until prepare_release.py is run for an actual release.")
            return 0
        bump_files(root, current, new_version)
        refresh_lockfile(root)
        errors = collect_errors(root, tag=None, require_tag=False)
        if errors:
            raise ReleaseError("Version bump left the tree inconsistent:\n- " + "\n- ".join(errors))
    except ReleaseError as error:
        print(error, file=sys.stderr)
        return 1

    print(f"Bumped workspace version from {current} to {new_version}.")
    print("Record the user-visible changes under CHANGELOG.md [Unreleased].")
    print("Do not create a git tag until the release commit is ready.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
