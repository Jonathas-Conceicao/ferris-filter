//! The picker state: one chip per applicable line, the Rarity line, the style and the name.
//!
//! A cycle line's `advance` is the next stage and `retreat` the previous one, both wrapping
//! around through `Any`. On a slider line both toggle between the item's value and `Any`, and
//! [`PickerState::set_slider`] moves it. Rarity is an operator plus a value, each cycled the
//! same way; a combination matching every rarity writes no line.
//!
//! No GUI types, no file IO.

use super::entries::{ChipKind, Ctx, ENTRIES, EntryId, QUEST_ITEMS_CLASS, Slider, Stage};
use super::item::{Item, ItemRarity};
use super::spec::{DEFAULT_STYLE, RuleSpec};

/// Longest rule name kept.
pub const MAX_NAME_CHARS: usize = 200;

/// Strips control characters, trims and caps the length of a rule name.
fn clean_name(name: &str) -> String {
    let cleaned: String = name.chars().filter(|c| !c.is_control()).collect();
    let cleaned: String = cleaned.trim().chars().take(MAX_NAME_CHARS).collect();
    cleaned.trim().to_string()
}

/// A click (next) or a right-click (previous) on a cycling value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Next,
    Prev,
}

/// Moves `at` one step through `len` positions, wrapping.
fn step_index(at: usize, len: usize, step: Step) -> usize {
    match step {
        Step::Next => (at + 1) % len,
        Step::Prev => (at + len - 1) % len,
    }
}

/// The Rarity comparators the filter grammar allows, in cycle order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RarityOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

pub const RARITY_OPS: [RarityOp; 6] = [
    RarityOp::Eq,
    RarityOp::Ne,
    RarityOp::Lt,
    RarityOp::Le,
    RarityOp::Gt,
    RarityOp::Ge,
];

impl RarityOp {
    pub fn symbol(self) -> &'static str {
        match self {
            RarityOp::Eq => "==",
            RarityOp::Ne => "!=",
            RarityOp::Lt => "<",
            RarityOp::Le => "<=",
            RarityOp::Gt => ">",
            RarityOp::Ge => ">=",
        }
    }
}

/// The Rarity value cycle: the four filter rarities, then `Any` (`None`, no line).
pub const RARITY_VALUES: [Option<ItemRarity>; 5] = [
    Some(ItemRarity::Normal),
    Some(ItemRarity::Magic),
    Some(ItemRarity::Rare),
    Some(ItemRarity::Unique),
    None,
];

/// One line: what it holds.
#[derive(Debug, Clone)]
pub struct Chip {
    pub id: EntryId,
    pub label: &'static str,
    pub kind: ChipKind,
}

impl Chip {
    /// What the line writes now (a slider at `n` reads as `>= n`).
    pub fn stage(&self) -> Stage {
        match &self.kind {
            ChipKind::Cycle { stages, at } => stages[*at].clone(),
            ChipKind::Slider(s) => match s.line() {
                Some(line) => Stage::Lines {
                    label: s.label(),
                    lines: vec![line],
                },
                None => Stage::Off,
            },
        }
    }

    pub fn is_on(&self) -> bool {
        !self.stage().is_off()
    }

    pub fn slider(&self) -> Option<&Slider> {
        match &self.kind {
            ChipKind::Slider(s) => Some(s),
            ChipKind::Cycle { .. } => None,
        }
    }

    /// A cycle's stages (empty for a slider).
    pub fn stages(&self) -> &[Stage] {
        match &self.kind {
            ChipKind::Cycle { stages, .. } => stages,
            ChipKind::Slider(_) => &[],
        }
    }

    /// A cycle's position (0 for a slider).
    pub fn at(&self) -> usize {
        match &self.kind {
            ChipKind::Cycle { at, .. } => *at,
            ChipKind::Slider(_) => 0,
        }
    }

    /// Whether clicking does anything: a cycle with one stage has nothing to walk through.
    pub fn clickable(&self) -> bool {
        match &self.kind {
            ChipKind::Cycle { stages, .. } => stages.len() > 1,
            ChipKind::Slider(_) => true,
        }
    }
}

