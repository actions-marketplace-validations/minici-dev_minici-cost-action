// ==============================================================================
// MiniCI Organization Policy Engine (`policy.rs`)
// Pure Rust std — parses `.minici.yml` and enforces FinOps & security policies
// ==============================================================================

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct OrgPolicy {
    pub max_monthly_usd: Option<f64>,
    pub max_pr_delta_monthly_usd: Option<f64>,
    pub allowed_runners: Option<Vec<String>>,
    pub require_permissions_check: Option<bool>,
}

impl Default for OrgPolicy {
    fn default() -> Self {
        Self {
            max_monthly_usd: None,
            max_pr_delta_monthly_usd: None,
            allowed_runners: None,
            require_permissions_check: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PolicyError {
    InvalidYaml(String),
    UnknownKey(String),
    IoError(String),
}

impl std::fmt::Display for PolicyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PolicyError::InvalidYaml(e) => write!(f, "Invalid policy YAML: {}", e),
            PolicyError::UnknownKey(k) => write!(f, "Unknown policy key '{}' - strict schema enforced", k),
            PolicyError::IoError(e) => write!(f, "Policy I/O error: {}", e),
        }
    }
}

impl OrgPolicy {
    /// Parse `.minici.yml` content with strict key validation
    pub fn parse_yaml(content: &str) -> Result<Self, PolicyError> {
        let mut policy = OrgPolicy::default();
        let mut current_array_key: Option<String> = None;
        let mut array_vals: Vec<String> = Vec::new();

        for (line_idx, raw_line) in content.lines().enumerate() {
            let line = raw_line.split('#').next().unwrap_or("").trim_end();
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Check if parsing array items
            if trimmed.starts_with('-') && current_array_key.is_some() {
                let item = trimmed.trim_start_matches('-').trim();
                let clean_item = item.trim_matches('\'').trim_matches('"').to_string();
                if !clean_item.is_empty() {
                    array_vals.push(clean_item);
                }
                continue;
            } else if let Some(ref key) = current_array_key {
                // Done with array
                if key == "allowed_runners" {
                    policy.allowed_runners = Some(std::mem::take(&mut array_vals));
                }
                current_array_key = None;
            }

            if let Some(colon_pos) = trimmed.find(':') {
                let key = trimmed[..colon_pos].trim();
                let val = trimmed[colon_pos + 1..].trim();

                match key {
                    "max_monthly_usd" => {
                        let parsed = val.parse::<f64>().map_err(|_| {
                            PolicyError::InvalidYaml(format!("Line {}: invalid float for max_monthly_usd", line_idx + 1))
                        })?;
                        policy.max_monthly_usd = Some(parsed);
                    }
                    "max_pr_delta_monthly_usd" => {
                        let parsed = val.parse::<f64>().map_err(|_| {
                            PolicyError::InvalidYaml(format!("Line {}: invalid float for max_pr_delta_monthly_usd", line_idx + 1))
                        })?;
                        policy.max_pr_delta_monthly_usd = Some(parsed);
                    }
                    "allowed_runners" => {
                        if val.starts_with('[') && val.ends_with(']') {
                            // Inline array: [ubuntu-latest, macos-latest]
                            let inner = &val[1..val.len() - 1];
                            let runners: Vec<String> = inner
                                .split(',')
                                .map(|s| s.trim().trim_matches('\'').trim_matches('"').to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            policy.allowed_runners = Some(runners);
                        } else if val.is_empty() {
                            current_array_key = Some("allowed_runners".to_string());
                            array_vals.clear();
                        } else {
                            policy.allowed_runners = Some(vec![val.trim_matches('\'').trim_matches('"').to_string()]);
                        }
                    }
                    "require_permissions_check" => {
                        let bool_val = match val.to_lowercase().as_str() {
                            "true" | "yes" | "1" => true,
                            "false" | "no" | "0" => false,
                            _ => return Err(PolicyError::InvalidYaml(format!("Line {}: invalid boolean for require_permissions_check", line_idx + 1))),
                        };
                        policy.require_permissions_check = Some(bool_val);
                    }
                    _ => {
                        return Err(PolicyError::UnknownKey(key.to_string()));
                    }
                }
            } else {
                return Err(PolicyError::InvalidYaml(format!("Line {}: malformed line missing key-value colon", line_idx + 1)));
            }
        }

        // Flush trailing array
        if let Some(ref key) = current_array_key {
            if key == "allowed_runners" {
                policy.allowed_runners = Some(array_vals);
            }
        }

        Ok(policy)
    }

    /// Load policy from `.minici.yml` or `.minici.yaml` in given repo directory
    pub fn load_from_dir(dir: &Path) -> Option<Result<Self, PolicyError>> {
        let candidates = [".minici.yml", ".minici.yaml", "minici.yml"];
        for c in &candidates {
            let p = dir.join(c);
            if p.exists() {
                match fs::read_to_string(&p) {
                    Ok(content) => return Some(Self::parse_yaml(&content)),
                    Err(e) => return Some(Err(PolicyError::IoError(e.to_string()))),
                }
            }
        }
        None
    }

    /// Validate spend and runners against active policy. Returns list of violations.
    pub fn evaluate(
        &self,
        gross_monthly_usd: f64,
        pr_delta_monthly_usd: f64,
        used_runners: &[String],
        has_write_token_permissions: bool,
    ) -> Vec<String> {
        let mut violations = Vec::new();

        if let Some(max_m) = self.max_monthly_usd {
            if gross_monthly_usd > max_m {
                violations.push(format!(
                    "Gross monthly spend (${:.2}) exceeds maximum allowed policy limit (${:.2})",
                    gross_monthly_usd, max_m
                ));
            }
        }

        if let Some(max_delta) = self.max_pr_delta_monthly_usd {
            if pr_delta_monthly_usd > max_delta {
                violations.push(format!(
                    "PR monthly cost delta (+${:.2}) exceeds maximum allowed delta limit (+${:.2})",
                    pr_delta_monthly_usd, max_delta
                ));
            }
        }

        if let Some(ref allowed) = self.allowed_runners {
            for runner in used_runners {
                let r_norm = runner.trim().to_lowercase();
                let matched = allowed.iter().any(|a| {
                    let a_norm = a.trim().to_lowercase();
                    r_norm == a_norm || (a_norm.ends_with('*') && r_norm.starts_with(&a_norm[..a_norm.len() - 1]))
                });
                if !matched {
                    violations.push(format!("Runner '{}' is not in allowed_runners policy list", runner));
                }
            }
        }

        if let Some(true) = self.require_permissions_check {
            if has_write_token_permissions {
                violations.push("Default write permissions detected on GITHUB_TOKEN (require_permissions_check is enforced)".to_string());
            }
        }

        violations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_policy_parsing() {
        let yaml = r#"
# MiniCI Org Policy
max_monthly_usd: 1500.00
max_pr_delta_monthly_usd: 50.00
require_permissions_check: true
allowed_runners:
  - ubuntu-latest
  - ubuntu-24.04-arm
  - macos-latest
"#;
        let policy = OrgPolicy::parse_yaml(yaml).expect("Failed to parse valid YAML");
        assert_eq!(policy.max_monthly_usd, Some(1500.00));
        assert_eq!(policy.max_pr_delta_monthly_usd, Some(50.00));
        assert_eq!(policy.require_permissions_check, Some(true));
        assert_eq!(
            policy.allowed_runners,
            Some(vec![
                "ubuntu-latest".to_string(),
                "ubuntu-24.04-arm".to_string(),
                "macos-latest".to_string()
            ])
        );
    }

    #[test]
    fn test_inline_runners_array() {
        let yaml = "allowed_runners: [ubuntu-latest, macos-latest]\nmax_monthly_usd: 500.0";
        let policy = OrgPolicy::parse_yaml(yaml).expect("Failed to parse inline array");
        assert_eq!(policy.max_monthly_usd, Some(500.0));
        assert_eq!(
            policy.allowed_runners,
            Some(vec!["ubuntu-latest".to_string(), "macos-latest".to_string()])
        );
    }

    #[test]
    fn test_unknown_key_rejection() {
        let yaml = r#"
max_monthly_usd: 100.0
unknown_unsupported_key: true
"#;
        let err = OrgPolicy::parse_yaml(yaml).unwrap_err();
        assert!(matches!(err, PolicyError::UnknownKey(ref k) if k == "unknown_unsupported_key"));
    }

    #[test]
    fn test_policy_violation_evaluation() {
        let policy = OrgPolicy {
            max_monthly_usd: Some(500.0),
            max_pr_delta_monthly_usd: Some(25.0),
            allowed_runners: Some(vec!["ubuntu-latest".to_string()]),
            require_permissions_check: Some(true),
        };

        // Test with violations
        let violations = policy.evaluate(600.0, 30.0, &["macos-latest".to_string()], true);
        assert_eq!(violations.len(), 4);

        // Test with clean compliant repo
        let clean_violations = policy.evaluate(300.0, 10.0, &["ubuntu-latest".to_string()], false);
        assert!(clean_violations.is_empty());
    }
}
