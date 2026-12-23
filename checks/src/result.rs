use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CheckResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
    pub fix_hint: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_passing_check() {
        let result = CheckResult {
            name: String::from("Git installation"),
            passed: true,
            message: String::from("Git is installed."),
            fix_hint: None,
        };

        let json = serde_json::to_value(&result).expect("failed to serialize passing check");

        assert_eq!(json["name"], "Git installation");
        assert_eq!(json["passed"], true);
        assert_eq!(json["message"], "Git is installed.");
        assert_eq!(json.get("fix_hint"), Some(&serde_json::Value::Null));
    }

    #[test]
    fn serializes_failing_check() {
        let result = CheckResult {
            name: String::from("Git installation"),
            passed: false,
            message: String::from("Git was not found."),
            fix_hint: Some(String::from("Install Git.")),
        };

        let json = serde_json::to_value(&result).expect("failed to serialize failing check");

        assert_eq!(json["name"], "Git installation");
        assert_eq!(json["passed"], false);
        assert_eq!(json["message"], "Git was not found.");
        assert_eq!(json["fix_hint"], "Install Git.");
    }
}
