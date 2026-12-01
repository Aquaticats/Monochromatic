//! What:
//! What a run says and keeps when the host tuple `rustup toolchain uninstall` resolves a channel with could not be
//! read:
//! the one notice about the question,
//! and the entry that stays because nothing could decide about it.
//! Why:
//! Without that answer no rustup entry can be told from a toolchain another lock spells another way,
//! and comparing by channel text alone removed one a lock still names
//! (F2 of the second-pass read of `0.2.7-alpha.29`).
//! The notice is printed before any removal line,
//! because it explains why nothing was removed,
//! and the entry's own line names the question and the command that removes the toolchain by hand.
//! It stands in a file of its own because the plan's own file is at the crate's code-line limit (`rust/max-lines`,
//! 300),
//! and the two answers to one missing question read together.
//! A caller imports from `the_plan` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theNotice(whyNot: string | undefined): string[];
//! export function theEntryNoComparisonCanDecide(entry: Entry, whyNot: string | undefined): string | undefined;
//! ```

/// Imports the entry a keep is about.
use super::super::the_record::{
    Entry,
    Manager,
};
/// Imports `ScopeKind` from `super::super::super::scope`,
/// the scope whose word the notice's command carries.
use super::super::super::scope::ScopeKind;
/// Imports the two sentences,
/// which the plan's notices and its lines about what stays are made of.
use super::super::the_sentences::the_host_tuple_held_it_sentence;
/// Imports the one question whose answer decides whether an entry of this file keeps.
use super::the_host_tuple_it_compares_with::the_line_for_a_question_that_could_not_be_read;

/// What:
/// The one line about a question that could not be read,
/// as the plan's notices,
/// in the scope of the run that prints it,
/// or none when the question was answered or never asked.
/// Why:
/// The notices are printed before any removal line,
/// so the explanation of a keep arrives before the removals it held back;
/// the scope is the caller's because the line names a command a person pastes where it was printed
/// (M-2 of the second-pass read of `0.2.7-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theNotice(scope: 'repo' | 'global', whyNot?: string): string[] { return whyNot ? [theHostTupleCouldNotBeReadSentence(scope, whyNot)] : []; }
/// ```
pub(super) fn the_notice(
    scope: ScopeKind,
    why_not: Option<&str>,
) -> Vec<String> {
    let Some(why) = why_not else {
        return Vec::new();
    };
    return vec![the_line_for_a_question_that_could_not_be_read(scope, why)];
}

/// What:
/// The line for a rustup entry whose toolchain the host tuple would have decided about,
/// in a run that could not read that tuple,
/// or none for an entry of another manager and for a run that answered the question.
/// Why:
/// Keeping an install the tool cannot judge costs a leftover toolchain;
/// removing one a lock names costs what a checkout runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theEntryNoComparisonCanDecide(entry: Entry, whyNot?: string): string | undefined {
///   if (entry.manager !== 'rustup' || !whyNot) return undefined;
///   return theHostTupleHeldItSentence(entry, whyNot);
/// }
/// ```
pub(super) fn the_entry_no_comparison_can_decide(
    entry: &Entry,
    why_not: Option<&str>,
) -> Option<String> {
    if entry.manager != Manager::Rustup {
        return None;
    }
    let why: &str = why_not?;
    return Some(the_host_tuple_held_it_sentence(entry, why));
}
