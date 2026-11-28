//! Rendering an instant counted from the Unix epoch as a calendar date in UTC.
//!
//! The instance stores every instant as seconds since the epoch
//! ([`check_in::StoredState`](crate::check_in::StoredState)); a person reading
//! an answer needs a date. Nothing here reads a clock or a time zone: UTC is
//! the only zone rendered, which is what keeps the output of a given instant
//! identical on every host.

use std::time::Duration;

/// `since_epoch` as an RFC 3339 instant in UTC, to the second.
///
/// Leap seconds are not represented: a Unix timestamp has no room for one, so
/// the rendered second is the POSIX second, exactly as it is stored.
pub fn rfc3339_utc(since_epoch: Duration) -> String {
    let seconds = since_epoch.as_secs();
    let days = (seconds / 86_400) as i64;
    let within_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    let (hour, minute, second) = (within_day / 3_600, (within_day / 60) % 60, within_day % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// `since_epoch` as an RFC 3339 calendar date in UTC, without the time.
pub fn iso8601_day(since_epoch: Duration) -> String {
    let (year, month, day) = civil_from_days((since_epoch.as_secs() / 86_400) as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Howard Hinnant's `civil_from_days`, the algorithm behind every
/// days-since-epoch to calendar conversion:
/// <https://howardhinnant.github.io/date_algorithms.html#civil_from_days>
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_instants_render_as_rfc_3339_in_utc() {
        for (seconds, expected) in [
            (0, "1970-01-01T00:00:00Z"),
            (1, "1970-01-01T00:00:01Z"),
            (86_399, "1970-01-01T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_772_150_341, "2026-02-26T23:59:01Z"),
            (1_772_409_541, "2026-03-01T23:59:01Z"),
            (2_147_483_647, "2038-01-19T03:14:07Z"),
        ] {
            assert_eq!(rfc3339_utc(Duration::from_secs(seconds)), expected);
        }
    }

    #[test]
    fn the_day_is_the_instant_without_its_time() {
        assert_eq!(
            iso8601_day(Duration::from_secs(1_772_150_341)),
            "2026-02-26"
        );
    }
}
