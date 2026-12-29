//! What:
//!  Test-only phase markers of the isolated merge,
//! of a commit headed for the service and of the pruning of the references the wrapper keeps commits on,
//! for crash and interleaving suites.
//!  An explicit environment variable arms one marker:
//!  `CLI_GIT_TEST_ONLY_PHASE_SIGNAL=<phase>:kill` ends the process with `SIGKILL` at the phase,
//!  `<phase>:kill:<directory>` writes `<directory>/<phase>.reached` first,
//!  and `<phase>:pause:<directory>` writes that marker and waits until `<directory>/<phase>.release` exists.
//!  A repeatable phase numbers its files by occurrence:
//! `<phase>-<n>.reached`.
//! Why:
//!  Crash suites need a deterministic point to kill the wrapper.
//!  The marker's call stands in the release executable
//!  and the read of the variable does not:
//!  `waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature
//!  (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`),
//!  and a malformed value fails the invocation at every phase it reaches instead of being ignored.
//!  So a release build holds no read of the variable at all,
//!  and only a build made for a control can arm a marker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await reachTransactionPhase({ phase: 'merge-applied' });
//! ```

/// Diagnostic output to standard error when a marker fires.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// Strict JSON string quoting for the refusal message,
/// as `JSON.stringify` writes it.
use serde_json::to_string as json_string;
/// `OsStr` is borrowed operating-system text,
/// and `Path`/`PathBuf` are filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// Environment variable arming one phase marker.
pub const PHASE_SIGNAL_VARIABLE: &str = "CLI_GIT_TEST_ONLY_PHASE_SIGNAL";

/// Poll interval while paused.
const RELEASE_POLL: Duration = Duration::from_millis(20);

/// The longest a test marker's wait for its release file lasts:
///  the call that waits stands in the release executable
///  and the read of the variable does not
///  (`waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature),
///  so no release build ever waits here.
/// Five minutes is the longest any test may run (`.config/nextest.toml`:
/// a test is stopped after `slow-timeout` 60 s times `terminate-after` 5),
/// so the marker never outlives the control that armed it.
pub const PHASE_PATIENCE: Duration = Duration::from_secs(5 * 60);

