//! What:
//! The sentences a retirement says about one recorded install:
//! what left,
//! what stayed and why,
//! what was only forgotten,
//! and the command that takes any of them away by hand.
//! Why:
//! `install`,
//! `list`,
//! `prune --managers` and a failed removal all speak of the same install,
//! so one set of sentences keeps them saying the same thing,
//! and they stand apart from the plan they describe because the plan and the sentences are read for different reasons.
//! A caller imports from `manager_installs` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function theRemovalSentence(entry: Entry, removed: boolean): string;
//! export function theCommandOf(entry: Entry): string;
//! ```

/// Imports the entry and the managers a sentence names.
use super::the_record::{
    Entry,
    Manager,
};
/// Imports `ScopeKind` from `super::super::scope`,
/// the scope whose plan and record the sentence names the repair for.
use super::super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the row type a sentence about a replacement names.
use super::super::model::LockedTool;
/// Imports what a row's compared text is.
use super::super::observe::compared_with_lock;
/// Imports the predicate that leaves a dated nightly to `cargo-shadow lean`.
use super::a_dated_nightly_belongs_to_lean::is_a_dated_nightly;

/// Imports the path type the naming lock is printed from.
use std::path::Path;
/// Imports the shape of a lock the run could not read.
use super::super::worktrees::UnreadableLock;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The line a removal prints:
/// what left,
/// the row it was installed for,
/// and why the run took it.
/// Why:
/// A person has to be able to tell a package this tool installed from one they installed themselves,
/// and the sentence names the row that asked for it and the fact that the lock asked for nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRemovalSentence(entry: Entry, removed: boolean): string
/// ```
pub fn the_removal_sentence(
    entry: &Entry,
    removed: bool,
) -> String {
    let verb: &str = if removed { "removed" } else { "would remove" };
    return format!(
        "{verb} the {} {} (it was installed for the row {}, which no row of the lock declares any more)",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.id
    );
}

/// What:
/// The thing a sentence names and the version it was installed at,
/// with the version left out when the thing's own name is that version.
/// Why:
/// A rustup entry's package is the channel the toolchain is called,
/// so a sentence that printed both would say `toolchain nightly-2026-11-27 nightly-2026-11-27`,
/// which reads as a fault in the tool;
/// every sentence that names both goes through this spelling so they cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNameAndVersion(entry: Entry): string {
///   const name = nameOf(entry);
///   return name === entry.version ? name : `${name} ${entry.version}`;
/// }
/// ```
pub(super) fn the_name_and_version(entry: &Entry) -> String {
    let name: String = the_name_of_entry(entry);
    if name == entry.version {
        return name;
    }
    return format!("{name} {}", entry.version);
}

/// What:
/// The thing a sentence names:
/// the package,
/// the channel,
/// or the programs of a `bin`-installed entry.
/// Why:
/// One sentence builder serves all four managers,
/// and the `bin` CLI installs several programs for one row,
/// so there is no single package name to print for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNameOf(entry: Entry): string
/// ```
pub(super) fn the_name_of_entry(entry: &Entry) -> String {
    if entry.manager == Manager::Bin {
        return entry.programs.join(", ");
    }
    return entry.package.clone();
}

/// What:
/// The line a removal prints for an install the row has replaced:
/// what left,
/// the row it was installed for,
/// and what that row asks for now.
/// Why:
/// The row is still declared,
/// so the sentence the row-left case prints would be false;
/// what a person needs to know is which install took this one's place,
/// and that the run made it before it removed this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theReplacedRemovalSentence(entry: Entry, now: string, removed: boolean): string
/// ```
pub fn the_replaced_removal_sentence(
    entry: &Entry,
    now: &str,
    removed: bool,
) -> String {
    let verb: &str = if removed { "removed" } else { "would remove" };
    return format!(
        "{verb} the {} {} (it was installed for the row {}, which now asks for {now}; this run installed that \
         one first)",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.id
    );
}

/// What:
/// The line for a recorded install whose row now names another version,
/// in a run that installs nothing.
/// Why:
/// `prune --managers` cannot know that the new version is on the machine,
/// so it leaves the record naming the version the manager holds,
/// and the sentence says which version the row asks for now and that `install` renews it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordWaitsForInstallSentence(entry: Entry, after: Entry): string
/// ```
pub(super) fn the_record_waits_for_install_sentence(
    entry: &Entry,
    after: &Entry,
) -> String {
    return format!(
        "left the {} {} alone: the lock still declares the row {}, which now names {}, and only an `install` that \
         makes that install renews this record",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.id,
        after.version
    );
}

