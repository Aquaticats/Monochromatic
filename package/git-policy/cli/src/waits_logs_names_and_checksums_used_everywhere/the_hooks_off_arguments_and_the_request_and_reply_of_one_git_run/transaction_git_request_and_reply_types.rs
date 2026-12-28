//! What:
//!  The request that starts one real Git,
//! the reply it gets back,
//! and the failure that names the command:
//!  `GitContext`,
//! `GitRequest`,
//! `GitOutput`,
//! `GitFailure` and the text of a command line.
//! Why:
//!  The runner (`transaction_git.rs`),
//! the rules that say which steps may run twice or be ended,
//! and the step bounds all speak in these types;
//! keeping them in a file that uses none of them lets each of those files use it
//!  without any of them using another in a circle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // transactionGitTypes.ts: export type GitContext, GitRequest, GitOutput; export class GitFailure; export function commandText();
//! ```

/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The value `started_child` holds once its owner abandoned the run before a child was published.
/// Why:
///  A run abandoned before its child existed must not start that child and then run its whole length
///  beside the command that will not use its answer.
///  The runner reads this value where it publishes the child and ends the child at once,
///  so the abandon lands whether it comes before or after the publication.
///  A positive value is a process id and zero is no published child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ABANDONED_CHILD = -1;
/// ```
pub const ABANDONED_CHILD: i32 = -1;

/// What:
///  The real Git executable and the variables every Git child receives.
/// Why:
///   Transaction code is handed this once and starts every Git through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitContext = { gitPath: string; overlay: [string, string][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitContext {
    /// Absolute real Git executable.
    pub real_git: PathBuf,
    /// Variables added to every child:
    ///  lock PID injection and the forward-target marker.
    pub overlay: Vec<(OsString, OsString)>,
    /// Global options of the invocation,
    ///  kept before every subcommand (`-C`,
    ///  `--git-dir`,
    ///  `-c`).
    pub global_prefix: Vec<OsString>,
    /// The repository's common Git directory,
    ///  where the input file of a request that carries input is made (`cli-git-scratch` inside it);
    ///  `None` where the repository is not yet known,
    ///  and a request with input then fails naming the defect.
    pub common_dir: Option<PathBuf>,
    /// Where the landing this run serves writes the step it is inside,
    ///  or nothing when this run is not a landing
    ///  (`current_step_record.rs`).
    ///  It is a fact of the run and not of a request,
    ///  so a step's bound and its announcement are read from the context every face is handed.
    pub step_record: CurrentStepRecord,
}

