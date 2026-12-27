//! Configuración de traducciones en los `Cargo.toml`: dónde están los
//! Translation_Resources y el código de un crate o de un workspace.
//!
//! Claves que se leen:
//!
//! ```toml
//! [package.metadata.kubo]      # Cargo.toml de un crate (opcional)
//! i18n-dir = "locales"
//!
//! [workspace.metadata.kubo]    # Cargo.toml raíz de un workspace (núcleo)
//! i18n-dir = "locales"
//! sources = ["crates/*/src"]
//! ```
//!
//! Las rutas se escriben relativas a la carpeta del `Cargo.toml` y se
//! convierten en rutas completas al leerlas, nunca al revés: en los archivos
//! versionados no hay rutas absolutas (R1.8). Es el único módulo que usa el
//! crate `toml`.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

/// Carpeta de Translation_Resources encontrada y cómo se encontró.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceDir {
    /// Carpeta que contiene una subcarpeta por Locale.
    pub path: PathBuf,
    /// De dónde sale la ruta.
    pub source: ResourceDirSource,
}

/// Regla que dio la carpeta de recursos, en el orden en que se prueban.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceDirSource {
    /// `i18n-dir` de `[package.metadata.kubo]` del crate.
    PackageMetadata,
    /// La carpeta `locales/` del crate.
    PackageLocales,
    /// `i18n-dir` de `[workspace.metadata.kubo]` del workspace que contiene el crate.
    WorkspaceMetadata,
}

/// Configuración del workspace que contiene un crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceConfig {
    /// Carpeta del `Cargo.toml` con `[workspace]`.
    pub root: PathBuf,
    /// `i18n-dir` de `[workspace.metadata.kubo]`, como ruta completa.
    pub i18n_dir: Option<PathBuf>,
    /// `sources` de `[workspace.metadata.kubo]`, como patrones completos para
    /// [`crate::scan_sources`].
    pub sources: Vec<PathBuf>,
}

/// Error al leer la configuración de un `Cargo.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// No se pudo leer el archivo.
    Io {
        /// Archivo.
        path: PathBuf,
        /// Error del sistema.
        cause: String,
    },
    /// El archivo no es TOML válido.
    Toml {
        /// Archivo.
        path: PathBuf,
        /// Error del analizador, con línea y columna.
        cause: String,
    },
    /// Un campo de `metadata.kubo` tiene un tipo inesperado.
    InvalidField {
        /// Archivo.
        path: PathBuf,
        /// Campo, por ejemplo `package.metadata.kubo.i18n-dir`.
        field: String,
        /// Tipo esperado.
        expected: &'static str,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, cause } => write!(f, "cannot read {}: {cause}", path.display()),
            Self::Toml { path, cause } => write!(f, "invalid TOML in {}: {cause}", path.display()),
            Self::InvalidField {
                path,
                field,
                expected,
            } => write!(f, "{}: `{field}` must be {expected}", path.display()),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Busca la carpeta de Translation_Resources del crate de `package_dir`.
///
/// Orden: `i18n-dir` de `[package.metadata.kubo]`; si no, `locales/` del crate
/// si existe; si no, `i18n-dir` de `[workspace.metadata.kubo]` del workspace
/// que lo contiene. Devuelve `None` si ninguna regla da una carpeta.
pub fn find_resource_dir(package_dir: &Path) -> Result<Option<ResourceDir>, ConfigError> {
    let manifest_path = package_dir.join("Cargo.toml");
    if manifest_path.is_file() {
        let manifest = read_toml(&manifest_path)?;
        let metadata = kubo_metadata(&manifest, "package");
        let i18n_dir = string_field(metadata, "i18n-dir", &manifest_path, "package")?;
        if let Some(relative) = i18n_dir {
            return Ok(Some(ResourceDir {
                path: package_dir.join(relative),
                source: ResourceDirSource::PackageMetadata,
            }));
        }
    }

    let locales = package_dir.join("locales");
    if locales.is_dir() {
        return Ok(Some(ResourceDir {
            path: locales,
            source: ResourceDirSource::PackageLocales,
        }));
    }

    let workspace = find_workspace(package_dir)?;
    let workspace_dir = workspace.and_then(|config| config.i18n_dir);
    Ok(workspace_dir.map(|path| ResourceDir {
        path,
        source: ResourceDirSource::WorkspaceMetadata,
    }))
}

/// Busca, desde `start` hacia arriba, el primer `Cargo.toml` con `[workspace]`
/// y lee su `[workspace.metadata.kubo]`.
///
/// `start` debería ser una ruta completa (como `CARGO_MANIFEST_DIR`); con una
/// ruta relativa solo se recorren sus propias carpetas.
pub fn find_workspace(start: &Path) -> Result<Option<WorkspaceConfig>, ConfigError> {
    // `ancestors()` devuelve `start`, su carpeta padre, la padre de esta…
    for dir in start.ancestors() {
        let manifest_path = dir.join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let manifest = read_toml(&manifest_path)?;
        if !manifest.contains_key("workspace") {
            continue;
        }
        let metadata = kubo_metadata(&manifest, "workspace");
        let i18n_dir = string_field(metadata, "i18n-dir", &manifest_path, "workspace")?;
        let sources = string_list_field(metadata, "sources", &manifest_path, "workspace")?;
        return Ok(Some(WorkspaceConfig {
            root: dir.to_path_buf(),
            i18n_dir: i18n_dir.map(|relative| dir.join(relative)),
            sources: sources.iter().map(|relative| dir.join(relative)).collect(),
        }));
    }
    Ok(None)
}

fn read_toml(path: &Path) -> Result<Table, ConfigError> {
    let text = fs::read_to_string(path).map_err(|error| ConfigError::Io {
        path: path.to_path_buf(),
        cause: error.to_string(),
    })?;
    text.parse::<Table>().map_err(|error| ConfigError::Toml {
        path: path.to_path_buf(),
        cause: error.to_string().trim_end().to_owned(),
    })
}

/// Tabla `<section>.metadata.kubo`, si existe.
fn kubo_metadata<'a>(manifest: &'a Table, section: &str) -> Option<&'a Table> {
    manifest
        .get(section)?
        .as_table()?
        .get("metadata")?
        .as_table()?
        .get("kubo")?
        .as_table()
}

