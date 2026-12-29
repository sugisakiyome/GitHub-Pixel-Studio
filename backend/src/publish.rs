//! Create or select a GitHub repository and push verified history without force.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
mod fallback;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteRepo {
    pub owner: String,
    pub name: String,
    pub private: bool,
    pub html_url: String,
    pub default_branch: Option<String>,
    pub empty: bool,
}

#[derive(Debug)]
pub enum PublishError {
    InvalidName,
    ForbiddenRemote,
    Git(String),
    Api(String),
}

impl PublishError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidName => "invalid_repository",
            Self::ForbiddenRemote => "forbidden_remote",
            Self::Git(_) => "push_failed",
            Self::Api(_) => "github_repository",
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::InvalidName => {
                "Use a GitHub repository name with letters, digits, hyphens, underscores or periods."
                    .into()
            }
            Self::ForbiddenRemote => {
                "The desktop app only pushes to an https://github.com repository owned by the signed-in account."
                    .into()
            }
            Self::Git(message) | Self::Api(message) => message.clone(),
        }
    }
}

pub fn valid_repo_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    (1..=100).contains(&bytes.len())
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
        && !name.starts_with('.')
        && name != "."
        && name != ".."
}

pub fn github_remote(owner: &str, name: &str) -> Result<String, PublishError> {
    if !valid_login(owner) || !valid_repo_name(name) {
        return Err(PublishError::InvalidName);
    }
    Ok(format!("https://github.com/{owner}/{name}.git"))
}

pub fn valid_login(login: &str) -> bool {
    let bytes = login.as_bytes();
    (1..=39).contains(&bytes.len())
        && login
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        && !login.starts_with('-')
        && !login.ends_with('-')
}

pub fn assert_github_remote(url: &str, owner: &str, name: &str) -> Result<(), PublishError> {
    let expected = github_remote(owner, name)?;
    if url == expected || url == expected.trim_end_matches(".git") {
        Ok(())
    } else {
        Err(PublishError::ForbiddenRemote)
    }
}

pub async fn list_owned_repos(
    client: &reqwest::Client,
    api_base: &str,
    token: &str,
    login: &str,
) -> Result<Vec<RemoteRepo>, PublishError> {
    let response = client
        .get(format!(
            "{}/user/repos?per_page=100&affiliation=owner&sort=updated",
            api_base.trim_end_matches('/')
        ))
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| PublishError::Api("GitHub repository list could not be reached.".into()))?;
    if !response.status().is_success() {
        return Err(PublishError::Api(
            "GitHub rejected the repository list request.".into(),
        ));
    }
    let raw: Vec<GithubRepo> = response
        .json()
        .await
        .map_err(|_| PublishError::Api("GitHub returned an invalid repository list.".into()))?;
    Ok(raw
        .into_iter()
        .filter(|repo| repo.owner.login.eq_ignore_ascii_case(login) && !repo.fork)
        .map(RemoteRepo::from)
        .collect())
}

pub async fn create_owned_repo(
    client: &reqwest::Client,
    api_base: &str,
    token: &str,
    login: &str,
    name: &str,
    private: bool,
) -> Result<RemoteRepo, PublishError> {
    if !valid_repo_name(name) {
        return Err(PublishError::InvalidName);
    }
    let response = client
        .post(format!("{}/user/repos", api_base.trim_end_matches('/')))
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .json(&serde_json::json!({
            "name": name,
            "private": private,
            "auto_init": false,
            "description": "GitHub Pixel Studio artwork"
        }))
        .send()
        .await
        .map_err(|_| {
            PublishError::Api("GitHub repository creation could not be reached.".into())
        })?;
    if response.status().as_u16() == 422 {
        return Err(PublishError::Api(
            "GitHub could not create that repository. Choose another name or select an existing empty repository.".into(),
        ));
    }
    if !response.status().is_success() {
        return Err(PublishError::Api(
            "GitHub rejected repository creation. Check the signed-in account permissions.".into(),
        ));
    }
    let repo: GithubRepo = response
        .json()
        .await
        .map_err(|_| PublishError::Api("GitHub returned an invalid created repository.".into()))?;
    if !repo.owner.login.eq_ignore_ascii_case(login) {
        return Err(PublishError::ForbiddenRemote);
    }
    Ok(repo.into())
}

