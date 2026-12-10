//! What:
//!  The reading that tells a push address this release ends a plan for from one a later try is aimed at:
//!  the address Git's own words say holds no repository at all,
//!  and the shape of that address's text,
//!  which says whether a machine or a drive is what a later try would ask.
//! Why:
//!  A clone whose push address was set to a word that is not an address
//! (`git remote set-url --push origin DISABLED`,
//! the way rule `APQ` of `AGENTS.md` keeps a throwaway clone from pushing)
//!  fails every try the same way,
//! and a service that keeps planning tries spends one every pause for as long as the clone lives.
//! The owner's decision of 2026-11-13 is that such a plan ends on the first refusal with one line,
//! while an address that might come back
//! (an unmounted drive,
//! a host that is down)
//!  keeps its retries
//! (`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`,
//! "What happens to a push whose address cannot be a remote at all").
//!  Three facts are asked,
//! and none is a guess:
//! Git's own refusal,
//! which names the address it could not read a repository at,
//! the shape of that address as the repository's own configuration gives it,
//! and what the filesystem proves about the place a name below the worktree reaches.
//! A URL and a path from the root of the filesystem are the two shapes a later try is aimed at:
//! a computer that may answer again,
//! and a path where a drive may be mounted.
//! A name below the worktree is the shape a word typed where an address belongs has,
//! and whether its plan ends is the filesystem's answer:
//! every part of the name is read below the worktree without following a link,
//! and the nearest directory above it that exists must hold other entries or be the root of a mounted filesystem,
//! because a drive that is not mounted is exactly what an empty directory and a link into one look like
//! (`the_filesystem_proves_no_try_can_reach_it`,
//! which asks `unreachable_git_dir_proven_gone.rs`'s own proof).
//! So the address a link holds a repository at once its drive is back keeps the retry the owner's decision of 2026-11-13
//! gives an address that might come back,
//! and the word `DISABLED` that rule `APQ` of `AGENTS.md` plants ends its plan as it did.
//!  Git's own words are pinned to the release they were measured on,
//! and a release that words the refusal differently ends no plan:
//! the reading answers nothing and the push keeps the retry it has today.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proof = await provedAwaiting(git, branchRef, said); // { address: 'DISABLED' } | undefined
//! ```

/// What the filesystem proved about a Git directory that cannot be resolved,
/// and the two functions that ask it.
/// Why:
///   The same question is what a name below the worktree is asked here:
/// may something still put a repository there,
/// and the answer that ends a plan is `Gone`.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::{
    Proof,
    prove,
    the_mounts,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::where_a_plain_push_would_send_a_branch::named_push_awaiting;
/// The destination the push itself resolved,
/// so the address read here is the one Git pushes to.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_destination_settings::NamedPush;
/// The service's Git,
/// and the one bounded query this reading asks it.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
/// The answer a bounded query gives.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
/// The first of Git's own lines that gives a reason for a failure,
/// which a journal line names.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_cause_line::cause_or_silence;
/// Owned OS text the query's words are made of.
use std::ffi::OsString;
/// One part of a name,
/// told apart from the parts that leave the directory the push runs in.
use std::path::Component;
/// The borrowed path type a repository is named with in a journal line.
use std::path::Path;
/// The path a name below the worktree is built into,
/// one part at a time.
use std::path::PathBuf;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  Git's own words for an address it could not read a repository at,
///  written after that address in single quotes.
/// Why:
///   This is the one thing Git says that proves the push was refused because nothing at all was at its address,
/// which is the failure this reading is about;
/// a stall,
/// a login,
/// a held lock and a server's answer each fail a push with words of their own.
/// Citation:
///  measured on Git 2.56.1 at 2026-11-30T09:06:21-05:00 in a clone whose push address was planted three ways
/// (`arm-a-bare-word-that-is-not-an-address.log` of this run's kept report):
/// `fatal: 'DISABLED' does not appear to be a git repository`,
/// `fatal: 'not-a-remote' does not appear to be a git repository`,
/// and
/// `fatal: 'sub/dir/backup.git' does not appear to be a git repository`;
/// the format string `'%s' does not appear to be a git repository` is the one the installed
/// `/usr/lib/git-core/git` holds.
///  A release that words this differently ends no plan:
/// `names_no_repository` answers false,
/// and the push keeps the retry it has today.
pub(crate) const NO_REPOSITORY_AT_THE_ADDRESS: &str = "' does not appear to be a git repository";

