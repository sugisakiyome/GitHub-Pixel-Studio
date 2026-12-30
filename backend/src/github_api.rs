//! GitHub's read-only GraphQL query and strict response normalization.

use chrono::{DateTime, NaiveDate, Utc};
use contribution_core::github::{
    ContributionDay, ContributionSnapshot, Profile, RateLimit, SnapshotData,
};
use pixel_core::Level;
use serde::{Deserialize, Serialize};

const QUERY: &str = r#"
query ViewerCalendar($from: DateTime!, $to: DateTime!) {
  viewer {
    id login name url avatarUrl
    contributionsCollection(from: $from, to: $to) {
      contributionCalendar {
        totalContributions
        weeks { contributionDays { date weekday contributionCount contributionLevel color } }
      }
    }
  }
  rateLimit { remaining resetAt }
}"#;

#[derive(Debug)]
pub enum FetchError {
    Unauthorized,
    Forbidden,
    RateLimited,
    Unavailable,
    InvalidResponse,
}

#[derive(Serialize)]
struct GraphqlRequest {
    query: &'static str,
    variables: Variables,
}

#[derive(Serialize)]
struct Variables {
    from: String,
    to: String,
}

#[derive(Deserialize)]
struct Envelope {
    data: Option<ResponseData>,
    #[serde(default)]
    errors: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResponseData {
    viewer: Viewer,
    rate_limit: Option<RawRateLimit>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Viewer {
    id: String,
    login: String,
    name: Option<String>,
    url: String,
    avatar_url: String,
    contributions_collection: Collection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collection {
    contribution_calendar: RawCalendar,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCalendar {
    total_contributions: u64,
    weeks: Vec<Week>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Week {
    contribution_days: Vec<RawDay>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDay {
    date: NaiveDate,
    weekday: u8,
    contribution_count: u32,
    contribution_level: RawLevel,
    color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum RawLevel {
    None,
    FirstQuartile,
    SecondQuartile,
    ThirdQuartile,
    FourthQuartile,
}

impl From<RawLevel> for Level {
    fn from(value: RawLevel) -> Self {
        match value {
            RawLevel::None => Self::Empty,
            RawLevel::FirstQuartile => Self::Low,
            RawLevel::SecondQuartile => Self::Medium,
            RawLevel::ThirdQuartile => Self::High,
            RawLevel::FourthQuartile => Self::Max,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRateLimit {
    remaining: u32,
    reset_at: DateTime<Utc>,
}

fn normalize(
    bytes: &[u8],
    start: NaiveDate,
    end: NaiveDate,
    through: NaiveDate,
    fetched_at: DateTime<Utc>,
) -> Result<ContributionSnapshot, FetchError> {
    let response: Envelope =
        serde_json::from_slice(bytes).map_err(|_| FetchError::InvalidResponse)?;
    // GraphQL may include data alongside errors; a partial snapshot is not a
    // trustworthy planning baseline for this query.
    if !response.errors.is_empty() {
        return Err(FetchError::Forbidden);
    }
    let data = response.data.ok_or(FetchError::InvalidResponse)?;
    let viewer = data.viewer;
    let calendar = viewer.contributions_collection.contribution_calendar;
    let days = calendar
        .weeks
        .into_iter()
        .flat_map(|week| week.contribution_days)
        .map(|day| ContributionDay {
            date: day.date,
            weekday: day.weekday,
            count: day.contribution_count,
            level: day.contribution_level.into(),
            color: day.color,
        })
        .collect();
    ContributionSnapshot::try_from(SnapshotData {
        profile: Profile {
            id: viewer.id,
            login: viewer.login,
            name: viewer.name,
            url: viewer.url,
            avatar_url: viewer.avatar_url,
        },
        start,
        end,
        queried_through: through,
        fetched_at,
        reported_total: calendar.total_contributions,
        rate_limit: data.rate_limit.map(|rate| RateLimit {
            remaining: rate.remaining,
            reset_at: rate.reset_at,
        }),
        days,
    })
    .map_err(|_| FetchError::InvalidResponse)
}

#[allow(dead_code)]
pub async fn fetch(
    client: &reqwest::Client,
    token: &str,
    start: NaiveDate,
    end: NaiveDate,
    through: NaiveDate,
) -> Result<ContributionSnapshot, FetchError> {
    fetch_at(
        client,
        "https://api.github.com/graphql",
        token,
        start,
        end,
        through,
    )
    .await
}

pub(crate) async fn fetch_at(
    client: &reqwest::Client,
    endpoint: &str,
    token: &str,
    start: NaiveDate,
    end: NaiveDate,
    through: NaiveDate,
) -> Result<ContributionSnapshot, FetchError> {
    let request = GraphqlRequest {
        query: QUERY,
        variables: Variables {
            from: format!("{start}T00:00:00Z"),
            to: format!("{through}T23:59:59Z"),
        },
    };
    let response = client
        .post(endpoint)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .json(&request)
        .send()
        .await
        .map_err(|_| FetchError::Unavailable)?;
    let exhausted = response
        .headers()
        .get("x-ratelimit-remaining")
        .and_then(|value| value.to_str().ok())
        == Some("0");
    match response.status().as_u16() {
        200 => {}
        401 => return Err(FetchError::Unauthorized),
        429 => return Err(FetchError::RateLimited),
        403 if exhausted => return Err(FetchError::RateLimited),
        403 => return Err(FetchError::Forbidden),
        _ => return Err(FetchError::Unavailable),
    }
    if response
        .content_length()
        .is_some_and(|length| length > 1_048_576)
    {
        return Err(FetchError::InvalidResponse);
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|_| FetchError::Unavailable)?;
    if bytes.len() > 1_048_576 {
        return Err(FetchError::InvalidResponse);
    }
    normalize(&bytes, start, end, through, Utc::now())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn date(value: &str) -> NaiveDate {
        value.parse().unwrap()
    }

    fn response() -> Value {
        json!({"data":{
            "viewer":{"id":"U1","login":"example","name":"Example","url":"https://github.com/example","avatarUrl":"https://avatars.githubusercontent.com/u/1",
                "contributionsCollection":{"contributionCalendar":{"totalContributions":7,"weeks":[{"contributionDays":[
                    {"date":"2024-02-28","weekday":3,"contributionCount":0,"contributionLevel":"NONE","color":"#ebedf0"},
                    {"date":"2024-02-29","weekday":4,"contributionCount":7,"contributionLevel":"THIRD_QUARTILE","color":"#30a14e"}
                ]}]}},
            },"rateLimit":{"remaining":4999,"resetAt":"2024-03-01T00:00:00Z"}
        }})
    }

    fn normalize_fixture(value: &Value) -> Result<ContributionSnapshot, FetchError> {
        normalize(
            &serde_json::to_vec(value).unwrap(),
            date("2024-02-28"),
            date("2024-03-01"),
            date("2024-02-29"),
            "2024-02-29T12:00:00Z".parse().unwrap(),
        )
    }

    #[test]
    fn maps_actual_fields_and_preserves_future_range() {
        let snapshot = normalize_fixture(&response()).unwrap();
        assert_eq!(snapshot.data().profile.login, "example");
        assert_eq!(snapshot.data().end, date("2024-03-01"));
        assert_eq!(snapshot.data().queried_through, date("2024-02-29"));
        assert_eq!(snapshot.day(date("2024-02-29")).unwrap().level, Level::High);
        assert_eq!(snapshot.observed_total(), 7);
        assert_eq!(snapshot.missing_days(), 0);
    }

    #[test]
    fn rejects_partial_errors_wrong_weekday_and_unknown_level() {
        let mut partial = response();
        partial["errors"] = json!([{"message":"permission denied"}]);
        assert!(matches!(
            normalize_fixture(&partial),
            Err(FetchError::Forbidden)
        ));
        let mut invalid = response();
        invalid["data"]["viewer"]["contributionsCollection"]["contributionCalendar"]["weeks"][0]
            ["contributionDays"][0]["weekday"] = json!(0);
        assert!(matches!(
            normalize_fixture(&invalid),
            Err(FetchError::InvalidResponse)
        ));
        let mut invalid = response();
        invalid["data"]["viewer"]["contributionsCollection"]["contributionCalendar"]["weeks"][0]
            ["contributionDays"][0]["contributionLevel"] = json!("UNKNOWN");
        assert!(matches!(
            normalize_fixture(&invalid),
            Err(FetchError::InvalidResponse)
        ));
    }

    #[tokio::test]
    async fn sends_only_read_only_viewer_query_with_inclusive_dates() {
        use axum::{Json, Router, http::HeaderMap, routing::post};
        let app = Router::new().route(
            "/",
            post(
                |headers: HeaderMap, Json(request): Json<Value>| async move {
                    assert_eq!(headers["authorization"], "Bearer fixture-token");
                    assert!(request["query"].as_str().unwrap().contains("viewer"));
                    assert!(!request["query"].as_str().unwrap().contains("mutation"));
                    assert_eq!(request["variables"]["from"], "2024-02-28T00:00:00Z");
                    assert_eq!(request["variables"]["to"], "2024-02-29T23:59:59Z");
                    Json(response())
                },
            ),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let snapshot = fetch_at(
            &reqwest::Client::new(),
            &endpoint,
            "fixture-token",
            date("2024-02-28"),
            date("2024-03-01"),
            date("2024-02-29"),
        )
        .await
        .unwrap();
        assert_eq!(snapshot.observed_total(), 7);
        server.abort();
    }
}
