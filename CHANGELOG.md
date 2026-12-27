# Registro de cambios

Cada versión de la Plugin_API (API_Version) se publica con la misma versión en el paquete WIT, en todos los crates de este repositorio y en una etiqueta git (`v0.1.0`, …). Esta lista describe los cambios entre versiones y marca con **INCOMPATIBLE** los que rompen plugins existentes.

## 0.1.0 (sin publicar)

Primera versión. Todavía en desarrollo; la etiqueta `v0.1.0` se crea cuando esté completa.

- `kubo-types`: `Owner`, `PluginId`, `PanelInstanceId`, `TranslationKey`, `Locale`, `LocalizableText`, `DisplayText` y `Value`.
- `kubo-types`: conversiones `From` de los tipos básicos de Rust a `Value`.
- `kubo-types`: `TextPosition`, línea y columna de un desplazamiento en bytes de un texto.
- `kubo-build-check`: `load_locales`, `load_locale`, `scan_sources`, `baseline_report`, `emit_cargo`, `find_resource_dir` y `find_workspace`.
- `kubo-i18n-macro`: macro procedural `i18n_impl!`, que hay detrás de `i18n!`.
- `cargo-kubo-i18n`: `cargo kubo-i18n check [--path <dir>]` comprueba el English_Baseline del repositorio del núcleo o de un Plugin_Crate con las mismas funciones que los `build.rs`; sale con 0 si se cumple y con 1 si no.
- Esqueletos de `kubo-manifest` y `kubo-plugin-sdk`.
