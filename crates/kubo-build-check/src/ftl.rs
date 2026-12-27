//! Análisis de un Translation_Resource (`.ftl`) con `fluent-syntax`.
//!
//! Es el único módulo que conoce `fluent-syntax`: el resto del crate trabaja
//! con [`ParsedResource`], así que cambiar de analizador solo toca este archivo.

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Message, Pattern, PatternElement};
use fluent_syntax::parser::{self, ErrorKind, ParserError};
use fluent_syntax::serializer;
use kubo_types::TextPosition;

use crate::position::offset_in;

/// Resultado de analizar un `.ftl`: mensajes válidos y errores de sintaxis.
#[derive(Debug)]
pub(crate) struct ParsedResource {
    /// Mensajes válidos, en el orden del archivo (puede haber claves repetidas).
    pub(crate) messages: Vec<ParsedMessage>,
    /// Una entrada por cada entrada inválida (`Junk`) del archivo.
    pub(crate) errors: Vec<SyntaxError>,
}

/// Mensaje válido de un `.ftl`.
#[derive(Debug)]
pub(crate) struct ParsedMessage {
    pub(crate) key: String,
    /// Línea del identificador del mensaje, desde 1.
    pub(crate) line: u32,
    /// `true` si tiene valor y el valor no es solo texto vacío.
    pub(crate) non_empty: bool,
    /// El mensaje en forma normalizada (sin comentario y con la sangría que
    /// usa `fluent-syntax`), para comparar mensajes sin depender de su posición.
    pub(crate) text: String,
}

/// Entrada inválida de un `.ftl`.
#[derive(Debug)]
pub(crate) struct SyntaxError {
    pub(crate) line: u32,
    pub(crate) column: u32,
    pub(crate) key: Option<String>,
    pub(crate) cause: String,
}

/// Analiza el texto de un `.ftl`.
///
/// `fluent_syntax::parser::parse` no se detiene en el primer error: guarda
/// cada entrada inválida como `Entry::Junk` y sigue con la siguiente (R40.4).
/// Por eso el resultado tiene a la vez los mensajes válidos y los errores.
pub(crate) fn parse_resource(source: &str) -> ParsedResource {
    let (resource, errors) = match parser::parse(source) {
        Ok(resource) => (resource, Vec::new()),
        Err((resource, errors)) => (resource, errors),
    };

    let mut messages = Vec::new();
    for entry in &resource.body {
        if let Entry::Message(message) = entry {
            messages.push(parsed_message(source, message));
        }
    }

    let errors = errors
        .iter()
        .map(|error| syntax_error(source, error))
        .collect();

    ParsedResource { messages, errors }
}

/// Convierte un mensaje del AST en un [`ParsedMessage`].
///
/// El tiempo de vida `'s` indica que el mensaje contiene porciones de `source`.
fn parsed_message<'s>(source: &'s str, message: &Message<&'s str>) -> ParsedMessage {
    let name = message.id.name;
    let line = TextPosition::from_offset(source, offset_in(source, name)).line;
    let non_empty = match &message.value {
        Some(pattern) => !is_empty_pattern(pattern),
        None => false,
    };
    ParsedMessage {
        key: name.to_owned(),
        line,
        non_empty,
        text: normalized_text(message),
    }
}

/// `true` si el patrón solo contiene texto en blanco o literales `{ "" }`.
fn is_empty_pattern(pattern: &Pattern<&str>) -> bool {
    pattern.elements.iter().all(|element| match element {
        PatternElement::TextElement { value } => value.trim().is_empty(),
        PatternElement::Placeable {
            expression: Expression::Inline(InlineExpression::StringLiteral { value }),
        } => value.is_empty(),
        PatternElement::Placeable { .. } => false,
    })
}

/// Escribe el mensaje solo, sin su comentario, con el serializador de Fluent.
fn normalized_text(message: &Message<&str>) -> String {
    let mut alone = message.clone();
    alone.comment = None;
    let resource = fluent_syntax::ast::Resource {
        body: vec![Entry::Message(alone)],
    };
    serializer::serialize(&resource).trim_end().to_owned()
}

