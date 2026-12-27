//! I18n_Check_Tool: subcomando `cargo kubo-i18n check [--path <dir>]` (R42).
//!
//! Comprueba, sin compilar, las traducciones del repositorio del núcleo o de
//! un Plugin_Crate: lee los usos de `i18n!` en el código y los
//! Translation_Resources (`locales/<Locale>/*.ftl`), muestra las claves
//! ausentes de cada Locale y termina con:
//!
//! - 0 si se cumple el English_Baseline, aunque haya avisos de otros Locales;
//! - 1 si falta alguna clave en `en`, faltan los recursos `en`, o la
//!   comprobación no se puede hacer (argumentos, `Cargo.toml` o código
//!   ilegibles).
//!
//! El código 2 (Plugin_Manifest que no se puede analizar) llegará en la tarea
//! 6.10 junto con la lectura del Plugin_Manifest (ver `check.rs`).
//!
//! Todo el análisis lo hacen las funciones de `kubo-build-check`, las mismas
//! que usan los scripts de compilación.

mod args;
mod check;
mod output;
mod project;

use std::path::PathBuf;
use std::process::ExitCode;

use args::{Command, USAGE};

/// Punto de entrada: analiza los argumentos y ejecuta la orden.
fn main() -> ExitCode {
    // `skip(1)` salta el nombre del programa.
    let command = match args::parse(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("error: {error}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    match command {
        Command::Help => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Command::Check { path } => run_check(path),
    }
}

/// Ejecuta `check` sobre `path` o, sin `path`, sobre la carpeta actual.
fn run_check(path: Option<PathBuf>) -> ExitCode {
    let dir = match target_dir(path) {
        Ok(dir) => dir,
        Err(message) => return fail(&message),
    };
    let project = match project::detect(&dir) {
        Ok(project) => project,
        Err(error) => return fail(&error.to_string()),
    };
    let report = match check::analyze(&project) {
        Ok(report) => report,
        Err(error) => return fail(&error.to_string()),
    };

    print!("{}", output::render(&project, &report));
    if report.meets_baseline() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Carpeta que se comprueba, como ruta completa.
///
/// `find_workspace` sube por las carpetas padre de la ruta, así que necesita
/// una ruta completa. `std::path::absolute` la completa con la carpeta actual
/// sin resolver enlaces, de modo que las rutas del informe se parecen a las
/// que escribió el usuario.
fn target_dir(path: Option<PathBuf>) -> Result<PathBuf, String> {
    let relative = path.unwrap_or_else(|| PathBuf::from("."));
    match std::path::absolute(&relative) {
        // Volver a juntar los componentes quita los `.` sueltos (`/a/.`), que
        // `absolute` conserva en Linux y macOS.
        Ok(dir) => Ok(dir.components().collect()),
        Err(error) => Err(format!("cannot use {}: {error}", relative.display())),
    }
}

/// Muestra un error que impide hacer la comprobación y devuelve el código 1.
fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::FAILURE
}
