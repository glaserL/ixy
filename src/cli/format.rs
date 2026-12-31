use std::fmt;
use time::OffsetDateTime;

use crate::core::Activity;

fn color_str(value: &str, color: &str) -> String {
    format!("\x1B[{:}m{:}\x1B[0m", color, value)
}

pub fn bold(value: &str) -> String {
    color_str(value, "1")
}
pub fn underline(value: &str) -> String {
    color_str(value, "4")
}
pub fn fmt_activity(a: &Activity) -> String {
    let dur = fmt_duration(Activity::duration(a));
    let dur = bold(&dur);
    let start = format_time(Some(a.start));
    let end = format_time(a.end);
    format!("{start}-{end} | {dur:>17} | {:}", a.name)
}
pub fn format_time(a: Option<OffsetDateTime>) -> String {
    match a {
        Some(a) => format!("{: >2}:{:0>2}", a.hour(), a.minute()),
        None => String::from(" ... "),
    }
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let duration_fmt = fmt_duration(self.duration());
        write!(f, "{: >11} | {}", duration_fmt, self.name)
    }
}
pub fn fmt_duration(d: time::Duration) -> String {
    let hours = d.whole_hours();
    if hours > 0 && d == time::Duration::hours(hours) {
        return format!("{hours}h");
    }

    let minutes = d.whole_minutes() - hours * 60;
    let seconds = d.whole_seconds() - minutes * 60 - hours * 60 * 60;

    if hours > 0 && seconds == 0 {
        format!("{}h{}m", hours, minutes)
    } else if hours > 0 {
        format!("{}h{}m{}s", hours, minutes, seconds)
    } else if minutes > 0 && seconds == 0 {
        format!("{}m", minutes)
    } else if minutes > 0 {
        format!("{}m{}s", minutes, seconds)
    } else {
        "<1m".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::fmt_duration;
    use time::Duration;

    #[test]
    fn omits_zero_minutes_for_whole_hours() {
        assert_eq!(fmt_duration(Duration::hours(3)), "3h");
    }

    #[test]
    fn preserves_other_duration_formats() {
        let hours = Duration::hours(3);
        assert_eq!(fmt_duration(hours + Duration::SECOND), "3h0m1s");
        assert_eq!(fmt_duration(hours + Duration::MINUTE), "3h1m");
        assert_eq!(fmt_duration(Duration::seconds(59)), "<1m");
    }
}
