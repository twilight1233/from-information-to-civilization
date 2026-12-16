//! Seed decoding and derivation.
//!
//! Rules (approved by user):
//!   - input may be arbitrary text/bytes (UTF-8 or GBK/GB18030)
//!   - decode: strict UTF-8 first, else GB18030 (GBK-compatible)
//!   - "fixed length": hash-all -> SHA-256 of the decoded UTF-8 string -> 32 bytes
//!     optional literal mode fixed32: first 32 UTF-8 bytes (zero padded / truncated) -> SHA-256
//!   - sub-streams: SHA-256(master || domain || a_le || b_le)

use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedMode {
    /// SHA-256 over the whole decoded string (default; long seeds never collide by truncation).
    Hash,
    /// Literal "take fixed length": first 32 UTF-8 bytes of the decoded string, then SHA-256.
    Fixed32,
}

#[derive(Clone, Debug)]
pub struct DecodedSeed {
    pub text: String,
    /// "utf-8" or "gb18030" (GBK-compatible) or "gb18030(replaced)"
    pub encoding: &'static str,
    pub raw_len: usize,
}

pub fn decode_seed(bytes: &[u8]) -> DecodedSeed {
    let raw_len = bytes.len();
    match std::str::from_utf8(bytes) {
        Ok(s) => DecodedSeed {
            text: s.to_owned(),
            encoding: "utf-8",
            raw_len,
        },
        Err(_) => {
            let (cow, _, had_errors) = encoding_rs::GB18030.decode(bytes);
            DecodedSeed {
                text: cow.into_owned(),
                encoding: if had_errors {
                    "gb18030(replaced)"
                } else {
                    "gb18030"
                },
                raw_len,
            }
        }
    }
}

pub fn master_seed(decoded: &DecodedSeed, mode: SeedMode) -> [u8; 32] {
    let mut h = Sha256::new();
    match mode {
        SeedMode::Hash => {
            h.update(decoded.text.as_bytes());
        }
        SeedMode::Fixed32 => {
            let mut buf = [0u8; 32];
            let b = decoded.text.as_bytes();
            let n = b.len().min(32);
            buf[..n].copy_from_slice(&b[..n]);
            h.update(buf);
        }
    }
    let out = h.finalize();
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&out);
    seed
}

/// Derive a 32-byte sub-stream seed from the master seed.
pub fn derive(master: &[u8; 32], domain: &str, a: u32, b: u32) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(master);
    h.update(domain.as_bytes());
    h.update(a.to_le_bytes());
    h.update(b.to_le_bytes());
    let out = h.finalize();
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&out);
    seed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_and_gbk_decode_to_same_master() {
        let text = "文明";
        let utf8 = text.as_bytes();
        // "文明" in GBK is CE C4 C3 F7.
        let gbk: &[u8] = &[0xCE, 0xC4, 0xC3, 0xF7];
        let d1 = decode_seed(utf8);
        let d2 = decode_seed(gbk);
        assert_eq!(d1.text, text);
        assert_eq!(d2.text, text);
        assert_eq!(d1.encoding, "utf-8");
        assert_eq!(d2.encoding, "gb18030");
        assert_eq!(
            master_seed(&d1, SeedMode::Hash),
            master_seed(&d2, SeedMode::Hash)
        );
        assert_eq!(
            master_seed(&d1, SeedMode::Fixed32),
            master_seed(&d2, SeedMode::Fixed32)
        );
    }

    #[test]
    fn long_seed_hash_mode_is_not_truncated() {
        let a = decode_seed("同一个开头但是后缀不一样一二三四五六七八九十".as_bytes());
        let b = decode_seed("同一个开头但是后缀不一样一二三四五六七八九十X".as_bytes());
        assert_ne!(
            master_seed(&a, SeedMode::Hash),
            master_seed(&b, SeedMode::Hash)
        );
        // fixed32 intentionally truncates once the UTF-8 prefix is full.
        assert_eq!(
            master_seed(&a, SeedMode::Fixed32),
            master_seed(&b, SeedMode::Fixed32)
        );
    }
}
