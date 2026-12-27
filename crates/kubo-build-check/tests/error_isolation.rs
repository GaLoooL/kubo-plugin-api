//! Prueba de propiedad del aislamiento de errores en los Translation_Resources
//! (Property 26 del diseño; R38.5, R40.4, R40.7).
//!
//! Genera un Translation_Resource válido R y una entrada mal formada E, inserta
//! E entre dos entradas de R y comprueba que [`load_locales`] da el mismo
//! Message_Catalog que con R solo, más un diagnóstico dentro de las líneas de E.

use std::fs;
use std::path::Path;

use kubo_build_check::{LocaleResources, load_locales};
use proptest::prelude::*;

/// Una entrada de R, escrita como un bloque de líneas completas.
#[derive(Debug, Clone)]
enum ValidEntry {
    /// Mensaje con su clave, opcionalmente precedido de un comentario.
    Message {
        key: String,
        comment: Option<String>,
        lines: Vec<String>,
    },
    /// Term (`-nombre = …`): no es una Translation_Key.
    Term { name: String, text: String },
    /// Comentario de grupo (`## …`).
    GroupComment(String),
}

impl ValidEntry {
    fn lines(&self) -> Vec<String> {
        match self {
            Self::Message {
                key,
                comment,
                lines,
            } => {
                let mut all = Vec::new();
                if let Some(comment) = comment {
                    all.push(format!("# {comment}"));
                }
                // La primera línea del cuerpo va detrás de `clave =`.
                all.push(format!("{key} ={}", lines[0]));
                all.extend(lines[1..].iter().cloned());
                all
            }
            Self::Term { name, text } => vec![format!("-{name} = {text}")],
            Self::GroupComment(text) => vec![format!("## {text}")],
        }
    }
}

/// Texto literal de Fluent sin caracteres especiales (`{`, `}`) que empieza
/// por una letra o un dígito.
fn text() -> impl Strategy<Value = String> {
    "[A-Za-z0-9][A-Za-z0-9 ,!?áéñ]{0,15}"
}

fn identifier() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9-]{0,8}"
}

/// Cuerpo de un mensaje válido: la primera línea (que va tras `clave =`) y
/// las siguientes, ya sangradas.
fn message_body() -> impl Strategy<Value = Vec<String>> {
    prop_oneof![
        // Texto simple.
        text().prop_map(|t| vec![format!(" {t}")]),
        // Texto con un marcador.
        (text(), identifier(), text())
            .prop_map(|(a, var, b)| vec![format!(" {a} {{ ${var} }} {b}")]),
        // Texto de varias líneas.
        (text(), text()).prop_map(|(a, b)| vec![
            String::new(),
            format!("    {a}"),
            format!("    {b}")
        ]),
        // Selector de plural con variante por defecto.
        (identifier(), text(), text()).prop_map(|(var, one, other)| vec![
            format!(" {{ ${var} ->"),
            format!("    [one] {one}"),
            format!("   *[other] {other}"),
            "}".to_owned(),
        ]),
        // Valor con un atributo.
        (text(), identifier(), text()).prop_map(|(value, attr, title)| vec![
            format!(" {value}"),
            format!("    .{attr} = {title}")
        ]),
    ]
}

fn valid_entry() -> impl Strategy<Value = ValidEntry> {
    prop_oneof![
        4 => (identifier(), proptest::option::of(text()), message_body())
            .prop_map(|(key, comment, lines)| ValidEntry::Message { key, comment, lines }),
        1 => (identifier(), text()).prop_map(|(name, text)| ValidEntry::Term { name, text }),
        1 => text().prop_map(ValidEntry::GroupComment),
    ]
}

/// R: entre 2 y 7 entradas con claves de mensaje distintas.
fn valid_resource() -> impl Strategy<Value = Vec<ValidEntry>> {
    proptest::collection::vec(valid_entry(), 2..8).prop_map(|entries| {
        let mut seen = std::collections::BTreeSet::new();
        entries
            .into_iter()
            .filter(|entry| match entry {
                ValidEntry::Message { key, .. } => seen.insert(key.clone()),
                _ => true,
            })
            .collect::<Vec<_>>()
    })
}

