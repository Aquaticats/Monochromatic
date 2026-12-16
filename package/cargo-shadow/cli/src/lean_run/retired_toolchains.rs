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
/// Imports the pinned names and the pin files that could not be read.
use crate::lean_rustup_toolchains::Pins;
/// Imports the check that a keyed folder names a dated nightly and the answer a pin of either spelling gives.
use crate::lean_rustup_toolchains::{
    dated_nightly_name,
    pinned_name_naming,
};
/// Imports the set the retired names are answered with.
use std::collections::HashSet;
/// What:
/// `fn retirement(trees: &[Tree], pinned: &Pins) -> Retirement` is the dated nightlies whose keyed folders exist and that no
/// checkout pins,
/// and the ones it would be if no pin file had gone unread.
/// A pin file the pass could not read may name any of them,
/// so none is retired and the trees pass says why.
/// Why:
/// Retiring a toolchain is removing its folder.
/// A folder may be spelled with the target triple
/// (`nightly-2026-11-16-x86_64-unknown-linux-gnu`) while the lock pins the short name
/// (`nightly-2026-11-16`),
/// and either may be spelled the other way round:
/// a folder spelled short was retired although a long pin named it
/// (Low 2 of the alpha.20 read and Low 2 of the alpha.21 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retirement(trees: Tree[], pinned: Pins): Retirement
/// ```
pub(crate) fn retirement(
    trees: &[Tree],
    pinned: &Pins,
) -> Retirement {
    // What: `would_be_names` is the nightlies this pass would retire if no pin file or ledger had gone unread, and `names` is what
    // it retires now.
    // Why: the trees pass counts the trees that state kept under a cause of their own, so a reader of the counts can tell a tree kept
    // because its workspace is there from one kept only because retirement is off
    // (Low 5 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const would = nightliesNothingPins(trees, pinned); return { names: pinned.unreadReason() === undefined ? would : new Set(), wouldBeNames: would };
    // ```
    let mut would_be_names: HashSet<String> = HashSet::new();
    for tree in trees {
        if let TreeKind::Keyed(name) = &tree.kind
            && let Some(short) = dated_nightly_name(name)
            && pinned_name_naming(&pinned.names, &short, name).is_none()
        {
            would_be_names.insert(name.clone());
        }
    }
    // What: no tree is retired under a toolchain while a pin file could not be read.
    // Why: such a file may pin the toolchain this tree's folder names, and a tree kept while its toolchain is uninstalled is worse
    // than a tree kept (High 1 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = pinned.unreadReason() === undefined ? wouldBeNames : new Set();
    // ```
    let names: HashSet<String> = if pinned.unread_reason().is_some() {
        HashSet::new()
    } else {
        would_be_names.clone()
    };
    return Retirement {
        names,
        would_be_names,
    };
}

/// What:
/// `pub(crate) struct Retirement` is the dated nightlies this pass retires,
/// and the ones it would retire if no pin file or ledger had gone unread.
/// Why:
/// A tree kept only because retirement is off is counted under a cause of its own,
/// which needs the nightlies the freeze held back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Retirement = { names: Set<string>; wouldBeNames: Set<string> };
/// ```
#[derive(Debug)]
pub(crate) struct Retirement {
    /// The dated nightlies no pin names,
    /// which is every one of them while a pin file or a ledger could not be read.
    pub(crate) names: HashSet<String>,
    /// The nightlies `names` would hold if nothing had gone unread.
    pub(crate) would_be_names: HashSet<String>,
}
