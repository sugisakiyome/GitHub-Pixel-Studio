#!/usr/bin/env python3
"""Fail when the workspace version, docs, changelog, tag or artifacts disagree."""

from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

from release_lib import (
    WORKSPACE_PACKAGES,
    ReleaseError,
    artifact_names,
    changelog_unreleased_body,
    github_ref_tag,
    parse_release_tag,
    read_toml,
    release_tag,
    repo_root_from,
    workspace_version,
)


def collect_errors(root: Path, tag: str | None, require_tag: bool) -> list[str]:
    errors: list[str] = []
    version = workspace_version(root)
    expected_tag = release_tag(version)
    names = artifact_names(version)

    cargo = read_toml(root / "Cargo.toml")
    members = cargo.get("workspace", {}).get("members", [])
    if not members:
        errors.append("Cargo.toml workspace.members is empty.")

    tauri_config = json.loads((root / "desktop/tauri.conf.json").read_text(encoding="utf-8"))
    if tauri_config.get("version") != version:
        errors.append(f"desktop/tauri.conf.json must use workspace version {version}.")

    found_packages: set[str] = set()
    for member in members:
        manifest_path = root / member / "Cargo.toml"
        if not manifest_path.is_file():
            errors.append(f"Missing workspace member manifest: {manifest_path}")
            continue
        package = read_toml(manifest_path).get("package", {})
        name = package.get("name")
        found_packages.add(name)
        member_version = package.get("version")
        if member_version != {"workspace": True} and member_version != version:
            errors.append(
                f"{manifest_path} must inherit workspace version {version} "
                f"or set the same version explicitly; found {member_version!r}."
            )

    missing = [name for name in WORKSPACE_PACKAGES if name not in found_packages]
    if missing:
        errors.append("Workspace is missing expected packages: " + ", ".join(missing))

    lock = read_toml(root / "Cargo.lock")
    locked = {
        package["name"]: package["version"]
        for package in lock.get("package", [])
        if package.get("name") in WORKSPACE_PACKAGES
    }
    for name in WORKSPACE_PACKAGES:
        locked_version = locked.get(name)
        if locked_version != version:
            errors.append(
                f"Cargo.lock package {name} is {locked_version!r}; expected {version}."
            )

    badge = f"workspace-{version}"
    for readme in ("README.md", "README.zh-CN.md"):
        text = (root / readme).read_text(encoding="utf-8")
        if badge not in text:
            errors.append(f"{readme} badge must include {badge}.")
        if f'alt="workspace {version}"' not in text:
            errors.append(f"{readme} badge alt text must include workspace {version}.")
        if f"workspace version {version}" not in text and f"workspace 版本 {version}" not in text:
            errors.append(f"{readme} status text must mention workspace version {version}.")

    installation = (root / "docs/installation.md").read_text(encoding="utf-8")
    zip_name = names["portable_zip"]
    if zip_name not in installation:
        errors.append(f"docs/installation.md must mention {zip_name}.")
    setup_name = names["portable_setup"]
    if setup_name not in installation:
        errors.append(f"docs/installation.md must mention {setup_name}.")

    releasing = (root / "docs/releasing.md").read_text(encoding="utf-8")
    for required_name in (zip_name, names["source_zip"], setup_name, release_tag(version)):
        if required_name not in releasing:
            errors.append(f"docs/releasing.md must mention {required_name}.")

    brand = (root / "docs/brand-guide.md").read_text(encoding="utf-8")
    if f"version `{version}`" not in brand:
        errors.append(f"docs/brand-guide.md must mention version `{version}`.")

    changelog_path = root / "CHANGELOG.md"
    if not changelog_path.is_file():
        errors.append("CHANGELOG.md is missing.")
    else:
        changelog = changelog_path.read_text(encoding="utf-8")
        try:
            changelog_unreleased_body(changelog)
        except ReleaseError as error:
            errors.append(str(error))
        if f"## [{version}]" in changelog and "no tagged GitHub Release" in changelog.lower():
            errors.append(
                "CHANGELOG.md must not describe an unpublished workspace version as a released section "
                "while also claiming that no tag exists. Keep notes under Unreleased until a real release."
            )

    backend = (root / "backend/src/lib.rs").read_text(encoding="utf-8")
    if 'user_agent("GitHub-Pixel-Studio/' in backend:
        errors.append(
            "backend/src/lib.rs still hard-codes the HTTP user-agent version. "
            "Use env!(\"CARGO_PKG_VERSION\")."
        )
    if 'concat!("GitHub-Pixel-Studio/", env!("CARGO_PKG_VERSION"))' not in backend:
        errors.append(
            "backend/src/lib.rs must build the HTTP user-agent from CARGO_PKG_VERSION."
        )

    packaging = (root / "scripts/package-windows.ps1").read_text(encoding="utf-8")
    if "GitHub-Pixel-Studio-$version" not in packaging:
        errors.append("scripts/package-windows.ps1 must name artifacts from the Cargo version.")
    if "check_version.py" not in packaging:
        errors.append("scripts/package-windows.ps1 must run scripts/check_version.py.")

    resolved_tag = tag or github_ref_tag()
    if require_tag and not resolved_tag:
        errors.append(f"A release tag is required and must be {expected_tag}.")
    if resolved_tag:
        try:
            tag_version = parse_release_tag(resolved_tag)
        except ReleaseError as error:
            errors.append(str(error))
        else:
            if tag_version != version:
                errors.append(
                    f"Release tag {resolved_tag} does not match workspace version {version} "
                    f"(expected tag {expected_tag})."
                )
            if resolved_tag != expected_tag:
                errors.append(
                    f"Release tag {resolved_tag} must be exactly {expected_tag}."
                )

    return errors


def write_github_output(version: str) -> None:
    output = os.environ.get("GITHUB_OUTPUT")
    if not output:
        return
    names = artifact_names(version)
    with open(output, "a", encoding="utf-8") as handle:
        handle.write(f"version={version}\n")
        handle.write(f"tag={release_tag(version)}\n")
        handle.write(f"portable_zip={names['portable_zip']}\n")
        handle.write(f"source_zip={names['source_zip']}\n")
        handle.write(f"portable_setup={names['portable_setup']}\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=None)
    parser.add_argument("--tag", default=None, help="Release tag to compare, for example v0.1.0")
    parser.add_argument(
        "--require-tag",
        action="store_true",
        help="Fail unless --tag or a GitHub tag ref is present and matches the workspace version.",
    )
    parser.add_argument(
        "--print-version",
        action="store_true",
        help="Print the workspace version after a successful check.",
    )
    parser.add_argument(
        "--github-output",
        action="store_true",
        help="Write version, tag and artifact names to GITHUB_OUTPUT.",
    )
    args = parser.parse_args(argv)

    try:
        root = args.root.resolve() if args.root else repo_root_from()
        errors = collect_errors(root, args.tag, args.require_tag)
        version = workspace_version(root)
    except ReleaseError as error:
        print(error, file=sys.stderr)
        return 1

    if errors:
        print("Version check failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1

    if args.github_output:
        write_github_output(version)
    if args.print_version:
        print(version)
    else:
        print(
            f"Version check passed: workspace {version}, release tag {release_tag(version)}, "
            f"portable archive {artifact_names(version)['portable_zip']}."
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
