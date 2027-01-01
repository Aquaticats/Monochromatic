//! What:
//!  Argument vectors built around wrapper controls,
//!  and the invariants of removing them and of the refusal frontier behind them.
//! Why:
//!  A wrapper control must leave the arguments only where it is an option of its own,
//!      never as a message,
//!  a value or a path,
//!  and what it asked for must be recorded.
//!      Behind the removal,
//!  a commit,
//!  a publishing push,
//!  an unchecked `git add` and a worktree creation from a linked worktree must never be forwarded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkControlRemoval(controlArguments(data)); checkFrontier(controlArguments(data), data[0]);
//! ```

/// What:
///  `use` brings names from other files into this file;
///  `crate::` is this package and `git_policy_cli::` is the wrapper under test.
/// Why:
///   The checks call the subject's public functions and compare with tables restated here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stripWrapperControls } from 'git-policy-cli';
/// ```
use crate::control_tables::{
    TABLE_COMMANDS,
    VALUELESS_TOKENS,
    control_tokens,
};
use git_policy_cli::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::{
    CandidateError,
    CandidateFailure,
};
use git_policy_cli::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PreparedCandidates,
};
use git_policy_cli::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_commit::parse_commit_region;
/// The record of the step a run is inside,
///  which no fixture of this package is,
///  so it names no folder.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The record of one tool cache directory the policy may exempt,
///  which the shipped checks take as their allowed worktree directories.
use git_policy_cli::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use git_policy_cli::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalOutcome,
    global_layout,
};
/// The production conversion of raw bytes to an argument,
/// so the generators feed the code under test the same way.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes as argument;
use git_policy_cli::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
use git_policy_cli::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    POLICY_REGISTRY,
    PolicyId,
};
use git_policy_cli::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Which index marks a form writes over,
///  which the question about the work no status names is asked with,
///  re-exported by the module that publishes that question so a provider outside the crate can name it.
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::MarksTheFormWritesOver;
/// How one form resolves the revision word it carries.
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TreeWordForm;
/// What one abort form would discard besides the operation's own state.
use git_policy_cli::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{AbortDiscard, ApartFromTheMerge, DiscardBaseline};
use git_policy_cli::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// One entry that stood outside the worktree at a written place.
use git_policy_cli::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry;
/// The operation a guarded form ends,
/// and the commit a skip writes back.
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_abort_operation::{
    AbortOperation,
    OperationEnd,
    SKIP_RESTORES,
    ended_operation,
};
/// The answer one `git add` selection question gives.
use git_policy_cli::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::StagedSelection;
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::IndexVsHead;
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_a_merge_or_rebase_in_progress::SequencerState;
/// The guarded form whose abort or skip the lifecycle judges.
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use git_policy_cli::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::DirtyScope;
/// The subject's record of the directory a command was started in,
///  which its shipped checks take as its fifth argument.
use git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// The two shapes the questions about the work no status names answer with.
use git_policy_cli::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    SubmoduleWork,
    WorkNoStatusNames,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use git_policy_cli::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    WorktreeIdentity,
    common_directory,
};
use git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does::run_wrapped_command;
/// The shape every ending of the wrapped command's lifecycle answers with.
use git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does_the_endings::WrappedOutcome;
use git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    ControlMeaning,
    Controls,
    control_meaning,
    is_escaped,
    no_controls,
};
use git_policy_cli::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    strip_wrapper_controls,
};
/// What:
///  `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
///       Sibling the reader might expect:
///  `&str`/`String`,
///  which must be valid UTF-8.
/// Why:
///   Git arguments are arbitrary bytes and are compared without decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// `size_of` is the width of the mode's own type,
/// in bytes.
use std::mem::size_of;
/// `PathBuf` is an owned filesystem path of raw bytes.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The spelling of the `git commit` hatch,
///  restated here.
///  `&[u8]` is a borrowed byte string baked into the program.
/// Why:
///   It is the only wrapper token outside the general control table,
///  and restating it keeps the check independent of the subject's constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_HATCH = '--no-enforce-only';
/// ```
const COMMIT_HATCH: &[u8] = b"--no-enforce-only";

/// The longest generated argument list,
///  matching the other generators of this package.
pub const MAX_CONTROL_ARGUMENTS: usize = 48;

/// What:
///  The byte that ends the option part of a separated argument list.
/// Why:
///   One fixed value lets the fuzzer place the `--` separator wherever it likes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEPARATOR_MARK = 0xff;
/// ```
pub const SEPARATOR_MARK: u8 = 0xff;

/// What:
///  Map each fuzz byte to one token of the control table.
///  `Vec<OsString>` is the owned argument list.
/// Why:
///   Random bytes almost never spell a control;
///  drawing whole tokens lets the fuzzer place controls,
///  hatches,
///  values and separators in every order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlArguments = (data: Uint8Array) => [...data].slice(0, 48).map(b => CONTROL_TOKENS[b % CONTROL_TOKENS.length]);
/// ```
pub fn control_arguments(data: &[u8]) -> Vec<OsString> {
    // `Vec::<OsString>::new()` is an empty owned list; `mut` allows pushing.
    let mut result: Vec<OsString> = Vec::<OsString>::new();
    // `for byte in data` borrows each byte; `*byte` reads it.
    for byte in data {
        if result.len() == MAX_CONTROL_ARGUMENTS {
            break;
        }
        // `usize::from` widens the byte to an index; `%` wraps it into the table.
        let tokens = control_tokens();
        result.push(argument(
            tokens[usize::from(*byte) % tokens.len()].as_slice(),
        ));
    }
    return result;
}

