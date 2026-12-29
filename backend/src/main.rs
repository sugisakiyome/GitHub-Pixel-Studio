//! Local GitHub integration and verified Git bundle export for the WASM editor.

#[cfg(feature = "portable")]
mod assets;
mod github_api;
mod launch;

use axum::{
    Json, Router,
    extract::{
        Query, Request, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{HeaderMap, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use contribution_core::{
    Calendar,
    github::{ApiError, ContributionSnapshot},
    planner::{CommitPlan, build_plan},
};
use git_generator::{Author, generate_bundle, validate_plan};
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
const PLAN_MAX_AGE: Duration = Duration::from_secs(15 * 60);

#[derive(Clone)]
struct AppState(Arc<Inner>);
struct Inner {
    client: reqwest::Client,
    token: Option<String>,
    cache: Mutex<Option<Cached>>,
    requests: Semaphore,
    generation: Arc<Semaphore>,
    git_version: Option<String>,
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
            .user_agent(concat!("GitHub-Pixel-Studio/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self(Arc::new(Inner {
            client,
            token,
            cache: Mutex::new(None),
            requests: Semaphore::new(2),
            generation: Arc::new(Semaphore::new(1)),
            git_version: launch::git_version(),
        })))
    }
}

#[derive(Serialize)]
struct Status {
    product: &'static str,
    version: &'static str,
    portable: bool,
    git_version: Option<String>,
    configured: bool,
}

impl AppState {
    fn status(&self) -> Status {
        Status {
            product: "GitHub Pixel Studio",
            version: env!("CARGO_PKG_VERSION"),
            portable: cfg!(feature = "portable"),
            git_version: self.0.git_version.clone(),
            configured: self.0.token.is_some(),
        }
    }
}

async fn status(State(state): State<AppState>) -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "no-store")], Json(state.status()))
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GenerateRequest {
    plan: CommitPlan,
    author: Author,
    confirmed: bool,
}

fn stale_plan() -> Failure {
    Failure::new(
        StatusCode::CONFLICT,
        "stale_plan",
        "The plan or its contribution snapshot is outdated. Refresh GitHub data and review a new plan.",
    )
}

/// Rebuild all plan rows and totals from the server's latest authenticated snapshot.
fn verified_plan(
    cached: Option<&Cached>,
    submitted: &CommitPlan,
    now: DateTime<Utc>,
) -> Result<CommitPlan, Failure> {
    let cached = cached.ok_or_else(stale_plan)?;
    if cached.inserted.elapsed() >= PLAN_MAX_AGE
        || cached.through != cached.end.min(now.date_naive())
        || cached.snapshot.data().fetched_at != submitted.snapshot_fetched_at
    {
        return Err(stale_plan());
    }
    let calendar = Calendar::new(submitted.range).map_err(|_| stale_plan())?;
    let expected = build_plan(
        &calendar,
        &submitted.target,
        &cached.snapshot,
        submitted.settings,
    )
    .map_err(|_| stale_plan())?;
    if &expected != submitted {
        return Err(stale_plan());
    }
    if !expected.summary.within_generation_limits {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_plan",
            "The plan does not meet the generation limits. Review the plan before generating.",
        ));
    }
    Ok(expected)
}

