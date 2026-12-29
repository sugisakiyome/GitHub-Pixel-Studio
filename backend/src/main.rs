//! Local, read-only GitHub integration server for the WASM editor.

mod github_api;

use axum::{
    Json, Router,
    extract::{Query, Request, State, rejection::QueryRejection},
    http::{HeaderMap, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{Datelike, NaiveDate, Utc};
use contribution_core::github::{ApiError, ContributionSnapshot};
use github_api::FetchError;
use serde::{Deserialize, Serialize};
use std::{
    env,
    net::SocketAddr,
    path::PathBuf,
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{Mutex, Semaphore};
use tower_http::services::ServeDir;

const CACHE_TTL: Duration = Duration::from_secs(60);

#[derive(Clone)]
struct AppState(Arc<Inner>);
struct Inner {
    client: reqwest::Client,
    token: Option<String>,
    cache: Mutex<Option<Cached>>,
    requests: Semaphore,
}

struct Cached {
    start: NaiveDate,
    end: NaiveDate,
    through: NaiveDate,
    inserted: Instant,
    snapshot: ContributionSnapshot,
}

#[derive(Clone, Copy, Debug, Deserialize)]
struct CalendarRequest {
    start: NaiveDate,
    end: NaiveDate,
    #[serde(default)]
    refresh: bool,
}

#[derive(Debug)]
struct Failure {
    status: StatusCode,
    body: ApiError,
}

impl Failure {
    fn new(status: StatusCode, code: &str, message: &str) -> Self {
        Self {
            status,
            body: ApiError {
                code: code.into(),
                message: message.into(),
            },
        }
    }
}
impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (
            self.status,
            [(header::CACHE_CONTROL, "no-store")],
            Json(self.body),
        )
            .into_response()
    }
}

impl From<FetchError> for Failure {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Unauthorized => Self::new(
                StatusCode::UNAUTHORIZED,
                "github_unauthorized",
                "GitHub rejected the configured credential. Check gh auth status or GITHUB_TOKEN.",
            ),
            FetchError::Forbidden => Self::new(
                StatusCode::FORBIDDEN,
                "github_forbidden",
                "GitHub returned an authorization or GraphQL error. Check the credential's read access.",
            ),
            FetchError::RateLimited => Self::new(
                StatusCode::TOO_MANY_REQUESTS,
                "github_rate_limit",
                "GitHub rate limit reached. Refresh later.",
            ),
            FetchError::Unavailable => Self::new(
                StatusCode::BAD_GATEWAY,
                "github_unavailable",
                "GitHub API could not be reached. Check the network and retry.",
            ),
            FetchError::InvalidResponse => Self::new(
                StatusCode::BAD_GATEWAY,
                "github_response",
                "GitHub returned an invalid or inconsistent calendar. Refresh before planning.",
            ),
        }
    }
}

impl CalendarRequest {
    fn through(self, today: NaiveDate) -> Result<NaiveDate, Failure> {
        let span = self.end.signed_duration_since(self.start).num_days();
        if !(0..=365).contains(&span)
            || !(1970..=9999).contains(&self.start.year())
            || !(1970..=9999).contains(&self.end.year())
        {
            return Err(Failure::new(
                StatusCode::BAD_REQUEST,
                "invalid_range",
                "Choose an inclusive calendar range containing at most 366 dates.",
            ));
        }
        if self.start > today {
            return Err(Failure::new(
                StatusCode::BAD_REQUEST,
                "future_range",
                "The selected calendar starts in the future.",
            ));
        }
        Ok(self.end.min(today))
    }
}

impl AppState {
    fn new(token: Option<String>) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .user_agent("GitHub-Pixel-Studio/0.1.0")
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self(Arc::new(Inner {
            client,
            token,
            cache: Mutex::new(None),
            requests: Semaphore::new(2),
        })))
    }
}

#[derive(Serialize)]
struct Status {
    configured: bool,
}

async fn status(State(state): State<AppState>) -> impl IntoResponse {
    (
        [(header::CACHE_CONTROL, "no-store")],
        Json(Status {
            configured: state.0.token.is_some(),
        }),
    )
}

async fn calendar(
    State(state): State<AppState>,
    query: Result<Query<CalendarRequest>, QueryRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Query(request) = query.map_err(|_| {
        Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_range",
            "Start and end dates must use YYYY-MM-DD.",
        )
    })?;
    let through = request.through(Utc::now().date_naive())?;
    let token = state.0.token.as_deref().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it.",
        )
    })?;
    if !request.refresh {
        let cache = state.0.cache.lock().await;
        if let Some(cached) = cache.as_ref().filter(|cached| {
            cached.start == request.start
                && cached.end == request.end
                && cached.through == through
                && cached.inserted.elapsed() < CACHE_TTL
        }) {
            return Ok((
                [(header::CACHE_CONTROL, "no-store")],
                Json(cached.snapshot.clone()),
            ));
        }
    }
    let _permit = state.0.requests.try_acquire().map_err(|_| {
        Failure::new(
            StatusCode::TOO_MANY_REQUESTS,
            "busy",
            "A contribution request is already running. Retry shortly.",
        )
    })?;
    let snapshot =
        github_api::fetch(&state.0.client, token, request.start, request.end, through).await?;
    *state.0.cache.lock().await = Some(Cached {
        start: request.start,
        end: request.end,
        through,
        inserted: Instant::now(),
        snapshot: snapshot.clone(),
    });
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(snapshot)))
}

