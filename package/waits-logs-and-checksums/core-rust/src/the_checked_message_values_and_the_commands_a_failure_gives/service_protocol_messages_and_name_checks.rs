//! What:
//!  The messages between the wrapper and the resident commit service as typed values,
//! and the checks on the names they carry:
//!  object names,
//! plain paths,
//! identities and scratch directories.
//! Why:
//!  The encoder and the decoder of the one-JSON-object-per-line protocol (`doc/planning/cli-git-resident-service.md`,
//!  "Protocol and request identity") both speak in these types and use these checks,
//! so they sit in a file that uses neither.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // protocol/types.ts: export type CommitRequest, ClientMessage, ServiceMessage; export function isObjectName(), isPlainPath()
//! ```

/// Finds the common Git directory from a worktree's own Git directory.
use crate::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
/// The name of the repository scratch directory inside the common directory.
use crate::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::REPOSITORY_SCRATCH;
/// The name prefix of a commit scratch directory.
use crate::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_SCRATCH_PREFIX;
/// Reads a path's exact bytes without a lossy text conversion.
use crate::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes;
/// Reads path bytes out of a request record field.
use crate::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
/// The gateway credential type carried in a work message.
use crate::the_review_credential_that_hides_its_value::service_review_key::ReviewKey;
/// The parsed JSON value the protocol fields are read from.
use serde_json::Value;
/// Borrowed and owned paths a request or a check names.
use std::path::{
    Path,
    PathBuf,
};

/// The protocol version this build speaks;
/// a service and a client agree when their versions are equal.
/// It is 12 because a commit asks for a finished shadow the service drew ahead of it,
/// and a service of version 11 refuses that message as one it does not know,
/// which the client reads as no tree and answers by taking the pool's or the creation's path:
/// the ask is an offer,
/// so an old service costs a commit today's path and never its commit.
/// It was 11 because a commit request carries the drawn shadow it was built in,
/// and a service of version 10 removes only the trees a request names in its scratch field,
/// so the tree of a landed commit would stay for the sweep.
/// It was 10 because a landing answers `reference-locked` when a reference lock refused its branch write,
/// and a client of version 9 reads a failure word it does not know as an answer it cannot read;
/// It was 9 because a commit request names its scratch tree in its own field,
/// and a service of version 8 removes only the tree a request's cleanup names,
/// which the tree of every commit that concludes nothing is not:
/// the service would land the request and leave the tree to the age sweep.
/// It was 8 because a commit request's changed paths carry their bytes beside the readable spelling,
/// and a service of version 7 ignores that field and would commit the spelling instead:
/// the release text cannot keep such a service from being served,
/// because a rebuild of the same crate version names the same release,
/// so the version a service announces in its welcome is what is compared,
/// and a service of another version is asked to retire before any request is sent
/// (`service_client_reach_service.rs`).
pub const PROTOCOL_VERSION: u32 = 12;

/// The release of this build:
/// the crate version,
/// which the wrapper and the service program share because they are built
///  and installed together.
/// A service from another release is retired even when it speaks the same protocol,
/// since the program its unit names,
/// and the behavior behind the same messages,
/// may differ.
pub const RELEASE: &str = env!("CARGO_PKG_VERSION");

/// How often the service tells each waiting client that it is alive,
/// while the client's request is queued or landing.
///  One second is the pace of the other waiting notices (`service_client::START_NOTICE_GRACE`),
/// so a client that waits sees proof of life as often as it sees any other line.
/// Measured on 2026-11-03 on this host:
/// 300 timers of one second fired a
///  median of 1.0 ms and at most 2.2 ms late (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Waits on the commit service itself"),
/// so a beat is never missed by the clock alone.
pub const HEARTBEAT_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

