//! Which rules of a filter catch a picked item.
//!
//! UI-free and IO-free. Every condition of a block evaluates to [`Verdict::Yes`], [`Verdict::No`]
//! or [`Verdict::Unknown`] from what the copied item text holds. Unknown counts as no: a block
//! with an unknown condition never matches, but its unknown keywords are reported (see
//! [`MatchResult::unknown`]). Blocks are read in file order like the game: disabled blocks are
//! skipped, every matching `Continue` rule is listed and the first matching rule without
//! `Continue` ends the chain. A valid `# ff:group` run is one rule. Zero-based base defence lines
//! are answered from the copy's defence types (an item whose class has no base defences lacks
//! every type). Never panics: a malformed
//! line is Unknown.

use crate::filter::group::{self, DefenceSeg, GroupIndex, zero_based_seg};
use crate::filter::keywords::{self, Kind, RARITIES};
use crate::filter::section;
use crate::filter::tokenize::{Operator, TokenizedLine, tokenize};
use crate::filter::{Block, BlockId, BlockKeyword, BodyLine, Document};

use super::item::{DefenceBits, Item, ItemRarity};

/// The answer for one condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Yes,
    No,
    /// The copy cannot answer it (or the line is malformed). Counts as no.
    Unknown,
}

/// What the matcher knows about the item: the parsed copy plus the base's inventory footprint
/// `(width, height)` from the icon index, when known.
#[derive(Debug, Clone, Copy)]
pub struct Subject<'a> {
    pub item: &'a Item,
    pub footprint: Option<(u8, u8)>,
}

impl<'a> Subject<'a> {
    pub fn new(item: &'a Item, footprint: Option<(u8, u8)>) -> Self {
        Self { item, footprint }
    }
}

/// One rule of the chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedRule {
    /// The rule's block id: a group's first block, the RULES row id.
    pub id: BlockId,
    /// The block that matched (a member of the group, else `id`).
    pub block: BlockId,
    /// The rule is in the economy section.
    pub economy: bool,
    /// 1-based position among the user rules (the RULES tab numbering), or among the economy
    /// rules when `economy`.
    pub index: usize,
    /// The block's `Show` / `Hide` / `Minimal` as written in the document.
    pub keyword: BlockKeyword,
    pub continues: bool,
}

/// A rule passed over only because some of its conditions were unknown (none was a plain no).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownRule {
    pub id: BlockId,
    pub economy: bool,
    pub index: usize,
    /// The unknown conditions' keywords as written, in line order, without repeats.
    pub keywords: Vec<String>,
}

/// The outcome of [`match_item`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchResult {
    /// Every matching `Continue` rule, then the first matching rule without `Continue` (if any).
    pub chain: Vec<MatchedRule>,
    /// The keyword of the last rule of the chain; `None` = no rule, the game default.
    pub visibility: Option<BlockKeyword>,
    /// Rules before the end of the chain that were rejected only by unknown conditions.
    pub unknown: Vec<UnknownRule>,
}

impl MatchResult {
    /// No rule catches the item: the game shows it its own way.
    pub fn is_game_default(&self) -> bool {
        self.chain.is_empty()
    }
    /// The rule that ended the chain (no `Continue`), if any.
    pub fn terminal(&self) -> Option<&MatchedRule> {
        self.chain.last().filter(|r| !r.continues)
    }
}

/// A block's verdict plus the unknown keywords met on the way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockVerdict {
    pub verdict: Verdict,
    pub unknown: Vec<String>,
}

/// Where the economy rules come from.
#[derive(Debug, Clone, Copy)]
pub enum EconomyBlocks<'a> {
    /// The economy section of the document itself.
    InDocument,
    /// No economy rules take part (a staged remove, or an add not yet previewed).
    Omitted,
    /// The economy section of another document (a re-priced preview), read in place of the
    /// document's own: its rules come after every user rule, as the section is last in the file.
    From(&'a Document),
}

/// Run `subject` through `doc` top to bottom.
pub fn match_item(doc: &Document, subject: Subject<'_>) -> MatchResult {
    match_item_with(doc, EconomyBlocks::InDocument, subject)
}

/// Run `subject` through the user rules of `doc`, then through the economy rules `economy` names.
pub fn match_item_with(
    doc: &Document,
    economy: EconomyBlocks<'_>,
    subject: Subject<'_>,
) -> MatchResult {
    let mut out = MatchResult::default();
    let own_economy = matches!(economy, EconomyBlocks::InDocument);
    if scan(doc, true, own_economy, subject, &mut out) {
        return out;
    }
    if let EconomyBlocks::From(econ) = economy {
        scan(econ, false, true, subject, &mut out);
    }
    out
}

