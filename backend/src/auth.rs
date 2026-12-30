//! GitHub device-flow login and machine-local token storage for the desktop app.

use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};

const DEVICE_SCOPE: &str = "repo read:user";
#[cfg(all(feature = "desktop", windows))]
const KEYRING_SERVICE: &str = "GitHub Pixel Studio";
#[cfg(all(feature = "desktop", windows))]
const KEYRING_USER: &str = "github.com";

#[derive(Clone, Debug, Serialize)]
pub struct DeviceLoginView {
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Clone, Debug)]
pub struct DeviceSession {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub interval: Duration,
    pub expires_at: Instant,
}

#[derive(Debug)]
pub enum DeviceError {
    MissingClientId,
    Unavailable,
    Denied,
    Expired,
    Pending,
    SlowDown,
    InvalidResponse,
}

impl DeviceError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingClientId => "client_id_required",
            Self::Unavailable => "github_unavailable",
            Self::Denied => "github_login_denied",
            Self::Expired => "github_login_expired",
            Self::Pending => "authorization_pending",
            Self::SlowDown => "slow_down",
            Self::InvalidResponse => "github_response",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::MissingClientId => {
                "Register a GitHub OAuth App with Device Flow enabled and set GITHUB_PIXEL_STUDIO_CLIENT_ID or the desktop oauth.json client_id."
            }
            Self::Unavailable => "GitHub login could not be reached. Check the network and retry.",
            Self::Denied => {
                "GitHub login was denied. Start sign-in again if you still want to connect."
            }
            Self::Expired => "The GitHub login code expired. Start sign-in again.",
            Self::Pending => "Waiting for GitHub authorization.",
            Self::SlowDown => "GitHub asked the app to slow down. Retry shortly.",
            Self::InvalidResponse => "GitHub returned an invalid login response.",
        }
    }
}

#[derive(Deserialize)]
struct DeviceCodeResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    #[serde(default = "default_interval")]
    interval: u64,
}

fn default_interval() -> u64 {
    5
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    expires_in: Option<u64>,
    refresh_token: Option<String>,
    error: Option<String>,
}

// Never derive Debug: this value includes both access and refresh credentials.
#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub login: Option<String>,
    pub client_id: Option<String>,
    pub expires_at: Option<i64>,
    pub refresh_token: Option<String>,
}

impl Session {
    pub fn legacy(access_token: String) -> Self {
        Self {
            access_token,
            login: None,
            client_id: None,
            expires_at: None,
            refresh_token: None,
        }
    }
    pub fn restore(value: String, client_id: Option<&str>) -> Option<Self> {
        if value.trim().is_empty() {
            return None;
        }
        if !value.trim_start().starts_with('{') {
            return Some(Self::legacy(value));
        }
        let saved: Self = serde_json::from_str(&value).ok()?;
        (!saved.access_token.trim().is_empty() && saved.client_id.as_deref() == client_id)
            .then_some(saved)
    }
}

pub async fn refresh(
    client: &reqwest::Client,
    base: &str,
    session: &Session,
) -> Result<Session, DeviceError> {
    let id = session.client_id.as_deref().ok_or(DeviceError::Expired)?;
    let refresh = session
        .refresh_token
        .as_deref()
        .ok_or(DeviceError::Expired)?;
    let response = client
        .post(format!(
            "{}/login/oauth/access_token",
            base.trim_end_matches('/')
        ))
        .header("Accept", "application/json")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "client_id={}&grant_type=refresh_token&refresh_token={}",
            urlencoding_lite(id),
            urlencoding_lite(refresh)
        ))
        .send()
        .await
        .map_err(|_| DeviceError::Unavailable)?;
    if response.status().is_server_error() {
        return Err(DeviceError::Unavailable);
    }
    let mut next = decode_token(response, id).await?;
    next.login = session.login.clone();
    Ok(next)
}

pub trait TokenStore: Send + Sync {
    fn load(&self) -> Option<String>;
    fn save(&self, token: &str) -> Result<(), String>;
    fn clear(&self) -> Result<(), String>;
}

pub struct MemoryTokenStore {
    token: Mutex<Option<String>>,
}

impl MemoryTokenStore {
    pub fn new(token: Option<String>) -> Self {
        Self {
            token: Mutex::new(token),
        }
    }
}

impl TokenStore for MemoryTokenStore {
    fn load(&self) -> Option<String> {
        self.token.lock().ok().and_then(|token| token.clone())
    }

    fn save(&self, token: &str) -> Result<(), String> {
        *self
            .token
            .lock()
            .map_err(|_| "Token store lock failed.".to_string())? = Some(token.to_owned());
        Ok(())
    }

    fn clear(&self) -> Result<(), String> {
        *self
            .token
            .lock()
            .map_err(|_| "Token store lock failed.".to_string())? = None;
        Ok(())
    }
}

