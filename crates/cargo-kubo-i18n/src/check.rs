//! Comprobación del English_Baseline de un [`Project`] ([`analyze`]).
//!
//! Usa las mismas funciones y las mismas entradas que el script de compilación
//! correspondiente, para que la herramienta y la compilación encuentren las
//! mismas claves ausentes (R42.9):
//!
//! - Núcleo: igual que el `build.rs` de `kubo-app`, con `i18n-dir` y `sources`
//!   de `[workspace.metadata.kubo]`.
//! - Plugin_Crate: el código de `src` y la carpeta de recursos que encuentra
//!   `find_resource_dir` (la misma que usa la macro `i18n!`).
//!
//! Pendiente para la tarea 6.10, cuando exista `kubo_manifest::parse_manifest`:
//! leer el Plugin_Manifest (Translation_Key_References y carpetas de
//! Language_Packs que se excluyen) y terminar con código 2 si no se puede
//! analizar (R42.8, R42.10). Hasta entonces un Plugin_Crate se comprueba sin
//! Translation_Key_References.

use std::path::PathBuf;

use kubo_build_check::{Report, ScanError, baseline_report, load_locales, scan_sources};

use crate::project::Project;

/// Escanea el código, lee los Translation_Resources y devuelve el informe.
pub(crate) fn analyze(project: &Project) -> Result<Report, ScanError> {
    let (sources, resource_dir) = inputs(project);
    let uses = scan_sources(&sources)?;
    let locales = load_locales(&resource_dir, &[]);
    Ok(baseline_report(&uses, &[], &locales))
}

/// Patrones de código y carpeta de recursos de un proyecto.
fn inputs(project: &Project) -> (Vec<PathBuf>, PathBuf) {
    match project {
        Project::Core {
            i18n_dir, sources, ..
        } => (sources.clone(), i18n_dir.clone()),
        Project::Plugin { root, resources } => {
            // Sin recursos se usa `locales/`, que es donde se esperan: si el
            // crate usa `i18n!`, el informe dirá que falta `locales/en`.
            let resource_dir = match resources {
                Some(found) => found.path.clone(),
                None => root.join("locales"),
            };
            (vec![root.join("src")], resource_dir)
        }
    }
}
