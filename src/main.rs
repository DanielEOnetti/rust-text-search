use std::process;
use clap::Parser;
use minigrep::{Argumentos, buscar};

fn main() {
    // Parseamos los argumentos con Clap
    let args = Argumentos::parse();

    // Llamamos a la función principal de búsqueda
    if let Err(err) = buscar(args) {
        eprintln!("❌ Error: {}", err);
        process::exit(1);
    }
}