/// What:
///  One phase a marker can name.
/// Why:
///   The isolated merge reaches most of them,
///  and a commit headed for the service the six between its staging and its capture;
/// the phases of the landing
///  that the commit service replaced (`capture-locked` to `index-installed`,
/// `race-lost`) are gone,
/// and a value naming one is refused like any unknown phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestPhase = 'merge-stop-prepared' | 'merge-stop-claimed' | 'merge-stop-locked' | 'merge-stop-made' | 'merge-stop-before-index' | 'merge-stop-after-index' | 'merge-carried' | 'merge-intent' | 'merge-clear-index' | 'merge-clear-file' | 'merge-cleared' | 'merge-applied' | 'merge-carry-index' | 'merge-carry-file' | 'merge-carried-back' | 'service-staged' | 'service-changed-paths-read' | 'service-tree-read' | 'service-prepared' | 'service-sent-back';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    /// A merge to be stopped beside staged files wrote its private Git directory and has not claimed the name.
    MergeStopPrepared,
    /// It claimed the name and has not taken the index lock.
    MergeStopClaimed,
    /// It holds the index lock and has not started Git.
    MergeStopLocked,
    /// Git made a stopped merge beside staged files in a private Git directory,
    /// and the worktree's own index and state files are still as they were.
    MergeStopMade,
    /// The index holding that stopped merge is built and not yet in place.
    MergeStopBeforeIndex,
    /// The index holds that stopped merge,
    /// and no state file of it,
    /// `MERGE_HEAD` included,
    /// is in place.
    MergeStopAfterIndex,
    /// An isolated merge wrote its intent record,
    /// and the bytes of the person's own work in its paths are objects on a ref of their own,
    /// and no byte of the checkout has changed.
    MergeCarried,
    /// The index records of one clear are written,
    /// and no worktree file of that clear yet.
    /// Why:
    ///   A control needs the instant after the index moved and before the first file does.
    MergeClearIndex,
    /// One worktree file of a clear is written;
    /// repeatable,
    /// numbered by occurrence.
    MergeClearFile,
    /// The paths that held the person's own work are back to the branch's content,
    /// so Git's own update of the checkout can take them.
    MergeCleared,
    /// An isolated merge wrote its intent record and has not yet asked the checkout to be updated.
    MergeIntent,
    /// The checkout was updated and the branch moved for an isolated merge,
    /// whose intent record is still on disk.
    MergeApplied,
    /// A native merge waited for the index lock and has not yet started Git.
    /// Why:
    ///  A control takes the index lock in the window between the wait's end and Git's start.
    MergeBeforeNativeGit,
    /// A native merge's Git was refused for the index lock and the wrapper has not yet read the state before a rerun.
    /// Why:
    ///  A control lands a commit that changes HEAD and the index between Git's refusal and the state read.
    MergeBeforeRetryStateRead,
    /// The index records of one carry back are written,
    /// and no worktree file of that carry yet.
    /// Why:
    ///   The person's two layers are written in one step of the index and one file at a time after it,
    /// so a control needs the instant between them.
    MergeCarryIndex,
    /// One carried worktree file is written;
    /// repeatable,
    /// numbered by occurrence.
    MergeCarryFile,
    /// The person's own work is merged with the merge and written back to the index and the worktree,
    /// and the record of the merge is still on disk.
    MergeCarriedBack,
    /// A commit was handed a finished shadow,
    /// its own question of that tree named nothing to refuse,
    /// and it has not yet written into it.
    /// Why:
    ///   A tree that goes between the question and the first write decides whether the commit lands in it or in a tree
    ///  of its own,
    /// and nothing else in a commit can be held at that instant (`shadow_create.rs`,
    ///  `take_or_create_shadow`).
    ShadowHanded,
    /// A commit's shadow is built,
    /// with the ref store of this attempt written into it,
    /// and Git has not yet run in it;
    /// repeatable,
    /// numbered by occurrence (a commit that builds again reaches it again).
    /// Why:
    ///   A tree that goes while Git builds in it is the one loss only a second build answers
    ///  (`service_native.rs`,
    ///  `build_with_git`),
    ///  and no other instant of a commit lets a control place that loss.
    ShadowBuilt,
    /// A commit headed for the service has staged its content in a private index and has not yet read it back for the
    ///  policies;
    /// repeatable,
    /// numbered by occurrence (a commit prepared again reaches it again).
    ServiceStaged,
    /// A commit headed for the service is about to list the paths its private index changes against the base,
    /// and nothing of that listing is read yet;
    /// repeatable,
    /// numbered by occurrence.
    /// Why:
    ///   That list is what the service builds the commit from,
    ///   so a control needs the instant between the preparation's presence question and this read.
    ServiceChangedPathsRead,
    /// A commit headed for the service is about to write the tree it lands from its private index,
    /// and no tree has been read from that copy yet;
    /// repeatable,
    /// numbered by occurrence.
    /// Why:
    ///   An amendment takes its whole tree from that copy,
    ///   so a control needs the instant before that read.
    ServiceTreeRead,
    /// A commit headed for the service is about to hand its private index to real `git commit` in the shadow,
    /// and that child has not started;
    /// repeatable,
    /// numbered by occurrence.
    /// Why:
    ///   Real Git reads that copy itself,
    ///   so a control needs the instant before it opens it.
    ServiceBuildStart,
    /// A commit headed for the service is fully prepared and has not yet been sent;
    /// repeatable,
    /// numbered by occurrence.
    ServicePrepared,
    /// A commit kept its commit in the shadow and has not yet read it back;
    /// repeatable,
    /// numbered by occurrence (a commit that builds again reaches it again).
    /// Why:
    ///   A tree that goes here takes the ref that names the commit Git made,
    ///  so the read-back can only answer with its failure (`service_native.rs`,
    ///  `build_with_git`),
    ///  and no other instant of a commit lets a control place that loss.
    ShadowReadable,
    /// A pass over the kept references has listed them and removed none yet;
    /// repeatable,
    /// numbered by occurrence.
    /// Why:
    ///   What a pass does with a reference another command writes is a matter of order,
    ///  so a control has to act at the one instant between the listing and the removals.
    KeptReferencesListed,
    /// The service answered that this attempt did not land the commit,
    /// and the command has not yet read the private index of that attempt to capture its change for the rebuild;
    /// repeatable,
    /// numbered by occurrence.
    /// Why:
    ///   A tree the service removes under that read is the one race of the retry,
    /// so a control needs the instant between the answer and the read.
    ServiceSentBack,
    /// A command that moved a branch wrote the push record of that move,
    /// and has not yet asked the service whether it can be reached or woken it with the programs its push must run with.
    /// Why:
    ///   A running service can claim the record in that window,
    ///   which is the one instant a control of the programs a moved branch's push needs has to stand in
    ///   (`push_record_waiting_for_its_programs.rs`).
    PushRecordWritten,
    /// A merge saved for a later finish has its saved record written and synced,
    /// and the record it wrote before the save is still there.
    /// Why:
    ///  A control kills a command between the two records.
    MergeSavedRecordWritten,
    /// The pass over saved merges made one merge again and has not yet written its record.
    /// Why:
    ///  A control holds two commands here and lets both try one saved merge at once.
    MergeSavedMadeAgainMade,
    /// A recovery has read the merge records and judged their owners,
    /// and has settled none of them.
    /// Why:
    ///  A control holds two commands here and lets both finish one saved merge at once.
    MergeRecoveryPlanned,
    /// A settle with nothing of its merge installed found the index lock held by a live Git command,
    /// and has not yet looked again for that lock to go.
    /// Why:
    ///  A control holds two commands on one saved merge here and releases the brief live Git lock before
    ///  the first looks again.
    MergeRecoveryLockSeen,
    /// A settle that finishes a merge from its record wrote the merge's index entries and files,
    /// and has not yet moved the branch.
    /// Why:
    ///  A control runs a second command while the first stands here.
    MergeRecoveryInstalled,
    /// A settle owes the push of a merge it put on its branch in a push record,
    /// and has not yet removed the merge's record.
    /// Why:
    ///  A control kills a command between the two records and asks which of them still owes the push.
    MergePushOwed,
    /// A merge's record was removed once its branch had moved.
    /// Why:
    ///  A control kills a command here and asks what still owes the push.
    MergeRecordRemoved,
    /// The clone-mount handler finished unmounting a clone,
    /// and has not yet seen whether the slot folder is the one its record names or ended that record;
    /// repeatable,
    /// numbered by occurrence.
    /// Why:
    ///  A control needs the state between the unmount and the end of the record,
    ///  where a kill leaves a record the next command settles and a folder replaced by the account must still be refused.
    ZfsSlotRecordBeforeEnd,
    /// The origin snapshot mount reconcile read a record and has not yet taken its slot's claim.
    /// Why:
    ///  A control changes the record here to prove the reconcile reads it again under the claim.
    OriginSnapshotBeforeClaim,
    /// The origin snapshot mount reconcile holds a slot's claim and has not yet acted on its record.
    /// Why:
    ///  A control holds one pass here to prove the event pass takes the same slot's claim and does not act beside it.
    OriginSnapshotBeforeAct,
    /// A plain worktree removal wrote its records and has not yet renamed the folder aside.
    PlainRemovalRecorded,
    /// A plain worktree removal renamed the folder aside and has not yet finished its registration.
    PlainRemovalRenamed,
    /// The service is about to delete a renamed plain worktree folder.
    PlainRemovalDeleting,
}

