use jiff::{Timestamp, Zoned};

/// One instant, in the two forms a frame needs.
pub(crate) struct Moment {
    /// RFC 3339, UTC, to the second.
    pub(crate) utc: String,
    /// `MMM DD · HH:MM` in the host's timezone, for the payload-age stamp.
    pub(crate) stamp: String,
}

pub(crate) fn now() -> Moment {
    moment(&Zoned::now())
}

/// The instant `seconds` from now, as RFC 3339 UTC to the second.
pub(crate) fn after(seconds: u64) -> String {
    let now = Timestamp::now().as_second();
    let then = now.saturating_add(i64::try_from(seconds).unwrap_or(i64::MAX));
    Timestamp::from_second(then)
        .unwrap_or(Timestamp::MAX)
        .to_string()
}

/// Whether an RFC 3339 time has been reached. Text that is not a time is due.
pub(crate) fn is_due(at: &str) -> bool {
    at.parse::<Timestamp>()
        .map_or(true, |at| at <= Timestamp::now())
}

/// `HH:MM` in the host's timezone, for the time a description was served.
pub(crate) fn answer_time() -> String {
    Zoned::now().strftime("%H:%M").to_string()
}

/// Seconds since the Unix epoch.
pub(crate) fn unix_now() -> u64 {
    u64::try_from(Timestamp::now().as_second()).unwrap_or(0)
}

/// `HH:MM` in the host's timezone for a time in Unix seconds.
pub(crate) fn hour_minute(unix: u64) -> String {
    instant(unix)
        .to_zoned(jiff::tz::TimeZone::system())
        .strftime("%H:%M")
        .to_string()
}

/// A time in Unix seconds as RFC 3339 UTC.
pub(crate) fn utc(unix: u64) -> String {
    instant(unix).to_string()
}

fn instant(unix: u64) -> Timestamp {
    Timestamp::from_second(i64::try_from(unix).unwrap_or(i64::MAX)).unwrap_or(Timestamp::MAX)
}

/// `HH:MM:SS` in the host's timezone, for log lines.
pub(crate) fn log_time() -> String {
    Zoned::now().strftime("%H:%M:%S").to_string()
}

fn moment(at: &Zoned) -> Moment {
    let instant = at.timestamp();
    let to_the_second = Timestamp::from_second(instant.as_second()).unwrap_or(instant);
    Moment {
        utc: to_the_second.to_string(),
        stamp: at.strftime("%b %d · %H:%M").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_times() {
        assert!(is_due("2020-01-01T00:00:00Z"));
        assert!(is_due(&after(0)));
        assert!(!is_due(&after(3600)));
        assert!(is_due("not a time"));
        assert!(!is_due(&after(u64::MAX)));
    }

    #[test]
    fn unix_times() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(1_798_000_000), "2026-12-23T04:26:40Z");
        assert_eq!(hour_minute(unix_now()).len(), 5);
        assert_eq!(utc(u64::MAX), Timestamp::MAX.to_string());
    }

    #[test]
    fn both_forms() {
        let at: Zoned = "2026-12-20T14:32:07.5+01:00[Europe/Berlin]"
            .parse()
            .unwrap();
        let moment = moment(&at);
        assert_eq!(moment.utc, "2026-12-20T13:32:07Z");
        assert_eq!(moment.stamp, "Dec 20 · 14:32");
    }
}