/// What:
///  Build `<command> <valueless options...> -- <any tokens...>` and say where the `--` sits.
///  `Option<(Vec<OsString>, usize)>` is "the list and the separator's index,
///  or nothing" for empty input.
/// Why:
///   When no token before `--` takes a separate value,
///  the `--` is certainly Git's separator,
///  so everything from it on is paths and must survive untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function separatedArguments(data: Uint8Array): { args: string[]; separator: number } | undefined;
/// ```
pub fn separated_arguments(data: &[u8]) -> Option<(Vec<OsString>, usize)> {
    // `let Some((first, rest)) = ... else` splits off the first byte or returns for empty input.
    let Some((first, rest)) = data.split_first() else {
        // `None` is the "absent" case of `Option`.
        return None;
    };
    let mut result: Vec<OsString> = vec![argument(
        TABLE_COMMANDS[usize::from(*first) % TABLE_COMMANDS.len()],
    )];
    // `None` until the mark is met; then `Some(index of the separator)`.
    let mut separator: Option<usize> = None;
    for byte in rest {
        if result.len() == MAX_CONTROL_ARGUMENTS {
            break;
        }
        // `match` on "already separated or not".
        match separator {
            Some(_) => {
                let tokens = control_tokens();
                result.push(argument(
                    tokens[usize::from(*byte) % tokens.len()].as_slice(),
                ));
            }
            None => {
                if *byte == SEPARATOR_MARK {
                    // `Some(x)` is the "present" case.
                    separator = Some(result.len());
                    result.push(argument(b"--"));
                } else {
                    result.push(argument(
                        VALUELESS_TOKENS[usize::from(*byte) % VALUELESS_TOKENS.len()],
                    ));
                }
            }
        }
    }
    // An input without the mark gets its separator at the end.
    let at: usize = match separator {
        Some(found) => found,
        None => {
            result.push(argument(b"--"));
            result.len() - 1
        }
    };
    return Some((result, at));
}

/// What:
///  The tokens of `before` that are missing from `after`,
///  when `after` is `before` with some tokens taken out.
///  `Option<Vec<OsString>>` is "the missing tokens,
///  or nothing" when `after` is not such a list.
/// Why:
///   Removal may only delete whole tokens;
///  it may never reorder,
///  rewrite or add one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removedTokens(before: string[], after: string[]): string[] | undefined;
/// ```
pub fn removed_tokens(
    before: &[OsString],
    after: &[OsString],
) -> Option<Vec<OsString>> {
    let mut removed: Vec<OsString> = Vec::<OsString>::new();
    // How many tokens of `after` have been matched so far.
    let mut matched: usize = 0;
    // `for token in before` borrows each original token in order.
    for token in before {
        if matched < after.len() && after[matched] == *token {
            matched += 1;
        } else {
            // `.clone()` copies the token into the owned result.
            removed.push(token.clone());
        }
    }
    if matched != after.len() {
        return None;
    }
    return Some(removed);
}

/// What:
///  Whether a token spells something the wrapper may remove.
///  `&OsStr` borrows it.
/// Why:
///   Only a general control or the commit hatch may ever leave the arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWrapperToken = (token: string) => controlMeaning(token) !== undefined || token === '--no-enforce-only';
/// ```
fn is_wrapper_token(token: &OsStr) -> bool {
    // `.as_encoded_bytes()` lends the raw bytes of the token.
    let bytes: &[u8] = token.as_encoded_bytes();
    return control_meaning(bytes).is_some() || bytes == COMMIT_HATCH;
}

