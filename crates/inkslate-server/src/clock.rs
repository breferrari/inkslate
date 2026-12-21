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
    fn both_forms() {
        let at: Zoned = "2026-12-20T14:32:07.5+01:00[Europe/Berlin]"
            .parse()
            .unwrap();
        let moment = moment(&at);
        assert_eq!(moment.utc, "2026-12-20T13:32:07Z");
        assert_eq!(moment.stamp, "Dec 20 · 14:32");
    }
}
