//! Comprobaciones de compilación compartidas: traducciones y manifiesto.
//!
//! Lo usan el `build.rs` de `kubo-app`, el `build.rs` de los Plugin_Crates, la
//! macro `i18n!` y `cargo-kubo-i18n`. Como los cuatro llaman a las mismas
//! funciones, dan los mismos resultados (R42.9).
//!
//! El recorrido habitual es:
//!
//! 1. [`find_resource_dir`] o [`find_workspace`] localizan las carpetas a partir
//!    de los `Cargo.toml` (`[package.metadata.kubo]` y `[workspace.metadata.kubo]`).
//! 2. [`load_locales`] analiza los Translation_Resources (`<carpeta>/<Locale>/*.ftl`).
//! 3. [`scan_sources`] encuentra los usos de `i18n!("…")` en el código.
//! 4. [`baseline_report`] compara los usos con los recursos y produce un
//!    [`Report`] con las claves ausentes de cada Locale.
//! 5. [`emit_cargo`] escribe el informe como instrucciones para Cargo
//!    (`cargo::error=` y `cargo::warning=`) desde un `build.rs`.
//!
//! El `build.rs` de los plugins con el Status_Bar_Item_Budget
//! (`plugin_build_script`) llega en la tarea 6.10.

// Los módulos son privados; aquí se reexporta solo la API pública, para que
// quien use el crate no dependa de cómo está organizado por dentro.
mod cargo_output;
mod config;
mod diagnostic;
mod ftl;
mod locales;
mod position;
mod report;
mod scan;

pub use cargo_output::emit_cargo;
pub use config::{
    ConfigError, ResourceDir, ResourceDirSource, WorkspaceConfig, find_resource_dir, find_workspace,
};
pub use diagnostic::{Diagnostic, Location, Problem};
pub use locales::{LocaleResources, LocaleSet, MessageEntry, load_locale, load_locales};
pub use report::{KeyRef, MissingKey, Origin, Report, baseline_report};
pub use scan::{KeyUse, ScanError, scan_sources};

/// Locale de referencia: todas las claves tienen que estar en `en`
/// (English_Baseline).
pub const BASELINE_LOCALE: &str = "en";
