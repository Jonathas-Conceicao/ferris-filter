//! Disabled list entries: the `# ff:off` part of a name-list line.
//!
//! A `BaseType`, `Class`, `HasExplicitMod` or `HasEnchantment` line can carry entries that are
//! switched off without being deleted. They sit on the same line, after the enabled values, in a
//! trailing FerrisFilter comment the game ignores:
//!
//! ```text
//! BaseType == "A" "B" # ff:off "C" "D"
//! BaseType == "A" # note # ff:off "C"
//! ```
//!
//! A foreign trailing comment stays in front of the `# ff:off` part. The part is recognised only
//! when everything after the marker is a run of quoted entries, so a foreign comment that merely
//! mentions `ff:off` is never read as one. Pure text functions, no document access. The item
//! matcher does not use them: the tokenizer already reads the `# ff:off` part as a trailing
//! comment, so only the enabled values reach it.

use super::keywords::{self, ValueShape};
use super::tokenize::{TokenizedLine, tokenize};

/// The marker that starts the disabled part of a line's trailing comment.
pub const OFF_MARKER: &str = "# ff:off";

/// The enabled and the disabled entries of one name-list line, unquoted, in line order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListEntries {
    /// The values the game reads (a `HasExplicitMod` count is not an entry).
    pub enabled: Vec<String>,
    /// The entries of the `# ff:off` part.
    pub disabled: Vec<String>,
}

/// Parse `s` as whitespace-separated quoted entries; `None` when anything else is there.
fn quoted_run(s: &str) -> Option<Vec<String>> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    loop {
        let ws = i;
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
        if i >= b.len() {
            return Some(out);
        }
        // Entries are separated by whitespace (the first one from the marker too).
        if i == ws || b[i] != b'"' {
            return None;
        }
        let start = i + 1;
        let end = s[start..].find('"')? + start;
        out.push(s[start..end].to_string());
        i = end + 1;
    }
}

/// Split the text after a line's last value (`tail`: spacing, then any trailing comment) into
/// the foreign part, kept verbatim, and the disabled entries. The `# ff:off` part owns the one
/// space in front of its `#`, so `"A" # ff:off "B"` splits into `""` and `["B"]`.
pub fn split_tail(tail: &str) -> (&str, Vec<String>) {
    let mut from = 0;
    while let Some(rel) = tail[from..].find(OFF_MARKER) {
        let m = from + rel;
        let b = tail.as_bytes();
        let starts_word = m == 0 || b[m - 1] == b' ' || b[m - 1] == b'\t';
        if starts_word && let Some(entries) = quoted_run(&tail[m + OFF_MARKER.len()..]) {
            let cut = if m > 0 && b[m - 1] == b' ' { m - 1 } else { m };
            return (&tail[..cut], entries);
        }
        from = m + 1;
    }
    (tail, Vec::new())
}

/// The tail for `foreign` plus `off`; no disabled entries means no `# ff:off` part at all.
pub fn render_tail(foreign: &str, off: &[String]) -> String {
    if off.is_empty() {
        return foreign.to_string();
    }
    let entries: Vec<String> = off.iter().map(|e| format!("\"{e}\"")).collect();
    format!("{foreign} {OFF_MARKER} {}", entries.join(" "))
}

/// Byte offset where a tokenized line's tail starts: past the last value, else the operator,
/// else the keyword.
pub fn tail_start(t: &TokenizedLine) -> usize {
    t.values
        .last()
        .map(|v| v.end)
        .or(t.operator.as_ref().map(|(r, _)| r.end))
        .or(t.keyword.as_ref().map(|k| k.end))
        .unwrap_or(t.indent.end)
}

/// The disabled entries of a tokenized line (`line` is the text the tokens index into).
pub fn disabled_entries(line: &str, t: &TokenizedLine) -> Vec<String> {
    line.get(tail_start(t)..)
        .map(|tail| split_tail(tail).1)
        .unwrap_or_default()
}

/// Whether a keyword's values are a name list that can carry a `# ff:off` part.
pub fn is_name_list(shape: ValueShape) -> bool {
    matches!(shape, ValueShape::QuotedList | ValueShape::CountThenNames)
}

/// The enabled and disabled entries of one line's grammar text (a disabled block's line with its
/// `#` already stripped). `None` unless it is a name-list condition (`BaseType`, `Class`,
/// `HasExplicitMod`, `HasEnchantment`). Only quoted values count as enabled entries (an unquoted
/// `Class Rings` gives none).
pub fn list_entries(line: &str) -> Option<ListEntries> {
    let t = tokenize(line).ok()?;
    let kw = keywords::lookup(line.get(t.keyword.clone()?)?)?;
    if !is_name_list(kw.value) {
        return None;
    }
    let enabled = t
        .values
        .iter()
        .filter_map(|r| line.get(r.clone()))
        .filter(|v| v.starts_with('"'))
        .map(|v| v.trim_matches('"').to_string())
        .collect();
    Some(ListEntries {
        enabled,
        disabled: disabled_entries(line, &t),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn split_plain_off_part() {
        assert_eq!(split_tail(" # ff:off \"C\" \"D\""), ("", v(&["C", "D"])));
        assert_eq!(split_tail(""), ("", v(&[])));
        assert_eq!(split_tail("  "), ("  ", v(&[])));
    }

    #[test]
    fn split_keeps_a_foreign_comment_in_front() {
        assert_eq!(split_tail(" # note # ff:off \"C\""), (" # note", v(&["C"])));
        assert_eq!(split_tail(" # note"), (" # note", v(&[])));
    }

    #[test]
    fn foreign_mentions_are_not_an_off_part() {
        for t in [
            " # ff:off is how we hide",
            " # ff:off \"C\" trailing",
            " # ff:offline",
            " #x# ff:off\"C\"",
            " # ff:off \"C",
        ] {
            assert_eq!(split_tail(t), (t, v(&[])), "{t}");
        }
    }

    #[test]
    fn render_round_trips_and_drops_an_empty_part() {
        for t in ["", " # ff:off \"C\" \"D\"", " # note # ff:off \"C\"", "  "] {
            let (f, off) = split_tail(t);
            assert_eq!(render_tail(f, &off), t);
        }
        assert_eq!(render_tail(" # note", &[]), " # note");
        assert_eq!(render_tail("", &v(&["X Y"])), " # ff:off \"X Y\"");
    }

    #[test]
    fn list_entries_of_lines() {
        assert_eq!(
            list_entries("\tBaseType == \"A\" \"B\" # ff:off \"C\" \"D\""),
            Some(ListEntries {
                enabled: v(&["A", "B"]),
                disabled: v(&["C", "D"]),
            })
        );
        assert_eq!(
            list_entries("HasExplicitMod >= 2 \"Hale\" # ff:off \"of Haast\""),
            Some(ListEntries {
                enabled: v(&["Hale"]),
                disabled: v(&["of Haast"]),
            })
        );
        assert_eq!(
            list_entries("BaseType \"A\""),
            Some(ListEntries {
                enabled: v(&["A"]),
                disabled: vec![],
            })
        );
        assert_eq!(list_entries("ItemLevel >= 3 # ff:off \"x\""), None);
        assert_eq!(list_entries("# a comment"), None);
    }

    #[test]
    fn no_values_line_reads_its_off_part() {
        let e = list_entries("BaseType # ff:off \"A\"").unwrap();
        assert!(e.enabled.is_empty());
        assert_eq!(e.disabled, v(&["A"]));
    }
}
