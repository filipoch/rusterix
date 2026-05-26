use std::process::Command;

#[test]
fn cli_returns_exit_code_2_on_invalid_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_rusterix-codegen"))
        .arg("--unknown")
        .arg("value")
        .output()
        .expect("binary invocation should run");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(stderr.contains("rusterix-codegen:"));
    assert!(stderr.contains("unsupported argument"));
}

#[test]
fn cli_returns_exit_code_0_for_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_rusterix-codegen"))
        .arg("--help")
        .output()
        .expect("binary invocation should run");

    assert!(output.status.success());
}

#[cfg(unix)]
fn run_from_deleted_cwd(args: &[&str]) -> std::process::Output {
    Command::new("sh")
        .arg("-c")
        .arg(
            r#"tmp=$(mktemp -d)
cd "$tmp" || exit 1
(cd / && rmdir "$tmp") || exit 1
exec "$@"
"#,
        )
        .arg("sh")
        .arg(env!("CARGO_BIN_EXE_rusterix-codegen"))
        .args(args)
        .output()
        .expect("binary invocation from deleted cwd should run")
}

#[cfg(unix)]
#[test]
fn cli_returns_exit_code_0_for_help_from_deleted_cwd() {
    let output = run_from_deleted_cwd(&["--help"]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be UTF-8");
    assert!(stdout.contains("rusterix-codegen"));
    assert!(stdout.contains("USAGE:"));
}

#[cfg(unix)]
#[test]
fn cli_reports_argument_errors_from_deleted_cwd() {
    let output = run_from_deleted_cwd(&["--unknown", "value"]);

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert!(stderr.contains("rusterix-codegen:"));
    assert!(stderr.contains("unsupported argument"));
}
