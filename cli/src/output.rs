use checks::result::CheckResult;

pub fn format_human(result: &CheckResult) -> String {
    let symbol = if result.passed { "✓" } else { "✗" };
    let mut output = format!("{symbol} {}: {}", result.name, result.message);

    if !result.passed
        && let Some(hint) = &result.fix_hint
    {
        output.push_str(&format!("\n Fix: {hint}"));
    }

    output
}

pub fn print_human(result: &CheckResult) {
    println!("{}", format_human(result));
}

pub fn print_json(result: &CheckResult) -> Result<(), serde_json::Error> {
    let json = serde_json::to_string_pretty(result)?;
    println!("{json}");
    Ok(())
}

pub fn print_human_results(results: &[CheckResult]) {
    for result in results {
        print_human(result);
    }

    let passed = results.iter().filter(|result| result.passed).count();
    println!("\n{passed} of {} passed", results.len());
}

pub fn print_json_results(results: &[CheckResult]) -> Result<(), serde_json::Error> {
    let json = serde_json::to_string_pretty(results)?;
    println!("{json}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_human_includes_fix_hint_on_failure() {
        let result = CheckResult {
            name: String::from("Git installation"),
            passed: false,
            message: String::from("Git was not found."),
            fix_hint: Some(String::from("Install Git and try again.")),
        };

        let formatted = format_human(&result);

        assert!(formatted.starts_with("✗ "));
        assert!(formatted.contains("Git installation"));
        assert!(formatted.contains("Git was not found."));
        assert!(formatted.contains("Fix: Install Git and try again."));
    }
}
