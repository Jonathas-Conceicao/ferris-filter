//! Fixture-level proofs for the structural edits: byte preservation outside the touched units and
//! self-inverse behaviour on the FilterBlade fixture and the migrated v0.4 dynamic filter.

use ferrisfilter::filter::{BlockId, BlockKeyword, Document, MoveDest, parse, section};
use std::fs;
use std::path::Path;

fn manifest() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn window(b: &[u8], at: usize) -> String {
    let s = at.min(b.len());
    let end = (at + 40).min(b.len());
    b[s..end].escape_ascii().to_string()
}

fn first_diff(a: &[u8], b: &[u8]) -> Option<usize> {
    if a == b {
        return None;
    }
    Some(
        a.iter()
            .zip(b.iter())
            .position(|(x, y)| x != y)
            .unwrap_or(a.len().min(b.len())),
    )
}

fn assert_bytes_eq(label: &str, got: &[u8], want: &[u8]) {
    if let Some(off) = first_diff(got, want) {
        panic!(
            "{label}: bytes differ (got {} bytes, want {} bytes), first difference at offset {off}\n  got:  {}\n  want: {}",
            got.len(),
            want.len(),
            window(got, off),
            window(want, off)
        );
    }
}

fn fixture() -> Vec<u8> {
    fs::read(manifest().join("tests/fixtures/parser/filterblade.filter")).unwrap()
}

/// Ids of about 20 evenly spaced blocks, deterministic.
fn picks(d: &Document) -> Vec<BlockId> {
    let all: Vec<BlockId> = d.blocks().map(|b| b.id()).collect();
    let step = (all.len() / 20).max(1);
    all.iter().step_by(step).copied().take(20).collect()
}

fn pos(d: &Document, id: BlockId) -> usize {
    d.blocks().position(|b| b.id() == id).unwrap()
}

#[test]
fn move_then_back_keeps_every_line_and_the_order() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let ids = picks(&d);
    assert!(ids.len() >= 15);
    let all: Vec<BlockId> = d.blocks().map(|b| b.id()).collect();
    let sorted_lines = |d: &Document| {
        let mut v: Vec<String> = d.lines().iter().map(|l| l.text().to_string()).collect();
        v.sort();
        v
    };
    let lines = sorted_lines(&d);
    for id in ids {
        // Move the block above its predecessor, then move the predecessor back above it. A
        // block travels with its leading comments, so the round trip keeps every line and the
        // block order, though a comment may end up owned by the other block.
        let Some(prev) = pos(&d, id).checked_sub(1).map(|p| all[p]) else {
            continue;
        };
        assert!(d.move_run_to(&[id], MoveDest::Before(prev)).unwrap());
        assert_ne!(d.to_bytes(), bytes, "a move changed nothing");
        assert!(d.move_run_to(&[prev], MoveDest::Before(id)).unwrap());
        assert_eq!(d.blocks().map(|b| b.id()).collect::<Vec<_>>(), all);
        assert_eq!(sorted_lines(&d), lines);
    }
}

#[test]
fn duplicate_then_remove_is_identity() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    for id in picks(&d) {
        let copy = d.duplicate_block(id).unwrap();
        assert_ne!(copy, id);
        d.remove_block(copy).unwrap();
        assert_bytes_eq("duplicate/remove", &d.to_bytes(), &bytes);
    }
}

#[test]
fn keyword_change_and_back_is_identity() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let mut changed = 0;
    for id in picks(&d) {
        let orig = d.block(id).unwrap().keyword();
        let other = if orig == BlockKeyword::Hide {
            BlockKeyword::Show
        } else {
            BlockKeyword::Hide
        };
        if d.set_block_keyword(id, other).is_ok() {
            assert_eq!(d.block(id).unwrap().keyword(), other);
            d.set_block_keyword(id, orig).unwrap();
            changed += 1;
        }
        assert_bytes_eq("keyword/back", &d.to_bytes(), &bytes);
    }
    assert!(changed >= 15, "only {changed} keyword edits applied");
}

#[test]
fn continue_toggle_and_back_is_identity() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let mut toggled = 0;
    for id in picks(&d) {
        let had = d.block(id).unwrap().has_continue();
        if d.set_continue(id, !had).is_ok() {
            assert_eq!(d.block(id).unwrap().has_continue(), !had);
            d.set_continue(id, had).unwrap();
            toggled += 1;
        }
        // Removing then re-adding a pre-existing Continue may reposition it; adding first is exact.
        if had {
            d = parse(&bytes).unwrap();
        } else {
            assert_bytes_eq("continue/back", &d.to_bytes(), &bytes);
        }
    }
    assert!(toggled >= 10, "only {toggled} Continue toggles applied");
}

