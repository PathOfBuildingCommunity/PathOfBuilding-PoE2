//! Path hashes used as keys in the bundle index.

/// MurmurHash64A of the lower-cased path, as used by current (PoE2 and 3.21.2+) indexes.
pub fn murmur64a(path: &str) -> u64 {
    const SEED: u64 = 0x1337_b33f;
    const M: u64 = 0xc6a4_a793_5bd1_e995;
    const R: u32 = 47;
    let data = path.to_ascii_lowercase().into_bytes();
    let mut h = SEED ^ (data.len() as u64).wrapping_mul(M);
    let (chunks, tail) = data.as_chunks::<8>();
    for chunk in chunks {
        let mut k = u64::from_le_bytes(*chunk);
        k = k.wrapping_mul(M);
        k ^= k >> R;
        k = k.wrapping_mul(M);
        h ^= k;
        h = h.wrapping_mul(M);
    }
    if !tail.is_empty() {
        for (i, &b) in tail.iter().enumerate() {
            h ^= (b as u64) << (8 * i);
        }
        h = h.wrapping_mul(M);
    }
    h ^= h >> R;
    h = h.wrapping_mul(M);
    h ^= h >> R;
    h
}

/// FNV-1a 64 of `path + "++"`, used by older indexes.
pub fn fnv1a64(path: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.bytes().chain(*b"++") {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
