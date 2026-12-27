//! Posiciones dentro de los archivos que se analizan.
//!
//! La conversión de un desplazamiento en bytes a línea y columna es
//! `kubo_types::TextPosition::from_offset`, la misma que usa Kubo_Core. Aquí
//! solo queda lo propio de este crate: la posición de una porción del AST de
//! `fluent-syntax` y la conversión de los contadores de `proc-macro2`.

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

/// Convierte un contador a `u32` saturando: ningún archivo de código real
/// tiene más de 4 000 millones de líneas.
pub(crate) fn to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_of_a_slice() {
        let source = "first\nsecond";
        let second = &source[6..];
        assert_eq!(offset_in(source, second), 6);
    }
}
