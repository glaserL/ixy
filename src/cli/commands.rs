use super::parse::{parse_date, parse_duration, parse_offsetdatetime};
use clap::{Parser, Subcommand};
use clap_complete::Shell;
use time::{Date, Duration, OffsetDateTime};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(args_conflicts_with_subcommands = true)]
pub struct Cli {
    /// Generates the completion code for the provided shell.
    #[arg(long = "generate", value_enum)]
    pub shell: Option<Shell>,
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Shows current activity
    Status,
    /// Shows the log of activity
    Log {
        /// If given, only shows activity on that day. Possible values: 'today', 'yesterday' or 'dd-mm-yyyy'
        #[arg(value_parser = parse_date)]
        when: Option<Date>,
        /// The maximum number of lines to show. Prints all entries if limit set to 0.
        #[arg(short, long, default_value_t = 25)]
        limit: usize,
    },
    /// Start recording an acitivity
    Do {
        name: String,
        #[arg(short, long, value_parser = parse_offsetdatetime)]
        since: Option<OffsetDateTime>,
    },
    /// End the current activity and save it
    End {
        #[arg(long, value_parser = parse_duration, conflicts_with = "at")]
        ago: Option<Duration>,
        #[arg(long, value_parser = parse_offsetdatetime, conflicts_with = "ago")]
        at: Option<OffsetDateTime>,
    },
    /// End the current activity without recording
    Abort,
    /// Record an acitivity from the past
    Did {
        name: String,

        #[arg(short, long="from", value_parser = parse_offsetdatetime)]
        begin: Option<OffsetDateTime>,

        #[arg(short, long="until", value_parser = parse_offsetdatetime, conflicts_with = "duration")]
        end: Option<OffsetDateTime>,

        #[arg(short, long="for", value_parser = parse_duration, conflicts_with = "end")]
        duration: Option<Duration>,
    },
    /// Summarize activities on a day by duration
    Summarize {
        /// (Default: Today) What day to summarize. Possible values: 'today', 'yesterday' or 'dd-mm-yyyy'
        #[arg(value_parser = parse_date)]
        when: Option<Date>,
        /// Set level of subcategories that should be combined
        #[arg(short, long)]
        depth: Option<usize>,
    },
}
