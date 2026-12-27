//! Informe del English_Baseline ([`baseline_report`]): qué Translation_Keys
//! faltan en cada Locale y quién las usa.
//!
//! La regla (glosario de requisitos, English_Baseline): los recursos `en`
//! tienen que tener un mensaje válido y no vacío para cada clave usada con
//! `i18n!`, para cada Translation_Key_Reference del Plugin_Manifest y para cada
//! clave presente en otro Locale. Si falta alguna, la compilación falla. Las
//! claves de `en` que faltan en otro Locale solo son avisos.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use crate::BASELINE_LOCALE;
use crate::diagnostic::Diagnostic;
use crate::locales::{LocaleResources, LocaleSet};
use crate::scan::KeyUse;

/// Translation_Key_Reference de un campo del Plugin_Manifest (Parte 2).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyRef {
    /// Translation_Key referenciada.
    pub key: String,
    /// Campo del manifiesto que la contiene (por ejemplo `commands[0].title`).
    pub field: String,
    /// Línea del campo en el manifiesto, desde 1.
    pub line: u32,
}

/// Lugar que hace necesaria una Translation_Key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// Uso de `i18n!` en el código fuente.
    Source {
        /// Archivo `.rs`.
        file: PathBuf,
        /// Línea, desde 1.
        line: u32,
    },
    /// Translation_Key_Reference del Plugin_Manifest.
    Manifest {
        /// Campo del manifiesto.
        field: String,
        /// Línea, desde 1.
        line: u32,
    },
    /// Mensaje definido en un Translation_Resource de otro Locale.
    Resource {
        /// Locale que define el mensaje.
        locale: String,
        /// Archivo `.ftl`.
        file: PathBuf,
        /// Línea, desde 1.
        line: u32,
    },
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source { file, line } => write!(f, "used at {}:{line}", file.display()),
            Self::Manifest { field, line } => {
                write!(f, "referenced by manifest field `{field}` (line {line})")
            }
            Self::Resource { locale, file, line } => {
                write!(f, "defined in `{locale}` at {}:{line}", file.display())
            }
        }
    }
}

/// Translation_Key sin mensaje válido y no vacío en un Locale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingKey {
    /// Locale en el que falta.
    pub locale: String,
    /// Translation_Key.
    pub key: String,
    /// Lugares que la hacen necesaria, en orden: código, manifiesto, recursos.
    pub origins: Vec<Origin>,
}

impl MissingKey {
    /// `true` si falta en `en` (error); `false` si falta en otro Locale (aviso).
    pub fn is_error(&self) -> bool {
        self.locale == BASELINE_LOCALE
    }
}

impl fmt::Display for MissingKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing in `{}`: `{}`", self.locale, self.key)?;
        for (index, origin) in self.origins.iter().enumerate() {
            let separator = if index == 0 { " (" } else { "; " };
            write!(f, "{separator}{origin}")?;
        }
        if !self.origins.is_empty() {
            write!(f, ")")?;
        }
        Ok(())
    }
}

/// Resultado de comprobar el English_Baseline de un crate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// `true` si el crate usa traducción: hay usos de `i18n!`,
    /// Translation_Key_References o recursos propios (I18n_Plugin, o el
    /// núcleo). Si es `false`, el resto del informe está vacío (R31.14, R42.7).
    pub uses_translation: bool,
    /// Carpeta en la que se esperaban los recursos `en`, si no existe.
    pub missing_baseline_dir: Option<PathBuf>,
    /// Claves ausentes: primero las de `en` (errores) y después las de los
    /// demás Locales (avisos), por Locale y por clave.
    pub missing: Vec<MissingKey>,
    /// Entradas inválidas, claves repetidas y archivos ilegibles de los
    /// recursos. No hacen fallar la compilación por sí solos: la entrada se
    /// descarta, y si era necesaria en `en` aparece también en `missing`.
    pub invalid_entries: Vec<Diagnostic>,
}

impl Report {
    /// `true` si se cumple el English_Baseline (puede haber avisos).
    pub fn meets_baseline(&self) -> bool {
        self.missing_baseline_dir.is_none() && !self.missing.iter().any(MissingKey::is_error)
    }