/// What:
///  The shape of a push address,
///  as far as a later try could tell:
///  an address a program answers over a transport,
///  a path from the root of the filesystem,
///  a path that climbs above the worktree,
///  or a name below the worktree the push runs in.
/// Why:
///  The first three shapes are the ones a later try is aimed at:
/// a drive is mounted at a path from the root,
/// a host comes back at a URL,
/// and a `..` can lead to either.
/// The last shape is the one this reading ends a plan for,
/// and whether that plan ends is the filesystem's answer and not this one's:
/// what the name's own entry is,
/// a directory,
/// a link or nothing at all,
/// is asked beside it (`the_filesystem_proves_no_try_can_reach_it`).
/// The siblings a reader might expect are the shapes Git itself tells apart when it chooses a transport
/// (`transport_get` in `transport.c`);
/// this reading keeps only the difference the retry needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddressShape = 'over-a-transport' | 'from-the-root' | 'above-the-worktree' | 'below-the-worktree';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AddressShape {
    /// An address with a scheme,
    /// or the `host:path` form Git reads the same way,
    /// so a computer is asked for it and may answer later.
    OverATransport,
    /// A path from the root of the filesystem,
    /// where a drive may be mounted later,
    /// and where the home directory a `~` names is.
    FromTheRoot,
    /// A path holding a `..` segment,
    /// which can leave the filesystem the worktree is on.
    AboveTheWorktree,
    /// A name below the directory the push runs in,
    /// as the text writes it:
    /// its own entry,
    /// when there is one,
    /// is on the filesystem the worktree is on,
    /// and what a link among it points at is not read.
    BelowTheWorktree,
}

/// What:
///  The shape of one push address.
/// Why:
///   A `:` before the first `/` is how Git itself tells an address a program answers
/// (a scheme,
/// or `user@host:path`)
///  from a path (`url.c`,
/// `is_url`);
/// an address that begins at `/` or `~` is read from the root of the filesystem,
/// and one with a `..` segment is read as able to leave the worktree's filesystem.
///  Nothing here looks at the filesystem or at the mount table,
/// so an arm says what a later try is aimed at and never what the name holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeOf(address: string): AddressShape
/// ```
pub(crate) fn shape_of(address: &str) -> AddressShape {
    let first_slash: Option<usize> = address.find('/');
    let first_colon: Option<usize> = address.find(':');
    // What:     The address is one a program answers when its colon stands before its first slash, or when it has a colon
    //           and no slash at all (`host:path`).
    // Why:      That is the pair of forms Git hands to a transport, so neither is a path this filesystem can hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const transport = firstColon !== -1 && (firstSlash === -1 || firstColon < firstSlash);
    // ```
    let transport: bool = match (first_colon, first_slash) {
        (Some(_colon), None) => true,
        (Some(colon), Some(slash)) => colon < slash,
        (None, _) => false,
    };
    if transport {
        return AddressShape::OverATransport;
    }
    if address.starts_with('/') || address.starts_with('~') {
        return AddressShape::FromTheRoot;
    }
    for segment in address.split('/') {
        if segment == ".." {
            return AddressShape::AboveTheWorktree;
        }
    }
    // What:     Nothing in the address's text leaves the worktree, and no program is asked for it.
    // Why:      This is the shape a word typed where an address belongs has; the entry the name has, a directory, a
    //           link or nothing at all, is read beside it before any plan ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return AddressShape.BelowTheWorktree;
    // ```
    return AddressShape::BelowTheWorktree;
}

