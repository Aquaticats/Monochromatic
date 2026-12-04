//! What:
//!  Whose destination a creating command's copy may write into:
//!  the answer,
//!  how it is read from the reservation,
//!  and the line that says
//!  so when the destination is not this command's.
//! Why:
//!   The copy writes the source's ignored state into a worktree,
//! and only the command that made the destination
//!  may do it:
//! another command's registration stands at the same path whenever two adds name
//!  one destination,
//! and Git's own status does not say whose it is.
//! The reservation decides it before any
//!  Git runs,
//! and its identity says whether that directory is still the one at the path.
//! A worktree that receives no
//!  copy must say so,
//! and the person needs the two facts that decide what to do:
//! which command made
//!  the destination,
//! and the commands that show or remove a worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ownership = ownershipOf(reserved); stderr.write(notThisCommandsDestinationNotice({ destination, ownership }));
//! ```

use crate::json_record::quote;
use crate::worktree_copy_error::WorktreeCopyError;
use crate::worktree_copy_selection::shown_repository_path;
use crate::worktree_copy_stage_left_out::StagedLeftOut;
use crate::worktree_subvolume::Reservation;
use std::path::Path;

/// What:
///  Whose destination a creating command is looking at,
/// when it is about to copy.
/// Why:
///   The copy writes into the registration a worktree's own ignored state,
/// and only the command that made the destination may do it:
/// another
///  command's registration stands at the same path whenever two adds name one destination,
/// and Git's own
///  status does not say whose it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DestinationOwnership = 'mine' | 'anothers' | 'made again' | 'git failed';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DestinationOwnership {
    /// The destination is the empty directory this command made before real Git,
    /// still the object it made.
    Mine,
    /// The destination this command made is gone and something else stands at its path.
    MadeAgain,
    /// This command's own Git did not succeed,
    /// so the registration it found is not the one its Git made.
    GitFailed,
}

/// What:
///  Whose destination this command is looking at.
/// Why:
///   The reservation is read first because it is the only fact that was decided before any Git ran;
/// a destination that
///  was never reserved (no copy was planned) is not this command's either,
/// and the caller has already decided not to
///  copy for the commands that come this far without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownershipOf(reserved: Reservation, destination: string): DestinationOwnership;
/// ```
pub(crate) fn ownership_of(
    reserved: &Reservation,
    git_succeeded: bool,
    destination: &Path,
) -> DestinationOwnership {
    // Only a Git that returned success registered the worktree this command asked for: a refusal means another command's
    // registration stands at the path, and a failure after registering means the checkout may be half done, so neither is
    // one this command fills.
    if !git_succeeded {
        return DestinationOwnership::GitFailed;
    }
    return match reserved {
        // A destination this command reserved is still its own while the object at the path is the one it made; a
        // destination it did not reserve is this command's only because its own Git filled it, which the success above
        // establishes.
        Reservation::Mine(made) => match made.identity {
            Some(identity)
                if crate::worktree_add_binding::path_identity(made.path.as_path())
                    == Some(identity) =>
            {
                DestinationOwnership::Mine
            }
            _ => DestinationOwnership::MadeAgain,
        },
        // A destination this command did not make is its own only because its own Git filled it, which the success above
        // establishes: the object that stood at the path before the reservation must still be the one the binding names.
        // A different object is another command's replacement, which this command's ignored state is not written into.
        Reservation::Anothers(identity) => match identity {
            Some(seen)
                if crate::worktree_add_binding::path_identity(destination) != Some(*seen) =>
            {
                DestinationOwnership::MadeAgain
            }
            _ => DestinationOwnership::Mine,
        },
        Reservation::NotAttempted => DestinationOwnership::Mine,
    };
}

