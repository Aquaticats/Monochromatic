//! What:
//!  The words the wrapper's own management namespace answers with:
//!  the usage it refuses an invocation with,
//!  the help it prints,
//!  the action one understood invocation becomes,
//!  and why a refusal refused.
//! Why:
//!  Every caller of the grammar names these types and the two texts,
//!  so they stand in the file the rest of the crate already spells,
//!  and the grammar that reads them is the two files after this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ManagementAction = { command: 'help' } | { command: 'retired'; ... } | { command: 'check' | 'fix'; ... };
//! ```

/// The parsed grammar of the subvolume migration command,
/// which an action carries.
use crate::converting_the_main_checkout::subvolume_arguments::MigrateArguments;
/// The parsed grammar of the worktree conversion command.
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_arguments::ConvertArguments;
/// The stop that reads a settling request as wrong.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::SettlingStop;
/// The three values a person confirmed when settling a clone record.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_request::SettlingRequest;
/// The request and the mistake of the removal's way back.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CancelInvocation,
    CancelMistake,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
/// Why:
///   Pathspecs are file names and are kept as the exact bytes the caller gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[] argv, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  The complete grammar shown when an invocation is refused.
///       `&str` is borrowed text compiled into the executable.
/// Why:
///   The text states the enforced rule:
///  exactly one scope per direct command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGEMENT_USAGE = 'Usage: git monochromatic-git-policy-cli check ...';
/// ```
pub const MANAGEMENT_USAGE: &str = "\
Usage: git monochromatic-git-policy-cli check (--all | -- <pathspec>...) [--policy <id>]...
       git monochromatic-git-policy-cli fix (--all | -- <pathspec>...) [--policy <id>]...
       git monochromatic-git-policy-cli doctor [--every-line]
       git monochromatic-git-policy-cli service (status | stop | settle-earlier-batches | stop-units-of-removed-worktrees)
       git monochromatic-git-policy-cli kept-references [--prune]
       git monochromatic-git-policy-cli parked-merges [--take-back <side reference or typed branch>]
       git monochromatic-git-policy-cli migrate-to-subvolume [--dry-run | --rollback | --remove-old]
       git monochromatic-git-policy-cli convert-worktree-to-subvolume [--dry-run | --abandon] (--all | <worktree>...)
       git monochromatic-git-policy-cli zfs-root <mode>   (run as root; --help lists the modes)
       git monochromatic-git-policy-cli cancel-worktree-removal <slot>
       git monochromatic-git-policy-cli settle-worktree-clone-record <slot> --confirm-removal-of <slot> --confirm-clone-guid <digits>
       git monochromatic-git-policy-cli --help
";

/// Successful namespace help,
///  shown without touching any repository.
pub const MANAGEMENT_HELP: &str = "\
Usage: git monochromatic-git-policy-cli <command> [options]

Run repository policies directly.

Commands:
  check    Check policies over an explicit scope.
  fix      Apply policy fixes over an explicit scope.
  service  status: whether the commit service answers (it sets itself up when a commit needs it).
           stop: ask this worktree's commit service to finish what it holds and leave, and end it when it is there and
           does not answer or does not leave; an address nothing answers on is nothing to stop.
           settle-earlier-batches: finish the batches an earlier release's commit service left open for this worktree (doctor
           says how many). Run it only when no wrapper of the earlier release is in use in this worktree at that moment; it
           refuses while an earlier socket listens or an earlier helper runs, and says what to do.
           stop-units-of-removed-worktrees: end the commit services of worktrees that no longer exist (doctor says how many; the
           wrapper ends them itself when it removes a worktree, and this covers the rest; an instance that maps to nothing is named).
  doctor   List traditional hooks (unsupported). Exit 0 when none or only git-lfs shims are found,
           1 when any other hook is found, 2 outside a repository.
           It prints what needs a person first and counts the rest; --every-line prints every line.
  kept-references
           List the references the wrapper keeps built commits on (refs/cli-git/kept/), with the
           commit, the age, the worktree and batch each came from, and what the next pruning of them
           would take. The wrapper prunes them by itself after a landed commit, by age and by size;
           --prune runs one pruning now.
  parked-merges
           List the merges parked because they conflict, with the typed branch, the target branch,
           the files in conflict and the side reference that keeps each commit. With
           --take-back <side reference or typed branch>, withdraw one parked merge: it will not
           land later, and the branch, its files and its index are left as they were.
  migrate-to-subvolume
           Convert the main checkout into a btrfs subvolume (see `git monochromatic-git-policy-cli migrate-to-subvolume --help`).
  convert-worktree-to-subvolume
           Convert linked worktrees that are ordinary directories into subvolumes (see its `--help`).
  zfs-root List the ZFS route's root modes: the root-owned file the ZED event and the boot and
           shutdown units start, and the words every root mode is reached through, as
           `monochromatic-git-policy-cli zfs-root <mode>`. The modes run as root and read the
           checkout record root wrote; a read-only question needs no root.
  cancel-worktree-removal
           Undo one removal of a worktree clone that did not finish, and report what it destroyed.
  settle-worktree-clone-record
           Remove the records of a slot whose clone is gone, once you confirm the record.
           Where its worktree is gone too, destroy the snapshot the clone was made from.

