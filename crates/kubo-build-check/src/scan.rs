//! Escáner de usos de la macro `i18n!` en el código fuente ([`scan_sources`]).
//!
//! Lee los archivos `.rs` sin compilarlos: los divide en tokens con
//! `proc-macro2` (el mismo tokenizador que usan `syn` y las macros
//! procedurales) y busca la secuencia `i18n` `!` `( "clave" … )`. Recorrer los
//! tokens, en lugar del árbol de sintaxis de `syn`, encuentra también los usos
//! que están dentro de otras macros, como `vec![i18n!("a")]` o
//! `format!("{}", i18n!("b"))`, porque `syn` no analiza el interior de las
//! macros.
//!
//! Limitaciones (descritas en el diseño): no ve las claves que llegan a
//! `i18n!` a través de otra macro (`$k:literal`); esas las comprueba la propia
//! macro al compilar. Sí ve los usos en código desactivado con `#[cfg]`, así que
//! puede exigir alguna clave de más, nunca de menos.

use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

use proc_macro2::{TokenStream, TokenTree};

use crate::position::to_u32;

/// Uso de `i18n!` con una clave literal en el código fuente.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyUse {
    /// Translation_Key escrita en el literal.
    pub key: String,
    /// Archivo `.rs` del uso.
    pub file: PathBuf,
    /// Línea del literal, desde 1.
    pub line: u32,
}

/// Error que impide escanear el código.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// No se pudo leer un archivo o una carpeta.
    Io {
        /// Ruta afectada.
        path: PathBuf,
        /// Error del sistema.
        cause: String,
    },
    /// Un archivo no se puede dividir en tokens de Rust (por ejemplo, una
    /// cadena sin cerrar). El compilador también lo rechazaría.
    Lex {
        /// Archivo afectado.
        file: PathBuf,
        /// Línea, desde 1.
        line: u32,
        /// Columna en caracteres, desde 1.
        column: u32,
        /// Descripción del problema.
        cause: String,
    },
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, cause } => write!(f, "cannot read {}: {cause}", path.display()),
            Self::Lex {
                file,
                line,
                column,
                cause,
            } => write!(
                f,
                "{}:{line}:{column}: cannot tokenize Rust source: {cause}",
                file.display()
            ),
        }
    }
}

impl std::error::Error for ScanError {}

/// Busca los usos de `i18n!("…")` en los archivos `.rs` que indican `patterns`.
///
/// Cada patrón es una ruta que puede contener comodines en sus componentes:
/// `*` (cualquier texto dentro de un nombre), `?` (un carácter) y `**`
/// (cualquier número de carpetas). Si una ruta resultante es una carpeta, se
/// leen todos los `.rs` que contiene, a cualquier profundidad. Las rutas que no
/// existen se ignoran. Por ejemplo, `crates/*/src` (núcleo) o `src` (plugin).
///
/// Los usos se devuelven ordenados por archivo y línea.
pub fn scan_sources(patterns: &[PathBuf]) -> Result<Vec<KeyUse>, ScanError> {
    let mut files = Vec::new();
    for pattern in patterns {
        for path in expand_pattern(pattern)? {
            collect_rust_files(&path, &mut files)?;
        }
    }
    files.sort();
    files.dedup();

    let mut uses = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).map_err(|error| ScanError::Io {
            path: file.clone(),
            cause: error.to_string(),
        })?;
        uses.extend(scan_text(&text, file)?);
    }
    Ok(uses)
}

/// Busca los usos de `i18n!` en el texto de un archivo.
pub(crate) fn scan_text(text: &str, file: &Path) -> Result<Vec<KeyUse>, ScanError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let stream = TokenStream::from_str(text).map_err(|error| {
        // `span-locations` (activado en el workspace) permite preguntar a un
        // token o error por su línea y columna fuera de una macro procedural.
        let start = error.span().start();
        ScanError::Lex {
            file: file.to_path_buf(),
            line: to_u32(start.line),
            column: to_u32(start.column + 1),
            cause: error.to_string(),
        }
    })?;

    let mut uses = Vec::new();
    scan_tokens(stream, file, &mut uses);
    Ok(uses)
}

