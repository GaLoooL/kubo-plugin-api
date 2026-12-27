//! Problemas encontrados al leer los Translation_Resources ([`Diagnostic`]).
//!
//! Un diagnóstico no detiene el análisis: la entrada afectada se descarta y el
//! resto del archivo se sigue leyendo (R40.4).

use std::fmt;
use std::path::PathBuf;

/// Lugar de un archivo: ruta y línea (desde 1).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Location {
    /// Archivo.
    pub file: PathBuf,
    /// Línea, contada desde 1.
    pub line: u32,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file.display(), self.line)
    }
}

/// Problema de un Translation_Resource con su posición.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Archivo afectado (o carpeta, si no se pudo leer).
    pub file: PathBuf,
    /// Línea, desde 1. Vale 0 si el problema afecta a todo el archivo.
    pub line: u32,
    /// Columna en caracteres, desde 1. Vale 0 si el problema afecta a todo el
    /// archivo.
    pub column: u32,
    /// Translation_Key afectada, si se puede identificar.
    pub key: Option<String>,
    /// Qué ocurre.
    pub problem: Problem,
}

/// Tipo de problema de un [`Diagnostic`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Entrada con sintaxis Fluent inválida; se descarta (R40.3, R40.4).
    InvalidEntry {
        /// Causa que da el analizador de Fluent.
        cause: String,
    },
    /// La misma Translation_Key aparece más de una vez en un Locale (R40.5).
    /// Se conserva la primera definición.
    DuplicateKey {
        /// Todas las definiciones, empezando por la que se conserva.
        definitions: Vec<Location>,
    },
    /// No se pudo leer el archivo o la carpeta (permisos, UTF-8 inválido…).
    Unreadable {
        /// Error del sistema.
        cause: String,
    },
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file.display())?;
        if self.line > 0 {
            write!(f, ":{}:{}", self.line, self.column)?;
        }
        write!(f, ": ")?;
        match &self.problem {
            Problem::InvalidEntry { cause } => {
                write!(f, "invalid Fluent entry")?;
                if let Some(key) = &self.key {
                    write!(f, " `{key}`")?;
                }
                write!(f, " was ignored: {cause}")
            }
            Problem::DuplicateKey { definitions } => {
                let key = self.key.as_deref().unwrap_or("?");
                write!(
                    f,
                    "translation key `{key}` is defined more than once; the first definition is kept:"
                )?;
                for (index, definition) in definitions.iter().enumerate() {
                    let separator = if index == 0 { " " } else { ", " };
                    write!(f, "{separator}{definition}")?;
                }
                Ok(())
            }
            Problem::Unreadable { cause } => {
                write!(f, "cannot read translation resources: {cause}")
            }
        }
    }
}
