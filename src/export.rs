use std::collections::{BTreeMap, HashSet};
use thiserror::Error;
use time::{Duration, UtcOffset};
use crate::core::Activity;

#[derive(Error, Debug)]
pub enum ExportError {
pub fn render_hledger(activities: &[&Activity]) -> String {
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
}
