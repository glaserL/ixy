use crate::parse::{parse_date, parse_duration, parse_offsetdatetime};
use clap::{Parser, Subcommand};
use clap_complete::Shell;
use time::{Date, Duration, OffsetDateTime};

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(args_conflicts_with_subcommands = true)]
pub struct Cli {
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
    End,
    Did {
        name: String,

        #[arg(short, long, value_parser = parse_offsetdatetime)]
        begin: Option<OffsetDateTime>,

        #[arg(short, long, value_parser = parse_offsetdatetime)]
        end: Option<OffsetDateTime>,

        #[arg(short, long="for", value_parser = parse_duration)]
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
}
