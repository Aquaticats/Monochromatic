//! What:
//! The dated nightly toolchains whose keyed folders exist and that no checkout pins.
//! Why:
//! Retiring a toolchain is removing its folder,
//! and a folder a checkout pins is still in use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function retiredToolchainNames(trees: Tree[], pinned: Set<string>): Set<string>
//! ```
/// Imports the tree and the key its toolchain is named by.
use crate::lean_build_trees::{
    Tree,
    TreeKind,
};
/// Imports the check that a keyed folder names a dated nightly.
use crate::lean_rustup_toolchains::dated_nightly_name;
/// Imports the set the pinned names are held in and answered with.
use std::collections::HashSet;
/// What:
/// `fn retired_toolchain_names(trees: &[Tree], pinned: &HashSet<String>) -> HashSet<String>` lists the dated nightlies whose keyed
/// folders exist and that no checkout pins.
/// Why:
/// Retiring a toolchain is removing its folder.
/// A folder may be spelled with the target triple
/// (`nightly-2026-11-16-x86_64-unknown-linux-gnu`) while the lock pins the short name
/// (`nightly-2026-11-16`),
/// and a folder judged by its own name alone was retired although that nightly is pinned
/// (Low 2 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retiredToolchainNames(trees: Tree[], pinned: Set<string>): Set<string>
/// ```
pub(crate) fn retired_toolchain_names(
    trees: &[Tree],
    pinned: &HashSet<String>,
) -> HashSet<String> {
    let mut retired: HashSet<String> = HashSet::new();
    for tree in trees {
        if let TreeKind::Keyed(name) = &tree.kind
            && let Some(short) = dated_nightly_name(name)
            && !pinned.contains(name)
            && !pinned.contains(&short)
        {
            retired.insert(name.clone());
        }
    }
    return retired;
}
