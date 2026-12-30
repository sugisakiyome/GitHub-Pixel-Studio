//! Local, self-hosted and demo server entry point.

use pixel_studio_backend::{AppState, Mode, api_router, serve_editor};
use std::{env, net::SocketAddr, path::PathBuf, process::Command};

struct Config {
    addr: SocketAddr,
    dist: Option<PathBuf>,
    use_gh: bool,
    open: bool,
    check: bool,
    default_port: bool,
    mode: Mode,
}

impl Config {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Option<Self>, String> {
        let mut mode_cli: Option<Mode> = None;
        let mut use_gh: Option<bool> = None;
        let mut open: Option<bool> = None;
        let mut check = false;
        let mut default_port = true;
        let mut addr: Option<SocketAddr> = None;
        let mut dist: Option<PathBuf> =
            (!cfg!(feature = "portable")).then(|| PathBuf::from("frontend/dist"));

        while let Some(argument) = args.next() {
            match argument.as_str() {
                "--help" | "-h" => {
                    println!(
                        "GitHub Pixel Studio [--use-gh|--no-gh] [--open|--no-open] [--addr 127.0.0.1:8090] [--dist frontend/dist] [--self-host] [--demo] [--check] [--version]"
                    );
                    println!(
                        "Portable builds default to --open and --use-gh. --no-gh skips gh login lookup. GITHUB_TOKEN and GH_TOKEN are still honored."
                    );
                    println!(
                        "--self-host and --demo allow binding beyond loopback (default 0.0.0.0:8090). PIXEL_STUDIO_MODE=selfhost|demo selects the same modes."
                    );
                    return Ok(None);
                }
                "--use-gh" => use_gh = Some(true),
                "--no-gh" => use_gh = Some(false),
                "--no-open" => open = Some(false),
                "--open" => open = Some(true),
                "--check" => check = true,
                "--self-host" => mode_cli = Some(Mode::SelfHost),
                "--demo" => mode_cli = Some(Mode::Demo),
                "--version" | "-V" => {
                    println!("GitHub Pixel Studio {}", env!("CARGO_PKG_VERSION"));
                    return Ok(None);
                }
                "--addr" => {
                    default_port = false;
                    addr = Some(
                        args.next()
                            .ok_or("missing address")?
                            .parse()
                            .map_err(|_| "invalid address")?,
                    );
                }
                "--dist" => dist = Some(args.next().ok_or("missing static directory")?.into()),
                _ => return Err(format!("unknown option: {argument}")),
            }
        }

        let mode = mode_cli.or_else(Mode::from_env).unwrap_or(Mode::Local);
        let public = mode.allows_public_bind();
        let addr = addr.unwrap_or_else(|| {
            if public {
                "0.0.0.0:8090".parse().unwrap()
            } else {
                "127.0.0.1:8090".parse().unwrap()
            }
        });
        if !public && !addr.ip().is_loopback() {
            return Err("The local server must listen on a loopback address".into());
        }

        Ok(Some(Self {
            addr,
            dist,
            use_gh: use_gh.unwrap_or(!public && cfg!(feature = "portable")),
            open: open.unwrap_or(!public && cfg!(feature = "portable")),
            check,
            default_port,
            mode,
        }))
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
        let state = AppState::server(config.token(), config.mode)?;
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
                    && config.mode == Mode::Local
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
    let state = AppState::server(config.token(), config.mode)?;
    if !state.git_available() {
        eprintln!("Git 2.28+ is required for repository export. Editing remains available.");
    }
    let configured = state.configured();
    let app = serve_editor(api_router(state), config.dist);
    let access = if addr.ip().is_unspecified() {
        format!(
            "0.0.0.0:{} (try http://127.0.0.1:{})",
            addr.port(),
            addr.port()
        )
    } else {
        addr.to_string()
    };
    println!(
        "GitHub Pixel Studio [{}]: http://{} (GitHub credential {})",
        config.mode.as_str(),
        access,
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
        assert_eq!(defaults.mode, Mode::Local);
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
        assert_eq!(config.mode, Mode::Local);
    }

    #[test]
    fn self_host_and_demo_allow_public_bind() {
        let self_host = Config::parse(["--self-host"].into_iter().map(String::from))
            .unwrap()
            .unwrap();
        assert_eq!(self_host.mode, Mode::SelfHost);
        assert_eq!(self_host.addr.to_string(), "0.0.0.0:8090");
        assert!(!self_host.open && !self_host.use_gh);

        let demo = Config::parse(
            ["--demo", "--addr", "0.0.0.0:9080", "--use-gh"]
                .into_iter()
                .map(String::from),
        )
        .unwrap()
        .unwrap();
        assert_eq!(demo.mode, Mode::Demo);
        assert_eq!(demo.addr.to_string(), "0.0.0.0:9080");
        assert!(demo.use_gh);
        assert!(!demo.open);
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
        assert!(
            Config::parse(
                ["--self-host", "--addr", "0.0.0.0:8090"]
                    .into_iter()
                    .map(String::from)
            )
            .unwrap()
            .is_some()
        );
    }
}
