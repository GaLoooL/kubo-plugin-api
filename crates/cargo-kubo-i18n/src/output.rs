//! Texto del informe que muestra la herramienta ([`render`]).
//!
//! Es salida para desarrolladores, así que va en inglés y sin traducir. Las
//! claves ausentes se agrupan por Locale (R42.3): las de `en` son errores y las
//! de los demás Locales, avisos (R42.4). Las entradas inválidas de los `.ftl`
//! se muestran con archivo, línea, columna y causa (R42.8).
//!
//! Cada línea usa el `Display` de los tipos de `kubo-build-check`, el mismo
//! texto que escribe el `build.rs`. Solo cambian las rutas, que se acortan
//! para que sean relativas a la raíz del proyecto.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use kubo_build_check::{BASELINE_LOCALE, Diagnostic, MissingKey, Origin, Problem, Report};

use crate::project::Project;

/// Escribe el informe completo, terminado en un salto de línea.
pub(crate) fn render(project: &Project, report: &Report) -> String {
    let root = project.root();
    let mut text = String::new();
    // `writeln!` sobre un `String` no puede fallar; `let _ =` descarta el
    // `Result` que devuelve igualmente.
    let _ = writeln!(
        text,
        "Checking the translations of the {} in {}",
        project_kind(project),
        root.display()
    );

    if !report.uses_translation {
        let _ = writeln!(
            text,
            "The {} does not use translation: it has no i18n! uses and no translation resources.",
            project_kind(project)
        );
        return text;
    }

    write_missing(&mut text, report, root);
    write_invalid_entries(&mut text, report, root);
    let _ = writeln!(text);
    let _ = writeln!(text, "{}", summary(report));
    text
}

/// Nombre del tipo de proyecto, para las frases del informe.
fn project_kind(project: &Project) -> &'static str {
    match project {
        Project::Core { .. } => "Kubo core repository",
        Project::Plugin { .. } => "plugin crate",
    }
}

/// Claves ausentes agrupadas por Locale, con `en` siempre en primer lugar.
fn write_missing(text: &mut String, report: &Report, root: &Path) {
    let by_locale = report.missing_by_locale();

    let english = by_locale.get(BASELINE_LOCALE);
    if report.missing_baseline_dir.is_some() || english.is_some() {
        write_locale_heading(text, BASELINE_LOCALE);
        if let Some(dir) = &report.missing_baseline_dir {
            let _ = writeln!(
                text,
                "  error: missing `en` translation resources: expected .ftl files in {}",
                relative(dir, root).display()
            );
        }
        if let Some(keys) = english {
            write_keys(text, keys, root);
        }
    }

    for (locale, keys) in &by_locale {
        if *locale != BASELINE_LOCALE {
            write_locale_heading(text, locale);
            write_keys(text, keys, root);
        }
    }
}

fn write_locale_heading(text: &mut String, locale: &str) {
    let _ = writeln!(text);
    let _ = writeln!(text, "Locale `{locale}`:");
}

/// Una línea por clave: `error` si falta en `en`, `warning` si falta en otro
/// Locale.
fn write_keys(text: &mut String, keys: &[&MissingKey], root: &Path) {
    for missing in keys {
        let level = if missing.is_error() {
            "error"
        } else {
            "warning"
        };
        let shown = relative_missing(missing, root);
        let _ = writeln!(text, "  {level}: {shown}");
    }
}

/// Entradas inválidas, claves repetidas y archivos ilegibles de los recursos.
/// No cambian el código de salida: la entrada se descarta, y si su clave hacía
/// falta en `en`, ya aparece como clave ausente.
fn write_invalid_entries(text: &mut String, report: &Report, root: &Path) {
    if report.invalid_entries.is_empty() {
        return;
    }
    let _ = writeln!(text);
    let _ = writeln!(text, "Problems in the translation resources:");
    for diagnostic in &report.invalid_entries {
        let shown = relative_diagnostic(diagnostic, root);
        let _ = writeln!(text, "  warning: {shown}");
    }
}

/// Última línea: si se cumple el English_Baseline y cuántos avisos hay.
fn summary(report: &Report) -> String {
    let warnings = count(
        report.warnings().count() + report.invalid_entries.len(),
        "warning",
        "warnings",
    );
    if report.meets_baseline() {
        return format!("OK: the English baseline is met ({warnings}).");
    }
    let errors = report.errors().count();
    let keys = count(errors, "key is", "keys are");
    let cause = match (&report.missing_baseline_dir, errors) {
        (Some(_), 0) => "the `en` translation resources are missing".to_owned(),
        (Some(_), _) => format!("the `en` translation resources are missing and {keys} needed"),
        (None, _) => format!("{keys} missing in `en`"),
    };
    format!("FAILED: the English baseline is not met: {cause} ({warnings}).")
}

/// `1 warning`, `2 warnings`.
fn count(n: usize, singular: &str, plural: &str) -> String {
    if n == 1 {
        format!("1 {singular}")
    } else {
        format!("{n} {plural}")
    }
}

/// `path` relativa a `root` si está dentro; si no, tal cual.
fn relative(path: &Path, root: &Path) -> PathBuf {
    match path.strip_prefix(root) {
        Ok(inside) => inside.to_path_buf(),
        Err(_) => path.to_path_buf(),
    }
}

/// Copia de `missing` con las rutas de sus orígenes relativas a `root`.
fn relative_missing(missing: &MissingKey, root: &Path) -> MissingKey {
    let mut copy = missing.clone();
    for origin in &mut copy.origins {
        match origin {
            Origin::Source { file, .. } | Origin::Resource { file, .. } => {
                *file = relative(file, root);
            }
            Origin::Manifest { .. } => {}
        }
    }
    copy
}

/// Copia de `diagnostic` con sus rutas relativas a `root`.
fn relative_diagnostic(diagnostic: &Diagnostic, root: &Path) -> Diagnostic {
    let mut copy = diagnostic.clone();
    copy.file = relative(&copy.file, root);
    if let Problem::DuplicateKey { definitions } = &mut copy.problem {
        for location in definitions {
            location.file = relative(&location.file, root);
        }
    }
    copy
}