/// What:
///  The line for a destination this command will not copy into,
/// where `record_stays` says whether this command keeps a record of it.
/// Why:
///   A worktree that receives no ignored-state copy must say so,
/// and the person needs the two facts that decide what to do:
/// which
///  command made the destination (another `git worktree add`,
/// or their own directory),
/// and the commands that
///  show or remove a worktree.
/// A refused add whose destination carries another command's proof settles its own record,
/// so
///  promising that a later command reports one would send the person looking for a record nothing keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: ${quote(destination)} received no ignored-state copy: ...`
/// ```
pub(crate) fn not_this_commands_destination_notice(
    destination: &Path,
    ownership: DestinationOwnership,
    record_stays: bool,
) -> String {
    let shown: String = quote(destination.to_string_lossy().as_ref());
    let why: &str = match ownership {
        DestinationOwnership::MadeAgain => {
            "the worktree this command registered is no longer at that path, so the ignored state was not copied into it and the record of this add stays; `git worktree list` shows where it is now"
        }
        DestinationOwnership::GitFailed if record_stays => {
            "this command's own `git worktree add` did not succeed, so the ignored state was not copied into the worktree it may have registered; the record of this add stays and a later command reports it"
        }
        DestinationOwnership::GitFailed => {
            "this command's own `git worktree add` did not succeed, and the worktree at that path was made by another command, so nothing was copied into it and this command keeps no record of it"
        }
        DestinationOwnership::Mine => "it is not this command's to fill",
    };
    return format!(
        "monochromatic-git-policy-cli: {shown} received no ignored-state copy: {why}. A directory that was there before this command may be removed and the same line run again to have the copy made. `git worktree list` shows the worktrees of this repository.\n"
    );
}

/// What:
///  The line for a destination this command made and real Git refused,
/// which now holds something another program put there.
/// Why:
///   The add made no worktree,
/// so the folder at the path is not one the person asked for,
/// and it is not
///  this command's to remove while it holds anything;
/// they are told the path and that what it holds stays,
/// because a
///  folder they think is their new worktree is one a Git command there acts past.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: ${quote(destination)} holds something now, so ...`
/// ```
pub(crate) fn refused_destination_written_into_notice(destination: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: the folder this command made at {} holds something now, so it was left in place and nothing in it was removed. This add made no worktree there; if that folder is not a worktree another command registered (`git worktree list` shows those), look at what it holds and remove it yourself if it should not stay.\n",
        quote(destination.to_string_lossy().as_ref())
    );
}

