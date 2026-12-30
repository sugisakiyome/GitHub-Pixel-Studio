//! Local GitHub integration and verified Git bundle export for the WASM editor.

#[cfg(feature = "embed")]
mod assets;
pub mod auth;
mod github_api;
mod launch;
mod publish;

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
use std::sync::Mutex as StdMutex;
use std::{
    env,
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{Mutex, Semaphore};
use tower_http::services::ServeDir;

const CACHE_TTL: Duration = Duration::from_secs(60);
const PLAN_MAX_AGE: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Local,
    SelfHost,
    Demo,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::SelfHost => "selfhost",
            Self::Demo => "demo",
        }
    }

    pub fn allows_public_bind(self) -> bool {
        !matches!(self, Self::Local)
    }

    pub fn from_env() -> Option<Self> {
        let value = env::var("PIXEL_STUDIO_MODE").ok()?;
        match value.trim().to_ascii_lowercase().as_str() {
            "local" => Some(Self::Local),
            "selfhost" | "self-host" | "self_host" => Some(Self::SelfHost),
            "demo" => Some(Self::Demo),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct AppState(Arc<Inner>);
struct Inner {
    mode: Mode,
    client: reqwest::Client,
    token: StdMutex<Option<auth::Session>>,
    login: StdMutex<Option<String>>,
    cache: Mutex<Option<Cached>>,
    requests: Semaphore,
    generation: Arc<Semaphore>,
    git_version: Option<String>,
    desktop: bool,
    client_id: Option<String>,
    token_store: Option<Arc<dyn auth::TokenStore>>,
    device_login: Mutex<Option<auth::DeviceSession>>,
    prepared: Mutex<Option<Prepared>>,
    login_base: String,
    api_base: String,
}

struct Prepared {
    id: String,
    bundle: Vec<u8>,
    commits: u64,
    login: String,
    inserted: Instant,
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
    pub fn new(token: Option<String>) -> Result<Self, reqwest::Error> {
        Self::server(token, Mode::Local)
    }

    pub fn server(token: Option<String>, mode: Mode) -> Result<Self, reqwest::Error> {
        Self::build(token.map(auth::Session::legacy), mode, None, None)
    }

    pub fn desktop(
        token_store: Arc<dyn auth::TokenStore>,
        client_id: Option<String>,
    ) -> Result<Self, reqwest::Error> {
        let token = token_store
            .load()
            .and_then(|value| auth::Session::restore(value, client_id.as_deref()));
        Self::build(token, Mode::Local, Some(token_store), client_id)
    }

    fn build(
        token: Option<auth::Session>,
        mode: Mode,
        token_store: Option<Arc<dyn auth::TokenStore>>,
        client_id: Option<String>,
    ) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("GitHub-Pixel-Studio/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self(Arc::new(Inner {
            client,
            login: StdMutex::new(token.as_ref().and_then(|saved| saved.login.clone())),
            token: StdMutex::new(token),
            cache: Mutex::new(None),
            requests: Semaphore::new(2),
            generation: Arc::new(Semaphore::new(1)),
            git_version: launch::git_version(),
            mode,
            desktop: token_store.is_some(),
            client_id,
            token_store,
            device_login: Mutex::new(None),
            prepared: Mutex::new(None),
            login_base: "https://github.com".into(),
            api_base: "https://api.github.com".into(),
        })))
    }

    fn token(&self) -> Option<String> {
        self.0
            .token
            .lock()
            .ok()
            .and_then(|token| token.as_ref().map(|s| s.access_token.clone()))
    }

    fn set_session(&self, token: Option<auth::Session>) {
        let login = token.as_ref().and_then(|s| s.login.clone());
        if let Ok(mut current) = self.0.token.lock() {
            *current = token;
        }
        if let Ok(mut current) = self.0.login.lock() {
            *current = login;
        }
        if let Ok(mut cache) = self.0.cache.try_lock() {
            *cache = None;
        }
        if let Ok(mut prepared) = self.0.prepared.try_lock() {
            *prepared = None;
        }
    }

    fn save_session(&self, session: &auth::Session) -> Result<(), Failure> {
        if let Some(store) = &self.0.token_store {
            let data = serde_json::to_string(session).map_err(|_| {
                Failure::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "token_store",
                    "Could not encode GitHub credentials.",
                )
            })?;
            store.save(&data).map_err(|error| {
                Failure::new(StatusCode::INTERNAL_SERVER_ERROR, "token_store", &error)
            })?;
        }
        Ok(())
    }

    // Serialize refresh, logout and device-flow completion. Refresh tokens rotate.
    async fn renew(&self) -> Result<(), Failure> {
        if !self.0.desktop {
            return Ok(());
        }
        let _guard = self.0.device_login.lock().await;
        let Some(saved) = self.0.token.lock().ok().and_then(|v| v.clone()) else {
            return Ok(());
        };
        if !saved
            .expires_at
            .is_some_and(|t| t <= Utc::now().timestamp() + 30)
        {
            return Ok(());
        }
        match auth::refresh(&self.0.client, &self.0.login_base, &saved).await {
            Ok(next) => {
                let result = self.save_session(&next);
                if let Ok(mut current) = self.0.token.lock() {
                    *current = Some(next);
                }
                result
            }
            Err(auth::DeviceError::Expired | auth::DeviceError::Denied) => {
                self.expire();
                Err(FetchError::Unauthorized.into())
            }
            Err(_) => Err(Failure::new(
                StatusCode::BAD_GATEWAY,
                "github_unavailable",
                "Could not refresh GitHub access. Check the connection and retry.",
            )),
        }
    }
    fn expire(&self) {
        if let Some(store) = &self.0.token_store {
            let _ = store.clear();
            self.set_session(None);
        }
    }
}