/// Add `doc`'s matching rules to `out`: its user rules when `user`, its economy rules when
/// `economy`. Returns whether a rule without `Continue` ended the chain.
fn scan(
    doc: &Document,
    user: bool,
    economy_wanted: bool,
    subject: Subject<'_>,
    out: &mut MatchResult,
) -> bool {
    let span = section::find(doc).ok().flatten();
    let in_economy = |h: usize| span.is_some_and(|s| h > s.begin && h < s.end);
    let groups = group::analyze(doc);
    let (mut user_index, mut econ_index) = (0usize, 0usize);
    for b in doc.blocks() {
        let economy = in_economy(b.header_line());
        if (economy && !economy_wanted) || (!economy && !user) {
            continue;
        }
        if !economy && groups.is_follower(b.id()) {
            continue;
        }
        let index = if economy {
            econ_index += 1;
            econ_index
        } else {
            user_index += 1;
            user_index
        };
        if !b.is_enabled() {
            continue;
        }
        let (hit, unknown) = rule_verdict(doc, &groups, b, subject);
        match hit {
            Some(block) => {
                let continues = b.has_continue();
                out.chain.push(MatchedRule {
                    id: b.id(),
                    block,
                    economy,
                    index,
                    keyword: b.keyword(),
                    continues,
                });
                out.visibility = Some(b.keyword());
                if !continues {
                    return true;
                }
            }
            None if !unknown.is_empty() => out.unknown.push(UnknownRule {
                id: b.id(),
                economy,
                index,
                keywords: unknown,
            }),
            None => {}
        }
    }
    false
}

/// The member block that matched, else the unknown keywords of members rejected only by them.
fn rule_verdict(
    doc: &Document,
    groups: &GroupIndex,
    b: &Block,
    subject: Subject<'_>,
) -> (Option<BlockId>, Vec<String>) {
    let mut unknown: Vec<String> = Vec::new();
    for id in groups.members(b.id()) {
        let Some(m) = doc.block(id) else { continue };
        if !m.is_enabled() {
            continue;
        }
        let v = block_verdict(doc, m, subject);
        match v.verdict {
            Verdict::Yes => return (Some(id), Vec::new()),
            Verdict::Unknown => push_unique(&mut unknown, v.unknown),
            Verdict::No => {}
        }
    }
    (None, unknown)
}

fn push_unique(into: &mut Vec<String>, from: Vec<String>) {
    for k in from {
        if !into.contains(&k) {
            into.push(k);
        }
    }
}

/// Evaluate every condition of one block (enabled or not; the caller skips disabled ones). Yes
/// only when every condition is yes; No as soon as one is no; Unknown otherwise.
pub fn block_verdict(doc: &Document, b: &Block, subject: Subject<'_>) -> BlockVerdict {
    let mut unknown: Vec<String> = Vec::new();
    let mut no = false;
    for bl in b.body() {
        let Some(text) = doc.lines().get(bl.line).map(|l| l.text()) else {
            continue;
        };
        // A disabled block's tokens index the text after its first `#`.
        let text = if b.is_enabled() {
            text
        } else {
            crate::filter::commented_inner(text)
        };
        let (v, name) = body_line_verdict(text, bl, subject);
        match v {
            None | Some(Verdict::Yes) => {}
            Some(Verdict::No) => no = true,
            Some(Verdict::Unknown) => {
                if !unknown.contains(&name) {
                    unknown.push(name);
                }
            }
        }
    }
    let verdict = if no {
        Verdict::No
    } else if unknown.is_empty() {
        Verdict::Yes
    } else {
        Verdict::Unknown
    };
    BlockVerdict { verdict, unknown }
}

/// `None` for a line that is not a condition (actions, `Continue`).
fn body_line_verdict(text: &str, bl: &BodyLine, subject: Subject<'_>) -> (Option<Verdict>, String) {
    let Some(t) = &bl.tokens else {
        return (Some(Verdict::Unknown), malformed_name(text));
    };
    let written = t
        .keyword
        .clone()
        .and_then(|r| text.get(r))
        .unwrap_or("")
        .to_string();
    match bl.keyword {
        None => (Some(Verdict::Unknown), or_malformed(written, text)),
        Some(kw) if kw.kind != Kind::Condition => (None, written),
        Some(kw) => (Some(eval(kw.name, text, t, subject)), written),
    }
}

fn malformed_name(text: &str) -> String {
    let w: String = text.trim().chars().take(24).collect();
    format!("malformed: {w}")
}

fn or_malformed(written: String, text: &str) -> String {
    if written.is_empty() {
        malformed_name(text)
    } else {
        written
    }
}

/// The verdict for one condition line's text (`Rarity >= Rare`), for tests and callers that hold
/// a line. A line that is not a condition is Unknown.
pub fn condition_verdict(line: &str, subject: Subject<'_>) -> Verdict {
    let Ok(t) = tokenize(line) else {
        return Verdict::Unknown;
    };
    let Some(kw) = t
        .keyword
        .clone()
        .and_then(|r| line.get(r))
        .and_then(keywords::lookup)
    else {
        return Verdict::Unknown;
    };
    if kw.kind != Kind::Condition {
        return Verdict::Unknown;
    }
    eval(kw.name, line, &t, subject)
}

