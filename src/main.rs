use clap::{Parser, Subcommand};
use serde::de::Error;
use serde::{Deserialize, Serialize};
use serde_json::Result;
use time::OffsetDateTime;

fn configpath() -> String {
    let home: String = std::env::var("HOME").unwrap();
    let config_path: String = format!("{}/.time_sheet.json", home);
    return config_path;
}
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Status,
    Log,
    Do { name: String },
    End, // TODO: Switch to end one and start another one
}

#[derive(Serialize, Deserialize, Debug)]
struct Activity {
    name: String,
    start: OffsetDateTime,
    end: Option<OffsetDateTime>,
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
        println!(
            "Currently working on {:?} since {:?}.",
            activities[index].name, activities[index].start
        );
    } else {
        println!("Currently not working on anything.");
    }
}

fn start(activities: &mut Vec<Activity>, name: String) {
    let cur = current(activities);
    match cur {
        Some(cur) => println!("Already active! {:?}.", cur),
        None => {
            println!("Starting {:?}.", name);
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
        println!(
            "Finished {:?} at {:?} after {:?}.",
            activities[index].name, now, "Unknown"
        );
        activities[index].end = Some(now);
    }
}
fn print_log(activities: &Vec<Activity>) {
    for ele in activities {
        println!("{:?}", ele);
    }
    println!("{:?} activities logged.", activities.len());
}

fn read_content(path: String) -> Vec<Activity> {
    let result = std::fs::read_to_string(path);
    let result: String = match result {
        Ok(result) => result,
        Err(error) => String::new(),
    };

    let result: Vec<Activity> = match serde_json::from_str(&result) {
        Ok(result) => result,
        Err(error) => Vec::new(),
    };
    return result;
}

fn main() {
    let cli = Cli::parse();

    let mut content = read_content(configpath());

    match &cli.command {
        Some(Commands::Status) => status(&content),
        Some(Commands::Do { name }) => start(content.as_mut(), name.to_string()),
        Some(Commands::Log) => print_log(&content),
        Some(Commands::End) => end(content.as_mut()),

        None => {}
    }
    write_content(content, configpath());
}
use std::fs::File;
use std::io::Write;

fn write_content(content: Vec<Activity>, configpath: String) {
    let j = serde_json::to_vec(&content).expect("Unable to serialize json.");
    let mut file = File::create(configpath).expect("Couldn't create empty file");
    println!("Writing to file {:?}", configpath);

    file.write_all(&j).expect("Unable to write file");
}
