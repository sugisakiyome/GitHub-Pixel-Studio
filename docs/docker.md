# Docker, self-host, and browser demo

This repository ships a multi-stage `Dockerfile` and `docker-compose.yml` so you can run GitHub Pixel Studio without installing Rust locally.

## Modes

| Mode | Flag / env | Bind default | GitHub login | Git bundle export |
| --- | --- | --- | --- | --- |
| Local (browser / portable) | *(default)* | `127.0.0.1:8090` | `gh` or `GITHUB_TOKEN` | Yes, when Git 2.28+ and credentials are available |
| Self-host | `--self-host` or `PIXEL_STUDIO_MODE=selfhost` | `0.0.0.0:8090` | `GITHUB_TOKEN` / `GH_TOKEN` at runtime | Yes, same requirements; Git is installed in the image |
| Demo | `--demo` or `PIXEL_STUDIO_MODE=demo` | `0.0.0.0:8090` | Not required | Not available unless you also supply a token (compose demo does not) |

The WASM editor (draw, layers, text/image/pattern tools, project JSON / PNG export, five languages) works in every mode. Contribution calendar sync and verified Git bundle export need a credential and Git 2.28+, which the self-host image provides when `GITHUB_TOKEN` is set.

Local mode still refuses non-loopback binds. Self-host and demo allow public binds and accept same-origin API calls (including HTTPS origins behind a reverse proxy). Cross-site browser fetches are rejected.

The Tauri desktop host always uses loopback. Its account and publish routes are unavailable to the browser and Docker hosts. Preserve the original Host header including its port when using a reverse proxy.

## Quick start

### Browser demo

```sh
docker compose --profile demo up --build
```

Open [http://127.0.0.1:8090](http://127.0.0.1:8090). No login. Projects stay in that browser's local storage for this origin.

### Self-host

```sh
cp .env.example .env
# edit .env and set GITHUB_TOKEN
docker compose --profile selfhost up --build
```

Open [http://127.0.0.1:8091](http://127.0.0.1:8091). Calendar sync and Git bundle download work when the token is valid and Git inside the container reports 2.28+.

Build the image alone:

```sh
docker build -t github-pixel-studio:local .
docker run --rm -p 8090:8090 github-pixel-studio:local
docker run --rm -p 8091:8090 -e GITHUB_TOKEN -e PIXEL_STUDIO_MODE=selfhost \
  github-pixel-studio:local --self-host --addr 0.0.0.0:8090 --no-open --no-gh
```

## Data and ports

- **Port:** container `8090`. Compose maps demo to host `8090` and self-host to host `8091`.
- **Persistence:** artwork is stored in the browser (`localStorage`). Export project JSON before clearing site data. The optional `pixel-studio-data` volume is reserved for the process home directory; Git generation uses the container temp directory and does not need a host mount.
- **Secrets:** pass `GITHUB_TOKEN` or `GH_TOKEN` through the environment or an untracked `.env`. Never commit tokens, bake them into the image, or log them.

## Windows / Git notes inside the container

The Windows portable app can discover `gh` on the host. The container image does not include the GitHub CLI; use `GITHUB_TOKEN` instead (`--no-gh` is the compose default). Git 2.x from Debian is included so verified bundle export works the same as on a developer machine.

## Reverse proxy

Terminate TLS at your proxy and forward to the container on port 8090. The API allows `Origin: https://your.hostname` when it matches the request `Host` hostname.

## Related docs

- [Architecture](architecture.md)
- [Installation (source and portable)](installation.md)
