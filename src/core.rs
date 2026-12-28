use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::error::IndeterminateOffset;
use time::{Date, Duration, OffsetDateTime, UtcOffset};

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
    #[error("There is no activity running, currently.")]
    NoCurrentlyRunningActivity,
    #[error("Can not start activity in the future. Start: {starttime}, Now: {now}")]
    StarttimeInFuture {
        now: OffsetDateTime,
        starttime: OffsetDateTime,
    },
    #[error("Unsupported combination of parameters for new")]
    UnknownParameters,
    #[error("No activity at index {index}. Valid indices: 0..{count}.")]
    IndexOutOfRange { index: usize, count: usize },
    #[error("'{name}' is still running and has no end time to amend. End it first.")]
    NoEndTimeToAmend { name: String },
}

/// A change to a start or end time: either an absolute time of day
/// (keeping the original date) or a signed shift relative to the current value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimeAmendment {
    Absolute(time::Time),
    Relative(Duration),
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct Activity {
    pub name: String,
    pub start: OffsetDateTime,
    pub end: Option<OffsetDateTime>,
}
pub fn today() -> Date {
    OffsetDateTime::now_utc().date()
}
fn with_local(offset_time: OffsetDateTime) -> Result<OffsetDateTime, ActivityError> {
    let now = UtcOffset::current_local_offset()?;
    Ok(offset_time.replace_offset(now))
}

impl Activity {
    pub fn depth(&self) -> usize {
        self.name.split(":").count()
    }
    pub fn trim_name_by_depth(&self, depth: &usize) -> String {
        if &self.depth() <= depth {
            self.name.to_string()
        } else {
            let splt = self.name.split(":").take(*depth);
            itertools::intersperse(splt, ":").collect()
        }
    }
    pub fn with_depth(&self, depth: &usize) -> Activity {
        let new_name = self.trim_name_by_depth(depth);
        Activity {
            name: new_name,
            ..*self
        }
    }
    pub fn end_now(&mut self) -> Result<(), ActivityError> {
        let now = OffsetDateTime::now_local()?;
        self.end(now)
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
    pub fn amend(
        &mut self,
        start: Option<TimeAmendment>,
        end: Option<TimeAmendment>,
    ) -> Result<(), ActivityError> {
        let new_start = match start {
            Some(TimeAmendment::Absolute(t)) => self.start.replace_time(t),
            Some(TimeAmendment::Relative(d)) => self.start + d,
            None => self.start,
        };
        let new_end = match (end, self.end) {
            (Some(_), None) => {
                return Err(ActivityError::NoEndTimeToAmend {
                    name: self.name.clone(),
                })
            }
            (Some(TimeAmendment::Absolute(t)), Some(e)) => Some(e.replace_time(t)),
            (Some(TimeAmendment::Relative(d)), Some(e)) => Some(e + d),
            (None, e) => e,
        };
        if let Some(e) = new_end {
            if e <= new_start {
                return Err(ActivityError::EndtimeBeforeStarttime {
                    endtime: e,
                    starttime: new_start,
                });
            }
        }
        self.start = new_start;
        self.end = new_end;
        Ok(())
    }
    pub fn duration(&self) -> time::Duration {
        match self.end {
            Some(end) => end - self.start,
            None => OffsetDateTime::now_utc() - self.start,
        }
    }
    pub fn from(
        name: String,
        start: Option<OffsetDateTime>,
        end: Option<OffsetDateTime>,
        duration: Option<Duration>,
    ) -> Result<Activity, ActivityError> {
        let new = Activity::new(name);

        match (new, start, end, duration) {
            (Ok(new), None, None, None) => Ok(new),
            (Ok(mut new), Some(start), None, None) => {
                let now = OffsetDateTime::now_local()?;
                let start = with_local(start)?;
                if start > now {
                    return Err(ActivityError::StarttimeInFuture {
                        now,
                        starttime: start,
                    });
                };
                new.start = start;
                Ok(new)
            }
            (Ok(mut new), Some(start), Some(end), None) => {
                let start = with_local(start)?;
                new.start = start;
                let end = with_local(end)?;
                new.end(end)?;
                Ok(new)
            }
            (Ok(mut new), None, None, Some(duration)) => {
                new.end = Some(new.start);
                new.start -= duration;
                Ok(new)
            }
            (Ok(mut new), Some(start), None, Some(duration)) => {
                let start = with_local(start)?;
                new.start = start;
                let end_time = with_local(start)? + duration;
                new.end(end_time)?;
                Ok(new)
            }
            _ => Err(ActivityError::UnknownParameters),
        }
    }
}
