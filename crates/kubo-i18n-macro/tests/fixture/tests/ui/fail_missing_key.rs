//! Una clave sin mensaje en `en` es un error en el literal (R31.15).

use kubo_i18n_macro_fixture::i18n;

fn main() {
    let _text = i18n!("missing-key");
}
