//! Conversión de desplazamientos en bytes a línea y columna.
//!
//! `fluent-syntax` y el lector de archivos trabajan con desplazamientos en
//! bytes; los diagnósticos se muestran con línea y columna, como los
//! compiladores.

/// Línea y columna (ambas desde 1) del byte `offset` de `source`.
///
/// La columna cuenta caracteres, no bytes, para que una letra con tilde
/// cuente como una sola columna. Un `offset` fuera del texto se trata como el
/// final del texto.
pub(crate) fn line_column(source: &str, offset: usize) -> (u32, u32) {
    let offset = floor_char_boundary(source, offset);
    let before = &source[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = match before.rfind('\n') {
        Some(newline) => newline + 1,
        None => 0,
    };
    let column = before[line_start..].chars().count() + 1;
    (to_u32(line), to_u32(column))
}

/// Desplazamiento en bytes de `part` dentro de `source`.
///
/// El AST de `fluent-syntax` guarda porciones (`&str`) del texto original, no
/// posiciones. Como una porción apunta a la misma memoria que el texto, su
/// posición es la diferencia entre las dos direcciones de memoria.
///
/// # Panics
///
/// Si `part` no es una porción de `source`.
pub(crate) fn offset_in(source: &str, part: &str) -> usize {
    let start = source.as_ptr() as usize;
    let part_start = part.as_ptr() as usize;
    assert!(
        part_start >= start && part_start + part.len() <= start + source.len(),
        "the slice does not belong to the source text"
    );
    part_start - start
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

/// Convierte un contador a `u32` saturando: ningún archivo de traducción real
/// tiene más de 4 000 millones de líneas.
pub(crate) fn to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_and_columns_from_one() {
        let source = "a = 1\nbb = 2\n";
        assert_eq!(line_column(source, 0), (1, 1));
        assert_eq!(line_column(source, 6), (2, 1));
        assert_eq!(line_column(source, 9), (2, 4));
    }

    #[test]
    fn columns_count_characters() {
        let source = "año = 1";
        // "año " ocupa 5 bytes pero 4 caracteres.
        assert_eq!(line_column(source, 5), (1, 5));
    }

    #[test]
    fn offset_of_a_slice() {
        let source = "first\nsecond";
        let second = &source[6..];
        assert_eq!(offset_in(source, second), 6);
    }
}