/// What:
///  One Git start:
///  where it runs,
///  its arguments after the global prefix,
///  and its environment and input adjustments.
/// Why:
///   A builder keeps call sites short while every option stays explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitRequest = { cwd: string; args: string[]; indexPath?: string; objectDirectory?: string; environment?: Record<string, string>; unset?: string[]; input?: Uint8Array };
/// ```
#[derive(Clone, Debug, Default)]
pub struct GitRequest {
    /// Working directory.
    pub cwd: PathBuf,
    /// Arguments after the global prefix.
    pub arguments: Vec<OsString>,
    /// Whether the invocation's global prefix is left out (shadow and private-store commands).
    pub without_prefix: bool,
    /// The repository selection this request names itself,
    ///  as `--git-dir <absolute>` and `--work-tree <absolute>`
    ///  (`repository_selection::from_global_options`).
    ///  Empty unless `in_the_callers_repository` asked for it:
    /// a start that keeps none of the caller's other options still has to read the repository the caller named.
    pub repository_selection: Vec<OsString>,
    /// Whether every pathspec in this request is the wrapper's own,
    ///  so no pathspec mode the caller set reaches it,
    /// from the environment or from the global options the request forwards.
    ///  `own_pathspecs()` is the way to set it:
    /// the flag and the four removed variables are one decision,
    /// and a request built with the flag alone would keep the modes it means to drop.
    pub own_pathspecs: bool,
    /// Private index,
    ///  as `GIT_INDEX_FILE`.
    pub index: Option<PathBuf>,
    /// Object store receiving every written object,
    ///  as `GIT_OBJECT_DIRECTORY`.
    pub object_directory: Option<PathBuf>,
    /// Variables added after the overlay.
    pub environment: Vec<(OsString, OsString)>,
    /// Inherited variables removed before the additions apply.
    pub unset: Vec<OsString>,
    /// Bytes on standard input;
    ///  none means an empty input.
    pub input: Option<Vec<u8>>,
    /// Whether this run happens beside another step of the same command,
    ///  so it takes no part in the process-wide note of the step that failed
    ///  (`git_step_failure.rs`):
    ///  it neither clears that note nor writes one.
    /// Why:
    ///  A read the ladder starts before its source check runs on another thread
    ///  while the add's own steps start and fail;
    ///  a note taken by such a read would be the reason a later record stated,
    ///  which is another step's note.
    ///  Every run of a command's own turn keeps the note's one owner,
    ///  which is the step the command was in when it stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type GitRequest = { ...; besideAnotherStep?: boolean };
    /// ```
    pub beside_another_step: bool,
    /// Whether this Git child must end when the thread that started it ends,
    ///  which is the thread that ends with this process.
    /// Why:
    ///  A read the ladder leaves unjoined when the add ends has no owner left to wait for it,
    ///  and a landing's Git child,
    ///  the branch move above all,
    ///  must not outlive a killed service.
    ///  A child could move the branch after another service's recovery read the old one.
    ///  The client would then be answered `Moved` although the amend landed.
    ///  Its child must not outlive the command that started it,
    /// so the kernel is asked to end it
    ///  (`PR_SET_PDEATHSIG`),
    /// and that is what the early size read and the landing's Git steps set here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type GitRequest = { ...; endWithTheStartingThread?: boolean };
    /// ```
    pub end_with_the_starting_thread: bool,
    /// Where a run's child process id is published while it runs,
    ///  so a caller that abandons the run can end that child.
    /// Why:
    ///  The early size read may be abandoned when the check refuses the source,
    ///  and it must not keep competing with Git's checkout for the length of it;
    ///  the id is the child's own,
    /// published by the runner once it starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type GitRequest = { ...; startedChild?: { pid: number } };
    /// ```
    pub started_child: Option<std::sync::Arc<std::sync::atomic::AtomicI32>>,
}

/// Builder methods for one request.
impl GitRequest {
    /// What:
    ///  A request running `arguments` in `cwd`.
    /// Why:
    ///   Most requests need nothing else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { cwd, args }
    /// ```
    pub fn new<S: AsRef<OsStr>>(
        cwd: &Path,
        arguments: &[S],
    ) -> Self {
        // `mut` allows collecting the arguments one at a time.
        let mut owned: Vec<OsString> = Vec::with_capacity(arguments.len());
        for argument in arguments {
            owned.push(argument.as_ref().to_os_string());
        }
        return Self {
            cwd: cwd.to_path_buf(),
            arguments: owned,
            ..Self::default()
        };
    }

    /// What:
    ///  This request declared one that runs beside another step of the command,
    ///  so it leaves the process-wide failed-step note alone.
    /// Why:
    ///  See the field's own doc;
    ///  the ladder's early size read is the only such run today.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request.besideAnotherStep()
    /// ```
    pub fn beside_another_step(mut self) -> Self {
        self.beside_another_step = true;
        return self;
    }

    /// What:
    ///  This request's Git child ends when the thread that starts it ends.
    /// Why:
    ///  See the field's own doc;
    ///  the ladder's early size read is the only such run today,
    ///  and an add that leaves it unjoined must leave no child behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request.endsWithTheStartingThread()
    /// ```
    pub fn ends_with_the_starting_thread(mut self) -> Self {
        self.end_with_the_starting_thread = true;
        return self;
    }

