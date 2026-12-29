#!/usr/bin/env python3
"""Regression checks for version agreement, changelog handling and artifact names."""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
ROOT = SCRIPTS.parent
sys.path.insert(0, str(SCRIPTS))

from check_release_artifacts import expected_files  # noqa: E402
from check_version import collect_errors  # noqa: E402
from prepare_release import prepare_changelog  # noqa: E402
from release_lib import (  # noqa: E402
    ReleaseError,
    artifact_names,
    parse_release_tag,
    release_tag,
    workspace_version,
)


def run_script(script: str, *args: str) -> subprocess.CompletedProcess[str]:
    env = {key: value for key, value in os.environ.items() if key != "GITHUB_OUTPUT"}
    return subprocess.run(
        [sys.executable, str(SCRIPTS / script), *args],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
        env=env,
    )


class ReleaseScriptTests(unittest.TestCase):
    def test_workspace_version_matches_release_tag_and_artifact_names(self) -> None:
        version = workspace_version(ROOT)
        names = artifact_names(version)
        self.assertEqual(release_tag(version), f"v{version}")
        self.assertEqual(names["portable_zip"], f"GitHub-Pixel-Studio-{version}-windows-x64.zip")
        self.assertEqual(names["source_zip"], f"GitHub-Pixel-Studio-{version}-source.zip")
        self.assertEqual(
            names["portable_setup"],
            f"GitHub-Pixel-Studio-{version}-windows-x64-setup.exe",
        )
        self.assertEqual(parse_release_tag(f"v{version}"), version)

    def test_current_tree_passes_the_version_check(self) -> None:
        self.assertEqual(collect_errors(ROOT, tag=None, require_tag=False), [])
        result = run_script("check_version.py")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(workspace_version(ROOT), result.stdout)

    def test_mismatched_tag_fails(self) -> None:
        version = workspace_version(ROOT)
        errors = collect_errors(ROOT, tag="v9.9.9", require_tag=True)
        self.assertTrue(errors)
        self.assertTrue(any(version in error or "v9.9.9" in error for error in errors))
        result = run_script("check_version.py", "--tag", "v9.9.9", "--require-tag")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("v9.9.9", result.stderr)

    def test_invalid_tag_fails(self) -> None:
        with self.assertRaises(ReleaseError):
            parse_release_tag("0.1.0")
        result = run_script("check_version.py", "--tag", "0.1.0")
        self.assertNotEqual(result.returncode, 0)

    def test_prepare_release_refuses_to_invent_or_duplicate_notes(self) -> None:
        version = workspace_version(ROOT)
        original = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        self.assertNotIn(f"## [{version}]", original)
        prepared = prepare_changelog(original, version, "2026-12-29")
        self.assertIn("## [Unreleased]", prepared)
        self.assertIn(f"## [{version}] - 2026-12-29", prepared)
        with self.assertRaises(ReleaseError):
            prepare_changelog(prepared, version, "2026-12-30")

    def test_prepare_release_dry_run_does_not_edit_the_changelog(self) -> None:
        before = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        result = run_script("prepare_release.py", "--dry-run", "--date", "2026-12-29")
        self.assertEqual(result.returncode, 0, result.stderr)
        after = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        self.assertEqual(before, after)
        self.assertIn("## [Unreleased]", result.stdout)

    def test_bump_dry_run_does_not_edit_cargo_toml(self) -> None:
        before = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        result = run_script("bump_version.py", "9.9.9", "--dry-run")
        self.assertEqual(result.returncode, 0, result.stderr)
        after = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        self.assertEqual(before, after)
        self.assertIn("9.9.9", result.stdout)

    def test_artifact_checker_requires_versioned_names(self) -> None:
        version = workspace_version(ROOT)
        required = expected_files(version, require_installer=True)
        self.assertTrue(all(version in name or name == "GitHub-Pixel-Studio.exe" for name in required))
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            result = run_script(
                "check_release_artifacts.py",
                "--dir",
                str(directory),
                "--require-installer",
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("Missing release artifacts", result.stderr)


if __name__ == "__main__":
    unittest.main()