/// Recorre los tokens buscando `i18n ! (…)`. Entra en cada grupo (`(…)`,
/// `[…]`, `{…}`), así que encuentra usos a cualquier profundidad.
fn scan_tokens(stream: TokenStream, file: &Path, uses: &mut Vec<KeyUse>) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    for (index, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Group(group) => scan_tokens(group.stream(), file, uses),
            TokenTree::Ident(ident) if ident == "i18n" => {
                if let Some(key_use) = macro_call_key(&tokens[index + 1..], file) {
                    uses.push(key_use);
                }
            }
            _ => {}
        }
    }
}

/// Si `rest` empieza por `! ( "clave" …`, devuelve el uso de esa clave.
fn macro_call_key(rest: &[TokenTree], file: &Path) -> Option<KeyUse> {
    let (Some(TokenTree::Punct(bang)), Some(TokenTree::Group(arguments))) =
        (rest.first(), rest.get(1))
    else {
        return None;
    };
    if bang.as_char() != '!' {
        return None;
    }
    let Some(TokenTree::Literal(literal)) = arguments.stream().into_iter().next() else {
        return None;
    };
    // `syn::Lit` interpreta el literal (comillas, escapes, `r"…"`) igual que
    // el compilador.
    let syn::Lit::Str(text) = syn::Lit::new(literal.clone()) else {
        return None;
    };
    Some(KeyUse {
        key: text.value(),
        file: file.to_path_buf(),
        line: to_u32(literal.span().start().line),
    })
}

/// Rutas que coinciden con `pattern` (ver [`scan_sources`]).
fn expand_pattern(pattern: &Path) -> Result<Vec<PathBuf>, ScanError> {
    let mut candidates = vec![PathBuf::new()];
    for component in pattern.components() {
        let Component::Normal(name) = component else {
            push_to_all(&mut candidates, component.as_os_str());
            continue;
        };
        let name = name.to_string_lossy();
        if name == "**" {
            let mut expanded = Vec::new();
            for candidate in &candidates {
                collect_dirs(candidate, &mut expanded)?;
            }
            candidates = expanded;
        } else if name.contains(['*', '?']) {
            let mut expanded = Vec::new();
            for candidate in &candidates {
                for entry in read_dir_sorted(candidate)? {
                    let entry_name = entry.file_name().unwrap_or_default().to_string_lossy();
                    if wildcard_match(&name, &entry_name) {
                        expanded.push(entry);
                    }
                }
            }
            candidates = expanded;
        } else {
            push_to_all(&mut candidates, component.as_os_str());
        }
    }
    Ok(candidates)
}

fn push_to_all(candidates: &mut [PathBuf], part: &std::ffi::OsStr) {
    for candidate in candidates {
        candidate.push(part);
    }
}

/// Añade `dir` y todas sus subcarpetas (para `**`).
fn collect_dirs(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), ScanError> {
    if !as_dir(dir).is_dir() {
        return Ok(());
    }
    found.push(dir.to_path_buf());
    for entry in read_dir_sorted(dir)? {
        if entry.is_dir() {
            collect_dirs(&entry, found)?;
        }
    }
    Ok(())
}

/// Añade `path` si es un `.rs`, o todos los `.rs` que contiene si es una carpeta.
fn collect_rust_files(path: &Path, files: &mut Vec<PathBuf>) -> Result<(), ScanError> {
    if path.is_file() {
        if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path.to_path_buf());
        }
        return Ok(());
    }
    if path.is_dir() {
        for entry in read_dir_sorted(path)? {
            collect_rust_files(&entry, files)?;
        }
    }
    Ok(())
}

/// Entradas de una carpeta ordenadas por nombre. La ruta vacía es la carpeta
/// actual (pasa con patrones relativos que empiezan por un comodín).
fn read_dir_sorted(dir: &Path) -> Result<Vec<PathBuf>, ScanError> {
    if !as_dir(dir).is_dir() {
        return Ok(Vec::new());
    }
    let io_error = |error: std::io::Error| ScanError::Io {
        path: dir.to_path_buf(),
        cause: error.to_string(),
    };
    let mut entries = Vec::new();
    for entry in fs::read_dir(as_dir(dir)).map_err(io_error)? {
        let entry = entry.map_err(io_error)?;
        entries.push(dir.join(entry.file_name()));
    }
    entries.sort();
    Ok(entries)
}

