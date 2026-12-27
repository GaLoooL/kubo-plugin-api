//! Posición de un carácter dentro de un texto ([`TextPosition`]): línea y
//! columna, contadas desde 1.
//!
//! Los analizadores (TOML, Fluent) dan los errores como desplazamientos en
//! bytes; los mensajes los muestran con línea y columna, como los
//! compiladores. La conversión está aquí para que todos los crates que leen
//! archivos de texto (Themes, configuración, Translation_Resources,
//! Plugin_Manifest) cuenten igual.

use std::fmt;

/// Línea y columna de un texto, ambas desde 1. La columna cuenta caracteres,
/// no bytes, para que una letra con tilde cuente como una sola columna.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextPosition {
    /// Línea.
    pub line: u32,
    /// Columna, en caracteres.
    pub column: u32,
}

impl TextPosition {
    /// Calcula la posición del byte `offset` de `source`.
    ///
    /// Si `offset` cae dentro de un carácter de varios bytes, se usa el
    /// comienzo de ese carácter; si cae fuera del texto, el final del texto.
    pub fn from_offset(source: &str, offset: usize) -> TextPosition {
        let offset = floor_char_boundary(source, offset);
        let before = &source[..offset];
        let line = before.matches('\n').count() + 1;
        let line_start = match before.rfind('\n') {
            Some(newline) => newline + 1,
            None => 0,
        };
        let column = before[line_start..].chars().count() + 1;
        TextPosition {
            line: saturating_u32(line),
            column: saturating_u32(column),
        }
    }
}

/// Se muestra como `línea:columna`.
impl fmt::Display for TextPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.column)
    }
}

/// Ajusta `offset` hacia atrás hasta el comienzo de un carácter UTF-8, para no
/// cortar un carácter de varios bytes por la mitad.
fn floor_char_boundary(source: &str, offset: usize) -> usize {
    let mut offset = offset.min(source.len());
    while !source.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Convierte un contador a `u32` saturando: ningún archivo de texto real
/// tiene más de 4 000 millones de líneas, pero no debe provocar un pánico.
fn saturating_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(line: u32, column: u32) -> TextPosition {
        TextPosition { line, column }
    }

    #[test]
    fn counts_lines_and_columns_from_one() {
        let source = "a = 1\nbb = 2\n";
        assert_eq!(TextPosition::from_offset(source, 0), at(1, 1));
        assert_eq!(TextPosition::from_offset(source, 6), at(2, 1));
        assert_eq!(TextPosition::from_offset(source, 9), at(2, 4));
    }

    #[test]
    fn columns_count_characters() {
        // "año " ocupa 5 bytes pero 4 caracteres.
        assert_eq!(TextPosition::from_offset("año = 1", 5), at(1, 5));
        // El byte 2 está dentro de la "ñ": cuenta como su comienzo.
        assert_eq!(TextPosition::from_offset("año = 1", 2), at(1, 2));
    }

    #[test]
    fn offsets_past_the_end_are_the_end() {
        assert_eq!(TextPosition::from_offset("a\nb\n", 100), at(3, 1));
        assert_eq!(TextPosition::from_offset("", 0), at(1, 1));
    }

    #[test]
    fn display_is_line_colon_column() {
        assert_eq!(at(3, 14).to_string(), "3:14");
    }
}
