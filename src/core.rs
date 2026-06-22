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
                let start = if start > now { start - Duration::DAY } else { start };
                new.start = start;
                Ok(new)
            }
            (Ok(mut new), Some(start), Some(end), None) => {
                let now = OffsetDateTime::now_local()?;
                let start = with_local(start)?;
                let end = with_local(end)?;
                let start = if start > now && end < start {
                    start - Duration::DAY
                } else {
                    start
                };
                new.start = start;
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

#[cfg(test)]
mod tests {
    use super::*;
    use time::util::local_offset::{set_soundness, Soundness};

    fn now_local() -> OffsetDateTime {
        unsafe { set_soundness(Soundness::Unsound) };
        OffsetDateTime::now_local().expect("local time unavailable in test")
    }

    #[test]
    fn from_with_future_start_rolls_to_yesterday() {
        let future = now_local() + Duration::hours(1);
        let activity = Activity::from("test".to_string(), Some(future), None, None)
            .expect("rollover should succeed");
        assert!(activity.start < now_local(), "start should be in the past after rollover");
    }

    #[test]
    fn from_with_end_past_midnight_rolls_start_to_yesterday() {
        let now = now_local();
        let start = now.replace_time(time::macros::time!(23:30));
        let end = now.replace_time(time::macros::time!(0:30));
        let activity = Activity::from("test".to_string(), Some(start), Some(end), None)
            .expect("cross-midnight span should succeed after rollover");
        assert!(activity.start < activity.end.unwrap(), "start must be before end");
        assert!(activity.end.unwrap() - activity.start < Duration::hours(2), "span should be ~1h");
    }

    #[test]
    fn from_with_past_start_is_unchanged() {
        let past = now_local() - Duration::hours(1);
        let activity = Activity::from("test".to_string(), Some(past), None, None)
            .expect("past start should succeed");
        let delta = (activity.start - past).abs();
        assert!(delta < Duration::seconds(2), "past start should not be modified");
    }
}
