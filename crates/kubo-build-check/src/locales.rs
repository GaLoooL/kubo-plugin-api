//! Lectura de una carpeta de Translation_Resources: una subcarpeta por Locale
//! con archivos `.ftl` (`locales/en/*.ftl`, `locales/es-ES/*.ftl`, R40.8).
//!
//! El resultado ([`LocaleSet`]) es, por cada Locale, su Message_Catalog: los
//! mensajes válidos con su archivo y línea, más los diagnósticos de las
//! entradas inválidas y de las claves repetidas.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostic::{Diagnostic, Location, Problem};
use crate::ftl::parse_resource;

/// Translation_Resources de todos los Locales de una carpeta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocaleSet {
    /// Carpeta analizada (la que contiene una subcarpeta por Locale).
    pub dir: PathBuf,
    /// Locales encontrados, ordenados por nombre de carpeta.
    pub locales: Vec<LocaleResources>,
    /// Problemas al leer la propia carpeta (no los de cada Locale).
    pub diagnostics: Vec<Diagnostic>,
}

impl LocaleSet {
    /// Recursos del Locale `locale` (nombre exacto de la carpeta), si existen.
    pub fn locale(&self, locale: &str) -> Option<&LocaleResources> {
        self.locales
            .iter()
            .find(|resources| resources.locale == locale)
    }

    /// `true` si hay al menos un archivo `.ftl` en algún Locale.
    pub fn has_resources(&self) -> bool {
        self.locales
            .iter()
            .any(|resources| !resources.files.is_empty())
    }

    /// Todos los diagnósticos: los de la carpeta y los de cada Locale.
    pub fn all_diagnostics(&self) -> Vec<&Diagnostic> {
        let mut all: Vec<&Diagnostic> = self.diagnostics.iter().collect();
        for resources in &self.locales {
            all.extend(resources.diagnostics.iter());
        }
        all
    }
}

/// Message_Catalog de un Locale: lo que se leyó de `<carpeta>/<Locale>/*.ftl`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocaleResources {
    /// Nombre de la carpeta, que es el identificador del Locale (`en`, `es-ES`).
    pub locale: String,
    /// Carpeta del Locale.
    pub dir: PathBuf,
    /// Archivos `.ftl` leídos, en orden lexicográfico de nombre.
    pub files: Vec<PathBuf>,
    /// Mensajes válidos por Translation_Key. Si una clave se repite, se
    /// conserva la primera definición del primer archivo (R40.5).
    pub messages: BTreeMap<String, MessageEntry>,
    /// Entradas inválidas, claves repetidas y archivos ilegibles.
    pub diagnostics: Vec<Diagnostic>,
}

impl LocaleResources {
    /// `true` si `key` tiene un mensaje válido y no vacío en este Locale.
    pub fn has_non_empty(&self, key: &str) -> bool {
        match self.messages.get(key) {
            Some(message) => message.non_empty,
            None => false,
        }
    }
}

/// Mensaje válido de un Message_Catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageEntry {
    /// Archivo `.ftl` que lo define.
    pub file: PathBuf,
    /// Línea del identificador del mensaje, desde 1.
    pub line: u32,
    /// `true` si tiene valor y el valor no es solo texto vacío.
    pub non_empty: bool,
    /// El mensaje en sintaxis Fluent normalizada, sin comentario (no depende
    /// de su posición ni de la sangría original).
    pub text: String,
}

/// Lee todos los Locales de `dir` (una subcarpeta por Locale).
///
/// Se omiten las carpetas ocultas (las que empiezan por `.`) y cualquier ruta
/// que empiece por una de `exclude`, que sirve para dejar fuera las carpetas
/// de Language_Packs de un Plugin_Crate. Si `dir` no existe, el resultado está
/// vacío y sin diagnósticos: el crate no tiene recursos propios.
pub fn load_locales(dir: &Path, exclude: &[PathBuf]) -> LocaleSet {
    let mut set = LocaleSet {
        dir: dir.to_path_buf(),
        ..LocaleSet::default()
    };
    if !dir.exists() {
        return set;
    }

    let subdirs = match sorted_entries(dir) {
        Ok(entries) => entries,
        Err(cause) => {
            set.diagnostics.push(unreadable(dir, cause));
            return set;
        }
    };

    for path in subdirs {
        if !path.is_dir() || is_hidden(&path) || is_excluded(&path, exclude) {
            continue;
        }
        let Some(locale) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let locale = locale.to_owned();
        set.locales.push(load_locale_dir(&locale, &path, exclude));
    }
    set
}

