//! Well-formedness guard for the item-text corpus (`tests/fixtures/item-text/`).
//!
//! No parser is involved: byte checks, sidecar shape checks, README provenance
//! markers and a trivial header scan that catches mis-copied samples. Reads
//! only committed files; spawns nothing.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn corpus_dir() -> PathBuf {
    manifest().join("tests/fixtures/item-text")
}

/// Sorted (stem, bytes) of every `*.txt` sample.
fn samples() -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(corpus_dir())
        .expect("read tests/fixtures/item-text")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "txt"))
        .map(|p| {
            let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
            let bytes = fs::read(&p).expect("read sample");
            (stem, bytes)
        })
        .collect();
    v.sort();
    v
}

fn sidecar_stems() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(corpus_dir())
        .expect("read tests/fixtures/item-text")
        .map(|e| {
            e.expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|n| n.strip_suffix(".expected.json").map(str::to_owned))
        .collect();
    v.sort();
    v
}

fn sidecar(stem: &str) -> Value {
    let p = corpus_dir().join(format!("{stem}.expected.json"));
    let s = fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("tests/fixtures/item-text/{stem}.expected.json: {e}"));
    serde_json::from_str(&s)
        .unwrap_or_else(|e| panic!("tests/fixtures/item-text/{stem}.expected.json: {e}"))
}

fn window(bytes: &[u8], at: usize) -> String {
    let from = at.saturating_sub(10);
    let to = (at + 10).min(bytes.len());
    bytes[from..to].escape_ascii().to_string()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("sample is UTF-8")
}

#[test]
fn crlf_only() {
    for (stem, b) in samples() {
        let rel = format!("tests/fixtures/item-text/{stem}.txt");
        if b.is_empty() {
            let j = sidecar(&stem);
            assert!(
                !j["refused"].is_null(),
                "{rel}: zero-byte sample must have a non-null `refused`"
            );
            continue;
        }
        for (i, &c) in b.iter().enumerate() {
            if c == b'\n' && (i == 0 || b[i - 1] != b'\r') {
                panic!("{rel}: bare LF at byte {i}: {}", window(&b, i));
            }
            if c == b'\r' && b.get(i + 1) != Some(&b'\n') {
                panic!("{rel}: bare CR at byte {i}: {}", window(&b, i));
            }
        }
        assert!(
            b.ends_with(b"\r\n"),
            "{rel}: must end with CRLF: {}",
            window(&b, b.len())
        );
    }
}

#[test]
fn every_sample_has_a_sidecar() {
    let a: Vec<String> = samples().into_iter().map(|(s, _)| s).collect();
    let b = sidecar_stems();
    for s in &a {
        assert!(b.contains(s), "{s}.txt has no {s}.expected.json");
    }
    for s in &b {
        assert!(a.contains(s), "{s}.expected.json has no {s}.txt");
    }
}

const RARITIES: &[&str] = &["Normal", "Magic", "Rare", "Unique", "Currency", "Gem"];
const RECOVERY: &[&str] = &[
    "second-line",
    "single-line",
    "magic-name",
    "unidentified-base",
    "waystone",
    "uncut-gem",
    "gem-name",
    "class-only",
];
const DEFENCES: &[&str] = &[
    "Full AR", "Full EV", "Full ES", "AR/EV", "AR/ES", "EV/ES", "AR/EV/ES",
];

#[test]
fn sidecars_have_required_keys_and_types() {
    for stem in sidecar_stems() {
        let j = sidecar(&stem);
        let rel = format!("tests/fixtures/item-text/{stem}.expected.json");
        let o = j
            .as_object()
            .unwrap_or_else(|| panic!("{rel}: not an object"));
        let get = |k: &str| {
            o.get(k)
                .unwrap_or_else(|| panic!("{rel}: missing key `{k}`"))
        };
        let str_or_null = |k: &str| {
            let v = get(k);
            assert!(
                v.is_string() || v.is_null(),
                "{rel}: `{k}` must be string or null"
            );
        };
        let int_or_null = |k: &str| {
            let v = get(k);
            assert!(
                v.is_null() || v.as_i64().is_some(),
                "{rel}: `{k}` must be integer or null"
            );
        };
        let prov = get("provenance")
            .as_str()
            .unwrap_or_else(|| panic!("{rel}: provenance"));
        let source = get("source")
            .as_str()
            .unwrap_or_else(|| panic!("{rel}: source"));
        match prov {
            "verified" => assert!(
                source.starts_with("https://") || source.starts_with("author: "),
                "{rel}: verified source must be https:// or `author: ` (the author's capture)"
            ),
            "reconstructed" => assert!(
                source.starts_with("reconstructed: "),
                "{rel}: reconstructed source must start with `reconstructed: `"
            ),
            other => panic!("{rel}: bad provenance `{other}`"),
        }
        let fl = get("flavour")
            .as_str()
            .unwrap_or_else(|| panic!("{rel}: flavour"));
        assert!(
            ["advanced", "plain", "unknown"].contains(&fl),
            "{rel}: bad flavour `{fl}`"
        );
        for k in ["item_class", "name", "base_line", "base_type", "refused"] {
            str_or_null(k);
        }
        for k in [
            "item_level",
            "quality",
            "rune_sockets",
            "stack_size",
            "unidentified_tier",
            "waystone_tier",
            "gem_level",
        ] {
            int_or_null(k);
        }
        for k in ["unidentified", "corrupted"] {
            assert!(get(k).is_boolean(), "{rel}: `{k}` must be a bool");
        }
        let refused = !get("refused").is_null();
        match get("rarity") {
            Value::Null => assert!(refused, "{rel}: null rarity only for negatives"),
            Value::String(r) => assert!(RARITIES.contains(&r.as_str()), "{rel}: bad rarity `{r}`"),
            _ => panic!("{rel}: rarity must be string or null"),
        }
        match get("base_recovery") {
            Value::Null => assert!(refused, "{rel}: null base_recovery only for negatives"),
            Value::String(r) => assert!(
                RECOVERY.contains(&r.as_str()),
                "{rel}: bad base_recovery `{r}`"
            ),
            _ => panic!("{rel}: base_recovery must be string or null"),
        }
        match get("defences") {
            Value::Null => {}
            Value::String(d) => {
                assert!(DEFENCES.contains(&d.as_str()), "{rel}: bad defences `{d}`")
            }
            _ => panic!("{rel}: defences must be string or null"),
        }
    }
}

