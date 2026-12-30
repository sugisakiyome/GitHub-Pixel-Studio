# Changelog

All notable changes to GitHub Pixel Studio are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project uses [Semantic Versioning](https://semver.org/). Add a dated version section only when that version is actually released.

## [Unreleased]

### Added

- Guided desktop onboarding in five languages with step navigation, dismissal and replay.
- Persistent GitHub sign-in with Windows Credential Manager, session renewal and explicit sign-out.
- Contribution planning can fill gaps or add full pixel counts. Changing the plan clears approval.
- Network retries for Git push, including a Windows loopback proxy and verified GitHub API fallback for eligible repositories.

- Tauri 2 desktop editor with GitHub sign-in and explicit confirmation before publishing to an owned repository.
- Docker self-hosting and demo modes with separate API access rules.
- Windows x64 portable executable `GitHub-Pixel-Studio.exe`, distribution ZIP, corresponding source ZIP required by AGPL-3.0-only, and SHA-256 checksums.
- Optional Windows x64 setup package for the current portable app, built with Inno Setup from the same portable payload.
- Release automation: one workspace version source of truth, a consistency check, a changelog, a dry-run packaging workflow, and a publish job that runs only for a real version tag.

### Notes

- The Windows portable installer remains the default release package. Native Tauri installer publishing is disabled pending installer verification.
