use crate::parse::{parse_date, parse_offsetdatetime, parse_duration};
use clap::{Parser, Subcommand};
use time::{Date, Duration, OffsetDateTime};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

pub fn get_cli() -> Cli {
    return Cli::parse();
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
