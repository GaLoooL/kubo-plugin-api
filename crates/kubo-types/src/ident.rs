//! Comprobación carácter a carácter que comparten los identificadores de texto
//! ([`crate::PluginId`] y [`crate::TranslationKey`]).
//!
//! Los dos identificadores tienen la misma forma: un primer carácter de un
//! conjunto y el resto de otro. Solo cambian los conjuntos, así que cada tipo
//! pasa sus propias funciones de comprobación.

/// Motivo por el que un texto no cumple la gramática de un identificador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CharError {
    /// El texto está vacío.
    Empty,
    /// El primer carácter no puede ir al principio.
    InvalidStart(char),
    /// Un carácter posterior no está permitido. `position` cuenta caracteres
    /// desde 0, no bytes.
    InvalidChar { position: usize, ch: char },
}

/// Comprueba que `text` empieza por un carácter que acepta `is_start` y que el
/// resto de caracteres los acepta `is_rest`.
///
/// Las funciones se reciben como `fn(char) -> bool`, un puntero a función: así
/// cada tipo decide qué caracteres admite sin duplicar este recorrido.
pub(crate) fn check_chars(
    text: &str,
    is_start: fn(char) -> bool,
    is_rest: fn(char) -> bool,
) -> Result<(), CharError> {
    let mut chars = text.chars();

    match chars.next() {
        None => return Err(CharError::Empty),
        Some(first) if !is_start(first) => return Err(CharError::InvalidStart(first)),
        Some(_) => {}
    }

    // `enumerate` empieza en 0 para el segundo carácter; se suma 1 para que la
    // posición cuente desde el principio del texto.
    for (index, ch) in chars.enumerate() {
        if !is_rest(ch) {
            return Err(CharError::InvalidChar {
                position: index + 1,
                ch,
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_lower(ch: char) -> bool {
        ch.is_ascii_lowercase()
    }

    #[test]
    fn reports_position_of_first_invalid_char() {
        assert_eq!(
            check_chars("abXc", is_lower, is_lower),
            Err(CharError::InvalidChar {
                position: 2,
                ch: 'X'
            })
        );
    }

    #[test]
    fn rejects_empty_text() {
        assert_eq!(check_chars("", is_lower, is_lower), Err(CharError::Empty));
    }
}
