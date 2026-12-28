use common::create_command;
use common::TestRunner;
use predicates::{boolean::PredicateBooleanExt, prelude::predicate};
use std::io::Write;
use tempfile::NamedTempFile;
use time::util::local_offset::set_soundness;
use time::util::local_offset::Soundness;
use time::{Duration, OffsetDateTime};

mod common;
const SINGLE_ACTIVITY_LIST: &str =
    "[{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":null}]";

fn get_unsound_now() -> OffsetDateTime {
    unsafe {
        set_soundness(Soundness::Unsound);
    }
    let local = OffsetDateTime::now_local();
    local.expect("Something is completely broken")
}

#[test]
fn add_activity_simple() {
    let runner = TestRunner::new();
    runner
        .start("activity", None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("activity"));
}
#[test]
fn add_activity_with_begin() {
    let runner = TestRunner::new();
    runner
        .start("activity", Some("14:00"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
}
#[test]
fn add_activity_with_begin_in_future() {
    let runner = TestRunner::new();
    let now = get_unsound_now() + Duration::new(60 * 5, 0);
    let five_minutes_from_now = format!("{:}:{:0>2}", now.hour(), now.minute());
    runner
        .start("activity", Some(&five_minutes_from_now))
        .unwrap()
        .success()
        .stdout(predicate::str::contains(
            "Can not start activity in the future",
        ));
}
#[test]
fn end_with_time() {
    let runner = TestRunner::new();
    runner
        .start("activity", Some("10:00"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));

    runner
        .end(Some("11:00"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("activity"));
}
#[test]
fn end_with_duration() {
    let runner = TestRunner::new();
    runner
        .start("activity", Some("10:00"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));

    runner
        .end(None, Some("5min"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("activity"));
}
#[test]
fn end_with_invalid_duration() {
    let runner = TestRunner::new();
    runner
        .start("activity", None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));

    runner
        .end(None, Some("5min"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains(
            "The end time is before the start time",
        ));
}
#[test]
fn end_with_invalid_time() {
    let runner = TestRunner::new();
    runner
        .start("activity", Some("10:30"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));

    runner
        .end(Some("10:00"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains(
            "The end time is before the start time",
        ));
}
#[test]
fn status_nothing() {
    let runner = TestRunner::new();
    runner
        .status()
        .unwrap()
        .success()
        .stdout(predicate::str::contains(
            "Currently not working on anything.",
        ));
}
#[test]
fn status_when_running_shows_activity() {
    let runner = TestRunner::new();
    runner.start("activity", None).unwrap().success();
    runner
        .status()
        .unwrap()
        .success()
        .stdout(predicate::str::contains("activity"));
}
#[test]
fn add_while_running_fails() {
    let runner = TestRunner::new();
    runner
        .start("activity", Some("10:30"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .start("will_fail", None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains(
            "Another activity is currently active:",
        ));
}
#[test]
fn reads_log_file_from_env_var() {
    let mut command = create_command().unwrap();
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(SINGLE_ACTIVITY_LIST.as_bytes()).unwrap();

    let assert = command.env("IXY_LOG", file.path()).arg("log").assert();
    assert.success().stdout(predicate::str::contains("break"));
}
#[test]
fn log_filters_today() {
    let mut command = create_command().unwrap();
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(SINGLE_ACTIVITY_LIST.as_bytes()).unwrap();

    let assert = command
        .env("IXY_LOG", file.path())
        .arg("log")
        .arg("today")
        .assert();
    assert
        .success()
        .stdout(predicate::str::contains("break").not());
}
#[test]
fn did_time_span() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("15:00"), Some("16:00"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .log(None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("activity"));
}
#[test]
fn did_start_time_and_duration() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("15:00"), None, Some("3h"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .log(Some("today"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("activity"));
}

#[test]
fn abort_removes_the_currently_running() {
    let runner = TestRunner::new();
    runner
        .did("first", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .start("running", None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("running"));
    runner
        .abort()
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Aborted"))
        .stdout(predicate::str::contains("running"));
}

#[test]
fn abort_not_running_does_nothing() {
    let runner = TestRunner::new();
    runner
        .did("first", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .did("last", Some("00:35"), Some("00:40"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .log(None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("first"))
        .stdout(predicate::str::contains("last"));
    runner
        .abort()
        .unwrap()
        .success()
        .stdout(predicate::str::contains(
            "There is no activity running, currently.",
        ));
}
#[test]
fn summarize_adds_activities() {
    let runner = TestRunner::new();
    runner
        .did("one", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .did("two", Some("00:35"), Some("00:40"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .did("one", Some("00:45"), Some("01:00"), None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Started"));
    runner
        .summarize(Some("today"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("30m"))
        .stdout(predicate::str::contains("one"));
}
#[test]
fn summarize_on_empty_day_does_not_show_table() {
    let runner = TestRunner::new();
    runner
        .summarize(Some("today"))
        .unwrap()
        .success()
        .stdout(predicate::str::contains("---").not())
        .stdout(predicate::str::contains("▬").not());
}

#[test]
fn export_hledger_groups_activities_by_day() {
    let runner = TestRunner::new();
    runner
        .did("one", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success();
    runner
        .did("one", Some("00:35"), Some("00:40"), None)
        .unwrap()
        .success();
    runner
        .export("hledger", &[])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("one"))
        .stdout(predicate::str::contains("20m"));
}
#[test]
fn export_filters_by_name_prefix() {
    let runner = TestRunner::new();
    runner
        .did("project:task", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success();
    runner
        .did("break", Some("00:35"), Some("00:40"), None)
        .unwrap()
        .success();
    runner
        .export("hledger", &["--filter", "project"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("project:task"))
        .stdout(predicate::str::contains("break").not());
}
#[test]
fn export_filters_by_date_range() {
    let runner = TestRunner::new();
    runner
        .did("one", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success();
    runner
        .export("hledger", &["--from", "yesterday", "--to", "yesterday"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("one").not());
    runner
        .export("hledger", &["--from", "today"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("one"));
}
#[test]
fn export_ics_renders_events() {
    let runner = TestRunner::new();
    runner
        .did("meeting", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success();
    runner
        .export("ics", &[])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("BEGIN:VCALENDAR"))
        .stdout(predicate::str::contains("BEGIN:VEVENT"))
        .stdout(predicate::str::contains("SUMMARY:meeting"))
        .stdout(predicate::str::contains("UID:"))
        .stdout(predicate::str::contains("END:VCALENDAR"));
}
#[test]
fn export_ics_is_deterministic() {
    let runner = TestRunner::new();
    runner
        .did("meeting", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success();
    let first = runner.export("ics", &[]).unwrap().success();
    let first = first.get_output().stdout.clone();
    let second = runner.export("ics", &[]).unwrap().success();
    let second = second.get_output().stdout.clone();
    assert_eq!(first, second);
}
#[test]
fn export_skips_running_activity() {
    let runner = TestRunner::new();
    runner.start("running", None).unwrap().success();
    runner
        .export("ics", &[])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("still in progress"))
        .stdout(predicate::str::contains("SUMMARY:running").not());
}
#[test]
fn export_to_file_detects_conflicts_and_force_overwrites() {
    let runner = TestRunner::new();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("out.ics");
    let path = path.to_str().unwrap();
    runner
        .did("one", Some("00:15"), Some("00:30"), None)
        .unwrap()
        .success();
    runner
        .export("ics", &["-o", path])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Exported 1 activities"));
    // Re-exporting identical content is not a conflict.
    runner
        .export("ics", &["-o", path])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Exported 1 activities"));
    runner
        .did("two", Some("00:35"), Some("00:40"), None)
        .unwrap()
        .success();
    runner
        .export("ics", &["-o", path])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("already contains"))
        .stdout(predicate::str::contains("Use --force"));
    runner
        .export("ics", &["-o", path, "--force"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Exported 2 activities"));
}
#[test]
fn export_force_requires_output() {
    let runner = TestRunner::new();
    runner
        .export("ics", &["--force"])
        .unwrap()
        .failure()
        .stderr(predicate::str::contains("--output"));
}
#[test]
fn amend_renames_activity() {
    let runner = TestRunner::new();
    runner
        .did("tpyo", Some("10:00"), Some("11:00"), None)
        .unwrap()
        .success();
    runner
        .amend("0", &["--name", "typo"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("Amended"));
    runner
        .log(None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("typo"))
        .stdout(predicate::str::contains("tpyo").not());
}
#[test]
fn amend_sets_absolute_end_time() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("10:00"), Some("11:00"), None)
        .unwrap()
        .success();
    runner.amend("0", &["--end", "12:00"]).unwrap().success();
    runner
        .log(None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("10:00-12:00"));
}
#[test]
fn amend_shifts_start_relative() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("10:00"), Some("11:00"), None)
        .unwrap()
        .success();
    runner.amend("0", &["--start=-1h"]).unwrap().success();
    runner
        .log(None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("9:00-11:00"));
}
#[test]
fn amend_end_before_start_is_rejected() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("10:00"), Some("11:00"), None)
        .unwrap()
        .success();
    runner
        .amend("0", &["--end", "9:00"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("end time is before the start time"));
    runner
        .log(None)
        .unwrap()
        .success()
        .stdout(predicate::str::contains("10:00-11:00"));
}
#[test]
fn amend_index_out_of_range() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("10:00"), Some("11:00"), None)
        .unwrap()
        .success();
    runner
        .amend("99", &["--name", "x"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("No activity at index 99"));
}
#[test]
fn amend_end_of_running_activity_fails() {
    let runner = TestRunner::new();
    runner.start("activity", None).unwrap().success();
    runner
        .amend("0", &["--end", "12:00"])
        .unwrap()
        .success()
        .stdout(predicate::str::contains("still running"));
}
#[test]
fn amend_requires_at_least_one_change() {
    let runner = TestRunner::new();
    runner
        .did("activity", Some("10:00"), Some("11:00"), None)
        .unwrap()
        .success();
    runner
        .amend("0", &[])
        .unwrap()
        .failure()
        .stderr(predicate::str::contains("required"));
}
