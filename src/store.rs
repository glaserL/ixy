use serde::{Deserialize, Serialize};
use std::io::Write;
use std::ops::Sub;
use std::{fmt, fs::File};
use thiserror::Error;
use time::error::IndeterminateOffset;
use time::{Duration, OffsetDateTime, UtcOffset};

#[derive(Error, Debug)]
pub enum ActivityError {
    #[error("The end time is before the start time. Start: {starttime}, End: {endtime}")]
    EndtimeBeforeStarttime {
        endtime: OffsetDateTime,
        starttime: OffsetDateTime,
    },
    #[error("Could not create now with correct UTCOffset")]
    CouldNotCreate(#[from] IndeterminateOffset),
    #[error("Another activity is currently active: {other}")]
    AnotherActivityIsActive { other: Activity },
    #[error("Unsupported combination of parameters for new")]
    UnknownParameters,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct Activity {
    pub name: String,
    pub start: OffsetDateTime,
    pub end: Option<OffsetDateTime>,
}

fn with_local(offset_time: OffsetDateTime) -> Result<OffsetDateTime, ActivityError> {
    let now = UtcOffset::current_local_offset()?;
    Ok(offset_time.replace_offset(now))
}

impl Activity {
    pub fn end_now(&mut self) -> Result<(), ActivityError> {
        let now = OffsetDateTime::now_local()?;
        return self.end(now);
    }

    pub fn end(&mut self, when: OffsetDateTime) -> Result<(), ActivityError> {
        let when = with_local(when)?;
        if when > self.start {
            self.end = Some(when);
        } else {
            return Err(ActivityError::EndtimeBeforeStarttime {
                endtime: when,
                starttime: self.start,
            });
        }
        Ok(())
    }
    pub fn new(name: String) -> Result<Activity, ActivityError> {
        let now = OffsetDateTime::now_local()?;
        Ok(Activity {
            name,
            start: now,
            end: None,
        })
    }
    pub fn from(
        name: String,
        start: Option<OffsetDateTime>,
        end: Option<OffsetDateTime>,
        duration: Option<Duration>,
    ) -> Result<Activity, ActivityError> {
        let new = Activity::new(name);

        let new = match (new, start, end, duration) {
            (Ok(new), None, None, None) => Ok(new),
            (Ok(mut new), Some(start), None, None) => {
                return with_local(start).map(|local| {
                    new.start = local;
                    return new;
                });
            }
            (Ok(mut new), Some(start), Some(end), None) => {
                let start = with_local(start)?;
                new.start = start;
                let end = with_local(end)?;
                new.end(end)?;
                return Ok(new);
            }
            (Ok(mut new), None, None, Some(duration)) => {
                new.end = Some(new.start);
                new.start = new.start - duration;
                return Ok(new);
            }
            (Ok(mut new), Some(start), None, Some(duration)) => {
                let start = with_local(start)?;
                new.start = start;
                let end_time = with_local(start)? + duration;
                new.end(end_time)?;
                return Ok(new);
            }
            _ => Err(ActivityError::UnknownParameters),
        };
        return new;
    }
    pub fn duration(a: &Self) -> time::Duration {
        let duration = match a.end {
            Some(end) => end.sub(a.start),
            None => OffsetDateTime::now_utc().sub(a.start),
        };
        return duration;
    }
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let dur = Activity::duration(self);
        let duration_fmt = fmt_duration(dur);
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
    }else if minutes > 0 {
        format!("{}m{}s", minutes, seconds)
    } else {
        format!("<1m")
    };
    return duration_fmt;
}

fn configpath() -> String {
    let ixy_path = std::env::var("IXY_LOG");
    match ixy_path {
        Ok(ixy_path) => return ixy_path,
        Err(_) => {
            let home: String = std::env::var("HOME").unwrap();
            let config_path: String = format!("{}/.time_sheet.json", home);
            return config_path;
        }
    }
}

pub fn write_content(content: Vec<Activity>) {
    let j = serde_json::to_vec(&content).expect("Unable to serialize json.");
    let mut file = File::create(configpath()).expect("Couldn't create empty file");

    file.write_all(&j).expect("Unable to write file");
}

#[derive(Error, Debug)]
pub enum StorageError {
    #[error(transparent)]
    IOError(#[from] std::io::Error),
    #[error(transparent)]
    ParseError(#[from] serde_json::Error),
}

fn read_content_inner(path: &str) -> Result<Vec<Activity>, StorageError> {
    let check = std::fs::exists(path)?;
    if !check {
        println!("Initialized empty file at {:}", path);
        std::fs::write(path, "[]")?;
    }
    let result = std::fs::read_to_string(path)?;
    let result: Vec<Activity> = serde_json::from_str(&result)?;
    return Ok(result);
}
pub fn read_content() -> Result<Vec<Activity>, StorageError> {
    let result = read_content_inner(&configpath());

    return result;
}

#[cfg(test)]
mod tests {

    const SINGLE_ACTIVITY_LIST: &str = "[{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":[2024,289,16,28,16,805869000,2,0,0]}]";

    use tempfile::NamedTempFile;

    use super::*;

    #[test]
    fn file_with_data_is_parsed() {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(SINGLE_ACTIVITY_LIST.as_bytes()).unwrap();
        let data = read_content_inner(file.path().to_str().unwrap());
        assert!(data.is_ok(), "Data should be readable");
        assert_eq!(data.unwrap().len(), 1);
    }
    #[test]
    fn activity_can_be_parsed() {
        let raw = "{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":[2024,289,16,28,16,805869000,2,0,0]}";
        let activity: Result<Activity, serde_json::Error> = serde_json::from_str(&raw);

        assert!(activity.is_ok(), "Data should be readable");
        assert_eq!(activity.unwrap().name, "break");
    }

    #[test]
    fn empty_file_fails() -> std::result::Result<(), String> {
        let file = NamedTempFile::new().unwrap();
        let data = read_content_inner(file.path().to_str().unwrap());
        assert!(data.is_err(), "Empty file should fail");
        let error = data.err().unwrap();
        match error {
            StorageError::IOError(_) => {
                return Err(String::from("There should be no IO Error here."))
            }
            StorageError::ParseError(_) => return Ok(()),
        }
    }
    #[test]
    fn non_existant_file_results_in_empty_vector() {
        let file = NamedTempFile::new().unwrap();
        let path = file.path().to_owned();

        file.close().unwrap();
        let data = read_content_inner(path.to_str().unwrap());
        let empty_vec = Vec::new();
        assert!(data.is_ok(), "Data should be readable");
        assert_eq!(data.unwrap(), empty_vec);
    }
    #[test]
    fn file_with_bad_data_fail() -> std::result::Result<(), String> {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("This is pretty bad json to be honest".as_bytes())
            .unwrap();

        let data = read_content_inner(file.path().to_str().unwrap());

        assert!(data.is_err(), "Bad data should fail");
        let error = data.err().unwrap();
        match error {
            StorageError::IOError(_) => {
                return Err(String::from("There should be no IO Error here."))
            }
            StorageError::ParseError(_) => return Ok(()),
        }
    }
}
