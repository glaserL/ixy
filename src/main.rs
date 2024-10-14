mod cli;
mod parse;
mod store;
use cli::{get_cli, Commands};
use std::fmt;
use store::{read_content, write_content, Activity};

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
        println!("Running: {}", activities[index]);
    } else {
        println!("Currently not working on anything.");
    }
}

type Result<T> = std::result::Result<T, ActivityCreationError>;

// Define our error types. These may be customized for our error handling cases.
// Now we will be able to write our own errors, defer to an underlying error
// implementation, or do something in between.
#[derive(Debug, Clone)]
struct ActivityCreationError;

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

fn build_activity(
    name: String,
    start: Option<OffsetDateTime>,
    end: Option<OffsetDateTime>,
    duration: Option<Duration>,
) -> Result<Activity> {
    match (start, end, duration) {
        (Some(start), Some(end), None) => Ok(Activity {
            name,
            start,
            end: Some(end),
        }),
        (Some(start), None, Some(duration)) => Ok(Activity {
            name,
            start,
            end: Some(start + duration),
        }),
        (None, None, None) => Ok(Activity {
            name,
            start: OffsetDateTime::now_utc(),
            end: None,
        }),
        (Some(start), None, None) => Ok(Activity {
            name,
            start,
            end: None,
        }),
        _ => Err(ActivityCreationError),
    }
}

fn start(
    activities: &mut Vec<Activity>,
    name: String,
    since: Option<OffsetDateTime>,
    end: Option<OffsetDateTime>,
    duration: Option<Duration>,
) {
    let cur = current(activities);
    let new = build_activity(name, since, end, duration);
    match new {
        Ok(Activity { end: None, .. }) if cur.is_some() => {
            println!("Already running {:}!", cur.unwrap())
        }
        Ok(new) => {
            println!("Started {:}", new);
            activities.push(new);
        }
        Err(err) => println!("{:}", err),
    }
}

fn end(activities: &mut Vec<Activity>) {
    let index = activities.iter().position(|ac| ac.end == None);
    if let Some(index) = index {
        let now = OffsetDateTime::now_utc();
        activities[index].end = Some(now);
        println!("Finished! {:}", activities[index]);
    } else {
        println!("Currently not working on anything.");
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
                    println!("{:}", ele)
                }
            }
            None => println!("{:}", ele),
        }
    }
}

fn main() {
    let cli = get_cli();

    let mut content = read_content();

    match &cli.command {
        Some(Commands::Status) => status(&content),
        Some(Commands::Do { name, since }) => {
            start(content.as_mut(), name.to_string(), *since, None, None)
        }
        Some(Commands::Log { when, .. }) => print_log(&content, *when),
        Some(Commands::End) => end(content.as_mut()),
        Some(Commands::Did {
            name,
            begin,
            end,
            duration,
        }) => {
            start(content.as_mut(), name.to_string(), *begin, *end, *duration);
        }
        None => {}
    }
    write_content(content);
}
