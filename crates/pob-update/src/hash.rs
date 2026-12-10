//! File digests in lower-case hex, as the manifests write them.

use std::fs::File;
use std::io;
use std::path::Path;

use sha1::Digest;

pub fn sha1_file(path: &Path) -> io::Result<String> {
    digest_file::<sha1::Sha1>(path)
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    digest_file::<sha2::Sha256>(path)
}

fn digest_file<D: Digest + io::Write>(path: &Path) -> io::Result<String> {
    let mut hasher = D::new();
    io::copy(&mut File::open(path)?, &mut hasher)?;
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}