/// What:
///  Whether a push's own output says that the address named in it holds no repository.
/// Why:
///   The reading needs the failure to be about this address and about nothing being at it,
/// and not a stall,
/// a login,
/// a lock or a server's refusal that may say something different on the next try;
/// the address is looked for in Git's own quotes,
///  so a line about another address cannot answer for this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// said.lines().some((line) => line.includes(`'${address}'${NO_REPOSITORY_AT_THE_ADDRESS}`))
/// ```
pub(crate) fn names_no_repository(
    said: &str,
    address: &str,
) -> bool {
    let needle: String = format!("'{address}{NO_REPOSITORY_AT_THE_ADDRESS}");
    for line in said.lines() {
        if line.contains(needle.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  An address this release ends a plan for,
///  which the journal line and the person's notice both name.
/// Why:
///   The address travels with the proof,
/// so the sentence the person reads and the line the journal keeps cannot name different facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CannotBeARemote = { address: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CannotBeARemote {
    /// The address the push went to,
    /// exactly as the repository's configuration gives it.
    address: String,
}

/// What:
///  Why this release plans no later try for an address of that shape,
///  in one sentence,
///  which the person's notice and the journal line both carry.
/// Why:
///   One sentence keeps the two from disagreeing,
/// and a constant keeps it in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROOF_WORDS = 'it is a name below ..., and Git found no repository at it';
/// ```
pub(crate) const PROOF_WORDS: &str = "it is a name below the directory the push runs in, not an address of a computer \
                                      and not a path from the root of the filesystem, and Git found no repository at it";

impl CannotBeARemote {
    /// The address the push went to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// proof.address
    /// ```
    pub(crate) fn address(&self) -> &str {
        return self.address.as_str();
    }
}

/// What:
///  The line the journal keeps once the plan of one branch ends,
///  naming the branch,
///  the commit,
///  the address and the proof.
/// Why:
///  A plan that ends without a line leaves the service's quiet unexplained,
/// and a person reading the journal has to tell an address that cannot be a remote
/// from a repository that is gone and from a retry that is still running;
/// the words end with the failure's own `cause`,
/// as every other retry line's do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// journalLine(branchRef, commit, repository, proof, said)
/// ```
pub(crate) fn journal_line(
    branch_ref: &str,
    commit: &str,
    repository: &Path,
    address: &str,
    said: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the retry plan of {branch_ref} for {commit} {} ended: the push of this clone \
         goes to `{address}`, and {proof}: no try is planned, and the person is told once. cause: {cause}",
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(repository),
        proof = PROOF_WORDS,
        cause = cause_or_silence(said)
    );
}

/// What:
///  Says in the journal that the plan of one branch ended,
///  for both places a plan ends:
///  the push of a landed commit and the round that owes a standing plan a try.
/// Why:
///   One function writes the line,
/// so the two places cannot say different things about the same ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endThePlanInTheJournal(branchRef, commit, repository, proof, said)
/// ```
pub(crate) fn end_the_plan_in_the_journal(
    branch_ref: &str,
    commit: &str,
    repository: &Path,
    address: &str,
    said: &str,
) {
    warn(
        format!(
            "{}",
            journal_line(branch_ref, commit, repository, address, said)
        )
        .as_str(),
    );
}

/// What:
///  The one address the push of this branch goes to,
///  or nothing when the settings or Git name none or more than one.
/// Why:
///   A push to two addresses delivers to both,
/// and an address that cannot be a remote beside a working one proves nothing about the commit:
/// the working one may have taken it,
/// so a notice that said the commit was only here would be wrong.
///  `git remote get-url --push --all` is the question Git's own push asks
/// (`remote.c`,
/// `push_url_of_remote`,
/// which prefers `remote.<name>.pushurl` to `remote.<name>.url` and expands the `pushInsteadOf` rules),
/// so the address read here is the one the failed push used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushURLAwaiting(git, branchRef) // 'DISABLED' | undefined
/// ```
async fn push_url_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Option<String> {
    let named: NamedPush = match named_push_awaiting(git, branch_ref).await {
        Ok(named) => named,
        // The settings could not be read, so where the push went is not known here.
        Err(_refused) => return None,
    };
    // What:     The remote the push goes to is taken out of the destination the push itself resolved.
    // Why:      Asking the settings again could name another remote than the push used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remote = named.kind === 'skip' ? undefined : named.remote;
    // ```
    let remote: String = match named {
        NamedPush::Push {
            remote,
            ..
        }
        | NamedPush::Matching {
            remote,
        } => remote,
        // A branch whose settings name no remote is pushed nowhere, so a failure of it is not its address's.
        NamedPush::Skip(_note) => return None,
    };
    let arguments: Vec<OsString> = ["remote", "get-url", "--push", "--all", remote.as_str()]
        .iter()
        .map(OsString::from)
        .collect();
    let answer: QueryOutput = match run_query_awaiting(git, &arguments).await {
        Ok(answer) => answer,
        // Git could not be asked, so no address is known and nothing is proven.
        Err(_refused) => return None,
    };
    if answer.code != Some(0) {
        // A remote with no address at all answers with a status of its own, and names no address.
        return None;
    }
    let text: String = String::from_utf8_lossy(answer.stdout.as_slice()).into_owned();
    let mut addresses: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            addresses.push(trimmed.to_owned());
        }
    }
    if addresses.len() != 1 {
        return None;
    }
    // What:     The one address is handed back.
    // Why:      One address is one place a commit can be, which is what the notice has to say about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return addresses.pop();
    // ```
    return addresses.pop();
}