/// Lee solo el Locale `locale` de `dir` (`<dir>/<locale>/*.ftl`).
///
/// Devuelve `None` si la carpeta del Locale no existe. La macro `i18n!` lo usa
/// para leer solo `en`.
pub fn load_locale(dir: &Path, locale: &str) -> Option<LocaleResources> {
    let path = dir.join(locale);
    if path.is_dir() {
        Some(load_locale_dir(locale, &path, &[]))
    } else {
        None
    }
}

/// Analiza los `.ftl` de la carpeta de un Locale, en orden lexicográfico.
fn load_locale_dir(locale: &str, dir: &Path, exclude: &[PathBuf]) -> LocaleResources {
    let mut resources = LocaleResources {
        locale: locale.to_owned(),
        dir: dir.to_path_buf(),
        ..LocaleResources::default()
    };

    let entries = match sorted_entries(dir) {
        Ok(entries) => entries,
        Err(cause) => {
            resources.diagnostics.push(unreadable(dir, cause));
            return resources;
        }
    };

    // Todas las definiciones de cada clave, para informar de las repetidas.
    let mut definitions: BTreeMap<String, Vec<Location>> = BTreeMap::new();

    for file in entries {
        let is_ftl = file.extension().is_some_and(|extension| extension == "ftl");
        if !is_ftl || !file.is_file() || is_excluded(&file, exclude) {
            continue;
        }
        resources.files.push(file.clone());

        let source = match fs::read_to_string(&file) {
            Ok(source) => source,
            Err(error) => {
                resources
                    .diagnostics
                    .push(unreadable(&file, error.to_string()));
                continue;
            }
        };
        add_file(&mut resources, &mut definitions, &file, &source);
    }

    for (key, locations) in definitions {
        if locations.len() > 1 {
            let repeated = &locations[1];
            resources.diagnostics.push(Diagnostic {
                file: repeated.file.clone(),
                line: repeated.line,
                column: 1,
                key: Some(key),
                problem: Problem::DuplicateKey {
                    definitions: locations,
                },
            });
        }
    }
    resources
}

/// Añade al catálogo los mensajes y diagnósticos de un archivo.
fn add_file(
    resources: &mut LocaleResources,
    definitions: &mut BTreeMap<String, Vec<Location>>,
    file: &Path,
    source: &str,
) {
    // Un editor puede guardar el UTF-8 con una marca de orden de bytes (BOM)
    // al principio; Fluent no la espera.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let parsed = parse_resource(source);

    for error in parsed.errors {
        resources.diagnostics.push(Diagnostic {
            file: file.to_path_buf(),
            line: error.line,
            column: error.column,
            key: error.key,
            problem: Problem::InvalidEntry { cause: error.cause },
        });
    }

    for message in parsed.messages {
        definitions
            .entry(message.key.clone())
            .or_default()
            .push(Location {
                file: file.to_path_buf(),
                line: message.line,
            });
        // `entry(..).or_insert(..)` solo inserta si la clave no estaba: así se
        // conserva la primera definición.
        resources
            .messages
            .entry(message.key)
            .or_insert(MessageEntry {
                file: file.to_path_buf(),
                line: message.line,
                non_empty: message.non_empty,
                text: message.text,
            });
    }
}

/// Entradas de una carpeta ordenadas por nombre.
fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let reader = fs::read_dir(dir).map_err(|error| error.to_string())?;
    let mut paths = Vec::new();
    for entry in reader {
        let entry = entry.map_err(|error| error.to_string())?;
        paths.push(entry.path());
    }
    paths.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    Ok(paths)
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.'))
}

fn is_excluded(path: &Path, exclude: &[PathBuf]) -> bool {
    exclude.iter().any(|excluded| path.starts_with(excluded))
}

