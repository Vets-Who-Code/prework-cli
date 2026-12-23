use std::process::Command;

#[test]
fn default_output_is_human_readable() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .output()
        .expect("failed to execute vwc binary");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");

    assert!(stdout.contains("[PASS] Sample check"));
    assert!(stdout.contains("Sample check passed successfully."));
}

#[test]
fn json_flag_produces_valid_json() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .arg("--json")
        .output()
        .expect("failed to execute vwc binary with --json");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("Invalid JSON output");

    assert_eq!(json["name"], "Sample check");
    assert_eq!(json["passed"], true);
    assert_eq!(json["message"], "Sample check passed successfully.");
    assert_eq!(json.get("fix_hint"), Some(&serde_json::Value::Null));
}

#[test]
fn help_displays_json_flag() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .arg("--help")
        .output()
        .expect("failed to execute vwc binary with --help");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");

    assert!(stdout.contains("--json"));
}

#[test]
fn version_displays_correct_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .arg("--version")
        .output()
        .expect("failed to execute vwc binary with --version");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");

    assert_eq!(stdout.trim(), format!("vwc {}", env!("CARGO_PKG_VERSION")));
}
