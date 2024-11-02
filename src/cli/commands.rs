use super::parse::{parse_date, parse_duration, parse_offsetdatetime};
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