fn local_request(headers: &HeaderMap) -> bool {
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Ok(authority) = host.parse::<axum::http::uri::Authority>() else {
        return false;
    };
    if !matches!(
        authority.host(),
        "127.0.0.1" | "localhost" | "[::1]" | "::1"
    ) {
        return false;
    }
    if headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|site| matches!(site, "cross-site" | "same-site"))
    {
        return false;
    }
    if let Some(origin) = headers.get(header::ORIGIN) {
        let Some(uri) = origin
            .to_str()
            .ok()
            .and_then(|value| value.parse::<Uri>().ok())
        else {
            return false;
        };
        if uri.scheme_str() != Some("http") || uri.authority() != Some(&authority) {
            return false;
        }
    }
    true
}

async fn local_only(request: Request, next: Next) -> Response {
    if !local_request(request.headers()) {
        return Failure::new(
            StatusCode::FORBIDDEN,
            "local_only",
            "The local GitHub API is accessible only from its localhost origin.",
        )
        .into_response();
    }
    next.run(request).await
}

struct Config {
    addr: SocketAddr,
    dist: PathBuf,
    use_gh: bool,
}

impl Config {
    fn parse() -> Result<Option<Self>, String> {
        let mut config = Self {
            addr: "127.0.0.1:8090".parse().unwrap(),
            dist: "frontend/dist".into(),
            use_gh: false,
        };
        let mut args = env::args().skip(1);
        while let Some(argument) = args.next() {
            match argument.as_str() {
                "--help" | "-h" => {
                    println!(
                        "pixel-studio-backend [--use-gh] [--addr 127.0.0.1:8090] [--dist frontend/dist]"
                    );
                    println!(
                        "Credentials are read from GITHUB_TOKEN or an existing gh login when --use-gh is specified."
                    );
                    return Ok(None);
                }
                "--use-gh" => config.use_gh = true,
                "--addr" => {
                    config.addr = args
                        .next()
                        .ok_or("missing address")?
                        .parse()
                        .map_err(|_| "invalid address")?
                }
                "--dist" => config.dist = args.next().ok_or("missing static directory")?.into(),
                _ => return Err(format!("unknown option: {argument}")),
            }
        }
        if !config.addr.ip().is_loopback() {
            return Err("Phase 3 server must listen on a loopback address".into());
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
    let Some(config) = Config::parse()? else {
        return Ok(());
    };
    if !config.dist.join("index.html").is_file() {
        return Err(
            "Frontend bundle missing. Run trunk build --release in frontend or supply --dist."
                .into(),
        );
    }
    let state = AppState::new(config.token())?;
    let configured = state.0.token.is_some();
    let api = Router::new()
        .route("/api/github/status", get(status))
        .route("/api/github/calendar", get(calendar))
        .route_layer(middleware::from_fn(local_only))
        .with_state(state);
    let app = api.fallback_service(ServeDir::new(config.dist));
    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    println!(
        "GitHub Pixel Studio: http://{} (GitHub credential {})",
        listener.local_addr()?,
        if configured {
            "configured"
        } else {
            "not configured"
        }
    );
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
    fn clamps_future_end_and_rejects_invalid_ranges() {
        let start = "2024-01-01".parse().unwrap();
        let end = "2024-12-31".parse().unwrap();
        let today = "2024-02-29".parse().unwrap();
        let request = CalendarRequest {
            start,
            end,
            refresh: false,
        };
        assert_eq!(request.through(today).unwrap(), today);
        assert!(
            CalendarRequest {
                start: "2025-01-01".parse().unwrap(),
                end: "2025-12-31".parse().unwrap(),
                refresh: false
            }
            .through(today)
            .is_err()
        );
        assert!(
            CalendarRequest {
                start,
                end: "2025-01-01".parse().unwrap(),
                refresh: false
            }
            .through(today)
            .is_err()
        );
    }

    #[test]
    fn local_api_rejects_non_local_host_and_cross_origin() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, "127.0.0.1:8090".parse().unwrap());
        assert!(local_request(&headers));
        headers.insert(header::ORIGIN, "http://127.0.0.1:8090".parse().unwrap());
        assert!(local_request(&headers));
        headers.insert(header::ORIGIN, "https://example.com".parse().unwrap());
        assert!(!local_request(&headers));
        headers.remove(header::ORIGIN);
        headers.insert(header::HOST, "example.com:8090".parse().unwrap());
        assert!(!local_request(&headers));
    }

    #[tokio::test]
    async fn unconfigured_api_returns_actionable_error() {
        let state = AppState::new(None).unwrap();
        let request = CalendarRequest {
            start: "2024-01-01".parse().unwrap(),
            end: "2024-12-31".parse().unwrap(),
            refresh: false,
        };
        match calendar(State(state), Ok(Query(request))).await {
            Err(error) => assert_eq!(error.status, StatusCode::SERVICE_UNAVAILABLE),
            Ok(_) => panic!("expected missing credential error"),
        }
    }
}
