//! Comprobación de la clave y generación del código de `i18n!`.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use kubo_types::TranslationKey;

use crate::input::MacroInput;
use crate::resources::{KeyStatus, english_catalog};

/// Comprueba la entrada y devuelve el código que sustituye a la llamada.
///
/// Los errores llevan el span del literal de la clave, así que rustc los
/// muestra con el archivo y la línea del uso (R31.15).
pub(crate) fn expand(input: &MacroInput) -> syn::Result<TokenStream> {
    let key = input.key.value();
    let key_span = input.key.span();

    if let Err(error) = TranslationKey::new(&key) {
        return Err(syn::Error::new(
            key_span,
            format!("`{key}` is not a valid translation key: {error}"),
        ));
    }

    // `unwrap` convierte el span de `proc-macro2` en el del compilador, que
    // sabe en qué archivo está el literal. Solo funciona dentro de una macro
    // procedural, que es donde se llama a esta función.
    let source_file = key_span.unwrap().local_file();
    let catalog =
        english_catalog(source_file).map_err(|message| syn::Error::new(key_span, message))?;
    if let KeyStatus::Missing(message) = catalog.status(&key) {
        return Err(syn::Error::new(key_span, message));
    }

    Ok(generate(input))
}

/// Genera la llamada a `LocalizableText::__from_macro`.
///
/// Se nombra todo con rutas completas (`::std::…` y la ruta del crate que
/// reexporta la macro) para que el código funcione aunque quien llama tenga
/// otros nombres importados o haya cambiado el preludio.
fn generate(input: &MacroInput) -> TokenStream {
    let krate = &input.krate;
    let key = &input.key;

    let args = input.args.iter().map(|arg| {
        let name = arg.name.to_string();
        let value = &arg.value;
        // `quote_spanned!` da a los tokens generados el span del argumento: si
        // su tipo no se puede convertir en `Value`, el error señala el argumento.
        quote_spanned! {value.span()=>
            (
                ::std::string::String::from(#name),
                #krate::__private::Value::from(#value),
            )
        }
    });

    // `#( … ),*` repite lo de dentro para cada elemento de `args`, separado
    // por comas.
    quote! {
        #krate::__private::LocalizableText::__from_macro(
            #krate::__private::owner(),
            #key,
            ::std::vec![ #( #args ),* ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_a_call_with_named_arguments() {
        let input: MacroInput =
            syn::parse_str("::kubo_i18n; \"greeting\", name = user").expect("valid input");
        let code = generate(&input).to_string();
        assert!(code.contains(":: kubo_i18n :: __private :: LocalizableText :: __from_macro"));
        assert!(code.contains(":: kubo_i18n :: __private :: owner ()"));
        assert!(code.contains("\"greeting\""));
        assert!(code.contains(":: std :: string :: String :: from (\"name\")"));
        assert!(code.contains(":: kubo_i18n :: __private :: Value :: from (user)"));
    }
}