fn values<'t>(text: &'t str, t: &TokenizedLine) -> Vec<&'t str> {
    t.values
        .iter()
        .filter_map(|r| text.get(r.clone()))
        .map(|v| {
            v.strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .unwrap_or(v)
        })
        .collect()
}

fn eval(name: &str, text: &str, t: &TokenizedLine, s: Subject<'_>) -> Verdict {
    let op = t.operator.as_ref().map(|(_, o)| *o);
    let vals = values(text, t);
    let item = s.item;
    match name {
        "Class" => list(op, &vals, item.filter_class.as_deref()),
        "BaseType" => list(op, &vals, item.base_type.as_deref()),
        "Rarity" => rarity(op, &vals, item.rarity),
        "ItemLevel" => numeric(op, &vals, item.item_level.map(i64::from)),
        "Quality" => numeric(op, &vals, Some(i64::from(item.quality.unwrap_or(0)))),
        "Sockets" => sockets(op, &vals, i64::from(item.rune_sockets)),
        "StackSize" => numeric(op, &vals, Some(i64::from(item.stack_size.unwrap_or(1)))),
        "WaystoneTier" => numeric(op, &vals, item.waystone_tier.map(i64::from)),
        "UnidentifiedItemTier" => numeric(op, &vals, item.unidentified_tier.map(i64::from)),
        "GemLevel" => numeric(op, &vals, item.gem_level.map(i64::from)),
        "Width" => numeric(op, &vals, s.footprint.map(|f| i64::from(f.0))),
        "Height" => numeric(op, &vals, s.footprint.map(|f| i64::from(f.1))),
        "Corrupted" => boolean(op, &vals, item.corrupted),
        "Identified" => boolean(op, &vals, !item.unidentified),
        "BaseArmour" => defence(op, &vals, defence_types(item).map(|d| d.armour)),
        "BaseEvasion" => defence(op, &vals, defence_types(item).map(|d| d.evasion)),
        "BaseEnergyShield" => defence(op, &vals, defence_types(item).map(|d| d.energy_shield)),
        _ => Verdict::Unknown,
    }
}

fn yes_no(b: bool) -> Verdict {
    if b { Verdict::Yes } else { Verdict::No }
}

/// Name lists: bare / `=` substring, `==` exact, `!=` / `!` none contained. ASCII
/// case-insensitive.
fn list(op: Option<Operator>, vals: &[&str], actual: Option<&str>) -> Verdict {
    let Some(actual) = actual else {
        return Verdict::Unknown;
    };
    if vals.is_empty() {
        return Verdict::Unknown;
    }
    let a = actual.to_ascii_lowercase();
    let contains = || {
        vals.iter()
            .any(|v| a.contains(v.to_ascii_lowercase().as_str()))
    };
    match op {
        None | Some(Operator::Eq) => yes_no(contains()),
        Some(Operator::EqEq) => yes_no(vals.iter().any(|v| v.eq_ignore_ascii_case(actual))),
        Some(Operator::Ne | Operator::Bang) => yes_no(!contains()),
        Some(_) => Verdict::Unknown,
    }
}

/// Compare `actual` with `wanted` under `op` (no operator = equal).
fn compare(op: Option<Operator>, actual: i64, wanted: i64) -> bool {
    match op {
        None | Some(Operator::Eq | Operator::EqEq) => actual == wanted,
        Some(Operator::Ne | Operator::Bang) => actual != wanted,
        Some(Operator::Lt) => actual < wanted,
        Some(Operator::Le) => actual <= wanted,
        Some(Operator::Gt) => actual > wanted,
        Some(Operator::Ge) => actual >= wanted,
    }
}

/// Several values: any of them (for `!=` / `!`: none of them is equal).
fn compare_any(op: Option<Operator>, actual: i64, wanted: &[i64]) -> Verdict {
    if wanted.is_empty() {
        return Verdict::Unknown;
    }
    match op {
        Some(Operator::Ne | Operator::Bang) => yes_no(wanted.iter().all(|w| *w != actual)),
        _ => yes_no(wanted.iter().any(|w| compare(op, actual, *w))),
    }
}

fn numeric(op: Option<Operator>, vals: &[&str], actual: Option<i64>) -> Verdict {
    let Some(actual) = actual else {
        return Verdict::Unknown;
    };
    let mut wanted = Vec::with_capacity(vals.len());
    for v in vals {
        match v.parse::<i64>() {
            Ok(n) => wanted.push(n),
            Err(_) => return Verdict::Unknown,
        }
    }
    compare_any(op, actual, &wanted)
}

