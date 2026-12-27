//! Clave de un mensaje traducible ([`TranslationKey`]) y su validación.
//!
//! Sigue la sintaxis de identificador de mensaje de Fluent: una letra ASCII
//! seguida de letras ASCII, dígitos, guiones o guiones bajos
//! (`[A-Za-z][A-Za-z0-9_-]*`).

use std::fmt;
use std::str::FromStr;

use crate::ident::{CharError, check_chars};

/// Translation_Key validada.
///
/// Solo se puede crear con [`TranslationKey::new`] (o `"…".parse()`), así que
/// todo valor de este tipo cumple la gramática.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TranslationKey(String);

impl TranslationKey {
    /// Valida `text` y lo convierte en una `TranslationKey`.
    pub fn new(text: &str) -> Result<Self, TranslationKeyError> {
        match check_chars(text, is_start, is_rest) {
            Ok(()) => Ok(Self(text.to_owned())),
            Err(CharError::Empty) => Err(TranslationKeyError::Empty),
            Err(CharError::InvalidStart(ch)) => Err(TranslationKeyError::InvalidStart(ch)),
            Err(CharError::InvalidChar { position, ch }) => {
                Err(TranslationKeyError::InvalidChar { position, ch })
            }
        }
    }

    /// Devuelve la clave como texto.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_start(ch: char) -> bool {
    ch.is_ascii_alphabetic()
}

fn is_rest(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '-' || ch == '_'
}

impl fmt::Display for TranslationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for TranslationKey {
    type Err = TranslationKeyError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text)
    }
}

/// Motivo por el que un texto no es una Translation_Key válida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslationKeyError {
    /// La clave está vacía.
    Empty,
    /// El primer carácter no es una letra ASCII.
    InvalidStart(char),
    /// Un carácter no es una letra ASCII, un dígito, un guion ni un guion bajo.
    InvalidChar {
        /// Posición del carácter, contada en caracteres desde 0.
        position: usize,
        /// Carácter no permitido.
        ch: char,
    },
}

impl fmt::Display for TranslationKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "translation key must not be empty"),
            Self::InvalidStart(ch) => {
                write!(
                    f,
                    "translation key must start with an ASCII letter, got {ch:?}"
                )
            }
            Self::InvalidChar { position, ch } => write!(
                f,
                "translation key may only contain ASCII letters, digits, '-' and '_', \
                 got {ch:?} at position {position}"
            ),
        }
    }
}

impl std::error::Error for TranslationKeyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_keys() {
        for text in ["a", "save", "menu-file_open", "Title2", "kubo-locale-name"] {
            let key = TranslationKey::new(text).expect(text);
            assert_eq!(key.as_str(), text);
        }
    }

    #[test]
    fn rejects_invalid_keys() {
        assert_eq!(TranslationKey::new(""), Err(TranslationKeyError::Empty));
        assert_eq!(
            TranslationKey::new("-save"),
            Err(TranslationKeyError::InvalidStart('-'))
        );
        assert_eq!(
            TranslationKey::new("_save"),
            Err(TranslationKeyError::InvalidStart('_'))
        );
        assert_eq!(
            TranslationKey::new("1save"),
            Err(TranslationKeyError::InvalidStart('1'))
        );
        assert_eq!(
            TranslationKey::new("save.as"),
            Err(TranslationKeyError::InvalidChar {
                position: 4,
                ch: '.'
            })
        );
        assert_eq!(
            TranslationKey::new("guardar como"),
            Err(TranslationKeyError::InvalidChar {
                position: 7,
                ch: ' '
            })
        );
    }

    #[test]
    fn rejects_non_ascii_letters() {
        assert_eq!(
            TranslationKey::new("éxito"),
            Err(TranslationKeyError::InvalidStart('é'))
        );
        // Las letras con tilde o la eñe no son ASCII.
        assert_eq!(
            TranslationKey::new("año"),
            Err(TranslationKeyError::InvalidChar {
                position: 1,
                ch: 'ñ'
            })
        );
    }

    #[test]
    fn parse_validates_like_new() {
        let key: TranslationKey = "title-bar_menu".parse().expect("valid key");
        assert_eq!(key.to_string(), "title-bar_menu");
        assert_eq!(
            "".parse::<TranslationKey>(),
            Err(TranslationKeyError::Empty)
        );
    }
}
