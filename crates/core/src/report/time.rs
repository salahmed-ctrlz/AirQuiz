//! Dates for reports, without pulling in a calendar library.

use crate::model::Millis;

/// `2026-12-28 14:05` in the zone `offset_minutes` east of UTC.
pub(super) fn format(at: Millis, offset_minutes: i32) -> String {
    let seconds = local_seconds(at, offset_minutes);
    let (days, of_day) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let (year, month, day) = civil(days);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", of_day / 3600, of_day % 3600 / 60)
}

pub(super) fn local_seconds(at: Millis, offset_minutes: i32) -> i64 {
    at.div_euclid(1000).saturating_add(i64::from(offset_minutes) * 60)
}

/// Days since 1970-01-01 to a Gregorian date (H. Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}
