//! Escritura del [`Report`] como instrucciones de un script de compilación
//! (`build.rs`) para Cargo.
//!
//! Cargo lee la salida estándar del `build.rs`: cada línea `cargo::error=…`
//! se muestra como error y hace fallar la compilación al terminar el script, y
//! cada línea `cargo::warning=…` se muestra como aviso. Cada instrucción ocupa
//! una sola línea.

use crate::report::Report;

/// Escribe el informe en la salida estándar con el formato de Cargo.
///
/// Si no se cumple el English_Baseline, la primera línea explica por qué falla
/// la compilación y le siguen todas las claves ausentes en `en`, una por línea
/// (R31.11, R37.13). Las claves ausentes en otros Locales y las entradas
/// inválidas de los recursos se escriben como avisos (R31.13, R37.15).
pub fn emit_cargo(report: &Report) {
    for line in cargo_lines(report) {
        println!("{line}");
    }
}

/// Líneas que escribe [`emit_cargo`], separadas para poder probarlas.
pub(crate) fn cargo_lines(report: &Report) -> Vec<String> {
    let mut lines = Vec::new();

    if !report.meets_baseline() {
        lines.push(instruction(
            "error",
            "the build fails because translation keys are missing in `en`: every key used \
             with i18n!, referenced by the plugin manifest or defined in another locale needs \
             a non-empty message in the `en` translation resources",
        ));
    }
    if let Some(dir) = &report.missing_baseline_dir {
        let message = format!(
            "missing `en` translation resources: expected .ftl files in {}",
            dir.display()
        );
        lines.push(instruction("error", &message));
    }
    for missing in report.errors() {
        lines.push(instruction("error", &missing.to_string()));
    }
    for missing in report.warnings() {
        lines.push(instruction("warning", &missing.to_string()));
    }
    for diagnostic in &report.invalid_entries {
        lines.push(instruction("warning", &diagnostic.to_string()));
    }
    lines
}

/// Construye `cargo::<kind>=<message>`, cambiando los saltos de línea por
/// espacios porque Cargo solo lee la primera línea de cada instrucción.
fn instruction(kind: &str, message: &str) -> String {
    let single_line = message.replace(['\r', '\n'], " ");
    format!("cargo::{kind}={single_line}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostic::{Diagnostic, Problem};
    use crate::report::{MissingKey, Origin};
    use std::path::PathBuf;

    fn missing(locale: &str, key: &str) -> MissingKey {
        MissingKey {
            locale: locale.to_owned(),
            key: key.to_owned(),
            origins: vec![Origin::Source {
                file: PathBuf::from("src/lib.rs"),
                line: 3,
            }],
        }
    }

    #[test]
    fn empty_report_writes_nothing() {
        assert!(cargo_lines(&Report::default()).is_empty());
    }

    #[test]
    fn errors_start_with_the_explanation() {
        let report = Report {
            uses_translation: true,
            missing_baseline_dir: None,
            missing: vec![missing("en", "save"), missing("en", "open")],
            invalid_entries: Vec::new(),
        };
        let lines = cargo_lines(&report);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("cargo::error=the build fails because"));
        assert_eq!(
            lines[1],
            format!(
                "cargo::error=missing in `en`: `save` (used at {}:3)",
                PathBuf::from("src/lib.rs").display()
            )
        );
        assert!(lines[2].starts_with("cargo::error=missing in `en`: `open`"));
    }

    #[test]
    fn other_locales_and_invalid_entries_are_warnings() {
        let report = Report {
            uses_translation: true,
            missing_baseline_dir: None,
            missing: vec![missing("es-ES", "save")],
            invalid_entries: vec![Diagnostic {
                file: PathBuf::from("es-ES/main.ftl"),
                line: 2,
                column: 1,
                key: Some("bad".to_owned()),
                problem: Problem::InvalidEntry {
                    cause: "Expected a value".to_owned(),
                },
            }],
        };
        let lines = cargo_lines(&report);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("cargo::warning=missing in `es-ES`: `save`"));
        assert!(lines[1].starts_with("cargo::warning="));
        assert!(lines[1].contains(":2:1: invalid Fluent entry `bad`"));
    }

    #[test]
    fn missing_english_folder_names_the_expected_path() {
        let report = Report {
            uses_translation: true,
            missing_baseline_dir: Some(PathBuf::from("locales/en")),
            missing: vec![missing("en", "save")],
            invalid_entries: Vec::new(),
        };
        let lines = cargo_lines(&report);
        assert!(lines[0].starts_with("cargo::error=the build fails"));
        assert!(lines[1].starts_with("cargo::error=missing `en` translation resources"));
        assert!(lines[1].contains(&PathBuf::from("locales/en").display().to_string()));
    }

    #[test]
    fn messages_stay_on_one_line() {
        assert_eq!(instruction("warning", "a\nb\r\nc"), "cargo::warning=a b  c");
    }
}
