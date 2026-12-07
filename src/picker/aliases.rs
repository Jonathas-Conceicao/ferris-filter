//! Item-text class to filter `Class` alias table. Identity is the default for every class not
//! listed; adding an alias is one row.
//!
//! No GUI types, no file IO.

/// (item-text class, filter Class).
///
/// The `Socketables` source string is ASSUMED from the reconstructed corpus samples (the corpus
/// README marks the class string unverified): an in-game check for the author.
pub const CLASS_ALIASES: &[(&str, &str)] = &[("Socketables", "Augment")];

/// The filter class for an item-text class, when aliased.
pub fn alias(text_class: &str) -> Option<&'static str> {
    CLASS_ALIASES
        .iter()
        .find(|(t, _)| *t == text_class)
        .map(|(_, f)| *f)
}

/// Alias hit, else the dictionary class, else the text class verbatim.
pub fn resolve_class(text_class: Option<&str>, dict_class: Option<&str>) -> Option<String> {
    if let Some(a) = text_class.and_then(alias) {
        return Some(a.to_string());
    }
    dict_class.or(text_class).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_precedence() {
        assert_eq!(
            resolve_class(Some("Socketables"), None),
            Some("Augment".into())
        );
        assert_eq!(
            resolve_class(Some("Socketables"), Some("X")),
            Some("Augment".into())
        );
        assert_eq!(
            resolve_class(Some("Body Armours"), None),
            Some("Body Armours".into())
        );
        assert_eq!(resolve_class(None, Some("Augment")), Some("Augment".into()));
        assert_eq!(resolve_class(None, None), None);
    }

    #[test]
    fn alias_targets_exist() {
        let hay = format!(
            "{}{}",
            crate::defaults::MAPPING.text,
            crate::defaults::CONFIG.text
        );
        for (_, target) in CLASS_ALIASES {
            assert!(hay.contains(&format!("\"{target}\"")), "{target}");
        }
    }
}
