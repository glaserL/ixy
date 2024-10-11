use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

fn configpath() -> String {
    let home: String = std::env::var("HOME").unwrap();
    let config_path: String = format!("{}/.dev_time_sheet.json", home);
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
use std::fmt::{self, Debug};
#[derive(Serialize, Deserialize)]
struct Activity {
    name: String,
    start: OffsetDateTime,
    end: Option<OffsetDateTime>,
}
fn fmt_duration(d: time::Duration) -> String {
    let hours = d.whole_hours();
    let minutes = d.whole_minutes() - hours * 60;
    let seconds = d.whole_seconds() - minutes * 60 - hours * 60 * 60;
    let duration_fmt = if hours > 0 {
        format!("{}h{}m{}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m{}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    };
    return duration_fmt;
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let duration = match self.end {
            Some(end) => end.sub(self.start),
            None => OffsetDateTime::now_utc().sub(self.start),
        };
        let duration_fmt = fmt_duration(duration);
        write!(f, "{: >11} | {}", duration_fmt, self.name)
    }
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
        println!(
            "Finished! {:}",
            activities[index]
        );
    } else {
        println!("Currently not working on anything.");
    }
}
fn print_log(activities: &Vec<Activity>) {
    for ele in activities {
        println!("{:}", ele);
    }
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
use std::ops::Sub;

fn write_content(content: Vec<Activity>, configpath: String) {
    let j = serde_json::to_vec(&content).expect("Unable to serialize json.");
    let mut file = File::create(configpath).expect("Couldn't create empty file");

    file.write_all(&j).expect("Unable to write file");
}