Scope (exactly one):
  --all             The whole repository.
  -- <pathspec>...  The named pathspecs.

Options:
  --policy <id>  Run only this policy; may be repeated.
  --help         Show this help.

Policies are configured as data in monochromatic-git-policy-cli.config.jsonc at the repository top level.
The trust, untrust and status commands are retired: configuration is no longer code,
so there is nothing to approve.
";

/// What:
///  The three commands that existed only to approve executable configuration.
///       `#[derive(...)]` generates copying,
///  debug printing and `==`.
/// Why:
///   Each still parses,
///  so old instructions get an explanation instead of a usage error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RetiredCommand = 'trust' | 'untrust' | 'status';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetiredCommand {
    /// `git monochromatic-git-policy-cli trust [--yes]`.
    Trust,
    /// `git monochromatic-git-policy-cli untrust`.
    Untrust,
    /// `git monochromatic-git-policy-cli status`.
    Status,
}

/// What:
///  One understood management invocation.
///       `Vec<String>` is an owned list of owned UTF-8 text;
///  `Vec<OsString>` keeps raw bytes.
/// Why:
///   The runner acts on a typed value;
///  nothing downstream re-reads raw arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagementAction = { command: 'help' } | { command: 'retired'; ... } | { command: 'check' | 'fix'; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManagementAction {
    /// `--help` or `-h`:
    ///  print the namespace help.
    Help,
    /// A retired trust command;
    ///  `help` is true for `trust --help`.
    Retired {
        /// Which retired command was named.
        command: RetiredCommand,
        /// Whether help was requested,
        ///  which selects standard output.
        help: bool,
    },
    /// `doctor`:
    ///  list the traditional hooks the repository holds.
    Doctor {
        /// Whether `--every-line` asked for every line rather than what needs a person first.
        every_line: bool,
    },
    /// `migrate-to-subvolume`:
    /// the parsed options,
    /// or the reason they were refused.
    MigrateToSubvolume(Result<MigrateArguments, String>),
    /// `convert-worktree-to-subvolume`:
    /// the parsed options,
    /// or the reason they were refused.
    ConvertWorktree(Result<ConvertArguments, String>),
    /// `service status`:
    /// whether the commit service answers (a diagnostic;
    /// the wrapper sets the service up itself).
    ServiceStatus,
    /// `service stop`:
    /// ask this worktree's commit service to finish what it holds and leave,
    /// and end one that is there and does not answer or does not leave.
    ServiceStop,
    /// `service settle-earlier-batches`:
    /// finish the batches an earlier release's commit service left open,
    /// when no earlier helper runs or can start.
    SettleEarlierBatches,
    /// `service stop-units-of-removed-worktrees`:
    /// end the commit services of worktrees that no longer exist.
    StopUnitsOfRemovedWorktrees,
    /// `kept-references`:
    /// list what is kept and what the next pruning would take,
    /// and with `prune`,
    /// run one pruning now.
    KeptReferences {
        /// Whether `--prune` asked for the pruning itself.
        prune: bool,
    },
    /// `parked-merges`:
    /// list the merges parked because they conflict,
    /// and with `take_back`,
    /// withdraw one so it will not land later.
    ParkedMerges {
        /// The side reference or typed branch naming the merge to take back,
        /// or nothing for a listing.
        take_back: Option<String>,
    },
    /// `cancel-worktree-removal`:
    /// the cancellation's own usage or one request,
    /// or the reason the words are not its grammar.
    CancelWorktreeRemoval(Result<CancelInvocation, CancelMistake>),
    /// `settle-worktree-clone-record`:
    /// the three values a person confirmed,
    /// or the stop that reads them as wrong.
    SettleWorktreeCloneRecord(Result<SettlingRequest, SettlingStop>),
    /// `check` or `fix` over exactly one scope.
    Direct {
        /// `true` for `fix`,
        ///  `false` for `check`.
        fix: bool,
        /// Whether the whole repository was selected with `--all`.
        all: bool,
        /// Selected policy IDs,
        ///  first occurrence order,
        ///  without repeats;
        ///  not yet validated.
        policies: Vec<String>,
        /// Pathspecs after `--`,
        ///  in order,
        ///  as raw bytes.
        pathspecs: Vec<OsString>,
    },
}

/// What:
///  Why a management invocation was refused.
/// Why:
///   Each refusal has its own remedy,
///  so each has its own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagementRefusal = 'usage' | 'pathspecs-before-separator' | 'scope-required';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ManagementRefusal {
    /// Unknown command,
    ///  unknown option,
    ///  missing option value or stray argument.
    Usage,
    /// A pathspec appeared before `--`;
    ///  `fix` tells which direct command.
    PathspecsBeforeSeparator {
        /// `true` for `fix`,
        ///  `false` for `check`.
        fix: bool,
    },
    /// Neither or both of `--all` and pathspecs were given.
    ScopeRequired {
        /// `true` for `fix`,
        ///  `false` for `check`.
        fix: bool,
    },
}
