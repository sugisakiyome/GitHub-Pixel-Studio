//! Local GitHub integration and verified Git bundle export for the WASM editor.

use pixel_studio_backend::{AppState, api_router, serve_editor};
use std::{env, net::SocketAddr, path::PathBuf, process::Command};

struct Config {
    addr: SocketAddr,
    dist: Option<PathBuf>,
    use_gh: bool,
    open: bool,
    check: bool,
    default_port: bool,
}

impl Config {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Option<Self>, String> {
        let mut config = Self {
            addr: "127.0.0.1:8090".parse().unwrap(),
            dist: (!cfg!(feature = "portable")).then(|| "frontend/dist".into()),
            use_gh: cfg!(feature = "portable"),
            open: cfg!(feature = "portable"),
            check: false,
            default_port: true,
        };
        while let Some(argument) = args.next() {
            match argument.as_str() {
                "--help" | "-h" => {
                    println!(
                        "GitHub Pixel Studio [--use-gh|--no-gh] [--open|--no-open] [--addr 127.0.0.1:8090] [--dist frontend/dist] [--check] [--version]"
                    );
                    println!(
                        "Portable builds default to --open and --use-gh. --no-gh skips gh login lookup. GITHUB_TOKEN and GH_TOKEN are still honored."
                    );
                    return Ok(None);
                }
                "--use-gh" => config.use_gh = true,
                "--no-gh" => config.use_gh = false,
                "--no-open" => config.open = false,
                "--open" => config.open = true,
                "--check" => config.check = true,
                "--version" | "-V" => {
                    println!("GitHub Pixel Studio {}", env!("CARGO_PKG_VERSION"));
                    return Ok(None);
                }
                "--addr" => {
                    config.default_port = false;
                    config.addr = args
                        .next()
                        .ok_or("missing address")?
                        .parse()
                        .map_err(|_| "invalid address")?
                }
                "--dist" => {
                    config.dist = Some(args.next().ok_or("missing static directory")?.into())
                }
                _ => return Err(format!("unknown option: {argument}")),
            }
        }
        if !config.addr.ip().is_loopback() {
            return Err("The local server must listen on a loopback address".into());
        }
        Ok(Some(config))
    }

    fn token(&self) -> Option<String> {
        if self.use_gh {
            let token = Command::new("gh")
                .args(["auth", "token", "--hostname", "github.com"])
                .output()
                .ok()
                .filter(|result| result.status.success())
                .and_then(|result| String::from_utf8(result.stdout).ok())
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty());
            if token.is_some() {
                return token;
            }
            eprintln!("GitHub CLI credentials unavailable. The editor remains usable offline.");
        }
        env::var("GITHUB_TOKEN")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                env::var("GH_TOKEN")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
            })
            .map(|value| value.trim().to_owned())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(config) = Config::parse(env::args().skip(1))? else {
        return Ok(());
    };
    if config
        .dist
        .as_ref()
        .is_some_and(|path| !path.join("index.html").is_file())
    {
        return Err(
            "Frontend bundle missing. Run trunk build --release in frontend or supply --dist."
                .into(),
        );
    }
    if config.check {
        let state = AppState::new(config.token())?;
        println!("{}", state.status_json()?);
        return Ok(());
    }
    // Prefer a stable fallback so repeated launches find the same localStorage.
    let mut candidate = config.addr;
    let mut fallback = [18090, 0].into_iter();
    let listener = loop {
        match tokio::net::TcpListener::bind(candidate).await {
            Ok(listener) => break listener,
            Err(error)
                if error.kind() == std::io::ErrorKind::AddrInUse
                    && config.default_port
                    && cfg!(feature = "portable") =>
            {
                if pixel_studio_backend::existing_studio(candidate).await {
                    println!("GitHub Pixel Studio already running at http://{candidate}");
                    if config.open {
                        pixel_studio_backend::open_browser(candidate)?;
                    }
                    return Ok(());
                }
                eprintln!(
                    "Port {} is occupied. A different port uses separate browser storage.",
                    candidate.port()
                );
                candidate.set_port(fallback.next().ok_or(error)?);
            }
            Err(error) => return Err(error.into()),
        }
    };
    let addr = listener.local_addr()?;
    let state = AppState::new(config.token())?;
    if !state.git_available() {
        eprintln!("Git 2.28+ is required for repository export. Editing remains available.");
    }
    let configured = state.configured();
    let app = serve_editor(api_router(state), config.dist);
    println!(
        "GitHub Pixel Studio: http://{} (GitHub credential {})",
        addr,
        if configured {
            "configured"
        } else {
            "not configured"
        }
    );
    if config.open
        && let Err(error) = pixel_studio_backend::open_browser(addr)
    {
        eprintln!("Open http://{addr} in your browser ({error}).");
    }
    println!("Keep this window open. Press Ctrl+C to stop.");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_defaults_and_overrides() {
        let defaults = Config::parse(std::iter::empty()).unwrap().unwrap();
        assert_eq!(defaults.addr.to_string(), "127.0.0.1:8090");
        assert_eq!(defaults.use_gh, cfg!(feature = "portable"));
        assert_eq!(defaults.open, cfg!(feature = "portable"));
        assert_eq!(defaults.dist.is_none(), cfg!(feature = "portable"));
        assert!(defaults.default_port);
        let args = [
            "--addr",
            "127.0.0.1:0",
            "--dist",
            "assets",
            "--use-gh",
            "--no-gh",
            "--open",
            "--no-open",
            "--check",
        ];
        let config = Config::parse(args.into_iter().map(String::from))
            .unwrap()
            .unwrap();
        assert_eq!(config.addr.port(), 0);
        assert_eq!(config.dist, Some(PathBuf::from("assets")));
        assert!(!config.default_port && !config.open && !config.use_gh && config.check);
    }

    #[test]
    fn rejects_remote_or_incomplete_launch_arguments() {
        for args in [
            vec!["--addr", "0.0.0.0:8090"],
            vec!["--addr", "[::]:8090"],
            vec!["--addr", "localhost"],
            vec!["--addr"],
            vec!["--dist"],
            vec!["--unknown"],
        ] {
            assert!(Config::parse(args.into_iter().map(String::from)).is_err());
        }
    }
}
