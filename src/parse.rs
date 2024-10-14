use time::{macros::format_description, Date, OffsetDateTime, Time};


pub fn parse_offsetdatetime(arg: &str) -> Result<OffsetDateTime, String> {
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

pub fn parse_date(arg: &str) -> Result<time::Date, String> {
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
