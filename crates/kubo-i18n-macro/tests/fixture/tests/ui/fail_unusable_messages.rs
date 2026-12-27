//! Un mensaje vacío o una entrada inválida en `en` tampoco valen.

use kubo_i18n_macro_fixture::i18n;

fn main() {
    let _empty = i18n!("empty-message");
    let _broken = i18n!("broken", count = 1);
}