/// The 99th percentile of the lengths of the paths changed by the 21,696 non-merge commits of this repository since 2026-09-01
///  (176,042 changed paths read with `git log --no-merges --format=@%H --name-only --all`):
/// 118 characters.
/// The median was 58,
/// the 90th percentile 86,
/// the 99.9th percentile 159 and the longest 189.
pub const P99_CHANGED_PATH_CHARACTERS: usize = 118;

/// The longest line either side accepts,
/// in bytes:
/// one mebibyte,
/// the size at which a request of `MAX_CHANGES` changes of the
///  99th-percentile path length (`P99_CHANGED_PATH_CHARACTERS`) still fits (a control in `service_protocol_tests.rs` encodes
///  one).
/// A request with 4,096 paths of the longest length seen (189) would need about
///  1.06 MB and is refused as a decode failure.
/// The coordinator's pick under the owner's delegation,
/// open to the owner's veto
///  (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Sizes and ages of the service's own housekeeping").
pub const MAX_LINE_BYTES: usize = 1 << 20;

/// The most paths one request may change:
/// 4,096.
/// Of the 21,696 non-merge commits of this repository since 2026-09-01 (median 2 changed paths,
/// 99th percentile 38,
/// 99.9th percentile 377) 10 changed more than 4,096 paths (0.05 percent;
/// the largest 8,178),
///  and those commits take the native path instead of the service.
/// The coordinator's pick under the owner's delegation,
/// open to the owner's veto.
pub const MAX_CHANGES: usize = 4096;

/// The longest request identity either side accepts,
/// in bytes (a random identity is 36 bytes).
/// A display and input cap.
pub const MAX_ID_BYTES: usize = 128;

/// What:
///  The most push records one message may name as records that can no longer run.
/// Why:
///   A message names the records one command settled or removed,
/// which is the commits of one command at most,
/// and the reader bounds every list it accepts:
/// the ceiling is the longest list this release's own command can produce,
/// a landing's own changes (`MAX_CHANGES`),
/// so no record of a real command is refused.
pub const MAX_FORGOTTEN_RECORDS: usize = MAX_CHANGES;

/// Modes a change may give a file.
pub const ALLOWED_MODES: &[u32] = &[0o100_644, 0o100_755, 0o120_000];

/// What:
///  One path a commit changes:
/// a file to set,
/// or a file to delete.
/// Why:
///   The client has already written the file's content into the repository's object store,
/// so the service names the object and never reads the user's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Change = { path: Uint8Array; mode: number; blob?: string }; // no blob means delete
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Change {
    /// Repository-relative path with `/` separators,
    /// as the bytes Git listed:
    /// a file name that is not text is still a file name.
    pub path: PathBuf,
    /// File mode,
    /// one of `ALLOWED_MODES`.
    pub mode: u32,
    /// Object name of the content,
    /// or nothing for a deletion.
    pub blob: Option<String>,
}

/// What:
///  What the landing of a merge,
/// cherry-pick or revert conclusion removes from the worktree's Git directory once the commit is on the branch.
/// Why:
///   Native `git commit` removes `MERGE_HEAD` and its siblings when it concludes;
/// the client built the commit with real Git in a scratch repository that holds the state it was given,
/// so the entries real Git removed there are the ones the landing removes here,
/// each only while it still holds the bytes copied at preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cleanup = { gitDir: string; scratch: string; reftable: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cleanup {
    /// The Git directory of the worktree the commit is made in.
    pub git_dir: PathBuf,
    /// The commit's scratch directory,
    /// which holds the conclusion copies and the scratch repository Git committed in.
    pub scratch: PathBuf,
    /// Whether the repository stores references in reftable tables,
    /// which hold three of the entries in the ref store.
    pub reftable: bool,
}