    /// What:
    ///  This request publishes its child's process id into `cell` while it runs.
    /// Why:
    ///  See the field's own doc;
    ///  the ladder's early size read is the only such run today.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request.publishingItsChild(cell)
    /// ```
    pub fn publishing_its_child(
        mut self,
        cell: std::sync::Arc<std::sync::atomic::AtomicI32>,
    ) -> Self {
        self.started_child = Some(cell);
        return self;
    }

    /// What:
    ///  This request with its pathspecs declared the wrapper's own:
    /// every pathspec-mode variable is removed from its environment and,
    /// when it forwards the caller's global options,
    /// every option that sets a mode is left out of them.
    /// Why:
    ///   A pathspec the wrapper writes is the wrapper's own,
    /// so no mode the caller set may change which paths it selects:
    ///  with `GIT_ICASE_PATHSPECS=1`,
    /// `:(top,literal)a.txt` matches `A.txt` too,
    ///  and `git reset` or `git rm` then changes an entry the batch never selected.
    ///  No option turns case-insensitive matching off:
    /// measured against Git 2.56.0,
    /// `--no-icase-pathspecs` is an unknown global.
    ///  Git also refuses two modes at once:
    /// `GIT_LITERAL_PATHSPECS=1` beside `GIT_ICASE_PATHSPECS=1` stops it with
    ///  "global 'literal' pathspec setting is incompatible with all other global pathspec settings",
    /// and `GIT_GLOB_PATHSPECS=1` beside `GIT_NOGLOB_PATHSPECS=1` with
    ///  "global 'glob' and 'noglob' pathspec settings are incompatible".
    ///  `GIT_ICASE_PATHSPECS=1` alone makes `git ls-tree` refuse every pathspec
    ///  ("pathspec magic not supported by this command:
    /// 'icase'").
    ///  A mode the caller wrote as a global option reaches a generated pathspec no more than a variable does,
    ///  so `full_arguments` drops those options here.
    pub fn own_pathspecs(mut self) -> Self {
        self.own_pathspecs = true;
        for name in crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::conflict_side_modes::MODE_VARIABLES {
            self.unset.push(OsString::from(name));
        }
        return self;
    }

    /// What:
    ///  This request with the caller's repository selection,
    ///  as `repository_selection::from_global_options` names it.
    /// Why:
    ///   The repository a command line names is not the one its directory holds:
    ///  a Git directory beside its work tree,
    ///  or one an environment variable sends elsewhere,
    ///  is found only when it is named,
    ///  and a start that keeps none of the caller's other options would otherwise read the directory's own repository.
    ///  The selection comes after the forwarded prefix,
    ///  so its absolute paths win over a relative spelling there,
    ///  and before the request's own arguments,
    ///  so a request that names a private repository still wins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// request.inTheCallersRepository(repositorySelection({ cwd, globalPrefix }))
    /// ```
    pub fn in_the_callers_repository(
        mut self,
        selection: Vec<OsString>,
    ) -> Self {
        self.repository_selection = selection;
        return self;
    }

    /// What:
    ///  The complete argument list Git receives:
    /// the caller's global options,
    /// then this request's own.
    /// Why:
    ///   One place decides which of the caller's globals reach a start,
    ///  so no route can forget that a generated pathspec must not run under a mode the caller chose.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fullArguments = (request: GitRequest, prefix: string[]) => [...(request.withoutPrefix ? [] : request.ownPathspecs ? withoutPathspecModeOptions(prefix) : prefix), ...request.arguments];
    /// ```
    pub fn full_arguments(
        &self,
        global_prefix: &[OsString],
    ) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = Vec::new();
        if !self.without_prefix {
            if self.own_pathspecs {
                arguments.extend(
                    crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::without_pathspec_mode_options(
                        global_prefix,
                    ),
                );
            } else {
                arguments.extend(global_prefix.iter().cloned());
            }
        }
        arguments.extend(self.repository_selection.iter().cloned());
        arguments.extend(self.arguments.iter().cloned());
        return arguments;
    }
}

