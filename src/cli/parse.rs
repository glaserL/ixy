use thiserror::Error;
use time::{macros::format_description, Date, Duration, OffsetDateTime, Time};

use regex::Regex;

use crate::core::{today, TimeAmendment};

const REGEX: &str =
    r"^((?<h>\d+)(h|hour|hours))?((?<m>\d+)(m|min|minutes))?((?<s>\d+)(s|sec|second|seconds))?$";

#[derive(Error, Debug, PartialEq)]
pub enum TimeArgumentParseError {
    #[error(transparent)]
    ParseFromDescription(#[from] time::error::ParseFromDescription),
    #[error(transparent)]
    ParseIntError(#[from] std::num::ParseIntError),
    #[error(transparent)]
    Parse(#[from] time::error::Parse),
    #[error("Could not parse duration from {duration}")]
    InvalidDuration { duration: String },
}

fn extract_unit(
    arg: &str,
    to_duration: fn(i64) -> Duration,
) -> Result<Duration, TimeArgumentParseError> {
    if arg.is_empty() {
        return Ok(to_duration(0));
    }
    let parsed = arg.parse::<i64>()?;
    Ok(to_duration(parsed))
}
pub fn parse_duration(arg: &str) -> Result<Duration, TimeArgumentParseError> {
    let re = Regex::new(REGEX).unwrap();
    let Some(caps) = re.captures(arg) else {
        return Err(TimeArgumentParseError::InvalidDuration {
            duration: arg.to_string(),
        });
    };

    let hours = extract_unit(caps.name("h").map_or("", |m| m.as_str()), Duration::hours);
    let minutes = extract_unit(caps.name("m").map_or("", |m| m.as_str()), Duration::minutes);
    let seconds = extract_unit(caps.name("s").map_or("", |m| m.as_str()), Duration::seconds);
    match (hours, minutes, seconds) {
        (Ok(h), Ok(m), Ok(s)) => Ok(h + m + s),
        _ => Err(TimeArgumentParseError::InvalidDuration {
            duration: arg.to_string(),
        }),
    }
}

pub fn parse_offsetdatetime(arg: &str) -> Result<OffsetDateTime, TimeArgumentParseError> {
    let my_format = format_description!("[hour padding:None]:[minute]");
    let time = Time::parse(arg, &my_format)?;
    let today = OffsetDateTime::now_utc();
    Ok(today.replace_time(time))
}

pub fn parse_time_amendment(arg: &str) -> Result<TimeAmendment, TimeArgumentParseError> {
    let relative_duration = |rest: &str| {
        if rest.is_empty() {
            return Err(TimeArgumentParseError::InvalidDuration {
                duration: arg.to_string(),
            });
        }
        parse_duration(rest)
    };
    if let Some(rest) = arg.strip_prefix('+') {
        return Ok(TimeAmendment::Relative(relative_duration(rest)?));
    }
    if let Some(rest) = arg.strip_prefix('-') {
        return Ok(TimeAmendment::Relative(-relative_duration(rest)?));
    }
    let my_format = format_description!("[hour padding:None]:[minute]");
    let time = Time::parse(arg, &my_format)?;
    Ok(TimeAmendment::Absolute(time))
}

pub fn parse_date(arg: &str) -> Result<Date, TimeArgumentParseError> {
    let my_format = format_description!(version = 2, "[day].[month][optional [.[year]]]");
    let arg = arg.to_lowercase();
    if arg.contains("today") {
        return Ok(today());
    }
    if arg.contains("yesterday") {
        let today = today();
        return Ok(today.previous_day().expect("Was the big bang today?"));
    }
    let parsed = Date::parse(&arg, &my_format)?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {

    use time::macros::{date, time};
    use time::OffsetDateTime;

    use super::*;

    #[test]
    fn duration_hours() {
        let result = parse_duration("30h");
        assert_eq!(result, Ok(Duration::hours(30)));
    }

    #[test]
    fn duration_hours_and_minutes() {
        let result = parse_duration("30h15min");
        assert_eq!(result, Ok(Duration::hours(30) + Duration::minutes(15)));
    }
    #[test]
    fn duration_hours_and_minutes_and_seconds() {
        let result = parse_duration("30h15min10sec");
        assert_eq!(
            result,
            Ok(Duration::hours(30) + Duration::minutes(15) + Duration::seconds(10))
        );
    }
    #[test]
    fn duration_hours_and_seconds() {
        let result = parse_duration("30h10sec");
        assert_eq!(result, Ok(Duration::hours(30) + Duration::seconds(10)));
    }
    #[test]
    fn duration_minutes() {
        let result = parse_duration("15min");
        assert_eq!(result, Ok(Duration::minutes(15)));
    }
    #[test]
    fn duration_minutes_and_seconds() {
        let result = parse_duration("15min10s");
        assert_eq!(result, Ok(Duration::minutes(15) + Duration::seconds(10)));
    }
    #[test]
    fn time_single_digit_hour() {
        let result = parse_offsetdatetime("9:30");
        assert_eq!(result.unwrap().time(), time!(9:30));
    }
    #[test]
    fn time_hour() {
        let result = parse_offsetdatetime("19:30");
        assert_eq!(result.unwrap().time(), time!(19:30));
    }
    #[test]
    fn date_with_dots() {
        let result = parse_date("01.12.2014");
        assert_eq!(result.unwrap(), date!(2014 - 12 - 01));
    }
    #[test]
    fn date_today() {
        let result = parse_date("today");
        assert_eq!(result.unwrap(), OffsetDateTime::now_utc().date());
    }
    #[test]
    fn date_yesterday() {
        let result = parse_date("yesterday");
        assert_eq!(
            result.unwrap(),
            OffsetDateTime::now_utc()
                .date()
                .previous_day()
                .expect("You reached the big bang?")
        );
    }
    #[test]
    fn amendment_absolute() {
        let result = parse_time_amendment("13:20");
        assert_eq!(result, Ok(TimeAmendment::Absolute(time!(13:20))));
    }
    #[test]
    fn amendment_absolute_single_digit_hour() {
        let result = parse_time_amendment("9:05");
        assert_eq!(result, Ok(TimeAmendment::Absolute(time!(9:05))));
    }
    #[test]
    fn amendment_relative_negative() {
        let result = parse_time_amendment("-3h");
        assert_eq!(result, Ok(TimeAmendment::Relative(Duration::hours(-3))));
    }
    #[test]
    fn amendment_relative_positive() {
        let result = parse_time_amendment("+30min");
        assert_eq!(result, Ok(TimeAmendment::Relative(Duration::minutes(30))));
    }
    #[test]
    fn amendment_invalid_fails() {
        assert!(parse_time_amendment("-").is_err());
        assert!(parse_time_amendment("nonsense").is_err());
    }
    #[test]
    fn empty_fails() -> Result<(), String> {
        let result = parse_duration("min");

        if result.is_ok() {
            return Err(String::from("This should fail "));
        } else {
            return Ok(());
        }
    }
}