/// What:
///  A request to land one commit.
/// Why:
///   Every field the service needs to land it on the current branch without asking the client anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitRequest = { id; repository; commonDir; reference; base; changes; message; author?; committer };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitRequest {
    /// Random identity of this invocation,
    /// kept across reconnects.
    pub id: String,
    /// Worktree root whose index is updated.
    pub repository: PathBuf,
    /// Common git directory shared by the worktrees.
    pub common_dir: PathBuf,
    /// The worktree's own Git directory (`.git` of the main worktree,
    /// `.git/worktrees/<id>` of a linked one):
    /// the key of the service instance that lands the commit,
    /// which refuses a request that names another worktree's.
    pub git_dir: PathBuf,
    /// Full name of the branch the commit goes on,
    /// by the bytes Git printed for its name.
    pub reference: crate::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    /// The commit the client prepared against.
    pub base: String,
    /// The paths to change.
    pub changes: Vec<Change>,
    /// What:
    ///  The exact path names the command asked this commit to record,
    ///  including a path whose worktree bytes equal the base and so appears in no change.
    /// Why:
    ///  A held commit that takes an earlier held commit's change back has no difference from the old branch on that path,
    ///  so the settled replay would otherwise keep the earlier commit's version instead of applying the take-back.
    ///  A release before this field names none,
    ///  and then the replay behaves as it did before.
    pub named_paths: Vec<PathBuf>,
    /// The commit message,
    /// exact bytes.
    pub message: String,
    /// `Name <email> seconds zone`,
    /// or nothing to use the committer.
    pub author: Option<String>,
    /// `Name <email> seconds zone`.
    pub committer: String,
    /// Whether the commit replaces the branch tip:
    /// its parents are the base commit's parents,
    /// and it lands only while the branch tip is still the base.
    pub amend: bool,
    /// The tree of an amend,
    /// which the client wrote into the repository's object store;
    /// nothing for any other request,
    ///  whose tree the service makes from the base and the changes.
    pub tree: Option<String>,
    /// A commit Git built in a scratch repository (an editor,
    /// a signature),
    /// already in the repository's object store.
    /// The service lands it as it is,
    /// only while the branch tip is still the base,
    /// and ignores the message,
    /// the identities
    ///  and the tree of the request.
    pub commit: Option<String>,
    /// The state files a conclusion removes once the commit has landed;
    /// only with a commit built elsewhere.
    pub cleanup: Option<Cleanup>,
    /// The real index of the worktree,
    /// whose lock the landing holds from before the branch moves until the new index is in place.
    pub index: PathBuf,
    /// The commit's scratch tree,
    /// which holds the private index and,
    /// for a commit built elsewhere,
    /// the conclusion copies the landing reads.
    /// The service removes it once the landing of this request is over,
    /// so the request says where it is instead of the service working it out from a path.
    pub scratch: PathBuf,
    /// The finished shadow the service drew ahead of this commit and handed it,
    /// which Git built the commit in;
    /// nothing when the shadow is the commit's own,
    /// inside its scratch tree.
    /// The service removes it with the scratch tree once this request's landing is over,
    /// because nothing but that landing says when the commit is done with it.
    pub shadow: Option<PathBuf>,
    /// What:
    ///  The index this commit was staged through,
    ///  inside the scratch tree this request names.
    /// Why:
    ///   That index already holds,
    ///  for every path the commit staged,
    ///  the object name and the stat data of the file whose bytes it hashed,
    ///  so a landing that finds the landed commit's object name and the same file still standing
    ///  writes that record without opening,
    ///  reading and hashing the file inside its index lock
    ///  (`index_reset_worktree_stat_carried.rs`).
    ///  Nothing means the request of a release before this field,
    ///  and every path then keeps the proof the landing made before it.
    ///  The file is read and never written or removed here,
    ///  and the request is checked to name it inside its own scratch tree,
    ///  so a request cannot make the service read a file of the account.
    pub staging: Option<PathBuf>,
    /// When the client finished capturing the worktree's bytes:
    /// nanoseconds of `CLOCK_MONOTONIC`,
    /// which one clock gives every process of the host,
    /// so two captures of one worktree compare whichever process made them;
    /// zero when unknown.
    /// The service keeps it with the commit it lands,
    /// and a retry uses it to tell which of two overlapping captures is the later.
    pub captured: u64,
    /// The command that will decide this commit's post-commit checks,
    /// spelled as `transaction_owner::this_command` does,
    /// or empty when it could not be read.
    /// The service holds the commit's push before it answers,
    /// and only the command that asked can say who will promote or forget that record,
    /// so a record whose command is gone can be told from one that is still deciding.
    pub holder: String,
    /// What:
    ///  The programs that command finds its programs through,
    ///  and whether it chose the transport the push speaks through.
    /// Why:
    ///   The service runs the push with the environment the user manager started it with,
    /// which the person committing can neither see nor change,
    /// and `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` can hold a password,
    /// so the values travel in this request and live only in the service's memory
    /// (`push_record_waiting_for_its_programs`).
    /// Nothing of them reaches the journal,
    /// the intent or a work record:
    /// the intent names the worktree,
    /// the branch and the commits,
    /// and the record of a push keeps the flag alone.
    /// Nothing means the request of a release that did not carry them,
    /// and the push it queues searches the service's own list.
    pub programs: Option<crate::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms>,
}

