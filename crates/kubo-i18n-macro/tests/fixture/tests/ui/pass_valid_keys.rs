//! Claves con mensaje no vacío en `en`, con y sin argumentos: compila.

use kubo_i18n_macro_fixture::i18n;

fn main() {
    let _save = i18n!("save");
    let _greeting = i18n!("greeting", name = "Ada");
    let _files = kubo_i18n_macro_fixture::i18n!("files-count", count = 3_u32,);
}
