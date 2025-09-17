# 🔍 Rust Text Search

[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Una herramienta de línea de comandos potente y eficiente para buscar texto en archivos, desarrollada en Rust.

## ✨ Características

- **Búsqueda literal**: Búsqueda exacta de texto en archivos
- **Búsqueda insensible**: Ignora mayúsculas/minúsculas y tildes/acentos
- **Expresiones regulares**: Soporte completo para patrones regex
- **Salida JSON**: Exporta resultados en formato JSON
- **Normalización Unicode**: Manejo inteligente de caracteres especiales y tildes
- **Rendimiento optimizado**: Aprovecha la velocidad y seguridad de Rust

## 🚀 Instalación

### Prerrequisitos

- [Rust](https://rustup.rs/) (versión 1.70 o superior)
- Cargo (incluido con Rust)

### Desde el código fuente

```bash
git clone https://github.com/DanielEOnetti/rust-text-search.git
cd rust-text-search
cargo build --release
```

El ejecutable se generará en `target/release/`.

## 📖 Uso

### Sintaxis básica

```bash
cargo run -- [OPCIONES] <BUSQUEDA> <ARCHIVO>
```

### Ejemplos

#### Búsqueda literal (sensible a mayúsculas)
```bash
cargo run -- "función" archivo.txt
```

#### Búsqueda insensible a mayúsculas y tildes
```bash
cargo run -- --ignorar-case "funcion" archivo.txt
cargo run -- -i "FUNCIÓN" archivo.txt
```

#### Búsqueda con expresiones regulares
```bash
cargo run -- --regex "^[A-Z].*función.*$" archivo.txt
```

#### Salida en formato JSON
```bash
cargo run -- --json --ignorar-case "rust" archivo.txt
```

#### Combinando opciones
```bash
cargo run -- --regex --json "error|warning" logs.txt
```

### Opciones disponibles

| Opción | Descripción |
|--------|-------------|
| `-i, --ignorar-case` | Ignora mayúsculas/minúsculas y tildes |
| `--regex` | Usa expresiones regulares para la búsqueda |
| `--json` | Muestra los resultados en formato JSON |
| `-h, --help` | Muestra la ayuda |
| `-V, --version` | Muestra la versión |

## 🏗️ Arquitectura

El proyecto está estructurado de la siguiente manera:

```
src/
├── main.rs          # Punto de entrada de la aplicación
└── lib.rs           # Lógica principal de búsqueda
```

### Funciones principales

- `buscar()`: Función principal que coordina la búsqueda
- `buscar_palabra()`: Búsqueda literal sensible a mayúsculas
- `buscar_palabra_insensible_al_case()`: Búsqueda insensible con normalización Unicode
- `buscar_regex()`: Búsqueda usando expresiones regulares

## 🧪 Testing

El proyecto incluye una suite de tests comprehensiva:

```bash
cargo test
```

Los tests cubren:
- Búsqueda literal
- Búsqueda insensible a mayúsculas
- Búsqueda con regex
- Normalización de tildes y acentos

### Ejecutar tests con output detallado

```bash
cargo test -- --nocapture
```

## 📦 Dependencias

- `clap`: Parser de argumentos de línea de comandos
- `regex`: Soporte para expresiones regulares
- `serde_json`: Serialización JSON
- `unicode-normalization`: Normalización de caracteres Unicode

## 🔧 Desarrollo

### Compilar en modo debug

```bash
cargo build
```

### Compilar en modo release (optimizado)

```bash
cargo build --release
```

### Ejecutar con logs de debug

```bash
RUST_LOG=debug cargo run -- --help
```

## 📝 Ejemplos de uso práctico

### Buscar errores en logs
```bash
cargo run -- --regex --json "(ERROR|FATAL)" application.log
```

### Buscar funciones en código fuente
```bash
cargo run -- --regex "^fn\s+\w+" src/lib.rs
```

### Búsqueda flexible de nombres
```bash
cargo run -- --ignorar-case "josé" contactos.txt
```


## 📄 Licencia

Este proyecto está licenciado bajo la Licencia MIT - ver el archivo [LICENSE](LICENSE) para más detalles.

## ✍️ Autor

**Dani** - Desarrollador principal

## 🙏 Agradecimientos

- Comunidad de Rust por las excelentes herramientas y documentación
- Contribuidores de las crates utilizadas en este proyecto

---

⭐ ¡Si este proyecto te resulta útil, considera darle una estrella en GitHub!