//! Análisis de la entrada de `i18n_impl!`: `<ruta>; "clave", nombre = valor, …`.

use proc_macro2::{TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, LitStr, Token};

/// Entrada de la macro ya analizada.
pub(crate) struct MacroInput {
    /// Ruta del crate que reexporta `i18n!` (lo que valía `$crate`).
    pub(crate) krate: TokenStream,
    /// Literal de la clave, con su span para los errores.
    pub(crate) key: LitStr,
    /// Message_Arguments en el orden en que se escribieron.
    pub(crate) args: Vec<Argument>,
}

/// Un Message_Argument: `nombre = expresión`.
pub(crate) struct Argument {
    pub(crate) name: Ident,
    pub(crate) value: Expr,
}

// `Parse` es el trait de `syn` para los tipos que se pueden leer de un flujo
// de tokens; `ParseStream` es ese flujo, que avanza a medida que se lee.
impl Parse for MacroInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let krate = parse_crate_path(input)?;
        let key = parse_key(input)?;
        let args = parse_arguments(input)?;
        Ok(Self { krate, key, args })
    }
}

/// Lee los tokens hasta el `;` que pone el `macro_rules!` público.
fn parse_crate_path(input: ParseStream) -> syn::Result<TokenStream> {
    let mut krate = TokenStream::new();
    while !input.peek(Token![;]) {
        if input.is_empty() {
            return Err(input.error(
                "i18n_impl! is internal: use the i18n! macro of kubo-i18n or kubo-plugin-sdk",
            ));
        }
        // `?` devuelve el error al que llamó si `parse` falla.
        let token: TokenTree = input.parse()?;
        krate.extend([token]);
    }
    input.parse::<Token![;]>()?;
    Ok(krate)
}

/// Lee la clave, que tiene que ser un literal de cadena (R31.12, R37.14).
fn parse_key(input: ParseStream) -> syn::Result<LitStr> {
    if input.is_empty() {
        return Err(input.error("i18n! needs a translation key: i18n!(\"key\")"));
    }
    if input.peek(LitStr) {
        return input.parse();
    }
    // Se lee la expresión entera para que el error señale todo lo que se
    // escribió en lugar de la clave, no solo su primer token.
    let expression: Expr = input.parse()?;
    Err(syn::Error::new_spanned(
        expression,
        "the translation key of i18n! must be a string literal, such as i18n!(\"save\"); \
         to choose a text at run time, map each value to its own literal key",
    ))
}

/// Lee `, nombre = expresión` repetido, con una coma final opcional.
fn parse_arguments(input: ParseStream) -> syn::Result<Vec<Argument>> {
    let mut args: Vec<Argument> = Vec::new();
    while !input.is_empty() {
        input.parse::<Token![,]>()?;
        if input.is_empty() {
            break;
        }
        // `parse_any` acepta también palabras reservadas (`type = …`), que en
        // Fluent son nombres de variable normales. `unraw` quita el `r#` de
        // `r#type`.
        let name = Ident::parse_any(input)?.unraw();
        if !input.peek(Token![=]) {
            return Err(syn::Error::new(
                name.span(),
                "i18n! arguments must be named, such as i18n!(\"greeting\", name = user)",
            ));
        }
        input.parse::<Token![=]>()?;
        let value: Expr = input.parse()?;

        if args.iter().any(|arg| arg.name == name) {
            return Err(syn::Error::new(
                name.span(),
                format!("the argument `{name}` is given more than once"),
            ));
        }
        args.push(Argument { name, value });
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> syn::Result<MacroInput> {
        syn::parse_str::<MacroInput>(text)
    }

    #[test]
    fn reads_path_key_and_arguments() {
        let input = parse("::kubo_i18n; \"greeting\", name = user.name(), r#type = 3,")
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(input.krate.to_string(), ":: kubo_i18n");
        assert_eq!(input.key.value(), "greeting");
        let names: Vec<_> = input.args.iter().map(|a| a.name.to_string()).collect();
        assert_eq!(names, ["name", "type"]);
    }

    #[test]
    fn rejects_non_literal_keys() {
        let error = parse("krate; KEY").err().expect("must fail");
        assert!(error.to_string().contains("string literal"));
    }

    #[test]
    fn rejects_positional_and_repeated_arguments() {
        assert!(parse("krate; \"a\", value").is_err());
        let error = parse("krate; \"a\", n = 1, n = 2")
            .err()
            .expect("must fail");
        assert!(error.to_string().contains("more than once"));
    }
}
