//! Item text to [`crate::picker::Item`]: the tolerant English item-text parser.
//!
//! English only. Unknown lines are skipped; only empty, oversize, localised, non-item and truncated
//! text is refused. Clipboard text is untrusted: nothing here indexes input-derived data, and a
//! recovered base that cannot become a quoted filter token degrades to the class only.
//!
//! No GUI types, no file IO.

use super::dictionary::{BaseDictionary, BaseInfo};
use super::item::{
    BaseRecovery, DefenceBits, DefenceSource, Item, ItemRarity, MAX_INPUT_BYTES, ParseError,
    ParseErrorKind,
};
use super::{aliases, spec};

const SECTION_RULE: &str = "--------";

/// Trailing annotations that follow a value and are not part of it.
const SUFFIXES: [&str; 8] = [
    " (augmented)",
    " (unmet)",
    " (rune)",
    " (implicit)",
    " (enchant)",
    " (desecrated)",
    " (crafted)",
    " (fractured)",
];

/// Parses copied item text. See the module docs for what is refused.
/// A sentence the game prints under the rarity, such as `You cannot use this item. Its stats
/// will be ignored`: item names never end in a full stop.
fn is_notice(line: &str) -> bool {
    line.ends_with('.') || line.starts_with("You cannot use this item")
}