#[derive(Serialize)]
pub struct Status {
    product: &'static str,
    version: &'static str,
    portable: bool,
    mode: Mode,
    desktop: bool,
    git_version: Option<String>,
    configured: bool,
    login: Option<String>,
    client_id_configured: bool,
}

impl AppState {
    pub fn status(&self) -> Status {
        Status {
            product: "GitHub Pixel Studio",
            version: env!("CARGO_PKG_VERSION"),
            portable: cfg!(feature = "portable"),
            mode: self.0.mode,
            desktop: self.0.desktop,
            git_version: self.0.git_version.clone(),
            configured: self.token().is_some(),
            login: self.0.login.lock().ok().and_then(|login| login.clone()),
            client_id_configured: self.0.client_id.is_some(),
        }
    }

    pub fn status_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(&self.status())
    }

    pub fn configured(&self) -> bool {
        self.token().is_some()
    }

    pub fn git_available(&self) -> bool {
        self.0.git_version.is_some()
    }
}

async fn status(State(state): State<AppState>) -> impl IntoResponse {
    let _ = state.renew().await;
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
    state.renew().await?;
    let token = state.token().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            if state.0.desktop {
                "Sign in with GitHub in the desktop app before fetching contributions."
            } else {
                "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it."
            },
        )
    })?;
    let token = token.as_str();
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
    let fetched = github_api::fetch_at(
        &state.0.client,
        &format!("{}/graphql", state.0.api_base.trim_end_matches('/')),
        token,
        request.start,
        request.end,
        through,
    )
    .await;
    let _guard = state.0.device_login.lock().await;
    if state.token().as_deref() != Some(token) {
        return Err(stale_plan());
    }
    if matches!(fetched, Err(FetchError::Unauthorized)) {
        state.expire();
    }
    let snapshot = fetched?;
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
    if state.token().is_none() {
        return Err(Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            if state.0.desktop {
                "Sign in with GitHub in the desktop app before generating a repository."
            } else {
                "Start the local backend with --use-gh or set GITHUB_TOKEN before launching it."
            },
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

fn desktop_only(state: &AppState) -> Result<(), Failure> {
    if state.0.desktop {
        Ok(())
    } else {
        Err(Failure::new(
            StatusCode::NOT_FOUND,
            "desktop_only",
            "This operation is available in the Tauri desktop app.",
        ))
    }
}

async fn login_start(State(state): State<AppState>) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    let client_id = state.0.client_id.as_deref().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "client_id_required",
            auth::DeviceError::MissingClientId.message(),
        )
    })?;
    let session = auth::start_device_login(&state.0.client, &state.0.login_base, client_id)
        .await
        .map_err(|error| Failure::new(StatusCode::BAD_GATEWAY, error.code(), error.message()))?;
    let view = auth::session_view(&session);
    *state.0.device_login.lock().await = Some(session);
    let _ = launch::open_github_device();
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(view)))
}

