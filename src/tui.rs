use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{io, panic};

pub struct Tui {
    pub terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl Tui {
    pub fn init() -> io::Result<Self> {
        // Configurar el terminal para la interfaz de usuario
        execute!(io::stdout(), EnterAlternateScreen)?;
        enable_raw_mode()?;

        let backend = CrosstermBackend::new(io::stdout());
        let terminal = Terminal::new(backend)?;

        // Panic Hook para restaurar el terminal en caso de un panic
        // Si tu programa encuentra un error irrecuperable (un panic!)
        // y no hemos restaurado la terminal,
        // el usuario se quedará con una pantalla "congelada",
        // sin cursor o con colores extraños,
        // obligándolo a cerrar la pestaña de la terminal manualmente.
        let panic_hook = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let _ = disable_raw_mode();
            let _ = execute!(io::stdout(), LeaveAlternateScreen);
            panic_hook(info);
        }));

        Ok(Tui { terminal })
    }

    pub fn restore(&mut self) -> io::Result<()> {
        disable_raw_mode()?;
        execute!(io::stdout(), LeaveAlternateScreen)?;
        self.terminal.show_cursor()?;
        Ok(())
    }
}