fn unreadable(path: &Path, cause: String) -> Diagnostic {
    Diagnostic {
        file: path.to_path_buf(),
        line: 0,
        column: 0,
        key: None,
        problem: Problem::Unreadable { cause },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, relative: &str, text: &str) {
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().expect("file has a parent")).expect("create dir");
        fs::write(path, text).expect("write file");
    }

    #[test]
    fn reads_one_catalog_per_locale_in_order() {
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path();
        write(dir, "es-ES/b.ftl", "hello = Hola\n");
        write(dir, "en/b.ftl", "bye = Bye\n");
        write(dir, "en/a.ftl", "hello = Hello\n");
        write(dir, "en/notes.txt", "not a resource");
        write(dir, ".hidden/a.ftl", "x = X\n");

        let set = load_locales(dir, &[]);
        let names: Vec<_> = set.locales.iter().map(|l| l.locale.as_str()).collect();
        assert_eq!(names, ["en", "es-ES"]);

        let en = set.locale("en").expect("en");
        let files: Vec<_> = en.files.iter().map(|f| f.file_name().unwrap()).collect();
        assert_eq!(files, ["a.ftl", "b.ftl"]);
        assert_eq!(en.messages["hello"].file, dir.join("en").join("a.ftl"));
        assert!(en.has_non_empty("bye"));
        assert!(set.all_diagnostics().is_empty());
    }

    #[test]
    fn junk_entries_report_file_line_column_and_key() {
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path();
        let text =
            "first = First\nbroken = { $n ->\n    [one] One\n    [other] Many\n}\nlast = Last\n";
        write(dir, "en/main.ftl", text);

        let set = load_locales(dir, &[]);
        let en = set.locale("en").expect("en");
        let keys: Vec<_> = en.messages.keys().map(String::as_str).collect();
        assert_eq!(keys, ["first", "last"]);

        assert_eq!(en.diagnostics.len(), 1);
        let diagnostic = &en.diagnostics[0];
        assert_eq!(diagnostic.file, dir.join("en").join("main.ftl"));
        assert!((2..=5).contains(&diagnostic.line));
        assert!(diagnostic.column >= 1);
        assert_eq!(diagnostic.key.as_deref(), Some("broken"));
        assert!(matches!(diagnostic.problem, Problem::InvalidEntry { .. }));
        let shown = diagnostic.to_string();
        assert!(shown.contains("main.ftl:"), "{shown}");
        assert!(shown.contains("`broken`"), "{shown}");
    }

    #[test]
    fn junk_without_key_points_at_its_line() {
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path();
        // `bad line` no tiene `=`: el error está en la columna de `line`. La
        // línea sangrada siguiente forma parte de la misma entrada inválida.
        write(dir, "en/main.ftl", "a = A\n\nbad line\n  more\nb = B\n");

        let set = load_locales(dir, &[]);
        let en = set.locale("en").expect("en");
        assert_eq!(en.messages.len(), 2);
        assert_eq!(en.diagnostics.len(), 1);
        assert_eq!(en.diagnostics[0].line, 3);
        assert_eq!(en.diagnostics[0].column, 5);
        assert_eq!(en.diagnostics[0].key, None);
    }

    #[test]
    fn duplicates_keep_the_first_definition_and_list_every_location() {
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path();
        write(dir, "en/b.ftl", "\nsave = Save from b\n");
        write(dir, "en/a.ftl", "save = Save from a\nsave = Again in a\n");

        let set = load_locales(dir, &[]);
        let en = set.locale("en").expect("en");
        let a = dir.join("en").join("a.ftl");
        let b = dir.join("en").join("b.ftl");
        assert_eq!(en.messages["save"].file, a);
        assert_eq!(en.messages["save"].text, "save = Save from a");

        assert_eq!(en.diagnostics.len(), 1);
        let diagnostic = &en.diagnostics[0];
        assert_eq!(diagnostic.key.as_deref(), Some("save"));
        let expected = vec![
            Location {
                file: a.clone(),
                line: 1,
            },
            Location { file: a, line: 2 },
            Location { file: b, line: 2 },
        ];
        assert_eq!(
            diagnostic.problem,
            Problem::DuplicateKey {
                definitions: expected
            }
        );
    }

    #[test]
    fn excluded_folders_are_skipped() {
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path();
        write(dir, "en/main.ftl", "a = A\n");
        write(dir, "packs/main.ftl", "a = A\n");

        let set = load_locales(dir, &[dir.join("packs")]);
        let names: Vec<_> = set.locales.iter().map(|l| l.locale.as_str()).collect();
        assert_eq!(names, ["en"]);
    }

    #[test]
    fn missing_folder_gives_an_empty_set() {
        let temp = tempfile::tempdir().expect("temp dir");
        let set = load_locales(&temp.path().join("locales"), &[]);
        assert!(set.locales.is_empty());
        assert!(!set.has_resources());
        assert!(set.diagnostics.is_empty());
        assert!(load_locale(&temp.path().join("locales"), "en").is_none());
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        let temp = tempfile::tempdir().expect("temp dir");
        let dir = temp.path();
        write(dir, "en/main.ftl", "\u{feff}hello = Hello\n");
        let en = load_locale(dir, "en").expect("en");
        assert!(en.has_non_empty("hello"));
        assert!(en.diagnostics.is_empty());
    }
}
