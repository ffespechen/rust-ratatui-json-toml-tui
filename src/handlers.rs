// -- Gestión de eventos y acciones del usuario --
use crate::app::{App, InputMode};
use crate::models::Task;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(app: &mut App, event: KeyEvent) {
    match app.input_mode {
        InputMode::Normal => match event.code {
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
            KeyCode::Delete => {
                if let Some(i) = app.list_state.selected() {
                    if i < app.tasks.len() {
                        app.tasks.remove(i);
                        app.needs_save = true;
                        // Ajustar la selección después de eliminar
                        if i >= app.tasks.len() && !app.tasks.is_empty() {
                            app.list_state.select(Some(app.tasks.len() - 1));
                        } else if app.tasks.is_empty() {
                            app.list_state.select(None);
                        }
                    }
                }
            }
            KeyCode::Char('e') => {
                app.input_mode = InputMode::Editing;
            }
            _ => {}
        },
        InputMode::Editing => match event.code {
            KeyCode::Enter => {
                let input = app.input.trim();
                if !input.is_empty() {
                    let new_task = Task::new(app.input.drain(..).collect());
                    app.tasks.push(new_task);
                    app.needs_save = true;
                    app.input_mode = InputMode::Normal;
                }
            }
            KeyCode::Char(c) => app.input.push(c),
            KeyCode::Backspace => {
                app.input.pop();
            }
            KeyCode::Esc => {
                app.input_mode = InputMode::Normal;
                app.input.clear();
            }
            KeyCode::Tab => {
                app.next_priority();
            }
            _ => {}
        },
    }
}
