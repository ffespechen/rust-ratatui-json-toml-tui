// --- Estado de la aplicación ---
use crate::models::{AppConfig, Task};
use ratatui::widgets::ListState;

pub enum InputMode {
    Normal,
    Editing,
}
pub struct App {
    pub tasks: Vec<Task>,
    pub list_state: ListState,
    pub should_quit: bool,
    pub config: AppConfig,
    pub needs_save: bool,
    pub input_mode: InputMode,
    pub input: String,
}

impl App {
    pub fn new(tasks: Vec<Task>, config: AppConfig) -> Self {
        App {
            tasks,
            list_state: ListState::default(),
            should_quit: false,
            config,
            needs_save: false,
            input_mode: InputMode::Normal,
            input: String::new(),
        }
    }

    // Métodos para manejar la navegación y las acciones de la aplicación
    pub fn next(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= self.tasks.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.tasks.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }
}