/// `Sockets` is a count; colour letters after the digits (a PoE1 habit) are ignored.
fn sockets(op: Option<Operator>, vals: &[&str], actual: i64) -> Verdict {
    let mut wanted = Vec::with_capacity(vals.len());
    for v in vals {
        let digits: String = v.chars().take_while(char::is_ascii_digit).collect();
        match digits.parse::<i64>() {
            Ok(n) => wanted.push(n),
            Err(_) => return Verdict::Unknown,
        }
    }
    compare_any(op, actual, &wanted)
}

/// Currency, gems and quest items carry the Normal rarity in game.
fn rarity_rank(r: ItemRarity) -> i64 {
    match r {
        ItemRarity::Normal | ItemRarity::Currency | ItemRarity::Gem => 0,
        ItemRarity::Magic => 1,
        ItemRarity::Rare => 2,
        ItemRarity::Unique => 3,
    }
}

fn rarity(op: Option<Operator>, vals: &[&str], actual: ItemRarity) -> Verdict {
    let mut wanted = Vec::with_capacity(vals.len());
    for v in vals {
        match RARITIES.iter().position(|r| r.eq_ignore_ascii_case(v)) {
            Some(i) => wanted.push(i as i64),
            None => return Verdict::Unknown,
        }
    }
    compare_any(op, rarity_rank(actual), &wanted)
}

/// The filter classes whose bases carry base defences: the armour classes plus Foci (energy
/// shield off-hands).
const DEFENCE_CLASSES: &[&str] = &[
    "Body Armours",
    "Helmets",
    "Gloves",
    "Boots",
    "Tower Shields",
    "Crest Shields",
    "Targes",
    "Bucklers",
    "Foci",
];

/// The item's base defence types: the copy's (base dictionary or defence lines) when it has them;
/// none at all for an item whose class carries no base defences (rings, amulets, belts, weapons,
/// currency, gems, ...); `None` (unknown) for a defence-class item, or an item without a class,
/// whose types the copy did not tell.
fn defence_types(item: &Item) -> Option<DefenceBits> {
    if let Some(d) = item.defences {
        return Some(d);
    }
    let class = item.filter_class.as_deref()?;
    if DEFENCE_CLASSES
        .iter()
        .any(|c| c.eq_ignore_ascii_case(class))
    {
        return None;
    }
    Some(DefenceBits {
        armour: false,
        evasion: false,
        energy_shield: false,
    })
}

/// A base defence line is answered only when it is zero based (`X 0`, `= 0`, `== 0`: lacks it;
/// `> 0`, `>= 1`: has it, the Simple Defences set) and the item's defence types are known (see
/// [`defence_types`]). Any other threshold needs the base value, which the copy does not hold:
/// Unknown.
fn defence(op: Option<Operator>, vals: &[&str], has: Option<bool>) -> Verdict {
    let Some(has) = has else {
        return Verdict::Unknown;
    };
    match zero_based_seg(op, vals) {
        Some(DefenceSeg::Has) => yes_no(has),
        Some(DefenceSeg::No) => yes_no(!has),
        _ => Verdict::Unknown,
    }
}