#[cfg(feature = "desktop")]
pub struct OsTokenStore {
    fallback: PathBuf,
}

#[cfg(feature = "desktop")]
impl OsTokenStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            fallback: config_dir.join("credentials"),
        }
    }
}

#[cfg(feature = "desktop")]
impl TokenStore for OsTokenStore {
    fn load(&self) -> Option<String> {
        #[cfg(windows)]
        if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
            && let Ok(token) = entry.get_password()
            && !token.trim().is_empty()
        {
            return Some(token);
        }
        read_restricted_file(&self.fallback)
    }

    fn save(&self, token: &str) -> Result<(), String> {
        #[cfg(windows)]
        {
            if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
                && entry.set_password(token).is_ok()
            {
                let _ = fs::remove_file(&self.fallback);
                return Ok(());
            }
            Err("Could not save the session to Windows Credential Manager.".into())
        }
        #[cfg(not(windows))]
        write_restricted_file(&self.fallback, token)
    }

    fn clear(&self) -> Result<(), String> {
        #[cfg(windows)]
        {
            let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
                .map_err(|_| "Cannot open Windows Credential Manager.")?;
            if !matches!(
                entry.delete_credential(),
                Ok(()) | Err(keyring::Error::NoEntry)
            ) {
                return Err("Could not remove the saved GitHub session.".into());
            }
        }
        match fs::remove_file(&self.fallback) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

#[cfg(any(feature = "desktop", test))]
fn read_restricted_file(path: &Path) -> Option<String> {
    let token = fs::read_to_string(path).ok()?;
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_owned())
}

#[cfg(any(all(feature = "desktop", not(windows)), test))]
fn write_restricted_file(path: &Path, token: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).truncate(true).create(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    use std::io::Write;
    let mut file = options.open(path).map_err(|error| error.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|error| error.to_string())?;
    }
    file.write_all(token.as_bytes())
        .map_err(|error| error.to_string())
}

pub fn config_dir() -> PathBuf {
    #[cfg(feature = "desktop")]
    {
        dirs::config_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("github-pixel-studio")
    }
    #[cfg(not(feature = "desktop"))]
    {
        std::env::temp_dir().join("github-pixel-studio")
    }
}

pub fn load_client_id(config_dir: &Path) -> Option<String> {
    if let Ok(value) = std::env::var("GITHUB_PIXEL_STUDIO_CLIENT_ID") {
        let value = value.trim().to_owned();
        if !value.is_empty() {
            return Some(value);
        }
    }
    for candidate in [
        config_dir.join("oauth.json"),
        std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|dir| dir.join("oauth.json")))
            .unwrap_or_default(),
    ] {
        if let Ok(bytes) = fs::read(&candidate)
            && let Ok(value) = serde_json::from_slice::<OauthConfig>(&bytes)
        {
            let client_id = value.client_id.trim().to_owned();
            if !client_id.is_empty() {
                return Some(client_id);
            }
        }
    }
    None
}

#[derive(Deserialize)]
struct OauthConfig {
    client_id: String,
}

pub async fn start_device_login(
    client: &reqwest::Client,
    login_base: &str,
    client_id: &str,
) -> Result<DeviceSession, DeviceError> {
    let response = client
        .post(format!(
            "{}/login/device/code",
            login_base.trim_end_matches('/')
        ))
        .header("Accept", "application/json")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "client_id={}&scope={}",
            urlencoding_lite(client_id),
            urlencoding_lite(DEVICE_SCOPE)
        ))
        .send()
        .await
        .map_err(|_| DeviceError::Unavailable)?;
    if !response.status().is_success() {
        return Err(DeviceError::Unavailable);
    }
    let body: DeviceCodeResponse = response
        .json()
        .await
        .map_err(|_| DeviceError::InvalidResponse)?;
    if body.device_code.is_empty()
        || body.user_code.is_empty()
        || !body.verification_uri.starts_with("https://github.com/")
            && !body.verification_uri.starts_with("http://127.0.0.1")
    {
        return Err(DeviceError::InvalidResponse);
    }
    Ok(DeviceSession {
        device_code: body.device_code,
        user_code: body.user_code,
        verification_uri: body.verification_uri,
        interval: Duration::from_secs(body.interval.max(1)),
        expires_at: Instant::now() + Duration::from_secs(body.expires_in.max(1)),
    })
}

