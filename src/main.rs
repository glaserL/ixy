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
