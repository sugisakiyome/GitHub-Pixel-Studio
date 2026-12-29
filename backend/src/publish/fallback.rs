//! Fall back only on transport failures. Never change the reviewed commit chain.
use super::{PublishError, checkout, github_remote, push, run};
use PublishError::Api;
use reqwest::{Client, Method, StatusCode};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

fn retryable(error: &PublishError) -> bool {
    let PublishError::Git(message) = error else {
        return false;
    };
    let text = message.to_ascii_lowercase();
    [
        "failed to connect",
        "could not connect",
        "couldn't connect",
        "could not resolve",
        "timed out",
        "timeout",
        "connection reset",
        "connection was reset",
        "recv failure",
        "send failure",
        "server closed abruptly",
        "unexpected disconnect",
        "remote end hung up",
        "http/2 stream",
        "early eof",
        "empty reply",
        "http 502",
        "http 503",
        "http 504",
    ]
    .iter()
    .any(|s| text.contains(s))
}

#[cfg(any(windows, test))]
fn local_proxy(value: &str) -> Option<String> {
    let url = reqwest::Url::parse(value.trim()).ok()?;
    if url.scheme() != "http"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.path() != "/"
        || !matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
        || url.port() == Some(0)
    {
        return None;
    }
    Some(url.to_string())
}

#[cfg(windows)]
fn system_proxy() -> Option<String> {
    use std::os::windows::process::CommandExt;
    // Ask Windows to resolve proxy bypass rules for this exact destination.
    let exe = std::path::PathBuf::from(std::env::var_os("SystemRoot")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let result=std::process::Command::new(exe)
        .creation_flags(0x08000000)
        .args(["-NoProfile","-NonInteractive","-Command","[Net.WebRequest]::GetSystemWebProxy().GetProxy([uri]'https://github.com/').AbsoluteUri"])
        .output().ok()?;
    local_proxy(std::str::from_utf8(&result.stdout).ok()?)
}
#[cfg(not(windows))]
fn system_proxy() -> Option<String> {
    None
}

pub async fn publish_history(
    client: &Client,
    base: &str,
    token: &str,
    owner: &str,
    name: &str,
    bundle: Vec<u8>,
) -> Result<&'static str, PublishError> {
    let remote = github_remote(owner, name)?;
    let auth = token.to_owned();
    let fallback = tokio::task::spawn_blocking(move || {
        let scratch = checkout(&bundle, &remote, &std::env::temp_dir())?;
        let repo = scratch.0.join("repo");
        match push(&repo, Some(&auth), None) {
            Ok(()) => return Ok(Ok("git")),
            Err(e) if !retryable(&e) => return Err(e),
            Err(_) => {}
        }
        // Retry once through the configured Windows loopback proxy if available.
        let proxy = system_proxy();
        match push(&repo, Some(&auth), proxy.as_deref()) {
            Ok(()) => Ok(Ok(if proxy.is_some() {
                "system-proxy"
            } else {
                "git-retry"
            })),
            Err(e) if retryable(&e) => Ok(Err(scratch)),
            Err(e) => Err(e),
        }
    })
    .await
    .map_err(|_| Api("Could not verify the local Git history.".into()))??;
    let scratch = match fallback {
        Ok(transport) => return Ok(transport),
        Err(scratch) => scratch,
    };
    let repo = scratch.0.join("repo");
    let records = tokio::task::spawn_blocking(move || {
        let log = run(
            &[
                "log",
                "--reverse",
                "-z",
                "--format=format:%H%x00%T%x00%aI%x00%an%x00%ae%x00%B",
                "main",
            ],
            Some(&repo),
        )?;
        parse_history(&log)
    })
    .await
    .map_err(|_| Api("Unable to inspect the verified history.".into()))??;
    let api = GitApi {
        client,
        root: format!("{}/repos/{owner}/{name}", base.trim_end_matches('/')),
        token,
    };
    api.upload(&scratch.0.join("repo"), &records).await?;
    Ok("github-api")
}

