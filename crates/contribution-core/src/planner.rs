//! Commit-count planning with explicit, estimated contribution thresholds.

use crate::{
    Calendar, Range,
    github::{ContributionSnapshot, Profile},
};
use chrono::{DateTime, NaiveDate, Utc};
use pixel_core::{Level, PixelArt};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const DEFAULT_TOTAL_LIMIT: u32 = 5_000;
pub const DEFAULT_DAILY_LIMIT: u32 = 100;
pub const MAX_TOTAL_LIMIT: u32 = 20_000;
pub const MAX_DAILY_LIMIT: u32 = 1_000;
const RELATIVE_PASSES: usize = 8;

/// Minimum estimated counts for levels 1–4. Zero is always empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "[u32; 4]", into = "[u32; 4]")]
pub struct Thresholds([u32; 4]);

impl Default for Thresholds {
    fn default() -> Self {
        Self([1, 3, 6, 10])
    }
}

impl TryFrom<[u32; 4]> for Thresholds {
    type Error = PlanError;

    fn try_from(values: [u32; 4]) -> Result<Self, Self::Error> {
        if values[0] != 1 || values.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(PlanError::InvalidThresholds);
        }
        Ok(Self(values))
    }
}

impl From<Thresholds> for [u32; 4] {
    fn from(value: Thresholds) -> Self {
        value.0
    }
}

