//! What:
//! The sentences a retirement says when a question it asked went unanswered:
//! a removal whose manager could not be asked afterwards whether the install went,
//! an install whose manager could not be asked what it lists,
//! a lock that could not be read,
//! the rustup host tuple that could not be read,
//! and the lines that name each such lock and each toolchain it holds.
//! Why:
//! Nothing was proved unwanted in any of these cases,
//! so the install stays and the sentence has to say what the run could not learn and what a person can do;
//! the sentences about what the locks and the manager's listings decided stand in `the_sentences.rs`,
//! because a reader asks them apart from what a run could not find out.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type UnansweredRemoval = { command: string; what: string; name: string; id: string; program: string; why: string };
//! export function theUnansweredRemovalSentence(scope: 'repo' | 'global', facts: UnansweredRemoval): string;
//! export function theUnaskedSentence(entry: Entry, why: string): string;
//! export function theUnreadableLockSentence(entry: Entry, unreadable: UnreadableLock[]): string;
//! export function theUnreadableLocksSentences(unreadable: UnreadableLock[]): string[];
//! export function theHostTupleCouldNotBeReadSentence(scope: 'repo' | 'global', why: string): string;
//! export function theHostTupleHeldItSentence(entry: Entry, why: string): string;
//! ```

/// Imports `ScopeKind` from `super::super::super::scope`,
/// the scope whose plan and record the sentence names the repair for.
use super::super::super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::super::super::the_command_a_remedy_prints::the_command;
/// Imports the shape of a lock the run could not read.
use super::super::super::worktrees::UnreadableLock;
/// Imports the entry a sentence names.
use super::super::the_record::Entry;
/// Imports the command that takes an install away by hand.
use super::the_command_of;
/// Imports the thing a sentence names and the version it was installed at,
/// so every sentence that names both spells them the same way.
use super::the_name_and_version;

/// What:
/// The facts a removal prints when the manager could not be asked afterwards whether the install went:
/// the command that ran,
/// the kind of install and the name the manager knows it by,
/// the row it was installed for,
/// the manager's program,
/// and why the question could not be answered.
/// Why:
/// The sentence is one text with one remedy,
/// so it stands here beside the other sentences of a retirement rather than inside the removal that prints it,
/// and a control reads it without a manager to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnansweredRemoval = { command: string; what: string; name: string; id: string; program: string; why: string };
/// ```
pub struct UnansweredRemoval<'a> {
    /// The command the run tried.
    pub command: &'a str,
    /// What the manager calls this kind of install (`pnpm package` and the like).
    pub what: &'a str,
    /// The package,
    /// the channel,
    /// or the programs of a `bin`-installed entry.
    pub name: &'a str,
    /// The row the install was made for.
    pub id: &'a str,
    /// The manager's program.
    pub program: &'a str,
    /// Why the manager could not be asked.
    pub why: &'a str,
}

/// What:
/// The sentence for a removal whose manager could not be asked afterwards whether the install went,
/// with the command that lists what the scope holds in the scope of the run that could not ask.
/// Why:
/// The run cannot tell whether the install is gone,
/// so it says what it could not learn and how to see the answer for oneself;
/// a machine-wide run's sentence must name `mpm-shadow list -g`,
/// because `mpm-shadow list` outside a checkout exits 2 with no plan to read (issue 6402).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theUnansweredRemovalSentence(scope: 'repo' | 'global', facts: UnansweredRemoval): string
/// ```
pub fn the_unanswered_removal_sentence(
    scope: ScopeKind,
    facts: UnansweredRemoval<'_>,
) -> String {
    return format!(
        "`{}` ran for the {} {} (installed for the row {}), but {} could not be asked afterwards \
         whether it went ({}); run `{}` once {} answers",
        facts.command,
        facts.what,
        facts.name,
        facts.id,
        facts.program,
        facts.why,
        the_command(scope, "list", ""),
        facts.program
    );
}

/// What:
/// The sentence for a recorded install that stays because the manager could not be asked.
/// Why:
/// A question that did not answer proves nothing,
/// so nothing is removed and the person is told what to run once the manager answers again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnaskedSentence(entry: Entry, why: string): string
/// ```
pub fn the_unasked_sentence(
    entry: &Entry,
    why: &str,
) -> String {
    return format!(
        "left the {} {} alone: {} could not be asked what it lists ({why}); {} removes it once it answers",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.manager.program(),
        the_command_of(entry)
    );
}

