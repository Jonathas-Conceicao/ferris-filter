//! The item picker core: copied item text to an [`Item`], the item to chips, the chips to the
//! pending rule.
//!
//! Deliberately UI-free: no GUI types, no file IO, no OS calls. The overlay draws it and feeds
//! it the clipboard text. Later submodules are reached by their path (`picker::parse`, ...).

pub mod aliases;
pub mod dictionary;
pub mod entries;
pub mod item;
pub mod matcher;
pub mod parse;
pub mod session;
pub mod spec;
pub mod state;

pub use dictionary::{
    BaseDictionary, BaseInfo, BaseMatch, ChainDictionary, EmptyDictionary, SeedDictionary,
};
pub use item::{
    BaseRecovery, DefenceBits, DefenceSource, Item, ItemRarity, ParseError, ParseErrorKind,
};
pub use spec::{DEFAULT_STYLE, NO_CONDITIONS_REASON, RuleSpec, quote_value};