#[test]
fn a_move_changes_nothing_outside_the_two_units() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let (id, after, lo, hi) = {
        let blocks: Vec<_> = d.blocks().collect();
        let k = blocks.len() / 2;
        let (a, b) = (blocks[k], blocks[k + 1]);
        let after = blocks[k + 2].id();
        let lines = d.lines();
        let mut end_line = b.span().end;
        while end_line < lines.len() && lines[end_line].text().trim().is_empty() {
            end_line += 1;
        }
        let offset = |line: usize| -> usize {
            lines[..line]
                .iter()
                .map(|l| l.text().len() + l.eol().as_str().len())
                .sum()
        };
        (a.id(), after, offset(a.span().start), offset(end_line))
    };
    assert!(d.move_run_to(&[id], MoveDest::Before(after)).unwrap());
    let got = d.to_bytes();
    assert_eq!(got.len(), bytes.len());
    assert_bytes_eq("prefix", &got[..lo], &bytes[..lo]);
    assert_bytes_eq("suffix", &got[hi..], &bytes[hi..]);
    assert_ne!(&got[lo..hi], &bytes[lo..hi]);
}

#[test]
fn enable_disable_works_on_moved_and_duplicated_blocks() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let candidate = d
        .blocks()
        .skip(5)
        .map(|b| b.id())
        .find(|&id| {
            let mut t = parse(&bytes).unwrap();
            t.set_enabled(id, false).is_ok() && t.set_enabled(id, true).is_ok()
        })
        .unwrap();
    let above = d
        .blocks()
        .map(|b| b.id())
        .take_while(|&id| id != candidate)
        .last()
        .unwrap();
    assert!(
        d.move_run_to(&[candidate], MoveDest::Before(above))
            .unwrap()
    );
    d.set_enabled(candidate, false).unwrap();
    assert!(!d.block(candidate).unwrap().is_enabled());
    d.set_enabled(candidate, true).unwrap();
    let copy = d.duplicate_block(candidate).unwrap();
    d.set_enabled(copy, false).unwrap();
    assert!(d.block(copy).unwrap().can_enable());
    d.set_enabled(copy, true).unwrap();
    assert!(d.block(copy).unwrap().is_enabled());
}

#[test]
fn insert_top_leaves_existing_bytes_alone() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let id = d
        .insert_rule_at_top(vec!["Show # N".into(), "  Rarity Rare".into()])
        .unwrap();
    assert_eq!(d.blocks().next().unwrap().id(), id);
    let inserted = d.to_bytes();
    // Everything before the new block (a free-standing preamble) and everything after it is
    // untouched.
    let grown = inserted.len() - bytes.len();
    let at = inserted.windows(8).position(|w| w == b"Show # N").unwrap();
    assert_bytes_eq("untouched prefix", &inserted[..at], &bytes[..at]);
    assert_bytes_eq("untouched suffix", &inserted[at + grown..], &bytes[at..]);
    d.remove_block(id).unwrap();
    assert_bytes_eq("after remove", &d.to_bytes(), &bytes);
}

#[test]
fn v04_dynamic_economy_is_never_touched() {
    let text = fs::read_to_string(manifest().join("tests/fixtures/v04-dynamic.filter")).unwrap();
    let migrated = section::migrate_v04(&text).unwrap().unwrap();
    let mut d = parse(migrated.as_bytes()).unwrap();
    let span = section::find(&d).unwrap().unwrap();
    let econ = |d: &Document| -> Vec<String> {
        let s = section::find(d).unwrap().unwrap();
        d.lines()[s.begin..s.end]
            .iter()
            .map(|l| l.text().to_string())
            .collect()
    };
    let before = econ(&d);
    let rules: Vec<BlockId> = d
        .blocks()
        .filter(|b| b.header_line() < span.begin)
        .map(|b| b.id())
        .collect();
    // The last rule already sits right above the economy section; economy blocks never move.
    let last = *rules.last().unwrap();
    assert!(!d.move_run_to(&[last], MoveDest::End).unwrap());
    let first_economy = d
        .blocks()
        .find(|b| b.header_line() > span.begin)
        .unwrap()
        .id();
    assert!(
        d.move_run_to(&[first_economy], MoveDest::Before(rules[0]))
            .is_err()
    );
    assert_eq!(econ(&d), before);

    let new = d.insert_rule_at_top(vec!["Show # Added".into()]).unwrap();
    assert!(section::find(&d).unwrap().is_some());
    assert_eq!(econ(&d), before);
    let s2 = section::find(&d).unwrap().unwrap();
    assert!(d.block(new).unwrap().header_line() < s2.begin);
    // The new rule is the first one, and the economy stays untouched.
    assert_eq!(d.blocks().next().unwrap().id(), new);
    assert_eq!(econ(&d), before);
    d.remove_block(new).unwrap();
    assert_eq!(econ(&d), before);
}