/// Every phase in the order a command reaches them,
/// which the refusal message lists.
pub const TRANSACTION_TEST_PHASES: &[Phase] = &[
    Phase::MergeStopPrepared,
    Phase::MergeStopClaimed,
    Phase::MergeStopLocked,
    Phase::MergeStopMade,
    Phase::MergeStopBeforeIndex,
    Phase::MergeStopAfterIndex,
    Phase::MergeCarried,
    Phase::MergeIntent,
    Phase::MergeClearIndex,
    Phase::MergeClearFile,
    Phase::MergeCleared,
    Phase::MergeApplied,
    Phase::MergeBeforeNativeGit,
    Phase::MergeBeforeRetryStateRead,
    Phase::MergeSavedRecordWritten,
    Phase::MergeSavedMadeAgainMade,
    Phase::MergeRecoveryPlanned,
    Phase::MergeRecoveryLockSeen,
    Phase::MergeRecoveryInstalled,
    Phase::PushRecordWritten,
    Phase::MergePushOwed,
    Phase::MergeRecordRemoved,
    Phase::MergeCarryIndex,
    Phase::MergeCarryFile,
    Phase::MergeCarriedBack,
    Phase::ServiceStaged,
    Phase::ServiceChangedPathsRead,
    Phase::ServiceTreeRead,
    Phase::ShadowHanded,
    Phase::ShadowBuilt,
    Phase::ServiceBuildStart,
    Phase::ShadowReadable,
    Phase::ServicePrepared,
    Phase::ServiceSentBack,
    Phase::KeptReferencesListed,
    Phase::ZfsSlotRecordBeforeEnd,
    Phase::OriginSnapshotBeforeClaim,
    Phase::OriginSnapshotBeforeAct,
    Phase::PlainRemovalRecorded,
    Phase::PlainRemovalRenamed,
    Phase::PlainRemovalDeleting,
];