pub async fn fetch_login(
    client: &reqwest::Client,
    api_base: &str,
    token: &str,
) -> Result<String, PublishError> {
    #[derive(Deserialize)]
    struct User {
        login: String,
    }
    let response = client
        .get(format!("{}/user", api_base.trim_end_matches('/')))
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| PublishError::Api("GitHub account lookup could not be reached.".into()))?;
    if !response.status().is_success() {
        return Err(PublishError::Api(
            "GitHub rejected the stored credential. Sign in again.".into(),
        ));
    }
    let user: User = response
        .json()
        .await
        .map_err(|_| PublishError::Api("GitHub returned an invalid account response.".into()))?;
    if !valid_login(&user.login) {
        return Err(PublishError::Api(
            "GitHub returned an invalid account name.".into(),
        ));
    }
    Ok(user.login)
}

#[derive(Deserialize)]
struct GithubRepo {
    name: String,
    private: bool,
    html_url: String,
    default_branch: Option<String>,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    fork: bool,
    owner: GithubOwner,
}

#[derive(Deserialize)]
struct GithubOwner {
    login: String,
}

impl From<GithubRepo> for RemoteRepo {
    fn from(repo: GithubRepo) -> Self {
        Self {
            owner: repo.owner.login,
            name: repo.name,
            private: repo.private,
            html_url: repo.html_url,
            default_branch: repo.default_branch,
            empty: repo.size == 0,
        }
    }
}

