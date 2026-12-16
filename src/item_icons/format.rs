//! The item icon pack format: one source of truth for the loader and the `ff-art` tool.
//!
//! This file uses only `std` and `serde`, with no `crate::` or `super::` paths, because
//! `tools/ff-art` includes it with `#[path]`.
//!
//! Layout (little-endian): magic `FFIP` | u32 format | u64 build_id | u32 count | u32 reserved,
//! then `count` table entries (u32 offset, u32 len, u16 w_px, u16 h_px), then the WebP blobs.
//! `build_id` is FNV-1a 64 over every byte after the 24-byte header.

use serde::{Deserialize, Serialize};

pub const PACK_MAGIC: [u8; 4] = *b"FFIP";
pub const FORMAT: u32 = 1;
pub const HEADER_LEN: usize = 24;
pub const ENTRY_LEN: usize = 12;
pub const MAX_BLOB_LEN: u32 = 2 * 1024 * 1024;
pub const MAX_ICON_PX: u16 = 1024;
pub const PACK_FILE: &str = "item-icons.pack";
pub const INDEX_FILE: &str = "item-icons.json";
pub const NOTICE_FILE: &str = "ITEM-ICONS-NOTICE.txt";

/// Defence bits in [`BaseRec::def`].
pub const DEF_ARMOUR: u8 = 1;
pub const DEF_EVASION: u8 = 2;
pub const DEF_ENERGY_SHIELD: u8 = 4;

/// FNV-1a 64-bit hash.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The 16 lowercase hex chars of a build id.
pub fn build_id_hex(id: u64) -> String {
    format!("{id:016x}")
}

/// Parse [`build_id_hex`] output (exactly 16 lowercase hex chars).
pub fn parse_build_id_hex(s: &str) -> Option<u64> {
    if s.len() != 16
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    u64::from_str_radix(s, 16).ok()
}

/// Decoded pack header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub format: u32,
    pub build_id: u64,
    pub count: u32,
}

fn rd_u16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        b.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}
fn rd_u32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn rd_u64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        b.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

impl Header {
    /// Decode and check the first [`HEADER_LEN`] bytes.
    pub fn decode(buf: &[u8]) -> Result<Header, String> {
        if buf.len() < HEADER_LEN {
            return Err("pack is shorter than its header".to_string());
        }
        if buf[0..4] != PACK_MAGIC {
            return Err("pack has the wrong magic".to_string());
        }
        let bad = || "pack header is unreadable".to_string();
        let format = rd_u32(buf, 4).ok_or_else(bad)?;
        if format != FORMAT {
            return Err(format!("pack format {format} is not supported"));
        }
        Ok(Header {
            format,
            build_id: rd_u64(buf, 8).ok_or_else(bad)?,
            count: rd_u32(buf, 16).ok_or_else(bad)?,
        })
    }
}

/// One table entry: where a blob sits in the pack and its pixel size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub offset: u32,
    pub len: u32,
    pub w_px: u16,
    pub h_px: u16,
}

impl Entry {
    /// Decode and validate `count` entries from `buf` (the bytes right after the header).
    pub fn decode_table(buf: &[u8], count: u32, file_len: u64) -> Result<Vec<Entry>, String> {
        let table_len = u64::from(count) * ENTRY_LEN as u64;
        if (buf.len() as u64) < table_len {
            return Err("pack table is truncated".to_string());
        }
        let table_end = HEADER_LEN as u64 + table_len;
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            let at = i * ENTRY_LEN;
            let bad = || "pack table is unreadable".to_string();
            let e = Entry {
                offset: rd_u32(buf, at).ok_or_else(bad)?,
                len: rd_u32(buf, at + 4).ok_or_else(bad)?,
                w_px: rd_u16(buf, at + 8).ok_or_else(bad)?,
                h_px: rd_u16(buf, at + 10).ok_or_else(bad)?,
            };
            let end = e
                .offset
                .checked_add(e.len)
                .ok_or_else(|| format!("icon {i} runs past the pack"))?;
            if u64::from(e.offset) < table_end || u64::from(end) > file_len {
                return Err(format!("icon {i} lies outside the pack"));
            }
            if e.len == 0 || e.len > MAX_BLOB_LEN {
                return Err(format!("icon {i} has an unusable size"));
            }
            if e.w_px == 0 || e.h_px == 0 || e.w_px > MAX_ICON_PX || e.h_px > MAX_ICON_PX {
                return Err(format!("icon {i} has unusable dimensions"));
            }
            out.push(e);
        }
        Ok(out)
    }
}

/// One blob to be packed.
pub struct BlobIn<'a> {
    pub bytes: &'a [u8],
    pub w_px: u16,
    pub h_px: u16,
}

/// Build the pack bytes; returns them with the build id.
pub fn write_pack(blobs: &[BlobIn]) -> Result<(Vec<u8>, u64), String> {
    let count = u32::try_from(blobs.len()).map_err(|_| "too many icons".to_string())?;
    let mut body: Vec<u8> = Vec::new();
    let mut offset = (HEADER_LEN + blobs.len() * ENTRY_LEN) as u64;
    for b in blobs {
        let len = u32::try_from(b.bytes.len()).map_err(|_| "icon too large".to_string())?;
        let off = u32::try_from(offset).map_err(|_| "pack exceeds 4 GiB".to_string())?;
        body.extend_from_slice(&off.to_le_bytes());
        body.extend_from_slice(&len.to_le_bytes());
        body.extend_from_slice(&b.w_px.to_le_bytes());
        body.extend_from_slice(&b.h_px.to_le_bytes());
        offset += u64::from(len);
        if offset > u64::from(u32::MAX) {
            return Err("pack exceeds 4 GiB".to_string());
        }
    }
    for b in blobs {
        body.extend_from_slice(b.bytes);
    }
    let build_id = fnv1a64(&body);
    let mut out = Vec::with_capacity(HEADER_LEN + body.len());
    out.extend_from_slice(&PACK_MAGIC);
    out.extend_from_slice(&FORMAT.to_le_bytes());
    out.extend_from_slice(&build_id.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&body);
    Ok((out, build_id))
}

