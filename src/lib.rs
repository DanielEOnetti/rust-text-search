use std::error::Error;
use std::fs;
use clap::Parser;
use regex::Regex;
use serde_json;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Función principal de búsqueda
pub fn buscar(argumentos: Argumentos) -> Result<(), Box<dyn Error>> {
    let contenido = fs::read_to_string(&argumentos.nombre_archivo)?;

    // Seleccionamos el método de búsqueda
    let resultados = if argumentos.regex {
        buscar_regex(&argumentos.busqueda, &contenido)
    } else if argumentos.ignorar_case {
        buscar_palabra_insensible_al_case(&argumentos.busqueda, &contenido)
    } else {
        buscar_palabra(&argumentos.busqueda, &contenido)
    };

    // Salida en JSON si se activa el flag
    if argumentos.json {
        let json = serde_json::to_string(&resultados)?;
        println!("{}", json);
    } else {
        for linea in resultados {
            println!("{}", linea);
        }
    }

    Ok(())
}

/// Estructura de argumentos de línea de comandos
#[derive(Parser, Debug)]
#[command(author = "Dani", version, about = "Busca texto en archivos", long_about = None)]
pub struct Argumentos {
    /// Texto a buscar
    pub busqueda: String,

    /// Nombre del archivo donde buscar
    pub nombre_archivo: String,

    /// Ignorar mayúsculas/minúsculas y tildes
    #[arg(short = 'i', long = "ignorar-case")]
    pub ignorar_case: bool,

    /// Usar expresiones regulares
    #[arg(long)]
    pub regex: bool,

    /// Mostrar resultados en formato JSON
    #[arg(long)]
    pub json: bool,
}

/// Búsqueda literal sensible a mayúsculas
pub fn buscar_palabra<'a>(busqueda: &str, contenido: &'a str) -> Vec<&'a str> {
    let mut resultados = Vec::new();
    for linea in contenido.lines() {
        if linea.contains(busqueda) {
            resultados.push(linea);
        }
    }
    resultados
}

/// Búsqueda literal insensible a mayúsculas y tildes
pub fn buscar_palabra_insensible_al_case<'a>(busqueda: &str, contenido: &'a str) -> Vec<&'a str> {
    // Normalizamos la búsqueda
    let busqueda_normalizada: String = busqueda
        .to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect();

    let mut resultados = Vec::new();

    for linea in contenido.lines() {
        let linea_normalizada: String = linea
            .to_lowercase()
            .nfd()
            .filter(|c| !is_combining_mark(*c))
            .collect();

        if linea_normalizada.contains(&busqueda_normalizada) {
            resultados.push(linea);
        }
    }

    resultados
}

/// Búsqueda usando expresiones regulares
pub fn buscar_regex<'a>(pattern: &str, contenido: &'a str) -> Vec<&'a str> {
    let re = Regex::new(pattern).unwrap();
    let mut resultados = Vec::new();

    for linea in contenido.lines() {
        if re.is_match(linea) {
            resultados.push(linea);
        }
    }

    resultados
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buscar_palabra() {
        let contenido = "Rust:\nseguro, rapido, productivo\nElige tres.";
        assert_eq!(
            vec!["seguro, rapido, productivo"],
            buscar_palabra("pro", contenido)
        );
    }

    #[test]
    fn test_buscar_palabra_insensible() {
        let contenido = "Rust:\nseguro, rapido, productivo\nSin duda alguna\nElige tres.";
        assert_eq!(
            vec!["seguro, rapido, productivo", "Sin duda alguna"],
            buscar_palabra_insensible_al_case("gU", contenido)
        );
    }

    #[test]
    fn test_buscar_regex() {
        let contenido = "Amor eterno\nTu mirada\nSusurros de tu voz\nEl sol se pone";
        assert_eq!(
            vec!["Amor eterno", "Susurros de tu voz"],
            buscar_regex(r".*or.*", contenido)
        );
    }

    #[test]
    fn test_insensible_tildes() {
        let contenido = "Canción de amor\nEl corazón late\nDolor intenso";
        assert_eq!(
            vec!["Canción de amor", "El corazón late"],
            buscar_palabra_insensible_al_case("corazon", contenido)
        );
    }
}
