//! Validated, read-only GitHub contribution snapshots shared by server and WASM.

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use pixel_core::Level;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub login: String,
    pub name: Option<String>,
    pub url: String,
    pub avatar_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContributionDay {
    pub date: NaiveDate,
    /// Zero is Sunday, as returned by GitHub.
    pub weekday: u8,
    pub count: u32,
    pub level: Level,
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RateLimit {
    pub remaining: u32,
    pub reset_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotData {
    pub profile: Profile,
    /// Full design range, even if the current year includes future dates.
    pub start: NaiveDate,
    pub end: NaiveDate,
    /// Inclusive end of the actual API query, clipped to the current UTC day.
    pub queried_through: NaiveDate,
    pub fetched_at: DateTime<Utc>,
    pub reported_total: u64,
    pub rate_limit: Option<RateLimit>,
    pub days: Vec<ContributionDay>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SnapshotData", into = "SnapshotData")]
pub struct ContributionSnapshot(SnapshotData);

impl TryFrom<SnapshotData> for ContributionSnapshot {
    type Error = &'static str;

    fn try_from(mut data: SnapshotData) -> Result<Self, Self::Error> {
        let span = data.end.signed_duration_since(data.start).num_days();
        if !(0..=365).contains(&span)
            || data.queried_through < data.start
            || data.queried_through > data.end
            || data.queried_through > data.fetched_at.date_naive()
        {
            return Err("invalid contribution snapshot date range");
        }
        if data.profile.id.trim().is_empty() || data.profile.login.trim().is_empty() {
            return Err("snapshot has no GitHub identity");
        }
        if data.days.len() > 366 {
            return Err("too many contribution days");
        }
        data.days.sort_unstable_by_key(|day| day.date);
        let mut previous = None;
        for day in &data.days {
            if day.date < data.start
                || day.date > data.queried_through
                || previous == Some(day.date)
            {
                return Err("duplicate or out-of-range contribution date");
            }
            if u32::from(day.weekday) != day.date.weekday().num_days_from_sunday() {
                return Err("contribution weekday does not match its date");
            }
            if day.color.len() != 7
                || !day.color.starts_with('#')
                || !day.color[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err("invalid contribution color");
            }
            previous = Some(day.date);
        }
        Ok(Self(data))
    }
}

impl From<ContributionSnapshot> for SnapshotData {
    fn from(snapshot: ContributionSnapshot) -> Self {
        snapshot.0
    }
}

impl ContributionSnapshot {
    pub fn data(&self) -> &SnapshotData {
        &self.0
    }

    pub fn day(&self, date: NaiveDate) -> Option<&ContributionDay> {
        self.0
            .days
            .binary_search_by_key(&date, |day| day.date)
            .ok()
            .map(|index| &self.0.days[index])
    }

    pub fn observed_total(&self) -> u64 {
        self.0.days.iter().map(|day| u64::from(day.count)).sum()
    }

    pub fn missing_days(&self) -> usize {
        let expected = self
            .0
            .queried_through
            .signed_duration_since(self.0.start)
            .num_days() as usize
            + 1;
        expected - self.0.days.len()
    }
}

/// The same error shape is returned by each local API route.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;

    pub fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    pub fn day(date: NaiveDate, count: u32, level: Level) -> ContributionDay {
        ContributionDay {
            date,
            weekday: date.weekday().num_days_from_sunday() as u8,
            count,
            level,
            color: "#39d353".into(),
        }
    }

    pub fn data(
        start: NaiveDate,
        end: NaiveDate,
        through: NaiveDate,
        days: Vec<ContributionDay>,
    ) -> SnapshotData {
        SnapshotData {
            profile: Profile {
                id: "test-id".into(),
                login: "example".into(),
                name: None,
                url: "https://github.com/example".into(),
                avatar_url: "https://avatars.githubusercontent.com/u/1".into(),
            },
            start,
            end,
            queried_through: through,
            fetched_at: through.and_hms_opt(12, 0, 0).unwrap().and_utc(),
            reported_total: days.iter().map(|day| u64::from(day.count)).sum(),
            rate_limit: None,
            days,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{fixtures::*, *};

    #[test]
    fn snapshot_sorts_and_reports_missing_days() {
        let start = date(2024, 2, 28);
        let end = date(2024, 3, 1);
        let snapshot = ContributionSnapshot::try_from(data(
            start,
            end,
            end,
            vec![day(end, 4, Level::Medium), day(start, 0, Level::Empty)],
        ))
        .unwrap();
        assert_eq!(snapshot.data().days[0].date, start);
        assert_eq!(snapshot.missing_days(), 1);
        assert_eq!(snapshot.observed_total(), 4);
        assert!(snapshot.day(date(2024, 2, 29)).is_none());
        assert_eq!(snapshot.day(end).unwrap().count, 4);
    }

    #[test]
    fn rejects_duplicate_weekday_color_and_out_of_range() {
        let start = date(2024, 1, 1);
        let end = date(2024, 1, 2);
        let valid = day(start, 1, Level::Low);
        assert!(
            ContributionSnapshot::try_from(data(
                start,
                end,
                end,
                vec![valid.clone(), valid.clone()]
            ))
            .is_err()
        );
        assert!(
            ContributionSnapshot::try_from(data(
                start,
                end,
                end,
                vec![day(date(2024, 1, 3), 1, Level::Low)]
            ))
            .is_err()
        );
        let mut invalid = valid.clone();
        invalid.weekday = 0;
        assert!(ContributionSnapshot::try_from(data(start, end, end, vec![invalid])).is_err());
        let mut invalid = valid;
        invalid.color = "red".into();
        assert!(ContributionSnapshot::try_from(data(start, end, end, vec![invalid])).is_err());
    }
}