pub async fn poll_device_login(
    client: &reqwest::Client,
    login_base: &str,
    client_id: &str,
    session: &DeviceSession,
) -> Result<Session, DeviceError> {
    if Instant::now() >= session.expires_at {
        return Err(DeviceError::Expired);
    }
    let response = client
        .post(format!(
            "{}/login/oauth/access_token",
            login_base.trim_end_matches('/')
        ))
        .header("Accept", "application/json")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "client_id={}&device_code={}&grant_type={}",
            urlencoding_lite(client_id),
            urlencoding_lite(&session.device_code),
            urlencoding_lite("urn:ietf:params:oauth:grant-type:device_code")
        ))
        .send()
        .await
        .map_err(|_| DeviceError::Unavailable)?;
    if !response.status().is_success() {
        return Err(DeviceError::Unavailable);
    }
    decode_token(response, client_id).await
}

async fn decode_token(
    response: reqwest::Response,
    client_id: &str,
) -> Result<Session, DeviceError> {
    let success = response.status().is_success();
    let body: TokenResponse = response
        .json()
        .await
        .map_err(|_| DeviceError::InvalidResponse)?;
    if let Some(access_token) = body
        .access_token
        .filter(|token| success && !token.trim().is_empty())
    {
        return Ok(Session {
            access_token,
            client_id: Some(client_id.to_owned()),
            login: None,
            expires_at: body.expires_in.map(|n| {
                chrono::Utc::now()
                    .timestamp()
                    .saturating_add(i64::try_from(n).unwrap_or(i64::MAX))
            }),
            refresh_token: body.refresh_token,
        });
    }
    match body.error.as_deref() {
        Some("authorization_pending") => Err(DeviceError::Pending),
        Some("slow_down") => Err(DeviceError::SlowDown),
        Some("expired_token" | "bad_refresh_token") => Err(DeviceError::Expired),
        Some("access_denied") => Err(DeviceError::Denied),
        _ => Err(DeviceError::InvalidResponse),
    }
}

fn urlencoding_lite(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

pub fn session_view(session: &DeviceSession) -> DeviceLoginView {
    DeviceLoginView {
        user_code: session.user_code.clone(),
        verification_uri: session.verification_uri.clone(),
        expires_in: session
            .expires_at
            .saturating_duration_since(Instant::now())
            .as_secs(),
        interval: session.interval.as_secs(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, routing::post};
    use serde_json::json;

    #[test]
    #[cfg(all(feature = "desktop", windows))]
    #[ignore = "Creates and removes a disposable credential on Windows"]
    fn windows_credential_survives_a_fresh_entry() {
        let unique = format!(
            "Pixel Studio isolated test {} {}",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        );
        let entry = || keyring::Entry::new(&unique, "fixture").unwrap();
        assert!(matches!(
            entry().get_password(),
            Err(keyring::Error::NoEntry)
        ));
        entry().set_password("synthetic-fixture").unwrap();
        let restored = entry().get_password();
        entry().delete_credential().unwrap();
        assert_eq!(restored.unwrap(), "synthetic-fixture");
        assert!(matches!(
            entry().get_password(),
            Err(keyring::Error::NoEntry)
        ));
    }

    #[test]
    fn memory_store_round_trip_never_requires_project_files() {
        let store = MemoryTokenStore::new(None);
        assert!(store.load().is_none());
        store.save("gho_test_token").unwrap();
        assert_eq!(store.load().as_deref(), Some("gho_test_token"));
        store.clear().unwrap();
        assert!(store.load().is_none());
    }

    #[test]
    fn restricted_file_store_uses_owner_only_permissions() {
        let dir = std::env::temp_dir().join(format!("gps-token-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("credentials");
        write_restricted_file(&path, "secret-token").unwrap();
        assert_eq!(read_restricted_file(&path).as_deref(), Some("secret-token"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn device_flow_uses_public_client_id_without_a_secret() {
        let app = Router::new()
            .route(
                "/login/device/code",
                post(|body: String| async move {
                    assert!(body.contains("client_id=Iv1.public"));
                    assert!(body.contains("scope=repo%20read%3Auser"));
                    assert!(!body.contains("client_secret"));
                    Json(json!({
                        "device_code": "device-fixture",
                        "user_code": "WDJB-MJHT",
                        "verification_uri": "https://github.com/login/device",
                        "expires_in": 900,
                        "interval": 5
                    }))
                }),
            )
            .route(
                "/login/oauth/access_token",
                post(|body: String| async move {
                    assert!(body.contains("device_code=device-fixture"));
                    assert!(!body.contains("client_secret"));
                    Json(json!({
                        "access_token": "gho_fixture",
                        "token_type": "bearer",
                        "scope": "repo,read:user"
                    }))
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = reqwest::Client::new();
        let session = start_device_login(&client, &base, "Iv1.public")
            .await
            .unwrap();
        assert_eq!(session.user_code, "WDJB-MJHT");
        let token = poll_device_login(&client, &base, "Iv1.public", &session)
            .await
            .unwrap();
        assert_eq!(token.access_token, "gho_fixture");
        server.abort();
    }
}
