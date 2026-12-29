<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/logo-lockup-dark.svg">
    <img src="assets/logo/logo-lockup-light.svg" width="640" alt="GitHub Pixel Studio — Make Your GitHub Contributions Art.">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/sugisakiyome/GitHub-Pixel-Studio/actions/workflows/ci.yml"><img src="https://github.com/sugisakiyome/GitHub-Pixel-Studio/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/Rust-stable-ce6b37?logo=rust&amp;logoColor=white" alt="Rust stable">
  <img src="https://img.shields.io/badge/WebAssembly-wasm32-654ff0?logo=webassembly&amp;logoColor=white" alt="WebAssembly wasm32">
  <img src="https://img.shields.io/badge/Leptos-0.8-e05238" alt="Leptos 0.8">
  <img src="https://img.shields.io/badge/Axum-0.8-45556c" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/Git-bundle-238636?logo=git&amp;logoColor=white" alt="Git bundle">
  <img src="https://img.shields.io/badge/workspace-0.1.0-3269b3" alt="workspace 0.1.0">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--only-3da639" alt="AGPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/status-active%20development-3da639" alt="Active development">
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="#start">Quick start</a> · <a href="#publish">Publish</a> · <a href="#develop">Contribute</a></p>

**Draw on your GitHub contribution calendar.** Each column is a week and each pixel is a date. Sketch in the browser, compare your design with your own contributions, then export a standalone Git repository for manual publication.

The interface includes a language selector for 简体中文, English, 日本語, Français and Русский. English is the default. The selection is saved in browser local storage.

![Layered PIXEL lettering between two hearts in the editor and live calendar](docs/media/editor.png)

Try the [layered sample project](examples/pixel-hearts.json). Download the raw JSON file, choose **Open** in the editor and toggle the **Hearts** layer.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="assets/features/draw.gif" alt="Draw on dates" width="100%">
      <br><strong>Draw on dates</strong><br>Paint five contribution levels with a pencil, lines, shapes and fill. Inspect each date as you draw.
    </td>
    <td width="50%" valign="top">
      <img src="assets/features/image-import.gif" alt="Convert an image" width="100%">
      <br><strong>Convert an image</strong><br>Fit a PNG, JPEG or WebP to seven rows. Adjust tone, threshold and ordered or Floyd–Steinberg dithering.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="assets/features/text-patterns.gif" alt="Set type and repeat patterns" width="100%">
      <br><strong>Set type and repeat patterns</strong><br>Set 5×7 Latin letters, digits and punctuation. Center a word or repeat one of eleven templates.
    </td>
    <td width="50%" valign="top">
      <img src="assets/features/layers.gif" alt="Edit in layers" width="100%">
      <br><strong>Edit in layers</strong><br>Toggle, rename and reorder layers. Undo a stroke or an entire import in one step.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="assets/features/save-restore.gif" alt="Resume a drawing" width="100%">
      <br><strong>Resume a drawing</strong><br>Return to an autosaved project in the same browser, or move layers between devices with JSON.
    </td>
    <td width="50%" valign="top">
      <img src="assets/features/github-plan.gif" alt="Review the commit plan" width="100%">
      <br><strong>Review the commit plan</strong><br>Compare the current graph, artwork and forecast. Inspect daily additions before export. This demo uses sample data.
    </td>
  </tr>
</table>

<a id="start"></a>

## Quick start

**Windows x64 portable build** · Extract the portable ZIP, double-click `GitHub-Pixel-Studio.exe` and keep the server window open. The editor opens in your browser. You can draw offline. Exporting a Git bundle requires Git 2.28 or newer. [Installation and startup options](docs/installation.md) · [Troubleshooting](docs/troubleshooting.md) · [Release process](docs/releasing.md)

**Docker demo / self-host** · With Docker installed, run `docker compose --profile demo up --build` and open http://127.0.0.1:8090 for a no-login browser demo (draw and export in the browser). For self-host with optional GitHub calendar sync and Git bundle export, copy `.env.example` to `.env`, set `GITHUB_TOKEN`, then `docker compose --profile selfhost up --build` and open http://127.0.0.1:8091. Details: [Docker, self-host, and browser demo](docs/docker.md).