#[test]
fn readme_lists_every_sample_with_matching_provenance() {
    let readme = fs::read_to_string(corpus_dir().join("README.md")).expect("README.md");
    for (stem, _) in samples() {
        let needle = format!("`{stem}.txt`");
        let line = readme
            .lines()
            .find(|l| l.contains(&needle))
            .unwrap_or_else(|| panic!("README.md does not list {stem}.txt"));
        let prov = sidecar(&stem)["provenance"].as_str().unwrap().to_owned();
        let verified = line.contains("verified (");
        let reconstructed = line.contains("reconstructed");
        match prov.as_str() {
            "verified" => assert!(
                verified && !reconstructed,
                "README line for {stem}.txt must say `verified (...)`: {line}"
            ),
            _ => assert!(
                reconstructed && !verified,
                "README line for {stem}.txt must say `reconstructed`: {line}"
            ),
        }
    }
}

#[test]
fn headers_agree_with_sidecars() {
    for (stem, b) in samples() {
        let j = sidecar(&stem);
        if !j["refused"].is_null() {
            continue;
        }
        let rel = format!("tests/fixtures/item-text/{stem}.txt");
        let t = text(&b);
        let lines: Vec<&str> = t.split("\r\n").collect();
        let first = lines.iter().find(|l| !l.is_empty()).copied().unwrap_or("");
        assert!(
            first.starts_with("Item Class:") || first.starts_with("Rarity:"),
            "{rel}: first line is `{first}`"
        );
        let value = |prefix: &str| {
            lines
                .iter()
                .find_map(|l| l.strip_prefix(prefix))
                .map(|v| v.trim().to_owned())
        };
        assert_eq!(
            value("Rarity:"),
            j["rarity"].as_str().map(str::to_owned),
            "{rel}: rarity"
        );
        assert_eq!(
            value("Item Class:"),
            j["item_class"].as_str().map(str::to_owned),
            "{rel}: item_class"
        );
        assert_eq!(
            value("Item Level:").and_then(|v| v.parse::<i64>().ok()),
            j["item_level"].as_i64(),
            "{rel}: item_level"
        );
        assert_eq!(
            lines.contains(&"Corrupted"),
            j["corrupted"].as_bool().unwrap(),
            "{rel}: corrupted"
        );
    }
}

#[test]
fn gitattributes_keeps_samples_byte_exact() {
    let g = fs::read_to_string(manifest().join(".gitattributes")).expect(".gitattributes");
    assert!(
        g.lines()
            .any(|l| l.trim() == "tests/fixtures/item-text/*.txt -text"),
        ".gitattributes lacks `tests/fixtures/item-text/*.txt -text`"
    );
}

#[test]
fn corpus_covers_the_required_categories() {
    let all: Vec<Value> = sidecar_stems().iter().map(|s| sidecar(s)).collect();
    let any = |what: &str, f: &dyn Fn(&Value) -> bool| {
        assert!(all.iter().any(f), "corpus has no sample for: {what}");
    };
    let s = |v: &Value, k: &str| v[k].as_str().map(str::to_owned);
    for r in ["Normal", "Magic", "Rare", "Unique"] {
        any(r, &|v| s(v, "rarity").as_deref() == Some(r));
    }
    for c in [
        "One Hand Swords",
        "Two Hand Swords",
        "Daggers",
        "Traps",
        "Tower Shields",
        "Crest Shields",
        "Targes",
    ] {
        any(&format!("1.0 class {c}"), &|v| {
            s(v, "item_class").as_deref() == Some(c)
        });
    }
    any("unidentified", &|v| {
        v["unidentified"].as_bool() == Some(true)
    });
    any("charm", &|v| {
        s(v, "item_class").as_deref() == Some("Charms")
    });
    any("waystone", &|v| {
        s(v, "item_class").as_deref() == Some("Waystones")
    });
    any("tablet", &|v| {
        s(v, "item_class").as_deref() == Some("Tablet")
    });
    any("uncut gem", &|v| {
        s(v, "base_recovery").as_deref() == Some("uncut-gem")
    });
    any("meta gem without class", &|v| {
        s(v, "base_recovery").as_deref() == Some("gem-name") && v["item_class"].is_null()
    });
    any("plain flavour", &|v| {
        s(v, "flavour").as_deref() == Some("plain")
    });
    any("negative", &|v| !v["refused"].is_null());
}
