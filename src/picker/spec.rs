//! The rule spec the chips produce and the session writes.
//!
//! No GUI types, no file IO.

use super::item::MAX_BASE_CHARS;
use crate::filter::group::COMBOS;

/// The style a picked rule starts with.
pub const DEFAULT_STYLE: &str = "unchanged";
/// Why a rule with nothing to match is not confirmable.
pub const NO_CONDITIONS_REASON: &str = "The rule has no conditions: set at least one line.";

/// The pending rule: name, bare condition texts, Simple Defences mask and style.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSpec {
    pub name: String,
    /// Bare condition texts (no indentation), in output order.
    pub condition_lines: Vec<String>,
    /// `None` or `Some(0)` = no Simple Defences.
    pub defence_mask: Option<u8>,
    pub style: String,
}

impl RuleSpec {
    fn mask(&self) -> u8 {
        self.defence_mask.unwrap_or(0)
    }

    /// `Err(reason)` when the rule would have no conditions.
    pub fn confirmable(&self) -> Result<(), String> {
        if self.condition_lines.is_empty() && self.mask() == 0 {
            Err(NO_CONDITIONS_REASON.to_string())
        } else {
            Ok(())
        }
    }

    /// One plain-English line.
    pub fn summary(&self) -> String {
        let mut parts: Vec<String> = self.condition_lines.clone();
        let m = self.mask();
        if m != 0 {
            let labels: Vec<&str> = COMBOS
                .iter()
                .enumerate()
                .filter(|(i, _)| m & (1 << i) != 0)
                .map(|(_, c)| c.0)
                .collect();
            parts.push(format!("Defences: {}", labels.join(" or ")));
        }
        if parts.is_empty() {
            "Matches every item".to_string()
        } else {
            parts.join(", ")
        }
    }
}

/// The single place a parsed value becomes a quoted filter token (clipboard text is untrusted).
pub fn quote_value(value: &str) -> Option<String> {
    if value.is_empty()
        || value.chars().count() > MAX_BASE_CHARS
        || value.chars().any(|c| c == '"' || c.is_control())
    {
        return None;
    }
    Some(format!("\"{value}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(lines: &[&str], mask: Option<u8>) -> RuleSpec {
        RuleSpec {
            name: "n".into(),
            condition_lines: lines.iter().map(|s| s.to_string()).collect(),
            defence_mask: mask,
            style: DEFAULT_STYLE.into(),
        }
    }

    #[test]
    fn confirmable_rules() {
        assert_eq!(
            spec(&[], None).confirmable(),
            Err(NO_CONDITIONS_REASON.into())
        );
        assert_eq!(
            spec(&[], Some(0)).confirmable(),
            Err(NO_CONDITIONS_REASON.into())
        );
        assert!(spec(&["Class == \"Rings\""], None).confirmable().is_ok());
        assert!(spec(&[], Some(1)).confirmable().is_ok());
    }

    #[test]
    fn summary_lines() {
        assert_eq!(
            spec(&["A", "B"], Some(1)).summary(),
            "A, B, Defences: Full AR"
        );
        assert_eq!(spec(&[], None).summary(), "Matches every item");
        assert_eq!(
            spec(&[], Some(0b101)).summary(),
            "Defences: Full AR or Full ES"
        );
    }

    #[test]
    fn quoting() {
        assert_eq!(
            quote_value("Kurgal's Gaze"),
            Some("\"Kurgal's Gaze\"".to_string())
        );
        assert_eq!(quote_value("a\"b"), None);
        assert_eq!(quote_value("a\nb"), None);
        assert_eq!(quote_value(""), None);
        assert_eq!(quote_value(&"x".repeat(129)), None);
        assert!(quote_value(&"x".repeat(128)).is_some());
    }
}
