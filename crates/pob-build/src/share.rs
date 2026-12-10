//! Build sharing codes: the build XML, zlib-compressed and base64-encoded with the
//! URL-safe alphabet substitutions `+` -> `-` and `/` -> `_` (ImportTab's
//! "Generate"/"Import" and `Inflate`/`Deflate` from the SimpleGraphic host).

use std::io::{Read, Write};

use anyhow::{Context, Result};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::Compression;
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::ZlibEncoder;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `common.base64.encode(Deflate(xml)):gsub("+","-"):gsub("/","_")`.
pub fn encode_build_code(xml: &str) -> Result<String> {
    let compressed = deflate(xml.as_bytes())?;
    Ok(STANDARD.encode(compressed).replace('+', "-").replace('/', "_"))
}

/// `Inflate(common.base64.decode(code:gsub("-","+"):gsub("_","/")))`.
pub fn decode_build_code(code: &str) -> Result<String> {
    let normalised = code.replace('-', "+").replace('_', "/");
    let compressed = base64_decode_lenient(&normalised);
    let raw = inflate(&compressed)?;
    String::from_utf8(raw).context("build code does not contain UTF-8 text")
}

/// `Deflate(data)`: zlib-wrapped DEFLATE at the default level.
pub fn deflate(data: &[u8]) -> Result<Vec<u8>> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data)?;
    Ok(enc.finish()?)
}

/// `Inflate(data)`: accepts zlib or gzip framing, detected from the header.
pub fn inflate(data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    if data.starts_with(&[0x1f, 0x8b]) {
        GzDecoder::new(data).read_to_end(&mut out).context("inflating gzip data")?;
    } else {
        ZlibDecoder::new(data).read_to_end(&mut out).context("inflating zlib data")?;
    }
    Ok(out)
}

/// `common.base64.decode` (runtime/lua/base64.lua): characters outside the alphabet
/// are dropped, `=` is ignored and trailing bits that do not fill a byte are
/// discarded, so malformed input decodes to something rather than failing.
pub fn base64_decode_lenient(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits = 0;
    for b in text.bytes() {
        let Some(v) = ALPHABET.iter().position(|&c| c == b) else { continue };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

/// `common.base64.encode`.
pub fn base64_encode(data: &[u8]) -> String {
    STANDARD.encode(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_round_trip() {
        let xml = "<?xml version=\"1.0\"?><PathOfBuilding2><Build level=\"90\"/></PathOfBuilding2>";
        let code = encode_build_code(xml).unwrap();
        assert!(!code.contains('+') && !code.contains('/'));
        assert_eq!(decode_build_code(&code).unwrap(), xml);
    }

    #[test]
    fn lenient_base64() {
        assert_eq!(base64_decode_lenient("aGVsbG8="), b"hello");
        assert_eq!(base64_decode_lenient("aGVs\nbG8"), b"hello");
        assert_eq!(base64_decode_lenient("aGVsbG8*=="), b"hello");
    }
}
