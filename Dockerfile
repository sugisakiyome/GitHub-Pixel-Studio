# Multi-stage build for GitHub Pixel Studio (AGPL-3.0-only).
# Produces a single binary with the embedded WASM editor (portable feature).
# Do not bake credentials into the image. Pass GITHUB_TOKEN at runtime for self-host.

FROM rust:1-bookworm AS builder
RUN rustup target add wasm32-unknown-unknown \
    && cargo install trunk --version 0.22.3 --locked
WORKDIR /src
COPY . .
WORKDIR /src/frontend
RUN trunk build --release --locked
WORKDIR /src
RUN cargo build -p pixel-studio-backend --release --locked --features portable \
    && strip target/release/pixel-studio-backend

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates git \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 studio \
    && useradd --system --uid 10001 --gid studio --home-dir /data --create-home studio
COPY --from=builder /src/target/release/pixel-studio-backend /usr/local/bin/github-pixel-studio
USER studio
WORKDIR /data
EXPOSE 8090
ENV PIXEL_STUDIO_MODE=demo
ENTRYPOINT ["/usr/local/bin/github-pixel-studio"]
CMD ["--demo", "--addr", "0.0.0.0:8090", "--no-open", "--no-gh"]