/// The pending pick.
#[derive(Debug, Clone)]
pub struct PickerState {
    chips: Vec<Chip>,
    rarity_available: bool,
    rarity_op: RarityOp,
    rarity_value: Option<ItemRarity>,
    default_name: String,
    edited_name: Option<String>,
    style: String,
}

impl PickerState {
    pub fn new(item: &Item, ctx: &Ctx) -> Self {
        let chips = ENTRIES
            .iter()
            .filter(|e| (e.applies)(item, ctx))
            .map(|e| Chip {
                id: e.id,
                label: e.label,
                kind: (e.build)(item, ctx),
            })
            .collect();
        let rarity_available = item.rarity.filter_word().is_some()
            && item.filter_class.as_deref() != Some(QUEST_ITEMS_CLASS)
            && item.item_class.as_deref() != Some(QUEST_ITEMS_CLASS);
        // The class may be raw clipboard text: clean it like a typed name.
        let default_name = clean_name(&format!(
            "Picked: {}",
            item.display_base().unwrap_or("item")
        ));
        Self {
            chips,
            rarity_available,
            rarity_op: RarityOp::Eq,
            rarity_value: rarity_available.then_some(item.rarity),
            default_name,
            edited_name: None,
            style: DEFAULT_STYLE.to_string(),
        }
    }

    pub fn chips(&self) -> &[Chip] {
        &self.chips
    }

    pub fn chip(&self, id: EntryId) -> Option<&Chip> {
        self.chips.iter().find(|c| c.id == id)
    }

    fn defences_on(&self) -> bool {
        self.chip(EntryId::Defences).is_some_and(Chip::is_on)
    }

    /// Next (`Step::Next`) or previous stage of a cycle, wrapping; a slider toggles between
    /// the item's value and `Any`. While Defences is on, Base skips `Any`.
    fn step(&mut self, id: EntryId, step: Step) -> bool {
        let skip_off = id == EntryId::Base && self.defences_on();
        let Some(chip) = self.chips.iter_mut().find(|c| c.id == id) else {
            return false;
        };
        match &mut chip.kind {
            ChipKind::Cycle { stages, at } => {
                let len = stages.len();
                let mut next = step_index(*at, len, step);
                if skip_off && stages[next].is_off() && len > 1 {
                    next = step_index(next, len, step);
                }
                *at = next;
            }
            ChipKind::Slider(s) => s.toggle(),
        }
        self.fixup_base();
        true
    }

    /// Click: the next stage (wrapping), or a slider's toggle.
    pub fn advance(&mut self, id: EntryId) -> bool {
        self.step(id, Step::Next)
    }

    /// Right-click: the previous stage (wrapping), or a slider's toggle.
    pub fn retreat(&mut self, id: EntryId) -> bool {
        self.step(id, Step::Prev)
    }

    /// Moves a slider line; `None` is `Any`. `false` for a line that is not a slider.
    pub fn set_slider(&mut self, id: EntryId, value: Option<u32>) -> bool {
        match self
            .chips
            .iter_mut()
            .find(|c| c.id == id)
            .map(|c| &mut c.kind)
        {
            Some(ChipKind::Slider(s)) => {
                s.set(value);
                true
            }
            _ => false,
        }
    }

    /// Defences needs a class: with it on, Base moves off `Any` to its loosest real stage.
    fn fixup_base(&mut self) {
        if !self.defences_on() {
            return;
        }
        if let Some(b) = self.chips.iter_mut().find(|c| c.id == EntryId::Base)
            && let ChipKind::Cycle { stages, at } = &mut b.kind
            && stages[*at].is_off()
            && let Some(i) = stages.iter().rposition(|s| !s.is_off())
        {
            *at = i;
        }
    }

    pub fn rarity_available(&self) -> bool {
        self.rarity_available
    }

    /// The Rarity operator; `None` when the item has no Rarity line.
    pub fn rarity_op(&self) -> Option<RarityOp> {
        self.rarity_available.then_some(self.rarity_op)
    }