const RULE: &str = section::RULE_LINE;

#[test]
fn divider_insert_then_remove_is_identity() {
    let bytes = fixture();
    let mut d = parse(&bytes).unwrap();
    let ids: Vec<BlockId> = d.blocks().map(|b| b.id()).collect();
    for id in picks(&d) {
        let k = d.insert_section_above(id, "Probe").unwrap();
        assert_eq!(d.blocks().map(|b| b.id()).collect::<Vec<_>>(), ids);
        d.remove_section(k).unwrap();
        assert_bytes_eq("insert/remove above", d.serialize().as_bytes(), &bytes);
    }
    let k = d.insert_section_at_top("Top").unwrap();
    assert_eq!(k, 0);
    d.remove_section(k).unwrap();
    assert_bytes_eq("insert/remove top", d.serialize().as_bytes(), &bytes);
}

#[test]
fn divider_rename_touches_only_its_line() {
    let src = format!("Show\n\n{RULE}\n# ff:section Old\n{RULE}\n\nHide\n");
    let mut d = parse(src.as_bytes()).unwrap();
    d.rename_section(0, "New name").unwrap();
    let want = src.replace("Old", "New name");
    assert_bytes_eq("rename", d.serialize().as_bytes(), want.as_bytes());
}

#[test]
fn add_rule_lands_above_a_leading_divider() {
    let src = format!("{RULE}\n# ff:section A\n{RULE}\n\nShow\n\tRarity Rare\n");
    let mut d = parse(src.as_bytes()).unwrap();
    d.insert_rule_at_top(vec!["Show".to_string()]).unwrap();
    let want = format!("Show\n\n{src}");
    assert_bytes_eq(
        "add above leading divider",
        d.serialize().as_bytes(),
        want.as_bytes(),
    );

    let src = format!("Show\n\n{RULE}\n# ff:section A\n{RULE}\n\nHide\n");
    let mut d = parse(src.as_bytes()).unwrap();
    d.insert_rule_at_top(vec!["Show".to_string()]).unwrap();
    let want = format!("Show\n\n{src}");
    assert_bytes_eq(
        "add above first rule",
        d.serialize().as_bytes(),
        want.as_bytes(),
    );
}

fn banner(name: &str) -> String {
    format!("{RULE}\n# ff:section {name}\n{RULE}\n")
}

#[test]
fn section_swap_is_its_own_inverse() {
    for eol in ["\n", "\r\n"] {
        let src = format!(
            "Show\n\tRarity Rare\n\n{}\n# stray note\nHide\n\tRarity Normal\n\n{}Show\n\tClass \"Rings\"\n\nShow\n\tClass \"Belts\"\n",
            banner("A"),
            banner("B")
        )
        .replace('\n', eol);
        let mut d = parse(src.as_bytes()).unwrap();
        let ids: Vec<BlockId> = d.blocks().map(|b| b.id()).collect();
        // The rule above A belongs to no section, so A cannot move up; B is the last section.
        assert!(!d.section_can_move(0, true));
        assert!(d.section_can_move(0, false));
        assert!(d.section_can_move(1, true));
        assert!(!d.section_can_move(1, false));
        d.move_section(0, false).unwrap();
        assert_eq!(
            d.blocks().map(|b| b.id()).collect::<Vec<_>>(),
            vec![ids[0], ids[2], ids[3], ids[1]],
            "B's rules now come before A's"
        );
        let want = format!(
            "Show\n\tRarity Rare\n\n{}Show\n\tClass \"Rings\"\n\nShow\n\tClass \"Belts\"\n\n{}\n# stray note\nHide\n\tRarity Normal\n",
            banner("B"),
            banner("A")
        )
        .replace('\n', eol);
        assert_bytes_eq("swap down", d.serialize().as_bytes(), want.as_bytes());
        let names: Vec<String> = section::banners(&d).into_iter().map(|b| b.name).collect();
        assert_eq!(names, ["B", "A"]);
        d.move_section(1, true).unwrap();
        assert_bytes_eq(
            "swap down then up",
            d.serialize().as_bytes(),
            src.as_bytes(),
        );
        assert_eq!(d.blocks().map(|b| b.id()).collect::<Vec<_>>(), ids);
    }
}

