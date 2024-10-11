use std::{fmt, fs::File};
use std::io::Write;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use std::ops::Sub;


#[derive(Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    pub start: OffsetDateTime,
    pub end: Option<OffsetDateTime>,
}
impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let duration = match self.end {
            Some(end) => end.sub(self.start),
            None => OffsetDateTime::now_utc().sub(self.start),
        };
        let duration_fmt = fmt_duration(duration);
        write!(f, "{: >11} | {}", duration_fmt, self.name)
    }
}
fn fmt_duration(d: time::Duration) -> String {
    let hours = d.whole_hours();
    let minutes = d.whole_minutes() - hours * 60;
    let seconds = d.whole_seconds() - minutes * 60 - hours * 60 * 60;
    let duration_fmt = if hours > 0 {
        format!("{}h{}m{}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m{}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    };
    return duration_fmt;
}


fn configpath() -> String {
    let home: String = std::env::var("HOME").unwrap();
    let config_path: String = format!("{}/.time_sheet.json", home);
    return config_path;
}

pub fn write_content(content: Vec<Activity>) {
    let j = serde_json::to_vec(&content).expect("Unable to serialize json.");
    let mut file = File::create(configpath()).expect("Couldn't create empty file");

    file.write_all(&j).expect("Unable to write file");
}
pub fn read_content() -> Vec<Activity> {
    let result = std::fs::read_to_string(configpath());
    let result: String = match result {
        Ok(result) => result,
        Err(_) => String::new(),
    };

    let result: Vec<Activity> = match serde_json::from_str(&result) {
        Ok(result) => result,
        Err(_) => Vec::new(),
    };
    return result;
}