/// Phase names in the order a command reaches them.
impl Phase {
    /// What:
    ///  The phase's name as the marker variable spells it.
    /// Why:
    ///   Marker files and the refusal message use these names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// phase // 'merge-intent'
    /// ```
    pub fn name(self) -> &'static str {
        match self {
            Phase::MergeStopPrepared => return "merge-stop-prepared",
            Phase::MergeStopClaimed => return "merge-stop-claimed",
            Phase::MergeStopLocked => return "merge-stop-locked",
            Phase::MergeStopMade => return "merge-stop-made",
            Phase::MergeStopBeforeIndex => return "merge-stop-before-index",
            Phase::MergeStopAfterIndex => return "merge-stop-after-index",
            Phase::MergeCarried => return "merge-carried",
            Phase::MergeClearIndex => return "merge-clear-index",
            Phase::MergeClearFile => return "merge-clear-file",
            Phase::MergeCleared => return "merge-cleared",
            Phase::MergeIntent => return "merge-intent",
            Phase::MergeCarryIndex => return "merge-carry-index",
            Phase::MergeCarryFile => return "merge-carry-file",
            Phase::MergeCarriedBack => return "merge-carried-back",
            Phase::MergeApplied => return "merge-applied",
            Phase::MergeBeforeNativeGit => return "merge-before-native-git",
            Phase::MergeBeforeRetryStateRead => return "merge-before-retry-state-read",
            Phase::ServiceStaged => return "service-staged",
            Phase::ShadowHanded => return "shadow-handed",
            Phase::ShadowBuilt => return "shadow-built",
            Phase::ShadowReadable => return "shadow-readable",
            Phase::ServiceChangedPathsRead => return "service-changed-paths-read",
            Phase::ServiceTreeRead => return "service-tree-read",
            Phase::ServiceBuildStart => return "service-build-start",
            Phase::ServicePrepared => return "service-prepared",
            Phase::ServiceSentBack => return "service-sent-back",
            Phase::MergeSavedRecordWritten => return "merge-saved-record-written",
            Phase::MergeSavedMadeAgainMade => return "merge-saved-made-again-made",
            Phase::MergeRecoveryPlanned => return "merge-recovery-planned",
            Phase::MergeRecoveryLockSeen => return "merge-recovery-lock-seen",
            Phase::MergeRecoveryInstalled => return "merge-recovery-installed",
            Phase::PushRecordWritten => return "push-record-written",
            Phase::MergePushOwed => return "merge-push-owed",
            Phase::MergeRecordRemoved => return "merge-record-removed",
            Phase::KeptReferencesListed => return "kept-references-listed",
            Phase::ZfsSlotRecordBeforeEnd => return "zfs-slot-record-before-end",
            Phase::OriginSnapshotBeforeClaim => return "origin-snapshot-before-claim",
            Phase::OriginSnapshotBeforeAct => return "origin-snapshot-before-act",
            Phase::PlainRemovalRecorded => return "plain-removal-recorded",
            Phase::PlainRemovalRenamed => return "plain-removal-renamed",
            Phase::PlainRemovalDeleting => return "plain-removal-deleting",
        }
    }
}

