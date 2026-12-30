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
  <img src="https://img.shields.io/badge/Tauri-2-24C8D8?logo=tauri&amp;logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Leptos-0.8-e05238" alt="Leptos 0.8">
  <img src="https://img.shields.io/badge/Axum-0.8-45556c" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/Git-bundle-238636?logo=git&amp;logoColor=white" alt="Git bundle">
  <img src="https://img.shields.io/badge/workspace-0.1.0-3269b3" alt="workspace 0.1.0">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--only-3da639" alt="AGPL-3.0-only"></a>
  <img src="https://img.shields.io/badge/status-active%20development-3da639" alt="Active development">
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="#start">Quick start</a> · <a href="#publish">Publish</a> · <a href="#develop">Contribute</a></p>

**Draw on your GitHub contribution calendar.** Each column is a week and each pixel is a date. Sketch a scene, import an image or set a line of 5×7 text. On desktop, compare the result with your real contributions and review every proposed commit before you decide to push.

Draw offline without an account. Switch between English, 简体中文, 日本語, Français and Русский.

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

**Preparing the first release.** Build from source or run the Docker demo from the repository root. Check [GitHub Releases](https://github.com/sugisakiyome/GitHub-Pixel-Studio/releases) for published packages.

| Edition | Best for | Publishing |
| --- | --- | --- |
| [Tauri 2 desktop](docs/installation.md#desktop-app) | Drawing, signing in and publishing in one window | Generate locally, then confirm a push to your own repository |
| [Windows x64 portable](docs/installation.md#windows-portable-app-x64) | Launching the browser editor from `GitHub-Pixel-Studio.exe` | Connect GitHub, export a Git bundle and push manually |
| [Docker demo](docs/docker.md#browser-demo) | Trying the editor without signing in | Save a project locally with GitHub disconnected by default |
| [Docker self-host](docs/docker.md#self-host) | Reading one account’s calendar in a trusted environment | Configure server credentials to export Git bundles |

### Run on desktop

Install [stable Rust](https://rustup.rs/), Git 2.28 or newer and the [Tauri build prerequisites](https://v2.tauri.app/start/prerequisites/). Windows requires WebView2 and Linux requires WebKitGTK 4.1.

```sh
git clone https://github.com/sugisakiyome/GitHub-Pixel-Studio.git
cd GitHub-Pixel-Studio
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
cd frontend
trunk build --release --locked
cd ..
cargo run -p github-pixel-studio-desktop --release --locked --features embed
```

### Try the browser editor

```sh
docker compose --profile demo up --build
```

Open the [local demo](http://127.0.0.1:8090). If you have Rust and Trunk installed, you can also run `trunk serve` in `frontend` and open the printed URL. Export your layered project as JSON before changing apps, browsers or ports. Original images are processed locally.

<a id="publish"></a>

## From artwork to GitHub

### First desktop publication

1. **Sign in.** In the GitHub panel, choose **Sign in with GitHub**. Enter only the code shown by your own editor on [GitHub’s device page](https://github.com/login/device). Check the name **Pixel Studio for GitHub** and requested permissions before authorizing. The Windows build saves the session in Credential Manager. Reopen the guide with **Getting started**.
2. **Load your calendar.** Choose a year or the latest 52 weeks, draw your design and select **Fetch contributions**. Compare your actual graph, target and forecast. Switch from simulation to a dated canvas before planning.
3. **Choose a contribution mode.** Suppose a day has 3 contributions and your pixel represents 6 under the selected model. **Match target (fill gaps)** adds 3 for a projected total of 6. **Add to existing** adds 6 for a projected total of 9. Both preserve existing contributions and leave blank pixels alone.
4. **Review and generate.** Check dates and totals. Enter your Git name, linked email, message, time and UTC offset. Confirm to generate and verify history locally. The commits include your author details. Default limits are 100 per day and 5,000 total. Hard limits are 1,000 per day and 20,000 total. Refresh snapshots older than 15 minutes and review again.
5. **Confirm the push.** Create a repository or choose an empty one you own. Check the visibility, repository URL and `main` branch before confirming. Studio never force-pushes.

If the connection fails, Studio retries Git using the configured Windows loopback HTTP proxy where available. If Git still cannot connect, Studio checks the remote through the GitHub API and continues where possible. The first push to an empty repository requires Git connectivity. If creation succeeded but the push failed, retry with that existing repository. [Troubleshoot publishing](docs/troubleshooting.md#desktop-push-is-refused)

### Publish manually from portable or browser builds

After building the frontend, run the local backend from the repository root with an authenticated [GitHub CLI](https://cli.github.com/). The portable executable also accepts `--use-gh`. For self-hosting, see the [Docker guide](docs/docker.md).

```sh
gh auth status
cargo run -p pixel-studio-backend --locked -- --use-gh
```

Import the drawing in the [local editor](http://127.0.0.1:8090), fetch contributions, review the plan and confirm the bundle download. In the download directory, substitute your own empty repository URL below.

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

**Preparing for release · workspace version 0.1.0** · [Changelog](CHANGELOG.md) · [Release process](docs/releasing.md) · [Troubleshooting](docs/troubleshooting.md)

## License and contact

Licensed under the **GNU Affero General Public License v3.0 only (AGPL-3.0-only)**. See [LICENSE](LICENSE).

- GitHub: [@sugisakiyome](https://github.com/sugisakiyome)
- X: [@sugisaki_yome](https://x.com/sugisaki_yome)
