use std::process::Command;

#[test]
fn doctor_help_displays_json_flag() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .args(["doctor", "--help"])
        .output()
        .expect("failed to execute vwc doctor --help");

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    assert!(stdout.contains("Check whether your machine is ready for prework"));
    assert!(stdout.contains("--json"));
}

#[test]
fn doctor_outputs_all_diagnostics_and_human_summary() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .arg("doctor")
        .output()
        .expect("failed to execute vwc doctor");

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    assert!(stdout.contains("Git installation"));
    assert!(stdout.contains("Git configuration"));
    assert!(stdout.contains("VS Code installation"));
    assert!(stdout.contains("GitHub authentication"));

    let summary = stdout.lines().last().expect("missing doctor summary");
    let summary = summary
        .strip_suffix(" passed")
        .expect("summary should end with `passed`");
    let (passed, total) = summary
        .split_once(" of ")
        .expect("summary should include passed and total counts");
    let passed = passed.parse::<usize>().expect("invalid passed count");
    let total = total.parse::<usize>().expect("invalid total count");
    assert!((4..=5).contains(&total));
    assert!(passed <= total);
    assert_eq!(output.status.success(), passed == total);
}

#[test]
fn doctor_json_flag_produces_valid_array() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .args(["doctor", "--json"])
        .output()
        .expect("failed to execute vwc doctor --json");

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    let json: serde_json::Value =
        serde_json::from_str(&stdout).expect("doctor output was not valid JSON");
    let results = json.as_array().expect("doctor JSON should be an array");

    assert!((4..=5).contains(&results.len()));
    assert_eq!(
        output.status.success(),
        results.iter().all(|result| result["passed"] == true)
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "Git installation")
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "Git configuration")
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "VS Code installation")
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "GitHub authentication")
    );
}

#[test]
fn doctor_reports_failed_checks_in_human_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .arg("doctor")
        .env("PATH", "")
        .output()
        .expect("failed to execute vwc doctor with an empty PATH");

    assert_eq!(output.status.code(), Some(1));

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    assert!(stdout.contains("✗ Git installation"));
    assert!(stdout.contains("Fix:"));
    assert!(stdout.contains("https://github.com/Vets-Who-Code/Prework/tree/master/tooling-guides"));
}

#[test]
fn doctor_continues_after_failed_checks() {
    let output = Command::new(env!("CARGO_BIN_EXE_vwc"))
        .args(["doctor", "--json"])
        .env("PATH", "")
        .output()
        .expect("failed to execute vwc doctor with an empty PATH");

    assert_eq!(output.status.code(), Some(1));

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    let results: serde_json::Value =
        serde_json::from_str(&stdout).expect("doctor output was not valid JSON");
    let results = results.as_array().expect("doctor JSON should be an array");
    assert!(results.iter().any(|result| result["passed"] == false));
    for result in results.iter().filter(|result| result["passed"] == false) {
        let fix_hint = result["fix_hint"]
            .as_str()
            .expect("failed diagnostic should include a string fix hint");
        assert!(!fix_hint.trim().is_empty());
        assert!(
            fix_hint
                .contains("https://github.com/Vets-Who-Code/Prework/tree/master/tooling-guides")
        );
    }
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "Git installation")
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "Git configuration")
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "VS Code installation")
    );
    assert!(
        results
            .iter()
            .any(|result| result["name"] == "GitHub authentication")
    );
}