#[test]
fn section_swap_keeps_unterminated_last_line() {
    let src = format!("Show\n\n{}Hide\n\n{}Show", banner("A"), banner("B"));
    let mut d = parse(src.as_bytes()).unwrap();
    d.move_section(0, false).unwrap();
    let out = d.serialize();
    assert!(
        out.ends_with("Hide"),
        "the last line stays unterminated: {out:?}"
    );
    d.move_section(1, true).unwrap();
    assert_bytes_eq("unterminated", d.serialize().as_bytes(), src.as_bytes());
}

#[test]
fn section_swap_moves_a_group_run_whole() {
    let group = "# ff:group abc123 1/2\nShow\n\tBaseArmour > 0\n\n# ff:group abc123 2/2\nShow\n\tBaseArmour > 0\n";
    let src = format!("{}\n{group}\n{}\nHide\n", banner("S"), banner("T"));
    let mut d = parse(src.as_bytes()).unwrap();
    d.move_section(1, true).unwrap();
    let out = d.serialize();
    assert!(out.starts_with(&format!(
        "{}\nHide\n\n{}\n{group}",
        banner("T"),
        banner("S")
    )));
    let again = parse(out.as_bytes()).unwrap();
    let nid: Vec<BlockId> = again.blocks().map(|b| b.id()).collect();
    let g = ferrisfilter::filter::group::analyze(&again);
    assert_eq!(g.members(nid[1]).len(), 2, "run still valid");
    assert!(!g.is_broken(nid[1]) && !g.is_broken(nid[2]));
    d.move_section(0, false).unwrap();
    assert_bytes_eq(
        "group swap inverse",
        d.serialize().as_bytes(),
        src.as_bytes(),
    );
}

#[test]
fn an_empty_section_swaps_too() {
    let src = format!("{}\n{}\nHide\n", banner("Empty"), banner("Full"));
    let mut d = parse(src.as_bytes()).unwrap();
    d.move_section(0, false).unwrap();
    let want = format!("{}\nHide\n\n{}", banner("Full"), banner("Empty"));
    assert_bytes_eq("empty swap", d.serialize().as_bytes(), want.as_bytes());
    d.move_section(1, true).unwrap();
    assert_bytes_eq("empty inverse", d.serialize().as_bytes(), src.as_bytes());
}

#[test]
fn nothing_crosses_the_economy_banner() {
    let src = format!(
        "Show\n\n{}\nHide\n\n{RULE}\n{}\n{RULE}\n\nShow\n\tClass \"Rings\"\n",
        banner("User"),
        section::BEGIN_LINE
    );
    let mut d = parse(src.as_bytes()).unwrap();
    let ids: Vec<BlockId> = d.blocks().map(|b| b.id()).collect();
    // ordinals: 0 = User, 1 = Economy
    assert!(!d.section_can_move(1, true));
    assert!(!d.section_can_move(1, false));
    assert!(
        !d.section_can_move(0, false),
        "a user section never swaps with the economy section"
    );
    assert!(matches!(
        d.move_section(1, true),
        Err(ferrisfilter::filter::EditError::SectionLocked)
    ));
    assert!(matches!(
        d.move_section(1, false),
        Err(ferrisfilter::filter::EditError::SectionLocked)
    ));
    assert!(matches!(
        d.rename_section(1, "x"),
        Err(ferrisfilter::filter::EditError::SectionLocked)
    ));
    assert!(matches!(
        d.remove_section(1),
        Err(ferrisfilter::filter::EditError::SectionLocked)
    ));
    // The last user rule cannot pass the economy banner; economy blocks are fixed.
    assert!(!d.move_run_to(&[ids[1]], MoveDest::End).unwrap());
    assert!(d.move_run_to(&[ids[2]], MoveDest::Before(ids[0])).is_err());
    assert!(d.move_section(0, false).is_err());
    assert_bytes_eq(
        "economy untouched",
        d.serialize().as_bytes(),
        src.as_bytes(),
    );
}

#[test]
fn divider_below_economy_stays_put() {
    let src = format!(
        "Show\n\n{RULE}\n{}\n{RULE}\n\nShow\n\tClass \"Rings\"\n\n{}\nHide\n",
        section::BEGIN_LINE,
        banner("After")
    );
    let mut d = parse(src.as_bytes()).unwrap();
    // ordinals: 0 = Economy, 1 = After
    assert!(!d.section_can_move(1, false));
    assert!(!d.section_can_remove(1));
    assert!(d.move_section(1, false).is_err());
    assert!(matches!(
        d.remove_section(1),
        Err(ferrisfilter::filter::EditError::SectionLocked)
    ));
    assert_bytes_eq("untouched", d.serialize().as_bytes(), src.as_bytes());
}