/// E: primera línea en la columna 0 con un error de sintaxis y, detrás, líneas
/// sangradas que no pueden empezar una entrada.
fn malformed_block() -> impl Strategy<Value = Vec<String>> {
    let first = prop_oneof![
        // Identificador sin `=`.
        (identifier(), "[a-z][a-z ]{0,10}").prop_map(|(id, word)| vec![format!("{id} {word}")]),
        // Llave de cierre sin abrir.
        (identifier(), text()).prop_map(|(id, t)| vec![format!("{id} = {t} }}")]),
        // Marcador sin nombre de variable.
        identifier().prop_map(|id| vec![format!("{id} = {{ $ }}")]),
        // Term sin `=`.
        (identifier(), "[a-z][a-z ]{0,10}").prop_map(|(id, word)| vec![format!("-{id} {word}")]),
        // Línea que no puede empezar ningún identificador.
        ("[@%!?*=1~;\\[]", "[a-z =\\]]{0,12}")
            .prop_map(|(start, rest)| vec![format!("{start}{rest}")]),
        // Selector sin variante por defecto (R40.3).
        (identifier(), identifier()).prop_map(|(id, var)| vec![
            format!("{id} = {{ ${var} ->"),
            "    [one] One".to_owned(),
            "    [other] Many".to_owned(),
            "}".to_owned(),
        ]),
    ];
    let continuation = proptest::collection::vec("    [a-zA-Z0-9 =.{}*$-]{0,12}", 0..3);
    (first, continuation).prop_map(|(mut lines, more)| {
        lines.extend(more);
        lines
    })
}

/// Escribe las entradas como texto, con `separators[i]` líneas en blanco
/// detrás de la entrada `i`.
fn render(blocks: &[Vec<String>], separators: &[usize]) -> String {
    let mut text = String::new();
    for (index, block) in blocks.iter().enumerate() {
        for line in block {
            text.push_str(line);
            text.push('\n');
        }
        let blank_lines = separators[index % separators.len()];
        for _ in 0..blank_lines {
            text.push('\n');
        }
    }
    text
}

/// Analiza `text` como el único archivo del Locale `en` de una carpeta temporal.
fn catalog(text: &str) -> LocaleResources {
    let temp = tempfile::tempdir().expect("temp dir");
    let file = temp.path().join("en").join("main.ftl");
    fs::create_dir_all(file.parent().expect("parent")).expect("create dir");
    fs::write(&file, text).expect("write file");
    let mut set = load_locales(temp.path(), &[]);
    let mut resources = set.locales.remove(0);
    // Las rutas apuntan a la carpeta temporal; para comparar dos catálogos
    // basta con el nombre del archivo.
    for message in resources.messages.values_mut() {
        message.file = Path::new("main.ftl").to_path_buf();
    }
    resources
}

proptest! {
    // `proptest!` es una macro que convierte cada función en una prueba que se
    // ejecuta con muchas entradas generadas; si una falla, busca y muestra la
    // entrada más pequeña que la hace fallar.
    #![proptest_config(ProptestConfig::with_cases(256))]

    // Feature: kubo-core, Property 26: Aislamiento de errores en Translation_Resources
    #[test]
    fn malformed_entry_only_invalidates_itself(
        entries in valid_resource(),
        malformed in malformed_block(),
        position in any::<proptest::sample::Index>(),
        separators in proptest::collection::vec(1usize..3, 1..4),
    ) {
        // Al quitar claves repetidas puede quedar menos de 2 entradas.
        prop_assume!(entries.len() >= 2);

        let blocks: Vec<Vec<String>> = entries.iter().map(ValidEntry::lines).collect();
        let alone = catalog(&render(&blocks, &separators));
        prop_assert!(alone.diagnostics.is_empty(), "R must be valid: {:?}", alone.diagnostics);

        // E va entre dos entradas de R: delante de la entrada `insert_at`.
        let insert_at = 1 + position.index(blocks.len() - 1);
        let mut with_error = blocks.clone();
        with_error.insert(insert_at, malformed.clone());
        let text = render(&with_error, &separators);

        // Líneas (desde 1) que ocupa E en el texto.
        let mut first_line = 1;
        for (index, block) in with_error[..insert_at].iter().enumerate() {
            first_line += block.len() + separators[index % separators.len()];
        }
        let last_line = first_line + malformed.len() - 1;

        let parsed = catalog(&text);

        let keys_alone: Vec<_> = alone.messages.keys().collect();
        let keys_parsed: Vec<_> = parsed.messages.keys().collect();
        prop_assert_eq!(keys_alone, keys_parsed, "text:\n{}", text);
        for (key, message) in &alone.messages {
            prop_assert_eq!(&message.text, &parsed.messages[key].text, "text:\n{}", text);
            prop_assert_eq!(message.non_empty, parsed.messages[key].non_empty);
        }

        let inside_block = parsed.diagnostics.iter().any(|diagnostic| {
            let line = diagnostic.line as usize;
            first_line <= line && line <= last_line
        });
        prop_assert!(
            inside_block,
            "no diagnostic in lines {}..={}: {:?}\ntext:\n{}",
            first_line, last_line, parsed.diagnostics, text
        );
    }
}