    /// Claves ausentes en `en`.
    ///
    /// `impl Iterator<Item = …>` significa "algún tipo que recorre
    /// `&MissingKey`", sin tener que escribir su nombre exacto.
    pub fn errors(&self) -> impl Iterator<Item = &MissingKey> {
        self.missing.iter().filter(|missing| missing.is_error())
    }

    /// Claves de `en` ausentes en otros Locales.
    pub fn warnings(&self) -> impl Iterator<Item = &MissingKey> {
        self.missing.iter().filter(|missing| !missing.is_error())
    }

    /// Claves ausentes agrupadas por Locale (para la I18n_Check_Tool, R42.3).
    pub fn missing_by_locale(&self) -> BTreeMap<&str, Vec<&MissingKey>> {
        let mut groups: BTreeMap<&str, Vec<&MissingKey>> = BTreeMap::new();
        for missing in &self.missing {
            groups.entry(&missing.locale).or_default().push(missing);
        }
        groups
    }
}

/// Compara los usos de `i18n!` y las Translation_Key_References con los
/// recursos y devuelve las claves ausentes de cada Locale.
pub fn baseline_report(uses: &[KeyUse], refs: &[KeyRef], locales: &LocaleSet) -> Report {
    let uses_translation = !uses.is_empty() || !refs.is_empty() || locales.has_resources();
    if !uses_translation {
        return Report::default();
    }

    let english = locales.locale(BASELINE_LOCALE);
    let missing_baseline_dir = match english {
        Some(_) => None,
        None => Some(locales.dir.join(BASELINE_LOCALE)),
    };

    let mut missing = missing_in_english(uses, refs, locales, english);
    if let Some(english) = english {
        missing.extend(missing_in_other_locales(locales, english));
    }

    Report {
        uses_translation,
        missing_baseline_dir,
        missing,
        invalid_entries: locales.all_diagnostics().into_iter().cloned().collect(),
    }
}

/// Claves necesarias sin mensaje no vacío en `en`, ordenadas por clave.
fn missing_in_english(
    uses: &[KeyUse],
    refs: &[KeyRef],
    locales: &LocaleSet,
    english: Option<&LocaleResources>,
) -> Vec<MissingKey> {
    let in_english = |key: &str| match english {
        Some(resources) => resources.has_non_empty(key),
        None => false,
    };

    // Un `BTreeMap` ordena por clave y junta todos los orígenes de cada una.
    let mut origins: BTreeMap<&str, Vec<Origin>> = BTreeMap::new();

    let mut sorted_uses: Vec<&KeyUse> = uses.iter().collect();
    sorted_uses.sort();
    for key_use in sorted_uses {
        if !in_english(&key_use.key) {
            origins
                .entry(&key_use.key)
                .or_default()
                .push(Origin::Source {
                    file: key_use.file.clone(),
                    line: key_use.line,
                });
        }
    }

    for key_ref in refs {
        if !in_english(&key_ref.key) {
            origins
                .entry(&key_ref.key)
                .or_default()
                .push(Origin::Manifest {
                    field: key_ref.field.clone(),
                    line: key_ref.line,
                });
        }
    }

    for resources in &locales.locales {
        if resources.locale == BASELINE_LOCALE {
            continue;
        }
        for (key, message) in &resources.messages {
            if !in_english(key) {
                origins.entry(key).or_default().push(Origin::Resource {
                    locale: resources.locale.clone(),
                    file: message.file.clone(),
                    line: message.line,
                });
            }
        }
    }

    origins
        .into_iter()
        .map(|(key, origins)| MissingKey {
            locale: BASELINE_LOCALE.to_owned(),
            key: key.to_owned(),
            origins,
        })
        .collect()
}