/// What:
///  What a marker does at its phase.
/// Why:
///   `kill` ends the process;
/// `pause` hands control to the test until the release file exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// action: 'kill' | 'pause'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhaseAction {
    /// Ends the process with `SIGKILL`.
    Kill,
    /// Waits for the release file.
    Pause,
}

/// What:
///  One parsed marker.
/// Why:
///   Parsing happens at every phase reached,
/// so a malformed value fails wherever it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PhaseSignal = { phase: TransactionTestPhase; action: 'kill' | 'pause'; directory?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhaseSignal {
    /// Armed phase.
    pub phase: Phase,
    /// What happens at the phase.
    pub action: PhaseAction,
    /// Marker directory;
    /// required for `pause`,
    /// absent or empty otherwise.
    pub directory: Option<PathBuf>,
}

/// What:
///  The marker variable is malformed.
/// Why:
///   The invocation fails with this text instead of ignoring the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new TestPhaseSignalError(value)
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PhaseSignalError {
    /// The rejected value,
    /// as read.
    pub value: String,
}

/// Message text naming the variable,
/// the quoted value and the accepted forms.
impl std::fmt::Display for PhaseSignalError {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // A value that cannot be quoted as JSON text is shown in Rust's debug quoting.
        let quoted: String = match json_string(self.value.as_str()) {
            Ok(text) => text,
            Err(_unquotable) => format!("{:?}", self.value),
        };
        let mut phases: Vec<&str> = Vec::new();
        for phase in TRANSACTION_TEST_PHASES.iter() {
            phases.push(phase.name());
        }
        return write!(
            formatter,
            "{PHASE_SIGNAL_VARIABLE}={quoted} is not <phase>:kill[:<absolute directory>] or <phase>:pause:<absolute directory> with a phase among {}.",
            phases.join(", ")
        );
    }
}

/// Error type of the marker reach.
impl std::error::Error for PhaseSignalError {}

/// What:
///  Why a reached phase could not be completed.
/// Why:
///   A malformed value and a failed marker write are both fatal to the invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// TestPhaseSignalError | NodeJS.ErrnoException
/// ```
#[derive(Debug)]
pub enum PhaseMarkerError {
    /// The marker variable is malformed.
    Malformed(PhaseSignalError),
    /// Writing the reached marker or polling the release file failed.
    Io(std::io::Error),
}

/// Message text of either failure.
impl std::fmt::Display for PhaseMarkerError {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            PhaseMarkerError::Malformed(error) => return write!(formatter, "{error}"),
            PhaseMarkerError::Io(error) => {
                return write!(formatter, "transaction phase marker failed: {error}");
            }
        }
    }
}

/// Error type of the marker reach.
impl std::error::Error for PhaseMarkerError {}

/// What:
///  An operating-system string as text,
/// with bytes that are not valid text replaced.
/// Why:
///  `reach_transaction_phase` reads the marker variable with it,
/// so an odd byte reaches the parser as a replacement character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lossyText = (text: Buffer): string => text.toString('utf8');
/// ```
fn lossy_text(text: std::ffi::OsString) -> String {
    return text.to_string_lossy().into_owned();
}

