use crate::cli::format::{bold, fmt_activity, fmt_duration, underline};
use crate::core::{today, Activity};
use std::collections::HashSet;
use time::{Date, Duration, OffsetDateTime};

struct ActivityTotal {
    name: String,
    count: usize,
    duration: Duration,
}

fn count_minute_chunks(duration: &Duration) -> usize {
    let width: usize = (duration.whole_minutes() / 15)
        .try_into()
        .expect("You took longer than 18446744073709551615*15 minutes for that task?!");
    width
}
fn collect_activity_names(activities: &[Activity]) -> HashSet<String> {
    activities
        .iter()
        .map(|a| a.name.clone())
        .collect::<HashSet<_>>()
}
fn block_view(dur: &Duration, max_width: usize) -> String {
    let block_char = "▬";
    let width = count_minute_chunks(dur);
    let bar = block_char.repeat(width);
    format!("{bar:<max_width$}")
}

pub fn summary(activities: &[Activity], when: Date) {
    let activity_names = collect_activity_names(activities);
    let longest_name = activity_names.iter().max_by_key(|n| n.len());
    let longest_name = match longest_name {
        Some(longest_name) => longest_name.len(),
        None => {
            render_empty_day(when);
            return;
        }
    };
    let mut activity_totals = activity_names
        .iter()
        .map(|name| sum_activity_durations_when(activities, when, name))
        .collect::<Vec<ActivityTotal>>();
    activity_totals.sort_by_key(|e| e.name.clone());
    render_summary(&activity_totals, when, longest_name)
}

fn render_summary_row(
    name: &str,
    duration: &Duration,
    width_left: usize,
    width_middle: usize,
    make_bold: bool,
) -> String {
    let name = format!("{name:>width$}", width = width_left);
    let name = if make_bold { bold(&name) } else { name };
    format!(
        "{name} | {:} | {:}",
        block_view(duration, width_middle),
        fmt_duration(*duration),
    )
}
fn render_empty_day(when: Date) {
    println!("No activity on {:}", bold(&format!("{when}")))
}
fn render_summary(totals: &Vec<ActivityTotal>, when: Date, width_left: usize) {
    let total: Duration = totals.iter().map(|t| t.duration).sum();
    let width_middle = count_minute_chunks(&total);
    let column_char_width = 3;
    let horizontal_seperator_width = width_middle + 9 + width_left + 2 * column_char_width;

    let line_char = "-";
    let horizontal_bar = format!("{line_char:-<width$}", width = horizontal_seperator_width);
    println!("\nSummary for {:}", bold(&format!("{when}")));
    println!("{horizontal_bar}");
    for ActivityTotal { name, duration, .. } in totals {
        println!(
            "{}",
            render_summary_row(name, duration, width_left, width_middle, false)
        );
    }

    println!("{horizontal_bar}");
    println!(
        "{}",
        render_summary_row("Total", &total, width_left, width_middle, true)
    );
}
fn sum_activity_durations_when(activities: &[Activity], when: Date, name: &str) -> ActivityTotal {
    ActivityTotal {
        name: name.to_string(),
        count: activities
            .iter()
            .filter(move |a| a.start.date() == when)
            .filter(|a| a.name == name)
            .count(),
        duration: activities
            .iter()
            .filter(move |a| a.start.date() == when)
            .filter(|a| a.name == name)
            .map(Activity::duration)
            .sum(),
    }
}
fn render_total_today(activities: &[Activity], name: &str) -> String {
    let totals = sum_activity_durations_when(activities, today(), name);
    if totals.count > 0 {
        format!(" | Total today: {:}", bold(&fmt_duration(totals.duration)))
    } else {
        String::new()
    }
}
pub fn current_activity(activities: &[Activity], index: usize) {
    let rendered = render_name_duration_total(activities, &activities[index], "Running: ");
    println!("{:}", rendered);
}

fn display_day(datetime: OffsetDateTime) {
    let date = datetime.date();
    let weekday = datetime.weekday();
    let display = format!("\tActivities on {weekday} ({date})");
    let display = underline(&display);

    println!("{display}");
}
pub fn log(activities: &[Activity], indices: Vec<usize>, when: Option<Date>) {
    match when {
        Some(when) if indices.is_empty() => render_empty_day(when),
        None if indices.is_empty() => println!("No activities logged."),
        _ => {}
    }

    for (i, ele) in indices.iter().enumerate() {
        let curr = &activities[*ele];
        if i > 0 {
            let prev = indices[i - 1];
            let prev = &activities[prev];
            if curr.start.date() != prev.start.date() {
                display_day(curr.start);
            }
        } else {
            display_day(curr.start);
        }
        println!("{:}", fmt_activity(curr, activities.len() - 1 - *ele));
    }
}
fn render_name_duration_total(
    activities: &[Activity],
    activity: &Activity,
    prefix: &str,
) -> String {
    let total = render_total_today(activities, &activity.name);
    format!(
        "{prefix}{:} | Duration: {:}{:}",
        activity.name,
        bold(&fmt_duration(activity.duration())),
        total
    )
}
fn render_name_total(activities: &[Activity], activity: &Activity, prefix: &str) -> String {
    let total = render_total_today(activities, &activity.name);
    format!("{prefix}{:}{:}", activity.name, total)
}

pub fn start(activities: &[Activity], new: &Activity) {
    let rendered = render_name_total(activities, new, "Started: ");
    println!("{:}", rendered);
}

pub fn ended(activities: &[Activity], index: usize) {
    let rendered = render_name_duration_total(activities, &activities[index], "Finished: ");
    println!("{:}", rendered);
}

pub fn amended(activity: &Activity, index: usize) {
    println!("Amended: {:}", fmt_activity(activity, index));
}

pub fn abort(activities: &[Activity], activity: &Activity) {
    let rendered = render_name_duration_total(activities, activity, "Aborted: ");
    println!("{:}", rendered);
}
