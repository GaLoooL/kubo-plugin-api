//! Identificador de idioma ([`Locale`]).
//!
//! Un Locale tiene sintaxis BCP 47 con un código de idioma y, opcionalmente,
//! una subetiqueta de región: `en`, `es`, `es-ES`, `es-MX`. El análisis lo hace
//! el crate `unic-langid`, que queda oculto detrás de esta API: el resto del
//! código solo ve texto canónico.

use std::fmt;
use std::str::FromStr;

use unic_langid::LanguageIdentifier;

/// Locale validado y en forma canónica (idioma en minúsculas y región en
/// mayúsculas, separados por `-`; por ejemplo `es-ES`).
///
/// Dos Locales escritos de forma distinta (`ES_es` y `es-ES`) son iguales
/// porque se guardan ya canonicalizados. El orden es el lexicográfico del texto.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Locale(String);

impl Locale {
    /// Analiza `text` como Locale y lo canonicaliza.
    pub fn new(text: &str) -> Result<Self, LocaleError> {
        let id: LanguageIdentifier = match text.parse() {
            Ok(id) => id,
            Err(_) => return Err(LocaleError::Syntax),
        };

        // `unic-langid` acepta `und` (idioma indefinido); un Locale de Kubo
        // necesita un idioma concreto.
        if id.language.is_empty() {
            return Err(LocaleError::MissingLanguage);
        }
        // Kubo solo admite idioma y región (glosario: Locale).
        if id.script.is_some() || id.variants().next().is_some() {
            return Err(LocaleError::UnsupportedSubtags);
        }

        Ok(Self(id.to_string()))
    }

    /// Devuelve el Locale como texto canónico, por ejemplo `es-ES`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Devuelve el idioma base, sin la región: `es` para `es-ES`.
    pub fn language(&self) -> &str {
        match self.0.split_once('-') {
            Some((language, _region)) => language,
            None => &self.0,
        }
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Locale {
    type Err = LocaleError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text)
    }
}

/// Motivo por el que un texto no es un Locale válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleError {
    /// No es un identificador de idioma BCP 47.
    Syntax,
    /// Es `und` (idioma indefinido) o no tiene idioma.
    MissingLanguage,
    /// Tiene subetiquetas de escritura o de variante, que Kubo no admite.
    UnsupportedSubtags,
}

impl fmt::Display for LocaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax => write!(f, "locale is not a valid BCP 47 language identifier"),
            Self::MissingLanguage => write!(f, "locale must have a language subtag"),
            Self::UnsupportedSubtags => {
                write!(f, "locale may only have a language and an optional region")
            }
        }
    }
}

impl std::error::Error for LocaleError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_and_exposes_language() {
        let locale = Locale::new("ES-es").unwrap();
        assert_eq!(locale.as_str(), "es-ES");
        assert_eq!(locale.language(), "es");
        assert_eq!(Locale::new("en").unwrap().language(), "en");
    }

    #[test]
    fn rejects_unsupported_locales() {
        assert_eq!(Locale::new("not a locale"), Err(LocaleError::Syntax));
        assert_eq!(Locale::new("und"), Err(LocaleError::MissingLanguage));
        assert_eq!(
            Locale::new("sr-Latn-RS"),
            Err(LocaleError::UnsupportedSubtags)
        );
    }
}