/// A commit the service landed and when its bytes were captured,
/// as the service tells a client whose commit it sends back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandedCapture {
    /// The landed commit.
    pub commit: String,
    /// The `captured` stamp of the request that made it.
    pub captured: u64,
}

/// Whether `name` is the all-zero object name,
/// which stands for a branch that does not exist yet.
pub fn is_zero_object(name: &str) -> bool {
    return is_object_name(name) && name.trim_start_matches('0').is_empty();
}

/// Whether a request lands alone and only while the branch tip is its base.
impl CommitRequest {
    /// Whether the request lands alone and only while the branch tip equals its base:
    /// an amend,
    /// or a commit built elsewhere.
    pub fn lands_alone(&self) -> bool {
        return self.amend || self.commit.is_some();
    }
}

/// What:
///  The exact path names a commit request's JSON carries under `namedPaths`,
///  and nothing when the field is absent.
/// Why:
///  A release before this field names none and keeps its behaviour,
///  and a named path that is not a plain repository path would make the request unsafe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedPathsOfRequest = (value) => value.namedPaths === undefined ? [] : value.namedPaths.map((entry) => readPathField(entry, 'path'));
/// ```
pub fn named_paths_of_request(value: &Value) -> Vec<PathBuf> {
    let mut named_paths: Vec<PathBuf> = Vec::new();
    let Some(entries) = value.get("namedPaths").and_then(Value::as_array) else {
        return named_paths;
    };
    for entry in entries {
        let Ok(path) = path_bytes::read_field(entry, "path") else {
            continue;
        };
        if !is_plain_path(path.as_path()) {
            continue;
        }
        if named_paths.len() >= MAX_CHANGES {
            break;
        }
        named_paths.push(path);
    }
    return named_paths;
}

/// The closed list of reasons the service gives for not landing a request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureCode {
    /// The repository has no room.
    RepositoryFull,
    /// The repository's filesystem is read-only (the operating system's `EROFS`).
    RepositoryReadOnly,
    /// This account may not write the repository (the operating system's `EACCES`).
    PermissionDenied,
    /// Another program holds the repository's index.
    IndexInUse,
    /// A reference lock stands in the way of the branch write,
    /// and nothing proves that a Git process still holds it:
    /// the words the service sends as the holder name the lock and the command that clears it.
    ReferenceLocked,
    /// The request is not one the service accepts.
    Rejected,
    /// The branch moved too often while the request waited.
    BranchKeepsChanging,
    /// The branch is no longer where the commit was prepared,
    /// and the commit cannot be made again on another tip.
    BranchMoved,
    /// A Git step of the landing ran longer than the wrapper lets one step run and was ended;
    /// the batch was withdrawn.
    StepTooSlow,
    /// Anything else the service could not resolve.
    Unavailable,
}