fn as_dir(path: &Path) -> &Path {
    if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    }
}

/// Compara un nombre con un patrón con `*` (cualquier texto) y `?` (un carácter).
fn wildcard_match(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    matches_from(&pattern, &name)
}

fn matches_from(pattern: &[char], name: &[char]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        // `*` puede consumir 0, 1, 2… caracteres: se prueba cada posibilidad.
        Some(('*', rest)) => (0..=name.len()).any(|skip| matches_from(rest, &name[skip..])),
        Some(('?', rest)) => !name.is_empty() && matches_from(rest, &name[1..]),
        Some((ch, rest)) => name.first() == Some(ch) && matches_from(rest, &name[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(uses: &[KeyUse]) -> Vec<(&str, u32)> {
        uses.iter().map(|u| (u.key.as_str(), u.line)).collect()
    }

    #[test]
    fn finds_uses_with_their_lines() {
        let text = r#"
fn view() {
    let a = i18n!("save");
    let b = kubo_i18n::i18n!("greeting", name = user);
    let list = vec![i18n!(r"inside-vec")];
    println!("{}", i18n!("in-format"));
}
"#;
        let uses = scan_text(text, Path::new("src/lib.rs")).expect("valid source");
        assert_eq!(
            keys(&uses),
            [
                ("save", 3),
                ("greeting", 4),
                ("inside-vec", 5),
                ("in-format", 6)
            ]
        );
        assert!(uses.iter().all(|u| u.file == Path::new("src/lib.rs")));
    }

    #[test]
    fn ignores_comments_strings_and_non_literal_keys() {
        let text = r#"
// i18n!("in-comment")
/// i18n!("in-doc")
const TEXT: &str = "i18n!(\"in-string\")";
macro_rules! i18n { ($($t:tt)*) => { $crate::__private::i18n_impl!($crate; $($t)*) } }
fn f() { let _ = i18n!(KEY); let _ = i18n!(concat!("a", "b")); }
"#;
        let uses = scan_text(text, Path::new("a.rs")).expect("valid source");
        assert!(uses.is_empty(), "{uses:?}");
    }

    #[test]
    fn reports_untokenizable_files() {
        let error = scan_text("fn f() {\n let s = \"open;\n", Path::new("bad.rs"))
            .expect_err("unterminated string");
        assert!(matches!(error, ScanError::Lex { .. }), "{error}");
    }

    #[test]
    fn expands_wildcards_and_scans_folders() {
        let temp = tempfile::tempdir().expect("temp dir");
        let root = temp.path();
        let write = |relative: &str, text: &str| {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("crates/b/src/lib.rs", "fn f() { i18n!(\"b-key\"); }");
        write("crates/a/src/deep/mod.rs", "fn f() {\n i18n!(\"a-key\"); }");
        write("crates/a/src/notes.md", "i18n!(\"not-rust\")");
        write("crates/c/build.rs", "fn f() { i18n!(\"outside-src\"); }");

        let uses = scan_sources(&[root.join("crates/*/src")]).expect("scan");
        assert_eq!(keys(&uses), [("a-key", 2), ("b-key", 1)]);
        assert_eq!(uses[0].file, root.join("crates/a/src/deep/mod.rs"));

        let uses = scan_sources(&[root.join("crates/**/*.rs")]).expect("scan");
        let found: Vec<_> = uses.iter().map(|u| u.key.as_str()).collect();
        assert_eq!(found, ["a-key", "b-key", "outside-src"]);

        let none = scan_sources(&[root.join("missing")]).expect("scan");
        assert!(none.is_empty());
    }

    #[test]
    fn wildcards() {
        assert!(wildcard_match("*", "anything"));
        assert!(wildcard_match("kubo-*", "kubo-ui"));
        assert!(!wildcard_match("kubo-*", "other"));
        assert!(wildcard_match("?.rs", "a.rs"));
        assert!(!wildcard_match("?.rs", "ab.rs"));
    }
}
