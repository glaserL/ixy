mod actions;
mod cli;
mod io;
use actions::IxyError;
use clap::{Command, CommandFactory, Parser};
use clap_complete::{generate, Generator};
use cli::{commands::Cli, err::display_error};
mod core;

fn print_completions<G: Generator>(gen: G, cmd: &mut Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut std::io::stdout());
}

fn main() -> Result<(), IxyError> {
    let cli = Cli::parse();

    if let Some(shell) = cli.shell {
        let mut cmd = Cli::command();
        print_completions(shell, &mut cmd);
    }

    let command = &cli.command;

    let result = match command {
        Some(command) => actions::run(command),
        None => todo!(),
    };

    let _ = match result {
        Ok(_) => Ok(()),
        Err(err) => Err(display_error(err)),
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use assert_cmd::{
        assert::Assert,
        cargo::{CargoError, CommandCargoExt},
        Command,
    };
    use predicates::{boolean::PredicateBooleanExt, prelude::predicate};
    use std::{borrow::Cow, io::Write};
    use tempfile::NamedTempFile;
    use time::{Duration, OffsetDateTime};

    const SINGLE_ACTIVITY_LIST: &str =
        "[{\"name\":\"break\",\"start\":[2024,289,16,28,13,42928000,2,0,0],\"end\":null}]";

    use std::sync::{Mutex, OnceLock};

    fn utility_with_global_mutex<F, R>(f: F) -> R
    where
        F: FnOnce() -> R,
    {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        let lock = LOCK.get_or_init(|| Mutex::new(()));
        let _guard = lock.lock().unwrap();
        f()
    }

    struct TestRunner {
        file: NamedTempFile,
    }

    fn extend_opt<'a, 'b>(
        command: &'a mut Command,
        name: &'b str,
        value: Option<&'b str>,
    ) -> &'a mut Command {
        match value {
            Some(value) => command.arg(name).arg(value),
            None => command,
        }
    }
    impl TestRunner {
        fn new() -> Self {
            let mut file = NamedTempFile::new().unwrap();
            file.write_all("[]".as_bytes()).unwrap();
            Self { file }
        }
        fn start(&self, name: &str, since: Option<&str>) -> Result<Assert, CargoError> {
            let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME"))?;
            let base = command.env("IXY_LOG", self.file.path()).arg("do").arg(name);
            match since {
                Some(since) => Ok(base.arg("--since").arg(since).assert()),
                None => Ok(base.assert()),
            }
        }
        fn log(&self, when: Option<&str>) -> Result<Assert, CargoError> {
            let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME"))?;
            let base = command.env("IXY_LOG", self.file.path()).arg("log");
            match when {
                Some(when) => Ok(base.arg(when).assert()),
                None => Ok(base.assert()),
            }
        }

        fn status(&self) -> Result<Assert, CargoError> {
            let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME"))?;
            let base = command.env("IXY_LOG", self.file.path()).arg("status");
            Ok(base.assert())
        }
        fn abort(&self) -> Result<Assert, CargoError> {
            let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME"))?;
            let base = command.env("IXY_LOG", self.file.path()).arg("abort");
            Ok(base.assert())
        }
        fn end(&self, at: Option<&str>, ago: Option<&str>) -> Result<Assert, CargoError> {
            let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME"))?;
            let base = command.env("IXY_LOG", self.file.path()).arg("end");
            let base = extend_opt(base, "--at", at);
            Ok(extend_opt(base, "--ago", ago).assert())
        }

        fn did(
            &self,
            name: &str,
            from: Option<&str>,
            until: Option<&str>,
            duration: Option<&str>,
        ) -> Result<Assert, CargoError> {
            let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME"))?;
            let base = command
                .env("IXY_LOG", self.file.path())
                .arg("did")
                .arg(name);
            let base = extend_opt(base, "--from", from);
            let base = extend_opt(base, "--until", until);
            Ok(extend_opt(base, "--for", duration).assert())
        }
    }

    #[test]
    #[ignore] // FIXME(#32)
    fn add_activity_simple() {
        let runner = TestRunner::new();
        runner
            .start("activity", None)
            .unwrap()
            .success()
            .stdout(predicate::str::contains("activity"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn add_activity_with_begin() {
        let runner = TestRunner::new();
        runner
            .start("activity", Some("14:00"))
            .unwrap()
            .success()
            .stdout(predicate::str::contains("Started"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn add_activity_with_begin_in_future() {
        let runner = TestRunner::new();
        let now = utility_with_global_mutex(|| {
            OffsetDateTime::now_local().unwrap() + Duration::new(60 * 5, 0)
        });
        let five_minutes_from_now = format!("{:}:{:}", now.hour(), now.minute());
        runner
            .start("activity", Some(&five_minutes_from_now))
            .unwrap()
            .success()
            .stdout(predicate::str::contains(
                "Can not start activity in the future",
            ));
    }
    #[test]
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
    #[ignore] // FIXME(#32)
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
}
