//! Links against PoB's patched LuaJIT (`runtime/lua51.dll`), which supports syntax
//! extensions such as `x += y` and `a?.b` that stock LuaJIT rejects.

use std::path::PathBuf;


fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let target = std::env::var("TARGET").unwrap();
    let def = manifest.join("lua51.def");
    let dll = manifest.join("../../runtime/lua51.dll");
    println!("cargo:rerun-if-changed={}", def.display());
    println!("cargo:rerun-if-changed={}", dll.display());

    let lib = out.join("lua51.lib");
    let mut cmd = cc::windows_registry::find(&target, "lib.exe").expect("MSVC lib.exe not found");
    let status = cmd
        .arg(format!("/def:{}", def.display()))
        .arg(format!("/out:{}", lib.display()))
        .arg("/machine:x64")
        .arg("/nologo")
        .status()
        .expect("running lib.exe");
    assert!(status.success(), "lib.exe failed");
    println!("cargo:rustc-link-search=native={}", out.display());

    // OUT_DIR sits under target/<profile>/build/ (build/<pkg>-<hash>/out, or with the newer
    // build-dir layout build/<pkg>/<hash>/out). Binaries live in target/<profile> and, with
    // the older layout, test harnesses in target/<profile>/deps; both need the DLL beside
    // them. The newer layout runs each test harness from its own folder, so runs of those
    // need runtime/ on PATH.
    let profile_dir = out.ancestors().find(|dir| dir.file_name().is_some_and(|name| name == "build")).and_then(|build| build.parent()).expect("OUT_DIR under target/<profile>/build");
    for dir in [profile_dir.to_path_buf(), profile_dir.join("deps")] {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(&dll, dir.join("lua51.dll")).unwrap();
    }

}
