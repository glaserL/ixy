use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use itertools::Itertools;
use thiserror::Error;
use time::format_description::BorrowedFormatItem;
use time::macros::format_description;
use time::{Duration, UtcOffset};

use crate::cli::commands::ExportFormat;
use crate::core::Activity;

#[derive(Error, Debug)]
pub enum ExportError {
    #[error("Refusing to overwrite {path}: {found} Use --force to overwrite.")]
    Conflict { path: String, found: String },
    #[error(transparent)]
    IOError(#[from] std::io::Error),
}

pub fn render(format: &ExportFormat, activities: &[&Activity]) -> String {
    match format {
        ExportFormat::Hledger => render_hledger(activities),
        ExportFormat::Ics => render_ics(activities),
    }
}

fn render_hledger(activities: &[&Activity]) -> String {
    let width = activities
        .iter()
        .map(|a| a.name.len())
        .max()
        .unwrap_or_default()
        + 2;
    activities
        .iter()
        .into_group_map_by(|a| a.start.date())
        .into_iter()
        .sorted_by_key(|(day, _)| *day)
        .map(|(day, on_that_day)| {
            let mut times: BTreeMap<&str, Duration> = BTreeMap::new();
            on_that_day.iter().for_each(|a| {
                times
                    .entry(&a.name)
                    .and_modify(|dur| *dur += a.duration())
                    .or_insert(a.duration());
            });
            let lines = times
                .iter()
                .map(|(name, duration)| {
                    format!("  {name:<width$} {:}m", duration.whole_minutes())
                })
                .join("\n");
            format!("{:} ; {:}\n{lines}\n", day, day.weekday())
        })
        .join("\n")
}

const ICS_TIME: &[BorrowedFormatItem] =
    format_description!("[year][month][day]T[hour][minute][second]Z");

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn uid(activity: &Activity) -> String {
    let key = format!("{:}|{:}", activity.name, activity.start.unix_timestamp());
    format!("{:016x}@ixy", fnv1a(key.as_bytes()))
}

fn escape_ics_text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

fn format_utc(datetime: time::OffsetDateTime) -> String {
    datetime
        .to_offset(UtcOffset::UTC)
        .format(&ICS_TIME)
        .expect("formatting a datetime with a static description cannot fail")
}

fn render_ics(activities: &[&Activity]) -> String {
    let mut lines: Vec<String> = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//ixy//ixy//EN".to_string(),
    ];
    for activity in activities {
        let end = activity
            .end
            .expect("only completed activities are exported");
        lines.push("BEGIN:VEVENT".to_string());
        lines.push(format!("UID:{:}", uid(activity)));
        lines.push(format!("DTSTAMP:{:}", format_utc(activity.start)));
        lines.push(format!("DTSTART:{:}", format_utc(activity.start)));
        lines.push(format!("DTEND:{:}", format_utc(end)));
        lines.push(format!("SUMMARY:{:}", escape_ics_text(&activity.name)));
        lines.push("END:VEVENT".to_string());
    }
    lines.push("END:VCALENDAR".to_string());
    let mut rendered = lines.join("\r\n");
    rendered.push_str("\r\n");
    rendered
}

fn entry_keys(format: &ExportFormat, content: &str) -> HashSet<String> {
    match format {
        ExportFormat::Ics => content
            .lines()
            .filter_map(|line| line.trim_end().strip_prefix("UID:"))
            .map(str::to_string)
            .collect(),
        ExportFormat::Hledger => content
            .lines()
            .filter(|line| line.starts_with(|c: char| c.is_ascii_digit()))
            .filter_map(|line| line.split_whitespace().next())
            .map(str::to_string)
            .collect(),
    }
}

pub fn find_conflicts(
    path: &Path,
    format: &ExportFormat,
    rendered: &str,
) -> Result<Option<String>, ExportError> {
    if !path.exists() {
        return Ok(None);
    }
    let existing_content = fs::read_to_string(path)?;
    if existing_content.trim().is_empty() || existing_content == rendered {
        return Ok(None);
    }
    let existing = entry_keys(format, &existing_content);
    let new = entry_keys(format, rendered);
    let duplicated = existing.intersection(&new).sorted().join(", ");
    let lost = existing.difference(&new).sorted().join(", ");
    let mut problems = Vec::new();
    if !duplicated.is_empty() {
        problems.push(format!("it already contains {:}.", duplicated));
    }
    if !lost.is_empty() {
        problems.push(format!("overwriting would lose {:}.", lost));
    }
    if problems.is_empty() {
        problems.push("its content differs from this export.".to_string());
    }
    Ok(Some(problems.join(" ")))
}

pub fn write(
    path: &Path,
    format: &ExportFormat,
    rendered: &str,
    force: bool,
) -> Result<(), ExportError> {
    if !force {
        if let Some(found) = find_conflicts(path, format, rendered)? {
            return Err(ExportError::Conflict {
                path: path.display().to_string(),
                found,
            });
        }
    }
    fs::write(path, rendered)?;
    Ok(())
}