struct Record {
    sha: String,
    tree: String,
    identity: Value,
    message: String,
}
fn parse_history(log: &str) -> Result<Vec<Record>, PublishError> {
    let mut records = Vec::new();
    let mut fields = log.split('\0');
    while let Some(sha) = fields.next() {
        let mut field = || {
            fields
                .next()
                .ok_or_else(|| Api("Incomplete local history.".into()))
        };
        let tree = field()?;
        for hash in [sha, tree] {
            if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(Api("Invalid local object ID.".into()));
            }
        }
        let date = field()?;
        let name = field()?;
        let email = field()?;
        let identity = json!({"name":name,"email":email,"date":date});
        records.push(Record {
            sha: sha.into(),
            tree: tree.into(),
            identity,
            message: field()?.into(),
        });
    }
    Ok(records)
}

struct GitApi<'a> {
    client: &'a Client,
    root: String,
    token: &'a str,
}
const EMPTY: &str = "Git could not connect. The GitHub API cannot initialize an empty repository. Check your network or system proxy and retry with this existing repository.";
const MISMATCH: &str =
    "GitHub returned a different Git object. Publication stopped before updating main.";
impl GitApi<'_> {
    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), PublishError> {
        let mut request = self
            .client
            .request(method, format!("{}{path}", self.root))
            .bearer_auth(self.token)
            .header("Accept", "application/vnd.github+json");
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.map_err(|_| {
            Api(
                "Git and the GitHub API could not connect. Check the remote before retrying."
                    .into(),
            )
        })?;
        let status = response.status();
        let value = response
            .json::<Value>()
            .await
            .map_err(|_| Api("GitHub API returned an invalid response.".into()))?;
        Ok((status, value))
    }
    fn rejected(status: StatusCode) -> PublishError {
        Api(format!(
            "Git failed and GitHub API returned HTTP {}. Check repository permissions, rate limits and branch protection before retrying.",
            status.as_u16()
        ))
    }
    async fn head(&self) -> Result<Option<String>, PublishError> {
        let (status, value) = self.send(Method::GET, "/git/ref/heads/main", None).await?;
        match status {
            StatusCode::OK => value["object"]["sha"]
                .as_str()
                .map(|s| Some(s.to_owned()))
                .ok_or_else(|| Api("Missing main branch ID.".into())),
            StatusCode::NOT_FOUND | StatusCode::CONFLICT => {
                let (status, branches) =
                    self.send(Method::GET, "/branches?per_page=1", None).await?;
                if status != StatusCode::OK {
                    return Err(Self::rejected(status));
                }
                match branches.as_array() {
                    Some(list) if list.is_empty() => Err(Api(EMPTY.into())),
                    Some(_) => Ok(None),
                    None => Err(Api("Invalid GitHub branch list.".into())),
                }
            }
            _ => Err(Self::rejected(status)),
        }
    }
    async fn object(&self, path: &str, body: Value, expected: &str) -> Result<(), PublishError> {
        let (status, value) = self.send(Method::POST, path, Some(body)).await?;
        if status != StatusCode::CREATED {
            return Err(Self::rejected(status));
        }
        if value["sha"].as_str() != Some(expected) {
            return Err(Api(MISMATCH.into()));
        }
        Ok(())
    }
    async fn upload(&self, repo: &Path, records: &[Record]) -> Result<(), PublishError> {
        let tip = &records
            .last()
            .ok_or_else(|| Api("Empty history.".into()))?
            .sha;
        let head = self.head().await?;
        let start = match head.as_deref() {
            Some(sha) if sha == tip => return Ok(()),
            Some(sha) => {
                records.iter().position(|r| r.sha == sha).ok_or_else(|| {
                    Api("Remote main has unrelated commits. Choose an empty repository.".into())
                })? + 1
            }
            None => 0,
        };
        let mut pace = tokio::time::interval(Duration::from_secs(1));
        pace.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        for (index, record) in records.iter().enumerate().skip(start) {
            let path = repo.to_owned();
            let spec = format!("{}:artwork.txt", record.sha);
            let content = tokio::task::spawn_blocking(move || run(&["show", &spec], Some(&path)))
                .await
                .map_err(|_| Api("Cannot read local artwork.".into()))??;
            pace.tick().await;
            self.object("/git/trees",json!({"tree":[{"path":"artwork.txt","mode":"100644","type":"blob","content":content}]}),&record.tree).await?;
            let parents: Vec<_> = index
                .checked_sub(1)
                .map(|i| &records[i].sha)
                .into_iter()
                .collect();
            pace.tick().await;
            self.object("/git/commits",json!({"tree":record.tree,"message":record.message,"author":record.identity,"committer":record.identity,"parents":parents}),&record.sha).await?;
        }
        pace.tick().await;
        let change = if head.is_some() {
            self.send(
                Method::PATCH,
                "/git/refs/heads/main",
                Some(json!({"sha":tip,"force":false})),
            )
            .await
        } else {
            self.send(
                Method::POST,
                "/git/refs",
                Some(json!({"sha":tip,"ref":"refs/heads/main"})),
            )
            .await
        };
        // A lost response may already have moved main. Never blindly repeat the write.
        if self.head().await?.as_ref() == Some(tip) {
            return Ok(());
        }
        let (status, _) = change?;
        if !status.is_success() {
            return Err(Self::rejected(status));
        }
        Err(Api(
            "Could not verify the final main branch. Review GitHub before retrying.".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, extract::State, http::Uri, routing::any};
    use std::{
        collections::VecDeque,
        sync::{Arc, Mutex},
    };

    #[test]
    fn only_connection_errors_allow_a_retry() {
        for error in [
            "fatal: unable to access 'https://github.com/a/b.git/': Failed to connect to github.com port 443 after 21040 ms: Could not connect to server",
            "Recv failure: Connection was reset",
            "Git push timed out.",
        ] {
            assert!(retryable(&PublishError::Git(error.into())));
        }
        for error in [
            "non-fast-forward",
            "remote rejected",
            "authentication failed",
            "certificate verify failed",
            "HTTP 403",
        ] {
            assert!(!retryable(&PublishError::Git(error.into())));
        }
        assert!(!retryable(&PublishError::ForbiddenRemote));
    }

    #[test]
    fn proxy_is_loopback_only() {
        assert!(local_proxy("http://127.0.0.1:10808/\r\n").is_some());
        for url in [
            "http://user:pass@127.0.0.1:10808",
            "http://127.0.0.1.evil.org",
            "https://github.com/",
            "file:///C:/",
            "http://localhost/path",
        ] {
            assert!(local_proxy(url).is_none());
        }
    }

    type Reply = (&'static str, u16, Value);
    type Script = Arc<Mutex<VecDeque<Reply>>>;
    async fn reply(
        State(queue): State<Script>,
        method: Method,
        uri: Uri,
        body: axum::body::Bytes,
    ) -> (StatusCode, Json<Value>) {
        let (route, code, value) = queue
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected API request");
        assert_eq!(format!("{method} {uri}"), route);
        if !body.is_empty() {
            let json: Value = serde_json::from_slice(&body).unwrap();
            match uri.path() {
                "/git/trees" => assert_eq!(json["tree"][0]["content"], "pixel\n"),
                "/git/commits" => {
                    assert_eq!(json["message"], "画\nart");
                    assert_eq!(json["committer"], json["author"]);
                    assert_eq!(json["author"]["date"], "2024-02-29T12:00:00+08:00");
                }
                "/git/refs" => assert_eq!(json["ref"], "refs/heads/main"),
                "/git/refs/heads/main" => assert_eq!(json["force"], false),
                _ => panic!("unexpected write"),
            }
        }
        (StatusCode::from_u16(code).unwrap(), Json(value))
    }
    async fn simulate(replies: Vec<Reply>, records: &[Record]) -> Result<(), PublishError> {
        let queue = Arc::new(Mutex::new(replies.into()));
        let router = Router::new().fallback(any(reply)).with_state(queue.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client = Client::builder().no_proxy().build().unwrap();
        let api = GitApi {
            client: &client,
            root: format!("http://{}", listener.local_addr().unwrap()),
            token: "mock",
        };
        let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        let scratch = super::super::Scratch::create(&std::env::temp_dir()).unwrap();
        let path = &scratch.0;
        run(
            &["init", "--initial-branch=main", "--template="],
            Some(path),
        )
        .unwrap();
        std::fs::write(path.join("artwork.txt"), "pixel\n").unwrap();
        run(&["add", "artwork.txt"], Some(path)).unwrap();
        run(
            &[
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
                "commit",
                "-m",
                "fixture",
            ],
            Some(path),
        )
        .unwrap();
        let result = api.upload(path, records).await;
        server.abort();
        assert!(queue.lock().unwrap().is_empty());
        result
    }
    fn record() -> Record {
        Record {
            sha: "main".into(),
            tree: "tree".into(),
            message: "画\nart".into(),
            identity: json!({"name":"Test","email":"test@example.invalid","date":"2024-02-29T12:00:00+08:00"}),
        }
    }
    const HEAD: &str = "GET /git/ref/heads/main";
    const BRANCHES: &str = "GET /branches?per_page=1";
    const TREES: &str = "POST /git/trees";
    const COMMITS: &str = "POST /git/commits";

    #[tokio::test]
    async fn empty_remote_or_unrelated_history_never_writes() {
        let err = simulate(
            vec![(HEAD, 409, json!({})), (BRANCHES, 200, json!([]))],
            &[record()],
        )
        .await
        .unwrap_err();
        assert_eq!(err.message(), EMPTY);
        assert!(
            simulate(
                vec![(HEAD, 200, json!({"object":{"sha":"other"}}))],
                &[record()]
            )
            .await
            .is_err()
        );
    }
    #[tokio::test]
    async fn lost_push_response_checks_head_before_uploading() {
        simulate(
            vec![(HEAD, 200, json!({"object":{"sha":"main"}}))],
            &[record()],
        )
        .await
        .unwrap();
    }
    #[tokio::test]
    async fn mismatched_tree_stops_before_commit_or_ref() {
        let err = simulate(
            vec![
                (HEAD, 404, json!({})),
                (BRANCHES, 200, json!([{}])),
                (TREES, 201, json!({"sha":"different"})),
            ],
            &[record()],
        )
        .await
        .unwrap_err();
        assert_eq!(err.message(), MISMATCH);
    }
    #[tokio::test]
    async fn verifies_new_main_and_recovers_lost_ref_response() {
        simulate(
            vec![
                (HEAD, 404, json!({})),
                (BRANCHES, 200, json!([{}])),
                (TREES, 201, json!({"sha":"tree"})),
                (COMMITS, 201, json!({"sha":"main"})),
                ("POST /git/refs", 502, json!({})),
                (HEAD, 200, json!({"object":{"sha":"main"}})),
            ],
            &[record()],
        )
        .await
        .unwrap();
    }
    #[tokio::test]
    async fn fast_forward_only_and_check_tip() {
        let parent = Record {
            sha: "parent".into(),
            ..record()
        };
        assert!(
            simulate(
                vec![
                    (HEAD, 200, json!({"object":{"sha":"parent"}})),
                    (TREES, 201, json!({"sha":"tree"})),
                    (COMMITS, 201, json!({"sha":"main"})),
                    ("PATCH /git/refs/heads/main", 422, json!({})),
                    (HEAD, 200, json!({"object":{"sha":"concurrent"}}))
                ],
                &[parent, record()]
            )
            .await
            .is_err()
        );
    }
}
