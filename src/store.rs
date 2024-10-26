use polars::frame::DataFrame;
use serde::{Deserialize, Serialize};
use std::error;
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

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Activity {
    pub name: String,
    pub start: OffsetDateTime,
    pub end: Option<OffsetDateTime>,
}

fn with_local(offset_time: OffsetDateTime) -> Result<OffsetDateTime, ActivityCreationError> {
    return UtcOffset::current_local_offset()
        .map(|offset| offset_time.replace_offset(offset))
        .map_err(|_| ActivityCreationError);
}

impl Activity {
    pub fn end_now(&mut self) -> Result<(), ActivityCreationError> {
        let now = OffsetDateTime::now_local();

        return now
            .map_err(|_| ActivityCreationError)
            .and_then(|end| self.end(end));
    }

    pub fn end(&mut self, when: OffsetDateTime) -> Result<(), ActivityCreationError> {
        let when = with_local(when);
        println!("Trying to end {:?} at {:?}", self, when);
        if when.as_ref().is_ok_and(|x| *x > self.start) {
            self.end = Some(when.unwrap());
        } else {
            return Err(ActivityCreationError);
        }
        Ok(())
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
            (Ok(new), None, None, None) => Ok(new),
            (Ok(mut new), Some(start), None, None) => {
                return with_local(start).map(|local| {
                    new.start = local;
                    return new;
                });
            }
            (Ok(mut new), Some(start), Some(end), None) => {
                let start = with_local(start);
                let end = with_local(end);
                new.end(end.unwrap())?;
                new.start = start.unwrap();
                return Ok(new);
            }
            (Ok(mut new), None, None, Some(duration)) => {
                new.end = Some(new.start);
                new.start = new.start - duration;
                return Ok(new);
            }
            (Ok(mut new), Some(start), None, Some(duration)) => {
                return with_local(start + duration).map(|local| {
                    new.end(local).unwrap();
                    return new;
                });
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

#[derive(Debug)]
pub enum GenericError {
    IOError(std::io::Error),
    ParseError(serde_json::Error),
}
impl error::Error for GenericError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match *self {
            GenericError::IOError(ref e) => Some(e),
            // The cause is the underlying implementation error type. Is implicitly
            // cast to the trait object `&error::Error`. This works because the
            // underlying type already implements the `Error` trait.
            GenericError::ParseError(ref e) => Some(e),
        }
    }
}
impl fmt::Display for GenericError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Issue when reading time_sheet data.")
    }
}

impl From<std::io::Error> for GenericError {
    fn from(e: std::io::Error) -> Self {
        GenericError::IOError(e)
    }
}

impl From<serde_json::Error> for GenericError {
    fn from(e: serde_json::Error) -> Self {
        GenericError::ParseError(e)
    }
}
fn read_content_inner(path: &str) -> Result<Vec<Activity>, GenericError> {
    let check = std::fs::exists(path);
    let _init: Result<(), GenericError> = match check {
        Ok(check) => {
            if !check {
                println!("Created file at {:}", path);
                std::fs::write(path, "[]").map_err(|err| GenericError::IOError(err))
            } else {
                Ok(())
            }
        }
        Err(err) => Err(GenericError::IOError(err)),
    };

    let result = std::fs::read_to_string(path)
        .map_err(|err| {
            println!("{:?}", err);
            GenericError::IOError(err)
        })
        .and_then(|ok: String| {
            let result = serde_json::from_str(&ok);
            result.map_err(|err| GenericError::ParseError(err))
        });
    return result;
}
pub fn read_content() -> Result<Vec<Activity>, GenericError> {
    let result = read_content_inner(&configpath());

    return result;
}
pub fn read_dataframe() -> DataFrame {
    use polars::prelude::*;

    let mut file = std::fs::File::open(&configpath()).unwrap();
    JsonReader::new(&mut file)
        .finish()
        .unwrap()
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
            GenericError::IOError(_) => {
                return Err(String::from("There should be no IO Error here."))
            }
            GenericError::ParseError(_) => return Ok(()),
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
            GenericError::IOError(_) => {
                return Err(String::from("There should be no IO Error here."))
            }
            GenericError::ParseError(_) => return Ok(()),
        }
    }
}