/// What:
///  Whether the destination is absent,
/// or an empty directory holding nothing Git made,
/// in the cases where this command can
///  tell.
/// Why:
///   A `git worktree add` that Git refused for a reason of its own leaves the empty directory this command reserved;
/// there is
///  then no worktree to explain a missing copy for and nothing to report.
/// Only an absent directory is
///  evidence that nothing is there:
/// any other refusal,
/// a destination this command may not read included,
/// means it cannot say what
///  the directory holds,
/// so the answer is that there may be a worktree,
/// and its unfinished record stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nothingButAReservation(destination: string): boolean; // absent, or an empty directory it may read
/// ```
pub(crate) fn nothing_but_a_reservation(destination: &Path) -> bool {
    // `match` on the listing: only absence and an empty directory mean Git made nothing here.
    return match std::fs::read_dir(destination) {
        Ok(mut entries) => entries.next().is_none(),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
}

/// What:
///  The refusal of a copy whose destination is no longer the registration it was made for.
/// Why:
///   Nothing in a worktree is overwritten or removed,
/// so the copy stops before the first entry,
/// and the person gets both registrations and the commands that show one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new WorktreeCopyError(`monochromatic-git-policy-cli: the ignored state for ${destination} was not copied: ${reason}. ...`)
/// ```
pub(crate) fn registration_changed(
    destination: &Path,
    reason: &str,
) -> WorktreeCopyError {
    let shown: String = quote(destination.to_string_lossy().as_ref());
    let message: String = format!(
        "monochromatic-git-policy-cli: the ignored state for {shown} was not copied: {reason}. Nothing in that worktree was changed; `git worktree list` shows what is registered there now, and a `git worktree add` into the same path copies the ignored state afresh."
    );
    return crate::worktree_copy_error::failure_with_cause(message.as_str(), None);
}

/// How many unreadable paths the notice names before it says how many more there are.
///  Exempt from a citation under `LQM` (class:
/// display cap):
/// it limits how much text a message,
/// log field or record
///  names,
/// and no command result or duration depends on it.
/// Classed once in `doc/planning/cli-git-shipped-limits-
///  audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
/// open to the owner's veto.
const NOTICE_PATHS: usize = 3;

/// What:
///  The one notice line for ignored entries the user could not read and the copy therefore left out.
/// Why:
///   The new worktree lacks them,
/// so the person sees how many and which first ones,
/// without a flood for a large set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: left out ${count} unreadable ignored entries from ${source}: ${first.join(', ')}${more}.\n`
/// ```
pub(crate) fn unreadable_notice(
    source_root: &Path,
    unreadable: &[Vec<u8>],
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in unreadable.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = unreadable.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let noun: &str = if unreadable.len() == 1 {
        "entry"
    } else {
        "entries"
    };
    return format!(
        "monochromatic-git-policy-cli: left out {} unreadable ignored {noun} from {}: {}{more}.\n",
        unreadable.len(),
        quote(source_root.to_string_lossy().as_ref()),
        named.join(", ")
    );
}

/// What:
///  The one notice line for ignored entries that kept changing under the copy and were left where they are.
/// Why:
///   The new worktree does not hold them,
/// and their only copy is the source's own file,
/// which is
///  untouched;
/// the person sees how many and which first ones,
/// and knows why they are missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: left out ${count} ignored ${noun} that kept changing while they were copied, from ${source}: ${first.join(', ')}${more}. They stay in the source worktree, unchanged.\n`
/// ```
pub(crate) fn unsettled_notice(
    source_root: &Path,
    unsettled: &[Vec<u8>],
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in unsettled.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = unsettled.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let noun: &str = if unsettled.len() == 1 {
        "entry"
    } else {
        "entries"
    };
    return format!(
        "monochromatic-git-policy-cli: left {} ignored {noun} out of the new worktree because they kept changing while they were copied, from {}: {}{more}; they stay in that worktree, unchanged.\n",
        unsettled.len(),
        quote(source_root.to_string_lossy().as_ref()),
        named.join(", ")
    );
}

/// What:
///  The one notice line for ignored entries the copy left out because they stand on another file system than the
///  source checkout's own,
///  such as the mount point of another dataset inside it.
/// Why:
///   The new worktree does not hold them,
/// and the copy never read them,
/// so the person sees how many and which first ones,
/// knows why the worktree has no mount point of its own,
///  and knows how to reach what was left if the worktree needs it;
/// a disc image or another data set's files cost every worktree a copy no worktree builds anything from.
///  The noun and its verb are written together,
///  because one entry is "an entry that stands".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: left out ${count} ignored ${noun} that ${verb} on another file system than ${source} does: ${first.join(', ')}${more}. The new worktree stays on the checkout's own file system, and ${they} ${stay} where ${theyAre}.\n`
/// ```
pub(crate) fn another_file_system_notice(
    source_root: &Path,
    other_file_system: &[Vec<u8>],
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in other_file_system.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = other_file_system.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let one: bool = other_file_system.len() == 1;
    let noun: &str = if one { "entry" } else { "entries" };
    // What: the verb, the pronoun and where the entry stays, so the one line reads for one entry as it does for many.
    // Why:  `left out 1 ignored entry that stand` was the line's defect (`doc/release-pass-findings-2026-11-27.md`), and the
    //       sentence after the colon inflects the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = one ? 'stands' : 'stand'; const they = one ? 'that entry' : 'those entries';
    // ```
    let verb: &str = if one { "stands" } else { "stand" };
    let they: &str = if one { "that entry" } else { "those entries" };
    let stays: &str = if one {
        "stays where it is"
    } else {
        "stay where they are"
    };
    // What: the pronoun of the clause about the bytes behind the entries, which names them a second time.
    // Why:  one entry's bytes are "it" and two entries' are "them", so the clause follows the count the line opens with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const them = one ? 'it' : 'them';
    // ```
    let them: &str = if one { "it" } else { "them" };
    return format!(
        "monochromatic-git-policy-cli: left out {} ignored {noun} that {verb} on another file system than {} does: {}{more}. The new worktree stays on the checkout's own file system, so the bytes behind {them} are not read; {they} {stays}, and copying one by hand from {} is how the new worktree gets it.\n",
        other_file_system.len(),
        quote(source_root.to_string_lossy().as_ref()),
        named.join(", "),
        quote(source_root.to_string_lossy().as_ref())
    );
}

/// What:
///  The one notice line for ignored entries the walk left out because this machine's mount table could not be read,
///  so it could not tell whether they stand on another file system.
/// Why:
///   A person told "another file system" about an entry the wrapper never proved to be one
///  has been told something untrue,
/// so this line says what failed instead,
///  and it still names what was left and how to reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: left out ${count} ignored ${one ? 'entry' : 'entries'} from ${source} because this machine's mount table could not be read, so the copy could not tell whether ${one ? 'it stands' : 'they stand'} on another file system than the checkout's: ${first.join(', ')}${more}. ${one ? 'It stays where it is' : 'They stay where they are'}, and copying one by hand from ${source} is how the new worktree gets it.\n`
/// ```
pub(crate) fn mount_table_unreadable_notice(
    source_root: &Path,
    mount_table_unreadable: &[Vec<u8>],
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in mount_table_unreadable.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = mount_table_unreadable.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let one: bool = mount_table_unreadable.len() == 1;
    let noun: &str = if one { "entry" } else { "entries" };
    // What: the verb, the pronoun and where the entry stays, as the line about another file system inflects them.
    // Why:  the two lines are read in the same breath, so `left out 1 ignored entry ... whether they stand` would read as a fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = one ? 'it stands' : 'they stand'; const stays = one ? 'it stays where it is' : 'they stay where they are';
    // ```
    let subject: &str = if one { "it stands" } else { "they stand" };
    let stays: &str = if one {
        "It stays where it is"
    } else {
        "They stay where they are"
    };
    return format!(
        "monochromatic-git-policy-cli: left out {} ignored {noun} from {} because this machine's mount table could not be read, so the copy could not tell whether {subject} on another file system than the checkout's: {}{more}. {stays}, and copying one by hand from {} is how the new worktree gets it.\n",
        mount_table_unreadable.len(),
        quote(source_root.to_string_lossy().as_ref()),
        named.join(", "),
        quote(source_root.to_string_lossy().as_ref())
    );
}

/// The line a successful `git worktree add` prints when its command line has a form whose destination is not read.
pub const UNKNOWN_DESTINATION_NOTICE: &str = "monochromatic-git-policy-cli: this `git worktree add` names its worktree in a form monochromatic-git-policy-cli does not read, so the worktree received no ignored-state copy. Name the path as a plain operand (`git worktree add [-b <branch>] <path> [<commit-ish>]`, with `-C <directory>` or `-c <name>=<value>` before `worktree`) to have it copied.\n";

/// What:
///  The one notice line for ignored entries no worktree can hold:
/// sockets,
/// named pipes and device nodes.
/// Why:
///   The new worktree lacks them,
/// so the person sees how many and which first ones;
/// a socket or a named pipe belongs to one running system and means nothing in a copy,
/// so the rest of the
///  ignored state was copied without it and nothing failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: left out ${count} ignored ${noun} that cannot be copied into a worktree from ${source}: ${first.join(', ')}${more}. A socket, a named pipe or a device node belongs to one running system, so the rest of the ignored state was copied without it.\n`
/// ```
pub(crate) fn uncopiable_notice(
    source_root: &Path,
    uncopiable: &[Vec<u8>],
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in uncopiable.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = uncopiable.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let noun: &str = if uncopiable.len() == 1 {
        "entry"
    } else {
        "entries"
    };
    return format!(
        "monochromatic-git-policy-cli: left out {} ignored {noun} that cannot be copied into a worktree from {}: {}{more}. A socket, a named pipe or a device node belongs to one running system and means nothing in a copy, so the rest of the ignored state was copied without it.\n",
        uncopiable.len(),
        quote(source_root.to_string_lossy().as_ref()),
        named.join(", ")
    );
}

/// What:
///  The one notice line for ignored entries the worktree itself wrote after this copy claimed its stage,
///  and the copy therefore kept as the worktree holds them.
/// Why:
///   A copy that keeps an entry must say which,
/// because the worktree does not hold the source's version of it and no later command names it:
/// the copy finished,
///  so no record of a missing file stands,
///  and the person needs the entry named to know what differs from the source.
/// Gotcha:
///   The entry kept is the worktree's own file,
/// so its bytes are not the source's,
///  and this line is where that shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: kept ${count} ignored ${noun} in ${quote(destination)} as that worktree holds ${them}, because something wrote ${them} there after the ignored-state copy was claimed: ${first.join(', ')}${more}. Nothing was copied over ${them} from ${quote(source)}, and the rest of the copy was installed.\n`
/// ```
pub(crate) fn kept_written_after_the_claim_notice(
    destination: &Path,
    source_root: &Path,
    kept: &[Vec<u8>],
) -> String {
    let mut named: Vec<String> = Vec::new();
    for path in kept.iter().take(NOTICE_PATHS) {
        named.push(quote(shown_repository_path(path.as_slice()).as_str()));
    }
    let rest: usize = kept.len().saturating_sub(NOTICE_PATHS);
    let more: String = if rest == 0 {
        String::new()
    } else {
        format!(" and {rest} more")
    };
    let one: bool = kept.len() == 1;
    let noun: &str = if one { "entry" } else { "entries" };
    // What: the pronoun, the verb and the object of the two clauses that follow the list, as one entry or many inflect them.
    // Why:  `kept 1 ignored entry ... as that worktree holds them` would read as a fault of the two sentences after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const them = one ? 'it' : 'them'; const holds = one ? 'holds it' : 'holds them'; const wrote = one ? 'wrote it' : 'wrote them';
    // ```
    let them: &str = if one { "it" } else { "them" };
    let holds: &str = if one { "holds it" } else { "holds them" };
    let wrote: &str = if one { "wrote it" } else { "wrote them" };
    return format!(
        "monochromatic-git-policy-cli: kept {} ignored {noun} in {} as that worktree {holds}, because something {wrote} there after the ignored-state copy was claimed: {}{more}. Nothing was copied over {them} from {}, and the rest of the copy was installed.\n",
        kept.len(),
        quote(destination.to_string_lossy().as_ref()),
        named.join(", "),
        quote(source_root.to_string_lossy().as_ref())
    );
}

/// What:
///  The lines one finished copy says about the entries it kept because the worktree wrote them after its claim:
///  the one line naming them when it kept any,
///  and none when it kept nothing.
/// Why:
///   Both the creating command and the command that finishes an interrupted copy say this line,
/// so one function decides its words and its silence,
///  the way [`left_out_notices`] does for the entries a copy could not install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = keptNotices({ destination, source, kept }); for (const line of lines) stderr.write(line);
/// ```
pub(crate) fn kept_notices(
    destination: &Path,
    source_root: &Path,
    kept: &[Vec<u8>],
) -> Vec<String> {
    if kept.is_empty() {
        return Vec::new();
    }
    return vec![kept_written_after_the_claim_notice(
        destination,
        source_root,
        kept,
    )];
}

/// What:
///  Every line one copy's left-out sets are said with,
///  in the order the person reads them.
/// Why:
///   The command that staged prints these lines,
///  and the command that finishes a copy a kill cut off prints the same ones from the stage's own record,
///  so one function decides both and a resumed copy is never silent about what it did not install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = leftOutNotices(source, left); for (const line of lines) stderr.write(line);
/// ```
pub(crate) fn left_out_notices(
    source_root: &Path,
    left: &StagedLeftOut,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if !left.unreadable.is_empty() {
        lines.push(unreadable_notice(source_root, left.unreadable.as_slice()));
    }
    if !left.uncopiable.is_empty() {
        lines.push(uncopiable_notice(source_root, left.uncopiable.as_slice()));
    }
    if !left.other_file_system.is_empty() {
        lines.push(another_file_system_notice(
            source_root,
            left.other_file_system.as_slice(),
        ));
    }
    if !left.unsettled.is_empty() {
        lines.push(unsettled_notice(source_root, left.unsettled.as_slice()));
    }
    if !left.mount_table_unreadable.is_empty() {
        lines.push(mount_table_unreadable_notice(
            source_root,
            left.mount_table_unreadable.as_slice(),
        ));
    }
    return lines;
}

/// What:
///  The line for a destination Git made whose registration could not be confirmed.
/// Why:
///   A worktree that gets no copy must say so;
/// here the pointer in its `.git` file and the registration it names do not
///  name each other,
/// so monochromatic-git-policy-cli cannot tell the worktree is the command's own and copies nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: ${quote(destination)} was made by git worktree add, but ...`
/// ```
pub(crate) fn unconfirmed_destination_notice(destination: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: {} was made, but its registration could not be confirmed as this command's, so it received no ignored-state copy. `git worktree list` shows whether Git registered it.\n",
        quote(destination.to_string_lossy().as_ref())
    );
}

/// What:
///  The line for a destination another command registered while this one's real Git ran.
/// Why:
///   Git refuses this command's add because the destination exists,
/// and the worktree there is the other command's:
///  this command copies nothing into it,
///  and the person is told which process made it and how to see the worktrees of the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: ${quote(destination)} was registered by another git worktree add (process ${pid}) ...`
/// ```
pub(crate) fn registered_by_another_notice(
    destination: &Path,
    other: &str,
) -> String {
    let shown: String = quote(destination.to_string_lossy().as_ref());
    let owner: String = match crate::worktree_copy_owner::CopyOwner::from_token(other) {
        Some(found) => format!("process {}", found.pid),
        None => String::from("another command"),
    };
    return format!(
        "monochromatic-git-policy-cli: {shown} was registered by another `git worktree add` ({owner}) while this one ran, so this command copied nothing into it. `git worktree list` shows the worktrees of this repository.\n"
    );
}

/// Controls for the words of these notices stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_notices_tests.rs"]
mod tests;
