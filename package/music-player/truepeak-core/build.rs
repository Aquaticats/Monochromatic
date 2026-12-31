//! Build script that hashes the local decoder and meter into a compiled identity.
//!
//! The hash comes only from source files,
//! their relative paths,
//! and canonical code tokens,
//! so the same sources give the same identity on any machine,
//! folder,
//! line-ending style,
//! or source-only checkout.

#[path = "src/measuring_code.rs"]
mod measuring_code;

/// Import filesystem write for the generated Rust constant.
use std::fs;
/// Import the path type to resolve the crate root and output directory.
use std::path::PathBuf;

/// Write `OUT_DIR/measuring_code_id.rs` with the computed measuring-code identity.
fn main() {
    // Cargo gives the package root in CARGO_MANIFEST_DIR for this build script.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // Rebuild when the source-list and canonicalizer themselves change.
    println!("cargo:rerun-if-changed=src/measuring_code.rs");
    println!("cargo:rerun-if-changed=build.rs");
    // Rebuild when any measuring source changes, which is what makes an incremental build notice it.
    for relative in measuring_code::MEASURING_SOURCES {
        println!("cargo:rerun-if-changed={relative}");
    }
    // Watching each decoder directory also detects codec modules added or removed after this build.
    let decoder_dirs: Vec<(&str, PathBuf)> = measuring_code::DECODER_SOURCE_TREES
        .iter()
        .map(|tree| return (tree.domain, root.join(tree.relative)))
        .collect();
    for (_, decoder_dir) in &decoder_dirs {
        println!("cargo:rerun-if-changed={}", decoder_dir.display());
    }
    // Compute the stable identity over the meter and every decoder package's canonicalized production sources.
    let decoder_refs: Vec<(&str, &std::path::Path)> = decoder_dirs
        .iter()
        .map(|(domain, path)| return (*domain, path.as_path()))
        .collect();
    let id = measuring_code::measuring_code_id_of_dirs(&root, &decoder_refs);
    // Cargo sets OUT_DIR to the build-script output folder.
    let out_dir =
        PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR for build scripts"));
    // Generate a plain constant the library includes at compile time.
    let generated = format!("pub const MEASURING_CODE_ID: u64 = {id}u64;\n");
    fs::write(out_dir.join("measuring_code_id.rs"), generated)
        .expect("write the measuring-code identity into OUT_DIR");
}
