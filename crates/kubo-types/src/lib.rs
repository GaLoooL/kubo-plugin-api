//! Tipos compartidos entre Kubo_Core y los plugins.
//!
//! Este crate no depende de nada del host, así que se compila igual en el núcleo
//! (Windows, Linux, macOS) y dentro de cada plugin (`wasm32-wasip2`). Contiene:
//!
//! - Identificadores validados: [`PluginId`], [`TranslationKey`], [`PanelInstanceId`].
//! - El propietario de un recurso: [`Owner`].
//! - Los idiomas: [`Locale`].
//! - Los textos visibles: [`LocalizableText`] y [`DisplayText`].
//! - Las posiciones dentro de un texto (línea y columna): [`TextPosition`].
//! - El dato estructurado que cruza la frontera con los plugins: [`Value`]
//!   (su codificación en bytes, el Value_Codec, llega en la tarea 6.1).

// Cada módulo es privado y aquí se reexporta solo lo público, para que quien use
// el crate escriba `kubo_types::PluginId` sin conocer la estructura interna.
mod ident;
mod locale;
mod owner;
mod panel_instance_id;
mod plugin_id;
mod text;
mod text_position;
mod translation_key;
mod value;

pub use locale::{Locale, LocaleError};
pub use owner::Owner;
pub use panel_instance_id::{PanelInstanceId, PanelInstanceIdError};
pub use plugin_id::{PluginId, PluginIdError};
pub use text::{DisplayText, LocalizableText};
pub use text_position::TextPosition;
pub use translation_key::{TranslationKey, TranslationKeyError};
pub use value::Value;