/// The wire word and the two lookups of failure codes.
impl FailureCode {
    /// The word on the wire.
    pub fn word(self) -> &'static str {
        return match self {
            Self::RepositoryFull => "repository-full",
            Self::RepositoryReadOnly => "repository-read-only",
            Self::PermissionDenied => "repository-permission-denied",
            Self::IndexInUse => "index-in-use",
            Self::ReferenceLocked => "reference-locked",
            Self::Rejected => "rejected",
            Self::BranchKeepsChanging => "branch-keeps-changing",
            Self::BranchMoved => "branch-moved",
            Self::StepTooSlow => "step-too-slow",
            Self::Unavailable => "unavailable",
        };
    }

    /// Every code,
    /// so a test reaches all of them.
    /// It is read by the program's controls,
    /// so `pub` is the reach it needs.
    pub const ALL: &[Self] = &[
        Self::RepositoryFull,
        Self::RepositoryReadOnly,
        Self::PermissionDenied,
        Self::IndexInUse,
        Self::ReferenceLocked,
        Self::Rejected,
        Self::BranchKeepsChanging,
        Self::BranchMoved,
        Self::StepTooSlow,
        Self::Unavailable,
    ];

    /// The code for a word,
    /// nothing for an unknown word.
    pub fn from_word(word: &str) -> Option<Self> {
        for &code in Self::ALL {
            if code.word() == word {
                return Some(code);
            }
        }
        return None;
    }
}

/// What a client sends.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClientMessage {
    /// Land this commit.
    Commit(
        /// The commit request to land.
        Box<CommitRequest>,
    ),
    /// Finish the queue and exit,
    /// so the manager starts the current binary.
    Retire,
    /// The sender stopped waiting for the commit of this identity (its ceiling passed):
    /// the service answers `Landed` when the commit is on the branch,
    /// and otherwise withdraws it so it can never land,
    /// and answers `Withdrawn`.
    Withdraw {
        /// The identity of the request,
        /// as the client sent it.
        id: String,
    },
    /// Work items were written for this repository;
    /// run what is pending.
    Work {
        /// The worktree's own Git directory,
        /// which holds the work directory.
        git_dir: PathBuf,
        /// The gateway credential for the standards review of the commits this message announces.
        /// It lives only in this message and in the service's memory,
        /// never in a work item or on disk.
        review_key: Option<ReviewKey>,
        /// What:
        ///  The programs and transport settings of this command,
        ///  for the push records it has just written,
        ///  each named by its record's id.
        /// Why:
        ///   A push record is a file and outlives this command,
        /// so the values that cannot be written travel beside it,
        /// in this message and in the service's memory alone
        /// (`push_record_waiting_for_its_programs`).
        /// Empty for a wake about other work.
        push_programs: Vec<(
            String,
            crate::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms,
        )>,
    },
    /// What:
    ///  The push records this command settled or removed can no longer run,
    ///  so the service gives up the programs and transport settings it holds against them.
    /// Why:
    ///   The values live only in the service's memory (`push_record_waiting_for_its_programs`),
    /// and a record a command of another process removed leaves nothing else to forget them by:
    /// the post-commit gate blocks a backup here in the committing wrapper,
    /// and one of the values can hold a password.
    ///  A service of an earlier release holds no values at all,
    /// so nothing is lost where it refuses the message
    ///  as one it does not know.
    ForgetPrograms {
        /// The worktree's own Git directory,
        /// which names the instance that serves it.
        git_dir: PathBuf,
        /// The ids of the push records that can no longer run.
        records: Vec<String>,
    },
    /// A finished shadow drawn ahead of a commit,
    /// for the commit whose scratch tree is named:
    /// the answer is where it is,
    /// or that the service holds none.
    /// Nothing is queued and nothing lands,
    /// so the answer never waits behind another commit's landing.
    Shadow {
        /// The worktree's own Git directory,
        /// which names the instance that serves it.
        git_dir: PathBuf,
        /// The commit's scratch tree,
        /// which names the attempt that asks and is what the tree is drawn for.
        scratch: PathBuf,
    },
    /// A command won the next retry of a clone's pending request.
    /// A second,
    /// short-lived record on the socket names the private claim the server must reread.
    /// There is no answer on the command's path.
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    RetryZfs {
        /// The worktree's own Git directory selects the serving instance.
        git_dir: PathBuf,
        /// A dataset GUID and an attempt number.
        /// The receiver parses both before opening the claim.
        attempt: String,
        /// The whole claim to compare with the file,
        /// including the original time and nonce.
        claim: String,
    },
    /// The rules text of this repository changed (a checkout,
    /// merge or pull of the person's own command);
    /// compile its forbidden-strings rules into the shared cache,
    /// on the service's own time.
    /// Nothing is answered:
    /// the connection is closed after the line is read.
    Warm {
        /// The worktree's own Git directory,
        /// which names the instance that serves it.
        git_dir: PathBuf,
        /// The repository's top level,
        /// whose configuration names the rules files.
        repository: PathBuf,
    },
}