/// What:
///  The refusal for a marker value that does not parse,
/// carrying the value as read.
/// Why:
///  `parse_phase_signal` refuses at several points,
/// and each refusal is the same error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalOf = (value: string) => new PhaseSignalError(value);
/// ```
fn refusal_of(value: &str) -> PhaseSignalError {
    return PhaseSignalError {
        value: value.to_string(),
    };
}

/// What:
///  Parse one or more markers separated by a line feed.
/// Why:
///  A control can arm two phases in one command so one run reaches both gates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parsePhaseSignals('phase-one:pause:/dir\nphase-two:pause:/dir');
/// ```
fn parse_phase_signals(value: &str) -> Result<Vec<PhaseSignal>, PhaseSignalError> {
    let mut signals: Vec<PhaseSignal> = Vec::new();
    for part in value.split('\n') {
        signals.push(parse_phase_signal(part)?);
    }
    return Ok(signals);
}

/// What:
///  Parses one marker line.
/// Why:
///   The phase must match exactly,
/// the action must be `kill` or `pause`,
///  a pause needs a directory,
/// and a directory must be absolute.
///  An empty directory after `kill` counts as no directory,
/// as the incumbent's parser reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parsePhaseSignal(value);
/// ```
pub fn parse_phase_signal(value: &str) -> Result<PhaseSignal, PhaseSignalError> {
    let Some(phase_end) = value.find(':') else {
        return Err(refusal_of(value));
    };
    let rest: &str = &value[phase_end + 1..];
    let (action_text, directory_text) = match rest.find(':') {
        Some(action_end) => (&rest[..action_end], &rest[action_end + 1..]),
        None => (rest, ""),
    };
    // The first phase whose name is the text before the first colon.
    let mut found: Option<Phase> = None;
    for candidate in TRANSACTION_TEST_PHASES.iter().copied() {
        if candidate.name() == &value[..phase_end] {
            found = Some(candidate);
            break;
        }
    }
    let Some(phase) = found else {
        return Err(refusal_of(value));
    };
    let action: PhaseAction = match action_text {
        "kill" => PhaseAction::Kill,
        "pause" => PhaseAction::Pause,
        _ => return Err(refusal_of(value)),
    };
    if (action == PhaseAction::Pause && directory_text.is_empty())
        || (!directory_text.is_empty() && !Path::new(directory_text).is_absolute())
    {
        return Err(refusal_of(value));
    }
    return Ok(PhaseSignal {
        phase,
        action,
        directory: if directory_text.is_empty() {
            None
        } else {
            Some(PathBuf::from(directory_text))
        },
    });
}

/// What:
///  Ends the process with `SIGKILL`,
/// the signal no handler can catch.
/// Why:
///   A crash suite needs the process to die with no cleanup,
/// as a power loss would leave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGKILL');
/// ```
#[cfg(unix)]
fn kill_self() -> ! {
    // SAFETY: `getpid` and `kill` take no pointers, and signalling this process with `SIGKILL` cannot return.
    unsafe {
        libc::kill(libc::getpid(), libc::SIGKILL);
    }
    std::process::abort()
}

/// What:
///  Ends the process at once on platforms without `SIGKILL`,
/// running no cleanup.
/// Why:
///   The marker must not run destructors,
/// as an uncatchable kill would not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGKILL');
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
fn kill_self() -> ! {
    std::process::exit(137)
}

/// What:
///  Waits until the release file exists,
/// polling every 20 milliseconds,
/// and gives up with an error when the directory the test named for its markers is gone.
/// Why:
///   A paused phase lets a test inspect the repository before the transaction continues.
/// The directory is the test's fixture,
///  which a test removes as it ends,
/// however it ended;
/// once it is gone nobody can write the release file,
/// and a process that went on polling would run for ever in a directory that no longer exists.
/// The wait watches the fixture first,
/// and a clock second:
/// the patience is the longest a test may run,
/// so a slow host never cuts a pause short and a pause never outlives its test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) {
///   if (await exists(release)) return;
///   if (!(await exists(directory))) throw new Error('the directory of the pause is gone');
///   await wait(20);
/// }
/// ```
///
/// # Errors
/// An I/O error of kind `NotFound` when the directory of the pause no longer exists.
fn await_release(
    directory: &Path,
    release: &Path,
) -> Result<(), PhaseMarkerError> {
    return await_release_within(directory, release, PHASE_PATIENCE);
}

