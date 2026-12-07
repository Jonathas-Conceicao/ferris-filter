//! The item icon index as the item parser's base dictionary.

use std::sync::Arc;

use super::ItemIcons;
use super::format::{DEF_ARMOUR, DEF_ENERGY_SHIELD, DEF_EVASION};
use crate::picker::{BaseDictionary, BaseInfo, ChainDictionary, DefenceBits, SeedDictionary};

/// The icon pack as a [`BaseDictionary`]; no I/O until the first lookup.
pub struct IconDictionary(pub Arc<ItemIcons>);

impl BaseDictionary for IconDictionary {
    fn lookup(&self, name: &str) -> Option<BaseInfo> {
        let b = self.0.lookup(name)?;
        let defences = (b.defences != 0).then(|| DefenceBits {
            armour: b.defences & DEF_ARMOUR != 0,
            evasion: b.defences & DEF_EVASION != 0,
            energy_shield: b.defences & DEF_ENERGY_SHIELD != 0,
        });
        Some(BaseInfo {
            // The queried name: `ItemIcons::lookup` is fuzzy, the parser wants the filter BaseType.
            name: name.to_string(),
            class: b.class.map(str::to_string),
            defences,
        })
    }
}

/// The picker's dictionary chain: the icon index first, then the built-in seed.
pub fn pick_dictionary(icons: Arc<ItemIcons>) -> Result<ChainDictionary, String> {
    Ok(ChainDictionary(vec![
        Box::new(IconDictionary(icons)),
        Box::new(SeedDictionary::builtin()?),
    ]))
}
