# Development progress

## Phase 0 — complete

Reviewed GitGreen 0.5.1 at e058390, researched GitHub's contribution rules, and approved the independent Rust/WASM architecture.

## Phase 1 — editor complete

| Milestone | Status |
|---|---|
| 1.1 workspace, frontend and core crates | Implemented |
| 1.2 validated PixelArt and Sunday-first calendar | Implemented |
| 1.3 drawing operations and transactions | Implemented |
| 1.4 professional dark editor and layer panel | Implemented |
| 1.5 live contribution preview and range switching | Implemented |
| 1.6 local storage and versioned project JSON | Implemented |
| 1.7 native, WASM and browser verification | Passed locally |

The three crates are implemented. The browser builds an SVG calendar from the same composited PixelArt used by the preview. Invalid calendar cells have an independent date mask. A drag is one transaction; changing layers or ranges can be undone. The core does not depend on the browser, GitHub or Git.

Project files use schemaVersion 1 and include range, size, all layers with transparent cells, and active layer. The browser validates sizes, level values, layer counts, the date mask, and the version before replacing artwork. Local storage saves committed changes, and failed saves retain current memory state.

The recent 52-week range contains 364 inclusive dates and can occupy 53 displayed weeks. Year 2028 demonstrates a 54-column leap-year calendar. The integer ellipse implementation evaluates the implicit ellipse equation in both axes, avoiding floating-point differences in the browser.

### Verification

Native: 13 behavior tests across pixel-core, contribution-core and frontend session; cargo fmt, Clippy with warnings denied, and a locked optimized wasm32-unknown-unknown build. Trunk 0.22.3 passed the frozen offline release build, and its release server loaded the generated WASM in Chromium. The release uses Cargo's optimization and skips the separate wasm-opt download in Phase 1.

Browser: actual compiled WASM was served over localhost with wasm-bindgen-cli 0.2.131 and tested in isolated Chromium at 1440 × 900. Three consecutive editing regression passes and a separate file round-trip pass succeeded. The complete suite then passed again against Trunk's release server, including:

- Mouse pencil interpolation, eraser, fill boundaries, picker, diagonal line, rectangle and ellipse.
- Stroke undo/redo, clear/undo, layer creation, visibility, compositing, rename, reordering, deletion and undo.
- 2028 leap-year date mask, last 52 weeks, simulation, invalid cells, zoom, pan, touch stroke and pinch cancellation/zoom.
- Reload persistence, invalid JSON rejection, layered JSON import, pixel-by-pixel preview equality, actual downloaded JSON contents and reimport.
- Mobile viewport at 390 × 844 preserving all cells without document-level horizontal overflow.

The repeated browser tests exposed a delayed lostpointercapture event between adjacent mouse strokes. The editor now relies on the normal implicit release, ignores stale pressed-pointer capture-loss events, and cancels unfinished gestures when release occurs outside the SVG.

GitHub Actions runs for the initial workspace and complete editor commits (5770de1, 4c2bc84) were prevented from starting by the account billing/spending-limit setting. The GitHub check annotations confirmed that no workflow steps ran. Local checks passed independently.

## Phase 2 — image, text and pattern generators complete

| Milestone | Status |
|---|---|
| 2.1 bounded PNG/JPEG/WebP decoder | Implemented |
| 2.2 resize, grayscale, tone adjustment, quantization and dithering | Implemented |
| 2.3 original 5×7 bitmap font and text layout | Implemented |
| 2.4 eleven original templates with repetition and spacing | Implemented |
| 2.5 generator dialog, live composite and atomic layer insertion | Implemented |
| 2.6 native, WASM, Trunk and Chromium verification | Passed locally |

The new image-processing crate depends on pixel-core and enables only PNG, JPEG and WebP in the image decoder. The file is decoded once in WASM, including available image orientation metadata, then resampled with nearest-neighbor coordinates at the current calendar dimensions. Fit offers contain, cover and stretch, plus an independently adjustable scale. Rec. 709-weighted grayscale, tone controls and polarity precede nearest-level quantization, Floyd–Steinberg error diffusion, ordered Bayer 4×4 or binary threshold. Each quantized intensity bin maps to a selectable contribution level. Padding, transparent pixels and unavailable dates do not receive active levels or diffusible error.

