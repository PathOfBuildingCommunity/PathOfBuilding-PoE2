//! Numeric and text helpers from `Modules/Common.lua`, with identical semantics.

use pob_lua_pattern::{Repl, try_gsub};

/// `round(val)`: rounds half up (2.5 -> 3, -2.5 -> -2).
pub fn round(val: f64) -> f64 {
    (val + 0.5).floor()
}

/// `round(val, dec)`.
pub fn round_to(val: f64, dec: i32) -> f64 {
    let p = 10f64.powi(dec);
    (val * p + 0.5).floor() / p
}

/// `floor(val, dec)`: floors with a small epsilon to absorb representation error.
pub fn floor_to(val: f64, dec: i32) -> f64 {
    let mult = 10f64.powi(dec);
    (val * mult + 0.0001).floor() / mult
}

/// `roundSymmetric(val)`: rounds half away from zero.
pub fn round_symmetric(val: f64) -> f64 {
    if val >= 0.0 { (val + 0.5).floor() } else { (val - 0.5).ceil() }
}

/// `roundSymmetric(val, dec)`.
pub fn round_symmetric_to(val: f64, dec: i32) -> f64 {
    let factor = 10f64.powi(dec);
    if val >= 0.0 { (val * factor + 0.5).floor() / factor } else { (val * factor - 0.5).ceil() / factor }
}

/// `floorSymmetric(val)`: truncates towards zero.
pub fn floor_symmetric(val: f64) -> f64 {
    val.trunc()
}

/// `floorSymmetric(val, dec)`.
pub fn floor_symmetric_to(val: f64, dec: i32) -> f64 {
    let factor = 10f64.powi(dec);
    (val * factor).trunc() / factor
}

/// `ceilSymmetric(val)`: rounds away from zero.
pub fn ceil_symmetric(val: f64) -> f64 {
    if val >= 0.0 { val.ceil() } else { val.floor() }
}

/// `alwaysPositiveRound(val)`.
pub fn always_positive_round(val: f64) -> f64 {
    floor_symmetric(val + 0.5)
}

/// `triangular(n)`.
pub fn triangular(n: f64) -> f64 {
    n * (n + 1.0) / 2.0
}

/// `math.modf(x)` integral part, as used by `m_modf(...)` in a single-value context.
pub fn modf_int(x: f64) -> f64 {
    x.trunc()
}

/// `formatRound(val, dec)`.
pub fn format_round(val: f64, dec: i32) -> f64 {
    round_to(val, dec)
}

/// `sanitiseText`: normalises typographic characters and strips `<...>` markup, only
/// when the text contains a byte >= 128 or `<`.
pub fn sanitise_text(text: &str) -> String {
    let bytes = text.as_bytes();
    if !bytes.iter().any(|&b| b >= 128 || b == b'<') {
        return text.to_string();
    }
    const STEPS: &[(&[u8], &[u8])] = &[
        (b"%b<>", b""),
        (b"\xE2\x80\x90", b"-"),
        (b"\xE2\x80\x91", b"-"),
        (b"\xE2\x80\x92", b"-"),
        (b"\xE2\x80\x93", b"-"),
        (b"\xE2\x80\x94", b"-"),
        (b"\xE2\x80\x95", b"-"),
        (b"\xE2\x88\x92", b"-"),
        (b"\xE2\x80\xA2 ?", b""),
        (b"\xC3\xA4", b"a"),
        (b"\xC3\xB6", b"o"),
        (b"\xC3\xAD", b"i"),
        (b"\xC3\xB3", b"o"),
        (b"\x96", b"-"),
        (b"\x97", b"-"),
        (b"\xE4", b"a"),
        (b"\xF6", b"o"),
        (b"[\x80-\xFF]", b"?"),
    ];
    let mut cur = bytes.to_vec();
    for (pat, rep) in STEPS {
        let rep = std::str::from_utf8(rep).expect("ascii replacement");
        cur = try_gsub(&cur, pat, Repl::Str(rep), None).expect("static pattern").0;
    }
    String::from_utf8(cur).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding() {
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round_symmetric(-2.5), -3.0);
        assert_eq!(round_to(1.2345, 2), 1.23);
        assert_eq!(floor_symmetric(-1.7), -1.0);
    }

    #[test]
    fn sanitise() {
        assert_eq!(sanitise_text("plain"), "plain");
        assert_eq!(sanitise_text("a\u{2013}b <x>c</x>"), "a-b c");
        assert_eq!(sanitise_text("Mj\u{f6}lner"), "Mjolner");
    }
}
