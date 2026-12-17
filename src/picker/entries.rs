//! The one table the author edits: one row per picker line, each building its chip.
//!
//! Two kinds of line. A **cycle** walks a ladder of stages, strict to loose, and wraps around
//! through `Any` (no condition). A **slider** is a number condition, always `>=`, whose far-left
//! stop is `Any`. Adding or removing a line is a one-row edit of [`ENTRIES`] (plus its two small
//! functions). Rarity is deliberately not a row: it is an operator plus a value, in `state.rs`.
//!
//! Every quoted value goes through [`quote_value`]; a value it refuses drops its stage.

use super::item::{Item, ItemRarity};
use super::spec::quote_value;
use crate::filter::group::COMBOS;
use crate::overlay::classes::ClassCatalog;

/// Item class whose items have no Unidentified tier line (the waystone tier says it all).
pub const WAYSTONES_CLASS: &str = "Waystones";
/// Item class whose items have no Rarity line.
pub const QUEST_ITEMS_CLASS: &str = "Quest Items";
/// What a line reads when it writes no condition.
pub const ANY_LABEL: &str = "Any";

/// Which line a chip is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryId {
    Base,
    Defences,
    Quality,
    Sockets,
    StackSize,
    WaystoneTier,
    UnidentifiedTier,
    Corrupted,
}

/// One position on a cycle's ladder.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// Bare condition line(s) with a short label for the line's value.
    Lines { label: String, lines: Vec<String> },
    /// A Simple Defences combination (mask over `group::COMBOS`).
    Defences { label: &'static str, mask: u8 },
    /// No condition (`Any`).
    Off,
}

impl Stage {
    pub fn is_off(&self) -> bool {
        matches!(self, Stage::Off)
    }

    pub fn label(&self) -> &str {
        match self {
            Stage::Lines { label, .. } => label,
            Stage::Defences { label, .. } => label,
            Stage::Off => ANY_LABEL,
        }
    }

    /// Equality on what the stage writes (lines or mask), ignoring the label.
    pub fn same_effect(&self, other: &Stage) -> bool {
        match (self, other) {
            (Stage::Lines { lines: a, .. }, Stage::Lines { lines: b, .. }) => a == b,
            (Stage::Defences { mask: a, .. }, Stage::Defences { mask: b, .. }) => a == b,
            (Stage::Off, Stage::Off) => true,
            _ => false,
        }
    }
}

/// A `>=` number condition; `value: None` is `Any` (no line).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slider {
    pub keyword: &'static str,
    pub value: Option<u32>,
    /// The item's own value, which a click on the line's text toggles to.
    pub item_value: Option<u32>,
    /// Smallest value that writes a line (the stop left of it is `Any`).
    pub min: u32,
    pub max: u32,
}

impl Slider {
    fn new(keyword: &'static str, item_value: Option<u32>, default_on: bool) -> Self {
        let (lo, hi, _) = crate::overlay::grammar::slider_range(keyword);
        // `>= 0` matches everything: the smallest real stop is 1.
        let min = u32::try_from(lo).unwrap_or(1).max(1);
        let max = u32::try_from(hi).unwrap_or(min).max(min);
        // A value beyond the editor's range (corruption can exceed it) widens the slider.
        let max = item_value.map_or(max, |v| max.max(v));
        let item_value = item_value.map(|v| v.max(min));
        Self {
            keyword,
            value: if default_on { item_value } else { None },
            item_value,
            min,
            max,
        }
    }

    /// The condition line, or `None` at `Any`.
    pub fn line(&self) -> Option<String> {
        self.value.map(|n| format!("{} >= {n}", self.keyword))
    }

    /// Sets the value, clamped into the slider; `None` is `Any`.
    pub fn set(&mut self, value: Option<u32>) {
        self.value = value.map(|n| n.clamp(self.min, self.max));
    }

    /// `Any` <-> the item's value (the smallest stop when the item has none).
    pub fn toggle(&mut self) {
        self.value = match self.value {
            Some(_) => None,
            None => Some(self.item_value.unwrap_or(self.min)),
        };
    }