impl Thresholds {
    pub fn minimums(self) -> [u32; 4] {
        self.0
    }
    pub fn target_count(self, level: Level) -> u32 {
        if level == Level::Empty {
            0
        } else {
            self.0[level as usize - 1]
        }
    }
    pub fn level(self, count: u32) -> Level {
        Level::ALL[self
            .0
            .iter()
            .take_while(|&&threshold| count >= threshold)
            .count()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelKind {
    /// User-selected fixed count thresholds. The GitHub scale may differ.
    Fixed,
    /// Fit monotonic thresholds to the observed contribution count/level pairs.
    Observed,
    /// Fit the observed data, then scale estimated thresholds with the projected
    /// peak count. This is a heuristic, not a documented GitHub algorithm.
    Relative,
}

/// How a pixel's model count combines with the observed day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendMode {
    /// Reach the requested minimum without removing existing contributions.
    #[default]
    Target,
    /// Treat the pixel count as an increment, including on saturated days.
    Additive,
}

impl BlendMode {
    pub fn additions(self, baseline: u32, pixel: u32) -> u32 {
        match self {
            Self::Target => pixel.saturating_sub(baseline),
            Self::Additive => pixel,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSettings {
    #[serde(default)]
    pub blend: BlendMode,
    pub model: ModelKind,
    pub fixed_thresholds: Thresholds,
    pub total_limit: u32,
    pub daily_limit: u32,
}

impl Default for PlanSettings {
    fn default() -> Self {
        Self {
            blend: BlendMode::Target,
            model: ModelKind::Observed,
            fixed_thresholds: Thresholds::default(),
            total_limit: DEFAULT_TOTAL_LIMIT,
            daily_limit: DEFAULT_DAILY_LIMIT,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    UndatedCanvas,
    RangeMismatch,
    InvalidArtwork,
    InvalidThresholds,
    InvalidBudget,
    InconsistentObservations,
    Overflow,
}

impl fmt::Display for PlanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UndatedCanvas => write!(formatter, "Choose a dated calendar before planning."),
            Self::RangeMismatch => write!(
                formatter,
                "Refresh contribution data for the selected calendar range."
            ),
            Self::InvalidArtwork => write!(formatter, "Artwork does not match the dated canvas."),
            Self::InvalidThresholds => write!(
                formatter,
                "Count thresholds must start at 1 and increase strictly."
            ),
            Self::InvalidBudget => write!(
                formatter,
                "Budget must be 1–{MAX_TOTAL_LIMIT} total and 1–{MAX_DAILY_LIMIT} per day."
            ),
            Self::InconsistentObservations => write!(
                formatter,
                "Observed contribution levels cannot be fit by monotonic counts. Choose fixed thresholds."
            ),
            Self::Overflow => write!(
                formatter,
                "Estimated thresholds exceed supported count bounds. Choose fixed thresholds."
            ),
        }
    }
}
impl std::error::Error for PlanError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Calibration {
    pub thresholds: Thresholds,
    pub observed_levels: u8,
    pub positive_days: usize,
    pub fitted: bool,
    pub baseline_peak: u32,
}

/// Determine a feasible set of thresholds from every observed count/level.
pub fn fit_observed(snapshot: &ContributionSnapshot) -> Result<Calibration, PlanError> {
    let days = &snapshot.data().days;
    let mut present = [false; 5];
    let mut positive_days = 0;
    let mut peak = 0;
    for day in days {
        if (day.count == 0) != (day.level == Level::Empty) {
            return Err(PlanError::InconsistentObservations);
        }
        present[day.level as usize] = true;
        if day.count > 0 {
            positive_days += 1;
        }
        peak = peak.max(day.count);
    }
    let observed_levels = present[1..].iter().filter(|&&present| present).count() as u8;
    if positive_days == 0 {
        return Ok(Calibration {
            thresholds: Thresholds::default(),
            observed_levels,
            positive_days,
            fitted: false,
            baseline_peak: peak,
        });
    }
    let mut lower = [1; 4];
    let mut upper = [u32::MAX; 4];
    upper[0] = 1;
    for (index, (lo, hi)) in lower.iter_mut().zip(&mut upper).enumerate().skip(1) {
        for day in days {
            if (day.level as usize) < index + 1 {
                *lo = (*lo).max(day.count.checked_add(1).ok_or(PlanError::Overflow)?);
            } else {
                *hi = (*hi).min(day.count);
            }
        }
    }
    // Leave room for a distinct threshold at every higher level.
    for index in (1..3).rev() {
        upper[index] = upper[index].min(upper[index + 1].saturating_sub(1));
    }
    let defaults = Thresholds::default().minimums();
    let mut values = [1u32; 4];
    for index in 1..4 {
        let min = lower[index].max(
            values[index - 1]
                .checked_add(1)
                .ok_or(PlanError::Overflow)?,
        );
        if min > upper[index] {
            return Err(PlanError::InconsistentObservations);
        }
        values[index] = defaults[index].clamp(min, upper[index]);
    }
    let thresholds = Thresholds::try_from(values)?;
    if days
        .iter()
        .any(|day| thresholds.level(day.count) != day.level)
    {
        return Err(PlanError::InconsistentObservations);
    }
    Ok(Calibration {
        thresholds,
        observed_levels,
        positive_days,
        fitted: true,
        baseline_peak: peak,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Matches,
    Planned,
    ExistingAbove,
    PredictionBelow,
    Future,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanDay {
    pub date: NaiveDate,
    pub baseline_count: Option<u32>,
    pub observed_level: Option<Level>,
    pub target_level: Level,
    /// Pixel count before blending, an increment in additive mode.
    pub target_count: u32,
    /// Number of additions requested by the model, even on an over-budget plan.
    pub add: u32,
    pub projected_count: Option<u32>,
    pub projected_level: Option<Level>,
    pub outcome: Outcome,
    pub exceeds_daily_limit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSummary {
    pub requested_commits: u64,
    pub dates_with_additions: usize,
    pub known_days: usize,
    pub matching_days: usize,
    pub existing_above_target: usize,
    pub predicted_below_target: usize,
    pub future_targets: usize,
    pub missing_days: usize,
    pub daily_limit_violations: usize,
    pub total_limit_exceeded: bool,
    pub snapshot_total_mismatch: bool,
    pub model_converged: bool,
    /// Indicates whether the plan meets the Phase 3 planning prerequisites.
    /// Phase 4 must independently verify a user's explicit confirmation.
    pub within_generation_limits: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitPlan {
    pub schema_version: u32,
    pub profile: Profile,
    pub range: Range,
    pub snapshot_fetched_at: DateTime<Utc>,
    pub settings: PlanSettings,
    pub calibration: Calibration,
    pub planned_thresholds: Thresholds,
    pub predicted_thresholds: Thresholds,
    pub target: PixelArt,
    pub summary: PlanSummary,
    pub days: Vec<PlanDay>,
}

fn relative_thresholds(
    initial: Thresholds,
    baseline_peak: u32,
    projected_peak: u32,
) -> Result<Thresholds, PlanError> {
    if baseline_peak == 0 || projected_peak <= baseline_peak {
        return Ok(initial);
    }
    let original = initial.minimums();
    let mut scaled = [1u32; 4];
    for index in 1..4 {
        let numerator = u128::from(original[index]) * u128::from(projected_peak);
        let count = numerator.div_ceil(u128::from(baseline_peak));
        scaled[index] = u32::try_from(count).map_err(|_| PlanError::Overflow)?.max(
            scaled[index - 1]
                .checked_add(1)
                .ok_or(PlanError::Overflow)?,
        );
    }
    Thresholds::try_from(scaled)
}

fn plan_rows(
    calendar: &Calendar,
    snapshot: &ContributionSnapshot,
    target: &PixelArt,
    planned: Thresholds,
    forecast: Thresholds,
    settings: PlanSettings,
) -> Result<Vec<PlanDay>, PlanError> {
    let start = calendar.start().expect("validated dated calendar");
    let end = calendar.end().expect("validated dated calendar");
    let as_of = snapshot.data().fetched_at.date_naive();
    let count = end.signed_duration_since(start).num_days() as u64 + 1;
    (0..count)
        .map(|offset| {
            let date = start
                .checked_add_days(chrono::Days::new(offset))
                .expect("validated range");
            let point = calendar.point_at(date).expect("date in calendar");
            let target_level = target.get(point).expect("validated artwork");
            let target_count = planned.target_count(target_level);
            let observation = snapshot.day(date);
            let baseline_count = observation.map(|day| day.count);
            let observed_level = observation.map(|day| day.level);
            let add = baseline_count
                .map(|count| settings.blend.additions(count, target_count))
                .unwrap_or(0);
            let projected_count = baseline_count
                .map(|count| count.checked_add(add).ok_or(PlanError::Overflow))
                .transpose()?;
            let projected_level = projected_count.map(|count| forecast.level(count));
            // In additive mode an existing contribution is part of the desired result.
            let expected = match settings.blend {
                BlendMode::Target => target_level,
                BlendMode::Additive => planned.level(projected_count.unwrap_or_default()),
            };
            let outcome = match projected_level {
                None if date > as_of => Outcome::Future,
                None => Outcome::Missing,
                Some(level) if (level as u8) > (expected as u8) => Outcome::ExistingAbove,
                Some(level) if (level as u8) < (expected as u8) => Outcome::PredictionBelow,
                Some(_) if add != 0 => Outcome::Planned,
                Some(_) => Outcome::Matches,
            };
            Ok(PlanDay {
                date,
                baseline_count,
                observed_level,
                target_level,
                target_count,
                add,
                projected_count,
                projected_level,
                outcome,
                exceeds_daily_limit: add > settings.daily_limit,
            })
        })
        .collect()
}

pub fn build_plan(
    calendar: &Calendar,
    target: &PixelArt,
    snapshot: &ContributionSnapshot,
    settings: PlanSettings,
) -> Result<CommitPlan, PlanError> {
    let (Some(start), Some(end)) = (calendar.start(), calendar.end()) else {
        return Err(PlanError::UndatedCanvas);
    };
    if snapshot.data().start != start || snapshot.data().end != end {
        return Err(PlanError::RangeMismatch);
    }
    if target.width() != calendar.width()
        || target.height() != calendar.height()
        || target
            .pixels()
            .iter()
            .zip(calendar.mask())
            .any(|(&level, valid)| !valid && level != Level::Empty)
    {
        return Err(PlanError::InvalidArtwork);
    }
    if !(1..=MAX_TOTAL_LIMIT).contains(&settings.total_limit)
        || !(1..=MAX_DAILY_LIMIT).contains(&settings.daily_limit)
    {
        return Err(PlanError::InvalidBudget);
    }

    let calibration = if settings.model == ModelKind::Fixed {
        Calibration {
            thresholds: settings.fixed_thresholds,
            observed_levels: 0,
            positive_days: snapshot
                .data()
                .days
                .iter()
                .filter(|day| day.count > 0)
                .count(),
            fitted: false,
            baseline_peak: snapshot
                .data()
                .days
                .iter()
                .map(|day| day.count)
                .max()
                .unwrap_or(0),
        }
    } else {
        fit_observed(snapshot)?
    };

    let mut planned = calibration.thresholds;
    let (forecast, rows, converged) = {
        let mut pass = 0;
        loop {
            let rows = plan_rows(calendar, snapshot, target, planned, planned, settings)?;
            if settings.model != ModelKind::Relative || !calibration.fitted {
                break (planned, rows, true);
            }
            let peak = rows
                .iter()
                .filter_map(|row| row.projected_count)
                .max()
                .unwrap_or(0);
            let next =
                relative_thresholds(calibration.thresholds, calibration.baseline_peak, peak)?;
            if next == planned {
                break (planned, rows, true);
            }
            // Scale only the preview. Feeding the increased peak back into an
            // increment would grow the requested commits on every pass.
            if settings.blend == BlendMode::Additive {
                let rows = plan_rows(calendar, snapshot, target, planned, next, settings)?;
                break (next, rows, true);
            }
            pass += 1;
            let total = rows.iter().map(|row| u64::from(row.add)).sum::<u64>();
            if pass >= RELATIVE_PASSES
                || total > u64::from(settings.total_limit)
                || rows.iter().any(|row| row.exceeds_daily_limit)
            {
                let recalculated = plan_rows(calendar, snapshot, target, planned, next, settings)?;
                break (next, recalculated, false);
            }
            planned = next;
        }
    };
    let requested_commits = rows.iter().map(|row| u64::from(row.add)).sum::<u64>();
    let daily_limit_violations = rows.iter().filter(|row| row.exceeds_daily_limit).count();
    let future_targets = rows
        .iter()
        .filter(|row| row.outcome == Outcome::Future && row.target_level != Level::Empty)
        .count();
    let missing_days = rows
        .iter()
        .filter(|row| row.outcome == Outcome::Missing)
        .count();
    let total_limit_exceeded = requested_commits > u64::from(settings.total_limit);
    let snapshot_total_mismatch = snapshot.data().reported_total != snapshot.observed_total();
    let summary = PlanSummary {
        requested_commits,
        dates_with_additions: rows.iter().filter(|row| row.add != 0).count(),
        known_days: rows
            .iter()
            .filter(|row| row.baseline_count.is_some())
            .count(),
        matching_days: rows
            .iter()
            .filter(|row| matches!(row.outcome, Outcome::Matches | Outcome::Planned))
            .count(),
        existing_above_target: rows
            .iter()
            .filter(|row| row.outcome == Outcome::ExistingAbove)
            .count(),
        predicted_below_target: rows
            .iter()
            .filter(|row| row.outcome == Outcome::PredictionBelow)
            .count(),
        future_targets,
        missing_days,
        daily_limit_violations,
        total_limit_exceeded,
        snapshot_total_mismatch,
        model_converged: converged,
        within_generation_limits: requested_commits > 0
            && !total_limit_exceeded
            && daily_limit_violations == 0
            && missing_days == 0
            && future_targets == 0
            && converged
            && !snapshot_total_mismatch,
    };
    Ok(CommitPlan {
        schema_version: 1,
        profile: snapshot.data().profile.clone(),
        range: calendar.range(),
        snapshot_fetched_at: snapshot.data().fetched_at,
        settings,
        calibration,
        planned_thresholds: planned,
        predicted_thresholds: forecast,
        target: target.clone(),
        summary,
        days: rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::fixtures::{data, date, day};

    fn snapshot(
        calendar: &Calendar,
        through: NaiveDate,
        changes: &[(NaiveDate, u32, Level)],
        omitted: Option<NaiveDate>,
    ) -> ContributionSnapshot {
        let start = calendar.start().unwrap();
        let end = calendar.end().unwrap();
        let count = through.signed_duration_since(start).num_days() as u64 + 1;
        let days = (0..count)
            .filter_map(|offset| {
                let date = start.checked_add_days(chrono::Days::new(offset)).unwrap();
                if omitted == Some(date) {
                    return None;
                }
                let (_, (count, level)) = changes
                    .iter()
                    .find_map(|(when, count, level)| {
                        (*when == date).then_some((when, (*count, *level)))
                    })
                    .unwrap_or((&date, (0, Level::Empty)));
                Some(day(date, count, level))
            })
            .collect();
        ContributionSnapshot::try_from(data(start, end, through, days)).unwrap()
    }

    fn project(calendar: &Calendar, changes: &[(NaiveDate, Level)]) -> PixelArt {
        let mut art = PixelArt::new(calendar.width(), calendar.height()).unwrap();
        for (date, level) in changes {
            art.set(calendar.point_at(*date).unwrap(), *level);
        }
        art
    }

    #[test]
    fn additive_keeps_blank_days_and_adds_full_pixels_on_saturated_days() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let first = date(2024, 1, 1);
        let second = date(2024, 1, 2);
        let third = date(2024, 1, 3);
        let snap = snapshot(
            &calendar,
            date(2024, 12, 31),
            &[
                (first, 3, Level::Medium),
                (second, 10, Level::Max),
                (third, 3, Level::Medium),
            ],
            None,
        );
        let art = project(&calendar, &[(first, Level::High), (second, Level::Low)]);
        let mut settings = PlanSettings {
            model: ModelKind::Fixed,
            ..Default::default()
        };
        let fill = build_plan(&calendar, &art, &snap, settings).unwrap();
        assert_eq!(fill.summary.requested_commits, 3);
        assert_eq!(fill.summary.existing_above_target, 2);
        settings.blend = BlendMode::Additive;
        let add = build_plan(&calendar, &art, &snap, settings).unwrap();
        assert_eq!(add.summary.requested_commits, 7);
        assert_eq!(add.summary.existing_above_target, 0);
        assert_eq!(add.summary.matching_days, 366);
        for (day, (increment, after)) in add.days.iter().zip([(6, 9), (1, 11), (0, 3)]) {
            assert_eq!((day.add, day.projected_count), (increment, Some(after)));
        }
        settings.daily_limit = 5;
        settings.total_limit = 6;
        let limited = build_plan(&calendar, &art, &snap, settings).unwrap();
        assert_eq!(limited.summary.daily_limit_violations, 1);
        assert!(limited.summary.total_limit_exceeded);
        assert!(!limited.summary.within_generation_limits);
    }

    #[test]
    fn relative_overlay_scales_colors_once_and_blocks_future_pixels() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let first = date(2024, 1, 1);
        let snap = snapshot(&calendar, first, &[(first, 10, Level::Max)], None);
        let art = project(
            &calendar,
            &[(first, Level::Max), (date(2024, 1, 2), Level::Low)],
        );
        let settings = PlanSettings {
            blend: BlendMode::Additive,
            model: ModelKind::Relative,
            ..Default::default()
        };
        let plan = build_plan(&calendar, &art, &snap, settings).unwrap();
        assert_eq!(
            plan.days[0].add,
            plan.calibration.thresholds.target_count(Level::Max)
        );
        assert!(plan.predicted_thresholds.minimums()[3] > plan.planned_thresholds.minimums()[3]);
        assert!(plan.summary.model_converged);
        assert_eq!(plan.days[1].add, 0);
        assert_eq!(plan.summary.future_targets, 1);
        assert!(!plan.summary.within_generation_limits);
    }

    #[test]
    fn additive_rejects_overflow() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let first = date(2024, 1, 1);
        let snap = snapshot(&calendar, first, &[(first, 1, Level::Low)], None);
        let art = project(&calendar, &[(first, Level::Max)]);
        let settings = PlanSettings {
            blend: BlendMode::Additive,
            model: ModelKind::Fixed,
            fixed_thresholds: Thresholds::try_from([1, 2, 3, u32::MAX]).unwrap(),
            ..Default::default()
        };
        assert_eq!(
            build_plan(&calendar, &art, &snap, settings),
            Err(PlanError::Overflow)
        );
    }

    #[test]
    fn observed_fit_matches_all_samples_and_rejects_contradictions() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let changes = [
            (date(2024, 1, 1), 1, Level::Low),
            (date(2024, 1, 2), 15, Level::Low),
            (date(2024, 1, 3), 16, Level::Medium),
            (date(2024, 1, 4), 30, Level::Medium),
            (date(2024, 1, 5), 44, Level::High),
            (date(2024, 1, 6), 60, Level::Max),
            (date(2024, 1, 7), 120, Level::Max),
        ];
        let snap = snapshot(&calendar, date(2024, 12, 31), &changes, None);
        let model = fit_observed(&snap).unwrap();
        assert_eq!(model.thresholds.minimums(), [1, 16, 31, 45]);
        assert_eq!(model.observed_levels, 4);
        assert!(
            snap.data()
                .days
                .iter()
                .all(|day| model.thresholds.level(day.count) == day.level)
        );
        let bad = snapshot(
            &calendar,
            date(2024, 12, 31),
            &[
                (date(2024, 1, 1), 5, Level::Low),
                (date(2024, 1, 2), 3, Level::High),
            ],
            None,
        );
        assert_eq!(fit_observed(&bad), Err(PlanError::InconsistentObservations));
        let empty = snapshot(&calendar, date(2024, 12, 31), &[], None);
        assert!(!fit_observed(&empty).unwrap().fitted);
    }

    #[test]
    fn fixed_plan_adds_only_the_positive_difference_and_reports_conflicts() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let dates = [date(2024, 1, 1), date(2024, 1, 2), date(2024, 1, 3)];
        let snap = snapshot(
            &calendar,
            date(2024, 12, 31),
            &[
                (dates[0], 1, Level::Low),
                (dates[1], 12, Level::Max),
                (dates[2], 3, Level::Medium),
            ],
            None,
        );
        let target = project(
            &calendar,
            &[(dates[0], Level::High), (dates[2], Level::Medium)],
        );
        let plan = build_plan(
            &calendar,
            &target,
            &snap,
            PlanSettings {
                model: ModelKind::Fixed,
                ..PlanSettings::default()
            },
        )
        .unwrap();
        assert_eq!(plan.days.len(), 366);
        assert_eq!(plan.days[0].add, 5);
        assert_eq!(plan.days[0].projected_count, Some(6));
        assert_eq!(plan.days[0].outcome, Outcome::Planned);
        assert_eq!(plan.days[1].add, 0);
        assert_eq!(plan.days[1].outcome, Outcome::ExistingAbove);
        assert_eq!(plan.days[2].outcome, Outcome::Matches);
        assert_eq!(plan.summary.requested_commits, 5);
        assert_eq!(plan.summary.existing_above_target, 1);
        assert!(plan.summary.within_generation_limits);
    }

    #[test]
    fn budget_is_reported_without_silent_truncation() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let snap = snapshot(&calendar, date(2024, 12, 31), &[], None);
        let mut art = PixelArt::new(calendar.width(), calendar.height()).unwrap();
        for day in &snap.data().days {
            art.set(calendar.point_at(day.date).unwrap(), Level::Max);
        }
        let plan = build_plan(
            &calendar,
            &art,
            &snap,
            PlanSettings {
                model: ModelKind::Fixed,
                total_limit: 100,
                daily_limit: 5,
                ..PlanSettings::default()
            },
        )
        .unwrap();
        assert_eq!(plan.summary.requested_commits, 3660);
        assert_eq!(plan.summary.daily_limit_violations, 366);
        assert!(plan.summary.total_limit_exceeded);
        assert!(!plan.summary.within_generation_limits);
        assert!(plan.days.iter().all(|day| day.add == 10));
    }

    #[test]
    fn future_and_missing_data_are_not_assumed_empty() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let snap = snapshot(&calendar, date(2024, 1, 2), &[], Some(date(2024, 1, 2)));
        let target = project(
            &calendar,
            &[
                (date(2024, 1, 1), Level::Low),
                (date(2024, 1, 2), Level::Max),
                (date(2024, 1, 3), Level::Max),
            ],
        );
        let plan = build_plan(&calendar, &target, &snap, PlanSettings::default()).unwrap();
        assert_eq!(plan.days[1].outcome, Outcome::Missing);
        assert_eq!(plan.days[2].outcome, Outcome::Future);
        assert_eq!(plan.days[1].add, 0);
        assert_eq!(plan.days[2].add, 0);
        assert_eq!(plan.summary.requested_commits, 1);
        assert_eq!(plan.summary.missing_days, 1);
        assert_eq!(plan.summary.future_targets, 1);
        assert!(!plan.summary.within_generation_limits);
    }

    #[test]
    fn relative_forecast_is_recomputed_and_bounded() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let snap = snapshot(
            &calendar,
            date(2024, 12, 31),
            &[(date(2024, 1, 1), 1, Level::Low)],
            None,
        );
        let target = project(&calendar, &[(date(2024, 1, 2), Level::Max)]);
        let plan = build_plan(
            &calendar,
            &target,
            &snap,
            PlanSettings {
                model: ModelKind::Relative,
                daily_limit: 25,
                ..PlanSettings::default()
            },
        )
        .unwrap();
        assert!(!plan.summary.model_converged);
        assert!(!plan.summary.within_generation_limits);
        assert!(
            plan.predicted_thresholds.target_count(Level::Max)
                > plan.planned_thresholds.target_count(Level::Max)
        );
        assert_eq!(plan.days[1].outcome, Outcome::PredictionBelow);
    }

    #[test]
    fn validates_range_dimensions_thresholds_and_budgets() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let snap = snapshot(&calendar, date(2024, 12, 31), &[], None);
        let art = PixelArt::new(calendar.width(), calendar.height()).unwrap();
        assert_eq!(
            build_plan(
                &calendar,
                &art,
                &snap,
                PlanSettings {
                    total_limit: MAX_TOTAL_LIMIT + 1,
                    ..PlanSettings::default()
                }
            ),
            Err(PlanError::InvalidBudget)
        );
        assert_eq!(
            Thresholds::try_from([1, 3, 3, 10]),
            Err(PlanError::InvalidThresholds)
        );
        let sim = Calendar::new(Range::Simulation).unwrap();
        assert_eq!(
            build_plan(&sim, &art, &snap, PlanSettings::default()),
            Err(PlanError::UndatedCanvas)
        );
        assert_eq!(
            build_plan(
                &Calendar::new(Range::Year(2023)).unwrap(),
                &art,
                &snap,
                PlanSettings::default()
            ),
            Err(PlanError::RangeMismatch)
        );
        let mut invalid = art;
        invalid.set(pixel_core::Point { x: 0, y: 0 }, Level::Max);
        assert_eq!(
            build_plan(&calendar, &invalid, &snap, PlanSettings::default()),
            Err(PlanError::InvalidArtwork)
        );
    }

    #[test]
    fn inconsistent_snapshot_total_blocks_generation_readiness() {
        let calendar = Calendar::new(Range::Year(2024)).unwrap();
        let actual = snapshot(&calendar, date(2024, 12, 31), &[], None);
        let mut inconsistent = actual.data().clone();
        inconsistent.reported_total = 1;
        let snapshot = ContributionSnapshot::try_from(inconsistent).unwrap();
        let target = project(&calendar, &[(date(2024, 1, 1), Level::Low)]);
        let plan = build_plan(&calendar, &target, &snapshot, PlanSettings::default()).unwrap();
        assert_eq!(plan.summary.requested_commits, 1);
        assert!(plan.summary.snapshot_total_mismatch);
        assert!(!plan.summary.within_generation_limits);
    }
}