/// What:
/// The line for an install a row still declares but has replaced,
/// which this run may not remove.
/// Why:
/// The old install stays until the row's new one is there,
/// so the sentence says what the row asks for now and which command makes that install,
/// because `prune --managers` installs nothing and a person has to run `install`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReplacementNeedsInstallSentence(entry: Entry, tool: LockedTool): string
/// ```
pub(super) fn the_replacement_needs_install_sentence(
    entry: &Entry,
    tool: &LockedTool,
) -> String {
    return format!(
        "left the {} {} alone: the lock still declares the row {}, which now asks for {}, and only an `install` \
         that makes that install removes this one",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.id,
        the_install_the_row_asks_for(tool)
    );
}

/// What:
/// The line for an install another known lock's row still declares,
/// though that row asks for an install other than this one.
/// Why:
/// The row exists and its own lock is the one that knows whether its new install succeeded,
/// so this scope leaves the old install to that run rather than removing what the row may still need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLockDeclaresTheRowSentence(entry: Entry): string
/// ```
pub(super) fn the_lock_declares_the_row_sentence(entry: &Entry) -> String {
    return format!(
        "left the {} {} alone: a known lock still declares the row {}, which now asks for another install, \
         so the run of that lock is the one that replaces this",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.id
    );
}

/// What:
/// What a row asks for now,
/// in the words the sentences about it use.
/// Why:
/// A replaced entry's sentence names the install that took its place,
/// and each route's identity is a different thing:
/// a package,
/// a channel,
/// or the programs a row declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theInstallTheRowAsksFor(tool: LockedTool): string
/// ```
pub(super) fn the_install_the_row_asks_for(tool: &LockedTool) -> String {
    let compared: &str = compared_with_lock(tool);
    return match Manager::of_route(tool.declaration.route) {
        Some(Manager::Pnpm) | Some(Manager::Uv) => {
            format!("the {} package {compared}", tool.declaration.route.as_str())
        }
        Some(Manager::Rustup) => format!("the rustup toolchain {compared}"),
        Some(Manager::Bin) => {
            format!("the bin programs {}", tool.declaration.bins.join(", "))
        }
        None => format!("{} {compared}", tool.declaration.route.as_str()),
    };
}

/// What:
/// The command a person can run to take the install away by hand.
/// Why:
/// An install this tool leaves is a program on `PATH`,
/// so the sentence that leaves it has to say how to remove it;
/// the same words appear in a `list`,
/// in a dry run and in a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theCommandOf(entry: Entry): string
/// ```
pub fn the_command_of(entry: &Entry) -> String {
    return match entry.manager {
        Manager::Pnpm => format!("`pnpm remove --global {}`", entry.package),
        Manager::Uv => format!("`uv tool uninstall {}`", entry.package),
        Manager::Rustup => format!("`rustup toolchain uninstall {}`", entry.package),
        Manager::Bin => format!("`bin remove {}`", entry.programs.join(" ")),
    };
}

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
/// The sentence for a recorded install the manager lists at another version than the record's.
/// Why:
/// Something other than this tool reinstalled or upgraded it,
/// so it is that install which is there now and this tool does not take it away;
/// the sentence says what it found and how to remove it if the person wants to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChangedSentence(entry: Entry, listed: string): string
/// ```
pub(super) fn the_changed_sentence(
    entry: &Entry,
    listed: &str,
) -> String {
    return format!(
        "left the {} {} at {listed}: this tool installed {} for the row {} and {} now lists {listed}, so another run of this tool in another checkout, or another program, made that install since; {} removes it",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version,
        entry.id,
        entry.manager.program(),
        the_command_of(entry)
    );
}

