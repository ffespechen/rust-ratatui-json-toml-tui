use ratatui::style::Color;
use serde::{Deserialize, Serialize};

// -- Estructura para el archivo JSON
#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub completed: bool,
}

// -- Estructura de configuración para el archivo TOML
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub highlight_color: String,
    pub version: String,
    pub author: String,
    pub last_updated: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            highlight_color: "blue".to_string(),
            version: "0.1.0".to_string(),
            author: "Your Name".to_string(),
            last_updated: "2024-06-01".to_string(),
        }
    }
}

impl AppConfig {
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
            "lightywellow" => Color::LightYellow,
            _ => Color::White, // Valor por defecto
        }
    }
}
