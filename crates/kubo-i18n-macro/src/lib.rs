//! Macro procedural que hay detrás de `i18n!`.
//!
//! Todavía está vacío. En la tarea 3.16 contendrá `i18n_impl!`, que exige un
//! literal como clave, comprueba con `kubo-build-check` que la clave tiene un
//! mensaje no vacío en `en` y, si no, emite `compile_error!` con la posición
//! del literal. La macro pública `i18n!` la reexportan `kubo-i18n` (núcleo) y
//! `kubo-plugin-sdk` (plugins).
