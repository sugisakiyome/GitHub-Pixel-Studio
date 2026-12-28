# GitHub Pixel Studio

Make Your GitHub Contributions Art.

A Rust/WASM contribution graph pixel editor. The project is currently in Phase 1, beginning with the workspace and editor foundation.

## Development

Install the stable Rust toolchain, the WebAssembly target, and Trunk.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo test --workspace
cd frontend
trunk serve
```

Open the local URL printed by Trunk. The initial screen is a static foundation preview; editing tools and calendar mapping are the next milestones.

See [architecture and roadmap](docs/architecture.md) and [development progress](docs/progress.md).
