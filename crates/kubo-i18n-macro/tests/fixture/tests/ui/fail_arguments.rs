//! Los argumentos tienen que tener nombre y no repetirse.

use kubo_i18n_macro_fixture::i18n;

fn main() {
    let name = "Ada";
    let _positional = i18n!("greeting", name);
    let _repeated = i18n!("greeting", name = name, name = "Grace");
}
