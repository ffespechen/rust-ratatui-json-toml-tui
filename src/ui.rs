use crate::app::App;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::Color,
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

pub fn render(app: &mut App, frame: &mut Frame) {
    let size = frame.area();

    // Layout principal
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4), // Para un header o barra de estado
            Constraint::Min(0),    // Para la lista de tareas
        ])
        .split(size);

    let header = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .title("🦀 Rust Ratatui 🐭 -- Tareas ")
        .title_alignment(Alignment::Center);

    let message =
        Paragraph::new("Presiona <q> / <Esc> para salir \n <Enter> para marcar como completada")
            .style(ratatui::style::Style::default().fg(Color::Red))
            .alignment(Alignment::Center)
            .block(header);

    // Renderizar la lista de tareas
    let style_color = app.config.get_highlight_color();
    let items: Vec<ListItem> = app
        .tasks
        .iter()
        .map(|t| {
            let status = if t.completed { "[x]" } else { "[ ]" };
            ListItem::new(format!("{} {}", status, t.title))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Tareas"))
        .highlight_style(
            ratatui::style::Style::default()
                .fg(style_color)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )
        .highlight_symbol(">>");

    frame.render_widget(message, chunks[0]);
    frame.render_stateful_widget(list, chunks[1], &mut app.list_state);
}