#[derive(Serialize)]
struct LoginPoll {
    status: &'static str,
    login: Option<String>,
    interval: Option<u64>,
}

async fn login_poll(State(state): State<AppState>) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    let client_id = state.0.client_id.clone().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "client_id_required",
            auth::DeviceError::MissingClientId.message(),
        )
    })?;
    let session = state.0.device_login.lock().await.clone().ok_or_else(|| {
        Failure::new(
            StatusCode::BAD_REQUEST,
            "login_not_started",
            "Start GitHub sign-in before polling for authorization.",
        )
    })?;
    match auth::poll_device_login(&state.0.client, &state.0.login_base, &client_id, &session).await
    {
        Ok(mut token) => {
            let login =
                publish::fetch_login(&state.0.client, &state.0.api_base, &token.access_token)
                    .await
                    .map_err(|error| {
                        Failure::new(StatusCode::BAD_GATEWAY, error.code(), &error.message())
                    })?;
            let mut pending = state.0.device_login.lock().await;
            if pending
                .as_ref()
                .is_none_or(|s| s.device_code != session.device_code)
            {
                return Err(stale_plan());
            }
            token.login = Some(login.clone());
            state.save_session(&token)?;
            state.set_session(Some(token));
            *pending = None;
            Ok((
                [(header::CACHE_CONTROL, "no-store")],
                Json(LoginPoll {
                    status: "authorized",
                    login: Some(login),
                    interval: None,
                }),
            ))
        }
        Err(auth::DeviceError::Pending) => Ok((
            [(header::CACHE_CONTROL, "no-store")],
            Json(LoginPoll {
                status: "pending",
                login: None,
                interval: Some(session.interval.as_secs()),
            }),
        )),
        Err(auth::DeviceError::SlowDown) => Ok((
            [(header::CACHE_CONTROL, "no-store")],
            Json(LoginPoll {
                status: "pending",
                login: None,
                interval: Some(session.interval.as_secs() + 5),
            }),
        )),
        Err(error) => {
            if matches!(
                error,
                auth::DeviceError::Denied | auth::DeviceError::Expired
            ) {
                *state.0.device_login.lock().await = None;
            }
            Err(Failure::new(
                StatusCode::BAD_REQUEST,
                error.code(),
                error.message(),
            ))
        }
    }
}

async fn login_cancel(State(state): State<AppState>) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    *state.0.device_login.lock().await = None;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(serde_json::json!({ "status": "cancelled" })),
    ))
}

async fn logout(State(state): State<AppState>) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    let mut pending = state.0.device_login.lock().await;
    if let Some(store) = &state.0.token_store {
        store.clear().map_err(|error| {
            Failure::new(StatusCode::INTERNAL_SERVER_ERROR, "token_store", &error)
        })?;
    }
    state.set_session(None);
    *pending = None;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(serde_json::json!({ "status": "signed_out" })),
    ))
}

async fn list_repos(State(state): State<AppState>) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    state.renew().await?;
    let token = state.token().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            "Sign in with GitHub before listing repositories.",
        )
    })?;
    let login = current_login(&state, &token).await?;
    let repos = publish::list_owned_repos(&state.0.client, &state.0.api_base, &token, &login)
        .await
        .map_err(|error| Failure::new(StatusCode::BAD_GATEWAY, error.code(), &error.message()))?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(repos)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateRepoRequest {
    name: String,
    #[serde(default)]
    private: bool,
}

async fn create_repo(
    State(state): State<AppState>,
    body: Result<Json<CreateRepoRequest>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    let Json(request) = body.map_err(|_| {
        Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_repository",
            "Expected a repository name and visibility.",
        )
    })?;
    state.renew().await?;
    let token = state.token().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            "Sign in with GitHub before creating a repository.",
        )
    })?;
    let login = current_login(&state, &token).await?;
    let repo = publish::create_owned_repo(
        &state.0.client,
        &state.0.api_base,
        &token,
        &login,
        request.name.trim(),
        request.private,
    )
    .await
    .map_err(|error| Failure::new(StatusCode::BAD_REQUEST, error.code(), &error.message()))?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(repo)))
}

