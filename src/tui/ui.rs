use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Row, Table};
use ratatui::Frame;

use crate::cli::format::{fmt_duration, format_time};
use crate::tui::app::{App, EditField, Mode};

fn activity_row<'a>(app: &App, position: usize) -> Row<'a> {
    let activity = &app.activities[position];
    Row::new(vec![
        format!("{:>3}", app.stable_index(position)),
        activity.start.date().to_string(),
        format_time(Some(activity.start)),
        format_time(activity.end),
        fmt_duration(activity.duration()),
        activity.name.clone(),
    ])
}

fn bottom_bar(app: &App) -> Line<'static> {
    match &app.mode {
        Mode::Filter => Line::from(format!("/{:}", app.filter)),
        Mode::Edit { field, buffer } => {
            let label = match field {
                EditField::Name => "name",
                EditField::Start => "start (HH:MM, +30min, -3h)",
                EditField::End => "end (HH:MM, +30min, -3h)",
            };
            Line::from(format!("{label}: {buffer}"))
        }
        Mode::Normal => match &app.status {
            Some(status) => Line::from(status.clone()),
            None => Line::from(
                "j/k move  gg/G top/bottom  / filter  n name  s start  e end  q quit",
            ),
        },
    }
}

pub fn draw(frame: &mut Frame, app: &App) {
    let [table_area, bar_area] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(frame.area());

    let rows: Vec<Row> = app
        .visible()
        .into_iter()
        .map(|position| activity_row(app, position))
        .collect();
    let widths = [
        Constraint::Length(3),
        Constraint::Length(10),
        Constraint::Length(5),
        Constraint::Length(5),
        Constraint::Length(9),
        Constraint::Min(10),
    ];
    let table = Table::new(rows, widths)
        .header(
            Row::new(vec!["#", "Date", "Start", "End", "Duration", "Name"])
                .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .block(Block::default().borders(Borders::ALL).title("ixy"));

    let mut state = ratatui::widgets::TableState::default();
    state.select(Some(app.selected));
    frame.render_stateful_widget(table, table_area, &mut state);
    frame.render_widget(bottom_bar(app), bar_area);
}
