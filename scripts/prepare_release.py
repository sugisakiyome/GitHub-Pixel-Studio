#!/usr/bin/env python3
"""Move CHANGELOG Unreleased notes into a dated version section. Does not tag or publish."""

from __future__ import annotations

import argparse
import datetime as dt
import re
import sys
from pathlib import Path

from check_version import collect_errors
from release_lib import (
    ReleaseError,
    changelog_unreleased_body,
    changelog_version_body,
    release_tag,
    repo_root_from,
    workspace_version,
)

EMPTY_UNRELEASED = """## [Unreleased]

### Added

### Changed

### Fixed

"""


def prepare_changelog(text: str, version: str, date: str) -> str:
    if changelog_version_body(text, version) is not None:
        raise ReleaseError(
            f"CHANGELOG.md already has a section for {version}. "
            "Refusing to invent or overwrite release notes."
        )
    body = changelog_unreleased_body(text)
    if not body or body in {"### Added", "### Changed", "### Fixed"}:
        raise ReleaseError(
            "CHANGELOG.md [Unreleased] has no notes. Write the release notes before preparing a release."
        )
    updated, count = re.subn(
        r"^## \[Unreleased\]\s*\n.*?(?=^## |\Z)",
        EMPTY_UNRELEASED + f"## [{version}] - {date}\n\n{body}\n\n",
        text,
        count=1,
        flags=re.MULTILINE | re.DOTALL,
    )
    if count != 1:
        raise ReleaseError("Could not rewrite the CHANGELOG.md [Unreleased] section.")
    return updated


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument(
        "--date",
        default=dt.date.today().isoformat(),
        help="Release date stamp in YYYY-MM-DD form.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print the changelog section that would be written.",
    )
    args = parser.parse_args(argv)

    try:
        root = args.root.resolve() if args.root else repo_root_from()
        errors = collect_errors(root, tag=None, require_tag=False)
        if errors:
            raise ReleaseError("Version check failed:\n- " + "\n- ".join(errors))
        version = workspace_version(root)
        changelog_path = root / "CHANGELOG.md"
        original = changelog_path.read_text(encoding="utf-8")
        updated = prepare_changelog(original, version, args.date)
        if args.dry_run:
            print(updated)
            return 0
        changelog_path.write_text(updated, encoding="utf-8")
    except ReleaseError as error:
        print(error, file=sys.stderr)
        return 1

    print(f"Prepared CHANGELOG.md for {version}.")
    print(f"Commit that changelog update, then create annotated tag {release_tag(version)}.")
    print("This script does not create a tag or publish a GitHub Release.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
