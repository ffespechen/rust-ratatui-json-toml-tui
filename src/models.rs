use ratatui::style::Color;
use serde::{Deserialize, Serialize};

// -- Estructura para el archivo JSON
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub completed: bool,
    pub priority: Priority,
}

impl Task {
    pub fn new(title: String) -> Self {
        Task {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            completed: false,
            priority: Priority::Medium,
        }
    }
}

// -- Estructura de configuración para el archivo TOML
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriorityColor {
    pub high: String,
    pub medium: String,
    pub low: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub highlight_color: String,
    pub version: String,
    pub author: String,
    pub last_updated: String,
    pub priority_colors: PriorityColor,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            highlight_color: "blue".to_string(),
            version: "0.1.0".to_string(),
            author: "Your Name".to_string(),
            last_updated: "2024-06-01".to_string(),
            priority_colors: PriorityColor {
                high: "red".to_string(),
                medium: "yellow".to_string(),
                low: "green".to_string(),
            },
        }
    }
}

impl AppConfig {
    pub fn parse_color(color_str: &str) -> Color {
        match color_str.to_lowercase().as_str() {
            "black" => Color::Black,
            "red" => Color::Red,
            "green" => Color::Green,
            "yellow" => Color::Yellow,
            "blue" => Color::Blue,
            "magenta" => Color::Magenta,
            "cyan" => Color::Cyan,
            "white" => Color::White,
            "lightyellow" => Color::LightYellow,
            _ => Color::White, // Valor por defecto
        }
    }

    pub fn get_priority_color(&self, priority: &Priority) -> Color {
        match priority {
            Priority::High => Self::parse_color(&self.priority_colors.high),
            Priority::Medium => Self::parse_color(&self.priority_colors.medium),
            Priority::Low => Self::parse_color(&self.priority_colors.low),
        }
    }

    pub fn get_highlight_color(&self) -> Color {
        match self.highlight_color.to_lowercase().as_str() {
            "black" => Color::Black,
            "red" => Color::Red,
            "green" => Color::Green,
            "yellow" => Color::Yellow,
            "blue" => Color::Blue,
            "magenta" => Color::Magenta,
            "cyan" => Color::Cyan,
            "white" => Color::White,
            "lightyellow" => Color::LightYellow,
            _ => Color::White, // Valor por defecto
        }
    }
}
