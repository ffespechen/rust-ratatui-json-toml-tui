# --- Fase 1: Compilación (Build) ---
FROM rust:1.92-slim-bookworm AS builder

WORKDIR /usr/src/app
COPY . .

# Compilamos en modo release para máxima optimización
RUN cargo build --release

# --- Fase 2: Ejecución (Runtime) ---
FROM debian:bookworm-slim

# Instalamos dependencias mínimas si fueran necesarias (como certificados)
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copiamos el binario desde la fase de compilación
COPY --from=builder /usr/src/app/target/release/ratatui_json_toml ./task-manager

# Copiamos archivos de configuración iniciales si existen
COPY config.toml . 
COPY tasks.json .

# Comando para ejecutar la aplicación
ENTRYPOINT ["./task-manager"]