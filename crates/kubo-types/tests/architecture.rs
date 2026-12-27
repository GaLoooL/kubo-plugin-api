//! Prueba de arquitectura de dependencias del workspace `kubo-plugin-api` (R1.5).
//!
//! La Plugin_API la usan tanto el núcleo como los plugins, así que no puede
//! depender de ningún crate de `kubo-core`: si lo hiciera, cada plugin
//! arrastraría código del host y los dos repositorios dependerían el uno del
//! otro.
//!
//! La prueba vive en `kubo-types` porque es el crate base del workspace (los
//! demás dependen de él) y el que el diseño describe "sin dependencias de
//! host". Aun así comprueba todos los paquetes del workspace, no solo este.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// Los 12 crates del workspace `kubo-core`.
const KUBO_CORE_CRATES: [&str; 12] = [
    "kubo-ui",
    "kubo-text",
    "kubo-native",
    "kubo-theme",
    "kubo-i18n",
    "kubo-runtime",
    "kubo-components",
    "kubo-dock",
    "kubo-shell",
    "kubo-plugin-host",
    "kubo-app",
    "kubo-harness",
];

#[test]
fn plugin_api_does_not_depend_on_kubo_core() {
    let metadata = cargo_metadata();
    let names_by_id = package_names_by_id(&metadata);

    // Cada nodo del grafo resuelto es un paquete con sus dependencias de
    // cualquier tipo (normales, de compilación y de desarrollo). Recorrer todos
    // los nodos, y no solo los del workspace, detecta también las dependencias
    // indirectas.
    let mut violations = Vec::new();
    for node in as_array(&metadata["resolve"]["nodes"]) {
        let package = package_name(&names_by_id, &node["id"]);
        for dependency in as_array(&node["deps"]) {
            let dependency_name = package_name(&names_by_id, &dependency["pkg"]);
            if KUBO_CORE_CRATES.contains(&dependency_name) {
                violations.push(format!("{package} -> {dependency_name}"));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "kubo-plugin-api must not depend on kubo-core crates (R1.5), found:\n  {}",
        violations.join("\n  ")
    );
}

/// Ejecuta `cargo metadata` en la carpeta del workspace y devuelve su JSON.
///
/// `--all-features` incluye en el grafo las dependencias opcionales, y al no
/// pasar `--filter-platform` aparecen las de todos los sistemas operativos.
fn cargo_metadata() -> Value {
    // Cargo pone en `CARGO` la ruta del `cargo` que ejecuta las pruebas; así se
    // usa la misma versión del toolchain y no hace falta que esté en el PATH.
    let cargo = std::env::var_os("CARGO").expect("CARGO is set by cargo when running tests");

    let output = Command::new(cargo)
        .current_dir(workspace_dir())
        .args(["metadata", "--format-version", "1", "--all-features"])
        .output()
        .expect("failed to run `cargo metadata`");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "`cargo metadata` failed with {}:\n{stderr}",
        output.status
    );

    serde_json::from_slice(&output.stdout).expect("`cargo metadata` printed invalid JSON")
}

/// Relaciona el identificador de cada paquete (por ejemplo
/// `path+file:///...#kubo-types@0.1.0`) con su nombre.
///
/// El grafo `resolve` solo usa identificadores; los nombres están en la lista
/// `packages`. Los `&str` del mapa apuntan dentro de `metadata`, así que el
/// mapa no puede usarse cuando `metadata` ya no exista.
fn package_names_by_id(metadata: &Value) -> HashMap<&str, &str> {
    let mut names = HashMap::new();
    for package in as_array(&metadata["packages"]) {
        let id = as_str(&package["id"]);
        let name = as_str(&package["name"]);
        names.insert(id, name);
    }
    names
}

/// Busca el nombre del paquete cuyo identificador es `id`.
///
/// El tiempo de vida `'a` dice que el nombre devuelto vive tanto como los
/// textos guardados en el mapa (los de `metadata`), no tanto como `id`.
fn package_name<'a>(names_by_id: &HashMap<&'a str, &'a str>, id: &Value) -> &'a str {
    let id = as_str(id);
    match names_by_id.get(id) {
        Some(name) => name,
        None => panic!("package id {id} from `resolve` is missing in `packages`"),
    }
}

/// Lee `value` como lista JSON o falla indicando que el formato no es el esperado.
fn as_array(value: &Value) -> &Vec<Value> {
    match value.as_array() {
        Some(array) => array,
        None => panic!("unexpected `cargo metadata` format: expected an array, got {value}"),
    }
}

/// Lee `value` como texto JSON o falla indicando que el formato no es el esperado.
fn as_str(value: &Value) -> &str {
    match value.as_str() {
        Some(text) => text,
        None => panic!("unexpected `cargo metadata` format: expected a string, got {value}"),
    }
}

/// Carpeta del workspace `kubo-plugin-api`.
///
/// `CARGO_MANIFEST_DIR` es la carpeta de `kubo-types` (`crates/kubo-types`); el
/// workspace está dos niveles por encima. `env!` es una macro que lee la
/// variable al compilar, así que no hay ninguna ruta escrita a mano (R1.8).
fn workspace_dir() -> PathBuf {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates_dir = crate_dir
        .parent()
        .expect("kubo-types lives in <workspace>/crates/kubo-types");
    let workspace = crates_dir
        .parent()
        .expect("kubo-types lives in <workspace>/crates/kubo-types");
    workspace.to_path_buf()
}