/// Convierte un error del analizador en un [`SyntaxError`].
///
/// `error.slice` es la entrada inválida completa (desde el final de la entrada
/// válida anterior hasta el comienzo de la siguiente). La posición se ajusta
/// para que quede dentro del texto no blanco de esa entrada: así la línea del
/// diagnóstico es siempre una línea de la entrada inválida, nunca una línea en
/// blanco posterior.
fn syntax_error(source: &str, error: &ParserError) -> SyntaxError {
    let entry = match &error.slice {
        Some(slice) => slice.clone(),
        None => error.pos.clone(),
    };
    let entry_text = source.get(entry.clone()).unwrap_or("");
    let last_visible = entry.start + entry_text.trim_end().len().saturating_sub(1);
    let offset = error
        .pos
        .start
        .clamp(entry.start, last_visible.max(entry.start));
    let position = TextPosition::from_offset(source, offset);

    SyntaxError {
        line: position.line,
        column: position.column,
        key: error_key(error, entry_text),
        cause: error.kind.to_string(),
    }
}

/// Translation_Key de la entrada inválida, si se puede identificar.
///
/// Algunos errores la incluyen; si no, se toma el identificador con el que
/// empieza la entrada cuando le sigue un `=` (por ejemplo `clave = { $n ->`).
fn error_key(error: &ParserError, entry_text: &str) -> Option<String> {
    if let ErrorKind::ExpectedMessageField { entry_id } = &error.kind {
        return Some(entry_id.clone());
    }
    let identifier = leading_identifier(entry_text)?;
    let rest = entry_text[identifier.len()..].trim_start_matches([' ', '\t']);
    if rest.starts_with('=') {
        Some(identifier.to_owned())
    } else {
        None
    }
}

/// Identificador de mensaje de Fluent (`[A-Za-z][A-Za-z0-9_-]*`) al comienzo de
/// `text`.
fn leading_identifier(text: &str) -> Option<&str> {
    let mut chars = text.char_indices();
    match chars.next() {
        Some((_, first)) if first.is_ascii_alphabetic() => {}
        _ => return None,
    }
    let mut end = text.len();
    for (index, ch) in chars {
        if !(ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
            end = index;
            break;
        }
    }
    Some(&text[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_messages_have_lines_and_normalized_text() {
        let source = "# comment\nhello = Hello\n\nbye =\n    Bye\n    for now\n";
        let parsed = parse_resource(source);
        assert!(parsed.errors.is_empty());
        let keys: Vec<_> = parsed.messages.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, ["hello", "bye"]);
        assert_eq!(parsed.messages[0].line, 2);
        assert_eq!(parsed.messages[1].line, 4);
        assert_eq!(parsed.messages[0].text, "hello = Hello");
        assert!(parsed.messages.iter().all(|m| m.non_empty));
    }

    #[test]
    fn messages_without_value_are_empty() {
        let source = "only-attr =\n    .title = Title\nblank = { \"\" }\n";
        let parsed = parse_resource(source);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        assert!(parsed.messages.iter().all(|m| !m.non_empty));
    }

    #[test]
    fn select_without_default_variant_is_an_error_with_key() {
        let source = "ok = Fine\nemails = { $count ->\n    [one] One email\n    [other] Many\n}\nafter = Later\n";
        let parsed = parse_resource(source);
        let keys: Vec<_> = parsed.messages.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, ["ok", "after"]);
        assert_eq!(parsed.errors.len(), 1);
        let error = &parsed.errors[0];
        assert_eq!(error.key.as_deref(), Some("emails"));
        assert!(error.cause.contains("default variant"), "{}", error.cause);
        assert!((2..=5).contains(&error.line), "line {}", error.line);
    }

    #[test]
    fn error_position_stays_inside_the_entry() {
        let source = "a = A\nbroken\n\n\nb = B\n";
        let parsed = parse_resource(source);
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.errors[0].line, 2);
        assert_eq!(parsed.errors[0].key, None);
    }
}
