//! Qué hay en la carpeta que se comprueba: el repositorio del núcleo o un
//! Plugin_Crate ([`detect`]).
//!
//! Las reglas son las mismas que usan el `build.rs` de `kubo-app` y la macro
//! `i18n!`, porque las carpetas salen de las mismas funciones de
//! `kubo-build-check` (`find_workspace` y `find_resource_dir`).

use std::fmt;
use std::path::{Path, PathBuf};

use kubo_build_check::{
    ConfigError, ResourceDir, ResourceDirSource, WorkspaceConfig, find_resource_dir, find_workspace,
};

/// Nombre del Plugin_Manifest en la raíz de un Plugin_Crate.
const PLUGIN_MANIFEST: &str = "kubo-plugin.toml";

/// Proyecto que se va a comprobar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Project {
    /// Repositorio `kubo-core`: un workspace con `[workspace.metadata.kubo]`.
    Core {
        /// Carpeta del `Cargo.toml` raíz.
        root: PathBuf,
        /// `i18n-dir`, como ruta completa.
        i18n_dir: PathBuf,
        /// `sources`, como patrones completos para `scan_sources`.
        sources: Vec<PathBuf>,
    },
    /// Plugin_Crate (o cualquier otro crate): se escanea su `src`.
    Plugin {
        /// Carpeta del `Cargo.toml` del crate.
        root: PathBuf,
        /// Carpeta de sus Translation_Resources. Si no tiene, `None`.
        resources: Option<ResourceDir>,
    },
}

impl Project {
    /// Carpeta raíz del proyecto. Las rutas del informe se muestran relativas
    /// a ella.
    pub(crate) fn root(&self) -> &Path {
        match self {
            Self::Core { root, .. } | Self::Plugin { root, .. } => root,
        }
    }
}

/// Error que impide saber qué se comprueba.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DetectError {
    /// La carpeta no existe o no tiene `Cargo.toml`.
    NoCargoManifest(PathBuf),
    /// Un `Cargo.toml` no se puede leer o tiene un campo `metadata.kubo` mal
    /// escrito.
    Config(ConfigError),
}

impl fmt::Display for DetectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCargoManifest(dir) => write!(
                f,
                "{} has no Cargo.toml: run the check from the root of a plugin crate or of the \
                 kubo-core repository, or pass it with --path",
                dir.display()
            ),
            Self::Config(error) => write!(f, "{error}"),
        }
    }
}

// `From` permite usar `?` con un `ConfigError` en funciones que devuelven
// `DetectError`: `?` convierte el error con esta función antes de devolverlo.
impl From<ConfigError> for DetectError {
    fn from(error: ConfigError) -> Self {
        Self::Config(error)
    }
}

/// Decide qué proyecto hay en `dir`, que tiene que ser una ruta completa.
///
/// Orden de las reglas:
///
/// 1. Si hay Plugin_Manifest (`kubo-plugin.toml`), es un Plugin_Crate.
/// 2. Si `dir` es la raíz de un workspace con `i18n-dir` en
///    `[workspace.metadata.kubo]`, es el repositorio del núcleo.
/// 3. Si el crate tiene `[package.metadata.kubo] i18n-dir` o una carpeta
///    `locales/`, es un Plugin_Crate con esos recursos.
/// 4. Si sus recursos salen de `[workspace.metadata.kubo]` del workspace que
///    lo contiene, es un crate del núcleo y se comprueba todo el núcleo, como
///    hace el `build.rs` de `kubo-app`.
/// 5. Si no, es un crate sin recursos propios: se comprueba como Plugin_Crate,
///    y si no usa `i18n!` el informe dirá que no usa traducción.
pub(crate) fn detect(dir: &Path) -> Result<Project, DetectError> {
    if !dir.join("Cargo.toml").is_file() {
        return Err(DetectError::NoCargoManifest(dir.to_path_buf()));
    }
    let is_plugin_crate = dir.join(PLUGIN_MANIFEST).is_file();

    // Regla 2. `if cond && let Some(x) = …` (cadena de `let`) solo entra si se
    // cumplen todas las condiciones, de izquierda a derecha.
    if !is_plugin_crate
        && let Some(core) = core_project(find_workspace(dir)?)
        && core.root() == dir
    {
        return Ok(core);
    }

    // Reglas 3 y 4.
    let resources = find_resource_dir(dir)?;
    let from_workspace = match &resources {
        Some(found) => found.source == ResourceDirSource::WorkspaceMetadata,
        None => false,
    };
    if from_workspace
        && !is_plugin_crate
        && let Some(core) = core_project(find_workspace(dir)?)
    {
        return Ok(core);
    }

    // Reglas 1, 3 y 5.
    Ok(Project::Plugin {
        root: dir.to_path_buf(),
        resources,
    })
}

/// Proyecto del núcleo para un workspace con `i18n-dir`, o `None` si no hay
/// workspace o no tiene `i18n-dir`.
fn core_project(workspace: Option<WorkspaceConfig>) -> Option<Project> {
    // `?` en una función que devuelve `Option` termina con `None` si el valor
    // es `None`, y si es `Some(x)` sigue con `x`.
    let workspace = workspace?;
    let i18n_dir = workspace.i18n_dir?;
    Some(Project::Core {
        root: workspace.root,
        i18n_dir,
        sources: workspace.sources,
    })
}