/// Claves con mensaje no vacío en `en` que faltan en los demás Locales.
fn missing_in_other_locales(locales: &LocaleSet, english: &LocaleResources) -> Vec<MissingKey> {
    let mut missing = Vec::new();
    for resources in &locales.locales {
        if resources.locale == BASELINE_LOCALE {
            continue;
        }
        for (key, message) in &english.messages {
            if message.non_empty && !resources.has_non_empty(key) {
                missing.push(MissingKey {
                    locale: resources.locale.clone(),
                    key: key.clone(),
                    origins: vec![Origin::Resource {
                        locale: BASELINE_LOCALE.to_owned(),
                        file: message.file.clone(),
                        line: message.line,
                    }],
                });
            }
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locales::load_locales;
    use std::fs;
    use std::path::Path;

    fn write(dir: &Path, relative: &str, text: &str) {
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn key_use(key: &str, line: u32) -> KeyUse {
        KeyUse {
            key: key.to_owned(),
            file: PathBuf::from("src/lib.rs"),
            line,
        }
    }

    #[test]
    fn crate_without_translation_gives_an_empty_report() {
        let temp = tempfile::tempdir().unwrap();
        let locales = load_locales(&temp.path().join("locales"), &[]);
        let report = baseline_report(&[], &[], &locales);
        assert_eq!(report, Report::default());
        assert!(report.meets_baseline());
    }

    #[test]
    fn missing_english_folder_is_an_error() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("locales");
        let locales = load_locales(&dir, &[]);
        let report = baseline_report(&[key_use("save", 3)], &[], &locales);
        assert!(report.uses_translation);
        assert_eq!(report.missing_baseline_dir, Some(dir.join("en")));
        assert_eq!(report.errors().count(), 1);
        assert!(!report.meets_baseline());
    }

    #[test]
    fn lists_every_key_missing_in_english_with_its_origins() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(dir, "en/main.ftl", "save = Save\nempty = { \"\" }\n");
        write(dir, "es-ES/main.ftl", "save = Guardar\nonly-es = Solo\n");
        let locales = load_locales(dir, &[]);

        let uses = [
            key_use("save", 1),
            key_use("open", 9),
            key_use("open", 4),
            key_use("empty", 2),
        ];
        let refs = [KeyRef {
            key: "open".to_owned(),
            field: "commands[0].title".to_owned(),
            line: 7,
        }];
        let report = baseline_report(&uses, &refs, &locales);
        assert!(!report.meets_baseline());

        let errors: Vec<_> = report.errors().collect();
        let keys: Vec<_> = errors.iter().map(|m| m.key.as_str()).collect();
        assert_eq!(keys, ["empty", "only-es", "open"]);

        let open = errors[2];
        assert_eq!(
            open.origins,
            [
                Origin::Source {
                    file: PathBuf::from("src/lib.rs"),
                    line: 4
                },
                Origin::Source {
                    file: PathBuf::from("src/lib.rs"),
                    line: 9
                },
                Origin::Manifest {
                    field: "commands[0].title".to_owned(),
                    line: 7
                },
            ]
        );
        assert_eq!(
            errors[1].origins,
            [Origin::Resource {
                locale: "es-ES".to_owned(),
                file: dir.join("es-ES").join("main.ftl"),
                line: 2
            }]
        );
        let shown = open.to_string();
        assert!(
            shown.starts_with("missing in `en`: `open` (used at src"),
            "{shown}"
        );
    }

    #[test]
    fn keys_missing_in_other_locales_are_warnings() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(dir, "en/main.ftl", "save = Save\nopen = Open\n");
        write(dir, "es-ES/main.ftl", "save = Guardar\n");
        write(dir, "fr/main.ftl", "save = Enregistrer\nopen = Ouvrir\n");
        let locales = load_locales(dir, &[]);

        let report = baseline_report(&[key_use("save", 1)], &[], &locales);
        assert!(report.meets_baseline());
        let warnings: Vec<_> = report.warnings().collect();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].locale, "es-ES");
        assert_eq!(warnings[0].key, "open");
        assert_eq!(
            warnings[0].origins,
            [Origin::Resource {
                locale: "en".to_owned(),
                file: dir.join("en").join("main.ftl"),
                line: 2
            }]
        );
        let by_locale = report.missing_by_locale();
        assert_eq!(by_locale.keys().copied().collect::<Vec<_>>(), ["es-ES"]);
    }

    #[test]
    fn resources_alone_make_a_crate_use_translation() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(
            dir,
            "en/main.ftl",
            "save = Save\nbroken = { $n ->\n  [one] x\n}\n",
        );
        let locales = load_locales(dir, &[]);
        let report = baseline_report(&[], &[], &locales);
        assert!(report.uses_translation);
        assert!(report.meets_baseline());
        assert_eq!(report.invalid_entries.len(), 1);
    }
}