/// What:
///  How one Git start ended and what it wrote.
/// Why:
///   Callers decide on the exit code and parse standard output as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitOutput = { stdout: Uint8Array; stderr: string; exitCode: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitOutput {
    /// Exit code;
    ///  `None` when a signal ended Git.
    pub code: Option<i32>,
    /// Standard output bytes.
    pub stdout: Vec<u8>,
    /// Standard error bytes.
    pub stderr: Vec<u8>,
}

/// Methods over a finished Git start.
impl GitOutput {
    /// What:
    ///  Whether Git exited with status 0.
    /// Why:
    ///   Most callers only need success or failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.exitCode === 0
    /// ```
    pub fn succeeded(&self) -> bool {
        return self.code == Some(0);
    }

    /// What:
    ///  Standard error as trimmed,
    ///  lossily decoded text for diagnostics.
    /// Why:
    ///   Failure messages quote what Git said.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.stderr.trim()
    /// ```
    pub fn error_text(&self) -> String {
        return String::from_utf8_lossy(self.stderr.as_slice())
            .trim()
            .to_string();
    }
}

/// What:
///  Why a Git start failed.
/// Why:
///   A start that could not happen and a Git that exited unsuccessfully are reported with the command named,
///  as `CommitTransactionGitError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommitTransactionGitError extends Error {}
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitFailure(pub String);

/// What:
///  The failure message as display text.
/// Why:
///   Diagnostics print it unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl std::fmt::Display for GitFailure {
    /// Writes the message.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.0.as_str());
    }
}

/// Whether `word` is the subcommand whose `-m` carries the person's commit text.
fn names_update_ref(word: &OsString) -> bool {
    return word == OsStr::new("update-ref");
}

/// What:
///  How many words of a command a message names before it says how many more there were.
/// Why:
///   A waiting notice and a failure sentence name the command in a log line,
///   and a command whose arguments are every reference of a repository named 7,318 words in one line of
///   676,529 characters (issue 7320,
///  measured 2026-12-25 on the main checkout's commit service).
///  Twelve words keep the line to the command's beginning and one count,
///  the same number `NAMED_WORDS_LIMIT` names of a Git step's arguments in its timing record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_WORDS_SHOWN = 12;
/// ```
pub(crate) const COMMAND_WORDS_SHOWN: usize = 12;

/// What:
///  The arguments of a request as display text,
///  `git <arguments>`,
///  naming the first `COMMAND_WORDS_SHOWN` words and saying how many more there were.
/// Why:
///   Failure messages and waiting notices name the command,
///   and listing every word of a long command wrote hundreds of kilobytes into the service's log at every notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `git ${args.slice(0, 12).join(' ')}${args.length > 12 ? ` and ${args.length - 12} more` : ''}`
/// ```
pub fn command_text(arguments: &[OsString]) -> String {
    // The reflog message a branch move carries (`update-ref -m <message>`) is the person's commit text: the record of a
    // step, the waiting notice a client is sent and every failure sentence name the transaction without it, so the shown
    // command is the same `git update-ref --stdin` it was before the message was passed.
    let moves_references: bool = arguments.first().is_some_and(names_update_ref);
    let mut text: String = String::from("git");
    let mut skip_message: bool = false;
    let mut shown: usize = 0;
    let mut left_out: usize = 0;
    for argument in arguments {
        if skip_message {
            skip_message = false;
            continue;
        }
        if moves_references && argument == OsStr::new("-m") {
            // The option and its message are left out together, so the shown command is the transaction Git reads.
            skip_message = true;
            continue;
        }
        if shown >= COMMAND_WORDS_SHOWN {
            // A word past the bound is only counted, so one line of a message stays small whatever the command.
            left_out = left_out.saturating_add(1);
            continue;
        }
        text.push(' ');
        text.push_str(argument.to_string_lossy().as_ref());
        shown = shown.saturating_add(1);
    }
    if left_out > 0 {
        // The count says how many words the shown command leaves out, so a reader knows the command was longer.
        text.push_str(format!(" and {left_out} more words").as_str());
    }
    return text;
}