/// What:
///  The proof that the push of this branch can reach nothing,
///  from the words of the push that failed and the repository's own push address.
/// Why:
///   This is the question the retry asks before it plans another try and the question that ends a plan it already
/// holds:
/// the address must be a name below the worktree,
/// the push must have been refused because nothing was at it,
/// and the filesystem must prove that no drive coming back puts a repository there.
///  Each of the three is asked every time and none is remembered:
/// a person may set a push address that answers,
/// and a push after that finds it;
/// a drive may be mounted while the service runs,
/// and a plan ended for a name below it is a retry no mount brings back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await provedAwaiting(git, branchRef, said)
/// ```
pub(crate) async fn proved_awaiting(
    git: &PushGit,
    branch_ref: &str,
    said: &str,
) -> Option<CannotBeARemote> {
    // What:     `?` hands back nothing when no single address is known, which is the answer that ends no plan.
    // Why:      A push to no address, to two addresses, or with settings Git could not read proves nothing here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = await pushURLAwaiting(git, branchRef); if (address === undefined) return undefined;
    // ```
    let address: String = push_url_awaiting(git, branch_ref).await?;
    if shape_of(address.as_str()) != AddressShape::BelowTheWorktree {
        return None;
    }
    if !names_no_repository(said, address.as_str()) {
        return None;
    }
    // What:     The filesystem's own answer about the place this name below the worktree names.
    // Why:      The shape is the text's; a link among the name's parts points at a place this filesystem does not
    //           hold, and a mount point is an empty directory while its drive is away, so a repository can still appear
    //           there and the owner's decision of 2026-11-13 keeps that retry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theFilesystemProvesNoTryCanReachIt(git.cwd, address)) return undefined;
    // ```
    if !the_filesystem_proves_no_try_can_reach_it(git.cwd.as_path(), address.as_str()) {
        return None;
    }
    // What:     The address, with the three facts that end this plan.
    // Why:      Nothing else is known that could change the answer, and every try asks for the same name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { address };
    // ```
    return Some(CannotBeARemote {
        address,
    });
}

