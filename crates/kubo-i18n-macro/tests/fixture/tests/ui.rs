//! Pruebas de compilación de `i18n!` con `trybuild` (R31.12, R31.15).
//!
//! # Qué es `trybuild`
//!
//! Una prueba normal solo puede comprobar código que compila. Para probar que
//! la macro *rechaza* un uso hay que compilar ese uso y mirar el error, y eso
//! es lo que hace `trybuild`: compila cada archivo de `tests/ui/` como un
//! programa aparte (dentro de un crate que genera en `target/tests/`, con este
//! crate de prueba como dependencia) y comprueba el resultado.
//!
//! - `pass_*.rs` tienen que compilar y ejecutarse sin error.
//! - `fail_*.rs` tienen que fallar al compilar, y la salida de error de rustc
//!   tiene que ser igual, línea a línea, a la del archivo `.stderr` con el
//!   mismo nombre. Así se comprueba el texto del error y también su span: las
//!   líneas `-->` y `^^^` muestran el archivo, la línea y la columna que señala
//!   rustc, que deben ser las del literal de la clave.
//!
//! `trybuild` escribe en los `.stderr` las rutas relativas a este crate
//! (`tests/ui/…`), así que no contienen rutas del equipo.
//!
//! # Cambiar un mensaje de error
//!
//! Si un mensaje cambia a propósito, se vuelven a generar los `.stderr` con
//! la variable de entorno `TRYBUILD=overwrite` (en PowerShell:
//! `$env:TRYBUILD = "overwrite"; cargo test -p kubo-i18n-macro-fixture --test ui`)
//! y se revisa el resultado con `git diff` antes de confirmarlo.
//!
//! Los `.stderr` dependen del formato de los errores de rustc, que puede
//! cambiar entre versiones: si una versión nueva del compilador solo cambia
//! el formato, también se regeneran.

#[test]
fn i18n_compile_errors() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass_*.rs");
    cases.compile_fail("tests/ui/fail_*.rs");
    // Los casos se compilan y comprueban al salir de la función, cuando se
    // destruye `cases`.
}