/// What:
/// The sentence for a recorded install the manager no longer lists,
/// which the run only forgets.
/// Why:
/// Someone already removed it with the manager,
/// so the record is what is stale and nothing else has to happen;
/// saying so is what makes the record's own state readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theForgottenSentence(entry: Entry): string
/// ```
pub(super) fn the_forgotten_sentence(entry: &Entry) -> String {
    return format!(
        "forgot the record of the {} {} (it was installed for the row {}): {} no longer lists it",
        entry.manager.what(),
        the_name_and_version(entry),
        entry.id,
        entry.manager.program()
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
pub(super) fn the_unasked_sentence(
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
/// The sentence for a recorded install another scope's lock still names.
/// Why:
/// The install is one for the whole account,
/// and a row of another checkout's plan still asks for it,
/// so removing it would take what that checkout runs;
/// the sentence names both the lock that still asks for it and the row it was installed for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLockNamesItSentence(entry: Entry, lock: string): string
/// ```
pub(super) fn the_lock_names_it_sentence(
    entry: &Entry,
    lock: &Path,
) -> String {
    return format!(
        "left the {} {} alone: the lock {} still names it (it was installed for the row {})",
        entry.manager.what(),
        the_name_and_version(entry),
        shown_in_a_sentence(lock),
        entry.id
    );
}

/// What:
/// The sentence for a recorded install whose row is still in the lock but names another version or channel.
/// Why:
/// A row that moved its version has not left,
/// so nothing is removed and the record is brought to the version the row asks for now,
/// which is what a later run judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRowMovedSentence(before: Entry, after: Entry): string
/// ```
pub(super) fn the_row_moved_sentence(
    before: &Entry,
    after: &Entry,
) -> String {
    // What: what becomes of the install the entry named before the move,
    //  which for the managers that upgrade one package in place is nothing at all.
    // Why: a rustup channel is a toolchain of its own, so the channel a row moved away from stays on the machine,
    //  and the sentence has to say so rather than let a person believe the move removed it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dated = isADatedNightly(before.package);
    // const earlier = before.manager === 'rustup' ? (dated ? LEFT_TO_LEAN : BY_HAND(before.package)) : '';
    // ```
    let earlier: String = match before.manager {
        Manager::Rustup if is_a_dated_nightly(&before.package) => {
            ", and the earlier toolchain is left to `cargo-shadow lean`".to_string()
        }
        Manager::Rustup => format!(
            ", and the earlier toolchain stays until `rustup toolchain uninstall {}` runs by hand",
            before.package
        ),
        Manager::Pnpm | Manager::Uv | Manager::Bin => String::new(),
    };
    return format!(
        "left the {} {} {} alone: the lock still declares the row {}, which now names {}, so the record follows it{}",
        before.manager.what(),
        the_name_of_entry(before),
        before.version,
        before.id,
        after.version,
        earlier
    );
}

/// What:
/// The sentence for a dated nightly toolchain this crate leaves to `cargo-shadow lean`.
/// Why:
/// The retirement of a dated nightly has one owner,
/// whose test is stricter than a lock and than this record,
/// so this crate forgets its entry rather than uninstall the toolchain another command must decide about.
/// The sentence says that lean has to be run,
/// because nothing on this machine starts it on a schedule:
/// a person who reads "retired by lean" and waits for a night would keep every night's toolchain
/// (the second-pass read of `0.2.7-alpha.25`,
/// F6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLeanRetiresItSentence(entry: Entry): string
/// ```
pub(super) fn the_lean_retires_it_sentence(entry: &Entry) -> String {
    return format!(
        "forgot the record of the {} {} (it was installed for the row {}): a dated nightly toolchain is retired by \
         `cargo-shadow lean` once no checkout pins it, when that command runs, and nothing starts it for you, \
         so this tool leaves it alone",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.id
    );
}

/// What:
/// The sentence for a recorded install that stays because this run's install of its row failed,
/// whether the row still asks for the same install or now asks for another one.
/// Why:
/// A row whose install failed still needs the install it has,
/// and a person reading the report has to see that the failure is why nothing was removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeldSentence(entry: Entry, why: string): string
/// ```
pub(super) fn the_held_sentence(
    entry: &Entry,
    why: &str,
) -> String {
    return format!(
        "left the {} {} {} alone: {why}",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version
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
pub(super) fn the_unreadable_lock_sentence(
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
        shown_in_a_sentence(&first.file),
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
pub(super) fn the_host_tuple_could_not_be_read_sentence(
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
pub(super) fn the_host_tuple_held_it_sentence(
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
pub(super) fn the_unreadable_locks_sentences(unreadable: &[UnreadableLock]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for lock in unreadable {
        lines.push(format!(
            "a known lock could not be read: the lock {} {}; {}",
            shown_in_a_sentence(&lock.file),
            lock.state,
            lock.remedy
        ));
    }
    return lines;
}

/// What:
/// The line for a recorded install whose row now names a version this run did not install.
/// Why:
/// The version on the machine was put there by a person or by another checkout,
/// so the record keeps naming what this tool installed,
/// and the sentence says so rather than let a person believe the record followed the row
/// (the second-pass read of `0.2.7-alpha.25`,
/// F2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theInstallIsNotThisToolsSentence(entry: Entry, after: Entry): string
/// ```
pub(super) fn the_install_is_not_this_tools_sentence(
    entry: &Entry,
    after: &Entry,
) -> String {
    return format!(
        "left the {} {} alone: the lock still declares the row {}, which now names {}, and that install was already \
         there, so this tool installed nothing for it and the record keeps naming {}; a manager listing the other \
         version is not this tool's to remove",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.id,
        after.version,
        entry.version
    );
}
