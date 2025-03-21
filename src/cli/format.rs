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
    let start = pretty_datetime(Some(a.start));
    let end = if a.end.is_some() {
        pretty_datetime(a.end)
    } else {
        String::from(" now ")
    };

    format!("{start}-{end} | {dur:>17} | {:}", a.name)
}
pub fn pretty_datetime(a: Option<OffsetDateTime>) -> String {
    if a.is_none() {
        return String::from("..");
    }
    let a = a.unwrap();

    return format!("{: >2}:{:0>2}", a.hour(), a.minute());
}
impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let duration_fmt = fmt_duration(self.duration());
        write!(f, "{: >11} | {}", duration_fmt, self.name)
    }
}
pub fn fmt_duration(d: time::Duration) -> String {
    let hours = d.whole_hours();
    let minutes = d.whole_minutes() - hours * 60;
    let seconds = d.whole_seconds() - minutes * 60 - hours * 60 * 60;
    let duration_fmt = if hours > 0 && seconds == 0 {
        format!("{}h{}m", hours, minutes)
    } else if hours > 0 {
        format!("{}h{}m{}s", hours, minutes, seconds)
    } else if minutes > 0 && seconds == 0 {
        format!("{}m", minutes)
    } else if minutes > 0 {
        format!("{}m{}s", minutes, seconds)
    } else {
        format!("<1m")
    };

    return duration_fmt;
}
