use time::{Date, Duration, OffsetDateTime};

use crate::{
    cli::format::{bold, fmt_duration},
    core::Activity,
};
struct ActivityTotal {
    count: usize,
    duration: Duration,
}

fn today() -> Date {
    OffsetDateTime::now_utc().date()
}
fn sum_activity_durations_when(
    activities: &Vec<Activity>,
    when: Date,
    name: &str,
) -> ActivityTotal {
    ActivityTotal {
        count: activities
            .iter()
            .filter(move |a| a.start.date() == when)
            .filter(|a| a.name == name)
            .into_iter()
            .count(),
        duration: activities
            .iter()
            .filter(move |a| a.start.date() == when)
            .filter(|a| a.name == name)
            .map(|a| Activity::duration(a))
            .into_iter()
            .sum(),
    }
}

pub fn current_activity(activities: &Vec<Activity>, index: usize) {
    let activity = activities[index].clone();
    let totals = sum_activity_durations_when(activities, today(), &activity.name);
    let total = if totals.count > 1 {
        format!(" | Total today: {:}", bold(&fmt_duration(totals.duration)))
    } else {
        String::new()
    };

    println!(
        "{:} | Current: {:}{:}",
        activity.name,
        bold(&fmt_duration(activity.duration())),
        total
    )
}