struct Scratch(PathBuf);
impl Scratch {
    fn create(parent: &Path) -> Result<Self, PublishError> {
        fs::create_dir_all(parent).map_err(|error| PublishError::Git(error.to_string()))?;
        let path = parent.join(format!(
            "gps-publish-{}-{}",
            std::process::id(),
            std::sync::atomic::AtomicU64::fetch_add(&NEXT, 1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir(&path).map_err(|error| PublishError::Git(error.to_string()))?;
        Ok(Self(path))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git() -> Command {
    let mut command = Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("GIT_")
        {
            command.env_remove(key);
        }
    }
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "")
        .env("GIT_CONFIG_COUNT", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GITHUB_TOKEN")
        .env_remove("GH_TOKEN")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

fn run(args: &[&str], cwd: Option<&Path>) -> Result<String, PublishError> {
    let mut command = git();
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let output = command
        .args(args)
        .output()
        .map_err(|error| PublishError::Git(error.to_string()))?;
    if !output.status.success() {
        return Err(PublishError::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn checkout(bundle: &[u8], remote: &str, scratch_parent: &Path) -> Result<Scratch, PublishError> {
    if remote.contains('@') {
        return Err(PublishError::ForbiddenRemote);
    }
    let scratch = Scratch::create(scratch_parent)?;
    let bundle_path = scratch.0.join("artwork.bundle");
    fs::write(&bundle_path, bundle).map_err(|error| PublishError::Git(error.to_string()))?;
    let repo = scratch.0.join("repo");
    run(
        &[
            "clone",
            "--",
            bundle_path.to_str().unwrap(),
            repo.to_str().unwrap(),
        ],
        None,
    )?;
    run(
        &["bundle", "verify", bundle_path.to_str().unwrap()],
        Some(&repo),
    )?;
    run(&["checkout", "main"], Some(&repo))?;
    if run(&["remote", "set-url", "origin", remote], Some(&repo)).is_err() {
        run(&["remote", "add", "origin", remote], Some(&repo))?;
    }
    Ok(scratch)
}

fn push(repo: &Path, token: Option<&str>, proxy: Option<&str>) -> Result<(), PublishError> {
    let mut command = git();
    command.current_dir(repo).args([
        "-c",
        "http.followRedirects=false",
        "-c",
        "http.lowSpeedLimit=1",
        "-c",
        "http.lowSpeedTime=25",
    ]);
    if let Some(proxy) = proxy {
        command.args(["-c", &format!("http.proxy={proxy}")]);
    }
    command.args([
        "push",
        "--quiet",
        "origin",
        "refs/heads/main:refs/heads/main",
    ]);
    let encoded = token.map(|token| STANDARD.encode(format!("x-access-token:{token}")));
    if let Some(encoded) = &encoded {
        command.env("GIT_CONFIG_COUNT", "1");
        command.env("GIT_CONFIG_KEY_0", "http.extraHeader");
        command.env(
            "GIT_CONFIG_VALUE_0",
            format!("Authorization: Basic {encoded}"),
        );
    }
    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|error| PublishError::Git(error.to_string()))?;
    let stderr = child.stderr.take().expect("piped Git stderr");
    let reader = std::thread::spawn(move || {
        use std::io::Read;
        let mut bytes = Vec::new();
        let _ = stderr.take(65536).read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < Duration::from_secs(120) => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(PublishError::Git("Git push timed out.".into()));
            }
        }
    };
    let stderr = reader.join().unwrap_or_default();
    if !status.success() {
        let message = match (token, encoded) {
            (Some(token), Some(encoded)) => stderr
                .replace(&encoded, "[redacted]")
                .replace(token, "[redacted]"),
            _ => stderr,
        };
        return Err(PublishError::Git(if message.trim().is_empty() {
            "Git push failed. The remote history was left unchanged.".into()
        } else {
            message.trim().to_owned()
        }));
    }
    Ok(())
}

#[cfg(test)]
fn push_verified_bundle(
    bundle: &[u8],
    remote: &str,
    token: Option<&str>,
    parent: &Path,
) -> Result<(), PublishError> {
    let scratch = checkout(bundle, remote, parent)?;
    push(&scratch.0.join("repo"), token, None)
}

pub use fallback::publish_history;

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn repository_names_and_github_remotes_are_strict() {
        assert!(valid_repo_name("pixel-artwork"));
        assert!(!valid_repo_name("../escape"));
        assert!(!valid_repo_name("has space"));
        assert_eq!(
            github_remote("example", "pixel-artwork").unwrap(),
            "https://github.com/example/pixel-artwork.git"
        );
        assert!(
            assert_github_remote(
                "https://github.com/example/pixel-artwork.git",
                "example",
                "pixel-artwork"
            )
            .is_ok()
        );
        assert!(
            assert_github_remote(
                "https://evil.example/example/pixel-artwork.git",
                "example",
                "pixel-artwork"
            )
            .is_err()
        );
        assert!(
            assert_github_remote(
                "https://github.com/other/pixel-artwork.git",
                "example",
                "pixel-artwork"
            )
            .is_err()
        );
    }

    #[test]
    fn push_updates_a_local_remote_without_force() {
        let root = std::env::temp_dir().join(format!("gps-push-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let source = root.join("source");
        fs::create_dir(&source).unwrap();
        Command::new("git")
            .args(["init", "--initial-branch=main"])
            .current_dir(&source)
            .status()
            .unwrap();
        fs::write(source.join("artwork.txt"), "pixel\n").unwrap();
        Command::new("git")
            .args(["add", "artwork.txt"])
            .current_dir(&source)
            .status()
            .unwrap();
        Command::new("git")
            .args([
                "-c",
                "user.name=Pixel",
                "-c",
                "user.email=pixel@example.com",
                "commit",
                "-m",
                "artwork",
            ])
            .current_dir(&source)
            .status()
            .unwrap();
        let bundle = root.join("artwork.bundle");
        Command::new("git")
            .args(["bundle", "create", bundle.to_str().unwrap(), "main", "HEAD"])
            .current_dir(&source)
            .status()
            .unwrap();
        let remote = root.join("remote.git");
        Command::new("git")
            .args([
                "init",
                "--bare",
                "--initial-branch=main",
                remote.to_str().unwrap(),
            ])
            .status()
            .unwrap();
        let bytes = fs::read(&bundle).unwrap();
        push_verified_bundle(&bytes, remote.to_str().unwrap(), None, &root).unwrap();
        let log = Command::new("git")
            .args(["log", "--format=%s", "main"])
            .current_dir(&remote)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&log.stdout).trim(), "artwork");
        let rejected = push_verified_bundle(
            &bytes,
            "https://user:secret-token@github.com/example/pixel-artwork.git",
            Some("secret-token"),
            &root,
        );
        assert!(matches!(rejected, Err(PublishError::ForbiddenRemote)));
        let _ = fs::remove_dir_all(&root);
    }
}