pub fn parse_item(text: &str, dict: &dyn BaseDictionary) -> Result<Item, ParseError> {
    if text.len() > MAX_INPUT_BYTES {
        return Err(ParseError::new(ParseErrorKind::TooLong));
    }
    let cleaned: String = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .chars()
        .filter(|c| *c != '\u{200b}')
        .collect();
    if cleaned.trim().is_empty() {
        return Err(ParseError::new(ParseErrorKind::Empty));
    }
    if cleaned.contains('\0') {
        return Err(ParseError::new(ParseErrorKind::NotItemText));
    }

    // Sections split on the rule line; blank lines are dropped.
    let mut sections: Vec<Vec<&str>> = vec![Vec::new()];
    for line in cleaned.split('\n') {
        let line = line.trim_end();
        if line.trim() == SECTION_RULE {
            sections.push(Vec::new());
        } else if !line.trim().is_empty()
            && let Some(last) = sections.last_mut()
        {
            last.push(line.trim());
        }
    }
    // Leading rule lines leave empty sections: drop them.
    let mut sections = sections.into_iter().filter(|s| !s.is_empty());
    let header = sections
        .next()
        .ok_or_else(|| ParseError::new(ParseErrorKind::Empty))?;

    let first = header.first().copied().unwrap_or("");
    if !(first.starts_with("Item Class: ") || first.starts_with("Rarity: ")) {
        let key_value = |l: &str| {
            l.split_once(": ")
                .is_some_and(|(k, _)| !k.is_empty() && !k.chars().any(|c| c.is_ascii_digit()))
        };
        let localised = header.len() >= 2 && key_value(header[0]) && key_value(header[1]);
        return Err(ParseError::new(if localised {
            ParseErrorKind::Localised
        } else {
            ParseErrorKind::NotItemText
        }));
    }

    let mut item_class: Option<String> = None;
    let mut rarity_word: Option<&str> = None;
    let mut names: Vec<&str> = Vec::new();
    let mut notice = false;
    for l in &header {
        if let Some(v) = l.strip_prefix("Item Class: ") {
            if item_class.is_none() {
                item_class = Some(v.trim().to_string());
            }
        } else if let Some(v) = l.strip_prefix("Rarity: ") {
            if rarity_word.is_none() {
                rarity_word = Some(v);
            }
        } else if is_notice(l) {
            notice = true;
        } else {
            names.push(l);
        }
    }
    // A notice in the header (an item the character cannot use) pushes the name and base into
    // the next section.
    if names.is_empty() && notice {
        names = sections.next().unwrap_or_default();
    }
    let rarity_word = rarity_word.ok_or_else(|| ParseError::new(ParseErrorKind::Truncated))?;
    let rarity = ItemRarity::from_text(rarity_word)
        .ok_or_else(|| ParseError::new(ParseErrorKind::NotItemText))?;
    let name = names
        .first()
        .copied()
        .ok_or_else(|| ParseError::new(ParseErrorKind::Truncated))?
        .to_string();

    // Properties.
    let mut item_level = None;
    let mut quality = None;
    let mut stack_size = None;
    let mut gem_level = None;
    let mut waystone_tier = None;
    let mut rune_sockets: u8 = 0;
    let mut corrupted = false;
    let mut unidentified = false;
    let mut unidentified_tier = None;
    // Defence lines seen, augmented or not (presence): local defence mods
    // only roll on bases that already have that defence, so every line names a base type.
    let mut def = (false, false, false);
    let mut unrecognised_lines = 0usize;
    let defences_count = !matches!(rarity, ItemRarity::Currency | ItemRarity::Gem);

    for section in sections {
        for raw in section {
            if raw.starts_with('{') {
                continue;
            }
            let line = strip_suffixes(raw);
            if let Some(v) = line.strip_prefix("Item Level: ") {
                item_level = item_level.or(read_int(v));
            } else if let Some(v) = line.strip_prefix("Quality: ") {
                quality = quality.or(read_int(v));
            } else if let Some(v) = line.strip_prefix("Stack Size: ") {
                stack_size = stack_size.or(read_int(v));
            } else if let Some(v) = line.strip_prefix("Level: ") {
                gem_level = gem_level.or(read_int(v));
            } else if let Some(v) = line.strip_prefix("Waystone Tier: ") {
                waystone_tier = waystone_tier.or(read_int(v).map(sat_u8));
            } else if let Some(v) = line.strip_prefix("Sockets: ") {
                let n = v.split_whitespace().filter(|t| *t == "S").count();
                rune_sockets = rune_sockets.max(u8::try_from(n).unwrap_or(u8::MAX));
            } else if line == "Corrupted" {
                corrupted = true;
            } else if line == "Unidentified" {
                unidentified = true;
            } else if let Some(v) = line.strip_prefix("Unidentified (Tier ") {
                unidentified = true;
                unidentified_tier = unidentified_tier.or(read_int(v).map(sat_u8));
            } else if let Some(v) = line.strip_prefix("Armour: ") {
                if defences_count && starts_digit(v) {
                    def.0 = true;
                }
            } else if let Some(v) = line.strip_prefix("Evasion Rating: ") {
                if defences_count && starts_digit(v) {
                    def.1 = true;
                }
            } else if let Some(v) = line.strip_prefix("Energy Shield: ") {
                if defences_count && starts_digit(v) {
                    def.2 = true;
                }
            } else {
                unrecognised_lines += 1;
            }
        }
    }

    // Base recovery. The text's own class is the authority: a dictionary entry of another class
    // is not this item, e.g. "Divine Orb" inside a magic ring's affix.
    let text_class = item_class
        .as_deref()
        .map(|c| aliases::alias(c).unwrap_or(c));
    let fits = |i: &BaseInfo| match (text_class, i.class.as_deref()) {
        (Some(t), Some(c)) => t == c,
        _ => true,
    };
    let class_str = item_class.as_deref().unwrap_or("");
    let second = names.get(1).copied();
    let mut base_line = second.map(str::to_string);
    let mut hit_info = None;
    let (base, mut recovery): (Option<String>, BaseRecovery) = if class_str.starts_with("Uncut ") {
        base_line = None;
        (Some(name.clone()), BaseRecovery::UncutGem)
    } else if class_str == "Waystones" {
        if waystone_tier.is_none() {
            waystone_tier = names.iter().find_map(|n| tier_in_name(n));
        }
        (Some("Waystone".to_string()), BaseRecovery::Waystone)
    } else if rarity == ItemRarity::Gem {
        (Some(name.clone()), BaseRecovery::GemName)
    } else if unidentified && names.len() == 1 {
        base_line = Some(name.clone());
        (Some(name.clone()), BaseRecovery::UnidentifiedBase)
    } else if let (ItemRarity::Rare | ItemRarity::Unique, Some(s)) = (rarity, second) {
        (Some(s.to_string()), BaseRecovery::SecondLine)
    } else if matches!(rarity, ItemRarity::Normal | ItemRarity::Currency) {
        let b = name.strip_prefix("Superior ").unwrap_or(&name);
        (Some(b.to_string()), BaseRecovery::SingleLine)
    } else if rarity == ItemRarity::Magic {
        match dict.longest_base_in(&name).filter(|m| fits(&m.info)) {
            Some(m) => {
                let n = m.info.name.clone();
                hit_info = Some(m.info);
                (Some(n), BaseRecovery::MagicName)
            }
            None => (None, BaseRecovery::ClassOnly),
        }
    } else {
        (None, BaseRecovery::ClassOnly)
    };
    // Untrusted text never reaches a quoted token unless it is valid for one.
    let base_type = match base {
        Some(b) if spec::quote_value(&b).is_some() => Some(b),
        _ => {
            recovery = BaseRecovery::ClassOnly;
            hit_info = None;
            None
        }
    };

    // Facts.
    let info = hit_info.or_else(|| {
        base_type
            .as_deref()
            .and_then(|b| dict.lookup(b))
            .filter(|i| fits(i))
    });
    let (defences, defences_source) = match info.as_ref().and_then(|i| i.defences) {
        Some(d) => (Some(d), Some(DefenceSource::Base)),
        None if def.0 || def.1 || def.2 => (
            Some(DefenceBits {
                armour: def.0,
                evasion: def.1,
                energy_shield: def.2,
            }),
            Some(DefenceSource::Text),
        ),
        None => (None, None),
    };
    let filter_class = aliases::resolve_class(
        item_class.as_deref(),
        info.as_ref().and_then(|i| i.class.as_deref()),
    );

    Ok(Item {
        item_class,
        filter_class,
        rarity,
        name,
        base_line,
        base_type,
        base_recovery: recovery,
        item_level,
        quality,
        rune_sockets,
        stack_size,
        unidentified,
        unidentified_tier,
        waystone_tier,
        corrupted,
        gem_level,
        defences,
        defences_source,
        unrecognised_lines,
    })
}