async fn generate(
    State(state): State<AppState>,
    body: Result<Json<GenerateRequest>, JsonRejection>,
) -> Result<Response, Failure> {
    let Json(request) = body.map_err(|_| {
        Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Expected a JSON contribution plan, author details and explicit confirmation.",
        )
    })?;
    if !request.confirmed {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "confirmation_required",
            "Confirm the exact commit plan before generating a repository.",
        ));
    }
    if state.0.token.is_none() {
        return Err(Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it.",
        ));
    }
    let now = Utc::now();
    let plan = {
        let cache = state.0.cache.lock().await;
        verified_plan(cache.as_ref(), &request.plan, now)?
    };
    validate_plan(&plan, &request.author, now).map_err(|error| {
        Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_author",
            &error.to_string(),
        )
    })?;
    if state.0.git_version.is_none() {
        return Err(Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "git_unavailable",
            "Install Git 2.28 or newer and restart GitHub Pixel Studio.",
        ));
    }
    let permit = Arc::clone(&state.0.generation)
        .try_acquire_owned()
        .map_err(|_| {
            Failure::new(
                StatusCode::TOO_MANY_REQUESTS,
                "generation_busy",
                "A Git repository is already being generated. Retry shortly.",
            )
        })?;
    // Hold the permit throughout the blocking work, even if the HTTP client disconnects.
    let bytes = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        generate_bundle(&plan, &request.author, now, &env::temp_dir())
    }).await.map_err(|_| Failure::new(StatusCode::INTERNAL_SERVER_ERROR, "generation_failed", "Git repository generation failed."))?
        .map_err(|error| {
            eprintln!("Git bundle generation failed: {error}");
            Failure::new(StatusCode::INTERNAL_SERVER_ERROR, "generation_failed", "Git repository generation or verification failed. Check that Git is installed and review the backend log.")
        })?;
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"pixel-studio-artwork.bundle\"",
            ),
            (header::CACHE_CONTROL, "no-store"),
        ],
        bytes,
    )
        .into_response())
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
        println!("{}", serde_json::to_string_pretty(&state.status())?);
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
                if launch::existing_studio(candidate).await {
                    println!("GitHub Pixel Studio already running at http://{candidate}");
                    if config.open {
                        launch::open_browser(candidate)?;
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
    if state.0.git_version.is_none() {
        eprintln!("Git 2.28+ is required for repository export. Editing remains available.");
    }
    let configured = state.0.token.is_some();
    let api = Router::new()
        .route("/api/github/status", get(status))
        .route("/api/github/calendar", get(calendar))
        .route("/api/git/generate", post(generate))
        .route_layer(middleware::from_fn(local_only))
        .with_state(state);
    let app = serve_editor(api, config.dist);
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
        && let Err(error) = launch::open_browser(addr)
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

fn serve_editor(api: Router, directory: Option<PathBuf>) -> Router {
    match directory {
        Some(dist) => api.fallback_service(ServeDir::new(dist)),
        #[cfg(feature = "portable")]
        None => api.fallback_service(assets::router()),
        #[cfg(not(feature = "portable"))]
        None => unreachable!("source builds always have an external frontend"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contribution_core::{
        Range,
        github::{ContributionDay, Profile, SnapshotData},
        planner::PlanSettings,
    };
    use pixel_core::{Level, PixelArt};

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

    #[test]
    fn status_reports_capabilities_without_credentials() {
        let mut state = AppState::new(Some("never-expose-this-token".into())).unwrap();
        Arc::get_mut(&mut state.0).unwrap().git_version = None;
        let value = serde_json::to_value(state.status()).unwrap();
        assert_eq!(value["product"], "GitHub Pixel Studio");
        assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(value["portable"], cfg!(feature = "portable"));
        assert_eq!(value["configured"], true);
        assert!(value["git_version"].is_null());
        assert!(!value.to_string().contains("never-expose-this-token"));
    }

    fn generation_fixture() -> (Cached, GenerateRequest) {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let start = calendar.start().unwrap();
        let end = calendar.end().unwrap();
        let days = (0..=365)
            .map(|offset| {
                let date = start + chrono::Days::new(offset);
                ContributionDay {
                    date,
                    weekday: date.weekday().num_days_from_sunday() as u8,
                    count: 0,
                    level: Level::Empty,
                    color: "#000000".into(),
                }
            })
            .collect();
        let snapshot = ContributionSnapshot::try_from(SnapshotData {
            profile: Profile {
                id: "test-id".into(),
                login: "example".into(),
                name: None,
                url: "https://github.com/example".into(),
                avatar_url: "https://avatars.githubusercontent.com/u/1".into(),
            },
            start,
            end,
            queried_through: end,
            fetched_at: Utc::now(),
            reported_total: 0,
            rate_limit: None,
            days,
        })
        .unwrap();
        let mut artwork = PixelArt::new(calendar.width(), calendar.height()).unwrap();
        artwork.set(calendar.point_at(start).unwrap(), Level::Medium);
        let plan = build_plan(&calendar, &artwork, &snapshot, PlanSettings::default()).unwrap();
        let request = GenerateRequest {
            plan,
            author: Author {
                name: "Pixel Artist".into(),
                email: "artist@example.com".into(),
                message: "Pixel artwork".into(),
                offset_minutes: 0,
                hour: 12,
            },
            confirmed: true,
        };
        (
            Cached {
                start,
                end,
                through: end,
                inserted: Instant::now(),
                snapshot,
            },
            request,
        )
    }

    /// The fixture replaces only the authenticated calendar fetch. Use the
    /// production export handler and a real Git executable for the download.
    #[tokio::test]
    #[ignore = "requires a Trunk release build, Node and Chrome"]
    async fn browser_export() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let dist = root.join("frontend/dist");
        assert!(
            dist.join("index.html").is_file(),
            "Build frontend/dist first"
        );
        let (cached, _) = generation_fixture();
        let snapshot = cached.snapshot.clone();
        let state = AppState::new(Some("test-only".into())).unwrap();
        *state.0.cache.lock().await = Some(cached);
        let app = Router::new()
            .route("/api/github/status", get(status))
            .route(
                "/api/github/calendar",
                get(move |Query(request): Query<CalendarRequest>| async move {
                    assert_eq!(request.start, snapshot.data().start);
                    assert_eq!(request.end, snapshot.data().end);
                    Json(snapshot)
                }),
            )
            .route("/api/git/generate", post(generate))
            .route_layer(middleware::from_fn(local_only))
            .with_state(state);
        let app = serve_editor(app, (!cfg!(feature = "portable")).then_some(dist));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let result = tokio::task::spawn_blocking(move || {
            Command::new("node")
                .arg(root.join("tests/browser.mjs"))
                .arg(format!("http://{address}"))
                .env_remove("GH_TOKEN")
                .env_remove("GITHUB_TOKEN")
                .status()
        })
        .await
        .unwrap()
        .unwrap();
        server.abort();
        assert!(result.success(), "Browser export test failed: {result}");
    }

    #[test]
    fn verifies_complete_plan_against_server_snapshot() {
        let (cached, mut request) = generation_fixture();
        let now = Utc::now();
        assert_eq!(
            verified_plan(Some(&cached), &request.plan, now).unwrap(),
            request.plan
        );
        assert_eq!(
            verified_plan(None, &request.plan, now).unwrap_err().status,
            StatusCode::CONFLICT
        );
        request.plan.days[0].add += 1;
        assert_eq!(
            verified_plan(Some(&cached), &request.plan, now)
                .unwrap_err()
                .body
                .code,
            "stale_plan"
        );
        request.plan.days[0].add -= 1;
        request.plan.profile.id = "different-viewer".into();
        assert!(verified_plan(Some(&cached), &request.plan, now).is_err());
    }

    #[test]
    fn rejects_stale_snapshot_and_over_budget_plan() {
        let (mut cached, mut request) = generation_fixture();
        cached.inserted = Instant::now() - PLAN_MAX_AGE;
        assert_eq!(
            verified_plan(Some(&cached), &request.plan, Utc::now())
                .unwrap_err()
                .status,
            StatusCode::CONFLICT
        );
        cached.inserted = Instant::now();
        request.plan.settings.total_limit = 1;
        let calendar = Calendar::new(request.plan.range).unwrap();
        request.plan = build_plan(
            &calendar,
            &request.plan.target,
            &cached.snapshot,
            request.plan.settings,
        )
        .unwrap();
        assert_eq!(
            verified_plan(Some(&cached), &request.plan, Utc::now())
                .unwrap_err()
                .body
                .code,
            "invalid_plan"
        );
    }

    #[tokio::test]
    async fn generation_requires_confirmation_credentials_and_available_worker() {
        let (cached, mut request) = generation_fixture();
        let state = AppState::new(None).unwrap();
        request.confirmed = false;
        assert_eq!(
            generate(State(state.clone()), Ok(Json(request)))
                .await
                .unwrap_err()
                .body
                .code,
            "confirmation_required"
        );
        let (_, request) = generation_fixture();
        assert_eq!(
            generate(State(state), Ok(Json(request)))
                .await
                .unwrap_err()
                .body
                .code,
            "not_configured"
        );
        let state = AppState::new(Some("test-credential".into())).unwrap();
        let (_, mut request) = generation_fixture();
        request.plan = build_plan(
            &Calendar::new(request.plan.range).unwrap(),
            &request.plan.target,
            &cached.snapshot,
            request.plan.settings,
        )
        .unwrap();
        *state.0.cache.lock().await = Some(cached);
        let _permit = state.0.generation.acquire().await.unwrap();
        assert_eq!(
            generate(State(state.clone()), Ok(Json(request)))
                .await
                .unwrap_err()
                .body
                .code,
            "generation_busy"
        );
    }

    #[tokio::test]
    async fn generation_returns_verified_bundle_as_attachment() {
        let (cached, request) = generation_fixture();
        let state = AppState::new(Some("test-credential".into())).unwrap();
        *state.0.cache.lock().await = Some(cached);
        let response = generate(State(state), Ok(Json(request))).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "application/octet-stream"
        );
        assert_eq!(
            response.headers()[header::CONTENT_DISPOSITION],
            "attachment; filename=\"pixel-studio-artwork.bundle\""
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let body = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap();
        assert!(body.starts_with(b"# v2 git bundle") || body.starts_with(b"# v3 git bundle"));
    }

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