/// What:
///  One sync of a landing,
/// as the client's timing record states it.
/// Why:
///   A landing that made more syncs and one whose syncs met a stalling device look alike in the phases;
/// the record needs what each was for and how long it took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandingSync = { what: string; waited: boolean; ms: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandingSync {
    /// What the sync is for,
    /// as the landing names it:
    /// `built-index`,
    /// `lock-marker`,
    /// `intent-file` and the rest.
    pub what: String,
    /// Whether the landing waited for it,
    /// false for one it handed to the background task.
    pub waited: bool,
    /// How long it took in whole milliseconds,
    /// which is zero for one the landing never waited for.
    pub ms: u64,
}

/// What:
///  What one landing spent and what it held,
/// carried in the answer so the client's record can state it.
/// Why:
///   The landing runs in the resident service,
/// so the commit's own record said nothing about the 13.4 percent of its uncovered time
/// that is the landing and about the commits queued behind it;
/// the journal's `answered` line says both,
/// and the record that explains a slow commit is read on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandingFigures = { lockHoldMs: number; queuedBehind: number; readsMs: number; reads: Record<string, number>; syncs: LandingSync[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LandingFigures {
    /// How long the landing held the index lock,
    /// which is what the commits behind it queued on.
    pub lock_hold_ms: u64,
    /// How many requests were still waiting for their answer when the landing finished,
    /// this batch's own taken out.
    pub queued_behind: u64,
    /// The whole of the residual reads,
    /// of which `reads` names the parts.
    pub reads_ms: u64,
    /// The named reads and their whole milliseconds,
    /// in the order the landing wrote them.
    pub reads: Vec<(String, u64)>,
    /// The parts of the index update and their whole milliseconds,
    /// in the order they ran,
    /// with the refresh made before the lock first.
    /// A service of a release that did not send them leaves the list empty.
    pub index: Vec<(String, u64)>,
    /// Every sync of the landing,
    /// in the order it asked for them.
    pub syncs: Vec<LandingSync>,
}

