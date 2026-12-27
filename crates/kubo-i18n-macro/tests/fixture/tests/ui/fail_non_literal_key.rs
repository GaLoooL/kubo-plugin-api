//! La clave tiene que ser un literal: una constante no vale (R31.12, R37.14).

use kubo_i18n_macro_fixture::i18n;

const KEY: &str = "save";

fn main() {
    let _text = i18n!(KEY);
}