/// The JSON index beside the pack.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Index {
    pub format: u32,
    pub build_id: String,
    pub px_per_cell: u32,
    pub quality: u32,
    pub schema_created: Option<u64>,
    pub icon_count: u32,
    pub classes: Vec<ClassRec>,
    pub bases: Vec<BaseRec>,
    /// Unique items by name, with their own art (an older index has none).
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub uniques: Vec<UniqueRec>,
}

/// One unique item's art, keyed by its name (the first name line of identified item text).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniqueRec {
    pub name: String,
    pub icon: u32,
    pub cells: [u8; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassRec {
    pub name: String,
    pub cells: [u8; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseRec {
    pub name: String,
    pub id: String,
    pub icon: u32,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub class: Option<u32>,
    pub cells: [u8; 2],
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub def: Option<u8>,
    /// The art the game draws for any unique of this base when it has no art of its own (relics:
    /// one unique art per size). Absent for most bases and in an older index.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub unique_icon: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<BlobIn<'static>> {
        vec![
            BlobIn {
                bytes: b"aaaa",
                w_px: 64,
                h_px: 64,
            },
            BlobIn {
                bytes: b"bbbbbb",
                w_px: 64,
                h_px: 128,
            },
            BlobIn {
                bytes: b"cc",
                w_px: 8,
                h_px: 8,
            },
        ]
    }

    #[test]
    fn round_trip_header_and_table() {
        let (bytes, id) = write_pack(&sample()).unwrap();
        let h = Header::decode(&bytes).unwrap();
        assert_eq!((h.format, h.count, h.build_id), (1, 3, id));
        let t = Entry::decode_table(&bytes[HEADER_LEN..], 3, bytes.len() as u64).unwrap();
        assert_eq!(t.len(), 3);
        let e = t[1];
        assert_eq!(
            &bytes[e.offset as usize..(e.offset + e.len) as usize],
            b"bbbbbb"
        );
        assert_eq!(id, fnv1a64(&bytes[HEADER_LEN..]));
    }

    #[test]
    fn build_id_is_deterministic_and_sensitive() {
        let (a, ia) = write_pack(&sample()).unwrap();
        let (b, ib) = write_pack(&sample()).unwrap();
        assert_eq!((a, ia), (b, ib));
        let mut s = sample();
        s[2].bytes = b"cd";
        assert_ne!(write_pack(&s).unwrap().1, ia);
    }

    #[test]
    fn header_rejections() {
        let (mut bytes, _) = write_pack(&sample()).unwrap();
        assert!(Header::decode(&bytes[..10]).is_err());
        let mut m = bytes.clone();
        m[0] = b'X';
        assert!(Header::decode(&m).is_err());
        bytes[4] = 2;
        assert!(Header::decode(&bytes).is_err());
    }

    fn table(e: Entry) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&e.offset.to_le_bytes());
        v.extend_from_slice(&e.len.to_le_bytes());
        v.extend_from_slice(&e.w_px.to_le_bytes());
        v.extend_from_slice(&e.h_px.to_le_bytes());
        v
    }

    #[test]
    fn entry_rejections() {
        let ok = Entry {
            offset: 36,
            len: 10,
            w_px: 64,
            h_px: 64,
        };
        assert!(Entry::decode_table(&table(ok), 1, 100).is_ok());
        let cases = [
            Entry { offset: 10, ..ok },
            Entry {
                offset: u32::MAX,
                len: 10,
                ..ok
            },
            Entry { len: 100, ..ok },
            Entry { len: 0, ..ok },
            Entry {
                len: MAX_BLOB_LEN + 1,
                ..ok
            },
            Entry { w_px: 0, ..ok },
            Entry {
                h_px: MAX_ICON_PX + 1,
                ..ok
            },
        ];
        for c in cases {
            assert!(Entry::decode_table(&table(c), 1, 100).is_err(), "{c:?}");
        }
        assert!(Entry::decode_table(&[0; 4], 1, 100).is_err());
    }

    #[test]
    fn build_id_hex_round_trip() {
        let id = 0x0123456789abcdefu64;
        assert_eq!(build_id_hex(id), "0123456789abcdef");
        assert_eq!(parse_build_id_hex("0123456789abcdef"), Some(id));
        assert_eq!(parse_build_id_hex("0123"), None);
        assert_eq!(parse_build_id_hex("0123456789abcdeg"), None);
        assert_eq!(parse_build_id_hex("0123456789ABCDEF"), None);
    }

    #[test]
    fn index_omits_none_fields() {
        let r = BaseRec {
            name: "A".into(),
            id: "a".into(),
            icon: 0,
            class: None,
            cells: [1, 1],
            def: None,
            unique_icon: None,
        };
        let s = serde_json::to_string(&r).unwrap();
        assert!(!s.contains("class") && !s.contains("def") && !s.contains("unique_icon"));
        let back: BaseRec = serde_json::from_str(&s).unwrap();
        assert_eq!(back.class, None);
    }
}