/// What the service sends.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ServiceMessage {
    /// First line of every connection:
    /// the service's protocol version and the release it was built from.
    /// Services of releases before the field existed send none,
    /// which reads as a release that is not this one.
    Welcome {
        /// The protocol version the service speaks.
        version: u32,
        /// The crate release the service was built from,
        /// or nothing from a release before the field existed.
        release: Option<String>,
    },
    /// A finished shadow the service drew ahead of the asking commit,
    /// which that commit now uses where it stands.
    Drawn {
        /// The tree,
        /// inside the drawn folder of the worktree that asked.
        tree: PathBuf,
    },
    /// The service holds no drawn shadow for the asking commit,
    /// which takes the pool's member or makes its own creation.
    NoShadow,
    /// The request is queued behind others.
    Position {
        /// How many requests stand ahead of this one.
        number: usize,
        /// How many requests are waiting in all.
        of: usize,
    },
    /// The commit is on the branch;
    /// `already` when an earlier request with the same identity landed it.
    /// `landing` states what the landing spent and held,
    /// and a service of a release that did not send it leaves it absent,
    /// which the client's record states as no figures rather than as zeros.
    Landed {
        /// The identity of the request that landed.
        id: String,
        /// The landed commit.
        commit: String,
        /// Whether an earlier request with the same identity landed it.
        already: bool,
        /// What the landing spent and held,
        /// or nothing from a service that does not send it.
        landing: Option<LandingFigures>,
    },
    /// The commit is written and kept,
    /// and a reference lock keeps its branch where it is:
    /// `words` says so,
    /// names the lock and the branch,
    /// and says that the next command that finds the lock gone moves it.
    Held {
        /// The identity of the request.
        id: String,
        /// The commit Git built and kept.
        commit: String,
        /// The sentence saying which reference lock holds the branch.
        words: String,
    },
    /// A named path changed on the branch since the base;
    /// prepare again from `base`.
    RetryPrepare {
        /// The identity of the request that must prepare again.
        id: String,
        /// The base commit to prepare against.
        base: String,
        /// The commits already landed since that base.
        landed: Vec<LandedCapture>,
    },
    /// The request was not landed.
    /// `cause` is the sentence the service can state itself for a refusal whose reason it knows,
    /// such as a record it writes before it lands a request and could not write,
    /// and nothing for a refusal that names only its code.
    /// On the wire it is the `failed` message with the extra field `cause` set,
    /// so a client that does not know the field reads the refusal by its code,
    /// which is a true sentence,
    /// and a service that does not send it leaves a client that knows the field on that same older path:
    /// nothing in the protocol changes for either,
    /// and the version stays.
    Failed {
        /// The identity of the request that failed.
        id: String,
        /// The closed code the client reads.
        code: FailureCode,
        /// A sentence the service can state itself,
        /// or nothing when only the code names the refusal.
        cause: Option<String>,
    },
    /// The landing waits for another program that holds the repository's index:
    /// a line for the person's terminal.
    Waiting {
        /// The line for the person's terminal.
        text: String,
    },
    /// A `waiting` line that also says this client's own request is inside the service's stuck branch write,
    /// so the commit may already be on the branch.
    /// On the wire it is the `waiting` message with the extra field `inside_write` set to true,
    /// so a client
    ///  that does not know the field reads it as the `waiting` line it is (a notice,
    /// and the blocker its error names),
    /// and a service that does not send it leaves a client that does on its older path:
    /// nothing in the protocol changes for either,
    /// and the version stays.
    InsideWrite {
        /// The line saying this request is inside the service's stuck branch write.
        text: String,
    },
    /// The request of this identity was withdrawn at the client's asking and will never land.
    Withdrawn {
        /// The identity of the withdrawn request.
        id: String,
    },
    /// Who held the index when the wait ran out,
    /// in words that fit "... is using this repository's index".
    Holder {
        /// The words naming who held the index.
        who: String,
    },
    /// The service is alive and the request is still waiting for its answer:
    /// sent on a fixed beat while a request is queued
    ///  or landing,
    /// so the client can tell a working service from a stopped one and end the wait on silence.
    Heartbeat,
}

/// Reads one required text field of a message object.
pub fn field<'a>(
    value: &'a Value,
    name: &str,
) -> Result<&'a str, String> {
    return match value.get(name).and_then(Value::as_str) {
        Some(text) => Ok(text),
        None => Err(format!("field {name} is missing or not text")),
    };
}

/// Whether `text` is a full object name in hexadecimal (40 or 64 digits).
pub fn is_object_name(text: &str) -> bool {
    return (text.len() == 40 || text.len() == 64)
        && text.as_bytes().iter().all(u8::is_ascii_hexdigit);
}

