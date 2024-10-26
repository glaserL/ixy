use crate::parse::{parse_date, parse_duration, parse_offsetdatetime};
use clap::{Parser, Subcommand};
use clap_complete::Shell;
use time::{Date, Duration, OffsetDateTime};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(args_conflicts_with_subcommands = true)]
pub struct Cli {
    // Generates the completion code for the provided shell.
    #[arg(long = "generate", value_enum)]
    pub shell: Option<Shell>,
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    Status,
    Log {
        #[arg(value_parser = parse_date)]
        when: Option<Date>,
        #[arg(short, long)]
        sum: bool,
    },
    Do {
        name: String,

        #[arg(short, long, value_parser = parse_offsetdatetime)]
        since: Option<OffsetDateTime>,
    },
    End {
        #[arg(long, value_parser = parse_duration, conflicts_with = "at")]
        ago: Option<Duration>,
        #[arg(long, value_parser = parse_offsetdatetime, conflicts_with = "ago")]
        at: Option<OffsetDateTime>,
    },
    Abort,
    Did {
        name: String,

        #[arg(short, long="from", value_parser = parse_offsetdatetime)]
        begin: Option<OffsetDateTime>,

        #[arg(short, long="until", value_parser = parse_offsetdatetime, conflicts_with = "duration")]
        end: Option<OffsetDateTime>,

        #[arg(short, long="for", value_parser = parse_duration, conflicts_with = "end")]
        duration: Option<Duration>,
    },
}
#[cfg(test)]
mod tests {
    use crate::cli::Cli;
    use assert_cmd::Command;
    use clap::CommandFactory;
    use predicates::prelude::predicate;
    use tempfile::NamedTempFile;

    #[test]
    fn verify_the_cli() {
        let cli = Cli::command();
        cli.debug_assert();
    }

    #[test]
    #[ignore] // FIXME(#32)
    fn generate_and_command_are_exclusive() {
        let file = NamedTempFile::new().unwrap();
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();

        cmd.env("IXY_LOG", file.path())
            .arg("--generate")
            .arg("zsh")
            .arg("log")
            .assert()
            .failure()
            .stderr(predicate::str::contains("cannot be used with"));
    }
    #[test]
    #[ignore] // FIXME(#32)
    fn did_start_for_and_until_are_exclusive() {
        let file = NamedTempFile::new().unwrap();
        let mut did = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
        did.env("IXY_LOG", file.path())
            .arg("did")
            .arg("activity")
            .arg("--from")
            .arg("15:00")
            .arg("--for")
            .arg("3h")
            .arg("--until")
            .arg("16:00")
            .assert()
            .failure()
            .stderr(predicate::str::contains("cannot be used with"));
    }
}
