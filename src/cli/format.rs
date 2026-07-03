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
pub fn fmt_hours_minutes_seconds(hours: i64, minutes: i64, seconds: i64) -> String {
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
pub fn fmt_duration(d: time::Duration) -> String {
    let hours = d.whole_hours();
    let minutes = d.whole_minutes() - hours * 60;
    let seconds = d.whole_seconds() - minutes * 60 - hours * 60 * 60;

    fmt_hours_minutes_seconds(hours, minutes, seconds)
}
