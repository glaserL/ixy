mod cli;
mod parse;
mod store;
use clap::{
    error::{ContextKind, ContextValue, ErrorKind},
    Command, CommandFactory, Parser,
};
use clap_complete::{generate, Generator};
use cli::{Cli, Commands};
use std::io;
use store::{read_content, write_content, Activity, ActivityError, StorageError};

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

fn print_completions<G: Generator>(gen: G, cmd: &mut Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut io::stdout());
}

fn display_error(err: ActivityError) {
    let cmd = Cli::command();
    let mut clap_err = clap::Error::new(ErrorKind::ValueValidation).with_cmd(&cmd);
    println!("{:}", err);
    match err {
        ActivityError::EndtimeBeforeStarttime { .. } => {
            clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        }
        ActivityError::CouldNotCreate(_) => {
            clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        }
        ActivityError::AnotherActivityIsActive { .. } => {
            clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        }
        ActivityError::UnknownParameters => {
            clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        }
        ActivityError::NoCurrentlyRunningActivity => {
            clap_err.insert(ContextKind::Custom, ContextValue::String(err.to_string()));
        }
    };

    clap_err.print().expect("shoudl print");
}

fn main() -> Result<(), StorageError> {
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
        print_completions(shell, &mut cmd);
    }

    let result = match &cli.command {
        Some(Commands::Status) => {
            status(&content);
            Ok(())
        }
        Some(Commands::Do { name, since }) => {
            start(content.as_mut(), name.to_string(), *since, None, None)
        }
        Some(Commands::Log { when, .. }) => {
            print_log(&content, *when);
            Ok(())
        }
        Some(Commands::End { ago, at }) => end(content.as_mut(), *ago, *at),
        Some(Commands::Did {
            name,
            begin,
            end,
            duration,
        }) => start(content.as_mut(), name.to_string(), *begin, *end, *duration),
        Some(Commands::Abort) => abort(content.as_mut()),
        None => Ok(()),
    };

    match result {
        Ok(_) => write_content(content),
        Err(err) => display_error(err),
    }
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
    fn end_with_time() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .arg("--since")
            .arg("10:00")
            .assert()
            .success()
            .stdout(predicate::str::contains("Started"));
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("end")
            .arg("--at")
            .arg("11:00")
            .assert()
            .success()
            .stdout(predicate::str::contains("activity"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn end_with_duration() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .arg("--since")
            .arg("10:00")
            .assert()
            .success()
            .stdout(predicate::str::contains("Started"));
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("end")
            .arg("--ago")
            .arg("5min")
            .assert()
            .success()
            .stdout(predicate::str::contains("activity"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn end_with_invalid_duration() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .assert()
            .success()
            .stdout(predicate::str::contains("Started"));
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("end")
            .arg("--ago")
            .arg("5min")
            .assert()
            .success()
            .stdout(predicate::str::contains(
                "The end time is before the start time",
            ));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn end_with_invalid_time() {
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();
        file.write_all("[]".as_bytes()).unwrap();
        cmd.env("IXY_LOG", file.path())
            .arg("do")
            .arg("activity")
            .arg("--since")
            .arg("10:30")
            .assert()
            .success()
            .stdout(predicate::str::contains("Started"));
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("end")
            .arg("--at")
            .arg("10:00")
            .assert()
            .success()
            .stdout(predicate::str::contains(
                "The end time is before the start time",
            ));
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
            .stdout(predicate::str::contains(
                "Another activity is currently active:",
            ));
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
            .success()
            .stdout(predicate::str::contains("Started"));
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("log")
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
            .success()
            .stdout(predicate::str::contains("Started"));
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
    fn abort_removes_the_currently_running() {
        let mut did = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();

        file.write_all("[]".as_bytes()).unwrap();
        did.env("IXY_LOG", file.path())
            .arg("did")
            .arg("first")
            .arg("--from")
            .arg("00:15")
            .arg("--until")
            .arg("00:30")
            .assert()
            .success();

        let mut current = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        current
            .env("IXY_LOG", file.path())
            .arg("do")
            .arg("running")
            .assert()
            .success();
        let mut abort = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        abort
            .env("IXY_LOG", file.path())
            .arg("abort")
            .assert()
            .success()
            .stdout(predicate::str::contains("Aborted"))
            .stdout(predicate::str::contains("running"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn abort_not_running_does_nothing() {
        let mut did = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        let mut file = NamedTempFile::new().unwrap();

        let keepalive = file.reopen().unwrap();
        println!("keepalive file {:?}", keepalive);
        file.write_all("[]".as_bytes()).unwrap();
        let path = file.path();
        println!("pointerpath {:?}", path);

        did.env("IXY_LOG", path)
            .arg("did")
            .arg("first")
            .arg("--from")
            .arg("00:15")
            .arg("--until")
            .arg("00:30")
            .assert()
            .stdout(predicate::str::contains("Started"))
            .success();

        let mut did = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        did.env("IXY_LOG", path)
            .arg("did")
            .arg("last")
            .arg("--from")
            .arg("00:35")
            .arg("--until")
            .arg("00:40")
            .assert()
            .stdout(predicate::str::contains("Started"))
            .success();
        let mut did = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        did.env("IXY_LOG", path)
            .arg("log")
            .assert()
            .success()
            .stdout(predicate::str::contains("first"))
            .stdout(predicate::str::contains("last"));
        let mut abort = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        abort
            .env("IXY_LOG", path)
            .arg("abort")
            .assert()
            .success()
            .stdout(predicate::str::contains(
                "There is no activity running, currently.",
            ));
    }
}