/// What:
///  Whether any token of a list has this meaning as a general control.
/// Why:
///   Every effect the removal records must have a removed token that asked for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = (tokens: string[], meaning: ControlMeaning) => tokens.some(t => controlMeaning(t) === meaning);
/// ```
fn any_asks(
    tokens: &[OsString],
    meaning: ControlMeaning,
) -> bool {
    for token in tokens {
        if control_meaning(token.as_encoded_bytes()) == Some(meaning) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether any token of a list is exactly these bytes.
/// Why:
///   Several frontier rules ask "did the caller write this token anywhere".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const has = (tokens: string[], bytes: string) => tokens.includes(bytes);
/// ```
fn has_token(
    tokens: &[OsString],
    bytes: &[u8],
) -> bool {
    for token in tokens {
        if token.as_encoded_bytes() == bytes {
            return true;
        }
    }
    return false;
}

/// What:
///  Check every invariant of control removal for one argument list.
///  Panics,
///  which is how a fuzz target reports a failure,
///  when one does not hold.
/// Why:
///   The properties are stated without Git's option tables,
///  so a mistake in a table cannot hide behind the same mistake in the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkControlRemoval(args: string[]): void; // throws on a broken invariant
/// ```
pub fn check_control_removal(arguments: &[OsString]) {
    // `.to_vec()` copies the input to prove afterwards that it was not changed.
    let snapshot: Vec<OsString> = arguments.to_vec();
    let stripped: StrippedInvocation = strip_wrapper_controls(arguments);
    assert_eq!(arguments, snapshot.as_slice(), "removal changed its input");
    assert_eq!(
        strip_wrapper_controls(arguments),
        stripped,
        "removal is not repeatable"
    );
    assert_eq!(
        global_layout(stripped.arguments.as_slice()),
        stripped.layout,
        "the reported layout is not the layout of the result"
    );
    // `let Some(removed) = ... else { panic!(...) }` unwraps the missing tokens or fails.
    let Some(removed) = removed_tokens(arguments, stripped.arguments.as_slice()) else {
        panic!(
            "removal reordered, rewrote or added a token: {arguments:?} -> {:?}",
            stripped.arguments
        );
    };
    for token in &removed {
        assert!(
            is_wrapper_token(token.as_os_str()),
            "a token that is not a wrapper control was removed: {token:?} from {arguments:?}"
        );
    }
    // Every recorded effect has a removed token that asked for it, and the other way round.
    let controls: &Controls = &stripped.controls;
    assert_eq!(
        controls.keep_going,
        any_asks(removed.as_slice(), ControlMeaning::KeepGoing),
        "keep-going: {arguments:?}"
    );
    assert_eq!(
        controls.skip_worktree_copy,
        any_asks(removed.as_slice(), ControlMeaning::SkipWorktreeCopy),
        "worktree-copy opt-out: {arguments:?}"
    );
    assert_eq!(
        controls.commit_only_escaped,
        has_token(removed.as_slice(), COMMIT_HATCH),
        "commit hatch: {arguments:?}"
    );
    for descriptor in POLICY_REGISTRY {
        assert_eq!(
            is_escaped(controls, descriptor.id),
            any_asks(removed.as_slice(), ControlMeaning::Escape(descriptor.id)),
            "escape of {}: {arguments:?}",
            descriptor.name
        );
    }
    if removed.is_empty() {
        assert_eq!(
            *controls,
            no_controls(),
            "an effect without a removed token"
        );
    }
    // Removing again finds nothing: what is left is values, paths and Git's own tokens.
    let again: StrippedInvocation = strip_wrapper_controls(stripped.arguments.as_slice());
    assert_eq!(
        again.arguments, stripped.arguments,
        "a second removal took more: {arguments:?}"
    );
    assert_eq!(
        again.controls,
        no_controls(),
        "a second removal found a control: {arguments:?}"
    );
}

/// What:
///  Check that everything from the `--` at `separator` on survives removal.
/// Why:
///   After Git's separator every token is a path,
///  whatever it spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkSeparator(args: string[], separator: number): void;
/// ```
pub fn check_separator(
    arguments: &[OsString],
    separator: usize,
) {
    let stripped: StrippedInvocation = strip_wrapper_controls(arguments);
    // `&list[n..]` borrows the tokens from index `n` on.
    let tail: &[OsString] = &arguments[separator..];
    assert!(
        stripped.arguments.ends_with(tail),
        "a token after the separator was removed: {arguments:?} -> {:?}",
        stripped.arguments
    );
}

/// What:
///  A facts provider with fixed answers.
///  A `struct` is a record with named fields.
/// Why:
///   The frontier is a decision from arguments and location;
///  fixed answers let the fuzzer drive it without Git or a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixedFacts = { location: RepositoryLocation; index: IndexVsHead; dirty: boolean; sequencer: SequencerState; remoteGuess: boolean; ignoredAndTracked: string[]; untrackedAndTracked: string[]; stash: boolean; cleanDeletesOnlyByItsPatterns: boolean; operationWaits: boolean; worktreeWork: boolean; stagedWork: boolean; selection: StagedSelection };
/// ```
#[derive(Clone, Debug)]
pub struct FixedFacts {
    /// The answer to `location`.
    pub location: RepositoryLocation,
    /// The answer to `index_vs_head`.
    pub index: IndexVsHead,
    /// The answer to `worktree_dirty`,
    /// for either scope.
    pub dirty: bool,
    /// The answer to `sequencer_state`.
    pub sequencer: SequencerState,
    /// The answer to `remote_guess_creates_branch`.
    pub remote_guess: bool,
    /// The ignored files the tree a forced form writes also tracks;
    ///  empty unless the mode asks for them.
    pub ignored_and_tracked: Vec<String>,
    /// The untracked files the tree an abort restores also tracks;
    ///  empty unless the mode asks for them.
    pub untracked_and_tracked: Vec<String>,
    /// The answer to `repository_holds_a_stash`.
    pub stash: bool,
    /// Whether the dry run of a clean as typed names a path only its own `-e`/`--exclude` patterns call ignored,
    ///  and the same clean without them names nothing.
    pub clean_deletes: bool,
    /// The answer to `staged_selection`,
    ///  for whichever pathspecs were asked about.
    pub selection: StagedSelection,
    /// Whether the operation a guarded abort or skip form ends waits;
    ///  when it does not,
    ///  `abort_discard` answers that Git refuses the form itself.
    pub operation_waits: bool,
    /// Whether the person's own work stands in the worktree an abort would write over.
    pub worktree_work: bool,
    /// Whether the person's own work stands in the index an abort would reset.
    pub staged_work: bool,
}

/// What:
///  `impl RepositoryFacts for FixedFacts` provides the subject's facts interface.
///       `Result<T, String>` is "a value or an error text";
///  `Ok(x)` is the success case.
/// Why:
///   The lifecycle under test asks for facts only through this interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FixedFacts implements RepositoryFacts { /* returns its fields */ }
/// ```
impl RepositoryFacts for FixedFacts {
    fn location(&mut self) -> Result<RepositoryLocation, String> {
        // `.clone()` copies the stored answer for the caller.
        return Ok(self.location.clone());
    }

    /// What:
    ///  Answer that the fuzzed checkout is detached,
    ///  so the main-only version policy plans nothing.
    /// Why:
    ///  These controls drive the wrapper's other policies;
    ///  a branch fact is needed by the trait and a detached checkout keeps the fuzzer's cases unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// headReference() { return undefined; }
    /// ```
    fn head_reference(&mut self) -> Result<Option<String>, String> {
        return Ok(None);
    }

    fn index_vs_head(&mut self) -> Result<IndexVsHead, String> {
        return Ok(self.index);
    }

    fn staged_selection(
        &mut self,
        _pathspecs: Vec<OsString>,
    ) -> Result<StagedSelection, String> {
        return Ok(self.selection.clone());
    }

    fn worktree_dirty(
        &mut self,
        _scope: DirtyScope,
    ) -> Result<bool, String> {
        return Ok(self.dirty);
    }

    /// What:
    ///  Answer with the ignored files the tree a forced form writes also tracks,
    ///  which that form overwrites.
    /// Why:
    ///   A non-empty answer is what makes a forced checkout reject in a linked worktree,
    ///  and the mode byte chooses it so the fuzzer reaches that rejection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ignoredFilesTheTreeTracks(revision) { return this.ignoredAndTracked; }
    /// ```
    fn ignored_files_the_tree_tracks(
        &mut self,
        _revision: Option<&OsStr>,
        _form: TreeWordForm,
        _written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        return Ok(self.ignored_and_tracked.clone());
    }

    /// What:
    ///  Answer with the untracked files the tree an abort or skip restores also tracks,
    ///  whose paths its reset refuses to write over.
    /// Why:
    ///   A non-empty answer is what makes an abort or a skip reject in a linked worktree,
    ///  and the mode chooses it so the fuzzer reaches that rejection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// untrackedFilesTheTreeTracks(revision) { return this.untrackedAndTracked; }
    /// ```
    fn untracked_files_the_tree_tracks(
        &mut self,
        _revision: &OsStr,
        _written_paths: Option<&[Vec<u8>]>,
    ) -> Result<Vec<String>, String> {
        return Ok(self.untracked_and_tracked.clone());
    }

    /// What:
    ///  Answer that nothing stands outside the worktree at a path a form writes.
    /// Why:
    ///   The fake repository holds no file outside its worktree,
    ///  and an answer here only makes the wrapper speak after the command has run,
    ///  which the lifecycle under test never reaches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outsideEntriesAFormWouldWriteOver(command, region) { return []; }
    /// ```
    fn outside_entries_a_form_would_write_over(
        &mut self,
        _command: GuardedCommand,
        _region: &[OsString],
    ) -> Result<Vec<StandingOutsideEntry>, String> {
        return Ok(Vec::<StandingOutsideEntry>::new());
    }

    /// What:
    ///  Answer that no untracked file stands at a path the tree a forced form writes.
    /// Why:
    ///   The fake repository holds no file a mode did not name,
    ///   and the guard asks this only after the index listing this provider cannot make,
    ///   so no mode of these answers reaches this question,
    ///   and an empty list says only what the fake holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// untrackedFilesTheTreeWrites(revision) { return []; }
    /// ```
    fn untracked_files_the_tree_writes(
        &mut self,
        _revision: Option<&OsStr>,
        _form: TreeWordForm,
    ) -> Result<Vec<String>, String> {
        return Ok(Vec::<String>::new());
    }

    /// What:
    ///  Answer that no entry stands at a path a forced `git mv` or `git checkout-index` writes over.
    /// Why:
    ///   This is asked behind the same index listing,
    ///   so an empty answer is all a fake can say and no mode reaches it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entriesThoseFormsWriteOver(command, region) { return []; }
    /// ```
    fn entries_those_forms_write_over(
        &mut self,
        _command: GuardedCommand,
        _region: &[OsString],
    ) -> Result<Vec<String>, String> {
        return Ok(Vec::<String>::new());
    }

    /// What:
    ///  Refuse to list the index:
    ///  the work an index mark hides and the paths this repository records as submodules.
    /// Why:
    ///  The fuzz lifecycle starts no Git,
    ///  so no index listing exists here,
    ///  and the guard must stop a form that would write over work it cannot see rather than forward it.
    ///  The subject's own answer type holds its fields crate-private,
    ///  so a provider outside the crate cannot spell "nothing is hidden",
    ///  and this is the only answer it can give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// indexWorkNoStatusNames(marks) { throw new Error('the fuzz facts start no Git'); }
    /// ```
    fn index_work_no_status_names(
        &mut self,
        _marks: MarksTheFormWritesOver,
    ) -> Result<WorkNoStatusNames, String> {
        return Err(String::from(
            "the fuzz facts start no Git, so no index listing says what work no status names",
        ));
    }

    /// What:
    ///  Refuse to read any submodule's own status.
    /// Why:
    ///  A submodule's status needs that submodule's repository read,
    ///  which this fake starts no Git for,
    ///  and a submodule it cannot ask is never read as clean.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// submodulesHoldingChanges(recorded) { throw new Error('the fuzz facts start no Git'); }
    /// ```
    fn submodules_holding_changes(
        &mut self,
        _recorded: &[String],
    ) -> Result<Vec<SubmoduleWork>, String> {
        return Err(String::from(
            "the fuzz facts start no Git, so no submodule's own status can be read",
        ));
    }

    /// What:
    ///  Answer that this repository's configuration turns a recursive form's recursion off.
    /// Why:
    ///  Neither location exists on disk,
    ///  so no configuration is found and Git's own default,
    ///  off,
    ///  applies;
    ///  the built-in content policy being on is the same reading of the same absent file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// submoduleRecursionIsOn() { return false; }
    /// ```
    fn submodule_recursion_is_on(&mut self) -> Result<bool, String> {
        return Ok(false);
    }

    /// The answer to `repository_holds_a_stash`,
    ///  which decides whether `stash drop` and `stash clear` reject.
    fn repository_holds_a_stash(&mut self) -> Result<bool, String> {
        return Ok(self.stash);
    }

    /// What:
    ///  Answer the dry run of the clean as typed with the one path its own patterns add,
    ///  and the dry run of the same clean without them with nothing.
    /// Why:
    ///   That difference is what decides whether a clean carrying its own exclusions rejects;
    ///  a path both answers name is one the worktree itself ignores,
    ///  which no longer refuses anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cleanDeletedPaths(arguments) {
    ///   return arguments.some((one) => one.startsWith('-e') || one.startsWith('--exclude')) && this.cleanDeletes
    ///     ? [Buffer.from('Would remove notes.txt')] : [];
    /// }
    /// ```
    fn clean_deleted_paths(
        &mut self,
        arguments: Vec<OsString>,
    ) -> Result<Vec<Vec<u8>>, String> {
        // Only the answer that carries a pattern names anything; the same clean without one deletes what the
        //  worktree itself ignores, which is nothing this fake repository holds.
        let carries_pattern: bool = arguments.iter().any(|one| {
            let bytes: &[u8] = one.as_encoded_bytes();
            return bytes.starts_with(b"-e") || bytes.starts_with(b"--exclude");
        });
        if carries_pattern && self.clean_deletes {
            return Ok(vec![b"Would remove notes.txt".to_vec()]);
        }
        return Ok(Vec::<Vec<u8>>::new());
    }

    fn sequencer_state(&mut self) -> Result<SequencerState, String> {
        return Ok(self.sequencer);
    }

    /// What:
    ///  Answer that Git recorded no result for a stopped conflict.
    /// Why:
    ///  The fake holds no recorded conflict result of its own,
    ///  so a conflict's side is judged as it is when Git kept none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// workBesideTheRecordedResult() { return undefined; }
    /// ```
    fn work_beside_the_recorded_result(
        &mut self
    ) -> Result<Option<(Vec<Vec<u8>>, Vec<Vec<u8>>)>, String> {
        return Ok(None);
    }

    /// What:
    ///  Answer with the directory whose `.git` is the repository's common directory:
    ///  the main checkout of the linked worktree,
    ///  or the worktree itself.
    /// Why:
    ///   A refusal of a shared remote setting names the checkout that owns the file,
    ///  and the fake location puts that file at `<main>/.git/config`,
    ///  so the directory holding it is the main checkout.
    ///  No repository has no such directory,
    ///  which is the failure the real provider gives when Git cannot name one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mainWorktreeRoot() {
    ///   const common = commonDirectory(this.location.identity);
    ///   return common === undefined ? { error: '...' } : path.dirname(common);
    /// }
    /// ```
    fn main_worktree_root(&mut self) -> Result<PathBuf, String> {
        // `.parent()` is the directory whose `.git` the common directory is; a worktree's own root stands there.
        return match common_directory(&self.location.identity).and_then(Path::parent) {
            Some(root) => Ok(root.to_path_buf()),
            None => Err(String::from(
                "the fuzz facts hold no repository, so no main checkout exists to name",
            )),
        };
    }

    /// What:
    ///  Answer what the abort or skip form would discard besides the operation's own state:
    ///  the operation the command's own word ends when the mode says one waits,
    ///  and the work the mode puts in the worktree or the index.
    /// Why:
    ///   The guard reads this before it decides anything about an abort,
    ///  so the three answers it can give are each a mode:
    ///  no operation of this kind waits (Git refuses the form and discards nothing),
    ///  the operation waits and holds only its own state (the command runs as Git runs it),
    ///  or the person's own work stands where the reset writes (the command is refused).
    ///  The fake holds no recorded conflict result of its own,
    ///  so the listings compare against the result Git recorded,
    ///  which is the case no path of them can be confused with a resolution.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// abortDiscard(command) {
    ///   const ended = endedOperation(command);
    ///   if (ended === undefined || !this.operationWaits) return { kind: 'nothing-waiting' };
    ///   return { kind: 'waiting', inProgress: ended[0], ends: ended[1], restored: SKIP_RESTORES,
    ///     baseline: 'recorded-result',
    ///     worktree: this.worktreeWork ? ['notes.md'] : [], staged: this.stagedWork ? ['staged.rs'] : [],
    ///     conflicted: [] };
    /// }
    /// ```
    fn abort_discard(
        &mut self,
        command: GuardedCommand,
    ) -> Result<AbortDiscard, String> {
        // The operation a form ends is the command's own reading, so the answer names the state the guard judges.
        let Some((aborted, ends)): Option<(AbortOperation, OperationEnd)> =
            ended_operation(command)
        else {
            return Ok(AbortDiscard::NothingWaiting);
        };
        if !self.operation_waits {
            return Ok(AbortDiscard::NothingWaiting);
        }
        return Ok(AbortDiscard::Waiting {
            in_progress: aborted,
            ends,
            // A skip writes back the tree it stopped at; the fake repository holds that one commit, so an abort's
            //  reset writes the same tree back.
            restored: OsString::from(SKIP_RESTORES),
            // Git recorded the result it computed for the conflict it stopped at, so a path still holding it is
            //  Git's own text rather than a resolution the wrapper cannot judge.
            baseline: DiscardBaseline::RecordedResult,
            // `vec![...]` is an owned list holding the one path the mode puts there.
            worktree: if self.worktree_work {
                vec![b"notes.md".to_vec()]
            } else {
                Vec::<Vec<u8>>::new()
            },
            staged: if self.staged_work {
                vec![b"staged.rs".to_vec()]
            } else {
                Vec::<Vec<u8>>::new()
            },
            conflicted: Vec::<Vec<u8>>::new(),
            // `default()` is the record with both lists empty. The fake holds no waiting merge with staged paths
            //  apart from it.
            apart_from_the_merge: ApartFromTheMerge::default(),
            // The fake answers fixed lists whatever paths are asked about, so the abort asks about its whole tree.
            written_paths: None,
        });
    }

    fn remote_guess_creates_branch(
        &mut self,
        _target: &OsStr,
    ) -> Result<bool, String> {
        return Ok(self.remote_guess);
    }

    /// What:
    ///  Answer that a branch or a tag reaches the commit,
    ///  whatever commit is asked about.
    /// Why:
    ///  It is what the subject takes when Git cannot say,
    ///  so a new branch at a named commit is refused as it was before the question existed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noBranchOrTagReachesCommit(revision: string) { return false; }
    /// ```
    fn no_branch_or_tag_reaches_commit(
        &mut self,
        _revision: &OsStr,
    ) -> Result<bool, String> {
        return Ok(false);
    }

    /// What:
    ///  Refuse to prepare candidates,
    ///  as Git that cannot start would.
    /// Why:
    ///   The fuzz lifecycle starts no Git,
    ///  so a content policy can never read a candidate here,
    ///  and must then stop the command rather than pass it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// candidates(request) { throw new CandidateError('git-not-started', '...'); }
    /// ```
    fn candidates(
        &mut self,
        _request: &CandidateRequest,
    ) -> Result<PreparedCandidates, CandidateError> {
        return Err(CandidateError::new(
            CandidateFailure::GitNotStarted,
            "the fuzz facts start no Git, so no candidate can be prepared",
        ));
    }

    /// What:
    /// The fixed location,
    /// as already known.
    /// Why:
    ///  Recovery before a read-only command then probes a location that does not exist,
    ///       which finds no transaction and starts no Git.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askedLocation() { return this.location; }
    /// ```
    fn asked_location(&self) -> Option<Result<RepositoryLocation, String>> {
        return Some(Ok(self.location.clone()));
    }

    /// What:
    /// A transaction context naming a Git that does not exist,
    ///       with the common directory of the fixed location when it has one.
    /// Why:
    ///  Any Git the lifecycle tried to start would fail instead of touching a repository,
    ///       and a location without a repository has no common directory,
    /// as in the real facts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transactionContext() {
    ///   return { gitPath: '/nonexistent/git', overlay: [], globalPrefix: [], commonDir: commonDirectory(this.location.identity) };
    /// }
    /// ```
    fn transaction_context(&self) -> GitContext {
        return GitContext {
            real_git: PathBuf::from("/nonexistent/git"),
            overlay: Vec::new(),
            global_prefix: Vec::new(),
            // `.map(Path::to_path_buf)` copies the borrowed directory into the owned value the context keeps.
            common_dir: common_directory(&self.location.identity).map(Path::to_path_buf),
            // `CurrentStepRecord::nothing()` is the record of a run that is not a landing, which no fixture of this
            // package is: a step it starts is never waited for without a bound and writes no file.
            step_record: CurrentStepRecord::nothing(),
        };
    }
}

/// What:
///  The answers one frontier run gives its repository,
///  as bits of one unsigned integer.
/// Why:
///   The fuzzer chooses them and the seeds carry them,
///  so both need one width to read and write:
///  `MODE_BYTES` is it,
///  and widening the answers is a change here and in `fuzz_targets/wrapper_controls.rs`,
///  which the seed writer reads and the seed control decodes with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mode = number; // little endian, MODE_BYTES wide
/// ```
pub type Mode = u16;

/// The bytes an input spends on its mode,
/// which is the width of `Mode` itself.
pub const MODE_BYTES: usize = size_of::<Mode>();

/// What:
///  The bit of a mode that selects the linked worktree;
///  its absence is no repository at all.
/// Why:
///   One bit of the fuzz input chooses between the two locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINKED_WORKTREE = 0x001;
/// ```
pub const LINKED_WORKTREE: Mode = 1 << 0;

/// The bit of a mode that makes the index differ from `HEAD`.
pub const INDEX_DIFFERS: Mode = 1 << 1;

/// The bit of a mode that makes an operation wait for its conflicts.
pub const SEQUENCER_WAITS: Mode = 1 << 2;

/// The bit of a mode that makes the target of a `checkout` or `switch` a branch of one remote.
pub const REMOTE_GUESS: Mode = 1 << 3;

/// The bit of a mode whose worktree holds uncommitted state.
pub const WORKTREE_DIRTY: Mode = 1 << 4;

/// The bit of a mode whose repository holds an ignored file at a path a restored tree tracks.
pub const IGNORED_AND_TRACKED: Mode = 1 << 5;

/// The bit of a mode whose repository holds a stash entry.
pub const STASH_HELD: Mode = 1 << 6;

/// The bit of a mode whose pattern-only `clean` dry run names a path.
pub const CLEAN_DELETES: Mode = 1 << 7;

/// The bit of a mode whose repository holds an untracked file at a path a restored tree tracks.
pub const UNTRACKED_AND_TRACKED: Mode = 1 << 8;

/// What:
///  The bit of a mode in which the operation a guarded abort or skip form ends waits.
/// Why:
///   Without it the form's own state is absent,
///  which is Git's to refuse and discards nothing.
pub const OPERATION_WAITS: Mode = 1 << 9;

/// The bit of a mode in which the person's own work stands in the worktree an abort writes over.
pub const WORKTREE_WORK: Mode = 1 << 10;

/// The bit of a mode in which the person's own work stands in the index an abort resets.
pub const STAGED_WORK: Mode = 1 << 11;

/// What:
///  Whether `mode` selects the linked worktree.
///  `bool` is true or false.
/// Why:
///   One bit of the fuzz input chooses between the two locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLinked = (mode: number) => (mode & LINKED_WORKTREE) !== 0;
/// ```
pub fn mode_is_linked(mode: Mode) -> bool {
    return mode & LINKED_WORKTREE != 0;
}

/// What:
///  Fixed facts chosen by two bytes:
///  a linked worktree or no repository,
///  and the eleven other answers from the remaining bits,
///  one bit each (`LINKED_WORKTREE` through `STAGED_WORK`).
/// Why:
///   Neither location exists on disk,
///  so no configuration and no leftover state is found and the defaults apply:
///  the built-in content policy is on.
///  One bit per answer lets the fuzzer choose every answer on its own,
///  so a rule that reads two of them is seen with each of their four combinations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixedFacts(mode: number): FixedFacts;
/// ```
pub fn fixed_facts(mode: Mode) -> FixedFacts {
    let identity: WorktreeIdentity = if mode_is_linked(mode) {
        WorktreeIdentity::LinkedWorktree {
            common_dir: PathBuf::from("/nonexistent-cli-git-fuzz/main/.git"),
            git_dir: PathBuf::from("/nonexistent-cli-git-fuzz/main/.git/worktrees/linked"),
            worktree_root: PathBuf::from("/nonexistent-cli-git-fuzz/linked"),
        }
    } else {
        WorktreeIdentity::OutsideWorktree
    };
    return FixedFacts {
        location: RepositoryLocation {
            identity,
            // `Vec::<u8>::new()` is an empty owned byte list: the command runs at the top level.
            prefix: Vec::<u8>::new(),
            // `None` is the absent variant of "the common directory or nothing": no repository exists for this
            // fixture, so Git names no common directory for it either, and the slot refusals run over nothing here.
            common_directory_outside_a_worktree: None,
        },
        index: if mode & INDEX_DIFFERS != 0 {
            IndexVsHead::Differs
        } else {
            IndexVsHead::Matches
        },
        sequencer: if mode & SEQUENCER_WAITS != 0 {
            SequencerState::InProgress
        } else {
            SequencerState::NotInProgress
        },
        dirty: mode & WORKTREE_DIRTY != 0,
        remote_guess: mode & REMOTE_GUESS != 0,
        // `vec![...]` is an owned list holding the one path a forced form would overwrite.
        ignored_and_tracked: if mode & IGNORED_AND_TRACKED != 0 {
            vec![String::from("ignored/kept.env")]
        } else {
            Vec::<String>::new()
        },
        // The same shape for the untracked file an abort's reset refuses to write over.
        untracked_and_tracked: if mode & UNTRACKED_AND_TRACKED != 0 {
            vec![String::from("victim.txt")]
        } else {
            Vec::<String>::new()
        },
        stash: mode & STASH_HELD != 0,
        clean_deletes: mode & CLEAN_DELETES != 0,
        operation_waits: mode & OPERATION_WAITS != 0,
        worktree_work: mode & WORKTREE_WORK != 0,
        staged_work: mode & STAGED_WORK != 0,
        // The fake repository holds one path, and the whole worktree and the directory the command runs in
        //  both give it, so a reach-only spelling of `git add` covers a set here as it does in a real one.
        selection: StagedSelection {
            selected: 1,
            repository: 1,
            directory: 1,
        },
    };
}

/// What:
///  The starts of the `git commit` long options that make it a dry run,
///  and the letter of the short one.
///  `&[&[u8]]` is a borrowed list of byte strings.
/// Why:
///   Git 2.56.0 `builtin/commit.c` turns `--dry-run` on by itself for every status format option:
///  `--short`,
///  `--porcelain`,
///  `--long` and `-z`/`--null`.
///  Each start is the shortest abbreviation Git accepts for that option (`--l` for `--long`),
///  except `--po`,
///       which Git itself refuses as ambiguous and which is kept as a looser start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_DRY_RUN_STARTS = ['--dr', '--sh', '--po', '--l', '--nu'];
/// ```
const COMMIT_DRY_RUN_STARTS: &[&[u8]] = &[b"--dr", b"--sh", b"--po", b"--l", b"--nu"];

/// The short option of `git commit` that implies a dry run:
///  `-z`.
const COMMIT_DRY_RUN_LETTER: u8 = b'z';

/// The start of the one `git push` long option that makes it a dry run.
const PUSH_DRY_RUN_STARTS: &[&[u8]] = &[b"--dr"];

/// The short option of `git push` for a dry run:
///  `-n`.
const PUSH_DRY_RUN_LETTER: u8 = b'n';

/// What:
///  `GIT_FATAL_STATUS` is the exit status Git gives a fatal error,
///  128;
///  `i32` is the 32-bit signed integer a child's status is read into,
///  where the sibling `i64` is wider than any status and the sibling `u8` cannot hold a negative one.
/// Why:
///   A `git commit` form real Git refuses ends with Git's own fatal status,
///  and the repository link gate stops with it too,
///  so the frontier check must accept it from a command it did not let through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_FATAL_STATUS = 128;
/// ```
const GIT_FATAL_STATUS: i32 = 128;

/// What:
///  Whether some token could make Git treat a command as a dry run:
///  a long option with one of the given starts,
///  or a short cluster containing the given letter.
/// Why:
///   This is a deliberately loose restatement that does not use the subject's tables.
///       A forwarded commit or publishing push without any such token is certainly real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayBeDryRun = (region: string[], starts: string[], letter: string) =>
///   region.some(t => starts.some(s => t.startsWith(s)) || (/^-[^-]/.test(t) && t.includes(letter)));
/// ```
fn may_be_dry_run(
    region: &[OsString],
    starts: &[&[u8]],
    letter: u8,
) -> bool {
    for token in region {
        let bytes: &[u8] = token.as_encoded_bytes();
        for start in starts {
            if bytes.starts_with(start) {
                return true;
            }
        }
        if bytes.starts_with(b"-") && !bytes.starts_with(b"--") && bytes.contains(&letter) {
            return true;
        }
    }
    return false;
}

/// What:
///  The long options of `git push` that take a value in the next token when none is attached with `=`.
///  `&[&[u8]]` is a borrowed list of byte strings baked into the program.
/// Why:
///  A help spelling after one of these is that option's value,
///  not a help request,
///  so reading a push's region must pass over the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH_VALUE_LONG_OPTIONS = ['repo', 'recurse-submodules', 'receive-pack', 'exec', 'push-option'];
/// ```
const PUSH_VALUE_LONG_OPTIONS: &[&[u8]] = &[
    b"repo",
    b"recurse-submodules",
    b"receive-pack",
    b"exec",
    b"push-option",
];

/// What:
///  The short options of `git push` that take no value.
///  `&[u8]` is a borrowed byte string baked into the program.
/// Why:
///  A short option cluster may ask for help after any of these letters,
///  while a letter outside both lists ends Git's reading before a later `h`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH_VALUELESS_SHORT_OPTIONS = 'vqdnfu46';
/// ```
const PUSH_VALUELESS_SHORT_OPTIONS: &[u8] = b"vqdnfu46";

/// What:
///  Whether a push region asks Git for help,
///  restated from Git's parse-options rules rather than read from the subject's table.
/// Why:
///  A help request prints Git's usage or manual page and publishes nothing,
///  so the lifecycle does not run the manual-push gate for it;
///  restating the spellings here keeps a mistake in the subject's option table
///  from hiding behind the same mistake in this check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushAsksForHelp(region: string[]): boolean {
///   let skipNext = false;
///   for (const token of region) {
///     if (skipNext) { skipNext = false; continue; }
///     if (token === '--' || token === '--end-of-options') break;
///     if (token === '--help' || token === '--help-all') return true;
///     if (token.startsWith('-') && !token.startsWith('--')) { /* scan cluster */ }
///     else if (token.startsWith('--')) { /* long option value skip */ }
///   }
///   return false;
/// }
/// ```
fn push_asks_for_help(region: &[OsString]) -> bool {
    // Whether the token being visited is the value of the option before it.
    let mut skip_next: bool = false;
    for token in region {
        if skip_next {
            skip_next = false;
            continue;
        }
        let bytes: &[u8] = token.as_encoded_bytes();
        // `--` and `--end-of-options` end the option part, so no help spelling after them is an option.
        if bytes == b"--" || bytes == b"--end-of-options" {
            break;
        }
        // `--help` and `--help-all` are Git's two exact long help spellings; an abbreviation is an unknown option.
        if bytes == b"--help" || bytes == b"--help-all" {
            return true;
        }
        // A short option cluster starts with one dash and at least one letter.
        if bytes.len() > 1 && bytes[0] == b'-' && bytes[1] != b'-' {
            let mut position: usize = 1;
            while position < bytes.len() {
                let letter: u8 = bytes[position];
                if letter == b'h' {
                    return true;
                }
                // `-o` takes a value: the rest of this token, or else the next token.
                if letter == b'o' {
                    if position + 1 == bytes.len() {
                        skip_next = true;
                    }
                    break;
                }
                // A letter outside Git's push table stops Git before any later `h` is read.
                if !PUSH_VALUELESS_SHORT_OPTIONS.contains(&letter) {
                    break;
                }
                position += 1;
            }
            continue;
        }
        // A long option's value is attached with `=` or stands in the next token.
        if bytes.len() > 2 && bytes[0] == b'-' && bytes[1] == b'-' && !bytes.contains(&b'=') {
            let name: &[u8] = &bytes[2..];
            for value_option in PUSH_VALUE_LONG_OPTIONS {
                if value_option.starts_with(name) {
                    skip_next = true;
                    break;
                }
            }
        }
    }
    return false;
}

/// What:
///  How the lifecycle ended for one checked argument list.
///  An `enum` is a closed set of named alternatives.
///  `#[derive(...)]` asks the compiler to generate copying,
///       debug printing and `==`.
/// Why:
///   The generator controls count these,
///  so a frontier rule that is never reached cannot pass unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrontierSeen = 'forwarded' | 'rejected' | 'refused';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrontierSeen {
    /// Git would run.
    Forwarded,
    /// A policy or fixed transform stopped the command with exit status 1.
    Rejected,
    /// The command stopped with exit status 2,
    ///  or with Git's own fatal status when the stop names Git's answer.
    Refused,
}

/// What:
///  Check the refusal frontier for one argument list at the location and with the repository answers `mode` selects,
///  and say how the lifecycle ended.
/// Why:
///   Whatever the arguments,
///  a forwarded command must not be a real commit,
///  a publishing push with a policy on,
///  or an unchecked `git add`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkFrontier(args: string[], mode: number): FrontierSeen;
/// ```
pub fn check_frontier(
    arguments: &[OsString],
    mode: Mode,
) -> FrontierSeen {
    let stripped: StrippedInvocation = strip_wrapper_controls(arguments);
    // `mut` lets the lifecycle state what content policies can read.
    let mut checks: ShippedChecks<FixedFacts> = shipped_checks(
        fixed_facts(mode),
        stripped.arguments.clone(),
        LifecycleContent::None,
        Vec::<ToolCacheDirectory>::new(),
        // What:     `StartDirectory::at(Path::new("/"))` builds the directory the command starts in from one fixed
        //           absolute path, and the leading `&` lends it to the call. `StartDirectory` is the subject's own
        //           record of that directory; `Path::new` borrows a filesystem path whose bytes are baked into the
        //           program, and the owned sibling a reader might expect is `PathBuf`.
        // Why:      The fifth argument says where the invocation started, so a relative path it decides about
        //           resolves as the wrapper would resolve it; the fuzz checks have no real invocation directory,
        //           and one fixed directory keeps an input answering the same on every run without reading the
        //           directory of the process every test shares.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shippedChecks(facts, args, content, [], startDirectoryAt('/'));
        // ```
        &StartDirectory::at(Path::new("/")),
    );
    // `&[]` is an empty environment: no lease is inherited.
    let outcome: WrappedOutcome = run_wrapped_command(&stripped, &[], &mut checks);
    // `match` picks by variant and binds the fields each ending carries.
    let forwarded: Vec<OsString> = match outcome {
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            // What:     A stop ends with status 1, 2, or Git's fatal status 128.
            // Why:      The wrapper refuses a `git commit` form real Git refuses with Git's own status, which is
            //           128, and the repository link gate stops with 128 too, so neither may look like a defect.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert(code === 1 || code === 2 || code === GIT_FATAL_STATUS);
            // ```
            assert!(
                code == 1 || code == 2 || code == GIT_FATAL_STATUS,
                "a stop exits 1, 2 or Git's fatal status, got {code}: {arguments:?}"
            );
            // A real commit writes its own events and diagnostics while it runs, so its ending carries no text.
            let commit_wrote_itself: bool = stderr.is_empty()
                && stripped.layout.outcome == GlobalOutcome::Command
                && stripped.arguments[stripped.layout.prefix_len].as_encoded_bytes() == b"commit";
            assert!(
                stderr.ends_with('\n') || commit_wrote_itself,
                "a stop explains itself: {arguments:?}"
            );
            if code == 1 {
                return FrontierSeen::Rejected;
            }
            return FrontierSeen::Refused;
        }
        WrappedOutcome::Forward {
            arguments: sent,
            ..
        } => sent,
    };
    if stripped.layout.outcome != GlobalOutcome::Command {
        assert_eq!(
            forwarded, stripped.arguments,
            "Git's own answer is forwarded as written"
        );
        return FrontierSeen::Forwarded;
    }
    let word: &[u8] = stripped.arguments[stripped.layout.prefix_len].as_encoded_bytes();
    let region: &[OsString] = &stripped.arguments[stripped.layout.prefix_len + 1..];
    if word == b"commit" {
        // A region that Git's option table refuses is forwarded so that Git reports its own refusal, and commits nothing.
        assert!(
            may_be_dry_run(region, COMMIT_DRY_RUN_STARTS, COMMIT_DRY_RUN_LETTER)
                || parse_commit_region(region, &[]).is_err(),
            "a real commit was forwarded: {arguments:?}"
        );
    }
    if word == b"push" {
        assert!(
            may_be_dry_run(region, PUSH_DRY_RUN_STARTS, PUSH_DRY_RUN_LETTER)
                || push_asks_for_help(region)
                || is_escaped(&stripped.controls, PolicyId::FinalNewline),
            "a publishing push was forwarded past the manual-push gate: {arguments:?}"
        );
    }
    if !mode_is_linked(mode) {
        return FrontierSeen::Forwarded;
    }
    if word == b"add" {
        assert!(
            is_escaped(&stripped.controls, PolicyId::FinalNewline),
            "git add was forwarded while a content policy could not read it: {arguments:?}"
        );
    }
    return FrontierSeen::Forwarded;
}

/// Generator reach and fixed hard cases stay out of the fuzz targets.
#[cfg(test)]
#[path = "controls_tests.rs"]
mod tests;
