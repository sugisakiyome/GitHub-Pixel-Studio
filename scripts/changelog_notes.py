#!/usr/bin/env python3
"""Print release notes from CHANGELOG.md for the workspace version."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from release_lib import (
    ReleaseError,
    changelog_unreleased_body,
    changelog_version_body,
    repo_root_from,
    workspace_version,
)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument(
        "--allow-unreleased",
        action="store_true",
        help="Fall back to the Unreleased section when the version has not been stamped yet.",
    )
    args = parser.parse_args(argv)

    try:
        root = args.root.resolve() if args.root else repo_root_from()
        version = workspace_version(root)
        text = (root / "CHANGELOG.md").read_text(encoding="utf-8")
        body = changelog_version_body(text, version)
        source = f"CHANGELOG.md [{version}]"
        if body is None:
            if not args.allow_unreleased:
                raise ReleaseError(
                    f"CHANGELOG.md has no section for {version}. Run scripts/prepare_release.py first."
                )
            body = changelog_unreleased_body(text)
            source = "CHANGELOG.md [Unreleased]"
        if not body:
            raise ReleaseError(f"{source} is empty.")
    except ReleaseError as error:
        print(error, file=sys.stderr)
        return 1

    print(f"GitHub Pixel Studio {version}")
    print()
    print(body)
    print()
    print("Corresponding source is attached as the source ZIP required by AGPL-3.0-only.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
