mod cli;
mod parse;
mod store;
use clap::{Command, CommandFactory, Parser};
use clap_complete::{generate, Generator};
use cli::{Cli, Commands};
use std::io;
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

fn print_completions<G: Generator>(gen: G, cmd: &mut Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut io::stdout());
}

fn main() -> Result<(), GenericError> {
    let cli = Cli::parse();

    let mut content = match read_content() {
        Ok(content) => content,
        Err(err) => {
            println!("Error reading timesheet! {:?}, {:?}", err, err);
            return Err(err);
        }
    };
    if let Some(shell) = cli.shell {
        let mut cmd = Cli::command();
        eprintln!("Generating completion file for {:}...", shell);
        print_completions(shell, &mut cmd);
    }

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

#[cfg(test)]
mod tests {
    use assert_cmd::Command;
    use predicates::{boolean::PredicateBooleanExt, prelude::predicate};
    use std::io::Write;
    use tempfile::NamedTempFile;

    const SINGLE_ACTIVITY_LIST: &str =
        "[{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":null}]";

    #[test]
    #[ignore] // FIXME(#32)
    fn add_activity_simple() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .assert()
            .success()
            .stdout(predicate::str::contains("activity"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn add_activity_with_begin() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .arg("--since")
            .arg("14:00")
            .assert()
            .success()
            .stdout(predicate::str::contains("Started"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn status_nothing() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        let assert = cmd.env("IXY_LOG", file.path()).arg("status").assert();
        assert.success().stdout(predicate::str::contains(
            "Currently not working on anything.",
        ));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn status_when_running_shows_activity() {
        let mut add = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        add.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .assert()
            .success();
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        let assert = cmd.env("IXY_LOG", file.path()).arg("status").assert();
        assert
            .success()
            .stdout(predicate::str::contains("activity"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn add_while_running_fails() {
        let mut add = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        add.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .assert()
            .success();
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("will_fail")
            .assert()
            .success()
            .stdout(predicate::str::contains("Already running"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn reads_log_file_from_env_var() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(SINGLE_ACTIVITY_LIST.as_bytes()).unwrap();

        let assert = cmd.env("IXY_LOG", file.path()).arg("log").assert();
        assert.success().stdout(predicate::str::contains("break"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn log_filters_today() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(SINGLE_ACTIVITY_LIST.as_bytes()).unwrap();

        let assert = cmd
            .env("IXY_LOG", file.path())
            .arg("log")
            .arg("today")
            .assert();
        assert
            .success()
            .stdout(predicate::str::contains("break").not());
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn did_time_span() {
        let mut add = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        add.env("IXY_LOG", file.path())
            .arg("did")
            .arg("activity")
            .arg("--from")
            .arg("15:00")
            .arg("--until")
            .arg("16:00")
            .assert()
            .success();
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("log")
            .arg("today")
            .assert()
            .success()
            .stdout(predicate::str::contains("activity"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn did_start_time_and_duration() {
        let mut add = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        add.env("IXY_LOG", file.path())
            .arg("did")
            .arg("activity")
            .arg("--from")
            .arg("15:00")
            .arg("--for")
            .arg("3h")
            .assert()
            .success();
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("log")
            .arg("today")
            .assert()
            .success()
            .stdout(predicate::str::contains("activity"));
    }
}
