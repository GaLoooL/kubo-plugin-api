//! Macro procedural que hay detrás de `i18n!` (R31.10, R31.12, R31.15, R37.14).
//!
//! # Qué es una macro procedural
//!
//! Una macro procedural es una función de Rust que el compilador ejecuta
//! mientras compila otro crate. Recibe el código que hay entre los paréntesis
//! de la llamada como un [`TokenStream`] (una secuencia de *tokens*:
//! identificadores, literales, signos de puntuación y grupos entre paréntesis,
//! corchetes o llaves) y devuelve otro `TokenStream` con el código que
//! sustituye a la llamada. Por eso tiene que vivir en un crate propio de tipo
//! `proc-macro` (ver `Cargo.toml`): el compilador lo compila para el equipo que
//! compila y lo carga como una biblioteca.
//!
//! Para no trabajar token a token se usan dos crates:
//!
//! - `syn` analiza los tokens y los convierte en estructuras con significado
//!   (un literal de cadena, una expresión, un identificador).
//! - `quote` hace lo contrario: la macro `quote!` escribe código Rust con
//!   huecos (`#nombre`) y lo convierte en tokens.
//!
//! `proc-macro2` es una copia de los tipos del compilador (`proc_macro`) que
//! también funciona fuera de una macro; `syn` y `quote` trabajan con ella.
//!
//! Cada token lleva un *span*: el lugar del código fuente del que viene
//! (archivo, línea y columna). Si la macro devuelve `compile_error!("…")` con
//! el span del literal de la clave, rustc señala exactamente ese literal, con
//! su archivo y su línea, como hace con sus propios errores.
//!
//! # Por qué la macro pública es un `macro_rules!`
//!
//! El código que genera la macro tiene que nombrar tipos de otro crate
//! (`LocalizableText`, `Value`). Una macro procedural no conoce el nombre con
//! el que el crate que la usa ve esos tipos, y no tiene `$crate`, la variable
//! que sí tienen las macros `macro_rules!` y que siempre apunta al crate que
//! define la macro, se llame como se llame en el crate que la usa. Por eso los
//! crates que ofrecen `i18n!` (`kubo-i18n` en el núcleo y `kubo-plugin-sdk` en
//! los plugins) la definen así:
//!
//! ```ignore
//! #[macro_export]
//! macro_rules! i18n {
//!     ($($t:tt)*) => { $crate::__private::i18n_impl!($crate; $($t)*) };
//! }
//! ```
//!
//! y la macro procedural recibe primero esa ruta, después `;` y después lo que
//! escribió el usuario. El módulo oculto `__private` de ese crate tiene que
//! contener:
//!
//! - `i18n_impl`: esta macro (`pub use kubo_i18n_macro::i18n_impl;`).
//! - `LocalizableText` y `Value`: los de `kubo-types`.
//! - `fn owner() -> Owner`: el propietario de los textos (`Owner::Kubo` en
//!   `kubo-i18n`).
//!
//! # Qué comprueba
//!
//! 1. Que la clave es un literal de cadena y una Translation_Key válida.
//! 2. Que los Message_Arguments son `nombre = expresión` sin nombres repetidos.
//! 3. Que la clave tiene un mensaje válido y no vacío en los recursos `en` del
//!    crate que la usa (ver el módulo `resources`).

// `proc_macro` es la biblioteca del compilador para macros procedurales. Solo
// está disponible en crates de tipo `proc-macro` y no hace falta declararla
// en `Cargo.toml`.
mod expand;
mod input;
mod resources;

use proc_macro::TokenStream;

/// Implementación de `i18n!`. No se usa directamente: la llama la macro
/// `i18n!` de `kubo-i18n` o de `kubo-plugin-sdk`.
///
/// Entrada: `<ruta del crate>; "clave", nombre = expresión, …`.
/// Salida: una expresión de tipo `LocalizableText` o un `compile_error!`.
#[doc(hidden)]
#[proc_macro]
pub fn i18n_impl(input: TokenStream) -> TokenStream {
    // `syn::parse_macro_input!` es una macro de `syn` que analiza la entrada
    // con `MacroInput::parse` y, si falla, devuelve directamente el error de
    // compilación con su span.
    let input = syn::parse_macro_input!(input as input::MacroInput);
    match expand::expand(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
