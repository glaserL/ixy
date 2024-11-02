use time::{macros::format_description, Date, Duration, OffsetDateTime, Time};

use regex::Regex;

const REGEX: &str =
    r"^((?<h>\d+)(h|hour|hours))?((?<m>\d+)(m|min|minutes))?((?<s>\d+)(s|sec|second|seconds))?$";
type Result<T> = std::result::Result<T, TimeArgumentParseError>;

// Define our error types. These may be customized for our error handling cases.
// Now we will be able to write our own errors, defer to an underlying error
// implementation, or do something in between.
#[derive(Debug, Clone, PartialEq)]
struct TimeArgumentParseError;

fn extract_unit(arg: &str, to_duration: fn(i64) -> time::Duration) -> Result<Duration> {
    if arg.len() == 0 {
        return Ok(to_duration(0));
    }
    let parsed = arg.parse::<i64>();
    let parsed = match parsed {
        Ok(parsed) => Ok(parsed),
        Err(_) => Err(TimeArgumentParseError),
    };

    let unit = match parsed {
        Ok(parsed) => Ok(to_duration(parsed)),

        Err(_) => Err(TimeArgumentParseError),
    };
    return unit;
}
fn _parse_duration(arg: &str) -> Result<Duration> {
    let re = Regex::new(REGEX).unwrap();
    let Some(caps) = re.captures(arg) else {
        return Err(TimeArgumentParseError);
    };
    let hours = extract_unit(&caps.name("h").map_or("", |m| m.as_str()), Duration::hours);
    let minutes = extract_unit(
        &caps.name("m").map_or("", |m| m.as_str()),
        Duration::minutes,
    );
    let seconds = extract_unit(
        &caps.name("s").map_or("", |m| m.as_str()),
        Duration::seconds,
    );
    match (hours, minutes, seconds) {
        (Ok(h), Ok(m), Ok(s)) => Ok(h + m + s),
        _ => Err(TimeArgumentParseError),
    }
}
pub fn parse_duration(arg: &str) -> std::result::Result<Duration, String> {
    let result = match _parse_duration(arg) {
        Ok(result) => Ok(result),
        Err(_) => Err(format!("{} does not match supported syntax!", arg)),
    };
    return result;
}

pub fn parse_offsetdatetime(arg: &str) -> std::result::Result<OffsetDateTime, String> {
    let my_format = format_description!("[hour padding:None]:[minute]");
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

pub fn parse_date(arg: &str) -> std::result::Result<time::Date, String> {
    let my_format = format_description!("[day].[month].[year]");
    let arg = arg.to_lowercase();
    if arg.contains("today") {
        let today = OffsetDateTime::now_utc();
        return Ok(today.date());
    }
    if arg.contains("yesterday") {
        let today = OffsetDateTime::now_utc();
        let yesterday = today.date().previous_day();
        let result = yesterday.ok_or(format!(
            "{} does not match supported syntax! Try today|yesterday|DD.MM(.YYYY)",
            arg
        ));
        return result;
    }
    let date = Date::parse(&arg, &my_format);
    match date {
        Ok(date) => {
            return Ok(date);
        }
        Err(_) => Err(format!(
            "{} does not match supported syntax! Try today|yesterday|DD-MM(-YYYY)",
            arg
        )),
    }
}

#[cfg(test)]
mod tests {

    use time::macros::time;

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
    fn empty_fails() -> std::result::Result<(), String> {
        let result = _parse_duration("min");

        if result.is_ok() {
            return Err(String::from("This should fail "));
        } else {
            return Ok(());
        }
    }
}
