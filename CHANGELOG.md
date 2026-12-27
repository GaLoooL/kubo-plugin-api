# Registro de cambios

Cada versión de la Plugin_API (API_Version) se publica con la misma versión en el paquete WIT, en todos los crates de este repositorio y en una etiqueta git (`v0.1.0`, …). Esta lista describe los cambios entre versiones y marca con **INCOMPATIBLE** los que rompen plugins existentes.

## 0.1.0 (sin publicar)

Primera versión. Todavía en desarrollo; la etiqueta `v0.1.0` se crea cuando esté completa.

- `kubo-types`: `Owner`, `PluginId`, `PanelInstanceId`, `TranslationKey`, `Locale`, `LocalizableText`, `DisplayText` y `Value`.
- `kubo-types`: conversiones `From` de los tipos básicos de Rust a `Value`.
- `kubo-build-check`: `load_locales`, `load_locale`, `scan_sources`, `baseline_report`, `emit_cargo`, `find_resource_dir` y `find_workspace`.
- `kubo-i18n-macro`: macro procedural `i18n_impl!`, que hay detrás de `i18n!`.
- Esqueletos de `kubo-manifest`, `kubo-plugin-sdk` y `cargo-kubo-i18n`.
