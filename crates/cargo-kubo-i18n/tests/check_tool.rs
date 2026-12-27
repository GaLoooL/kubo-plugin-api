//! Pruebas de la I18n_Check_Tool: ejecutan el binario `cargo-kubo-i18n` sobre
//! proyectos escritos en carpetas temporales y comprueban su salida y su
//! código de salida (R42.3 a R42.8).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Ruta del binario que Cargo compila para estas pruebas.
const BIN: &str = env!("CARGO_BIN_EXE_cargo-kubo-i18n");

/// Resultado de una ejecución de la herramienta.
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

/// Ejecuta la herramienta con `args` en la carpeta `cwd`.
fn run(cwd: &Path, args: &[&str]) -> Run {
    let output = Command::new(BIN)
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("the tool runs");
    Run {
        code: output.status.code().expect("the tool exits with a code"),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("file has a parent")).expect("create dir");
    fs::write(path, text).expect("write file");
}

/// `a/b/c` con el separador del sistema, como lo muestra la herramienta.
fn native(relative: &str) -> String {
    let path: PathBuf = relative.split('/').collect();
    path.display().to_string()
}

/// Repositorio parecido a `kubo-core`: workspace con `[workspace.metadata.kubo]`
/// y un crate `crates/a` cuyo `src/lib.rs` es `source`.
fn core_repo(root: &Path, source: &str) {
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.metadata.kubo]\n\
         i18n-dir = \"locales\"\nsources = [\"crates/*/src\"]\n",
    );
    write(
        root,
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\n",
    );
    write(root, "crates/a/src/lib.rs", source);
}

fn plugin_crate(root: &Path, extra_manifest: &str, source: &str) {
    write(
        root,
        "Cargo.toml",
        &format!("[package]\nname = \"hello\"\nversion = \"0.1.0\"\n{extra_manifest}"),
    );
    write(root, "kubo-plugin.toml", "id = \"example.hello\"\n");
    write(root, "src/lib.rs", source);
}

#[test]
fn core_that_meets_the_baseline_exits_with_0_and_shows_warnings() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    core_repo(root, "fn f() {\n    i18n!(\"save\");\n}\n");
    write(root, "locales/en/main.ftl", "save = Save\nopen = Open\n");
    write(root, "locales/es-ES/main.ftl", "save = Guardar\n");

    // Como lo llama Cargo: el primer argumento repite el subcomando.
    let result = run(root, &["kubo-i18n", "check"]);
    assert_eq!(result.code, 0, "{}{}", result.stdout, result.stderr);
    assert!(
        result.stdout.contains("Kubo core repository"),
        "{}",
        result.stdout
    );
    assert!(!result.stdout.contains("Locale `en`"), "{}", result.stdout);
    let expected = format!(
        "Locale `es-ES`:\n  warning: missing in `es-ES`: `open` (defined in `en` at {}:2)\n",
        native("locales/en/main.ftl")
    );
    assert!(result.stdout.contains(&expected), "{}", result.stdout);
    assert!(
        result
            .stdout
            .ends_with("OK: the English baseline is met (1 warning).\n"),
        "{}",
        result.stdout
    );
}

#[test]
fn keys_missing_in_english_are_errors_with_their_origin() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path().join("kubo-core");
    core_repo(&root, "fn f() {\n\n    i18n!(\"missing\");\n}\n");
    write(&root, "locales/en/main.ftl", "save = Save\n");
    write(
        &root,
        "locales/es-ES/main.ftl",
        "save = Guardar\nonly-es = Solo\n",
    );

    // Desde otra carpeta, con `--path`.
    let result = run(temp.path(), &["kubo-i18n", "check", "--path", "kubo-core"]);
    assert_eq!(result.code, 1, "{}{}", result.stdout, result.stderr);
    let missing = format!(
        "  error: missing in `en`: `missing` (used at {}:3)\n",
        native("crates/a/src/lib.rs")
    );
    let only_es = format!(
        "  error: missing in `en`: `only-es` (defined in `es-ES` at {}:2)\n",
        native("locales/es-ES/main.ftl")
    );
    assert!(
        result.stdout.contains("Locale `en`:\n"),
        "{}",
        result.stdout
    );
    assert!(result.stdout.contains(&missing), "{}", result.stdout);
    assert!(result.stdout.contains(&only_es), "{}", result.stdout);
    assert!(
        result.stdout.contains(
            "FAILED: the English baseline is not met: 2 keys are missing in `en` (0 warnings)."
        ),
        "{}",
        result.stdout
    );
}