fn boolean(op: Option<Operator>, vals: &[&str], actual: bool) -> Verdict {
    let [v] = vals else {
        return Verdict::Unknown;
    };
    let wanted = if v.eq_ignore_ascii_case("true") {
        true
    } else if v.eq_ignore_ascii_case("false") {
        false
    } else {
        return Verdict::Unknown;
    };
    match op {
        None | Some(Operator::Eq | Operator::EqEq) => yes_no(actual == wanted),
        Some(Operator::Ne | Operator::Bang) => yes_no(actual != wanted),
        Some(_) => Verdict::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::parse;
    use crate::picker::item::{BaseRecovery, DefenceBits, DefenceSource};

    fn item() -> Item {
        Item {
            item_class: Some("Rings".into()),
            filter_class: Some("Rings".into()),
            rarity: ItemRarity::Rare,
            name: "Doom Loop".into(),
            base_line: Some("Sapphire Ring".into()),
            base_type: Some("Sapphire Ring".into()),
            base_recovery: BaseRecovery::SecondLine,
            item_level: Some(75),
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

    fn v(line: &str, it: &Item) -> Verdict {
        condition_verdict(line, Subject::new(it, None))
    }

    fn run(filter: &str, it: &Item) -> MatchResult {
        match_item(&parse(filter.as_bytes()).unwrap(), Subject::new(it, None))
    }

    fn indices(r: &MatchResult) -> Vec<(usize, bool)> {
        r.chain.iter().map(|m| (m.index, m.economy)).collect()
    }

    use Verdict::{No, Unknown, Yes};

    #[test]
    fn list_substring_exact_and_negation() {
        let it = item();
        assert_eq!(v("BaseType \"Ring\"", &it), Yes);
        assert_eq!(v("BaseType = \"Sapphire\"", &it), Yes);
        assert_eq!(v("BaseType == \"Ring\"", &it), No);
        assert_eq!(v("BaseType == \"Ruby Ring\" \"Sapphire Ring\"", &it), Yes);
        assert_eq!(v("BaseType \"sapphire ring\"", &it), Yes);
        assert_eq!(v("BaseType != \"Ruby\"", &it), Yes);
        assert_eq!(v("BaseType ! \"Sapphire\"", &it), No);
        assert_eq!(v("BaseType > \"Ring\"", &it), Unknown);
        assert_eq!(v("Class \"Ring\"", &it), Yes);
        assert_eq!(v("Class == \"Amulets\" \"Rings\"", &it), Yes);
        assert_eq!(v("Class == \"Amulets\"", &it), No);
        assert_eq!(v("Class Rings", &it), Yes);
    }

    #[test]
    fn list_without_item_value_is_unknown() {
        let mut it = item();
        it.base_type = None;
        it.filter_class = None;
        assert_eq!(v("BaseType \"Ring\"", &it), Unknown);
        assert_eq!(v("Class \"Ring\"", &it), Unknown);
    }

    #[test]
    fn rarity_ordering_and_lists() {
        let it = item();
        assert_eq!(v("Rarity Rare", &it), Yes);
        assert_eq!(v("Rarity == Rare", &it), Yes);
        assert_eq!(v("Rarity >= Magic", &it), Yes);
        assert_eq!(v("Rarity > Rare", &it), No);
        assert_eq!(v("Rarity < Unique", &it), Yes);
        assert_eq!(v("Rarity <= Magic", &it), No);
        assert_eq!(v("Rarity != Rare", &it), No);
        assert_eq!(v("Rarity Normal Magic", &it), No);
        assert_eq!(v("Rarity Magic Rare", &it), Yes);
        assert_eq!(v("Rarity != Normal Magic", &it), Yes);
        assert_eq!(v("Rarity Legendary", &it), Unknown);
        let mut c = item();
        c.rarity = ItemRarity::Currency;
        assert_eq!(v("Rarity Normal", &c), Yes);
        c.rarity = ItemRarity::Gem;
        assert_eq!(v("Rarity > Normal", &c), No);
    }

    #[test]
    fn numeric_operators() {
        let it = item();
        for (line, want) in [
            ("ItemLevel 75", Yes),
            ("ItemLevel = 74", No),
            ("ItemLevel == 75", Yes),
            ("ItemLevel != 75", No),
            ("ItemLevel ! 70", Yes),
            ("ItemLevel < 75", No),
            ("ItemLevel <= 75", Yes),
            ("ItemLevel > 74", Yes),
            ("ItemLevel >= 76", No),
            ("ItemLevel>=75", Yes),
            ("ItemLevel >= abc", Unknown),
            ("ItemLevel >=", Unknown),
        ] {
            assert_eq!(v(line, &it), want, "{line}");
        }
    }

    #[test]
    fn absent_values() {
        let mut it = item();
        // Quality and StackSize absent from the copy are 0 and 1.
        assert_eq!(v("Quality 0", &it), Yes);
        assert_eq!(v("Quality >= 1", &it), No);
        assert_eq!(v("StackSize 1", &it), Yes);
        assert_eq!(v("WaystoneTier >= 1", &it), Unknown);
        assert_eq!(v("UnidentifiedItemTier >= 1", &it), Unknown);
        assert_eq!(v("GemLevel >= 1", &it), Unknown);
        it.item_level = None;
        assert_eq!(v("ItemLevel >= 1", &it), Unknown);
        it.quality = Some(20);
        it.stack_size = Some(40);
        it.waystone_tier = Some(15);
        it.unidentified_tier = Some(4);
        it.gem_level = Some(19);
        assert_eq!(v("Quality >= 20", &it), Yes);
        assert_eq!(v("StackSize > 39", &it), Yes);
        assert_eq!(v("WaystoneTier 15", &it), Yes);
        assert_eq!(v("UnidentifiedItemTier < 4", &it), No);
        assert_eq!(v("GemLevel >= 19", &it), Yes);
    }

    #[test]
    fn sockets_count_ignores_letters() {
        let mut it = item();
        it.rune_sockets = 2;
        assert_eq!(v("Sockets >= 2", &it), Yes);
        assert_eq!(v("Sockets 3", &it), No);
        assert_eq!(v("Sockets >= 2GG", &it), Yes);
        assert_eq!(v("Sockets >= GGG", &it), Unknown);
        it.rune_sockets = 0;
        assert_eq!(v("Sockets 0", &it), Yes);
    }

    #[test]
    fn booleans() {
        let mut it = item();
        assert_eq!(v("Corrupted False", &it), Yes);
        assert_eq!(v("Corrupted True", &it), No);
        assert_eq!(v("Corrupted != True", &it), Yes);
        assert_eq!(v("Identified True", &it), Yes);
        it.corrupted = true;
        it.unidentified = true;
        assert_eq!(v("Corrupted == true", &it), Yes);
        assert_eq!(v("Identified False", &it), Yes);
        assert_eq!(v("Corrupted Maybe", &it), Unknown);
        assert_eq!(v("Corrupted > True", &it), Unknown);
    }

    #[test]
    fn footprint() {
        let it = item();
        assert_eq!(v("Width 1", &it), Unknown);
        let s = Subject::new(&it, Some((2, 3)));
        assert_eq!(condition_verdict("Width 2", s), Yes);
        assert_eq!(condition_verdict("Height >= 4", s), No);
    }

    #[test]
    fn unanswerable_conditions_are_unknown() {
        let mut it = item();
        it.defences = Some(DefenceBits {
            armour: true,
            evasion: false,
            energy_shield: false,
        });
        it.defences_source = Some(DefenceSource::Base);
        for line in [
            "AreaLevel >= 1",
            "DropLevel >= 1",
            "BaseArmour >= 100",
            "BaseEvasion > 1",
            "BaseEnergyShield < 1",
            "BaseArmour 0 1",
            "HasExplicitMod \"of the Brute\"",
            "HasEnchantment \"x\"",
            "Mirrored False",
            "FracturedItem False",
            "AnyEnchantment False",
            "LinkedSockets 6",
            "SetFontSize 40",
            "",
            "@@@",
        ] {
            assert_eq!(v(line, &it), Unknown, "{line}");
        }
    }

    #[test]
    fn unknown_counts_as_no_and_is_reported() {
        let it = item();
        let r = run(
            "Show\n  AreaLevel >= 65\n  Class \"Rings\"\n\nHide\n  Class \"Amulets\"\n  ItemLevel >= 80\n\nShow\n  Rarity Rare\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(3, false)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Show));
        // Rule 2 has a plain no, so only rule 1 is reported.
        assert_eq!(r.unknown.len(), 1);
        assert_eq!(r.unknown[0].index, 1);
        assert_eq!(r.unknown[0].keywords, vec!["AreaLevel".to_string()]);
    }

    #[test]
    fn unknown_keyword_and_malformed_lines_block_the_rule() {
        let it = item();
        let r = run(
            "Show\n  LinkedSockets 6\n\nShow\n  Rarity \"Rare\n\nHide\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(3, false)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Hide));
        assert_eq!(r.unknown.len(), 2);
        assert_eq!(r.unknown[0].keywords, vec!["LinkedSockets".to_string()]);
        assert!(r.unknown[1].keywords[0].starts_with("malformed"));
    }

    #[test]
    fn continue_chain() {
        let it = item();
        let f = "Show\n  Class \"Rings\"\n  SetFontSize 40\n  Continue\n\n\
                 Show\n  Class \"Amulets\"\n  Continue\n\n\
                 Hide\n  Rarity >= Magic\n  Continue\n\n\
                 Show\n  BaseType \"Sapphire\"\n\n\
                 Hide\n";
        let r = run(f, &it);
        assert_eq!(indices(&r), vec![(1, false), (3, false), (4, false)]);
        assert!(r.chain[0].continues && r.chain[1].continues && !r.chain[2].continues);
        assert_eq!(r.visibility, Some(BlockKeyword::Show));
        assert_eq!(r.terminal().map(|m| m.index), Some(4));
    }

    #[test]
    fn only_continue_rules_end_on_the_last_keyword() {
        let it = item();
        let r = run(
            "Show\n  Continue\n\nHide\n  Class \"Rings\"\n  Continue\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(1, false), (2, false)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Hide));
        assert!(r.terminal().is_none());
        assert!(!r.is_game_default());
    }

    #[test]
    fn no_rule_is_game_default() {
        let it = item();
        let r = run("Show\n  Class \"Amulets\"\n", &it);
        assert!(r.is_game_default());
        assert_eq!(r.visibility, None);
        let empty = run("", &it);
        assert!(empty.is_game_default());
    }

    #[test]
    fn disabled_blocks_are_skipped_but_counted() {
        let it = item();
        let r = run(
            "# Show\n# \tClass \"Rings\"\n\nHide\n  Class \"Rings\"\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(2, false)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Hide));
    }

    #[test]
    fn disabled_list_entries_never_match() {
        let it = item();
        let r = run(
            "Show\n  BaseType == \"Ruby Ring\" # ff:off \"Sapphire Ring\"\n\nHide\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(2, false)]);
        let r = run(
            "Show\n  BaseType == \"Sapphire Ring\" # ff:off \"Ruby Ring\"\n\nHide\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(1, false)]);
    }

    fn with_defences(armour: bool, evasion: bool, energy_shield: bool) -> Item {
        let mut it = item();
        it.filter_class = Some("Body Armours".into());
        it.defences = Some(DefenceBits {
            armour,
            evasion,
            energy_shield,
        });
        it.defences_source = Some(DefenceSource::Base);
        it
    }

    #[test]
    fn zero_based_defence_lines_read_the_defence_types() {
        let ar = with_defences(true, false, false);
        for (line, want) in [
            ("BaseArmour > 0", Yes),
            ("BaseArmour >= 1", Yes),
            ("BaseArmour 0", No),
            ("BaseArmour = 0", No),
            ("BaseArmour == 0", No),
            ("BaseEvasion 0", Yes),
            ("BaseEvasion > 0", No),
            ("BaseEnergyShield == 0", Yes),
            ("BaseEnergyShield >= 1", No),
            ("BaseArmour >= 2", Unknown),
            ("BaseArmour > 5", Unknown),
            ("BaseArmour != 0", Unknown),
        ] {
            assert_eq!(v(line, &ar), want, "{line}");
        }
        // A ring has no base defences: it lacks every type.
        let ring = item();
        for (line, want) in [
            ("BaseEvasion 0", Yes),
            ("BaseArmour = 0", Yes),
            ("BaseEnergyShield == 0", Yes),
            ("BaseArmour > 0", No),
            ("BaseEvasion >= 1", No),
            ("BaseArmour >= 2", Unknown),
        ] {
            assert_eq!(v(line, &ring), want, "{line}");
        }
        // Armour (or a focus) whose defence types the copy did not tell: unknown.
        for class in ["Body Armours", "Foci"] {
            let mut it = with_defences(true, false, false);
            it.filter_class = Some(class.into());
            it.defences = None;
            it.defences_source = None;
            assert_eq!(v("BaseArmour > 0", &it), Unknown, "{class}");
            assert_eq!(v("BaseEvasion 0", &it), Unknown, "{class}");
        }
        // No class at all: unknown.
        let mut it = item();
        it.filter_class = None;
        assert_eq!(v("BaseEvasion 0", &it), Unknown);
    }

    #[test]
    fn grouped_simple_defences_rule_matches_by_defence_type() {
        // Full ES + Full EV as a Simple Defences group, then a catch-all Hide.
        let f = "# ff:group sd1 1/2\nShow\n  Class \"Body Armours\"\n  BaseArmour 0\n  BaseEvasion 0\n\n\
                 # ff:group sd1 2/2\nShow\n  Class \"Body Armours\"\n  BaseArmour 0\n  BaseEnergyShield 0\n\n\
                 Hide\n";
        let doc = parse(f.as_bytes()).unwrap();
        let ids: Vec<BlockId> = doc.blocks().map(|b| b.id()).collect();
        let es = with_defences(false, false, true);
        let r = match_item(&doc, Subject::new(&es, None));
        assert_eq!(r.chain.len(), 1);
        assert_eq!(
            (r.chain[0].id, r.chain[0].block, r.chain[0].index),
            (ids[0], ids[0], 1)
        );
        assert!(r.unknown.is_empty());
        let ev = with_defences(false, true, false);
        let r = match_item(&doc, Subject::new(&ev, None));
        assert_eq!((r.chain[0].id, r.chain[0].block), (ids[0], ids[1]));
        // Full AR passes the group by and falls to the Hide.
        let ar = with_defences(true, false, false);
        let r = match_item(&doc, Subject::new(&ar, None));
        assert_eq!(indices(&r), vec![(2, false)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Hide));
        assert!(r.unknown.is_empty());
        // AR/ES has ES but also AR: no.
        let ar_es = with_defences(true, false, true);
        assert_eq!(
            indices(&match_item(&doc, Subject::new(&ar_es, None))),
            vec![(2, false)]
        );
    }

    #[test]
    fn grouped_rule_is_one_rule() {
        let mut it = item();
        it.filter_class = Some("Body Armours".into());
        let f = "# ff:group abc123 1/2\nShow\n  Class \"Body Armours\"\n  BaseArmour > 0\n\n\
                 # ff:group abc123 2/2\nShow\n  Class \"Body Armours\"\n  BaseEvasion > 0\n\n\
                 Show\n  Rarity Rare\n";
        let doc = parse(f.as_bytes()).unwrap();
        let r = match_item(&doc, Subject::new(&it, None));
        // Both members are unknown (no defence types in the copy): the group is reported once, as rule 1.
        assert_eq!(indices(&r), vec![(2, false)]);
        assert_eq!(r.unknown.len(), 1);
        assert_eq!(r.unknown[0].index, 1);
        assert_eq!(
            r.unknown[0].keywords,
            vec!["BaseArmour".to_string(), "BaseEvasion".to_string()]
        );
        // A group whose second member matches is reported once, with the leader's id.
        let f2 = "# ff:group abc123 1/2\nShow\n  Class \"Rings\"\n  BaseArmour > 0\n\n\
                  # ff:group abc123 2/2\nShow\n  Class \"Rings\"\n  BaseArmour 0\n  BaseEvasion 0\n\n";
        let doc2 = parse(f2.as_bytes()).unwrap();
        let g = group::analyze(&doc2);
        let ids: Vec<BlockId> = doc2.blocks().map(|b| b.id()).collect();
        assert!(matches!(g.role(ids[0]), Some(group::Role::Leader(_))));
        // A ring lacks every defence type: the second member matches.
        let r2 = match_item(&doc2, Subject::new(&item(), None));
        assert_eq!(indices(&r2), vec![(1, false)]);
        assert_eq!((r2.chain[0].id, r2.chain[0].block), (ids[0], ids[1]));
        assert!(r2.unknown.is_empty());
    }

    #[test]
    fn group_member_match_reports_leader() {
        let it = item();
        // The first member is unknown (no defence types in the copy), the second has no defence line and
        // matches: one rule, the leader's id, the matching member's block.
        let f = "# ff:group zz9 1/2\nShow\n  Class \"Rings\"\n  BaseArmour > 0\n\n\
                 # ff:group zz9 2/2\nShow\n  Class \"Rings\"\n\n\
                 Hide\n";
        let doc = parse(f.as_bytes()).unwrap();
        let ids: Vec<BlockId> = doc.blocks().map(|b| b.id()).collect();
        assert!(matches!(
            group::analyze(&doc).role(ids[0]),
            Some(group::Role::Leader(_))
        ));
        let r = match_item(&doc, Subject::new(&it, None));
        assert_eq!(r.chain.len(), 1);
        assert_eq!((r.chain[0].id, r.chain[0].block), (ids[0], ids[1]));
        assert_eq!(r.chain[0].index, 1);
        assert!(r.unknown.is_empty());
    }

    #[test]
    fn broken_group_is_separate_rules() {
        let it = item();
        let f = "# ff:group zz9 1/2\nShow\n  Class \"Amulets\"\n\n\
                 # ff:group zz9 2/2\nHide\n  Class \"Rings\"\n\n";
        let r = run(f, &it);
        assert_eq!(indices(&r), vec![(2, false)]);
    }

    #[test]
    fn economy_rules_take_part() {
        let it = item();
        let banner = "#".repeat(80);
        let f = format!(
            "Show\n  Class \"Amulets\"\n\n{banner}\n{}\n{banner}\n# ff:name A\nShow\n  Class \"Belts\"\n\n# ff:name B\nHide\n  BaseType == \"Sapphire Ring\"\n",
            section::BEGIN_LINE
        );
        let r = run(&f, &it);
        assert_eq!(indices(&r), vec![(2, true)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Hide));
    }

    #[test]
    fn economy_rules_can_come_from_another_document_or_none() {
        let it = item();
        let banner = "#".repeat(80);
        let econ = |kw: &str| {
            format!(
                "{banner}\n{}\n{banner}\n# ff:name X\nShow\n  Class \"Belts\"\n\n# ff:name Y\n{kw}\n  BaseType == \"Sapphire Ring\"\n",
                section::BEGIN_LINE
            )
        };
        let user = "# ff:name U\nShow\n  Class \"Rings\"\n  Continue\n\n";
        let doc = parse(format!("{user}{}", econ("Hide")).as_bytes()).unwrap();
        let preview = parse(econ("Show").as_bytes()).unwrap();
        let s = Subject::new(&it, None);
        // The preview's rules replace the document's own.
        let r = match_item_with(&doc, EconomyBlocks::From(&preview), s);
        assert_eq!(indices(&r), vec![(1, false), (2, true)]);
        assert_eq!(r.chain[1].id, preview.blocks().nth(1).unwrap().id());
        assert_eq!(r.visibility, Some(BlockKeyword::Show));
        // Omitted: only the user rules take part.
        let r = match_item_with(&doc, EconomyBlocks::Omitted, s);
        assert_eq!(indices(&r), vec![(1, false)]);
        assert_eq!(r.visibility, Some(BlockKeyword::Show));
        // A user rule that ends the chain stops before the preview.
        let doc = parse(format!("Hide\n\n{}", econ("Hide")).as_bytes()).unwrap();
        let r = match_item_with(&doc, EconomyBlocks::From(&preview), s);
        assert_eq!(indices(&r), vec![(1, false)]);
    }

    #[test]
    fn minimal_and_conditionless_rules() {
        let it = item();
        let r = run("Minimal\n  Rarity Rare\n", &it);
        assert_eq!(r.visibility, Some(BlockKeyword::Minimal));
        let r = run("Show\n", &it);
        assert_eq!(indices(&r), vec![(1, false)]);
    }

    #[test]
    fn imports_and_opaque_lines_are_ignored() {
        let it = item();
        let r = run(
            "Import \"x.filter\"\nWhatever 1\n\nShow\n  Class \"Rings\"\n",
            &it,
        );
        assert_eq!(indices(&r), vec![(1, false)]);
    }
}
