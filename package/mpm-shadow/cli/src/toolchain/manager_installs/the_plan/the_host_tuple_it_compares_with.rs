//! What:
//! The host tuple this run compares a recorded rustup channel with,
//! asked once,
//! and what a run says when it could not be read.
//! Why:
//! The tuple is what `rustup toolchain uninstall` resolves a channel with,
//! so without it no rustup entry can be told from a toolchain another lock spells another way;
//! a run that said nothing about that fallback made a person believe the comparison this release describes had happened
//! (the second-pass read of `0.2.7-alpha.28`,
//! L3).
//! It is not a comparison at all any more:
//! comparing by channel text alone removed a toolchain another lock names under another spelling,
//! so a run that could not read the tuple keeps every rustup entry it would have judged and says so
//! (F2 of the second-pass read of `0.2.7-alpha.29`).
//! It stands in a file of its own because the plan's own file is near the crate's code-line limit,
//! and the question and its answer are one concept a reader can follow here.
//! A caller imports from `the_plan` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theHostTupleItComparesWith(ctx: Context, anyEntryToAsk: boolean): TheHostTupleItComparesWith;
//! export function theLineForAQuestionThatCouldNotBeRead(why: string): string;
//! ```

/// Imports `Context` from `super::super::super::context`,
/// and what a run learned when it asked rustup for the host tuple.
use super::super::super::context::{
    Context,
    TheRustupHostTuple,
};
/// Imports `ScopeKind` from `super::super::super::scope`,
/// which chooses the scope word the one line about the question prints.
use super::super::super::scope::ScopeKind;
/// Imports the question itself,
/// which the run asks once and remembers.
use super::super::the_manager_answer::the_host_tuple;
/// Imports the sentence for a question that could not be read.
use super::super::the_sentences::the_host_tuple_could_not_be_read_sentence;

/// What:
/// What a run learned when it needed rustup's host tuple:
/// the tuple,
/// or the words of the question that could not be read.
/// Why:
/// The plan keeps every rustup entry whose toolchain such a question would have decided about,
/// and the line for each of those entries names why,
/// so the two answers travel together and neither is asked for twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHostTupleItComparesWith = { tuple?: string; whyNot?: string }
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct TheHostTupleItComparesWith {
    /// The tuple rustup printed,
    /// or nothing when the question was not asked or could not be read.
    pub tuple: Option<String>,
    /// What rustup answered,
    /// or the sentence naming what its answer lacked,
    /// when the question could not be read.
    pub why_not: Option<String>,
}

/// What:
/// The host tuple a run compares a recorded rustup channel with,
/// or nothing when this run judged no entry that needs it,
/// or when rustup's answer could not be read,
/// together with the words of that second case.
/// Why:
/// The caller asks only when it judges a rustup entry that is not a dated nightly,
/// so a run of a lock whose only rustup row is a dated nightly starts no `rustup show` at all,
/// and a run that could not read the tuple says so rather than deciding on a comparison the tool cannot make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHostTupleItComparesWith(ctx: Context, anyEntryToAsk: boolean): TheHostTupleItComparesWith {
///   if (!anyEntryToAsk) return {};
///   const answer = theHostTuple(ctx);
///   if (answer.kind === 'unreadable') return { whyNot: answer.why };
///   return { tuple: answer.tuple };
/// }
/// ```
pub(super) fn the_host_tuple_it_compares_with(
    ctx: &Context,
    any_entry_to_ask: bool,
) -> TheHostTupleItComparesWith {
    if !any_entry_to_ask {
        return TheHostTupleItComparesWith::default();
    }
    return match the_host_tuple(ctx) {
        TheRustupHostTuple::Answered {
            tuple,
        } => TheHostTupleItComparesWith {
            tuple: Some(tuple),
            why_not: None,
        },
        TheRustupHostTuple::Unreadable {
            why,
        } => TheHostTupleItComparesWith {
            tuple: None,
            why_not: Some(why),
        },
    };
}

/// What:
/// The one line a run prints when it needed the host tuple and could not read it,
/// in the scope of the run that prints it.
/// Why:
/// The question is asked once per run,
/// so its line is printed once,
/// and the plan puts it before any removal line,
/// because every rustup entry it would have judged stays;
/// the scope is the caller's because the command the line names is the repair a person pastes where the sentence was
/// printed (M-2 of the second-pass read of `0.2.7-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineForAQuestionThatCouldNotBeRead = (scope: 'repo' | 'global', why: string): string => theHostTupleCouldNotBeReadSentence(scope, why)
/// ```
pub(super) fn the_line_for_a_question_that_could_not_be_read(
    scope: ScopeKind,
    why: &str,
) -> String {
    return the_host_tuple_could_not_be_read_sentence(scope, why);
}

/// What:
/// Whether this run judges a rustup entry the host tuple decides anything about.
/// Why:
/// A dated nightly's record is forgotten and its toolchain left in place,
/// so the tuple decides nothing about it and asking for it would cost a `rustup show` for no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyEntryNeedsTheTuple(entries: { manager: Manager; package: string }[]): boolean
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
