use serde::{Deserialize, Serialize};
use std::io::Write;
use std::ops::Sub;
use std::{fmt, fs::File};
use time::error::IndeterminateOffset;
use time::{Duration, OffsetDateTime, UtcOffset};

pub type ActivityResult<T> = Result<T, ActivityCreationError>;

// Define our error types. These may be customized for our error handling cases.
// Now we will be able to write our own errors, defer to an underlying error
// implementation, or do something in between.
#[derive(Debug, Clone)]
pub struct ActivityCreationError;

// Generation of an error is completely separate from how it is displayed.
// There's no need to be concerned about cluttering complex logic with the display style.
//
// Note that we don't store any extra info about the errors. This means we can't state
// which string failed to parse without modifying our types to carry that information.
impl fmt::Display for ActivityCreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Invalid combination of Activity data")
    }
}
#[derive(Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    pub start: OffsetDateTime,
    pub end: Option<OffsetDateTime>,
}

fn with_local(
    offset_time: OffsetDateTime,
) -> Result<OffsetDateTime,ActivityCreationError > {
    return UtcOffset::current_local_offset().map(|offset| offset_time.replace_offset(offset)).map_err(|_| ActivityCreationError);
}

impl Activity {
    pub fn end_now(&mut self) {
        let now = OffsetDateTime::now_local();
        match now {
            Ok(now) => self.end(now),
            Err(_) => println!("Couldn't create time!"),
        }
    }
    pub fn end(&mut self, when: OffsetDateTime) {
        self.end = Some(when);
    }
    pub fn new(name: String) -> std::result::Result<Activity, IndeterminateOffset> {
        let now = OffsetDateTime::now_local();
        now.map(|r| Activity {
            name,
            start: r,
            end: None,
        })
    }
    pub fn from(
        name: String,
        start: Option<OffsetDateTime>,
        end: Option<OffsetDateTime>,
        duration: Option<Duration>,
    ) -> ActivityResult<Activity> {
        let new = Activity::new(name);

        let new = match (new, start, end, duration) {
            (Ok(mut new), Some(start), None, None) => {
                return with_local(start).map(|local| { new.start = local; return new; });
            }
            (Ok(mut new), Some(_), Some(end), None) => {
                return with_local(end).map(|local| { new.end(local); return new; });
            }
            (Ok(mut new), None, None, Some(duration)) => {
                new.end = Some(new.start);
                new.start = new.start - duration;
                return Ok(new);
            }
            (Ok(mut new), Some(start), None, Some(duration)) => {
                return with_local(start + duration).map(|local| { new.end(local); return new; });
            }
            _ => Err(ActivityCreationError),
        };
        return new;
    }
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
