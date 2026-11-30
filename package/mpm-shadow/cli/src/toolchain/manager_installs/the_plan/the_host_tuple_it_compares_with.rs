//! What:
//! The host tuple this run compares a recorded rustup channel with,
//! asked once,
//! and the one line a run prints when it could not be read.
//! Why:
//! The tuple is what `rustup toolchain uninstall` resolves a channel with,
//! so without it every rustup entry is compared by its channel text alone,
//! which is what every release before `0.2.7-alpha.28` did;
//! a run that said nothing about that fallback made a person believe the comparison this release describes had happened
//! (the second-pass read of `0.2.7-alpha.28`,
//! L3).
//! It stands in a file of its own because the plan's own file is near the crate's code-line limit,
//! and the question and its fallback are one concept a reader can follow here.
//! A caller imports from `the_plan` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theHostTupleItComparesWith(ctx: Context, anyEntryToAsk: boolean): { tuple?: string; line?: string };
//! ```

/// Imports `Context` from `super::super::super::context`,
/// and what a run learned when it asked rustup for the host tuple.
use super::super::super::context::{
    Context,
    TheRustupHostTuple,
};
/// Imports the question itself,
/// which the run asks once and remembers.
use super::super::the_manager_answer::the_host_tuple;
/// Imports the sentence for a question that could not be read.
use super::super::the_sentences::the_host_tuple_could_not_be_read_sentence;

/// What:
/// The host tuple a run compares a recorded rustup channel with,
/// or nothing when this run judged no entry that needs it,
/// or when rustup's answer could not be read,
/// together with the line a person reads in that second case.
/// Why:
/// The caller asks only when it judges a rustup entry that is not a dated nightly,
/// so a run of a lock whose only rustup row is a dated nightly starts no `rustup show` at all,
/// and a run that could not read the tuple still says so once rather than comparing silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHostTupleItComparesWith(ctx: Context, anyEntryToAsk: boolean): { tuple?: string; line?: string } {
///   if (!anyEntryToAsk) return {};
///   const answer = theHostTuple(ctx);
///   if (answer.kind === 'unreadable') return { line: theHostTupleCouldNotBeReadSentence(answer.why) };
///   return { tuple: answer.tuple };
/// }
/// ```
pub(super) fn the_host_tuple_it_compares_with(
    ctx: &Context,
    any_entry_to_ask: bool,
) -> (Option<String>, Option<String>) {
    if !any_entry_to_ask {
        return (None, None);
    }
    return match the_host_tuple(ctx) {
        TheRustupHostTuple::Answered {
            tuple,
        } => (Some(tuple), None),
        TheRustupHostTuple::Unreadable {
            why,
        } => (None, Some(the_host_tuple_could_not_be_read_sentence(&why))),
    };
}

/// What:
/// Whether this run judges a rustup entry the host tuple decides anything about.
/// Why:
/// A dated nightly's record is forgotten and its toolchain left in place,
/// so the tuple decides nothing about it and asking for it would cost a `rustup show` for no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyEntryNeedsTheTuple(managers: { manager: Manager; package: string }[]): boolean
/// ```
pub(super) fn any_entry_needs_the_tuple(
    entries: &[super::the_entries_it_judges::Judged],
) -> bool {
    for one in entries {
        if one.entry.manager != super::super::the_record::Manager::Rustup {
            continue;
        }
        if super::super::a_dated_nightly_belongs_to_lean::is_a_dated_nightly(&one.entry.package) {
            continue;
        }
        return true;
    }
    return false;
}
