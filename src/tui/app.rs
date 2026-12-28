use crate::cli::parse::parse_time_amendment;
use crate::core::Activity;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditField {
    Name,
    Start,
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Normal,
    Filter,
    Edit { field: EditField, buffer: String },
}

pub struct App<'a> {
    pub activities: &'a mut Vec<Activity>,
    /// Position within the currently visible rows.
    pub selected: usize,
    pub filter: String,
    pub mode: Mode,
    pub dirty: bool,
    pub status: Option<String>,
    pub should_quit: bool,
    pending_g: bool,
}

impl<'a> App<'a> {
    pub fn new(activities: &'a mut Vec<Activity>) -> Self {
        Self {
            activities,
            selected: 0,
            filter: String::new(),
            mode: Mode::Normal,
            dirty: false,
            status: None,
            should_quit: false,
            pending_g: false,
        }
    }

    /// Array positions of visible rows, most recent first.
    pub fn visible(&self) -> Vec<usize> {
        self.activities
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, a)| a.name.starts_with(&self.filter))
            .map(|(i, _)| i)
            .collect()
    }

    /// The stable index (as shown by `log`) of the row at visible position `row`.
    pub fn stable_index(&self, position: usize) -> usize {
        self.activities.len() - 1 - position
    }

    fn selected_position(&self) -> Option<usize> {
        self.visible().get(self.selected).copied()
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match &self.mode {
            Mode::Normal => self.handle_normal(key),
            Mode::Filter => self.handle_filter(key),
            Mode::Edit { .. } => self.handle_edit(key),
        }
    }

    fn handle_normal(&mut self, key: KeyEvent) {
        let pending_g = self.pending_g;
        self.pending_g = false;
        self.status = None;
        let last = self.visible().len().saturating_sub(1);
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => self.selected = (self.selected + 1).min(last),
            KeyCode::Char('k') | KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Char('g') if pending_g => self.selected = 0,
            KeyCode::Char('g') => self.pending_g = true,
            KeyCode::Char('G') => self.selected = last,
            KeyCode::Char('/') => self.mode = Mode::Filter,
            KeyCode::Char('n') => self.enter_edit(EditField::Name),
            KeyCode::Char('s') => self.enter_edit(EditField::Start),
            KeyCode::Char('e') => self.enter_edit(EditField::End),
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn enter_edit(&mut self, field: EditField) {
        let Some(position) = self.selected_position() else {
            return;
        };
        let buffer = match field {
            EditField::Name => self.activities[position].name.clone(),
            EditField::Start | EditField::End => String::new(),
        };
        self.mode = Mode::Edit { field, buffer };
    }

    fn handle_filter(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.filter.clear();
                self.mode = Mode::Normal;
            }
            KeyCode::Enter => self.mode = Mode::Normal,
            KeyCode::Backspace => {
                self.filter.pop();
            }
            KeyCode::Char(c) => self.filter.push(c),
            _ => {}
        }
        let last = self.visible().len().saturating_sub(1);
        self.selected = self.selected.min(last);
    }

    fn handle_edit(&mut self, key: KeyEvent) {
        let Mode::Edit { field, buffer } = &mut self.mode else {
            return;
        };
        match key.code {
            KeyCode::Esc => self.mode = Mode::Normal,
            KeyCode::Backspace => {
                buffer.pop();
            }
            KeyCode::Char(c) => buffer.push(c),
            KeyCode::Enter => {
                let (field, buffer) = (*field, buffer.clone());
                self.commit_edit(field, &buffer);
            }
            _ => {}
        }
    }

    fn commit_edit(&mut self, field: EditField, buffer: &str) {
        let Some(position) = self.selected_position() else {
            self.mode = Mode::Normal;
            return;
        };
        let activity = &mut self.activities[position];
        match field {
            EditField::Name => {
                if buffer.is_empty() {
                    self.status = Some(String::from("Name must not be empty."));
                    return;
                }
                activity.name = buffer.to_string();
            }
            EditField::Start | EditField::End => {
                let amendment = match parse_time_amendment(buffer) {
                    Ok(amendment) => amendment,
                    Err(err) => {
                        self.status = Some(err.to_string());
                        return;
                    }
                };
                let result = match field {
                    EditField::Start => activity.amend(Some(amendment), None),
                    _ => activity.amend(None, Some(amendment)),
                };
                if let Err(err) = result {
                    self.status = Some(err.to_string());
                    return;
                }
            }
        }
        self.dirty = true;
        self.status = None;
        self.mode = Mode::Normal;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;
    use time::Duration;

    fn activities() -> Vec<Activity> {
        let start = datetime!(2024-06-10 10:00 +2);
        ["work:code", "work:review", "break"]
            .iter()
            .enumerate()
            .map(|(i, name)| Activity {
                name: name.to_string(),
                start: start + Duration::hours(2 * i as i64),
                end: Some(start + Duration::hours(2 * i as i64 + 1)),
            })
            .collect()
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::from(code)
    }

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            app.handle_key(key(KeyCode::Char(c)));
        }
    }

    #[test]
    fn j_and_k_clamp_to_bounds() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "kk");
        assert_eq!(app.selected, 0);
        press(&mut app, "jjjjj");
        assert_eq!(app.selected, 2);
    }

    #[test]
    fn gg_and_g_jump_to_top_and_bottom() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "G");
        assert_eq!(app.selected, 2);
        press(&mut app, "gg");
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn filter_hides_rows_but_keeps_stable_indices() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "/work");
        app.handle_key(key(KeyCode::Enter));
        let visible = app.visible();
        assert_eq!(visible, vec![1, 0], "positions of the two work activities");
        assert_eq!(app.stable_index(visible[0]), 1);
        assert_eq!(app.stable_index(visible[1]), 2);
    }

    #[test]
    fn filter_esc_clears_filter() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "/work");
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.filter, "");
        assert_eq!(app.visible().len(), 3);
    }

    #[test]
    fn edit_name_commit_mutates_and_sets_dirty() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "n");
        assert!(matches!(app.mode, Mode::Edit { field: EditField::Name, .. }));
        for _ in 0..5 {
            app.handle_key(key(KeyCode::Backspace));
        }
        press(&mut app, "lunch");
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.mode, Mode::Normal);
        assert!(app.dirty);
        assert_eq!(list[2].name, "lunch");
    }

    #[test]
    fn edit_esc_cancels_without_mutation() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "sxyz");
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.mode, Mode::Normal);
        assert!(!app.dirty);
        assert_eq!(list, activities());
    }

    #[test]
    fn edit_invalid_time_sets_status_and_stays_in_edit_mode() {
        let mut list = activities();
        let mut app = App::new(&mut list);
        press(&mut app, "snonsense");
        app.handle_key(key(KeyCode::Enter));
        assert!(app.status.is_some());
        assert!(!app.dirty);
        assert!(matches!(app.mode, Mode::Edit { .. }));
        assert_eq!(list, activities());
    }

    #[test]
    fn edit_relative_start_shifts_selected_activity() {
        let mut list = activities();
        let expected = list[2].start - Duration::hours(3);
        let mut app = App::new(&mut list);
        press(&mut app, "s-3h");
        app.handle_key(key(KeyCode::Enter));
        assert!(app.dirty);
        assert_eq!(list[2].start, expected);
    }
}
