mod cli;
mod parse;
mod store;
use clap::{
    error::{ContextKind, ContextValue, ErrorKind},
    Command, CommandFactory, Parser,
};
use clap_complete::{generate, Generator};
use cli::{Cli, Commands};
use std::{collections::HashSet, io, usize};
use store::{read_content, write_content, Activity, ActivityError, StorageError};

use time::{Date, Duration, OffsetDateTime};

use crate::store::fmt_duration;

fn current(activities: &Vec<Activity>) -> Option<&Activity> {
    let index = activities.iter().position(|ac| ac.end == None);
    if let Some(index) = index {
        return Some(&activities[index]);
    } else {
        return None;
    }
}

fn sum_activity_durations_when(activities: &Vec<Activity>, when: Date, name: &str) -> Duration {
    activities
        .iter()
        .filter(move |a| a.start.date() == when)
        .filter(|a| a.name == name)
        .map(|a| Activity::duration(a))
        .into_iter()
        .sum()
}
fn todays_activity_names(activities: &Vec<Activity>) -> HashSet<String> {
    let today = OffsetDateTime::now_utc().date();
    activity_names_on_day(activities, today)
}
fn activity_names_on_day(activities: &Vec<Activity>, when: Date) -> HashSet<String> {
    activities
        .iter()
        .filter(move |a| a.start.date() == when)
        .map(|a| a.name.clone())
        .into_iter()
        .collect::<HashSet<_>>()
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
        println!("Currently not working on anything.");
        Ok(())
    }
}

fn pretty_datetime(a: Option<OffsetDateTime>) -> String {
    if a.is_none() {
        return String::from("..");
    }
    let a = a.unwrap();

    return format!("{: >2}:{:0>2}", a.hour(), a.minute());
}

fn color_str(value: &str, color: &str) -> String {
    format!("\x1B[{:}m{:}\x1B[0m", color, value)
}

fn bold(value: &str) -> String {
    color_str(value, "1")
}
fn fmt_activity(a: &Activity) -> String {
    let dur = fmt_duration(Activity::duration(a));
    let dur = bold(&dur);
    let start = pretty_datetime(Some(a.start));
    let end = if a.end.is_some() {
        pretty_datetime(a.end)
    } else {
        String::from(" now ")
    };

    format!("{start}-{end} | {dur:>17} | {:}", a.name)
}

fn today() -> Date {
    OffsetDateTime::now_utc().date()
}

fn amount_width(dur: Duration) -> usize {
    let width: usize = (dur.whole_minutes() / 15)
        .try_into()
        .expect("You took longer than 18446744073709551615*15 minutes for that task?!");
    return width;
}

fn block_view(dur: Duration, max_width: usize) -> String {
    let block_char = "▬";

    let width = amount_width(dur);
    let bar = block_char.repeat(width);
    format!("{bar:<max_width$}")
}

fn print_summary(activities: &Vec<Activity>, when: Option<Date>) {
    let when = match when {
        Some(date) => date,
        None => today(),
    };
    println!("\nSummary for {:}", bold(&format!("{when}")));
    println!("-------------------------------------------");
    let activity_names = activity_names_on_day(activities, when);
    let align_left = activity_names.iter().max_by_key(|n| n.len());
    let align_left = match align_left {
        Some(align_left) => align_left.len(),
        None => 0,
    };
    let max_bar_width = activity_names
        .iter()
        .map(|name| sum_activity_durations_when(activities, when, &name))
        .map(amount_width)
        .max();
    let max_bar_width = match max_bar_width {
        Some(max_bar_width) => max_bar_width,
        None => 0,
    };

    for name in activity_names {
        let duration = sum_activity_durations_when(activities, when, &name);
        let name = format!("{name:>width$}", width = align_left);
        println!(
            "{name} | {:} | {:}",
            block_view(duration, max_bar_width),
            fmt_duration(duration),
        )
    }
}

fn print_log(activities: &Vec<Activity>, when: Option<Date>) {
    match when {
        Some(when) => println!("Activities on {}", when),
        None => (),
    }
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
    print_summary(activities, when);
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
            start(&mut content, name.to_string(), *since, None, None)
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
    use time::Duration;

    use crate::block_view;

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
    fn bar_plot_below_15min() {
        let dur = Duration::minutes(5);
        assert_eq!(block_view(dur, 0).len(), 0)
    }
}