/// `await_release` that gives up with an error of kind `TimedOut` after `patience`:
/// the owner's rule is that nothing waits for ever
///  (2026-11-03),
/// and a control that armed a pause and then died leaves a directory that still exists.
///
/// # Errors
/// As `await_release`,
/// and `TimedOut` when the release file did not come in time.
fn await_release_within(
    directory: &Path,
    release: &Path,
    patience: Duration,
) -> Result<(), PhaseMarkerError> {
    let began: std::time::Instant = std::time::Instant::now();
    while !release.exists() {
        if began.elapsed() >= patience {
            return Err(PhaseMarkerError::Io(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "nothing released the pause in {} within {} seconds",
                    directory.display(),
                    patience.as_secs()
                ),
            )));
        }
        if !directory.exists() {
            return Err(PhaseMarkerError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!(
                    "the directory {} of the pause is gone, so nothing can release it",
                    directory.display()
                ),
            )));
        }
        std::thread::sleep(RELEASE_POLL);
    }
    return Ok(());
}

/// What:
///  Reaches one phase with the marker variable's value,
/// killing or pausing when it is armed for this phase.
/// Why:
///   Tests pass the value directly;
/// the production entry reads the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reachTransactionPhase({ phase, occurrence, environment });
/// ```
pub(crate) fn reach_with_value(
    value: Option<&str>,
    phase: Phase,
    occurrence: Option<u64>,
) -> Result<(), PhaseMarkerError> {
    // An empty value arms nothing.
    let armed: &str = match value {
        Some(text) if !text.is_empty() => text,
        _ => return Ok(()),
    };
    let signals: Vec<PhaseSignal> =
        parse_phase_signals(armed).map_err(PhaseMarkerError::Malformed)?;
    let Some(signal) = signals
        .into_iter()
        .find(|signal| return signal.phase == phase)
    else {
        return Ok(());
    };
    let stem: String = match occurrence {
        Some(number) => format!("{}-{number}", phase.name()),
        None => phase.name().to_string(),
    };
    warn(
        "transactionPhase",
        &format!(
            "{PHASE_SIGNAL_VARIABLE} reached {stem}: {:?}",
            signal.action
        ),
    );
    if let Some(directory) = signal.directory.as_deref() {
        std::fs::write(
            directory.join(format!("{stem}.reached")),
            std::process::id().to_string(),
        )
        .map_err(PhaseMarkerError::Io)?;
    }
    match signal.action {
        PhaseAction::Kill => kill_self(),
        PhaseAction::Pause => {
            let directory: &Path = signal.directory.as_deref().unwrap_or(Path::new(""));
            return await_release(directory, &directory.join(format!("{stem}.release")));
        }
    }
}

/// What:
///  Reaches one phase,
/// reading the marker variable from the process environment.
/// Why:
///   A command calls this at each marked phase;
/// an unset variable costs one environment lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reachTransactionPhase({ phase: 'merge-intent' });
/// ```
pub fn reach_transaction_phase(
    phase: Phase,
    occurrence: Option<u64>,
) -> Result<(), PhaseMarkerError> {
    // The marker a control armed, which a release build never reads.
    let value: Option<String> =
        crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(PHASE_SIGNAL_VARIABLE).map(lossy_text);
    return reach_with_value(value.as_deref(), phase, occurrence);
}

/// Phase marker controls stay out of the production code path.
#[cfg(test)]
#[path = "phase_markers_for_crash_tests_tests.rs"]
mod tests;
// A harmless comment for the changed-source try check.
