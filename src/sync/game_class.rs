//! The game's own item class for a base type, read from the item icon index built into the exe.
//!
//! poe.ninja's feeds are trade buckets, not item classes: the Abyss feed holds the Gaze items
//! (`Augment`) and the bones (`Stackable Currency`), the Fragments feed holds Map Fragments, Pinnacle
//! Keys, Vault Keys and more. A rule whose `Class ==` names the wrong class never matches in game,
//! so `sync` asks the game data first and uses `mapping.json`'s per-feed class only for a base the
//! index does not know.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::item_icons::{EMBEDDED_INDEX, format::Index};

/// Base name -> class name, from [`EMBEDDED_INDEX`]. Empty if the index cannot be read (a broken
/// build; `tests` guard the committed index).
fn table() -> &'static HashMap<String, String> {
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let Ok(index) = serde_json::from_slice::<Index>(EMBEDDED_INDEX) else {
            return HashMap::new();
        };
        index
            .bases
            .iter()
            .filter_map(|b| {
                let class = index.classes.get(b.class? as usize)?;
                Some((b.name.clone(), class.name.clone()))
            })
            .collect()
    })
}

/// The class the game gives `base_type` (exact name), if the index knows it.
pub fn game_class(base_type: &str) -> Option<&'static str> {
    table().get(base_type).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_knows_the_bones_and_keys() {
        assert_eq!(game_class("Ancient Jawbone"), Some("Stackable Currency"));
        assert_eq!(game_class("Breachstone"), Some("Breachstones"));
        assert_eq!(game_class("Xesht's Reliquary Key"), Some("Vault Keys"));
        assert_eq!(game_class("Origin Core"), Some("Pinnacle Keys"));
        assert_eq!(game_class("Ulaman's Gaze"), Some("Augment"));
        // The tradeable row, not the quest copy or the retired class-less row.
        for key in [
            "Sevira's First Signet",
            "Sevira's Second Signet",
            "Sevira's Third Signet",
            "Ancient Crisis Fragment",
            "Faded Crisis Fragment",
            "Weathered Crisis Fragment",
            "Primary Calamity Fragment",
            "Secondary Calamity Fragment",
            "Tertiary Calamity Fragment",
        ] {
            assert_eq!(game_class(key), Some("Pinnacle Keys"), "{key}");
        }
        assert_eq!(game_class("No Such Base"), None);
    }
}
