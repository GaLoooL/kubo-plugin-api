//! Crate de prueba que reexporta `i18n!` como lo harán `kubo-i18n` (núcleo) y
//! `kubo-plugin-sdk` (plugins).
//!
//! Sus Translation_Resources están en `locales/en/`; las pruebas de
//! `tests/` comprueban qué acepta y qué rechaza la macro.

/// Lo que necesita el código que genera `i18n!`. No forma parte de la API.
#[doc(hidden)]
pub mod __private {
    pub use kubo_i18n_macro::i18n_impl;
    pub use kubo_types::{LocalizableText, Value};

    /// Propietario de los textos de este crate.
    pub fn owner() -> kubo_types::Owner {
        kubo_types::Owner::Kubo
    }
}

/// Crea un `LocalizableText` con una Translation_Key literal y Message_Arguments
/// con nombre: `i18n!("greeting", name = "Ada")`.
///
/// `#[macro_export]` hace pública la macro en la raíz del crate. `$crate` es
/// la ruta de este crate vista desde quien llama; se la pasa a la macro
/// procedural, que no tiene `$crate` (ver la documentación de `kubo-i18n-macro`).
#[macro_export]
macro_rules! i18n {
    ($($tokens:tt)*) => {
        $crate::__private::i18n_impl!($crate; $($tokens)*)
    };
}