/// What:
///  Whether the filesystem proves that nothing but a person writing a repository can put one at a name below the worktree.
/// Why:
///   The shape of an address is the text's and says nothing about the entry at that name:
/// a symbolic link among its parts points at a place this filesystem does not hold,
/// so a drive not mounted when the push failed can be mounted where it points,
///  and a mount point below the worktree is an empty directory while its drive is away,
/// which is what a directory waiting for its drive looks like.
/// So every part of the name is read below the worktree without following a link,
/// and then the place the name reaches is judged by the proof a Git directory that cannot be resolved is judged by
/// (`unreachable_git_dir_proven_gone.rs`):
/// the nearest directory above it that exists,
///  which proves the name gone when that directory is the root of a mounted filesystem,
///  or is an ordinary directory holding other entries,
/// and proves nothing when it is empty.
///  A part this process may not look at,
/// and a part of a form the shape reading refuses before this question is asked,
/// prove nothing either,
/// so all of them keep the retry they have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theFilesystemProvesNoTryCanReachIt('/home/x/clone', 'sub/dir/backup.git') // false: a drive may be mounted at `sub`
/// ```
fn the_filesystem_proves_no_try_can_reach_it(
    worktree: &Path,
    address: &str,
) -> bool {
    let relative: &Path = Path::new(address);
    let mut place: PathBuf = worktree.to_path_buf();
    for component in relative.components() {
        match component {
            // What:     One part of the name, added to the directory the push ran in.
            // Why:      Each part is looked at on its own, because a link anywhere on the way is a place this
            //           filesystem does not hold.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // place = join(place, name);
            // ```
            Component::Normal(name) => {
                place.push(name);
                match std::fs::symlink_metadata(place.as_path()) {
                    // What:     The entry the filesystem itself holds under that part, which is a link when it is one.
                    // Why:      A link's target may be a directory on a drive that is not mounted, so a repository can
                    //           appear there without this worktree changing at all.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const found = lstatSync(place); if (found.isSymbolicLink()) return false;
                    // ```
                    Ok(found) if found.is_symlink() => return false,
                    // What:     An entry that is not a link.
                    // Why:      The name reached this far on the filesystem the worktree is on, so the walk goes on with
                    //           the parts that follow.
                    Ok(_entry) => {}
                    // What:     Nothing under that part.
                    // Why:      Nothing below it can be there either, and the place the walk reached is what the proof
                    //           is asked about.
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                    // What:     A question the filesystem did not answer.
                    // Why:      Whether a link is there was not seen, so nothing about the place is proven and the plan
                    //           keeps its retry.
                    Err(_unanswered) => return false,
                }
            }
            // What:     The name's own `.` part, which names the directory it appears in.
            // Why:      It adds no place to read, so the walk goes on with the parts that follow.
            Component::CurDir => {}
            // What:     A part that is not a plain name: `..`, a path from the root, or a prefix.
            // Why:      The shape reading refuses such an address before this question is asked, and answering "proved"
            //           here would end a plan for a name this walk does not hold, so it is read as unproved.
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    // What:     The proof the place the walk reached is judged by: the nearest directory above it that exists, and
    //           what that directory is.
    // Why:      Only a directory that is the root of a mounted filesystem, or holds other entries, says a repository
    //           that is not there was deleted rather than never brought; an empty one may be waiting for a drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return prove(place, undefined, theMounts()) === 'gone';
    // ```
    return match prove(place.as_path(), None, &the_mounts()) {
        // What:     The reading that says nothing is missing but the repository itself.
        // Why:      This is the one answer that ends the plan: no drive coming back and no host puts a repository there.
        Proof::Gone(_gone) => true,
        // What:     The reading that says something may still put a repository there.
        // Why:      The owner's decision of 2026-11-13 keeps that retry, so the address is not one this plan ends for.
        Proof::MayReturn(_may_return) => false,
    };
}

/// The reading is controlled beside it.
#[cfg(test)]
#[path = "push_address_that_cannot_be_a_remote_tests.rs"]
mod tests;
