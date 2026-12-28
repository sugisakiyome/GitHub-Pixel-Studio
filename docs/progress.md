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

## Phase 2 — next

Image decoding and quantization, dithering, bitmap text and original pattern library. GitHub API and repository generation remain later phases.