    /// The Rarity value; `None` for `Any` or when the item has no Rarity line.
    pub fn rarity_value(&self) -> Option<ItemRarity> {
        self.rarity_value.filter(|_| self.rarity_available)
    }

    pub fn set_rarity_op(&mut self, op: RarityOp) {
        if self.rarity_available {
            self.rarity_op = op;
        }
    }

    /// `None` is `Any`. `false` for Currency / Gem or when the item has no Rarity line.
    pub fn set_rarity_value(&mut self, r: Option<ItemRarity>) -> bool {
        if !self.rarity_available || r.is_some_and(|r| r.filter_word().is_none()) {
            return false;
        }
        self.rarity_value = r;
        true
    }

    /// Cycles the operator through [`RARITY_OPS`], wrapping.
    pub fn cycle_rarity_op(&mut self, step: Step) -> bool {
        if !self.rarity_available {
            return false;
        }
        let at = RARITY_OPS
            .iter()
            .position(|o| *o == self.rarity_op)
            .unwrap_or(0);
        self.rarity_op = RARITY_OPS[step_index(at, RARITY_OPS.len(), step)];
        true
    }

    /// Cycles the value through [`RARITY_VALUES`] (Normal .. Unique, Any), wrapping.
    pub fn cycle_rarity_value(&mut self, step: Step) -> bool {
        if !self.rarity_available {
            return false;
        }
        let at = RARITY_VALUES
            .iter()
            .position(|v| *v == self.rarity_value)
            .unwrap_or(RARITY_VALUES.len() - 1);
        self.rarity_value = RARITY_VALUES[step_index(at, RARITY_VALUES.len(), step)];
        true
    }

    /// The Rarity line, or `None` at `Any`, when unavailable or matching every rarity.
    pub fn rarity_line(&self) -> Option<String> {
        let op = self.rarity_op()?;
        let value = self.rarity_value()?;
        let word = value.filter_word()?;
        let every = matches!(
            (op, value),
            (RarityOp::Ge, ItemRarity::Normal) | (RarityOp::Le, ItemRarity::Unique)
        );
        (!every).then(|| format!("Rarity {} {word}", op.symbol()))
    }

    pub fn name(&self) -> &str {
        self.edited_name.as_deref().unwrap_or(&self.default_name)
    }

    /// Strips control characters, trims, caps the length; empty restores the default name.
    pub fn set_name(&mut self, name: &str) {
        let cleaned = clean_name(name);
        self.edited_name = (!cleaned.is_empty()).then_some(cleaned);
    }

    pub fn style(&self) -> &str {
        &self.style
    }

    pub fn set_style(&mut self, style: &str) {
        self.style = style.to_string();
    }

