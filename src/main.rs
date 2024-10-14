mod cli;
mod store;
mod parse;
use cli::{get_cli, Commands};
use store::{read_content, write_content, Activity};

use time::{Date, OffsetDateTime};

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

fn start(activities: &mut Vec<Activity>, name: String, since: Option<OffsetDateTime>) {
    let cur = current(activities);
    match cur {
        Some(cur) => println!("Already active! {:}", cur),
        None => {
            let new = match since {
                Some(since) => Activity {
                    name: name,
                    start: since,
                    end: None,
                },
                None => Activity {
                    name: name,
                    start: OffsetDateTime::now_utc(),
                    end: None,
                },
            };
            println!("Started {:}.", new);
            activities.push(new);
        }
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
        Some(Commands::Do { name, since }) => start(content.as_mut(), name.to_string(), *since),
        Some(Commands::Log { when, .. }) => print_log(&content, *when),
        Some(Commands::End) => end(content.as_mut()),
        None => {}
    }
    write_content(content);
}
