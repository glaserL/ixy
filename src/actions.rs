use std::path::Path;

use crate::cli::commands::{Commands, ExportFormat};
use crate::cli::views;
use crate::core::{today, Activity, ActivityError};
use crate::export;
use crate::io::{read_content, write_content, StorageError};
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
#[allow(clippy::too_many_arguments)]
fn export(
    activities: &[Activity],
    format: &ExportFormat,
    from: Option<Date>,
    to: Option<Date>,
    filter: Option<&str>,
    output: Option<&Path>,
    force: bool,
) -> Result<(), export::ExportError> {
    let selected: Vec<&Activity> = activities
        .iter()
        .filter(|a| {
            let day = a.start.date();
            if from.is_some_and(|from| day < from) || to.is_some_and(|to| day > to) {
                return false;
            }
            if filter.is_some_and(|prefix| !a.name.starts_with(prefix)) {
                return false;
            }
            if a.end.is_none() {
                println!("[WARN] {:} is still in progress. Skipping.", a.name);
                return false;
            }
            true
        })
        .collect();
    let rendered = export::render(format, &selected);
    match output {
        None => print!("{rendered}"),
        Some(path) => {
            export::write(path, format, &rendered, force)?;
            println!(
                "Exported {:} activities to {:}",
                selected.len(),
                path.display()
            );
        }
    }
    Ok(())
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

fn print_log(activities: &[Activity], when: Option<Date>, limit: &usize) {
    let mut indices: Vec<usize> = match when {
        Some(when) => activities
            .iter()
            .filter(|a| a.start.date() == when)
            .enumerate()
            .map(|(i, _)| i)
            .collect(),
        None => activities.iter().enumerate().map(|(i, _)| i).collect(),
    };
    if *limit > 0 {
        let limit = std::cmp::min(*limit, indices.len());
        indices = indices[indices.len() - limit..].to_vec();
    }

    views::log(activities, indices, when)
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
    ExportError(#[from] export::ExportError),
}

enum PostAction {
    Write,
    NoOp,
}
pub fn run(command: &Commands) -> Result<(), IxyError> {
    let mut content = read_content()?;
    let post_action: Result<PostAction, IxyError> = match command {
        Commands::Status => {
            status(&content);
            Ok(PostAction::NoOp)
        }
        Commands::Do { name, since } => {
            start(content.as_mut(), name.to_string(), *since, None, None)?;
            Ok(PostAction::Write)
        }
        Commands::Log { when, limit } => {
            print_log(&content, *when, limit);
            Ok(PostAction::NoOp)
        }
        Commands::End { ago, at } => {
            end(content.as_mut(), *ago, *at)?;
            Ok(PostAction::Write)
        }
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
        Commands::Summarize { when, depth } => {
            summarize(content.as_mut(), *when, depth);
            Ok(PostAction::NoOp)
        }
        Commands::Export {
            format,
            from,
            to,
            filter,
            output,
            force,
        } => {
            export(
                &content,
                format,
                *from,
                *to,
                filter.as_deref(),
                output.as_deref(),
                *force,
            )?;
            Ok(PostAction::NoOp)
        }
    };
    match post_action {
        Ok(PostAction::Write) => write_content(content)?,
        Ok(PostAction::NoOp) => {}
        Err(err) => return Err(err),
    }

    Ok(())
}
