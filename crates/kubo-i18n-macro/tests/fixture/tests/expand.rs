//! Comprueba el `LocalizableText` que construye `i18n!` cuando la clave existe.
//!
//! Aquí la macro encuentra los recursos con `CARGO_MANIFEST_DIR`, que es la
//! carpeta de este crate de prueba (`locales/` está a su lado).

use kubo_i18n_macro_fixture::i18n;
use kubo_types::{Owner, Value};

#[test]
fn key_without_arguments() {
    let text = i18n!("save");
    assert_eq!(text.owner(), &Owner::Kubo);
    assert_eq!(text.key().as_str(), "save");
    assert!(text.args().is_empty());
}

#[test]
fn named_arguments_keep_their_order_and_values() {
    let name = String::from("Ada");
    let files = ["a.txt", "b.txt"];
    let text = i18n!("files-count", count = files.len(), r#type = &name,);
    assert_eq!(text.key().as_str(), "files-count");
    assert_eq!(
        text.args(),
        [
            ("count".to_owned(), Value::Int(2)),
            ("type".to_owned(), Value::String("Ada".to_owned())),
        ]
    );
}

#[test]
fn arguments_can_be_any_expression() {
    let text = i18n!("greeting", name = if true { "Ada" } else { "Grace" });
    assert_eq!(
        text.args(),
        [("name".to_owned(), Value::String("Ada".to_owned()))]
    );
}
