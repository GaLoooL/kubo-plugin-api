//! Recursos `en` del crate que usa `i18n!`: dónde están y qué claves tienen.
//!
//! La carpeta se busca con [`kubo_build_check::find_resource_dir`], la misma
//! regla que usan los `build.rs` y la I18n_Check_Tool, y los `.ftl` se analizan
//! con [`kubo_build_check::load_locale`]: la macro no tiene un analizador
//! propio (R42.9).
//!
//! El compilador ejecuta la macro una vez por cada `i18n!` del crate, en el
//! mismo proceso. Para no volver a leer los `.ftl` en cada llamada, el
//! resultado se guarda la primera vez en una caché del proceso.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use kubo_build_check::{
    BASELINE_LOCALE, LocaleResources, Problem, ResourceDir, find_resource_dir, load_locale,
};

/// Recursos `en` de un crate, listos para consultar claves.
pub(crate) struct EnglishCatalog {
    /// Carpeta `en` relativa al crate o al workspace (`locales/en`), con `/`.
    /// Se muestra en los errores; es relativa para que los mensajes no
    /// contengan rutas del equipo.
    display_dir: String,
    /// `None` si la carpeta `en` no existe.
    resources: Option<LocaleResources>,
}

/// Resultado de buscar una clave en `en`.
pub(crate) enum KeyStatus {
    /// Tiene un mensaje válido y no vacío.
    Present,
    /// No lo tiene; el texto explica por qué y dónde se buscó.
    Missing(String),
}

impl EnglishCatalog {
    /// Comprueba que `key` tiene un mensaje válido y no vacío en `en`.
    pub(crate) fn status(&self, key: &str) -> KeyStatus {
        let dir = &self.display_dir;
        let Some(resources) = &self.resources else {
            return KeyStatus::Missing(format!(
                "translation key `{key}` cannot be checked: the `{BASELINE_LOCALE}` translation \
                 resources are missing (expected {dir}/*.ftl)"
            ));
        };
        if resources.has_non_empty(key) {
            return KeyStatus::Present;
        }

        let mut message = match resources.messages.get(key) {
            Some(_) => format!(
                "translation key `{key}` has an empty message in the `{BASELINE_LOCALE}` \
                 translation resources ({dir}/*.ftl)"
            ),
            None => format!(
                "translation key `{key}` has no message in the `{BASELINE_LOCALE}` \
                 translation resources ({dir}/*.ftl)"
            ),
        };
        // Si la clave estaba en una entrada inválida, se dice cuál y por qué.
        for diagnostic in &resources.diagnostics {
            let is_this_key = diagnostic.key.as_deref() == Some(key);
            if let (true, Problem::InvalidEntry { cause }) = (is_this_key, &diagnostic.problem) {
                let file = file_name(&diagnostic.file);
                message.push_str(&format!(
                    "; its entry is invalid and was ignored ({dir}/{file}:{}): {cause}",
                    diagnostic.line
                ));
            }
        }
        KeyStatus::Missing(message)
    }
}

/// Recursos `en` del crate que contiene `source_file`.
///
/// Primero se usa `CARGO_MANIFEST_DIR`, la carpeta del crate que se compila.
/// Si ahí no hay ninguna carpeta de recursos, se prueba con el crate que
/// contiene el archivo de la llamada (`source_file`): es lo que pasa con las
/// pruebas de `trybuild`, que compilan cada archivo dentro de un crate
/// generado en `target/` cuyo `CARGO_MANIFEST_DIR` no tiene recursos.
pub(crate) fn english_catalog(source_file: Option<PathBuf>) -> Result<Arc<EnglishCatalog>, String> {
    let mut package_dirs = Vec::new();
    if let Some(dir) = std::env::var_os("CARGO_MANIFEST_DIR") {
        package_dirs.push(PathBuf::from(dir));
    }
    if let Some(dir) = source_file.and_then(|file| package_dir_of(&file)) {
        package_dirs.push(dir);
    }

    for package_dir in &package_dirs {
        if let Some(catalog) = cached_catalog(package_dir)? {
            return Ok(catalog);
        }
    }

    Err(format!(
        "i18n! cannot find the translation resources of this crate: expected \
         `locales/{BASELINE_LOCALE}/*.ftl` next to its Cargo.toml, an `i18n-dir` in \
         `[package.metadata.kubo]` or an `i18n-dir` in `[workspace.metadata.kubo]`"
    ))
}