fn string_field<'a>(
    metadata: Option<&'a Table>,
    name: &str,
    path: &Path,
    section: &str,
) -> Result<Option<&'a str>, ConfigError> {
    match metadata.and_then(|table| table.get(name)) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(invalid_field(path, section, name, "a string")),
    }
}

fn string_list_field<'a>(
    metadata: Option<&'a Table>,
    name: &str,
    path: &Path,
    section: &str,
) -> Result<Vec<&'a str>, ConfigError> {
    let Some(value) = metadata.and_then(|table| table.get(name)) else {
        return Ok(Vec::new());
    };
    let Value::Array(items) = value else {
        return Err(invalid_field(path, section, name, "an array of strings"));
    };
    let mut strings = Vec::new();
    for item in items {
        match item {
            Value::String(text) => strings.push(text.as_str()),
            _ => return Err(invalid_field(path, section, name, "an array of strings")),
        }
    }
    Ok(strings)
}

fn invalid_field(path: &Path, section: &str, name: &str, expected: &'static str) -> ConfigError {
    ConfigError::InvalidField {
        path: path.to_path_buf(),
        field: format!("{section}.metadata.kubo.{name}"),
        expected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, relative: &str, text: &str) {
        let path = dir.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    const PACKAGE: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n";

    #[test]
    fn package_metadata_comes_first() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let manifest = format!("{PACKAGE}[package.metadata.kubo]\ni18n-dir = \"i18n\"\n");
        write(dir, "Cargo.toml", &manifest);
        write(dir, "locales/en/main.ftl", "a = A\n");

        let found = find_resource_dir(dir).unwrap().unwrap();
        assert_eq!(found.path, dir.join("i18n"));
        assert_eq!(found.source, ResourceDirSource::PackageMetadata);
    }

    #[test]
    fn then_the_crate_locales_folder() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(dir, "Cargo.toml", PACKAGE);
        write(dir, "locales/en/main.ftl", "a = A\n");

        let found = find_resource_dir(dir).unwrap().unwrap();
        assert_eq!(found.path, dir.join("locales"));
        assert_eq!(found.source, ResourceDirSource::PackageLocales);
    }

    #[test]
    fn then_the_workspace_metadata() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let workspace = "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.metadata.kubo]\n\
                         i18n-dir = \"locales\"\nsources = [\"crates/*/src\"]\n";
        write(root, "Cargo.toml", workspace);
        write(root, "crates/a/Cargo.toml", PACKAGE);

        let package = root.join("crates").join("a");
        let found = find_resource_dir(&package).unwrap().unwrap();
        assert_eq!(found.path, root.join("locales"));
        assert_eq!(found.source, ResourceDirSource::WorkspaceMetadata);

        let config = find_workspace(&package).unwrap().unwrap();
        assert_eq!(config.root, root);
        assert_eq!(config.sources, [root.join("crates/*/src")]);
    }

    #[test]
    fn nothing_found() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(dir, "Cargo.toml", &format!("{PACKAGE}[workspace]\n"));
        assert_eq!(find_resource_dir(dir).unwrap(), None);
        let config = find_workspace(dir).unwrap().unwrap();
        assert_eq!(config.i18n_dir, None);
        assert!(config.sources.is_empty());
    }

    #[test]
    fn wrong_types_are_errors() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(
            dir,
            "Cargo.toml",
            &format!("{PACKAGE}[package.metadata.kubo]\ni18n-dir = 3\n"),
        );
        let error = find_resource_dir(dir).unwrap_err();
        assert!(matches!(error, ConfigError::InvalidField { .. }), "{error}");
        assert!(error.to_string().contains("package.metadata.kubo.i18n-dir"));
    }

    #[test]
    fn invalid_toml_is_an_error() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        write(dir, "Cargo.toml", "[package\n");
        let error = find_resource_dir(dir).unwrap_err();
        assert!(matches!(error, ConfigError::Toml { .. }), "{error}");
    }
}
