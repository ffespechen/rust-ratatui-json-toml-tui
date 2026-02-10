use crate::models::{AppConfig, Task};
use std::fs;
use std::path::Path;

const PATH: &str = "tasks.json";

pub fn load_tasks() -> Vec<Task> {
    let path = Path::new(PATH);

    if path.exists() {
        let data = fs::read_to_string(path).expect(" 🚨 No se pudo leer el archivo");
        serde_json::from_str(&data).expect(" 🚨 No se pudo parsear el JSON")
    } else {
        Vec::new()
    }
}

pub fn save_tasks(tasks: &Vec<Task>) -> Result<(), std::io::Error> {
    let json = serde_json::to_string_pretty(tasks).expect(" 🚨 No se pudo convertir a JSON");
    fs::write(PATH, json)?;
    Ok(())
}

pub fn load_config() -> AppConfig {
    let path = Path::new("config.toml");

    if path.exists() {
        let data =
            fs::read_to_string(path).expect(" 🚨 No se pudo leer el archivo de configuración");
        toml::from_str(&data).expect(" 🚨 No se pudo parsear el TOML")
    } else {
        AppConfig::default()
    }
}