#[test]
fn invalid_entries_show_file_line_and_cause_without_failing() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    core_repo(root, "fn f() { i18n!(\"save\"); }\n");
    write(
        root,
        "locales/en/main.ftl",
        "save = Save\nbroken = { $n ->\n    [one] One\n}\n",
    );

    let result = run(root, &["check"]);
    assert_eq!(result.code, 0, "{}{}", result.stdout, result.stderr);
    assert!(
        result
            .stdout
            .contains("Problems in the translation resources:\n  warning: "),
        "{}",
        result.stdout
    );
    let file = format!("{}:", native("locales/en/main.ftl"));
    assert!(result.stdout.contains(&file), "{}", result.stdout);
    assert!(
        result
            .stdout
            .contains("invalid Fluent entry `broken` was ignored: "),
        "{}",
        result.stdout
    );
}

#[test]
fn a_member_crate_of_the_core_checks_the_whole_core() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    core_repo(root, "fn f() { i18n!(\"missing\"); }\n");
    write(root, "locales/en/main.ftl", "save = Save\n");

    let result = run(&root.join("crates").join("a"), &["kubo-i18n", "check"]);
    assert_eq!(result.code, 1, "{}{}", result.stdout, result.stderr);
    let heading = format!(
        "Checking the translations of the Kubo core repository in {}\n",
        root.display()
    );
    assert!(result.stdout.starts_with(&heading), "{}", result.stdout);
    assert!(result.stdout.contains("`missing`"), "{}", result.stdout);
}

#[test]
fn a_plugin_without_translation_exits_with_0_and_says_so() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    plugin_crate(root, "", "pub fn f() {}\n");

    let result = run(root, &["kubo-i18n", "check"]);
    assert_eq!(result.code, 0, "{}{}", result.stdout, result.stderr);
    assert!(result.stdout.contains("plugin crate"), "{}", result.stdout);
    assert!(
        result.stdout.contains("does not use translation"),
        "{}",
        result.stdout
    );
    assert!(!result.stdout.contains("error"), "{}", result.stdout);
    assert!(!result.stdout.contains("warning"), "{}", result.stdout);
}

#[test]
fn a_plugin_without_english_resources_fails_and_names_the_expected_folder() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    plugin_crate(root, "", "fn f() { i18n!(\"hello\"); }\n");
    write(root, "locales/es-ES/main.ftl", "hello = Hola\n");

    let result = run(root, &["kubo-i18n", "check"]);
    assert_eq!(result.code, 1, "{}{}", result.stdout, result.stderr);
    let expected = format!(
        "  error: missing `en` translation resources: expected .ftl files in {}\n",
        native("locales/en")
    );
    assert!(result.stdout.contains(&expected), "{}", result.stdout);
    assert!(
        result.stdout.contains("`hello` (used at "),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains(
            "FAILED: the English baseline is not met: the `en` translation resources are \
             missing and 1 key is needed"
        ),
        "{}",
        result.stdout
    );
}

#[test]
fn a_plugin_uses_the_folder_of_its_package_metadata() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    plugin_crate(
        root,
        "\n[package.metadata.kubo]\ni18n-dir = \"i18n\"\n",
        "fn f() { i18n!(\"hello\"); }\n",
    );
    write(root, "i18n/en/main.ftl", "hello = Hello\nbye = Bye\n");
    write(root, "i18n/es-ES/main.ftl", "hello = Hola\n");

    let result = run(root, &["kubo-i18n", "check"]);
    assert_eq!(result.code, 0, "{}{}", result.stdout, result.stderr);
    let expected = format!(
        "  warning: missing in `es-ES`: `bye` (defined in `en` at {}:2)\n",
        native("i18n/en/main.ftl")
    );
    assert!(result.stdout.contains(&expected), "{}", result.stdout);
}

#[test]
fn wrong_arguments_show_the_usage_and_exit_with_1() {
    let temp = tempfile::tempdir().expect("temp dir");
    let result = run(temp.path(), &["kubo-i18n", "check", "--verbose"]);
    assert_eq!(result.code, 1);
    assert!(
        result
            .stderr
            .starts_with("error: unexpected argument `--verbose`"),
        "{}",
        result.stderr
    );
    assert!(result.stderr.contains("Usage: cargo kubo-i18n check"));
    assert!(result.stdout.is_empty());
}

#[test]
fn help_exits_with_0() {
    let temp = tempfile::tempdir().expect("temp dir");
    let result = run(temp.path(), &["kubo-i18n", "--help"]);
    assert_eq!(result.code, 0);
    assert!(
        result
            .stdout
            .contains("Usage: cargo kubo-i18n check [--path <dir>]")
    );
}

#[test]
fn a_folder_without_cargo_toml_is_an_error() {
    let temp = tempfile::tempdir().expect("temp dir");
    let result = run(temp.path(), &["kubo-i18n", "check"]);
    assert_eq!(result.code, 1);
    assert!(
        result.stderr.contains("has no Cargo.toml"),
        "{}",
        result.stderr
    );
}