async fn current_login(state: &AppState, token: &str) -> Result<String, Failure> {
    if let Some(login) = state.0.login.lock().ok().and_then(|login| login.clone()) {
        return Ok(login);
    }
    let login = publish::fetch_login(&state.0.client, &state.0.api_base, token)
        .await
        .map_err(|error| Failure::new(StatusCode::BAD_GATEWAY, error.code(), &error.message()))?;
    if let Ok(mut current) = state.0.login.lock() {
        *current = Some(login.clone());
    }
    Ok(login)
}

#[derive(Serialize)]
struct PrepareResponse {
    generation_id: String,
    commits: u64,
    login: String,
}

async fn prepare(
    State(state): State<AppState>,
    body: Result<Json<GenerateRequest>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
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
    state.renew().await?;
    let token = state.token().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            "Sign in with GitHub before generating a repository.",
        )
    })?;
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
    let login = current_login(&state, &token).await?;
    let permit = Arc::clone(&state.0.generation)
        .try_acquire_owned()
        .map_err(|_| {
            Failure::new(
                StatusCode::TOO_MANY_REQUESTS,
                "generation_busy",
                "A Git repository is already being generated. Retry shortly.",
            )
        })?;
    let author = request.author;
    let commits = plan.summary.requested_commits;
    let bytes = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        generate_bundle(&plan, &author, now, &env::temp_dir())
    })
    .await
    .map_err(|_| {
        Failure::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "generation_failed",
            "Git repository generation failed.",
        )
    })?
    .map_err(|error| {
        eprintln!("Git bundle generation failed: {error}");
        Failure::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "generation_failed",
            "Git repository generation or verification failed. Check that Git is installed.",
        )
    })?;
    let id = format!(
        "{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default()
    );
    *state.0.prepared.lock().await = Some(Prepared {
        id: id.clone(),
        bundle: bytes,
        commits,
        login: login.clone(),
        inserted: Instant::now(),
    });
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(PrepareResponse {
            generation_id: id,
            commits,
            login,
        }),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PublishRequest {
    generation_id: String,
    owner: String,
    name: String,
    branch: String,
    confirmed: bool,
    #[serde(default)]
    create: bool,
    #[serde(default)]
    private: bool,
}

#[derive(Serialize)]
struct PublishResponse {
    transport: &'static str,
    owner: String,
    name: String,
    branch: String,
    html_url: String,
    commits: u64,
}

async fn publish_repo(
    State(state): State<AppState>,
    body: Result<Json<PublishRequest>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    desktop_only(&state)?;
    let Json(request) = body.map_err(|_| {
        Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "Expected the target repository, branch and explicit push confirmation.",
        )
    })?;
    if !request.confirmed {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "push_confirmation_required",
            "Confirm the target repository and branch before pushing.",
        ));
    }
    if request.branch != "main" {
        return Err(Failure::new(
            StatusCode::BAD_REQUEST,
            "invalid_branch",
            "The desktop app pushes only to the main branch.",
        ));
    }
    state.renew().await?;
    let token = state.token().ok_or_else(|| {
        Failure::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_configured",
            "Sign in with GitHub before pushing.",
        )
    })?;
    {
        let cache = state.0.cache.lock().await;
        if cache
            .as_ref()
            .is_none_or(|cached| cached.inserted.elapsed() >= PLAN_MAX_AGE)
        {
            return Err(stale_plan());
        }
    }
    let login = current_login(&state, &token).await?;
    if !request.owner.eq_ignore_ascii_case(&login) {
        return Err(Failure::new(
            StatusCode::FORBIDDEN,
            "forbidden_remote",
            "Push only to a repository owned by the signed-in GitHub account.",
        ));
    }
    let prepared = {
        let prepared = state.0.prepared.lock().await;
        let Some(prepared) = prepared.as_ref() else {
            return Err(Failure::new(
                StatusCode::CONFLICT,
                "generation_required",
                "Generate and verify the Git history before pushing.",
            ));
        };
        if prepared.id != request.generation_id || prepared.inserted.elapsed() >= PLAN_MAX_AGE {
            return Err(Failure::new(
                StatusCode::CONFLICT,
                "stale_plan",
                "The generated history is outdated. Review the plan and generate again.",
            ));
        }
        if !prepared.login.eq_ignore_ascii_case(&login) {
            return Err(stale_plan());
        }
        (
            prepared.bundle.clone(),
            prepared.commits,
            prepared.login.clone(),
        )
    };
    let _publishing = state.0.generation.try_acquire().map_err(|_| {
        Failure::new(
            StatusCode::CONFLICT,
            "generation_busy",
            "A generation or publish operation is already running.",
        )
    })?;
    if request.create {
        publish::create_owned_repo(
            &state.0.client,
            &state.0.api_base,
            &token,
            &login,
            request.name.trim(),
            request.private,
        )
        .await
        .map_err(|error| Failure::new(StatusCode::BAD_REQUEST, error.code(), &error.message()))?;
    }
    let remote = publish::github_remote(&login, request.name.trim())
        .map_err(|error| Failure::new(StatusCode::BAD_REQUEST, error.code(), &error.message()))?;
    publish::assert_github_remote(&remote, &login, request.name.trim())
        .map_err(|error| Failure::new(StatusCode::FORBIDDEN, error.code(), &error.message()))?;
    let transport = publish::publish_history(
        &state.0.client,
        &state.0.api_base,
        &token,
        &login,
        request.name.trim(),
        prepared.0,
    )
    .await
    .map_err(|error| {
        Failure::new(
            StatusCode::BAD_GATEWAY,
            if request.create {
                "created_push_failed"
            } else {
                error.code()
            },
            &error.message(),
        )
    })?;
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(PublishResponse {
            transport,
            html_url: format!("https://github.com/{login}/{}", request.name),
            owner: login,
            name: request.name,
            branch: "main".into(),
            commits: prepared.1,
        }),
    ))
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

