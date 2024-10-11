mod store;
use clap::{Parser, Subcommand};
use store::{read_content, write_content, Activity};

use time::OffsetDateTime;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Status,
    Log,
    Do { name: String },
    End, // TODO: Switch to end one and start another one
}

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

fn start(activities: &mut Vec<Activity>, name: String) {
    let cur = current(activities);
    match cur {
        Some(cur) => println!("Already active! {:}.", cur),
        None => {
            println!("Started {:}.", name);
            activities.push(Activity {
                name: name,
                start: OffsetDateTime::now_utc(),
                end: None,
            })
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
fn print_log(activities: &Vec<Activity>) {
    for ele in activities {
        println!("{:}", ele);
    }
}

fn main() {
    let cli = Cli::parse();

    let mut content = read_content();

    match &cli.command {
        Some(Commands::Status) => status(&content),
        Some(Commands::Do { name }) => start(content.as_mut(), name.to_string()),
        Some(Commands::Log) => print_log(&content),
        Some(Commands::End) => end(content.as_mut()),
        None => {}
    }
    write_content(content);
}
