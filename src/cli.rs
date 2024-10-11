use clap::{Parser, Subcommand};
use time::{macros::format_description, OffsetDateTime, Time};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

fn parse_offsetdatetime(arg: &str) -> Result<time::OffsetDateTime, String> {
    let my_format = format_description!("[hour]:[minute]");
    let time = Time::parse(arg, &my_format);
    match time {
        Ok(time) => {
            let result = OffsetDateTime::now_utc();
            let result = result.replace_time(time);
            return Ok(result);
        }
        Err(_) => Err(format!(
            "{} does not match supported syntax! Try : {:?}",
            arg, my_format
        )),
    }
}

pub fn get_cli() -> Cli {
    return Cli::parse();
}

#[derive(Subcommand)]
pub enum Commands {
    Status,
    Log,
    Do {
        name: String,

        #[arg(short, long, value_parser = parse_offsetdatetime)]
        since: Option<OffsetDateTime>,
    },
    End,
}