    pub fn rule_spec(&self) -> RuleSpec {
        let mut condition_lines = Vec::new();
        let mut defence_mask = None;
        let push = |lines: &mut Vec<String>, c: &Chip| {
            if let Stage::Lines { lines: l, .. } = c.stage() {
                lines.extend(l);
            }
        };
        if let Some(c) = self.chip(EntryId::Base) {
            push(&mut condition_lines, c);
        }
        if let Some(l) = self.rarity_line() {
            condition_lines.push(l);
        }
        for c in &self.chips {
            match c.id {
                EntryId::Base => {}
                EntryId::Defences => {
                    if let Stage::Defences { mask, .. } = c.stage() {
                        defence_mask = Some(mask);
                    }
                }
                _ => push(&mut condition_lines, c),
            }
        }
        RuleSpec {
            name: self.name().to_string(),
            condition_lines,
            defence_mask,
            style: self.style.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::classes::ClassCatalog;
    use crate::picker::item::{BaseRecovery, DefenceBits};
    use crate::picker::spec::NO_CONDITIONS_REASON;

    fn catalog() -> ClassCatalog {
        let dir = env!("CARGO_MANIFEST_DIR");
        let cfg = crate::loader::load_config(
            &format!("{dir}/config.json"),
            &format!("{dir}/tests/fixtures/seed-styles.json"),
        )
        .unwrap();
        ClassCatalog::from_config(&cfg)
    }

    fn item(class: Option<&str>, base: Option<&str>, rarity: ItemRarity) -> Item {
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

    fn state(it: &Item) -> PickerState {
        let cat = catalog();
        PickerState::new(it, &Ctx { classes: &cat })
    }

    fn cuirass() -> Item {
        let mut it = item(
            Some("Body Armours"),
            Some("Soldier Cuirass"),
            ItemRarity::Rare,
        );
        it.item_level = Some(83);
        it.defences = Some(DefenceBits {
            armour: true,
            evasion: false,
            energy_shield: false,
        });
        it
    }

    fn at(s: &PickerState, id: EntryId) -> usize {
        s.chip(id).unwrap().at()
    }

    #[test]
    fn fresh_state_defaults() {
        let s = state(&cuirass());
        assert_eq!(s.style(), "unchanged");
        assert_eq!(s.name(), "Picked: Soldier Cuirass");
        assert_eq!(at(&s, EntryId::Base), 0);
        assert_eq!(at(&s, EntryId::Defences), 0);
        // not corrupted: Any; identified: Any
        assert!(!s.chip(EntryId::Corrupted).unwrap().is_on());
        assert!(!s.chip(EntryId::UnidentifiedTier).unwrap().is_on());
        let relics = state(&item(Some("Relics"), None, ItemRarity::Unique));
        assert_eq!(relics.name(), "Picked: Relics");
    }

    #[test]
    fn only_applicable_lines_in_table_order() {
        let s = state(&item(
            Some("Stackable Currency"),
            Some("Chaos Orb"),
            ItemRarity::Currency,
        ));
        let ids: Vec<_> = s.chips().iter().map(|c| c.id).collect();
        assert_eq!(ids, [EntryId::Base, EntryId::Corrupted]);
        let ids: Vec<_> = state(&cuirass()).chips().iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            [
                EntryId::Base,
                EntryId::Defences,
                EntryId::Quality,
                EntryId::Sockets,
                EntryId::UnidentifiedTier,
                EntryId::Corrupted
            ]
        );
    }

    #[test]
    fn cycles_wrap_both_ways() {
        let mut s = state(&cuirass());
        // Corrupted: Any -> No -> Yes -> Any
        let label = |s: &PickerState| {
            s.chip(EntryId::Corrupted)
                .unwrap()
                .stage()
                .label()
                .to_string()
        };
        assert_eq!(label(&s), "Any");
        assert!(s.advance(EntryId::Corrupted));
        assert_eq!(label(&s), "No");
        s.advance(EntryId::Corrupted);
        assert_eq!(label(&s), "Yes");
        s.advance(EntryId::Corrupted);
        assert_eq!(label(&s), "Any");
        s.retreat(EntryId::Corrupted);
        assert_eq!(label(&s), "Yes");
        s.retreat(EntryId::Corrupted);
        assert_eq!(label(&s), "No");
        // a line the item does not have
        assert!(!s.advance(EntryId::StackSize));
        assert!(!s.retreat(EntryId::StackSize));
    }

    #[test]
    fn corrupted_item_starts_at_yes() {
        let mut it = cuirass();
        it.corrupted = true;
        let s = state(&it);
        assert_eq!(s.chip(EntryId::Corrupted).unwrap().stage().label(), "Yes");
    }

    #[test]
    fn sliders_toggle_and_move() {
        let mut it = cuirass();
        it.quality = Some(20);
        let mut s = state(&it);
        let q = |s: &PickerState| s.chip(EntryId::Quality).unwrap().slider().unwrap().value;
        assert_eq!(q(&s), Some(20));
        s.advance(EntryId::Quality);
        assert_eq!(q(&s), None);
        s.retreat(EntryId::Quality);
        assert_eq!(q(&s), Some(20));
        assert!(s.set_slider(EntryId::Quality, Some(5)));
        assert_eq!(q(&s), Some(5));
        assert_eq!(
            s.chip(EntryId::Quality).unwrap().stage(),
            Stage::Lines {
                label: ">= 5".into(),
                lines: vec!["Quality >= 5".into()]
            }
        );
        // the toggle goes back to the item's value, not the last slider value
        s.advance(EntryId::Quality);
        s.advance(EntryId::Quality);
        assert_eq!(q(&s), Some(20));
        assert!(s.set_slider(EntryId::Quality, None));
        assert!(!s.chip(EntryId::Quality).unwrap().is_on());
        assert!(!s.set_slider(EntryId::Base, Some(1)));
        // Unidentified tier on an identified item toggles to its smallest stop
        s.advance(EntryId::UnidentifiedTier);
        assert_eq!(
            s.chip(EntryId::UnidentifiedTier)
                .unwrap()
                .slider()
                .unwrap()
                .value,
            Some(1)
        );
    }

    #[test]
    fn defences_keeps_base_off_any() {
        let mut s = state(&cuirass());
        let base_n = s.chip(EntryId::Base).unwrap().stages().len();
        let loosest = base_n - 2;
        assert!(s.chip(EntryId::Defences).unwrap().is_on());
        for _ in 0..(base_n * 3) {
            s.advance(EntryId::Base);
            assert!(s.chip(EntryId::Base).unwrap().is_on());
        }
        for _ in 0..(base_n * 3) {
            s.retreat(EntryId::Base);
            assert!(s.chip(EntryId::Base).unwrap().is_on());
        }
        while at(&s, EntryId::Base) != 0 {
            s.advance(EntryId::Base);
        }
        s.retreat(EntryId::Base);
        assert_eq!(at(&s, EntryId::Base), loosest);
        s.advance(EntryId::Base);
        assert_eq!(at(&s, EntryId::Base), 0);
    }

    #[test]
    fn switching_defences_on_moves_base_off_any() {
        let mut s = state(&cuirass());
        s.advance(EntryId::Defences); // Any
        let base_n = s.chip(EntryId::Base).unwrap().stages().len();
        for _ in 0..(base_n - 1) {
            s.advance(EntryId::Base);
        }
        assert!(!s.chip(EntryId::Base).unwrap().is_on());
        s.advance(EntryId::Defences); // on again (wraps)
        assert_eq!(at(&s, EntryId::Base), base_n - 2);
        s.advance(EntryId::Defences); // Any again
        s.advance(EntryId::Base);
        assert!(!s.chip(EntryId::Base).unwrap().is_on());
    }

    #[test]
    fn rarity_operator_and_value_cycle() {
        let mut s = state(&cuirass());
        assert_eq!(s.rarity_op(), Some(RarityOp::Eq));
        assert_eq!(s.rarity_value(), Some(ItemRarity::Rare));
        assert_eq!(s.rarity_line().as_deref(), Some("Rarity == Rare"));
        let mut seen = Vec::new();
        for _ in 0..6 {
            seen.push(s.rarity_op().unwrap().symbol());
            assert!(s.cycle_rarity_op(Step::Next));
        }
        assert_eq!(seen, ["==", "!=", "<", "<=", ">", ">="]);
        assert_eq!(s.rarity_op(), Some(RarityOp::Eq));
        s.cycle_rarity_op(Step::Prev);
        assert_eq!(s.rarity_op(), Some(RarityOp::Ge));
        s.cycle_rarity_op(Step::Next);
        // Rare -> Unique -> Any -> Normal -> Magic -> Rare
        s.cycle_rarity_value(Step::Next);
        assert_eq!(s.rarity_value(), Some(ItemRarity::Unique));
        s.cycle_rarity_value(Step::Next);
        assert_eq!(s.rarity_value(), None);
        assert_eq!(s.rarity_line(), None);
        s.cycle_rarity_value(Step::Next);
        assert_eq!(s.rarity_value(), Some(ItemRarity::Normal));
        s.cycle_rarity_value(Step::Prev);
        assert_eq!(s.rarity_value(), None);
        s.cycle_rarity_value(Step::Prev);
        assert_eq!(s.rarity_value(), Some(ItemRarity::Unique));
        s.set_rarity_op(RarityOp::Ne);
        assert_eq!(s.rarity_line().as_deref(), Some("Rarity != Unique"));
        s.set_rarity_op(RarityOp::Lt);
        assert_eq!(s.rarity_line().as_deref(), Some("Rarity < Unique"));
        s.set_rarity_op(RarityOp::Gt);
        assert!(s.set_rarity_value(Some(ItemRarity::Magic)));
        assert_eq!(s.rarity_line().as_deref(), Some("Rarity > Magic"));
    }

    #[test]
    fn rarity_tautology_writes_no_line() {
        let mut s = state(&cuirass());
        s.set_rarity_op(RarityOp::Ge);
        s.set_rarity_value(Some(ItemRarity::Normal));
        assert_eq!(s.rarity_line(), None);
        s.set_rarity_op(RarityOp::Le);
        s.set_rarity_value(Some(ItemRarity::Unique));
        assert_eq!(s.rarity_line(), None);
        s.set_rarity_value(Some(ItemRarity::Rare));
        assert_eq!(s.rarity_line().as_deref(), Some("Rarity <= Rare"));
    }

    #[test]
    fn rarity_absent_for_currency_gems_and_quest_items() {
        for it in [
            item(
                Some("Stackable Currency"),
                Some("Chaos Orb"),
                ItemRarity::Currency,
            ),
            item(None, Some("Fireball"), ItemRarity::Gem),
            item(Some("Quest Items"), Some("Relic"), ItemRarity::Normal),
        ] {
            let mut s = state(&it);
            assert!(!s.rarity_available());
            assert_eq!(s.rarity_line(), None);
            assert_eq!(s.rarity_op(), None);
            assert!(!s.set_rarity_value(Some(ItemRarity::Rare)));
            assert!(!s.cycle_rarity_op(Step::Next));
            assert!(!s.cycle_rarity_value(Step::Next));
            s.set_rarity_op(RarityOp::Eq);
            assert_eq!(s.rarity_line(), None);
        }
        let mut s = state(&cuirass());
        assert!(!s.set_rarity_value(Some(ItemRarity::Currency)));
        assert!(!s.set_rarity_value(Some(ItemRarity::Gem)));
    }

    #[test]
    fn edited_name_survives_line_changes() {
        let mut s = state(&cuirass());
        s.set_name("  My\nrule\u{7} ");
        assert_eq!(s.name(), "Myrule");
        s.advance(EntryId::Base);
        s.retreat(EntryId::Corrupted);
        assert_eq!(s.name(), "Myrule");
        s.set_name(&"x".repeat(500));
        assert_eq!(s.name().chars().count(), MAX_NAME_CHARS);
        s.set_name("   ");
        assert_eq!(s.name(), "Picked: Soldier Cuirass");
    }

    #[test]
    fn rule_spec_orders_lines_and_carries_mask() {
        let mut it = cuirass();
        it.quality = Some(20);
        it.rune_sockets = 2;
        it.corrupted = true;
        it.unidentified = true;
        it.unidentified_tier = Some(3);
        let mut s = state(&it);
        s.set_style("S");
        let spec = s.rule_spec();
        assert_eq!(
            spec.condition_lines,
            [
                "BaseType == \"Soldier Cuirass\"",
                "Rarity == Rare",
                "Quality >= 20",
                "Sockets >= 2",
                "UnidentifiedItemTier >= 3",
                "Corrupted True"
            ]
        );
        assert_eq!(spec.defence_mask, Some(1));
        assert_eq!(spec.style, "S");
        assert_eq!(spec.name, "Picked: Soldier Cuirass");
        s.advance(EntryId::Defences);
        assert_eq!(s.rule_spec().defence_mask, None);
        s.advance(EntryId::Corrupted); // Yes -> Any
        s.advance(EntryId::Corrupted); // No
        assert!(
            s.rule_spec()
                .condition_lines
                .contains(&"Corrupted False".to_string())
        );
    }

    #[test]
    fn all_any_is_not_confirmable() {
        let mut s = state(&item(Some("Relics"), None, ItemRarity::Unique));
        let n = s.chip(EntryId::Base).unwrap().stages().len();
        for _ in 0..(n - 1) {
            s.advance(EntryId::Base);
        }
        s.set_rarity_value(None);
        assert_eq!(
            s.rule_spec().confirmable(),
            Err(NO_CONDITIONS_REASON.to_string())
        );
    }
}