    /// The value's text: `>= n`, or `Any`.
    pub fn label(&self) -> String {
        self.value
            .map_or_else(|| ANY_LABEL.to_string(), |n| format!(">= {n}"))
    }
}

/// What a line holds.
#[derive(Debug, Clone, PartialEq)]
pub enum ChipKind {
    /// A ladder and the stage it sits on.
    Cycle {
        stages: Vec<Stage>,
        at: usize,
    },
    Slider(Slider),
}

/// What a builder may consult besides the item.
pub struct Ctx<'a> {
    pub classes: &'a ClassCatalog,
}

/// One row of the table.
pub struct Entry {
    pub id: EntryId,
    pub label: &'static str,
    pub applies: fn(&Item, &Ctx) -> bool,
    pub build: fn(&Item, &Ctx) -> ChipKind,
}

/// The lines, in output order.
pub const ENTRIES: &[Entry] = &[
    Entry {
        id: EntryId::Base,
        label: "Base",
        applies: base_applies,
        build: base_build,
    },
    Entry {
        id: EntryId::Defences,
        label: "Defences",
        applies: defences_applies,
        build: defences_build,
    },
    Entry {
        id: EntryId::Quality,
        label: "Quality",
        applies: quality_applies,
        build: quality_build,
    },
    Entry {
        id: EntryId::Sockets,
        label: "Sockets",
        applies: sockets_applies,
        build: sockets_build,
    },
    Entry {
        id: EntryId::StackSize,
        label: "Stack size",
        applies: stack_applies,
        build: stack_build,
    },
    Entry {
        id: EntryId::WaystoneTier,
        label: "Waystone tier",
        applies: waystone_applies,
        build: waystone_build,
    },
    Entry {
        id: EntryId::UnidentifiedTier,
        label: "Unidentified tier",
        applies: unid_applies,
        build: unid_build,
    },
    Entry {
        id: EntryId::Corrupted,
        label: "Corrupted",
        applies: corrupted_applies,
        build: corrupted_build,
    },
];

/// The overlay class picker's group holding `class` (never the documentation alias map of config.json).
pub fn group_of<'c>(
    classes: &'c ClassCatalog,
    class: &str,
) -> Option<&'c (&'static str, Vec<String>)> {
    classes
        .groups()
        .iter()
        .find(|(_, v)| v.iter().any(|c| c == class))
}

/// Drops a stage with the same effect as the previous kept one and ends with exactly one `Off`.
pub fn dedupe(stages: Vec<Stage>) -> Vec<Stage> {
    let mut out: Vec<Stage> = Vec::new();
    for s in stages {
        if s.is_off() {
            continue;
        }
        if out.last().is_some_and(|p| p.same_effect(&s)) {
            continue;
        }
        out.push(s);
    }
    out.push(Stage::Off);
    out
}

fn cycle(stages: Vec<Stage>) -> ChipKind {
    ChipKind::Cycle { stages, at: 0 }
}

fn lines(label: String, line: String) -> Stage {
    Stage::Lines {
        label,
        lines: vec![line],
    }
}

fn is_class(item: &Item, class: &str) -> bool {
    item.filter_class.as_deref() == Some(class) || item.item_class.as_deref() == Some(class)
}

// ---- Base ----

