# 🦀 Rust + 🐭 Ratatui TUI Task Manager

Una aplicación profesional de gestión de tareas para la terminal, desarrollada con **Rust** y el motor de interfaz **Ratatui**. Este proyecto ha sido diseñado siguiendo una arquitectura modular estricta, priorizando la seguridad de los datos y una experiencia de usuario fluida.

## 🚀 Tecnologías Principales

- **Rust**: Lenguaje de alto rendimiento con garantías de seguridad de memoria. 🦀
- **Ratatui**: Biblioteca para la creación de interfaces de usuario enriqueceras en la terminal (TUI). 🎨
- **Crossterm**: Gestión de eventos de teclado y manipulación del modo raw de la terminal. ⌨️
- **Serde**: Framework de serialización para la transformación eficiente de datos. 🧬
- **Serde_JSON**: Persistencia de las tareas del usuario en formato JSON legible. 📄
- **TOML**: Gestión de la configuración técnica y estética de la aplicación. ⚙️

## 🏗️ Arquitectura del Proyecto

El proyecto se divide en módulos independientes para facilitar el mantenimiento y la escalabilidad:

| Módulo        | Responsabilidad                                                                    |
| :------------ | :--------------------------------------------------------------------------------- |
| `main.rs`     | Orquesta el ciclo de vida, la carga de datos y el bucle principal. 🎼              |
| `app.rs`      | Mantiene el estado de la aplicación (tareas, navegación, control de cierre). 🧠    |
| `models.rs`   | Define las estructuras de datos para Tareas y Configuración. 🧬                    |
| `ui.rs`       | Se encarga exclusivamente del renderizado de los componentes visuales. 🎨          |
| `handlers.rs` | Procesa las entradas del usuario y define la lógica de interacción. ⌨️             |
| `storage.rs`  | Gestiona la lectura y escritura en archivos físicos (JSON/TOML). 💾                |
| `tui.rs`      | Controla el acceso seguro a la terminal y gestiona la restauración ante fallos. 🛡️ |

## 🛠️ Características Destacadas

1.  **Persistencia Dual:** Separación clara entre datos de usuario (JSON) y preferencias de la aplicación (TOML).
2.  **Seguridad Anti-Fallos:** Implementación de _Panic Hooks_ para evitar que la terminal quede en un estado inconsistente si el programa falla.
3.  **Interfaz Dinámica:** Navegación por listas mediante `ListState` con soporte para desplazamiento (scrolling).
4.  **Configuración Personalizable:** Colores y metadatos del autor editables directamente desde el archivo de configuración.

## 📋 Requisitos y Ejecución

### 🐳 Despliegue con Docker

Este proyecto está preparado para ejecutarse en un entorno contenedorizado, garantizando que la interfaz se renderice correctamente mediante la asignación de un TTY.

#### 1. Construir la imagen

Utilizamos un _Multi-stage build_ para generar un binario optimizado de apenas unos megabytes:

```bash
docker build -t task-manager-tui .
```

#### 2. Ejecución sin persistencia

```bash
docker run -it --rm task-manager-tui
```

#### 3. Ejecución con persistencia (recomendado)

```bash
docker run -it --rm \
  -v $(pwd)/tasks.json:/app/tasks.json \
  -v $(pwd)/config.toml:/app/config.toml \
  task-manager-tui
```

### 🎯 Consolidación Final

Con esto, el ciclo de vida del proyecto está completo:

1.  **Código:** Modular, tipado y seguro.
2.  **Interfaz:** Dinámica, con modos y feedback visual.
3.  **Configuración:** Flexible mediante TOML.
4.  **Persistencia:** Robusta con JSON y UUIDs.
5.  **Documentación:** Profesional y lista para ser compartida.
6.  **Despliegue:** Contenedorizado y portátil.
