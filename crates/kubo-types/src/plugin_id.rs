//! Identificador de un Plugin ([`PluginId`]) y su validación.
//!
//! Un Plugin_Id tiene de 3 a 64 caracteres, empieza por una letra minúscula
//! ASCII y sigue con letras minúsculas ASCII, dígitos o guiones
//! (`[a-z][a-z0-9-]*`). El identificador `kubo` está reservado para el núcleo.

use std::fmt;
use std::str::FromStr;

use crate::ident::{CharError, check_chars};

/// Longitud mínima en caracteres.
const MIN_LEN: usize = 3;
/// Longitud máxima en caracteres.
const MAX_LEN: usize = 64;
/// Identificador que ningún plugin puede usar porque designa al núcleo.
const RESERVED: &str = "kubo";

/// Identificador validado de un Plugin.
///
/// Solo se puede crear con [`PluginId::new`] (o `"…".parse()`), así que todo
/// valor de este tipo cumple la gramática.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginId(String);

impl PluginId {
    /// Valida `text` y lo convierte en un `PluginId`.
    pub fn new(text: &str) -> Result<Self, PluginIdError> {
        // Primero la longitud, para dar el error más útil con textos vacíos o
        // demasiado largos.
        let len = text.chars().count();
        if !(MIN_LEN..=MAX_LEN).contains(&len) {
            return Err(PluginIdError::InvalidLength { len });
        }

        match check_chars(text, is_start, is_rest) {
            Ok(()) => {}
            // `Empty` no puede ocurrir porque la longitud ya es al menos 3.
            Err(CharError::Empty) => return Err(PluginIdError::InvalidLength { len }),
            Err(CharError::InvalidStart(ch)) => return Err(PluginIdError::InvalidStart(ch)),
            Err(CharError::InvalidChar { position, ch }) => {
                return Err(PluginIdError::InvalidChar { position, ch });
            }
        }

        if text == RESERVED {
            return Err(PluginIdError::Reserved);
        }

        Ok(Self(text.to_owned()))
    }

    /// Devuelve el identificador como texto.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn is_start(ch: char) -> bool {
    ch.is_ascii_lowercase()
}

fn is_rest(ch: char) -> bool {
    ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-'
}

impl fmt::Display for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// `FromStr` permite escribir `"mi-plugin".parse::<PluginId>()`.
impl FromStr for PluginId {
    type Err = PluginIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text)
    }
}

/// Motivo por el que un texto no es un Plugin_Id válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginIdError {
    /// No tiene entre 3 y 64 caracteres; `len` es la longitud recibida.
    InvalidLength {
        /// Número de caracteres del texto recibido.
        len: usize,
    },
    /// El primer carácter no es una letra minúscula ASCII.
    InvalidStart(char),
    /// Un carácter no es una letra minúscula ASCII, un dígito ni un guion.
    InvalidChar {
        /// Posición del carácter, contada en caracteres desde 0.
        position: usize,
        /// Carácter no permitido.
        ch: char,
    },
    /// Es el identificador reservado `kubo`.
    Reserved,
}

impl fmt::Display for PluginIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength { len } => write!(
                f,
                "plugin id must have {MIN_LEN} to {MAX_LEN} characters, got {len}"
            ),
            Self::InvalidStart(ch) => {
                write!(
                    f,
                    "plugin id must start with a lowercase ASCII letter, got {ch:?}"
                )
            }
            Self::InvalidChar { position, ch } => write!(
                f,
                "plugin id may only contain lowercase ASCII letters, digits and '-', \
                 got {ch:?} at position {position}"
            ),
            Self::Reserved => write!(f, "plugin id {RESERVED:?} is reserved"),
        }
    }
}

impl std::error::Error for PluginIdError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_ids() {
        for text in ["abc", "fixture-provider", "git2", "ab-", &"a".repeat(64)] {
            let id = PluginId::new(text).expect(text);
            assert_eq!(id.as_str(), text);
        }
    }

    #[test]
    fn rejects_wrong_length() {
        assert_eq!(
            PluginId::new("ab"),
            Err(PluginIdError::InvalidLength { len: 2 })
        );
        assert_eq!(
            PluginId::new(&"a".repeat(65)),
            Err(PluginIdError::InvalidLength { len: 65 })
        );
    }

    #[test]
    fn rejects_invalid_characters() {
        assert_eq!(PluginId::new("1abc"), Err(PluginIdError::InvalidStart('1')));
        assert_eq!(PluginId::new("-abc"), Err(PluginIdError::InvalidStart('-')));
        assert_eq!(
            PluginId::new("abC"),
            Err(PluginIdError::InvalidChar {
                position: 2,
                ch: 'C'
            })
        );
        assert_eq!(
            PluginId::new("ab_c"),
            Err(PluginIdError::InvalidChar {
                position: 2,
                ch: '_'
            })
        );
        assert_eq!(
            PluginId::new("abñ"),
            Err(PluginIdError::InvalidChar {
                position: 2,
                ch: 'ñ'
            })
        );
    }

    #[test]
    fn rejects_reserved_id() {
        assert_eq!(PluginId::new("kubo"), Err(PluginIdError::Reserved));
        assert!(PluginId::new("kubo-git").is_ok());
    }

    #[test]
    fn length_is_counted_in_characters_not_bytes() {
        // "ññ" ocupa 4 bytes, pero son 2 caracteres: es demasiado corto.
        assert_eq!(
            PluginId::new("ññ"),
            Err(PluginIdError::InvalidLength { len: 2 })
        );
    }

    #[test]
    fn rejects_uppercase_start() {
        assert_eq!(PluginId::new("Abc"), Err(PluginIdError::InvalidStart('A')));
    }

    #[test]
    fn parse_validates_like_new() {
        let id: PluginId = "git-tools".parse().expect("valid id");
        assert_eq!(id.to_string(), "git-tools");
        assert_eq!("kubo".parse::<PluginId>(), Err(PluginIdError::Reserved));
    }
}
