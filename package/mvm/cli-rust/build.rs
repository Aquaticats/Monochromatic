//! What:
//!     Embeds the SHA-256 digest of this crate's Rust source into the binary at build time.
//! Why:
//!     Each start compares the embedded digest with the source in the checkout the caller stands in,
//!     so a binary built from other source hands every call to Node instead of answering from old code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // This is the build step before the program runs: bake in the digest of the source it was built from.
//! ```

/// Use the digest module the program itself compiles.
/// What:
///     `source_digest` is the file `src/source_digest.rs`,
/// included here at the same path.
///     Its sibling is a copy of the walk in this script,
/// which would drift from the runtime's walk.
/// Why:
///     The build and the program must include the same files in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { digestOfCheckout } from './src/source-digest.ts';
/// ```
#[path = "src/source_digest.rs"]
mod source_digest;

/// Import the environment lookup for Cargo's manifest folder.
/// What:
///     `env::var` reads one named variable from the build script's environment.
///     Its sibling `env::var_os` keeps non-UTF-8 values,
/// which a path need not have.
/// Why:
///     Cargo tells the build script where this crate stands,
/// so the checkout root is two folders above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { env } from 'node:process';
/// ```
use std::env;

/// Import the borrowed and owned path types for the checkout root.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments or walk ancestors.
/// Why:
///     The digest takes the checkout root as a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Bake the checkout's source digest into the compiled program and tell Cargo what to watch.
/// What:
///     `fn main()` reads `CARGO_MANIFEST_DIR`,
/// moves three folders up to the checkout root,
///     computes the digest and prints Cargo's two directives,
/// `cargo:rustc-env` and `cargo:rerun-if-changed`.
///     Its sibling is doing this in the running program,
/// which would not know the build's source.
/// Why:
///     `env!("MVM_BUILT_SOURCE_DIGEST")` in the program then holds the digest of the source this build compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = resolve(process.env.CARGO_MANIFEST_DIR, '../../..');
/// console.log(`cargo:rustc-env=MVM_BUILT_SOURCE_DIGEST=${digestOfCheckout(root)}`);
/// for (const path of [...SOURCE_FILES, ...SOURCE_FOLDERS]) console.log(`cargo:rerun-if-changed=${resolve(root, path)}`);
/// ```
fn main() {
    // What: the folder holding this crate's Cargo.toml.
    // Why:  the checkout root stands two folders above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifestDir = process.env.CARGO_MANIFEST_DIR;
    // ```
    let manifest_dir: String = env::var("CARGO_MANIFEST_DIR")
        .expect("Cargo must set CARGO_MANIFEST_DIR for this build script");
    // What: the checkout root path built from the manifest folder.
    // Why:  the source digest paths are relative to the checkout root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(manifestDir, '..', '..');
    // ```
    let root: PathBuf = PathBuf::from(manifest_dir.as_str())
        .join("..")
        .join("..")
        .join("..");
    // What: the checkout root with `..` resolved, as the running program spells it.
    // Why:  both sides must name the same paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const canonical = realpathSync(root);
    // ```
    let canonical: PathBuf = std::fs::canonicalize(root.as_path())
        .expect("the checkout root above this crate must be resolvable");
    // What: the digest of the checkout's Rust source.
    // Why:  this text is what the running program compares its caller's checkout against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = digestOfCheckout(canonical);
    // ```
    let digest: String = source_digest::digest_of_checkout(canonical.as_path())
        .expect("the checkout's Rust source must be readable at build time");
    // What: the compile-time environment value the program reads with `env!`.
    // Why:  the build's source digest must travel inside the binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // println!('cargo:rustc-env=MVM_BUILT_SOURCE_DIGEST=' + digest);
    // ```
    println!("cargo:rustc-env=MVM_BUILT_SOURCE_DIGEST={digest}");
    // What: tell Cargo to rerun this script when any manifest or source folder changes.
    // Why:  an incremental build after a source change must bake the new digest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const relative of [...source_digest::SOURCE_FILES, ...source_digest::SOURCE_FOLDERS]) println!(`cargo:rerun-if-changed=${canonical.join(relative).display()}`);
    // ```
    for relative in source_digest::SOURCE_FILES {
        println!(
            "cargo:rerun-if-changed={}",
            canonical.join(Path::new(*relative)).display()
        );
    }
    for relative in source_digest::SOURCE_FOLDERS {
        println!(
            "cargo:rerun-if-changed={}",
            canonical.join(Path::new(*relative)).display()
        );
    }
}
