#![allow(dead_code)]
//! What:
//!     Names the checkout's TypeScript program path as text.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::path::Path;

/// The checkout's TypeScript program path as text.
pub(crate) fn cli_path_text() -> String {
    return fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
        .expect("the checkout's TypeScript program must resolve")
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
}
