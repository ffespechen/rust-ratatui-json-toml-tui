mod app;
mod handlers;
mod models;
mod storage;
mod tui;
mod ui;

use crate::app::App;
use crate::tui::Tui;
use crossterm::event::{self, Event};
use std::io;

fn main() -> io::Result<()> {
    // 1.1 Cargar la persistencia (tasks.json)
    let tasks = storage::load_tasks();
    // 1.2 Cargar la configuración (config.toml)
    let config = storage::load_config();

    // 2. Inicializar estado de la aplicación (App)
    let mut app = App::new(tasks, config);

    // 3. Inicializar la interfaz de usuario (Tui)
    let mut tui = Tui::init()?;

    // 4. Bucle principal de eventos
    while !app.should_quit {
        // Renderizar la interfaz de usuario
        tui.terminal.draw(|f| ui::render(&mut app, f))?;

        // Manejar eventos de entrada
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key_event) = event::read()? {
                handlers::handle_input(&mut app, key_event);
                if app.needs_save {
                    let _ = storage::save_tasks(&app.tasks);
                    app.needs_save = false;
                }
            }
        }
    }

    // 5. Restaurar el terminal antes de salir
    tui.restore()?;

    Ok(())
}
