# GitHub Pixel Studio

**Make Your GitHub Contributions Art.**

A client-side Rust/WASM pixel editor for GitHub contribution calendars.

The interface includes a language selector for 简体中文, English, 日本語, Français and Русский. English is the default; the selection is saved in browser local storage.

## Editor and generators

The editor supports:

- Pencil, eraser, four-connected fill, color picker, line, rectangle, ellipse and pan.
- Five contribution intensity levels, stroke-level undo/redo, clear, zoom and fit.
- Mouse and touch drawing, two-finger zoom and pan.
- Current or selected calendar year, last 52 weeks and a date-free simulation.
- Transparent layers with selection, visibility, naming, reordering and deletion.
- A synchronized contribution preview, date/level inspection, automatic local saving, and versioned JSON import/export.
- Local PNG, JPEG and WebP import with nearest-neighbor resizing, grayscale conversion, adjustable fit, scale, brightness, contrast and five-level color mapping.
- Nearest-level quantization, Floyd–Steinberg, ordered Bayer 4×4 dithering and configurable binary threshold.
- Original 5×7 bitmap text with uppercase, lowercase, numerals and common symbols, spacing and full-week alignment.
- Eleven original templates covering symbols, flowers, faces, animals, characters and geometric patterns, including repeatable motifs.

Editing and storage run in the browser. The preview displays the designed contribution levels. GitHub integration uses a loopback-only Axum service with a server-side credential. The service can also generate a verified, standalone Git repository bundle from an approved commit plan.

## Run locally

Install stable Rust, the WebAssembly target and Trunk.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd frontend
trunk serve
```

Open the local URL provided by Trunk. Create artwork directly on the grid and use **Export project** to download a portable JSON document.

Use **Image**, **Text** or **Patterns** in the top toolbar to open a generator. Adjust settings and review both the generated layer and the expected combined canvas. **Add as layer** inserts a new editable top layer in one undoable operation. Empty levels can be transparent or explicitly clear the underlying contribution intensity.

Image decoding happens in the browser and is limited to 10 MiB per file, 16,777,216 decoded pixels and 8192 pixels on either axis. Transparent source pixels, padding and unavailable dates are empty. Project JSON stores generated levels and layers rather than the original image file.

To produce a static release bundle, run `trunk build --release` in `frontend`.

## Keyboard shortcuts

| Action | Key |
|---|---|
| Pencil / Eraser / Fill / Picker | P / E / F / I |
| Line / Rectangle / Circle / Pan | L / R / C / H |
| Contribution level | 0–4 |
| Undo / Redo | Ctrl or Cmd + Z / Shift + Z |
| Save locally | Ctrl or Cmd + S |
| Pan temporarily | Space + drag |
| Zoom | Mouse wheel |
| Cancel stroke | Escape |

## Development

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build -p github-pixel-studio --target wasm32-unknown-unknown --release --locked
```

- [Architecture and roadmap](docs/architecture.md)
- [Development progress and verification](docs/progress.md)

## GitHub contribution planning

```sh
gh auth status
cd frontend
trunk build --release
cd ..
cargo run -p pixel-studio-backend -- --use-gh
```

Open http://127.0.0.1:8090 and select GitHub, then Fetch contributions. Alternatively configure GITHUB_TOKEN before starting the backend. Credentials stay server-side; generated plans contain no token. Observed, fixed and relative models are estimates. The planner reports budget violations, missing observations and future dates before Git history generation.

## Publish your artwork

Install Git and start the backend using the instructions above. Select a dated canvas, fetch your contributions, choose a count model, and review the estimated result and daily commit plan. In the repository export section, enter your Git author name and an email associated with your GitHub account (including your account's exact GitHub-provided noreply address, if preferred). Choose your local commit hour, UTC offset, and message. Confirm the details and download the verified bundle. The backend rebuilds the plan using its authenticated snapshot and refuses stale, modified, empty or over-budget plans.

Create a new, empty GitHub repository under your account. Inspect the downloaded history locally and manually push it to the new repository's default branch:

```sh
git clone pixel-studio-artwork.bundle pixel-artwork
cd pixel-artwork
git log --stat
git remote set-url origin https://github.com/YOU/NEW-REPO.git
git push -u origin main
```

The clone contains the planned linear `main` history. GitHub may take time to recognize contributions. The count model estimates the displayed colors, and existing contributions cannot be reduced through additional commits. Account email association, repository eligibility, the default branch and profile contribution settings also affect the native graph. See [GitHub's profile contribution rules](https://docs.github.com/en/account-and-profile/concepts/contributions-on-your-profile). The application never automatically pushes repository history.
