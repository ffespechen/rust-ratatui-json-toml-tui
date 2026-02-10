use crate::app::{App, InputMode};
use crate::models::Priority;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::Color,
    text::{Line, Span},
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
            Constraint::Length(4), // Para futuros widgets o detalles de tareas
        ])
        .split(size);

    let header = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .title("🦀 Rust Ratatui 🐭 -- Tareas ")
        .title_alignment(Alignment::Center);

    let message = Paragraph::new(
        "Presiona <q> / <Esc> para salir \n <Enter> Marcar como completada - <E> Modo edición",
    )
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
            let (prioridad, color) = match t.priority {
                Priority::Low => (" (-) ", app.config.get_priority_color(&Priority::Low)),
                Priority::Medium => (" ( ) ", app.config.get_priority_color(&Priority::Medium)),
                Priority::High => (" (+) ", app.config.get_priority_color(&Priority::High)),
            };

            let tarea_item = Line::from(vec![
                Span::styled(status, ratatui::style::Style::default().fg(color)),
                Span::styled(prioridad, ratatui::style::Style::default().fg(color)),
                Span::raw(format!("{:<25}", t.title.trim())),
                Span::raw(format!("(ID: {})", t.id)),
            ]);

            ListItem::new(tarea_item)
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

    let input_block = Paragraph::new(format!(
        "{} ** ({:?})",
        app.input.as_str(),
        &app.selected_priority
    ))
    .block(Block::default().borders(Borders::ALL).title(
        "Nueva Tarea **modo edición** <Enter> Agregar | <Tab> Cambiar Prioridad | <Esc> Cancelar",
    ));

    if list.len() > 0 {
        app.list_state.select(app.list_state.selected().or(Some(0)));
    }

    frame.render_widget(message, chunks[0]);
    frame.render_stateful_widget(list, chunks[1], &mut app.list_state);
    frame.render_widget(input_block, chunks[2]);

    if let InputMode::Editing = app.input_mode {
        frame.set_cursor_position(
            // Posición del cursor al final del input
            (chunks[2].x + app.input.len() as u16 + 1, chunks[2].y + 1),
        );
    }
}
