use crate::cli::commands::Commands;
use crate::cli::format::fmt_activity;
use crate::cli::views;
use crate::core::{today, Activity, ActivityError};
use crate::io::{read_content, write_content, StorageError};
use thiserror::Error;
use time::{Date, Duration, OffsetDateTime};

fn current(activities: &Vec<Activity>) -> Option<&Activity> {
    let index = activities.iter().position(|ac| ac.end == None);
    if let Some(index) = index {
        return Some(&activities[index]);
    } else {
        return None;
    }
}

fn status(activities: &Vec<Activity>) {
    let index = activities.iter().position(|ac| ac.end == None);
    if let Some(index) = index {
        views::current_activity(activities, index);
    } else {
        println!("Currently not working on anything.");
    }
}
fn summarize(activities: &Vec<Activity>, when: Option<Date>) {
    let when = match when {
        Some(when) => when,
        None => today(),
    };
    views::summary(activities, when)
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
            return Err(ActivityError::AnotherActivityIsActive {
                other: cur
                    .expect("There was a value here in the line above")
                    .clone(),
            })
        }
        Ok(new) => {
            println!("Started {:}", new);
            activities.push(new);
            Ok(())
        }
        Err(err) => Err(err),
    }
}

fn end(
    activities: &mut Vec<Activity>,
    ago: Option<Duration>,
    at: Option<OffsetDateTime>,
) -> Result<(), ActivityError> {
    let index = activities.iter().position(|ac| ac.end == None);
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
                println!("Finished! {:}", activities[index]);
                Ok(())
            }
            Err(err) => Err(err),
        }
    } else {
        Err(ActivityError::NoCurrentlyRunningActivity)
    }
}

fn print_log(activities: &Vec<Activity>, when: Option<Date>) {
    match when {
        Some(when) => println!("Activities on {}", when),
        None => (),
    }
    if when.is_some() {}
    for ele in activities {
        match when {
            Some(when) => {
                if ele.start.date() == when {
                    println!("{:}", fmt_activity(ele))
                }
            }
            None => println!("{:}", fmt_activity(ele)),
        }
    }
}

fn abort(activities: &mut Vec<Activity>) -> Result<(), ActivityError> {
    let last = activities.last();
    match last {
        Some(last) if last.end.is_some() => Err(ActivityError::NoCurrentlyRunningActivity),
        Some(_) => {
            let aborted = activities.pop();
            println!(
                "Aborted {:}",
                aborted.expect("I just matched the last activity and now its gone.")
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
        Commands::Log { when } => {
            print_log(&content, *when);
            Ok(())
        }
        Commands::End { ago, at } => end(content.as_mut(), *ago, *at),
        Commands::Did {
            name,
            begin,
            end,
            duration,
        } => start(content.as_mut(), name.to_string(), *begin, *end, *duration),
        Commands::Abort => abort(content.as_mut()),
        Commands::Summarize { when } => {
            summarize(content.as_mut(), *when);
            Ok(())
        }
    }?;
    write_content(content)?;
    Ok(())
}
