# kubo-plugin-api

Plugin_API de [Kubo](https://github.com/GaLoooL/kubo): todo lo que comparten Kubo_Core y los plugins. Los plugins dependen solo de este repositorio, y este repositorio no depende de `kubo-core`.

## Contenido

| Carpeta | Contenido |
|---|---|
| `crates/kubo-types` | Tipos compartidos: `Owner`, `PluginId`, `PanelInstanceId`, `TranslationKey`, `Locale`, `LocalizableText`, `DisplayText`, `Value`, `TextPosition` |
| `crates/kubo-manifest` | Manifest_Parser y Manifest_Printer del Plugin_Manifest (en desarrollo) |
| `crates/kubo-build-check` | Comprobación de traducciones al compilar: análisis de los `.ftl`, escáner de usos de `i18n!`, informe del English_Baseline y salida para Cargo (la comprobación del manifiesto, en desarrollo) |
| `crates/kubo-i18n-macro` | Macro procedural de `i18n!`; `tests/fixture` es su crate de prueba |
| `crates/kubo-plugin-sdk` | Plugin_SDK para escribir plugins en Rust (en desarrollo) |
| `crates/cargo-kubo-i18n` | I18n_Check_Tool: `cargo kubo-i18n check` comprueba las traducciones del repositorio del núcleo y de los Plugin_Crates (la lectura del Plugin_Manifest, en desarrollo); uso en su [README](crates/cargo-kubo-i18n/README.md) |
| `wit/` | Paquete WIT `kubo:plugin` (en desarrollo) |
| `tests/` | Plugin_Crates de prueba (en desarrollo) |

Todos los crates comparten la versión del workspace (0.1.0), que es también la API_Version. Los cambios entre versiones están en [CHANGELOG.md](CHANGELOG.md).

## Requisitos

- [rustup](https://rustup.rs/). El archivo `rust-toolchain.toml` fija Rust 1.100.1 con `rustfmt`, `clippy` y el target `wasm32-wasip2`; rustup los descarga la primera vez que se ejecuta `cargo` en esta carpeta.
- En Windows, la toolchain `stable-x86_64-pc-windows-msvc` y Visual Studio Build Tools con el compilador de C++ (MSVC).

## Comandos

Desde la raíz de este repositorio:

```powershell
cargo build                                   # compilar
cargo test                                    # pruebas
cargo fmt --check                             # formato
cargo clippy --all-targets -- -D warnings     # lints sin avisos
```

## Uso desde kubo-core

`kubo-core` depende de estos crates por git con la etiqueta de la versión (`tag = "v0.1.0"`). Para compilar `kubo-core` contra una copia local de este repositorio, la raíz del espacio de trabajo tiene un `.cargo/config.toml` no versionado con un `[patch]`; el README de `kubo-core` lo describe.
