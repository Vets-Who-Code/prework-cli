// Imports
use crate::result::CheckResult;
use std::ffi::OsStr;
#[cfg(target_os = "macos")]
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

// Constants
const TOOLING_GUIDE: &str = "https://github.com/Vets-Who-Code/Prework/tree/master/tooling-guides";

// Git installation functions
pub fn check_git_installation() -> CheckResult {
    // Execute git --version.
    let execution = Command::new("git").arg("--version").output();
    evaluate_git_installation(execution)
}

fn evaluate_git_installation(execution: Result<Output, std::io::Error>) -> CheckResult {
    match execution {
        // Determine whether execution succeeded.
        Ok(output) if output.status.success() => CheckResult {
            name: String::from("Git installation"),
            passed: true,
            message: String::from("Git is installed."),
            fix_hint: None,
        },
        Ok(output) => CheckResult {
            // Return a passing or failing CheckResult.
            name: String::from("Git installation"),
            passed: false,
            message: format!("Git was found but exited with status {}.", output.status),
            fix_hint: Some(format!(
                "Verify that Git is installed correctly or reinstall it. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        Err(err) => CheckResult {
            name: String::from("Git installation"),
            passed: false,
            message: format!("Unable to execute Git: {err}"),
            fix_hint: Some(format!(
                "Install Git or check your PATH, then see the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
    }
}

// Git configuration functions
pub fn check_git_configuration() -> CheckResult {
    let name_execution = Command::new("git")
        .args(["config", "--global", "--get", "user.name"])
        .output();
    let email_execution = Command::new("git")
        .args(["config", "--global", "--get", "user.email"])
        .output();

    evaluate_git_configuration(name_execution, email_execution)
}

fn has_nonempty_config_value(execution: &Result<Output, std::io::Error>) -> bool {
    match execution {
        Ok(output) if output.status.success() => {
            !String::from_utf8_lossy(&output.stdout).trim().is_empty()
        }
        _ => false,
    }
}

fn evaluate_git_configuration(
    name_execution: Result<Output, std::io::Error>,
    email_execution: Result<Output, std::io::Error>,
) -> CheckResult {
    for (setting, execution) in [
        ("user.name", &name_execution),
        ("user.email", &email_execution),
    ] {
        if let Err(err) = execution {
            return CheckResult {
                name: String::from("Git configuration"),
                passed: false,
                message: format!("Unable to execute Git while reading {setting}: {err}"),
                fix_hint: Some(format!(
                    "Install Git or check that it is on PATH, then see the Vets Who Code tooling guides: {TOOLING_GUIDE}."
                )),
            };
        }
    }

    for (setting, execution) in [
        ("user.name", &name_execution),
        ("user.email", &email_execution),
    ] {
        if let Ok(output) = execution
            && !output.status.success()
            && output.status.code() != Some(1)
        {
            return CheckResult {
                name: String::from("Git configuration"),
                passed: false,
                message: format!(
                    "Git failed while reading {setting} with status {}.",
                    output.status
                ),
                fix_hint: Some(format!(
                    "Check the Git configuration command and Git installation, then see the Vets Who Code tooling guides: {TOOLING_GUIDE}."
                )),
            };
        }
    }

    let has_name = has_nonempty_config_value(&name_execution);
    let has_email = has_nonempty_config_value(&email_execution);

    match (has_name, has_email) {
        (true, true) => CheckResult {
            name: String::from("Git configuration"),
            passed: true,
            message: String::from("Git user.name and user.email are configured."),
            fix_hint: None,
        },
        (true, false) => CheckResult {
            name: String::from("Git configuration"),
            passed: false,
            message: String::from("Git user.email is not configured."),
            fix_hint: Some(format!(
                "Run: git config --global user.email \"you@example.com\" (your GitHub noreply email works too). See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        (false, true) => CheckResult {
            name: String::from("Git configuration"),
            passed: false,
            message: String::from("Git user.name is not configured."),
            fix_hint: Some(format!(
                "Run: git config --global user.name \"Your Name\". See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        (false, false) => CheckResult {
            name: String::from("Git configuration"),
            passed: false,
            message: String::from("Git user.name and user.email are not configured."),
            fix_hint: Some(format!(
                "Run:\n  git config --global user.name \"Your Name\"\n  git config --global user.email \"you@example.com\"\nSee the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
    }
}

// GitHub authentication functions
pub fn check_github_authentication() -> CheckResult {
    let execution = Command::new("gh")
        .args(["auth", "status", "--hostname", "github.com"])
        .output();
    evaluate_github_authentication(execution)
}

fn evaluate_github_authentication(execution: Result<Output, std::io::Error>) -> CheckResult {
    match execution {
        Ok(output) if output.status.success() => CheckResult {
            name: String::from("GitHub authentication"),
            passed: true,
            message: String::from("GitHub authentication is working."),
            fix_hint: None,
        },
        Ok(_) => CheckResult {
            name: String::from("GitHub authentication"),
            passed: false,
            message: String::from("Unable to verify GitHub authentication."),
            fix_hint: Some(format!(
                "Check your internet connection and run `gh auth login --hostname github.com` if authentication needs to be established or repaired. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        Err(_) => CheckResult {
            name: String::from("GitHub authentication"),
            passed: false,
            message: String::from("Unable to execute GitHub CLI."),
            fix_hint: Some(format!(
                "Install GitHub CLI or verify that it is available on PATH. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
    }
}

// VS Code installation functions
#[cfg(target_os = "macos")]
fn detect_vscode_application() -> bool {
    // Bundle presence is evidence of installation, not proof that the application runs.
    let system_app = Path::new("/Applications/Visual Studio Code.app");
    if system_app.is_dir() {
        return true;
    }

    if let Some(home) = std::env::var_os("HOME") {
        let user_app = PathBuf::from(home).join("Applications/Visual Studio Code.app");
        return user_app.is_dir();
    }

    false
}

pub fn check_vscode_installation() -> CheckResult {
    let execution = Command::new("code").arg("--version").output();
    let application_detected = detect_vscode_application();

    evaluate_vscode_installation(execution, application_detected)
}

fn evaluate_vscode_installation(
    execution: Result<Output, std::io::Error>,
    application_detected: bool,
) -> CheckResult {
    match (execution, application_detected) {
        (Ok(output), _) if output.status.success() => CheckResult {
            name: String::from("VS Code installation"),
            passed: true,
            message: String::from("VS Code is installed and CLI is available."),
            fix_hint: None,
        },
        (Err(err), true) => CheckResult {
            name: String::from("VS Code installation"),
            passed: true,
            message: format!(
                "VS Code application was detected, but the `code` CLI could not be executed: {err}"
            ),
            fix_hint: None,
        },
        (Err(err), false) => CheckResult {
            name: String::from("VS Code installation"),
            passed: false,
            message: format!(
                "Unable to execute `code` and no VS Code application was found: {err}"
            ),
            fix_hint: Some(format!(
                "Install Visual Studio Code or configure its command-line access for your operating system. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        (Ok(output), true) => CheckResult {
            name: String::from("VS Code installation"),
            passed: true,
            message: format!(
                "VS Code application was detected, though `code --version` exited with status {}.",
                output.status
            ),
            fix_hint: None,
        },
        (Ok(output), false) => CheckResult {
            name: String::from("VS Code installation"),
            passed: false,
            message: format!(
                "The `code` command exited with status {} and no VS Code application was found.",
                output.status
            ),
            fix_hint: Some(format!(
                "Verify your Visual Studio Code installation and configure command-line access for your operating system. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
    }
}

// Other platforms rely on `code --version`; false means no fallback evidence was found.
#[cfg(not(target_os = "macos"))]
fn detect_vscode_application() -> bool {
    false
}

pub fn check_wsl_environment() -> Option<CheckResult> {
    let os = std::env::consts::OS;
    let distro_name = std::env::var_os("WSL_DISTRO_NAME");
    let interop = std::env::var_os("WSL_INTEROP");
    let kernel_release = if os == "linux" {
        std::fs::read_to_string("/proc/sys/kernel/osrelease").ok()
    } else {
        None
    };
    let running_in_wsl = has_wsl_evidence(
        distro_name.as_deref(),
        interop.as_deref(),
        kernel_release.as_deref(),
    );

    match evaluate_wsl_environment(os, running_in_wsl) {
        Some(result) => Some(result),
        None if os == "windows" => Some(evaluate_windows_wsl(
            Command::new("wsl.exe").arg("--status").output(),
        )),
        None => None,
    }
}

fn has_wsl_evidence(
    distro_name: Option<&OsStr>,
    interop: Option<&OsStr>,
    kernel_release: Option<&str>,
) -> bool {
    let is_nonempty = |value: Option<&OsStr>| value.is_some_and(|value| !value.is_empty());
    is_nonempty(distro_name)
        || is_nonempty(interop)
        || kernel_release.is_some_and(is_wsl_kernel_release)
}

fn is_wsl_kernel_release(release: &str) -> bool {
    let release = release.to_ascii_lowercase();
    release.contains("microsoft") || release.contains("wsl")
}

fn evaluate_wsl_environment(os: &str, running_in_wsl: bool) -> Option<CheckResult> {
    match (os, running_in_wsl) {
        ("linux", true) => Some(CheckResult {
            name: String::from("WSL environment"),
            passed: true,
            message: String::from("Running inside WSL."),
            fix_hint: None,
        }),
        _ => None,
    }
}

fn evaluate_windows_wsl(execution: Result<Output, std::io::Error>) -> CheckResult {
    match execution {
        Ok(output) if output.status.success() => CheckResult {
            name: String::from("WSL environment"),
            passed: false,
            message: String::from(
                "WSL responded, but prework must be run inside a WSL Linux distribution.",
            ),
            fix_hint: Some(format!(
                "Open a WSL Linux distribution and run prework from its terminal. If none is installed, run `wsl --install -d Ubuntu`. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        Ok(output) => CheckResult {
            name: String::from("WSL environment"),
            passed: false,
            message: format!(
                "Unable to verify WSL (`wsl.exe --status` exited with status {}).",
                output.status
            ),
            fix_hint: Some(format!(
                "Install and configure WSL with a Linux distribution (for example, `wsl --install -d Ubuntu`), then run prework from its terminal. See the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
        Err(error) => CheckResult {
            name: String::from("WSL environment"),
            passed: false,
            message: format!("Unable to execute `wsl.exe`: {error}"),
            fix_hint: Some(format!(
                "Install or update WSL and a Linux distribution, then run prework from its terminal. Verify `wsl.exe` is available and see the Vets Who Code tooling guides: {TOOLING_GUIDE}."
            )),
        },
    }
}

pub fn run_doctor() -> Vec<CheckResult> {
    let mut results = vec![
        check_git_installation(),
        check_git_configuration(),
        check_vscode_installation(),
        check_github_authentication(),
    ];

    if let Some(wsl_result) = check_wsl_environment() {
        results.push(wsl_result);
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};
    use std::process::ExitStatus;

    #[cfg(unix)]
    fn exit_status(code: i32) -> ExitStatus {
        use std::os::unix::process::ExitStatusExt;
        ExitStatus::from_raw(code << 8)
    }

    #[cfg(windows)]
    fn exit_status(code: i32) -> ExitStatus {
        use std::os::windows::process::ExitStatusExt;
        ExitStatus::from_raw(code as u32)
    }

    fn fake_output(code: i32) -> Output {
        fake_output_with_stdout(code, "")
    }

    fn fake_output_with_stdout(code: i32, stdout: &str) -> Output {
        Output {
            status: exit_status(code),
            stdout: stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
        }
    }

    fn assert_failure_has_guide(result: &CheckResult) {
        assert!(!result.passed);
        let fix_hint = result
            .fix_hint
            .as_deref()
            .expect("failure should include a fix hint");
        assert!(fix_hint.contains(TOOLING_GUIDE));
    }

    #[test]
    fn evaluate_wsl_environment_classifies_platform_evidence() {
        let cases = [
            ("macos", false, None),
            ("linux", true, Some(true)),
            ("linux", false, None),
            ("windows", false, None),
        ];

        for (os, running_in_wsl, expected_passed) in cases {
            let result = evaluate_wsl_environment(os, running_in_wsl);

            match expected_passed {
                Some(expected_passed) => {
                    let result = result.expect("WSL should be detected");
                    assert_eq!(result.name, "WSL environment");
                    assert_eq!(result.passed, expected_passed);
                    assert_eq!(result.message, "Running inside WSL.");
                    assert_eq!(result.fix_hint, None);
                }
                None => assert!(result.is_none()),
            }
        }
    }

    #[test]
    fn has_wsl_evidence_requires_nonempty_environment_values_and_checks_kernel_release() {
        assert!(has_wsl_evidence(Some(OsStr::new("Ubuntu")), None, None));
        assert!(has_wsl_evidence(None, Some(OsStr::new("/run/WSL/1")), None));
        assert!(!has_wsl_evidence(
            Some(OsStr::new("")),
            Some(OsStr::new("")),
            None
        ));
        assert!(has_wsl_evidence(
            None,
            None,
            Some("5.15.153.1-microsoft-standard-WSL2")
        ));
        assert!(!has_wsl_evidence(None, None, Some("6.12.0-generic")));
    }

    #[test]
    fn evaluate_windows_wsl_fails_readiness_when_wsl_responds() {
        let result = evaluate_windows_wsl(Ok(fake_output(0)));

        assert_eq!(result.name, "WSL environment");
        assert_failure_has_guide(&result);
        assert!(result.message.contains("WSL responded"));
        assert!(
            result
                .message
                .contains("run inside a WSL Linux distribution")
        );
        assert!(
            result
                .fix_hint
                .as_deref()
                .expect("failure should include a fix hint")
                .contains("wsl --install -d Ubuntu")
        );
    }

    #[test]
    fn evaluate_windows_wsl_reports_unverified_installation() {
        let result = evaluate_windows_wsl(Ok(fake_output(1)));

        assert_eq!(result.name, "WSL environment");
        assert_failure_has_guide(&result);
        assert!(result.message.contains("Unable to verify WSL"));
        assert!(result.message.contains("1"));
        assert!(
            result
                .fix_hint
                .as_deref()
                .expect("failure should include a fix hint")
                .contains("wsl --install -d Ubuntu")
        );
    }

    #[test]
    fn evaluate_windows_wsl_reports_execution_errors() {
        let error = Error::new(ErrorKind::NotFound, "wsl.exe not found");
        let result = evaluate_windows_wsl(Err(error));

        assert_eq!(result.name, "WSL environment");
        assert_failure_has_guide(&result);
        assert!(result.message.contains("Unable to execute `wsl.exe`"));
        assert!(result.message.contains("wsl.exe not found"));
    }

    #[test]
    fn evaluate_github_authentication_passes_on_success() {
        let result = evaluate_github_authentication(Ok(fake_output(0)));

        assert_eq!(result.name, "GitHub authentication");
        assert!(result.passed);
        assert_eq!(result.message, "GitHub authentication is working.");
        assert_eq!(result.fix_hint, None);
    }

    #[test]
    fn evaluate_github_authentication_fails_on_nonzero_exit_status() {
        let result = evaluate_github_authentication(Ok(fake_output(1)));

        assert_eq!(result.name, "GitHub authentication");
        assert_failure_has_guide(&result);
        assert_eq!(result.message, "Unable to verify GitHub authentication.");
    }

    #[test]
    fn evaluate_github_authentication_fails_on_io_error() {
        let error = Error::new(ErrorKind::NotFound, "gh not found");
        let result = evaluate_github_authentication(Err(error));

        assert_eq!(result.name, "GitHub authentication");
        assert_failure_has_guide(&result);
        assert_eq!(result.message, "Unable to execute GitHub CLI.");
    }

    #[test]
    fn evaluate_github_authentication_does_not_expose_sensitive_output() {
        let sensitive_token = "FAKE_SENSITIVE_TOKEN";

        for code in [0, 1] {
            let mut output = fake_output_with_stdout(code, sensitive_token);
            output.stderr = sensitive_token.as_bytes().to_vec();
            let result = evaluate_github_authentication(Ok(output));

            assert_eq!(result.name, "GitHub authentication");
            assert_eq!(result.passed, code == 0);
            assert!(!result.message.contains(sensitive_token));

            if code == 0 {
                assert_eq!(result.fix_hint, None);
            } else {
                assert_failure_has_guide(&result);
            }

            if let Some(fix_hint) = result.fix_hint.as_deref() {
                assert!(!fix_hint.contains(sensitive_token));
            }
        }
    }

    #[test]
    fn evaluate_vscode_passes_when_cli_succeeds() {
        let result = evaluate_vscode_installation(Ok(fake_output(0)), false);

        assert_eq!(result.name, "VS Code installation");
        assert!(result.passed);
        assert_eq!(result.message, "VS Code is installed and CLI is available.");
        assert_eq!(result.fix_hint, None);
    }

    #[test]
    fn evaluate_vscode_passes_when_application_exists_but_cli_is_unavailable() {
        let error = Error::new(ErrorKind::NotFound, "code not found");
        let result = evaluate_vscode_installation(Err(error), true);

        assert_eq!(result.name, "VS Code installation");
        assert!(result.passed);
        assert!(result.message.contains("application was detected"));
        assert!(result.message.contains("could not be executed"));
        assert!(result.message.contains("code not found"));
        assert_eq!(result.fix_hint, None);
    }

    #[test]
    fn evaluate_vscode_fails_when_cli_and_application_are_missing() {
        let error = Error::new(ErrorKind::NotFound, "code not found");
        let result = evaluate_vscode_installation(Err(error), false);

        assert_eq!(result.name, "VS Code installation");
        assert_failure_has_guide(&result);
        assert!(result.message.contains("Unable to execute `code`"));
        assert!(result.message.contains("no VS Code application was found"));
        assert!(result.message.contains("code not found"));
    }

    #[test]
    fn evaluate_vscode_passes_when_application_exists_but_cli_fails() {
        let result = evaluate_vscode_installation(Ok(fake_output(1)), true);

        assert_eq!(result.name, "VS Code installation");
        assert!(result.passed);
        assert!(result.message.contains("VS Code application was detected"));
        assert!(result.message.contains("exited with status"));
        assert_eq!(result.fix_hint, None);
    }

    #[test]
    fn evaluate_vscode_fails_when_cli_fails_and_application_is_missing() {
        let result = evaluate_vscode_installation(Ok(fake_output(1)), false);

        assert_eq!(result.name, "VS Code installation");
        assert_failure_has_guide(&result);
        assert!(result.message.contains("`code` command exited with status"));
        assert!(result.message.contains("no VS Code application was found"));
    }

    #[test]
    fn evaluate_git_installation_passes_on_zero_exit_status() {
        let result = evaluate_git_installation(Ok(fake_output(0)));

        assert_eq!(result.name, "Git installation");
        assert!(result.passed);
        assert_eq!(result.message, "Git is installed.");
        assert_eq!(result.fix_hint, None);
    }

    #[test]
    fn evaluate_git_installation_fails_on_nonzero_exit_status() {
        let result = evaluate_git_installation(Ok(fake_output(129)));

        assert_eq!(result.name, "Git installation");
        assert!(!result.passed);
        assert!(result.message.contains("129"));
        assert!(result.fix_hint.is_some());
        assert!(
            result
                .fix_hint
                .as_deref()
                .unwrap_or_default()
                .contains("tooling-guides")
        );
    }

    #[test]
    fn evaluate_git_installation_fails_on_io_error() {
        let io_err = Error::new(ErrorKind::NotFound, "git not found");
        let result = evaluate_git_installation(Err(io_err));

        assert_eq!(result.name, "Git installation");
        assert!(!result.passed);
        assert!(result.message.contains("Unable to execute Git"));
        assert!(result.message.contains("git not found"));
        assert!(result.fix_hint.is_some());
        assert!(
            result
                .fix_hint
                .as_deref()
                .unwrap_or_default()
                .contains("tooling-guides")
        );
    }

    #[test]
    fn evaluate_git_configuration_passes_when_both_settings_are_configured() {
        let result = evaluate_git_configuration(
            Ok(fake_output_with_stdout(0, "Vets Who Code")),
            Ok(fake_output_with_stdout(0, "recruit@example.com")),
        );

        assert!(result.passed);
        assert_eq!(
            result.message,
            "Git user.name and user.email are configured."
        );
        assert_eq!(result.fix_hint, None);
    }

    #[test]
    fn evaluate_git_configuration_reports_missing_settings() {
        let cases = [
            (
                Ok(fake_output_with_stdout(0, "Vets Who Code")),
                Ok(fake_output_with_stdout(1, "")),
                "Git user.email is not configured.",
            ),
            (
                Ok(fake_output_with_stdout(1, "")),
                Ok(fake_output_with_stdout(0, "recruit@example.com")),
                "Git user.name is not configured.",
            ),
            (
                Ok(fake_output_with_stdout(1, "")),
                Ok(fake_output_with_stdout(1, "")),
                "Git user.name and user.email are not configured.",
            ),
        ];

        for (name, email, expected_message) in cases {
            let result = evaluate_git_configuration(name, email);

            assert_failure_has_guide(&result);
            assert_eq!(result.message, expected_message);
        }
    }

    #[test]
    fn evaluate_git_configuration_treats_empty_and_whitespace_values_as_missing() {
        let cases = [
            ("", "Git user.name and user.email are not configured."),
            (" \n\t ", "Git user.name and user.email are not configured."),
        ];

        for (name_value, expected_message) in cases {
            let result = evaluate_git_configuration(
                Ok(fake_output_with_stdout(0, name_value)),
                Ok(fake_output_with_stdout(0, "")),
            );

            assert_failure_has_guide(&result);
            assert_eq!(result.message, expected_message);
        }
    }

    #[test]
    fn evaluate_git_configuration_reports_git_execution_errors_separately() {
        let name_error = Error::new(ErrorKind::NotFound, "git not found");
        let result =
            evaluate_git_configuration(Err(name_error), Ok(fake_output_with_stdout(1, "")));

        assert_failure_has_guide(&result);
        assert!(result.message.contains("Unable to execute Git"));
        assert!(result.message.contains("user.name"));
        assert!(result.message.contains("git not found"));
        assert!(
            result
                .fix_hint
                .as_deref()
                .unwrap_or_default()
                .contains("Install Git")
        );
    }

    #[test]
    fn evaluate_git_configuration_reports_unexpected_exit_statuses_separately() {
        let result = evaluate_git_configuration(
            Ok(fake_output_with_stdout(128, "")),
            Ok(fake_output_with_stdout(1, "")),
        );

        assert_failure_has_guide(&result);
        assert!(
            result
                .message
                .contains("Git failed while reading user.name")
        );
        assert!(result.message.contains("128"));
        assert!(
            result
                .fix_hint
                .as_deref()
                .unwrap_or_default()
                .contains("Check the Git configuration command")
        );
    }
}
