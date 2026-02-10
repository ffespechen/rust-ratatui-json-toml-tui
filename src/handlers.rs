// -- Gestión de eventos y acciones del usuario --
use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(app: &mut App, event: KeyEvent) {
    match event.code {
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        KeyCode::Down => app.next(),
        KeyCode::Up => app.previous(),
        KeyCode::Enter => {
            if let Some(i) = app.list_state.selected() {
                if let Some(task) = app.tasks.get_mut(i) {
                    task.completed = !task.completed;
                }
            }
            app.needs_save = true;
        }
        _ => {}
    }
}
