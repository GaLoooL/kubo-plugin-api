# cargo-kubo-i18n

I18n_Check_Tool de Kubo: comprueba, sin compilar, las traducciones de un
Plugin_Crate o del repositorio `kubo-core` (Requirement 42). Usa las mismas
funciones de `kubo-build-check` que los scripts de compilación, así que
encuentra las mismas claves ausentes.

## Instalación

Desde la raíz de `kubo-plugin-api`:

```text
cargo install --path crates/cargo-kubo-i18n
```

Cargo deja el binario `cargo-kubo-i18n` en su carpeta de binarios
(`~/.cargo/bin`), y a partir de ahí `cargo kubo-i18n` funciona en cualquier
carpeta. Para probarlo sin instalarlo:

```text
cargo run -p cargo-kubo-i18n -- kubo-i18n check --path ../kubo-core
```

## Uso

```text
cargo kubo-i18n check [--path <dir>]
```

Sin `--path` se comprueba la carpeta actual. La herramienta decide qué hay en
ella:

- **Repositorio del núcleo**: un workspace con `i18n-dir` en
  `[workspace.metadata.kubo]`. Se escanean las carpetas de `sources` y se leen
  los recursos de `i18n-dir`, igual que el `build.rs` de `kubo-app`. Desde un
  crate del núcleo (`crates/kubo-app`) también se comprueba todo el núcleo.
- **Plugin_Crate**: hay `kubo-plugin.toml`, `[package.metadata.kubo] i18n-dir`
  o una carpeta `locales/`. Se escanea `src` y se leen los recursos que usaría
  la macro `i18n!`.

La salida agrupa las claves ausentes por Locale. Las que faltan en `en` son
errores; las que faltan en otros Locales, avisos. Las entradas inválidas de los
`.ftl` se muestran con archivo, línea, columna y causa.

## Códigos de salida

| Código | Significado |
|---|---|
| 0 | Se cumple el English_Baseline (puede haber avisos de otros Locales), o el crate no usa traducción |
| 1 | Faltan claves o recursos en `en`, o la comprobación no se pudo hacer (argumentos, `Cargo.toml` o código ilegibles) |
| 2 | Reservado: Plugin_Manifest que no se puede analizar. Llegará con `kubo-manifest` (tarea 6.10) |

Hasta la tarea 6.10 la herramienta no lee el Plugin_Manifest: no comprueba sus
Translation_Key_References ni excluye las carpetas de Language_Packs.
