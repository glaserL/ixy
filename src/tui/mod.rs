pub mod app;
mod ui;

use crate::core::Activity;
use app::App;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TuiError {
    #[error(transparent)]
    IOError(#[from] std::io::Error),
}

/// Runs the interactive editor. Returns whether any activity was modified.
pub fn run(activities: &mut Vec<Activity>) -> Result<bool, TuiError> {
    let mut terminal = ratatui::init();
    let mut app = App::new(activities);
    let result = loop {
        if let Err(err) = terminal.draw(|frame| ui::draw(frame, &app)) {
            break Err(TuiError::from(err));
        }
        match event::read() {
            Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => app.handle_key(key),
            Ok(_) => {}
            Err(err) => break Err(TuiError::from(err)),
        }
        if app.should_quit {
            break Ok(app.dirty);
        }
    };
    ratatui::restore();
    result
}
