//! What:
//! The versions of one tool this cleanup keeps only because it cannot tell which of two names is newer,
//! and the one line it says about each such tool.
//! Why:
//! A name the keep rule cannot place is kept instead of deleted,
//! because deleting it could delete the newer of two builds
//! (`doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md`, M2);
//! it therefore stays for ever without a word unless this line names it,
//! and no lock of a person's may ever want it.
//! The line changes no decision,
//! because everything it names is already kept,
//! and it says what a person can do the rule cannot:
//! delete the folder by hand once no lock of theirs wants it.
//! It sits in a file of its own because the rule it speaks for is one function of another file.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-names-kept-for-want-of-an-order.ts
//! type AVersionKeptForWantOfAnOrder = { tool: string; versions: Set<string> };
//! function theKeptNameLine(kept: AVersionKeptForWantOfAnOrder): string;
//! ```

/// Imports the sorted collection the names are held in.
/// Why:
/// The names are read from a `Set` and printed in name order,
/// which is the order a person reads a list of folders in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Set` is built in.
/// ```
use std::collections::BTreeSet;
/// Imports the borrowed path a name is shown as,
/// because a folder's name may hold a character nobody can see.
use std::path::Path;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// One tool's versions that stay only because this cleanup cannot tell which of them is newer.
/// Why:
/// The keep rule answers with the names and says nothing about them,
/// and this record is what carries them to the one line a run says:
/// the tool whose folders they are,
/// and the names themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AVersionKeptForWantOfAnOrder = { tool: string; versions: Set<string> };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AVersionKeptForWantOfAnOrder {
    /// The name the tool's directory carries under the toolchain root,
    /// which is the name a person sees in the store.
    pub(crate) tool: String,
    /// The version directory names the rule keeps for want of an order,
    /// in name order.
    pub(crate) versions: BTreeSet<String>,
}

/// What:
/// The one line this command says about the versions of one tool it keeps because it cannot tell which of them is
/// newer,
/// in the words a person reads before the deletion rather than after it.
/// Why:
/// It names the tool and the folders,
/// says why they stayed instead of the two newest,
/// and says that removing one is a person's to do once no lock of theirs wants it,
/// which is the only thing that removes such a version:
/// no install re-installs one unasked,
/// and the next pass keeps it for the same reason.
/// It reads as its sibling line about a copy kept for want of a completion marker does,
/// because a person meets both the same way:
/// a folder the command keeps and never mentions again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theKeptNameLine(kept: AVersionKeptForWantOfAnOrder): string {
///   const names = [...kept.versions].map(shownInASentence).join(', ');
///   return `mpm-shadow: kept ${names} of ${kept.tool}: this cleanup cannot tell which of them is the newer, so it kept them instead of the two newest; delete a directory by hand if no lock of yours wants it`;
/// }
/// ```
pub(crate) fn the_kept_name_line(kept: &AVersionKeptForWantOfAnOrder) -> String {
    // What: the version names as one list a person reads, each shown so a character nobody can see is written out.
    // Why: a name is a folder's own text, and a line that carried a line break or an escape from it would read as
    //  something else than the folder it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [...kept.versions].map((name) => shownInASentence(Path(name))).join(', ');
    // ```
    let mut shown_names: Vec<String> = Vec::new();
    for name in &kept.versions {
        shown_names.push(shown_in_a_sentence(Path::new(name)));
    }
    let names: String = shown_names.join(", ");
    return format!(
        "mpm-shadow: kept {names} of {}: this cleanup cannot tell which of them is the newer, so it kept them \
         instead of the two newest; delete a directory by hand if no lock of yours wants it",
        shown_in_a_sentence(Path::new(&kept.tool))
    );
}
