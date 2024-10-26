mod cli;
use chrono::NaiveDate;
use polars::{lazy::dsl::DatetimeArgs, prelude::*};
mod parse;
mod store;
use clap::{Command, CommandFactory, Parser};
use clap_complete::{generate, Generator};
use cli::{Cli, Commands};
use std::{env, io};
use store::{read_content, read_dataframe, write_content, Activity, GenericError};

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

fn end(activities: &mut Vec<Activity>, ago: Option<Duration>, at: Option<OffsetDateTime>) {
    let index = activities.iter().position(|ac| ac.end == None);
    if let Some(index) = index {
        let end_time: Option<OffsetDateTime> = match (ago, at) {
            (Some(ago), None) => OffsetDateTime::now_local()
                .and_then(|ok| Ok(ok - ago))
                .map_err(|err| {
                    println!("Something went wrong! {:?}", err);
                    err
                })
                .ok(),
            (None, Some(at)) => Some(at),
            (None, None) => None,
            _ => None,
        };
        let _ = match end_time {
            Some(end_time) => activities[index].end(end_time),
            None => activities[index].end_now(),
        }
        .and_then(|_| {
            println!("Finished! {:}", activities[index]);
            Ok(())
        })
        .map_err(|err| println!("Couldn't end activity: {:?}", err));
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

fn activities_to_df(activities: &Vec<Activity>) -> LazyFrame {
    let name = Series::new(
        "name".into(),
        activities
            .into_iter()
            .map(|e| e.name.to_string())
            .collect::<Vec<_>>(),
    );
    let start_day = Series::new(
        "start_day".into(),
        activities
            .into_iter()
            .map(|e| e.start.date().to_string())
            .collect::<Vec<_>>(),
    );
    let start_time = Series::new(
        "start_time".into(),
        activities
            .into_iter()
            .map(|e| e.start.time().to_string())
            .collect::<Vec<_>>(),
    );
    let end_day = Series::new(
        "end_day".into(),
        activities
            .into_iter()
            .map(|e| match e.end {
                Some(end) => Some(end.date().to_string()),
                None => None,
            })
            .collect::<Vec<_>>(),
    );
    let end_time = Series::new(
        "end_time".into(),
        activities
            .into_iter()
            .map(|e| match e.end {
                Some(end) => Some(end.time().to_string()),
                None => None,
            })
            .collect::<Vec<_>>(),
    );
    let df = df! ("name" => name, "start_day" => start_day, "start_time" => start_time, "end_day" => end_day, "end_time" => end_time).unwrap();
    df.clone()
        .lazy()
        .with_column(col("start_day").cast(DataType::Date))
        .with_column(col("end_day").cast(DataType::Date))
        .with_column(
            col("start_time")
                .str()
                .strptime(
                    DataType::Time,
                    StrptimeOptions {
                        format: Some("%H:%M:%S.%f".into()),
                        ..Default::default()
                    },
                    lit("raise"),
                )
                .cast(DataType::Int64),
        )
        .with_column(
            col("end_time")
                .str()
                .strptime(
                    DataType::Time,
                    StrptimeOptions {
                        format: Some("%H:%M:%S.%f".into()),
                        ..Default::default()
                    },
                    lit("raise"),
                )
                .cast(DataType::Int64),
        )
}

fn set_column_config() {
    unsafe {
        env::set_var("POLARS_FMT_TABLE_FORMATTING", "ASCII_MARKDOWN");
        env::set_var("POLARS_FMT_TABLE_ROUNDED_CORNERS", "1");
        env::set_var("POLARS_FMT_TABLE_HIDE_COLUMN_DATA_TYPES", "1");
        env::set_var("POLARS_FMT_TABLE_HIDE_COLUMN_NAMES", "0");
        env::set_var("POLARS_FMT_TABLE_CELL_ALIGNMENT", "RIGHT");
        env::set_var("POLARS_FMT_TABLE_HIDE_DATAFRAME_SHAPE_INFORMATION", "1");
    }
}
trait Rowable {
    fn iter_rows(&self);
}
impl Rowable for LazyFrame {
    fn iter_rows(&self, columns: &Vec<&str>) {
        self.into_struct()
    }
}

fn print_log_sum(activities: &Vec<Activity>, when: Option<Date>) {
    let df = activities_to_df(activities);
    let result = match when {
        Some(when) => df.filter(
            col("start_day").eq(lit(NaiveDate::from_ymd_opt(
                when.year(),
                u8::from(when.month()).into(),
                when.day().into(),
            )
            .unwrap())),
        ),
        None => df,
    }
    .select([
        col("name"),
        (col("end_time") - (col("start_time"))).alias("duration"),
    ])
    .group_by(["name"])
    .agg([col("duration").sum().cast(DataType::Time).alias("sum")])
    .collect()
    .unwrap().into_struct("struct");
    
   
    println!("{:}", result);
}
fn print_log(activities: &Vec<Activity>, when: Option<Date>, sum: bool) {
    match when {
        Some(when) => println!("Activities on {}", when),
        None => (),
    }
    if sum {
        print_log_sum(activities, when)
    }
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
            None => {
                println!(
                    "{:} | {:}-{:}",
                    ele,
                    pretty_datetime(Some(ele.start)),
                    pretty_datetime(ele.end)
                );
                println!("{:}", ele.start);
            }
        }
    }
}

fn print_completions<G: Generator>(gen: G, cmd: &mut Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut io::stdout());
}

fn main() -> Result<(), GenericError> {
    set_column_config();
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

    match &cli.command {
        Some(Commands::Status) => status(&content),
        Some(Commands::Do { name, since }) => {
            start(content.as_mut(), name.to_string(), *since, None, None)
        }
        Some(Commands::Log { when, sum }) => print_log(&content, *when, *sum),
        Some(Commands::End { ago, at }) => end(content.as_mut(), *ago, *at),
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
            .stdout(predicate::str::contains("end activity: "));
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
            .stdout(predicate::str::contains("end activity: "));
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
