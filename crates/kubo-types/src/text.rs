//! Textos visibles: [`LocalizableText`] (se traduce) y [`DisplayText`] (texto
//! traducible o texto literal).
//!
//! Kubo guarda los textos sin traducir y los resuelve con el I18n_Service al
//! dibujar, así que cambiar de idioma no obliga a reconstruir los datos.

use crate::{Owner, TranslationKey, Value};

/// Texto que se traduce en el Active_Locale: propietario, Translation_Key y
/// Message_Arguments.
///
/// Los campos son privados. El código del núcleo y de los plugins lo crea con
/// la macro `i18n!`, que comprueba la clave al compilar; el Plugin_Host usa
/// [`LocalizableText::from_reference`] para las claves del Plugin_Manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizableText {
    owner: Owner,
    key: TranslationKey,
    args: Vec<(String, Value)>,
}

impl LocalizableText {
    /// Constructor que usa la macro `i18n!`. No forma parte de la API pública.
    ///
    /// `#[doc(hidden)]` lo oculta de la documentación. La clave es
    /// `&'static str` (un literal escrito en el código) porque la macro solo
    /// acepta literales, que ya ha validado al compilar.
    ///
    /// # Panics
    ///
    /// Si `key` no es una Translation_Key válida. No ocurre con claves que
    /// vienen de `i18n!`.
    #[doc(hidden)]
    pub fn __from_macro(owner: Owner, key: &'static str, args: Vec<(String, Value)>) -> Self {
        match TranslationKey::new(key) {
            Ok(key) => Self { owner, key, args },
            Err(error) => panic!("i18n! produced invalid translation key {key:?}: {error}"),
        }
    }

    /// Crea un texto sin argumentos a partir de una Translation_Key_Reference
    /// del Plugin_Manifest (Parte 2). El SDK no lo reexporta.
    pub fn from_reference(owner: Owner, key: TranslationKey) -> Self {
        Self {
            owner,
            key,
            args: Vec::new(),
        }
    }

    /// Propietario cuyos Translation_Resources resuelven la clave.
    pub fn owner(&self) -> &Owner {
        &self.owner
    }

    /// Clave del mensaje.
    pub fn key(&self) -> &TranslationKey {
        &self.key
    }

    /// Message_Arguments en el orden en que se escribieron.
    pub fn args(&self) -> &[(String, Value)] {
        &self.args
    }
}

/// Texto visible: literal (Plain_Text) o traducible (Localizable_Text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplayText {
    /// Plain_Text: se muestra tal cual, sin traducir (nombres de archivo, datos…).
    Plain(String),
    /// Localizable_Text: se traduce en el Active_Locale.
    Localized(LocalizableText),
}

// Las implementaciones de `From` permiten pasar un `String`, un `&str` o un
// `LocalizableText` donde se espera `impl Into<DisplayText>`.
impl From<String> for DisplayText {
    fn from(text: String) -> Self {
        Self::Plain(text)
    }
}

impl From<&str> for DisplayText {
    fn from(text: &str) -> Self {
        Self::Plain(text.to_owned())
    }
}

impl From<LocalizableText> for DisplayText {
    fn from(text: LocalizableText) -> Self {
        Self::Localized(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_macro_keeps_owner_key_and_args() {
        let args = vec![("count".to_owned(), Value::Int(3))];
        let text = LocalizableText::__from_macro(Owner::Kubo, "files-open", args.clone());
        assert_eq!(text.owner(), &Owner::Kubo);
        assert_eq!(text.key().as_str(), "files-open");
        assert_eq!(text.args(), args.as_slice());
    }

    #[test]
    #[should_panic(expected = "invalid translation key")]
    fn from_macro_rejects_invalid_key() {
        LocalizableText::__from_macro(Owner::Kubo, "not valid", Vec::new());
    }

    #[test]
    fn strings_become_plain_text() {
        assert_eq!(
            DisplayText::from("notes.txt"),
            DisplayText::Plain("notes.txt".to_owned())
        );
    }
}