Input is limited to 10 MiB, 16,777,216 decoded pixels, 8192 pixels on either axis and a best-effort decoder allocation budget. The browser retains the source only for adjusting the current import; project JSON remains schema version 1 and stores the composited design's individual layers without image files.

The pure pixel-core generator module owns 5×7 glyphs (including distinct lowercase, digits and punctuation), centering, spacing and original sprites. Text and sprite placement uses consecutive full weeks, reserving partial weeks. Checkerboard and wave use the date mask directly. The frontend generator dialog previews both the new layer and the resulting artwork, with transparent or opaque empty levels. Applying inserts one top layer as one history entry and saves it locally.

### Verification

- 27 workspace unit tests passed, including all three encoded image formats, bounds and malformed input, nearest-neighbor fit and scale, transparency, tone controls, deterministic dithering, masked diffusion, font coverage, template output, generated layer semantics and atomic undo.
- Rustfmt, Clippy with warnings denied, locked WASM Release and frozen offline Trunk Release passed. The uncompressed generated WASM is approximately 3.77 MB with the image codecs included.
- 74 Phase 2 browser assertions passed against actual Trunk Release resources, including PNG/JPEG/WebP file import, all quantization modes and controls, custom level mapping, text spacing/alignment and rejection, template selection/repetition, layer application, full preview equality, generated-project export/reimport, local storage, 54-column leap-year masks, file-size rejection, a 4096×4096 PNG decode, Escape cancellation and mobile layout.
- The 50 Phase 1 browser regression checks passed again, covering mouse and touch editing, shapes, fill, history, layers, calendar ranges, zoom/pan, project files and persistence.

## Phase 3 — complete

Read-only Axum GraphQL viewer integration, validated snapshots, observed/fixed/relative planning, budget checks, date-level comparison and JSON export. Real read-only API experiments verified inclusive leap-year, current-year and short-range boundaries, weekday consistency and totals. 42 workspace Rust tests, Clippy, Trunk Release and real Chromium account/plan checks passed. Repository generation remains Phase 4.

Phase 3 source is published on `main` at `a1de615`; Phase 4 was merged from `c8dbf99` into the isolated localization branch.

## Phase 4 — local Git repository export

The editor binds explicit approval to the current plan and author settings. The local backend rebuilds the plan against its authenticated snapshot, checks the budget and runs one isolated generation at a time. The native crate streams commits into a new Git repository and checks the resulting history before returning a cloneable bundle containing `main` and `HEAD`. Publication is manual.

52 workspace Rust tests passed on Windows, including real Git clones, Unicode identities and messages, leap days, UTC offsets from −12 to +14, timeout cleanup, deterministic history, existing repository isolation, stale snapshots and approval failures. Formatting, strict Clippy and the Trunk release build passed. A Chromium run on a real 2024 calendar exercised 17 checks and downloaded a 720-commit bundle covering 72 dates. The offline clone matched the planned count, test email, message and UTC+08:00 schedule. Native profile rendering after publication has not been tested.

## Phase 5 — responsive layout and browser regression coverage

### Language switching

Added an English-default language selector for Simplified Chinese, English, Japanese, French and Russian. The chosen language is stored independently under `github-pixel-studio.language.v1`; it does not alter project JSON. Translation lookup lives in `frontend/src/i18n.rs`, so new UI strings can be added to the centralized `tr` catalog. Editor controls, tool names and descriptions, generators and templates, GitHub planning, repository generation, accessible names, status/error messages, calendar weekday/month labels and formatted cell dates use the selected language reactively.

Rust tests (56 workspace tests), rustfmt, Clippy with warnings denied, and the frozen offline Trunk 0.22.3 Release build pass using the installed wasm-bindgen CLI. A real Edge session on an isolated localhost port verified all five language options, localized Git repository generation controls and errors, dynamic default layer/commit text, and language preference persistence after reload.

### Layout and rendering

Local Chrome tests at 320, 390, 768, 1024 and 1440 px passed 286 layout and interaction checks across the editor, generators, plan table and repository export. The test used a real 2024 snapshot and a nonempty plan. The updated layout wraps long toolbars, keeps the export controls reachable and scrolls commands within the dialog.

The app now uses the studio mark in its header and favicon. The GitHub panel shares the editor's composited artwork and only mounts the comparison graphs and computes the plan when open. The browser regression suite checks that reopening shows the correct design and requires fresh approval.

### Repeatable browser checks