// Caché del proceso: carpeta del crate → recursos `en` (o `None` si ese crate
// no tiene carpeta de recursos).
//
// - `OnceLock` crea el valor la primera vez que se pide y después devuelve
//   siempre el mismo; sirve para variables `static` que no se pueden crear en
//   tiempo de compilación.
// - `Mutex` deja que solo un hilo a la vez lea o cambie el mapa (el compilador
//   puede ejecutar macros desde varios hilos).
// - `Arc` es un puntero compartido: cada llamada se lleva una copia barata del
//   puntero en lugar de copiar los mensajes.
//
// Un proceso de rustc compila un solo crate, así que normalmente el mapa tiene
// una entrada. Los servidores de macros de los editores (rust-analyzer) viven
// más tiempo: allí un cambio en un `.ftl` no se ve hasta que se reinician.
type Cache = Mutex<HashMap<PathBuf, Option<Arc<EnglishCatalog>>>>;
static CACHE: OnceLock<Cache> = OnceLock::new();

fn cached_catalog(package_dir: &Path) -> Result<Option<Arc<EnglishCatalog>>, String> {
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    // `lock` solo falla si otro hilo entró en pánico con el cerrojo tomado; el
    // mapa sigue siendo válido, así que se recupera con `into_inner`.
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(found) = cache.get(package_dir) {
        return Ok(found.clone());
    }

    let resource_dir = find_resource_dir(package_dir).map_err(|error| error.to_string())?;
    let catalog = resource_dir.map(|dir| Arc::new(load_catalog(package_dir, &dir)));
    cache.insert(package_dir.to_path_buf(), catalog.clone());
    Ok(catalog)
}

fn load_catalog(package_dir: &Path, resource_dir: &ResourceDir) -> EnglishCatalog {
    let english_dir = resource_dir.path.join(BASELINE_LOCALE);
    EnglishCatalog {
        display_dir: relative_display(package_dir, &english_dir),
        resources: load_locale(&resource_dir.path, BASELINE_LOCALE),
    }
}

/// Carpeta del crate que contiene `file`: la primera carpeta, subiendo desde
/// el archivo, que tiene un `Cargo.toml`.
fn package_dir_of(file: &Path) -> Option<PathBuf> {
    // Las rutas relativas de los spans son relativas a la carpeta en la que se
    // ejecuta el compilador, que es la carpeta actual de este proceso.
    let file = if file.is_absolute() {
        file.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(file)
    };
    let start = file.parent()?;
    start
        .ancestors()
        .find(|dir| dir.join("Cargo.toml").is_file())
        .map(Path::to_path_buf)
}

/// `path` relativa a la carpeta más cercana del crate (el propio crate o una
/// carpeta superior, como la raíz del workspace) que la contiene, con `/`.
fn relative_display(package_dir: &Path, path: &Path) -> String {
    for base in package_dir.ancestors() {
        if let Ok(relative) = path.strip_prefix(base) {
            let parts: Vec<String> = relative
                .components()
                .filter_map(|component| match component {
                    Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                    _ => None,
                })
                .collect();
            return parts.join("/");
        }
    }
    path.display().to_string()
}

fn file_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_paths_relative_to_the_crate_or_workspace() {
        let package = Path::new("/work/kubo-core/crates/kubo-shell");
        let own = Path::new("/work/kubo-core/crates/kubo-shell/locales/en");
        let workspace = Path::new("/work/kubo-core/locales/en");
        assert_eq!(relative_display(package, own), "locales/en");
        assert_eq!(relative_display(package, workspace), "locales/en");
    }
}