fn strip_suffixes(line: &str) -> &str {
    let mut l = line;
    while let Some(s) = SUFFIXES.iter().find_map(|x| l.strip_suffix(x)) {
        l = s;
    }
    l
}

fn starts_digit(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_digit())
}

/// The leading integer of a value, tolerating `+`, `,` separators and trailing text.
fn read_int(s: &str) -> Option<u32> {
    let s = s.strip_prefix('+').unwrap_or(s);
    let mut n: u64 = 0;
    let mut any = false;
    for c in s.chars() {
        if let Some(d) = c.to_digit(10) {
            n = n.saturating_mul(10).saturating_add(u64::from(d));
            any = true;
        } else if c == ',' && any {
            continue;
        } else {
            break;
        }
    }
    any.then(|| u32::try_from(n).unwrap_or(u32::MAX))
}

fn sat_u8(n: u32) -> u8 {
    u8::try_from(n).unwrap_or(u8::MAX)
}

fn tier_in_name(line: &str) -> Option<u8> {
    let (_, rest) = line.split_once("(Tier ")?;
    read_int(rest).map(sat_u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picker::dictionary::{BaseInfo, EmptyDictionary, SeedDictionary};

    const RING: &str = "Item Class: Rings\nRarity: Rare\nStorm Knot\nPrismatic Ring\n--------\nItem Level: 79\n--------\n+58 to maximum Life\n";

    fn parse(t: &str) -> Result<Item, ParseError> {
        parse_item(t, &EmptyDictionary)
    }

    /// The author's quarterstaff, copied from the active weapon set and from the inactive one
    /// (which adds the cannot-use notice and moves the name block down): the same item.
    #[test]
    fn the_inactive_weapon_set_copy_parses_like_the_active_one() {
        let body = "Dire Pole
Razor Quarterstaff
--------
Quality: +25% (augmented)
            Physical Damage: 114-200 (augmented)
--------
Sockets: S S 
--------
            Item Level: 82
--------
Corrupted
";
        let head = "Item Class: Quarterstaves
Rarity: Rare
";
        let active = parse(&format!("{head}{body}")).unwrap();
        let inactive = parse(&format!(
            "{head}You cannot use this item. Its stats will be ignored
--------
{body}"
        ))
        .unwrap();
        assert_eq!(inactive, active);
        assert_eq!(active.name, "Dire Pole");
        assert_eq!(active.base_line.as_deref(), Some("Razor Quarterstaff"));
        assert_eq!((active.quality, active.rune_sockets), (Some(25), 2));
        assert!(active.corrupted);
    }

    fn kind(t: &str) -> ParseErrorKind {
        parse(t).expect_err("refused").kind
    }

    #[test]
    fn lf_crlf_bom_and_zero_width_agree() {
        let a = parse(RING).unwrap();
        let crlf = RING.replace('\n', "\r\n");
        assert_eq!(parse(&crlf).unwrap(), a);
        let bom = format!("\u{feff}{RING}");
        assert_eq!(parse(&bom).unwrap(), a);
        let zw = RING.replace("Storm", "St\u{200b}orm");
        assert_eq!(parse(&zw).unwrap(), a);
        assert_eq!(a.item_level, Some(79));
        assert_eq!(a.base_type.as_deref(), Some("Prismatic Ring"));
    }

    #[test]
    fn size_and_emptiness() {
        let big = "a".repeat(MAX_INPUT_BYTES + 1);
        assert_eq!(kind(&big), ParseErrorKind::TooLong);
        assert_eq!(kind(""), ParseErrorKind::Empty);
        assert_eq!(kind(" \r\n\t \n"), ParseErrorKind::Empty);
        assert_eq!(
            kind("Item Class: Bows\0\nRarity: Rare"),
            ParseErrorKind::NotItemText
        );
        assert_eq!(
            kind("\u{1}\u{2}\u{ffff}binary"),
            ParseErrorKind::NotItemText
        );
        assert_eq!(kind("--------\n--------"), ParseErrorKind::Empty);
    }

    #[test]
    fn truncated_localised_and_plain() {
        assert_eq!(
            kind("Item Class: Bows\nRarity: Rare"),
            ParseErrorKind::Truncated
        );
        assert_eq!(
            kind("Objektklasse: Helme\nSeltenheit: Selten\nX\nY"),
            ParseErrorKind::Localised
        );
        assert_eq!(kind("Just a sentence."), ParseErrorKind::NotItemText);
        assert_eq!(
            kind("Item Class: Bows\nRarity: Epic\nName"),
            ParseErrorKind::NotItemText
        );
    }

    fn with_props(props: &str) -> Item {
        parse(&format!(
            "Item Class: Bows\nRarity: Rare\nA\nB\n--------\n{props}\n"
        ))
        .unwrap()
    }

    #[test]
    fn sockets_count_runes_only() {
        assert_eq!(with_props("Sockets: S S G").rune_sockets, 2);
        assert_eq!(with_props("Sockets: G G G G").rune_sockets, 0);
        assert_eq!(with_props("Item Level: 3").rune_sockets, 0);
    }

    #[test]
    fn numbers_and_levels() {
        assert_eq!(with_props("Quality: +20% (augmented)").quality, Some(20));
        assert_eq!(with_props("Stack Size: 1,043/5,000").stack_size, Some(1043));
        assert_eq!(with_props("Item Level: 80").item_level, Some(80));
        assert_eq!(with_props("Requires: Level 33").gem_level, None);
        assert_eq!(with_props("Level: 5").gem_level, Some(5));
        assert_eq!(
            with_props("Item Level: 99999999999999").item_level,
            Some(u32::MAX)
        );
    }

    #[test]
    fn defence_lines_versus_mod_lines() {
        assert_eq!(with_props("Armour: +10 to Armour").defences, None);
        let i = with_props("Armour: 71 (augmented)");
        let d = i.defences.unwrap();
        assert!(d.armour && !d.evasion && !d.energy_shield);
        assert_eq!(i.defences_source, Some(DefenceSource::Text));
    }

    #[test]
    fn every_defence_line_counts_augmented_or_not() {
        // A hybrid AR/ES base with a local armour mod only: still AR/ES, so the picked rule
        // matches the item it was picked from.
        let d = with_props("Armour: 300 (augmented)\nEnergy Shield: 80")
            .defences
            .unwrap();
        assert!(d.armour && !d.evasion && d.energy_shield);
        assert_eq!(d.label(), Some("AR/ES"));
        // Every line augmented (quality): presence decides.
        let d = with_props("Armour: 40 (augmented)\nEvasion Rating: 120 (augmented)")
            .defences
            .unwrap();
        assert!(d.armour && d.evasion && !d.energy_shield);
    }

    #[test]
    fn dictionary_hit_of_another_class_is_ignored() {
        let d = SeedDictionary::from_entries([BaseInfo {
            name: "Divine Orb".into(),
            class: Some("Stackable Currency".into()),
            defences: None,
        }]);
        let i = parse_item(
            "Item Class: Rings\nRarity: Magic\nRuby Ring of Divine Orb\n",
            &d,
        )
        .unwrap();
        assert_eq!(i.base_type, None);
        assert_eq!(i.filter_class.as_deref(), Some("Rings"));
        assert_eq!(i.base_recovery, BaseRecovery::ClassOnly);
        // with no class in the text, the dictionary class is used
        let i = parse_item("Rarity: Magic\nRuby Ring of Divine Orb\n", &d).unwrap();
        assert_eq!(i.base_type.as_deref(), Some("Divine Orb"));
        assert_eq!(i.filter_class.as_deref(), Some("Stackable Currency"));
    }

    #[test]
    fn base_from_dictionary_wins_over_text() {
        let d = SeedDictionary::from_entries([BaseInfo {
            name: "B".into(),
            class: Some("Bows".into()),
            defences: Some(DefenceBits {
                armour: false,
                evasion: true,
                energy_shield: false,
            }),
        }]);
        let i = parse_item(
            "Item Class: Bows\nRarity: Rare\nA\nB\n--------\nArmour: 5\n",
            &d,
        )
        .unwrap();
        assert_eq!(i.defences_source, Some(DefenceSource::Base));
        assert!(i.defences.unwrap().evasion);
    }

    #[test]
    fn quoted_base_degrades_to_class_only() {
        let i = parse("Item Class: Bows\nRarity: Rare\nName\nEvil \"Bow\"\n").unwrap();
        assert_eq!(i.base_type, None);
        assert_eq!(i.base_recovery, BaseRecovery::ClassOnly);
        assert_eq!(i.base_line.as_deref(), Some("Evil \"Bow\""));
    }

    #[test]
    fn unknown_lines_are_counted_not_fatal() {
        let i = with_props("Something odd\n{ Prefix Modifier \"x\" }\nAnother");
        assert_eq!(i.unrecognised_lines, 2);
    }
}