Build the release editor with `trunk build --release --locked` from `frontend`. Install Node 22.4+, Git and Chrome. Set `CHROME_BIN` to the executable path if the command differs from `google-chrome`. From the repository root run

```sh
cargo test -p pixel-studio-backend --locked browser_export -- --ignored --nocapture
```

The test serves the built files on an ephemeral loopback port, uses a disposable browser profile and supplies an empty 2024 calendar. It exercises a real mouse stroke, matching preview, undo/redo, text layer insertion, reload, planning, approval invalidation and mobile widths. The browser submits the confirmed plan to the production Axum export handler. The test clones its download and checks the branch, email and timestamps of all ten commits. No GitHub credentials are required.

The Windows and Ubuntu GitHub Actions jobs for `c8dbf99` were blocked before startup by the account billing or spending limit. The browser step is configured for Linux. Local checks and hosted CI results are tracked separately.

### Project presentation

The English and Simplified Chinese guides share a light/dark logo, a screenshot of the editable example and six recordings of the release build. The planning recording uses a sample calendar. The browser test imports `examples/pixel-hearts.json` and checks that hiding the Hearts layer reduces the visible artwork from 126 to 72 dates. Both guides passed local link, anchor and media checks.

## Phase 6 — Windows portable application

The standalone x64 executable serves its embedded release editor over loopback, opens the browser and recognizes an existing local instance. The GitHub panel checks local Git and credential availability and includes a collapsible guide in five languages. Installation and troubleshooting instructions cover both portable and developer builds.

The Windows packaging script builds an executable, a portable distribution with documentation and an example, the matching source archive, and SHA-256 checksums. Run `./scripts/package-windows.ps1` from a clean checkout with PowerShell, Git, Rust and Trunk. Artifacts are written to `target/portable`. Version checks, the changelog, the portable setup package and the gated release workflow are described in [docs/releasing.md](releasing.md).

Local verification covers 64 workspace tests and 19 backend tests with the portable feature enabled, including the shared backend tests. Chrome exercises the normal and embedded editors with an offline calendar, actual Git export and clone, five language preferences, and responsive widths from 320 to 1440 px. Remote CI remains subject to the repository's Actions billing settings.

## Phase 7 — Tauri 2 desktop application

The desktop host opens the existing editor in a Tauri 2 window instead of the system browser. Desktop sign-in uses GitHub device flow with a configurable OAuth App client ID and no embedded client secret. The token stays in the OS credential store or an owner-only config file. After plan approval, the app can generate verified history, create or choose a repository owned by the signed-in account, show the target repository and `main` branch, and push only after an explicit confirmation. Force-push is not used. The portable and browser workflow remains available.

The Windows icon is part of the source tree. The Axum host owns the embedded assets, so the Tauri context no longer reads the Trunk output a second time. This also allows workspace tests on clean checkouts without a prebuilt editor.

## Phase 8 — Docker and browser demo

The shared server supports local, demo and self-hosted modes. Desktop account and publish routes are only registered by the desktop host. Hosted deployments can serve the editor, read a configured calendar and export bundles. See [Docker deployment](docker.md).

## Phase 9 — Packaging and version checks

Version checks cover the Tauri configuration, workspace crates, lockfile, guides and release filenames. CI checks the desktop host and the portable package. The optional Windows desktop workflow stages an NSIS installer for review. Native installer publication remains disabled. See [release instructions](releasing.md).

Local Windows integration checks passed for the Rust workspace, the release helper tests and Trunk development build. The Rust suite includes hosted API isolation with a real loopback server and a push to a temporary local Git repository. These checks do not exercise live GitHub publication or installation of the NSIS package.

## Desktop release candidate preparation

The desktop GitHub panel guides first-time users through sign-in, calendar retrieval, plan review, local generation and confirmed publication. Users can preview the five steps, dismiss the guide and reopen it from Getting started. The tutorial does not approve commits or trigger publication.

Desktop sign-in restores a saved session for the configured client ID. Windows uses Credential Manager. The app attempts token renewal, keeps the session during temporary network failures and clears rejected sessions. Older builds using a nonpersistent store may require another sign-in. Tests use isolated credentials and simulated renewal responses.

The Windows desktop ZIP is a local review build. A real account restart and renewal check, live publication to a user-approved repository, and Windows installer verification remain separate release checks.