fn public_request(headers: &HeaderMap) -> bool {
    if headers
        .get("sec-fetch-site")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|site| site == "cross-site")
    {
        return false;
    }
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let Ok(authority) = host.parse::<axum::http::uri::Authority>() else {
        return false;
    };
    if let Some(origin) = headers.get(header::ORIGIN) {
        let Some(uri) = origin
            .to_str()
            .ok()
            .and_then(|value| value.parse::<Uri>().ok())
        else {
            return false;
        };
        if !matches!(uri.scheme_str(), Some("http") | Some("https")) {
            return false;
        }
        let Some(origin_authority) = uri.authority() else {
            return false;
        };
        if origin_authority != &authority {
            return false;
        }
    }
    true
}

fn request_allowed(headers: &HeaderMap, mode: Mode) -> bool {
    if mode.allows_public_bind() {
        public_request(headers)
    } else {
        local_request(headers)
    }
}

async fn api_guard(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if !request_allowed(request.headers(), state.0.mode) {
        let message = if state.0.mode.allows_public_bind() {
            "The GitHub API is accessible only from the studio origin."
        } else {
            "The local GitHub API is accessible only from its localhost origin."
        };
        return Failure::new(StatusCode::FORBIDDEN, "local_only", message).into_response();
    }
    next.run(request).await
}

pub use launch::{existing_studio, open_browser};

pub fn api_router(state: AppState) -> Router {
    let router = Router::new()
        .route("/api/github/status", get(status))
        .route("/api/github/calendar", get(calendar))
        .route("/api/git/generate", post(generate));
    let router = if state.0.desktop {
        router
            .route("/api/github/login/start", post(login_start))
            .route("/api/github/login/poll", get(login_poll))
            .route("/api/github/login/cancel", post(login_cancel))
            .route("/api/github/logout", post(logout))
            .route("/api/github/repos", get(list_repos).post(create_repo))
            .route("/api/git/prepare", post(prepare))
            .route("/api/git/publish", post(publish_repo))
    } else {
        router
    };
    router
        .route_layer(middleware::from_fn_with_state(state.clone(), api_guard))
        .with_state(state)
}

pub fn serve_editor(api: Router, directory: Option<PathBuf>) -> Router {
    match directory {
        Some(dist) => api.fallback_service(ServeDir::new(dist)),
        #[cfg(feature = "embed")]
        None => api.fallback_service(assets::router()),
        #[cfg(not(feature = "embed"))]
        None => unreachable!("source builds always have an external frontend"),
    }
}

