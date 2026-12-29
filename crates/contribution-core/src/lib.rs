//! Calendar ranges and reversible Sunday-first date coordinates.

use chrono::{Datelike, Days, NaiveDate};
use pixel_core::Point;
use serde::{Deserialize, Serialize};

pub mod github;
pub mod planner;

pub const DAYS_PER_WEEK: usize = 7;
pub const FIRST_WEEKDAY: chrono::Weekday = chrono::Weekday::Sun;
pub const MIN_YEAR: i32 = 1970;
pub const MAX_YEAR: i32 = 9999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Range {
    Year(i32),
    Recent52 { end: NaiveDate },
    Simulation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Calendar {
    range: Range,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
    anchor: Option<NaiveDate>,
    width: usize,
}

impl Calendar {
    pub fn new(range: Range) -> Result<Self, &'static str> {
        let (start, end) = match range {
            Range::Year(year) if (MIN_YEAR..=MAX_YEAR).contains(&year) => (
                NaiveDate::from_ymd_opt(year, 1, 1).ok_or("invalid year")?,
                NaiveDate::from_ymd_opt(year, 12, 31).ok_or("invalid year")?,
            ),
            Range::Year(_) => return Err("year must be 1970–9999"),
            Range::Recent52 { end } if (MIN_YEAR..=MAX_YEAR).contains(&end.year()) => (
                end.checked_sub_days(Days::new(363))
                    .ok_or("invalid start date")?,
                end,
            ),
            Range::Recent52 { .. } => return Err("invalid end date"),
            Range::Simulation => {
                return Ok(Self {
                    range,
                    start: None,
                    end: None,
                    anchor: None,
                    width: 52,
                });
            }
        };
        let anchor = start
            .checked_sub_days(Days::new(u64::from(start.weekday().num_days_from_sunday())))
            .ok_or("invalid week anchor")?;
        let width = (end.signed_duration_since(anchor).num_days() / 7 + 1) as usize;
        Ok(Self {
            range,
            start: Some(start),
            end: Some(end),
            anchor: Some(anchor),
            width,
        })
    }

    pub fn range(&self) -> Range {
        self.range
    }
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        DAYS_PER_WEEK
    }
    pub fn start(&self) -> Option<NaiveDate> {
        self.start
    }
    pub fn end(&self) -> Option<NaiveDate> {
        self.end
    }

    pub fn date_at(&self, point: Point) -> Option<NaiveDate> {
        if point.x >= self.width || point.y >= DAYS_PER_WEEK {
            return None;
        }
        let date = self
            .anchor?
            .checked_add_days(Days::new((point.x * 7 + point.y) as u64))?;
        if date < self.start? || date > self.end? {
            return None;
        }
        Some(date)
    }

    pub fn point_at(&self, date: NaiveDate) -> Option<Point> {
        if date < self.start? || date > self.end? {
            return None;
        }
        let offset = date.signed_duration_since(self.anchor?).num_days() as usize;
        Some(Point {
            x: offset / 7,
            y: offset % 7,
        })
    }

    pub fn valid(&self, point: Point) -> bool {
        point.x < self.width
            && point.y < DAYS_PER_WEEK
            && (self.range == Range::Simulation || self.date_at(point).is_some())
    }

    pub fn mask(&self) -> Vec<bool> {
        (0..self.width * DAYS_PER_WEEK)
            .map(|i| {
                self.valid(Point {
                    x: i % self.width,
                    y: i / self.width,
                })
            })
            .collect()
    }

    /// Map new row-major cells to old indices. Date preservation is applied when both
    /// calendars are dated, and position preservation is used for simulations.
    pub fn mapping_from(&self, old: &Self, preserve_dates: bool) -> Vec<Option<usize>> {
        (0..self.width * DAYS_PER_WEEK)
            .map(|i| {
                let new_point = Point {
                    x: i % self.width,
                    y: i / self.width,
                };
                if !self.valid(new_point) {
                    return None;
                }
                let old_point = if preserve_dates && self.start.is_some() && old.start.is_some() {
                    old.point_at(self.date_at(new_point)?)?
                } else {
                    new_point
                };
                old.valid(old_point)
                    .then_some(old_point.y * old.width + old_point.x)
            })
            .collect()
    }

    /// First visible cell of each month, with a stable column for SVG labels.
    pub fn month_labels(&self) -> Vec<(usize, &'static str)> {
        let Some(mut date) = self.start else {
            return Vec::new();
        };
        let mut labels = Vec::new();
        let mut last_month = 0;
        while date <= self.end.unwrap() {
            if date.month() != last_month {
                const MONTHS: [&str; 12] = [
                    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov",
                    "Dec",
                ];
                labels.push((
                    self.point_at(date).unwrap().x,
                    MONTHS[(date.month() - 1) as usize],
                ));
                last_month = date.month();
            }
            let Some(next) = date.succ_opt() else { break };
            date = next;
        }
        labels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn leap_year_with_54_columns_and_partial_weeks() {
        let calendar = Calendar::new(Range::Year(2028)).unwrap();
        assert_eq!(calendar.width(), 54);
        assert_eq!(
            calendar.point_at(date(2028, 1, 1)),
            Some(Point { x: 0, y: 6 })
        );
        assert_eq!(
            calendar.point_at(date(2028, 12, 31)),
            Some(Point { x: 53, y: 0 })
        );
        assert!(!calendar.valid(Point { x: 0, y: 5 }));
        assert!(!calendar.valid(Point { x: 53, y: 1 }));
        assert_eq!(calendar.mask().iter().filter(|&&v| v).count(), 366);
    }

    #[test]
    fn dates_roundtrip_for_multiple_years() {
        for year in 1970..=2040 {
            let cal = Calendar::new(Range::Year(year)).unwrap();
            let mut d = cal.start().unwrap();
            while d <= cal.end().unwrap() {
                let p = cal.point_at(d).unwrap();
                assert_eq!(cal.date_at(p), Some(d));
                assert_eq!(p.y, d.weekday().num_days_from_sunday() as usize);
                d = d.succ_opt().unwrap();
            }
        }
        let nonleap = Calendar::new(Range::Year(2023)).unwrap();
        assert_eq!(nonleap.mask().iter().filter(|&&v| v).count(), 365);
        assert!(Calendar::new(Range::Year(0)).is_err());
    }

    #[test]
    fn recent_range_crosses_year_and_contains_364_days() {
        let end = date(2025, 1, 8);
        let cal = Calendar::new(Range::Recent52 { end }).unwrap();
        assert_eq!(cal.start(), Some(date(2024, 1, 11)));
        assert_eq!(cal.width(), 53);
        assert_eq!(cal.mask().iter().filter(|&&v| v).count(), 364);
        assert_eq!(cal.date_at(cal.point_at(end).unwrap()), Some(end));
        assert!(cal.point_at(date(2025, 1, 9)).is_none());
    }

    #[test]
    fn simulation_and_range_mapping() {
        let sim = Calendar::new(Range::Simulation).unwrap();
        assert_eq!(sim.width(), 52);
        assert!(sim.mask().iter().all(|v| *v));
        assert!(sim.date_at(Point { x: 0, y: 0 }).is_none());
        let year = Calendar::new(Range::Year(2024)).unwrap();
        let recent = Calendar::new(Range::Recent52 {
            end: date(2024, 12, 31),
        })
        .unwrap();
        let p = recent.point_at(date(2024, 6, 1)).unwrap();
        let old = year.point_at(date(2024, 6, 1)).unwrap();
        assert_eq!(
            recent.mapping_from(&year, true)[p.y * recent.width() + p.x],
            Some(old.y * year.width() + old.x)
        );
    }
}
