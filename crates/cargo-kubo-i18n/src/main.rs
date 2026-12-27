//! I18n_Check_Tool: subcomando `cargo kubo-i18n check`.
//!
//! Todavía no hace nada. En la tarea 3.22 comprobará las traducciones del
//! repositorio del núcleo y en la tarea 6.10 las de un Plugin_Crate, con las
//! mismas funciones de `kubo-build-check` que usan los scripts de compilación.

use std::process::ExitCode;

/// Punto de entrada. Por ahora avisa de que no está implementado y termina con
/// código 1, para que nadie lo tome por una comprobación superada.
fn main() -> ExitCode {
    eprintln!("cargo-kubo-i18n: not implemented yet");
    ExitCode::FAILURE
}
