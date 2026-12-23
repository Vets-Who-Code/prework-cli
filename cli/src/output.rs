use checks::result::CheckResult;

pub fn print_human(result: &CheckResult) {
    let status = if result.passed { "PASS" } else { "FAIL" };

    println!("[{status}] {}", result.name);
    println!("{}", result.message);

    if let Some(hint) = &result.fix_hint {
        println!("Fix: {hint}");
    }
}

pub fn print_json(result: &CheckResult) -> Result<(), serde_json::Error> {
    let json = serde_json::to_string_pretty(result)?;
    println!("{json}");
    Ok(())
}