fn base_stages(item: &Item, ctx: &Ctx) -> Vec<Stage> {
    let mut v = Vec::new();
    if let Some(base) = item.base_type.as_deref()
        && let Some(q) = quote_value(base)
    {
        v.push(lines(base.to_string(), format!("BaseType == {q}")));
    }
    if let Some(class) = item.filter_class.as_deref()
        && let Some(q) = quote_value(class)
    {
        v.push(lines(
            ClassCatalog::display_name(class).to_string(),
            format!("Class == {q}"),
        ));
        // Currency and gems stop at their class (see below), so they get no group stage.
        let named_only = matches!(item.rarity, ItemRarity::Currency | ItemRarity::Gem);
        if !named_only
            && let Some((label, members)) = group_of(ctx.classes, class)
            && members.len() > 1
        {
            let quoted: Option<Vec<String>> = members.iter().map(|m| quote_value(m)).collect();
            if let Some(quoted) = quoted {
                v.push(lines(
                    (*label).to_string(),
                    format!("Class == {}", quoted.join(" ")),
                ));
            }
        }
    }
    let mut v = dedupe(v);
    // Currency and gems: the named item or its class, never Any (a rule for every currency or
    // every gem is not what a pick is for).
    if matches!(item.rarity, ItemRarity::Currency | ItemRarity::Gem)
        && v.len() > 2
        && v.last().is_some_and(Stage::is_off)
    {
        v.pop();
    }
    v
}

fn base_applies(item: &Item, ctx: &Ctx) -> bool {
    base_stages(item, ctx).len() > 1
}

fn base_build(item: &Item, ctx: &Ctx) -> ChipKind {
    cycle(base_stages(item, ctx))
}

// ---- numbers ----

fn ge(keyword: &str, n: u32) -> Stage {
    lines(format!(">= {n}"), format!("{keyword} >= {n}"))
}

/// Whether a clipboard number is a real value for `keyword`: 0 makes a `>= 0` tautology and an
/// out-of-range (or saturated) value is nonsense, so neither becomes a line.
/// An item that does not stack has stack size 1, so `StackSize >= 1` would match everything:
/// that line starts at 2.
fn plausible(keyword: &str, n: u32) -> bool {
    let (lo, hi) = match keyword {
        "Quality" => (1, 100),
        "StackSize" => (2, u32::MAX - 1),
        // The ranges the overlay's sliders use for these conditions.
        _ => {
            let (lo, hi, _) = crate::overlay::grammar::slider_range(keyword);
            (
                u32::try_from(lo).unwrap_or(1).max(1),
                u32::try_from(hi).unwrap_or(0),
            )
        }
    };
    (lo..=hi).contains(&n)
}

/// The item's own quality, when it is a real value.
fn own_quality(item: &Item) -> Option<u32> {
    item.quality.filter(|q| plausible("Quality", *q))
}

/// Always on gear-like items and on skill gems (at `Any` when the item has no quality), and on
/// anything else that has quality. Support gems and uncut gems take no quality.
fn quality_applies(item: &Item, _: &Ctx) -> bool {
    let skill_gem = item.rarity == ItemRarity::Gem
        && (item.item_class.as_deref() == Some("Skill Gems")
            || item.filter_class.as_deref() == Some("Skill Gems"));
    gear_like(item) || skill_gem || own_quality(item).is_some()
}

fn quality_build(item: &Item, _: &Ctx) -> ChipKind {
    let own = own_quality(item);
    ChipKind::Slider(Slider::new("Quality", own, own.is_some()))
}

/// The item's own socket count, when it has sockets.
fn own_sockets(item: &Item) -> Option<u32> {
    (item.rune_sockets > 0).then(|| u32::from(item.rune_sockets))
}

/// Always on gear-like weapons and armour (at `Any` when the item has no sockets), and on
/// anything else that has sockets.
fn sockets_applies(item: &Item, ctx: &Ctx) -> bool {
    let socketable = item.filter_class.as_deref().is_some_and(|c| {
        ctx.classes
            .groups()
            .iter()
            .any(|(g, v)| matches!(*g, "WEAPONS" | "ARMOUR") && v.iter().any(|x| x == c))
    });
    (gear_like(item) && socketable) || own_sockets(item).is_some()
}

fn sockets_build(item: &Item, _: &Ctx) -> ChipKind {
    let own = own_sockets(item);
    ChipKind::Slider(Slider::new("Sockets", own, own.is_some()))
}

fn stack_applies(item: &Item, _: &Ctx) -> bool {
    item.stack_size.is_some_and(|n| plausible("StackSize", n))
}

