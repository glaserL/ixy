mod cli;
mod parse;
mod store;
use cli::{get_cli, Commands};
use store::{read_content, write_content, Activity, GenericError};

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

fn start(
    activities: &mut Vec<Activity>,
    name: String,
    since: Option<OffsetDateTime>,
    end: Option<OffsetDateTime>,
    duration: Option<Duration>,
) {
    let cur = current(activities);
    let new = Activity::from(name, since, end, duration);
    match new {
        Ok(Activity { end: None, .. }) if cur.is_some() => {
            println!("Already running {:}!", cur.unwrap())
        }
        Ok(new) => {
            println!("Started {:}", new);
            activities.push(new);
        }
        Err(err) => println!("{:?}", err),
    }
}

fn end(activities: &mut Vec<Activity>) {
    let index = activities.iter().position(|ac| ac.end == None);
    if let Some(index) = index {
        activities[index].end_now();
        println!("Finished! {:}", activities[index]);
    } else {
        println!("Currently not working on anything.");
    }
}

fn pretty_datetime(a: Option<OffsetDateTime>) -> String {
    if a.is_none() {
        return String::from("..");
    }
    let a = a.unwrap();

    return format!("{: >2}:{:0>2}", a.hour(), a.minute());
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
                    println!(
                        "{:} | {:}-{:}",
                        ele,
                        pretty_datetime(Some(ele.start)),
                        pretty_datetime(ele.end)
                    )
                }
            }
            None => println!(
                "{:} | {:}-{:}",
                ele,
                pretty_datetime(Some(ele.start)),
                pretty_datetime(ele.end)
            ),
        }
    }
}

fn main() -> Result<(), GenericError> {
    let cli = get_cli();

    let mut content = match read_content() {
        Ok(content) => content,
        Err(err) => {
            println!("Error reading timesheet! {:?}, {:?}", err, err);
            return Err(err);
        }
    };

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
    Ok(())
}