pub async fn bind_loopback(
    preferred: SocketAddr,
) -> Result<(tokio::net::TcpListener, SocketAddr), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(preferred).await?;
    let addr = listener.local_addr()?;
    Ok((listener, addr))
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
    use std::process::Command;

    #[test]
    fn status_reports_capabilities_without_credentials() {
        let mut state = AppState::new(Some("never-expose-this-token".into())).unwrap();
        Arc::get_mut(&mut state.0).unwrap().git_version = None;
        let value = serde_json::to_value(state.status()).unwrap();
        assert_eq!(value["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(value["mode"], "local");
        assert_eq!(value["product"], "GitHub Pixel Studio");
        assert_eq!(value["portable"], cfg!(feature = "portable"));
        assert_eq!(value["desktop"], false);
        assert_eq!(value["configured"], true);
        assert!(value["git_version"].is_null());
        assert!(!value.to_string().contains("never-expose-this-token"));
    }

    #[test]
    fn public_request_allows_same_host_https_origin() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, "studio.example".parse().unwrap());
        headers.insert(header::ORIGIN, "https://studio.example".parse().unwrap());
        assert!(request_allowed(&headers, Mode::Demo));
        headers.insert(
            header::ORIGIN,
            "https://studio.example:8080".parse().unwrap(),
        );
        assert!(!request_allowed(&headers, Mode::SelfHost));
        headers.insert(header::ORIGIN, "https://evil.example".parse().unwrap());
        assert!(!request_allowed(&headers, Mode::Demo));
        assert!(!request_allowed(&headers, Mode::Local));
    }

    #[tokio::test]
    async fn hosted_modes_never_register_desktop_account_or_publish_routes() {
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        for mode in [Mode::Demo, Mode::SelfHost] {
            let state = AppState::server(None, mode).unwrap();
            let app = api_router(state);
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
            let status = format!("http://{address}/api/github/status");
            let response = client.get(&status).send().await.unwrap();
            let body: serde_json::Value =
                response.error_for_status().unwrap().json().await.unwrap();
            assert_eq!(body["mode"], mode.as_str());
            assert_eq!(body["desktop"], false);
            assert_eq!(body["configured"], false);
            let denied = client
                .get(&status)
                .header(header::ORIGIN, "https://other.example")
                .send()
                .await
                .unwrap();
            assert_eq!(denied.status(), StatusCode::FORBIDDEN);
            for route in [
                "github/login/start",
                "github/repos",
                "git/prepare",
                "git/publish",
            ] {
                let response = client
                    .post(format!("http://{address}/api/{route}"))
                    .send()
                    .await
                    .unwrap();
                assert_eq!(response.status(), StatusCode::NOT_FOUND, "{mode:?} {route}");
            }
            server.abort();
        }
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
            .route_layer(middleware::from_fn_with_state(state.clone(), api_guard))
            .with_state(state);
        let app = serve_editor(app, (!cfg!(feature = "embed")).then_some(dist));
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

    #[test]
    fn desktop_status_never_exposes_tokens_or_cli_login() {
        let store = Arc::new(auth::MemoryTokenStore::new(Some(
            "desktop-secret-token".into(),
        )));
        let state = AppState::desktop(store, None).unwrap();
        let value = serde_json::to_value(state.status()).unwrap();
        assert_eq!(value["desktop"], true);
        assert_eq!(value["mode"], "local");
        assert_eq!(value["configured"], true);
        assert_eq!(value["client_id_configured"], false);
        assert!(!value.to_string().contains("desktop-secret-token"));
    }

    #[tokio::test]
    async fn saved_session_restores_identity_and_logout_clears_it() {
        let store = Arc::new(auth::MemoryTokenStore::new(None));
        let state = AppState::desktop(store.clone(), Some("app".into())).unwrap();
        let mut session = auth::Session::legacy("fake-access".into());
        session.login = Some("artist".into());
        session.client_id = Some("app".into());
        session.refresh_token = Some("fake-refresh".into());
        state.save_session(&session).unwrap();
        drop(state);
        let reopen = || AppState::desktop(store.clone(), Some("app".into())).unwrap();
        let state = reopen();
        assert_eq!(state.status().login.as_deref(), Some("artist"));
        assert!(state.configured());
        assert!(!state.status_json().unwrap().contains("fake-"));
        assert!(
            !AppState::desktop(store.clone(), Some("other".into()))
                .unwrap()
                .configured()
        );
        let _ = logout(State(state)).await.unwrap();
        assert!(!reopen().configured());
    }

    #[tokio::test]
    async fn refresh_rotates_once_survives_offline_and_clears_on_rejection() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let router=Router::new().route("/login/oauth/access_token",post(move |body:String|{
            let counter=counter.clone();
            async move{
                assert!(body.contains("client_id=app&grant_type=refresh_token&refresh_token="));
                assert!(!body.contains("client_secret"));
                match counter.fetch_add(1,Ordering::SeqCst){
                    0=>(StatusCode::SERVICE_UNAVAILABLE,Json(serde_json::json!({}))),
                    1=>{
                        assert!(body.ends_with("one"));
                        (StatusCode::OK,Json(serde_json::json!({"access_token":"new","expires_in":3600,"refresh_token":"two"})))
                    }
                    _=>{
                        assert!(body.ends_with("two"));
                        (StatusCode::BAD_REQUEST,Json(serde_json::json!({"error":"bad_refresh_token"})))
                    }
                }
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        let store = Arc::new(auth::MemoryTokenStore::new(None));
        let reopen = || {
            let mut state = AppState::desktop(store.clone(), Some("app".into())).unwrap();
            Arc::get_mut(&mut state.0).unwrap().login_base = base.clone();
            state
        };
        let mut saved = auth::Session::legacy("old".into());
        saved.login = Some("artist".into());
        saved.client_id = Some("app".into());
        saved.refresh_token = Some("one".into());
        saved.expires_at = Some(1);
        reopen().save_session(&saved).unwrap();
        assert!(reopen().renew().await.is_err());
        let state = reopen();
        assert_eq!(state.token().as_deref(), Some("old"));
        let (a, b) = tokio::join!(state.renew(), state.renew());
        a.unwrap();
        b.unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        let state = reopen();
        assert_eq!(state.token().as_deref(), Some("new"));
        state.0.token.lock().unwrap().as_mut().unwrap().expires_at = Some(1);
        assert_eq!(
            state.renew().await.unwrap_err().status,
            StatusCode::UNAUTHORIZED
        );
        assert!(!state.configured());
        assert!(!reopen().configured());
        server.abort();
    }

    #[tokio::test]
    async fn desktop_login_requires_a_configured_client_id() {
        let store = Arc::new(auth::MemoryTokenStore::new(None));
        let state = AppState::desktop(store, None).unwrap();
        let error = login_start(State(state))
            .await
            .err()
            .expect("missing client id");
        assert_eq!(error.body.code, "client_id_required");
    }

    #[tokio::test]
    #[ignore = "requests a real GitHub device code, never authorizes an account"]
    #[cfg(feature = "desktop")]
    async fn desktop_device_login_connectivity() {
        let id = std::env::var("GITHUB_PIXEL_STUDIO_CLIENT_ID").unwrap();
        let state = AppState::desktop(
            Arc::new(auth::MemoryTokenStore::new(None)),
            Some(id.clone()),
        )
        .unwrap();
        let session = auth::start_device_login(&state.0.client, &state.0.login_base, &id)
            .await
            .unwrap();
        assert_eq!(session.verification_uri, "https://github.com/login/device");
        assert!(!session.user_code.is_empty());
    }

    #[tokio::test]
    async fn publish_requires_explicit_confirmation_and_main_branch() {
        let store = Arc::new(auth::MemoryTokenStore::new(Some("token".into())));
        let state = AppState::desktop(store, Some("Iv1.public".into())).unwrap();
        let denied = publish_repo(
            State(state.clone()),
            Ok(Json(PublishRequest {
                generation_id: "1".into(),
                owner: "example".into(),
                name: "pixel-artwork".into(),
                branch: "main".into(),
                confirmed: false,
                create: true,
                private: true,
            })),
        )
        .await
        .err()
        .expect("confirmation required");
        assert_eq!(denied.body.code, "push_confirmation_required");
        let branch = publish_repo(
            State(state),
            Ok(Json(PublishRequest {
                generation_id: "1".into(),
                owner: "example".into(),
                name: "pixel-artwork".into(),
                branch: "gh-pages".into(),
                confirmed: true,
                create: false,
                private: false,
            })),
        )
        .await
        .err()
        .expect("main branch required");
        assert_eq!(branch.body.code, "invalid_branch");
    }
}