/// What:
/// The line for a recorded install a known lock could not be read about,
/// which therefore stays.
/// Why:
/// Nothing proved the install unwanted:
/// the lock may ask for it and nobody could see,
/// so the entry stays and the sentence names the file,
/// what is wrong with it and the remedy that works for it
/// (the second-pass read of `0.2.7-alpha.25`,
/// F1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnreadableLockSentence(entry: Entry, unreadable: UnreadableLock[]): string
/// ```
pub fn the_unreadable_lock_sentence(
    entry: &Entry,
    unreadable: &[UnreadableLock],
) -> String {
    let first: &UnreadableLock = match unreadable.first() {
        Some(lock) => lock,
        // A caller passes this function only when at least one lock could not be read, so an empty list is a defect
        // in the caller and not a state a person reads about.
        None => unreachable!(),
    };
    // What: how many locks there are, so a person learns that one repair is not the whole job.
    // Why: naming one lock and calling the others "N more" left the other files and their own remedies unnamed, and a
    //  person repairs one lock per night (the second-pass read of `0.2.7-alpha.26`, L2); with several, this line
    //  gives the count and each lock is named in a line of its own by `the_unreadable_locks_sentences`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const several = unreadable.length > 1;
    // if (several) return `left the ... alone: ${n} known locks could not be read, so nothing they might still ask for is removed; each is named below`;
    // ```
    let several: bool = unreadable.len() > 1;
    if several {
        return format!(
            "left the {} {} alone: {} known locks could not be read, so nothing they might still ask for is \
             removed; each is named below",
            entry.manager.what(),
            the_name_and_version(entry),
            unreadable.len()
        );
    }
    return format!(
        "left the {} {} alone: the lock {} {}, so nothing it might still ask for is removed; {}",
        entry.manager.what(),
        the_name_and_version(entry),
        crate::a_path_in_a_printed_line::shown_in_a_sentence(&first.file),
        first.state,
        first.remedy
    );
}

/// What:
/// The line a run prints when it needed rustup's host tuple and could not read it,
/// naming what rustup answered and what this run kept because of it.
/// Why:
/// Without the tuple no rustup entry can be told from a toolchain another lock spells another way,
/// and comparing by channel text alone removed one that another lock names;
/// a run that said nothing about keeping them made a person read the release's description of the matching as what
/// happened (the second-pass read of `0.2.7-alpha.28`,
/// L3).
/// It is one line per run and not one per entry,
/// because the question is asked once,
/// and it is printed before any removal line,
/// because every rustup entry the question would have decided about stays
/// (F2 of the second-pass read of `0.2.7-alpha.29`).
/// The command it names is the scope's own,
/// because `mpm-shadow install` pasted outside a checkout exits 2 instead of removing anything
/// (M-2 of the second-pass read of `0.2.7-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHostTupleCouldNotBeReadSentence(scope: 'repo' | 'global', why: string): string {
///   return `kept every rustup toolchain this run would have removed, ... and ${theCommand(scope, 'install', '')} removes them once `rustup show` answers`;
/// }
/// ```
pub fn the_host_tuple_could_not_be_read_sentence(
    scope: ScopeKind,
    why: &str,
) -> String {
    return format!(
        "kept every rustup toolchain this run would have removed, because the host tuple `rustup toolchain \
         uninstall` resolves a channel with could not be read: {why}; a toolchain another lock names under another \
         spelling is not removed on a comparison by channel text alone, and `{}` removes them once \
         `rustup show` answers",
        the_command(scope, "install", "")
    );
}

/// What:
/// The line for one recorded rustup toolchain that stays because the host tuple could not be read.
/// Why:
/// The one line per run says the question went unanswered,
/// and this line names the toolchain that answer keeps,
/// says what it would have been judged by,
/// and gives the command that removes it by hand for a person who knows it is unwanted
/// (F2 of the second-pass read of `0.2.7-alpha.29`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHostTupleHeldItSentence(entry: Entry, why: string): string {
///   return `left the rustup toolchain ${name} alone: the host tuple that decides which toolchain the channel ${entry.package} names could not be read (${why}), so this run cannot tell it from the toolchain another lock names under another spelling; ${theCommandOf(entry)} removes it if no lock wants it`;
/// }
/// ```
pub fn the_host_tuple_held_it_sentence(
    entry: &Entry,
    why: &str,
) -> String {
    return format!(
        "left the rustup toolchain {} alone: the host tuple that decides which toolchain the channel {} names could \
         not be read ({why}), so this run cannot tell it from the toolchain another lock names under another \
         spelling; {} removes it if no lock wants it",
        the_name_and_version(entry),
        entry.package,
        the_command_of(entry)
    );
}

/// What:
/// One line per known lock the run could not read,
/// naming the file,
/// what is wrong with it and the remedy that works for it.
/// Why:
/// A run that meets several of them would otherwise say how many there are and never say which:
/// the entry lines carry the count,
/// and these carry the files and their repairs,
/// one lock to a line so a person can work through them
/// (the second-pass read of `0.2.7-alpha.26`,
/// L2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnreadableLocksSentences(unreadable: UnreadableLock[]): string[]
/// ```
pub fn the_unreadable_locks_sentences(unreadable: &[UnreadableLock]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for lock in unreadable {
        lines.push(format!(
            "a known lock could not be read: the lock {} {}; {}",
            crate::a_path_in_a_printed_line::shown_in_a_sentence(&lock.file),
            lock.state,
            lock.remedy
        ));
    }
    return lines;
}