**Tauri 2 desktop app** · The desktop build opens the same editor in its own window. Sign in with GitHub inside the app, then generate, create or choose a repository, and push without leaving the window. GitHub is the only desktop sign-in method. [Desktop build and GitHub login](docs/installation.md#desktop-app)

### Build from source

Install stable Rust with [rustup](https://rustup.rs/) and Git. Run these commands from a terminal.

```sh
git clone https://github.com/sugisakiyome/GitHub-Pixel-Studio.git
cd GitHub-Pixel-Studio
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk serve
```

Open the URL printed by Trunk. Drawing, image processing and project storage run in the browser. Choose a year, the latest 364 days or an undated simulation. A partial week can add a column at either end.

Use **Image**, **Text** or **Patterns**, then **Add as layer**. Image limits are 10 MiB per file, 8192 pixels per side and 16,777,216 pixels total. Project files preserve layers and levels. Original images stay on your device.

<a id="publish"></a>

## From artwork to GitHub

Use **Export project** before changing ports. Browser storage is scoped to the current origin. Stop Trunk and run the following from the repository root with an authenticated [GitHub CLI](https://cli.github.com/).

```sh
gh auth status
cd frontend
trunk build --release --locked
cd ..
cargo run -p pixel-studio-backend --locked -- --use-gh
```

Open [the local studio](http://127.0.0.1:8090) and import your drawing. The loopback service can also read `GITHUB_TOKEN` or `GH_TOKEN` from its environment. Credentials stay in the backend.

1. **Fetch contributions** for a dated canvas in the GitHub panel. Compare actual, target and forecast grids. Choose observed, fixed or relative thresholds.
2. **Review the dates.** The planner adds only positive differences. Defaults allow 100 commits per day and 5,000 total. Hard limits are 1,000 per day and 20,000 total. Refresh snapshots older than 15 minutes.
3. **Confirm local generation.** Enter your Git name, an email linked to your GitHub account, the commit message, local hour and UTC offset in minutes. Review the plan and download the verified bundle. Author information is included in the history.
4. **Publish.** In the desktop app, create or choose a repository, review the `main` branch target, and confirm the push. The portable and browser workflow still downloads a verified bundle for a manual clone and push.

```sh
git clone pixel-studio-artwork.bundle pixel-artwork
cd pixel-artwork
git log --stat
git remote set-url origin https://github.com/YOU/NEW-REPO.git
git push -u origin main
```

Existing contributions remain visible. GitHub determines which commits count and how the calendar is shaded, so the preview is an estimate. Allow time for the profile to refresh. [GitHub contribution rules](https://docs.github.com/en/account-and-profile/concepts/contributions-on-your-profile)

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Pencil / Eraser / Fill / Picker | P / E / F / I |
| Line / Rectangle / Circle / Pan | L / R / C / H |
| Intensity | 0–4 |
| Undo / Redo | Ctrl or Cmd + Z / Ctrl or Cmd + Shift + Z |
| Save locally | Ctrl or Cmd + S |
| Pan / Zoom / Cancel stroke | Space + drag / Wheel / Esc |

<a id="develop"></a>

## Contributing

See the [pull request and testing guidelines](CONTRIBUTING.md) and the [release process](docs/releasing.md). GitHub Pixel Studio is distributed under [AGPL-3.0-only](LICENSE).

The Leptos editor renders SVG in WebAssembly. Rust crates handle artwork, image conversion, calendar planning and native Git generation. Axum serves the release build and reads the signed-in viewer’s calendar.

Include a regression test with behavior changes and screenshots with UI changes. Use sample accounts and local Git bundles in tests. Run the checks below from the repository root after building the release editor. The browser test requires Node 22.4+ and Chrome. Set `CHROME_BIN` to your browser executable if needed.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p pixel-studio-backend --locked browser_export -- --ignored --nocapture
```

[Architecture](docs/architecture.md) · [Test results and progress](docs/progress.md) · [Inspiration: GitGreen](https://github.com/aklo360/gitgreen)
## Project status

**Active development · workspace version 0.1.0 · no tagged GitHub release yet.** The editor, image/text/pattern generators, contribution planner, locally generated Git bundle, Windows portable app and Tauri 2 desktop host are implemented. GitHub Actions is configured; hosted CI runs remain dependent on the repository account billing limit.

## License and contact

Licensed under the **GNU Affero General Public License v3.0 only (AGPL-3.0-only)**. See [LICENSE](LICENSE).

- GitHub: [@sugisakiyome](https://github.com/sugisakiyome)
- X: [@sugisaki_yome](https://x.com/sugisaki_yome)
- Email: _Add a public contact address before publishing._
