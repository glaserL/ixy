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
    pub fn duration(&self) -> time::Duration {
        let duration = match self.end {
            Some(end) => end - self.start,
            None => OffsetDateTime::now_utc() - self.start,
        };
        return duration;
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
                let now = OffsetDateTime::now_local()?;
                let start = with_local(start)?;
                if start > now {
                    return Err(ActivityError::StarttimeInFuture {
                        now,
                        starttime: start,
                    });
                };
                new.start = start;
                return Ok(new);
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
}
