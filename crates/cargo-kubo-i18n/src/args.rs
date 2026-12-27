//! Análisis de los argumentos de la línea de órdenes.
//!
//! Cargo ejecuta los subcomandos externos como `cargo-kubo-i18n kubo-i18n
//! check …`: repite el nombre del subcomando como primer argumento. Por eso se
//! acepta tanto `cargo kubo-i18n check` como `cargo-kubo-i18n check`.
//!
//! Hay pocas opciones, así que se analizan a mano en lugar de usar una
//! biblioteca de argumentos.

use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

/// Texto de ayuda (para desarrolladores, en inglés).
pub(crate) const USAGE: &str = "\
Check the translations of a Kubo plugin crate or of the Kubo core repository.

Usage: cargo kubo-i18n check [--path <dir>]

Options:
  --path <dir>  Folder to check (default: the current folder). It can be the
                root of a plugin crate or of the kubo-core repository.
  -h, --help    Show this help.

Exit codes:
  0  the English baseline is met (there may be warnings for other locales)
  1  keys are missing in `en`, or the check could not run";

/// Nombre del subcomando que Cargo repite como primer argumento.
const SUBCOMMAND: &str = "kubo-i18n";

/// Qué pidió el usuario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Command {
    /// `check [--path <dir>]`. Sin `--path` se comprueba la carpeta actual.
    Check {
        /// Carpeta indicada con `--path`.
        path: Option<PathBuf>,
    },
    /// `help`, `-h` o `--help`.
    Help,
}

/// Argumentos que no se entienden. El texto explica qué falla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UsageError(pub(crate) String);

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Analiza los argumentos, sin el nombre del programa.
///
/// `impl IntoIterator<Item = OsString>` acepta cualquier cosa que se pueda
/// recorrer dando `OsString`: `std::env::args_os().skip(1)` en el programa o
/// un `Vec` en las pruebas. Se usa `OsString` y no `String` para no rechazar
/// rutas que no son UTF-8 válido.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut args = args.into_iter().peekable();
    if args.peek().is_some_and(|first| first == SUBCOMMAND) {
        args.next();
    }

    let Some(command) = args.next() else {
        return Err(UsageError("missing command: expected `check`".to_owned()));
    };
    match command.to_str() {
        Some("check") => parse_check(args),
        Some("help" | "-h" | "--help") => Ok(Command::Help),
        _ => Err(UsageError(format!(
            "unknown command `{}`: expected `check`",
            command.to_string_lossy()
        ))),
    }
}

/// Analiza las opciones de `check`.
fn parse_check(mut args: impl Iterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut path: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        let value = match arg.to_str() {
            Some("-h" | "--help") => return Ok(Command::Help),
            Some("--path") => match args.next() {
                Some(value) => value,
                None => return Err(UsageError("`--path` needs a folder".to_owned())),
            },
            Some(text) if text.starts_with("--path=") => OsString::from(&text["--path=".len()..]),
            _ => {
                return Err(UsageError(format!(
                    "unexpected argument `{}`",
                    arg.to_string_lossy()
                )));
            }
        };
        if value.is_empty() {
            return Err(UsageError("`--path` needs a folder".to_owned()));
        }
        if path.is_some() {
            return Err(UsageError("`--path` can only be given once".to_owned()));
        }
        path = Some(PathBuf::from(value));
    }
    Ok(Command::Check { path })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Result<Command, UsageError> {
        parse(args.iter().map(OsString::from))
    }

    fn check(path: Option<&str>) -> Result<Command, UsageError> {
        Ok(Command::Check {
            path: path.map(PathBuf::from),
        })
    }

    #[test]
    fn accepts_the_cargo_form_and_the_direct_form() {
        assert_eq!(parse_strs(&["kubo-i18n", "check"]), check(None));
        assert_eq!(parse_strs(&["check"]), check(None));
    }

    #[test]
    fn reads_the_path_in_both_spellings() {
        assert_eq!(
            parse_strs(&["kubo-i18n", "check", "--path", "my plugin"]),
            check(Some("my plugin"))
        );
        assert_eq!(parse_strs(&["check", "--path=dir"]), check(Some("dir")));
    }

    #[test]
    fn help() {
        assert_eq!(parse_strs(&["kubo-i18n", "--help"]), Ok(Command::Help));
        assert_eq!(parse_strs(&["help"]), Ok(Command::Help));
        assert_eq!(parse_strs(&["check", "-h"]), Ok(Command::Help));
    }

    #[test]
    fn rejects_wrong_arguments() {
        let errors = [
            parse_strs(&[]),
            parse_strs(&["kubo-i18n"]),
            parse_strs(&["kubo-i18n", "fix"]),
            parse_strs(&["check", "--path"]),
            parse_strs(&["check", "--path="]),
            parse_strs(&["check", "--path", "a", "--path", "b"]),
            parse_strs(&["check", "extra"]),
        ];
        for result in errors {
            assert!(result.is_err(), "{result:?}");
        }
        let message = parse_strs(&["check", "--verbose"]).unwrap_err().to_string();
        assert_eq!(message, "unexpected argument `--verbose`");
    }
}