fn stack_build(item: &Item, _: &Ctx) -> ChipKind {
    cycle(dedupe(vec![ge("StackSize", item.stack_size.unwrap_or(0))]))
}

fn waystone_applies(item: &Item, _: &Ctx) -> bool {
    item.waystone_tier
        .is_some_and(|n| plausible("WaystoneTier", u32::from(n)))
}

fn waystone_build(item: &Item, _: &Ctx) -> ChipKind {
    let n = item.waystone_tier.unwrap_or(0);
    cycle(dedupe(vec![
        lines(format!("== {n}"), format!("WaystoneTier == {n}")),
        ge("WaystoneTier", u32::from(n)),
    ]))
}

/// Gear-like: a Normal / Magic / Rare / Unique item that is not a stack, a waystone or a quest
/// item (currency and gems have their own rarities).
fn gear_like(item: &Item) -> bool {
    matches!(
        item.rarity,
        ItemRarity::Normal | ItemRarity::Magic | ItemRarity::Rare | ItemRarity::Unique
    ) && item.stack_size.is_none()
        && !is_class(item, WAYSTONES_CLASS)
        && !is_class(item, QUEST_ITEMS_CLASS)
}

/// Always on gear-like items, also identified ones (where it starts at `Any`).
fn unid_applies(item: &Item, _: &Ctx) -> bool {
    gear_like(item)
}

fn unid_build(item: &Item, _: &Ctx) -> ChipKind {
    let tier = item
        .unidentified_tier
        .map(u32::from)
        .filter(|n| plausible("UnidentifiedItemTier", *n));
    let own = if item.unidentified { tier } else { None };
    ChipKind::Slider(Slider::new("UnidentifiedItemTier", own, own.is_some()))
}

// ---- Corrupted / Defences ----

/// Always shown: `Any`, `No`, `Yes`, starting at `Yes` on a corrupted item, else `Any`.
fn corrupted_applies(_: &Item, _: &Ctx) -> bool {
    true
}

fn corrupted_build(item: &Item, _: &Ctx) -> ChipKind {
    ChipKind::Cycle {
        stages: vec![
            Stage::Off,
            lines("No".into(), "Corrupted False".into()),
            lines("Yes".into(), "Corrupted True".into()),
        ],
        at: if item.corrupted { 2 } else { 0 },
    }
}

/// Defences needs a class: without a Base line to keep a class line, no Defences line.
fn defences_applies(item: &Item, ctx: &Ctx) -> bool {
    item.defences.and_then(|d| d.combo_mask()).is_some() && base_applies(item, ctx)
}