/// What:
///  Whether one part of a repository-relative path is a plain name:
/// not empty,
/// not `.`,
/// `..` or `.git`.
/// Why:
///  `is_plain_path` checks every part,
/// so no path can leave the repository or reach Git's own directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPlainPart = (part: Uint8Array) => part.length > 0 && !['.', '..', '.git'].includes(text(part));
/// ```
fn is_plain_part(part: &[u8]) -> bool {
    return !part.is_empty() && part != b"." && part != b".." && part != b".git";
}
/// Tests whether one byte may name a commit scratch tree identity.
use crate::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::is_identity_byte;

/// What:
///  Whether one component of a directory path is a normal step:
/// not `..` and not `.`.
/// Why:
///  `is_scratch_path` refuses a Git directory that climbs or stands still.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPlainComponent = (part: string) => part !== '..' && part !== '.';
/// ```
fn is_plain_component(part: std::path::Component<'_>) -> bool {
    return !matches!(
        part,
        std::path::Component::ParentDir | std::path::Component::CurDir
    );
}

/// Whether a byte separates the parts of a repository-relative path.
fn is_a_separator(byte: &u8) -> bool {
    return *byte == b'/';
}

/// Whether `path` is a plain repository-relative path:
/// no leading slash,
/// no empty,
/// `.` or `..` part,
/// no NUL or newline.
/// Why:
///  The bytes are checked rather than their text,
/// so a name that is not text is a name like any other and no name is judged by a spelling of it.
pub fn is_plain_path(path: &Path) -> bool {
    let bytes: &[u8] = paths_as_exact_bytes::path_bytes_of(path);
    return !bytes.is_empty()
        && !bytes.starts_with(b"/")
        && !bytes.contains(&b'\0')
        && !bytes.contains(&b'\n')
        && bytes.split(is_a_separator).all(is_plain_part);
}

/// The name prefix of a commit's scratch directory,
/// which the foundation module that names everything this program keeps on disk holds.
pub const SCRATCH_PREFIX: &str = SERVICE_SCRATCH_PREFIX;

/// What:
///  Whether `path` is the scratch directory of a commit in the worktree whose own Git directory is `git_dir`.
/// Why:
///   The service removes whatever a client names when the client's connection closes,
/// so the name must be one only the wrapper makes (the prefix and an identity of letters,
/// digits and dashes) and the place must be directly inside the
///  repository scratch directory of the worktree's Git directory,
/// or directly inside that Git directory as releases before this one made it,
/// with no relative part that could lead elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isScratchPath(path, gitDir)
/// ```
/// What:
///  Whether one byte cannot be part of a reference name the service is told.
/// Why:
///   The name travels in one line of the protocol,
/// so a NUL,
/// a line feed or a space would end it early and name another ref.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endsARefName = (byte: number) => byte === 0 || byte === 10 || byte === 32
/// ```
pub fn ends_a_ref_name(byte: &u8) -> bool {
    return [0_u8, b'\n', b' '].contains(byte);
}

/// Whether `path` is a commit scratch directory in `git_dir` or in its repository scratch folder.
pub fn is_scratch_path(
    path: &Path,
    git_dir: &Path,
) -> bool {
    let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    let identity: &str = name.strip_prefix(SCRATCH_PREFIX).unwrap_or("");
    // Where this release makes the tree: the repository scratch directory, which the sweep of a later command also covers.
    let swept: PathBuf = common_directory_of(git_dir).join(REPOSITORY_SCRATCH.current);
    let parent: Option<&Path> = path.parent();
    return git_dir.is_absolute()
        && (parent == Some(git_dir) || parent == Some(swept.as_path()))
        && !identity.is_empty()
        && identity.as_bytes().iter().all(is_identity_byte)
        && git_dir.components().all(is_plain_component)
        && !path.to_string_lossy().contains('\0');
}
