//! Local desktop launcher helpers.

use serde::Deserialize;
use std::{
    io,
    net::SocketAddr,
    process::{Command, Stdio},
    time::Duration,
};

const PRODUCT: &str = "GitHub Pixel Studio";

fn local_url(addr: SocketAddr) -> io::Result<String> {
    if !addr.ip().is_loopback() || addr.port() == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "A loopback address with an assigned port is required.",
        ));
    }
    Ok(format!("http://{addr}"))
}

/// Open GitHub's device authorization page. Only the official HTTPS URL is allowed.
pub fn open_github_device() -> io::Result<()> {
    open_url("https://github.com/login/device")
}

fn open_url(url: &str) -> io::Result<()> {
    if url != "https://github.com/login/device" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Only the GitHub device login page can be opened.",
        ));
    }
    spawn_url(url)
}

/// Open the studio's loopback URL in the system default browser without invoking a shell.
pub fn open_browser(addr: SocketAddr) -> io::Result<()> {
    let url = local_url(addr)?;
    spawn_url(&url)
}

fn spawn_url(url: &str) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    let mut command = {
        // FileProtocolHandler dispatches HTTP URLs to the Windows URL association.
        let mut command = Command::new("rundll32.exe");
        command.arg("url.dll,FileProtocolHandler");
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = Command::new("open");
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let mut command = Command::new("xdg-open");

    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

#[derive(Deserialize)]
struct StudioStatus {
    product: String,
}

/// Recognize a running studio by its local product status, with no proxy or redirects.
pub async fn existing_studio(addr: SocketAddr) -> bool {
    let Ok(url) = local_url(addr) else {
        return false;
    };
    let Ok(client) = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(2))
        .build()
    else {
        return false;
    };
    let Ok(response) = client.get(format!("{url}/api/github/status")).send().await else {
        return false;
    };
    if !response.status().is_success() {
        return false;
    }
    response
        .json::<StudioStatus>()
        .await
        .is_ok_and(|status| status.product == PRODUCT)
}

fn supported_git_version(output: &str) -> Option<String> {
    let version = output
        .trim()
        .strip_prefix("git version ")?
        .split_whitespace()
        .next()?;
    let mut components = version.split('.');
    let major = components.next()?.parse::<u32>().ok()?;
    let minor = components.next()?.parse::<u32>().ok()?;
    if (major, minor) < (2, 28) {
        return None;
    }
    Some(version.to_owned())
}

/// Return the installed Git version when Git CLI is available and is at least 2.28.
pub fn git_version() -> Option<String> {
    let output = Command::new("git")
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    supported_git_version(std::str::from_utf8(&output.stdout).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, http::StatusCode, response::Redirect, routing::get};

    #[test]
    fn accepts_supported_git_versions_on_windows_and_mac() {
        for (input, version) in [
            ("git version 2.28.0\n", "2.28.0"),
            ("git version 2.51.0.windows.1\r\n", "2.51.0.windows.1"),
            ("git version 2.39.5 (Apple Git-154)\n", "2.39.5"),
            ("git version 3.0.0\n", "3.0.0"),
        ] {
            assert_eq!(supported_git_version(input).as_deref(), Some(version));
        }
        for input in [
            "git version 2.27.9",
            "git version 1.9.0",
            "git version invalid",
            "2.51.0",
            "",
        ] {
            assert!(supported_git_version(input).is_none());
        }
    }

    #[test]
    fn only_loopback_with_a_port_can_be_opened() {
        assert_eq!(
            local_url("127.0.0.1:8090".parse().unwrap()).unwrap(),
            "http://127.0.0.1:8090"
        );
        assert_eq!(
            local_url("[::1]:8090".parse().unwrap()).unwrap(),
            "http://[::1]:8090"
        );
        assert!(local_url("0.0.0.0:8090".parse().unwrap()).is_err());
        assert!(local_url("127.0.0.1:0".parse().unwrap()).is_err());
        assert!(open_browser("192.0.2.1:8090".parse().unwrap()).is_err());
    }

    async fn recognize(router: Router) -> bool {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        let result = existing_studio(addr).await;
        server.abort();
        result
    }

    #[tokio::test]
    async fn recognizes_exact_product_and_rejects_unrelated_or_redirected_servers() {
        let exact = Router::new().route(
            "/api/github/status",
            get(|| async { Json(serde_json::json!({"product": PRODUCT, "configured": true})) }),
        );
        assert!(recognize(exact).await);
        let wrong = Router::new().route(
            "/api/github/status",
            get(|| async { Json(serde_json::json!({"product": "GitHub Pixel Studio Clone"})) }),
        );
        assert!(!recognize(wrong).await);
        let missing = Router::new().route(
            "/api/github/status",
            get(|| async { Json(serde_json::json!({"configured": true})) }),
        );
        assert!(!recognize(missing).await);
        let error = Router::new().route(
            "/api/github/status",
            get(|| async {
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    Json(serde_json::json!({"product": PRODUCT})),
                )
            }),
        );
        assert!(!recognize(error).await);
        let redirected = Router::new()
            .route(
                "/api/github/status",
                get(|| async { Redirect::temporary("/actual") }),
            )
            .route(
                "/actual",
                get(|| async { Json(serde_json::json!({"product": PRODUCT})) }),
            );
        assert!(!recognize(redirected).await);
    }
}
