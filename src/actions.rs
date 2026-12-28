use crate::cli::commands::Commands;
use crate::cli::views;
use crate::core::{today, Activity, ActivityError};
use crate::io::{read_content, write_content, StorageError};
use crate::tui;
use crate::core::TimeAmendment;
use thiserror::Error;
use time::{Date, Duration, OffsetDateTime};

fn current(activities: &[Activity]) -> Option<&Activity> {
    let index = activities.iter().position(|ac| ac.end.is_none());
    if let Some(index) = index {
        Some(&activities[index])
    } else {
        None
    }
}

fn status(activities: &[Activity]) {
    let index = activities.iter().position(|ac| ac.end.is_none());
    if let Some(index) = index {
        views::current_activity(activities, index);
    } else {
        println!("Currently not working on anything.");
    }
}
fn summarize(activities: &[Activity], when: Option<Date>, depth: &Option<usize>) {
    let when = match when {
        Some(when) => when,
        None => today(),
    };
    let mut filtered: Vec<Activity> = activities
        .iter()
        .filter(|a| a.start.date() == when)
        .cloned()
        .collect();

    if let Some(depth) = depth {
        filtered = filtered.iter().map(|a| a.with_depth(depth)).collect();
    }

    views::summary(&filtered, when)
}
fn start(
    activities: &mut Vec<Activity>,
    name: String,
    since: Option<OffsetDateTime>,
    end: Option<OffsetDateTime>,
    duration: Option<Duration>,
) -> Result<(), ActivityError> {
    let cur = current(activities);
    let new = Activity::from(name, since, end, duration);
    match new {
        Ok(Activity { end: None, .. }) if cur.is_some() => {
            Err(ActivityError::AnotherActivityIsActive {
                other: cur
                    .expect("There was a value here in the line above")
                    .clone(),
            })
        }
        Ok(new) => {
            views::start(activities, &new);
            activities.push(new);
            Ok(())
        }
        Err(err) => Err(err),
    }
}

fn end(
    activities: &mut [Activity],
    ago: Option<Duration>,
    at: Option<OffsetDateTime>,
) -> Result<(), ActivityError> {
    let index = activities.iter().position(|ac| ac.end.is_none());
    if let Some(index) = index {
        let end_time: Option<OffsetDateTime> = match (ago, at) {
            (Some(ago), None) => {
                let now = OffsetDateTime::now_local()?;
                Some(now - ago)
            }
            (None, Some(at)) => Some(at),
            (None, None) => None,
            _ => None,
        };
        let result = match end_time {
            Some(end_time) => activities[index].end(end_time),
            None => activities[index].end_now(),
        };
        match result {
            Ok(_) => {
                views::ended(activities, index);
                Ok(())
            }
            Err(err) => Err(err),
        }
    } else {
        Err(ActivityError::NoCurrentlyRunningActivity)
    }
}

fn print_log(activities: &[Activity], when: Option<Date>, limit: &usize, filter: Option<&str>) {
    let mut indices: Vec<usize> = activities
        .iter()
        .enumerate()
        .filter(|(_, a)| when.is_none_or(|when| a.start.date() == when))
        .filter(|(_, a)| filter.is_none_or(|prefix| a.name.starts_with(prefix)))
        .map(|(i, _)| i)
        .collect();
    if *limit > 0 {
        let limit = std::cmp::min(*limit, indices.len());
        indices = indices[indices.len() - limit..].to_vec();
    }

    views::log(activities, indices, when)
}

fn amend(
    activities: &mut [Activity],
    index: usize,
    name: Option<&str>,
    start: Option<TimeAmendment>,
    end: Option<TimeAmendment>,
) -> Result<(), ActivityError> {
    let count = activities.len();
    let position = count
        .checked_sub(index + 1)
        .ok_or(ActivityError::IndexOutOfRange { index, count })?;
    let activity = &mut activities[position];
    activity.amend(start, end)?;
    if let Some(name) = name {
        activity.name = name.to_string();
    }
    views::amended(activity, index);
    Ok(())
}

fn abort(activities: &mut Vec<Activity>) -> Result<(), ActivityError> {
    let last = activities.last();
    match last {
        Some(last) if last.end.is_some() => Err(ActivityError::NoCurrentlyRunningActivity),
        Some(_) => {
            let aborted = activities.pop();
            views::abort(
                activities,
                &aborted.expect("I just matched the last activity and now its gone."),
            );
            Ok(())
        }
        None => Err(ActivityError::NoCurrentlyRunningActivity),
    }
}
#[derive(Error, Debug)]
pub enum IxyError {
    #[error(transparent)]
    StorageError(#[from] StorageError),

    #[error(transparent)]
    ActivityError(#[from] ActivityError),

    #[error(transparent)]
    TuiError(#[from] tui::TuiError),
}
}
pub fn run(command: &Commands) -> Result<(), IxyError> {
    let mut content = read_content()?;
    match command {
        Commands::Status => {
            status(&content);
            Ok(())
        }
        Commands::Do { name, since } => {
            start(content.as_mut(), name.to_string(), *since, None, None)
        }
        Commands::Log { when, limit } => {
            print_log(&content, *when, limit);
            Ok(())
        }
        Commands::End { ago, at } => end(content.as_mut(), *ago, *at),
        Commands::Did {
            name,
            begin,
            end,
            duration,
        } => {
            start(content.as_mut(), name.to_string(), *begin, *end, *duration)?;
            Ok(PostAction::Write)
        }
        Commands::Abort => {
            abort(content.as_mut())?;
            Ok(PostAction::Write)
        }
        Commands::Edit => {
            if tui::run(content.as_mut())? {
                Ok(PostAction::Write)
            } else {
                Ok(PostAction::NoOp)
            }
        }
        Commands::Amend {
            index,
            name,
            start,
            end,
        } => {
            amend(content.as_mut(), *index, name.as_deref(), *start, *end)?;
            Ok(PostAction::Write)
        }
        Commands::Summarize { when, depth } => {
            summarize(content.as_mut(), *when, depth);
            Ok(())
        }
    }?;
    write_content(content)?;
    Ok(())
}
