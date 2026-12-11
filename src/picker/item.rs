//! The parsed item and the contracts around it: rarity, base recovery, defence bits, refusals.
//!
//! No GUI types, no file IO.

use crate::filter::group::COMBOS;

/// Largest item text accepted, in bytes.
pub const MAX_INPUT_BYTES: usize = 64 * 1024;
/// Longest value (base or class name) that may become a quoted filter token.
pub const MAX_BASE_CHARS: usize = 128;

/// The rarity word of `Rarity: <word>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
}

impl ItemRarity {
    /// The four rarities a filter `Rarity` line can name, in filter order.
    pub const FILTER_RARITIES: [ItemRarity; 4] = [
        ItemRarity::Normal,
        ItemRarity::Magic,
        ItemRarity::Rare,
        ItemRarity::Unique,
    ];

    /// Parses the word after `Rarity: ` (English only).
    pub fn from_text(s: &str) -> Option<Self> {
        match s.trim() {
            "Normal" => Some(Self::Normal),
            "Magic" => Some(Self::Magic),
            "Rare" => Some(Self::Rare),
            "Unique" => Some(Self::Unique),
            "Currency" => Some(Self::Currency),
            "Gem" => Some(Self::Gem),
            _ => None,
        }
    }

    /// The word a filter `Rarity` line uses; `None` for Currency and Gem.
    pub fn filter_word(self) -> Option<&'static str> {
        match self {
            Self::Normal => Some("Normal"),
            Self::Magic => Some("Magic"),
            Self::Rare => Some("Rare"),
            Self::Unique => Some("Unique"),
            Self::Currency | Self::Gem => None,
        }
    }

    /// Display label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Magic => "Magic",
            Self::Rare => "Rare",
            Self::Unique => "Unique",
            Self::Currency => "Currency",
            Self::Gem => "Gem",
        }
    }
}

/// How the base type of an item was recovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseRecovery {
    SecondLine,
    SingleLine,
    MagicName,
    UnidentifiedBase,
    Waystone,
    UncutGem,
    GemName,
    ClassOnly,
}

impl BaseRecovery {
    /// The corpus sidecar spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SecondLine => "second-line",
            Self::SingleLine => "single-line",
            Self::MagicName => "magic-name",
            Self::UnidentifiedBase => "unidentified-base",
            Self::Waystone => "waystone",
            Self::UncutGem => "uncut-gem",
            Self::GemName => "gem-name",
            Self::ClassOnly => "class-only",
        }
    }
}

/// Which of the three defence types a base has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefenceBits {
    pub armour: bool,
    pub evasion: bool,
    pub energy_shield: bool,
}

impl DefenceBits {
    /// Position in `group::COMBOS` whose membership equals these bits; `None` when all are false.
    pub fn combo_index(self) -> Option<usize> {
        let m = [self.armour, self.evasion, self.energy_shield];
        COMBOS.iter().position(|(_, _, c)| *c == m)
    }

    /// `1 << combo_index`.
    pub fn combo_mask(self) -> Option<u8> {
        self.combo_index().map(|i| 1u8 << i)
    }

    /// The COMBOS label, e.g. `Full AR`.
    pub fn label(self) -> Option<&'static str> {
        self.combo_index().map(|i| COMBOS[i].0)
    }
}

/// Where the defence bits came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefenceSource {
    Base,
    Text,
}

/// One parsed item.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// The text's `Item Class:` value, verbatim.
    pub item_class: Option<String>,
    /// The filter class, after the alias table.
    pub filter_class: Option<String>,
    pub rarity: ItemRarity,
    /// First name line.
    pub name: String,
    /// Second name line verbatim, when present.
    pub base_line: Option<String>,
    /// `None` = class only.
    pub base_type: Option<String>,
    pub base_recovery: BaseRecovery,
    pub item_level: Option<u32>,
    pub quality: Option<u32>,
    pub rune_sockets: u8,
    pub stack_size: Option<u32>,
    pub unidentified: bool,
    pub unidentified_tier: Option<u8>,
    pub waystone_tier: Option<u8>,
    pub corrupted: bool,
    pub gem_level: Option<u32>,
    pub defences: Option<DefenceBits>,
    pub defences_source: Option<DefenceSource>,
    pub unrecognised_lines: usize,
}

impl Item {
    /// The base type, else the filter class.
    pub fn display_base(&self) -> Option<&str> {
        self.base_type.as_deref().or(self.filter_class.as_deref())
    }

    /// The unique's own name, for its own art: only an identified Unique with a name line over
    /// its base line (an unidentified one shows just its base).
    pub fn unique_name(&self) -> Option<&str> {
        (self.rarity == ItemRarity::Unique
            && !self.unidentified
            && self.base_line.is_some()
            && !self.name.is_empty())
        .then_some(self.name.as_str())
    }
}

/// Why a text was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseErrorKind {
    Empty,
    TooLong,
    Localised,
    NotItemText,
    Truncated,
}

/// A refusal with its user-facing reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub reason: String,
}

impl ParseError {
    pub fn new(kind: ParseErrorKind) -> Self {
        let reason = match kind {
            ParseErrorKind::Empty => "Nothing was copied: the clipboard text is empty.",
            ParseErrorKind::TooLong => "The copied text is too long to be item text.",
            ParseErrorKind::Localised => {
                "The item text looks localised; only English game text can be picked."
            }
            ParseErrorKind::NotItemText => "The copied text is not PoE2 item text.",
            ParseErrorKind::Truncated => "The item text is truncated: it has no item name.",
        };
        Self {
            kind,
            reason: reason.to_string(),
        }
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rarity_words() {
        assert_eq!(ItemRarity::from_text("Rare"), Some(ItemRarity::Rare));
        assert_eq!(ItemRarity::from_text("Selten"), None);
        assert_eq!(ItemRarity::Currency.filter_word(), None);
        assert_eq!(ItemRarity::Unique.filter_word(), Some("Unique"));
        assert_eq!(ItemRarity::FILTER_RARITIES.len(), 4);
        assert_eq!(ItemRarity::Gem.label(), "Gem");
    }

    #[test]
    fn recovery_spellings() {
        assert_eq!(BaseRecovery::MagicName.as_str(), "magic-name");
        assert_eq!(BaseRecovery::ClassOnly.as_str(), "class-only");
        assert_eq!(BaseRecovery::UnidentifiedBase.as_str(), "unidentified-base");
    }

    #[test]
    fn defence_bits_map_to_combos() {
        let b = DefenceBits {
            armour: true,
            evasion: false,
            energy_shield: true,
        };
        assert_eq!(b.label(), Some("AR/ES"));
        assert_eq!(b.combo_mask(), Some(1 << 4));
        let none = DefenceBits {
            armour: false,
            evasion: false,
            energy_shield: false,
        };
        assert_eq!(none.combo_index(), None);
        assert_eq!(none.combo_mask(), None);
        assert_eq!(none.label(), None);
    }

    #[test]
    fn parse_error_reasons() {
        let cases = [
            (ParseErrorKind::Empty, "empty"),
            (ParseErrorKind::Localised, "localised"),
            (ParseErrorKind::NotItemText, "not poe2 item text"),
            (ParseErrorKind::Truncated, "truncated"),
        ];
        for (k, w) in cases {
            let e = ParseError::new(k);
            assert!(e.reason.to_lowercase().contains(w), "{}", e);
            assert_eq!(e.kind, k);
        }
    }
}