fn defences_build(item: &Item, _: &Ctx) -> ChipKind {
    let mut v = Vec::new();
    if let Some(d) = item.defences
        && let (Some(mask), Some(label)) = (d.combo_mask(), d.label())
    {
        debug_assert!(COMBOS.iter().any(|c| c.0 == label));
        v.push(Stage::Defences { label, mask });
    }
    cycle(dedupe(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picker::item::{BaseRecovery, DefenceBits};

    pub(crate) fn catalog() -> ClassCatalog {
        let dir = env!("CARGO_MANIFEST_DIR");
        let cfg = crate::loader::load_config(
            &format!("{dir}/config.json"),
            &format!("{dir}/tests/fixtures/seed-styles.json"),
        )
        .unwrap();
        ClassCatalog::from_config(&cfg)
    }

    pub(crate) fn item(class: Option<&str>, base: Option<&str>, rarity: ItemRarity) -> Item {
        Item {
            item_class: class.map(str::to_string),
            filter_class: class.map(str::to_string),
            rarity,
            name: base.unwrap_or("x").to_string(),
            base_line: None,
            base_type: base.map(str::to_string),
            base_recovery: BaseRecovery::SecondLine,
            item_level: None,
            quality: None,
            rune_sockets: 0,
            stack_size: None,
            unidentified: false,
            unidentified_tier: None,
            waystone_tier: None,
            corrupted: false,
            gem_level: None,
            defences: None,
            defences_source: None,
            unrecognised_lines: 0,
        }
    }

    fn built(id: EntryId, it: &Item) -> Option<ChipKind> {
        let cat = catalog();
        let ctx = Ctx { classes: &cat };
        let e = ENTRIES.iter().find(|e| e.id == id).unwrap();
        (e.applies)(it, &ctx).then(|| (e.build)(it, &ctx))
    }

    fn ladder_of(id: EntryId, it: &Item) -> Option<Vec<Stage>> {
        match built(id, it)? {
            ChipKind::Cycle { stages, .. } => Some(stages),
            ChipKind::Slider(_) => panic!("{id:?} is a slider"),
        }
    }

    fn slider_of(id: EntryId, it: &Item) -> Option<Slider> {
        match built(id, it)? {
            ChipKind::Slider(s) => Some(s),
            ChipKind::Cycle { .. } => panic!("{id:?} is a cycle"),
        }
    }

    fn texts(st: &[Stage]) -> Vec<String> {
        st.iter()
            .map(|s| match s {
                Stage::Lines { lines, .. } => lines.join(" | "),
                Stage::Defences { label, mask } => format!("def {label} {mask}"),
                Stage::Off => "off".into(),
            })
            .collect()
    }

    #[test]
    fn table_has_eight_rows_once_each() {
        assert_eq!(ENTRIES.len(), 8);
        for (i, e) in ENTRIES.iter().enumerate() {
            assert!(ENTRIES.iter().skip(i + 1).all(|o| o.id != e.id));
        }
        assert_eq!(Stage::Off.label(), "Any");
    }

    #[test]
    fn base_ladder_walks_base_class_group() {
        let cat = catalog();
        let armour = cat
            .groups()
            .iter()
            .find(|g| g.0 == "ARMOUR")
            .unwrap()
            .1
            .clone();
        let it = item(
            Some("Body Armours"),
            Some("Soldier Cuirass"),
            ItemRarity::Rare,
        );
        let st = ladder_of(EntryId::Base, &it).unwrap();
        let group_line = format!(
            "Class == {}",
            armour
                .iter()
                .map(|c| format!("\"{c}\""))
                .collect::<Vec<_>>()
                .join(" ")
        );
        assert_eq!(
            texts(&st),
            [
                "BaseType == \"Soldier Cuirass\"".to_string(),
                "Class == \"Body Armours\"".to_string(),
                group_line,
                "off".to_string()
            ]
        );
        assert_eq!(st[2].label(), "ARMOUR");
        assert_eq!(st[3].label(), "Any");
    }

    #[test]
    fn base_class_only_and_gem_and_none() {
        // A class outside the catalog has no group stage.
        let it = item(Some("Sanctified Relics"), None, ItemRarity::Unique);
        assert_eq!(
            texts(&ladder_of(EntryId::Base, &it).unwrap()),
            ["Class == \"Sanctified Relics\"", "off"]
        );
        let mut gem = item(None, Some("Fireball"), ItemRarity::Gem);
        gem.filter_class = None;
        assert_eq!(
            texts(&ladder_of(EntryId::Base, &gem).unwrap()),
            ["BaseType == \"Fireball\"", "off"]
        );
        let none = item(None, None, ItemRarity::Normal);
        assert!(built(EntryId::Base, &none).is_none());
    }

    #[test]
    fn base_uses_the_filter_class() {
        let mut it = item(Some("Socketables"), Some("Rune"), ItemRarity::Normal);
        it.filter_class = Some("Augment".into());
        let st = ladder_of(EntryId::Base, &it).unwrap();
        assert_eq!(texts(&st)[1], "Class == \"Augment\"");
    }

    #[test]
    fn refused_base_drops_its_stage() {
        let it = item(
            Some("Sanctified Relics"),
            Some("Bad\"Name"),
            ItemRarity::Rare,
        );
        assert_eq!(
            texts(&ladder_of(EntryId::Base, &it).unwrap()),
            ["Class == \"Sanctified Relics\"", "off"]
        );
    }

    #[test]
    fn a_relic_cycles_through_the_other_group() {
        let it = item(Some("Relics"), Some("Vase Relic"), ItemRarity::Unique);
        let ladder = texts(&ladder_of(EntryId::Base, &it).unwrap());
        assert_eq!(ladder[0], "BaseType == \"Vase Relic\"");
        assert_eq!(ladder[1], "Class == \"Relics\"");
        // Wombgifts sit in ENDGAME beside Breachstones, so OTHER is just these two.
        assert_eq!(ladder[2], "Class == \"Relics\" \"Quest Items\"");
        assert_eq!(ladder[3], "off");
        // Not gear: no Quality or Sockets lines of its own.
        assert!(built(EntryId::Sockets, &it).is_none());
    }

    #[test]
    fn map_fragments_show_as_fragments_but_write_the_class() {
        let it = item(
            Some("Map Fragments"),
            Some("Simulacrum Splinter"),
            ItemRarity::Normal,
        );
        let ladder = ladder_of(EntryId::Base, &it).unwrap();
        match &ladder[1] {
            Stage::Lines { label, lines } => {
                assert_eq!(label, "Fragments");
                assert_eq!(lines, &["Class == \"Map Fragments\""]);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn currency_and_gem_bases_have_no_any() {
        for (class, base, rarity) in [
            ("Stackable Currency", "Divine Orb", ItemRarity::Currency),
            ("Skill Gems", "Temporal Chains", ItemRarity::Gem),
            ("Support Gems", "Faster Projectiles", ItemRarity::Gem),
        ] {
            let it = item(Some(class), Some(base), rarity);
            let ladder = texts(&ladder_of(EntryId::Base, &it).unwrap());
            assert_eq!(
                ladder,
                [
                    format!("BaseType == \"{base}\""),
                    format!("Class == \"{class}\"")
                ],
                "{class}"
            );
        }
    }

    #[test]
    fn quality_and_sockets_are_sliders_at_the_item_value() {
        let mut it = item(Some("Rings"), Some("Ruby Ring"), ItemRarity::Rare);
        // Gear without quality or sockets still has both lines, at Any; a click gives the
        // slider's lowest value.
        let mut q = slider_of(EntryId::Quality, &it).unwrap();
        assert_eq!((q.value, q.item_value), (None, None));
        q.toggle();
        assert_eq!(q.value, Some(1));
        // Rings take no sockets: no Sockets line unless the item has some.
        assert!(built(EntryId::Sockets, &it).is_none());
        let gloves = item(Some("Gloves"), Some("Pauascale Gloves"), ItemRarity::Rare);
        assert_eq!(slider_of(EntryId::Sockets, &gloves).unwrap().value, None);
        assert_eq!(slider_of(EntryId::Quality, &gloves).unwrap().value, None);
        let orb = item(
            Some("Stackable Currency"),
            Some("Divine Orb"),
            ItemRarity::Currency,
        );
        assert!(built(EntryId::Quality, &orb).is_none());
        // A skill gem without quality still has the line, at Any; support and uncut gems have
        // none.
        let mut gem = item(Some("Skill Gems"), Some("Temporal Chains"), ItemRarity::Gem);

        assert_eq!(slider_of(EntryId::Quality, &gem).unwrap().value, None);
        for class in ["Uncut Skill Gems", "Support Gems"] {
            gem.item_class = Some(class.into());
            gem.filter_class = Some(class.into());
            assert!(built(EntryId::Quality, &gem).is_none(), "{class}");
        }
        assert!(built(EntryId::Sockets, &orb).is_none());
        it.quality = Some(20);
        it.rune_sockets = 2;
        let q = slider_of(EntryId::Quality, &it).unwrap();
        assert_eq!(q.value, Some(20));
        assert_eq!(q.line().as_deref(), Some("Quality >= 20"));
        assert_eq!((q.min, q.max), (1, 30));
        let s = slider_of(EntryId::Sockets, &it).unwrap();
        assert_eq!(s.line().as_deref(), Some("Sockets >= 2"));
        assert_eq!((s.min, s.max), (1, 6));
        // corruption beyond the editor's range widens the slider
        it.quality = Some(35);
        assert_eq!(slider_of(EntryId::Quality, &it).unwrap().max, 35);
        // degenerate clipboard numbers make no line: gear reads Any
        it.quality = Some(0);
        assert_eq!(slider_of(EntryId::Quality, &it).unwrap().value, None);
        it.quality = Some(u32::MAX);
        assert_eq!(slider_of(EntryId::Quality, &it).unwrap().value, None);
    }

    #[test]
    fn slider_toggles_sets_and_clamps() {
        let mut s = Slider::new("Quality", Some(20), true);
        assert_eq!(s.label(), ">= 20");
        s.toggle();
        assert_eq!((s.value, s.line(), s.label()), (None, None, "Any".into()));
        s.toggle();
        assert_eq!(s.value, Some(20));
        s.set(Some(99));
        assert_eq!(s.value, Some(30));
        s.set(Some(0));
        assert_eq!(s.value, Some(1));
        s.set(None);
        assert_eq!(s.line(), None);
        // no item value: the toggle goes to the smallest real stop
        let mut u = Slider::new("UnidentifiedItemTier", None, false);
        assert_eq!(u.value, None);
        u.toggle();
        assert_eq!(u.line().as_deref(), Some("UnidentifiedItemTier >= 1"));
    }

    #[test]
    fn stack_size_ladder() {
        let mut it = item(
            Some("Stackable Currency"),
            Some("Chaos Orb"),
            ItemRarity::Currency,
        );
        it.stack_size = Some(7);
        assert_eq!(
            texts(&ladder_of(EntryId::StackSize, &it).unwrap()),
            ["StackSize >= 7", "off"]
        );
        for bad in [0, 1, u32::MAX] {
            it.stack_size = Some(bad);
            assert!(built(EntryId::StackSize, &it).is_none(), "{bad}");
        }
        it.stack_size = Some(2);
        assert_eq!(
            texts(&ladder_of(EntryId::StackSize, &it).unwrap()),
            ["StackSize >= 2", "off"]
        );
    }

    #[test]
    fn waystone_tier_ladder() {
        let mut it = item(Some("Waystones"), Some("Waystone"), ItemRarity::Normal);
        it.waystone_tier = Some(16);
        assert_eq!(
            texts(&ladder_of(EntryId::WaystoneTier, &it).unwrap()),
            ["WaystoneTier == 16", "WaystoneTier >= 16", "off"]
        );
        for bad in [0, 255] {
            it.waystone_tier = Some(bad);
            assert!(built(EntryId::WaystoneTier, &it).is_none(), "{bad}");
        }
    }

    #[test]
    fn unidentified_tier_on_every_gear_like_item() {
        let mut ring = item(Some("Rings"), Some("Ruby Ring"), ItemRarity::Magic);
        // identified: shown at Any
        let s = slider_of(EntryId::UnidentifiedTier, &ring).unwrap();
        assert_eq!((s.value, s.item_value), (None, None));
        assert_eq!((s.min, s.max), (1, 5));
        // unidentified: at its tier
        ring.unidentified = true;
        ring.unidentified_tier = Some(4);
        let s = slider_of(EntryId::UnidentifiedTier, &ring).unwrap();
        assert_eq!(s.line().as_deref(), Some("UnidentifiedItemTier >= 4"));
        // a nonsense tier starts at Any
        ring.unidentified_tier = Some(255);
        assert_eq!(
            slider_of(EntryId::UnidentifiedTier, &ring).unwrap().value,
            None
        );
        for r in [ItemRarity::Normal, ItemRarity::Rare, ItemRarity::Unique] {
            ring.rarity = r;
            assert!(built(EntryId::UnidentifiedTier, &ring).is_some(), "{r:?}");
        }
        // not gear-like
        for (class, rarity) in [
            ("Stackable Currency", ItemRarity::Currency),
            ("Skill Gems", ItemRarity::Gem),
            (WAYSTONES_CLASS, ItemRarity::Rare),
            (QUEST_ITEMS_CLASS, ItemRarity::Normal),
        ] {
            let it = item(Some(class), Some("X"), rarity);
            assert!(built(EntryId::UnidentifiedTier, &it).is_none(), "{class}");
        }
        let mut stack = item(Some("Socketables"), Some("Rune"), ItemRarity::Normal);
        stack.stack_size = Some(3);
        assert!(built(EntryId::UnidentifiedTier, &stack).is_none());
    }

    #[test]
    fn corrupted_is_always_shown_any_no_yes() {
        let mut it = item(Some("Rings"), Some("Ruby Ring"), ItemRarity::Rare);
        let Some(ChipKind::Cycle { stages, at }) = built(EntryId::Corrupted, &it) else {
            panic!("Corrupted is a cycle");
        };
        assert_eq!(texts(&stages), ["off", "Corrupted False", "Corrupted True"]);
        assert_eq!(stages[0].label(), "Any");
        assert_eq!(stages[1].label(), "No");
        assert_eq!(stages[2].label(), "Yes");
        assert_eq!(at, 0);
        it.corrupted = true;
        let Some(ChipKind::Cycle { at, .. }) = built(EntryId::Corrupted, &it) else {
            panic!("Corrupted is a cycle");
        };
        assert_eq!(at, 2);
        let orb = item(
            Some("Stackable Currency"),
            Some("Divine Orb"),
            ItemRarity::Currency,
        );
        assert!(built(EntryId::Corrupted, &orb).is_some());
    }

    #[test]
    fn defences() {
        let mut it = item(Some("Rings"), Some("Ruby Ring"), ItemRarity::Rare);
        assert!(built(EntryId::Defences, &it).is_none());
        it.defences = Some(DefenceBits {
            armour: true,
            evasion: false,
            energy_shield: true,
        });
        let st = ladder_of(EntryId::Defences, &it).unwrap();
        assert_eq!(
            st,
            vec![
                Stage::Defences {
                    label: "AR/ES",
                    mask: 1 << 4
                },
                Stage::Off
            ]
        );
        it.defences = Some(DefenceBits {
            armour: false,
            evasion: false,
            energy_shield: false,
        });
        assert!(built(EntryId::Defences, &it).is_none());
    }

    #[test]
    fn every_ladder_has_one_off_and_no_repeats() {
        let mut full = item(
            Some("Body Armours"),
            Some("Soldier Cuirass"),
            ItemRarity::Rare,
        );
        full.quality = Some(1);
        full.rune_sockets = 1;
        full.unidentified_tier = Some(1);
        full.waystone_tier = Some(1);
        full.corrupted = true;
        full.defences = Some(DefenceBits {
            armour: true,
            evasion: false,
            energy_shield: false,
        });
        let ring = item(Some("Rings"), Some("Ruby Ring"), ItemRarity::Magic);
        for it in [full, ring] {
            let cat = catalog();
            let ctx = Ctx { classes: &cat };
            for e in ENTRIES {
                if !(e.applies)(&it, &ctx) {
                    continue;
                }
                let ChipKind::Cycle { stages: st, at } = (e.build)(&it, &ctx) else {
                    continue;
                };
                assert!(at < st.len());
                assert_eq!(st.iter().filter(|s| s.is_off()).count(), 1);
                for w in st.windows(2) {
                    assert!(!w[0].same_effect(&w[1]), "{:?}", w);
                }
            }
        }
    }

    #[test]
    fn production_code_has_no_equipment_class_literals() {
        let src = include_str!("entries.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap();
        assert!(!prod.contains("\"Body Armours\""));
        assert!(!prod.contains("\"Rings\""));
    }
}
