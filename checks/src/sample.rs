use crate::result::CheckResult;

pub fn sample_check() -> CheckResult {
    CheckResult {
        name: String::from("Sample check"),
        passed: true,
        message: String::from("Sample check passed successfully."),
        fix_hint: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_check_returns_passing_result() {
        let result = sample_check();

        assert_eq!(result.name, "Sample check");
        assert!(result.passed);
        assert_eq!(result.message, "Sample check passed successfully.");
        assert!(result.fix_hint.is_none());
    }
}
