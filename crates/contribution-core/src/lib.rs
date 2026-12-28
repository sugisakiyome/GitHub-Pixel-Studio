//! Rules for mapping artwork to contribution calendars.

/// GitHub contribution calendars display one row for each weekday.
pub const DAYS_PER_WEEK: usize = 7;

/// The first weekday in a contribution calendar is Sunday.
pub const FIRST_WEEKDAY: chrono::Weekday = chrono::Weekday::Sun;
