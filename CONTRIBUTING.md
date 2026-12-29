# Contributing to GitHub Pixel Studio

Start with the [source setup](docs/installation.md) and [architecture](docs/architecture.md). Keep drawing and calendar algorithms independent of Leptos and the local HTTP service.

## Commits and pull requests

Use a short, imperative title in the form `type(scope): action and outcome`. Choose a scope such as `editor`, `calendar`, `git`, `windows` or `docs`. For example, `fix(calendar): preserve leap-day pixels when changing ranges` tells reviewers which behavior to check.

Explain the problem, the user-facing change and any new requirements in the body. Keep unrelated work in separate pull requests. For a bug fix, include a reproduction and regression check. For UI changes, attach screenshots or recordings with sample data and check each supported language. Explain how existing projects and saved preferences behave after an upgrade.

## Validation

Run the following from the repository root with stable Rust.

```sh
python scripts/check_version.py
python scripts/test_release_scripts.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The workspace version in `[workspace.package]` is the single source of truth for the app, artifact names and release tags. Bump it with `python scripts/bump_version.py <version>` and follow the [release process](docs/releasing.md).

After building the editor in `frontend` with `trunk build --release --locked`, run the [browser export test](docs/progress.md#repeatable-browser-checks). For packaging changes, run these additional checks.

```sh
cargo test -p pixel-studio-backend --features portable --locked
cargo clippy -p pixel-studio-backend --features portable --all-targets --locked -- -D warnings
cargo test -p pixel-studio-backend --features desktop --locked
cargo clippy -p github-pixel-studio-desktop --all-targets --locked -- -D warnings
```

List actual results in the pull request. Identify the operating systems and browser versions tested, and flag any outstanding checks. Use disposable local clones for Git tests and keep account tokens, email addresses and private calendar data out of fixtures and screenshots.
