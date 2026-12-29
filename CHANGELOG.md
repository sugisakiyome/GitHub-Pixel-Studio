# Changelog

All notable changes to GitHub Pixel Studio are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project uses [Semantic Versioning](https://semver.org/). Add a dated version section only when that version is actually released.

## [Unreleased]

### Added

- Windows x64 portable executable `GitHub-Pixel-Studio.exe`, distribution ZIP, corresponding source ZIP required by AGPL-3.0-only, and SHA-256 checksums.
- Optional Windows x64 setup package for the current portable app, built with Inno Setup from the same portable payload.
- Release automation: one workspace version source of truth, a consistency check, a changelog, a dry-run packaging workflow, and a publish job that runs only for a real version tag.

### Notes

- The Tauri 2 desktop executable and its native installer are not on this branch. The release workflow keeps a disabled hook for those artifacts so versioning does not need to be redesigned later.
