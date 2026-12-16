//! What:
//! Chooses the revision whose lockfiles count as trusted,
//! asking `git` only when the repository's files cannot answer,
//! and runs every `git` call the trust base needs within its bound.
//! Why:
//! The choice has to be the same one the old TypeScript `rust:verify --base` made,
//! and an explicit base must name a verified commit.
//! The owner's rule "Invoke real git as rarely as possible" is why one `git cat-file --batch-check`
//! answers every candidate at once (`batch_answers`),
//! and why the files are asked first (`native_base_counting`).
//! `git_base.rs` keeps the type,
//! the spelling the base came from,
//! and the reads of one commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git-base-resolution.ts
//! export function resolveTrustBaseWith(root: string, inCi: boolean, explicit: string | undefined, environment: NativeEnvironment): TrustBase
//! function runGit(environment: NativeEnvironment, root: string, args: string[], input?: Buffer): Output  // throws a message
//! ```

/// What:
/// `use std::cell::Cell;` imports the interior-mutability cell that counts Git starts.
/// Why:
/// `resolve_trust_base_with` counts the Git processes it starts through a shared reference,
/// which a plain `u32` cannot do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no equivalent: a closure over `let starts = 0` does the same job.
/// ```
use std::cell::Cell;
/// What:
/// `use std::path::Path;` imports the borrowed view of a path (the sibling `PathBuf` owns one).
/// Why:
/// The repository root is lent to every function here and never stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path } from 'std/path';
/// ```
use std::path::Path;
/// What:
/// `use std::process::{Command, Output};` imports the process builder and the finished process's output.
/// Why:
/// `run_git` builds the Git call with `Command` and hands back the `Output` of the bounded run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// `use crate::bounded_run::{Bound, RunError, output_within, output_within_clean_environment};` imports the bounded child run.
/// Why:
/// Every Git call here has a deadline and a reaped child,
/// and a run with a cleared environment takes the second entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, RunError, outputWithin, outputWithinCleanEnvironment } from 'crate/bounded_run';
/// ```
use crate::bounded_run::{
    Bound,
    RunError,
};
/// What:
/// `use crate::bounded_run_progress::{output_within_until_no_sign_of_work, output_within_until_no_sign_of_work_clean_environment};`
/// imports the runs that end a working Git read only on no work or its ceiling.
/// Why:
/// The base picker's Git calls use the shared quiet window and ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithinUntilNoSignOfWork, outputWithinUntilNoSignOfWorkCleanEnvironment } from './bounded-run-progress.ts';
/// ```
use crate::bounded_run_progress::{
    output_within_until_no_sign_of_work,
    output_within_until_no_sign_of_work_clean_environment,
};
/// What:
/// `use crate::constants::WARNING_LEAD;` imports the text every warning this crate prints begins with.
/// Why:
/// The line that says the files declined names Git and its warning begins with the one lead,
/// so the words are read here and not typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WARNING_LEAD } from 'crate/constants';
/// ```
use crate::constants::WARNING_LEAD;
/// What:
/// `use crate::git_base::{DEFAULT_BASE, TrustBase, not_a_commit_message};` imports what the resolution answers with,
/// from the module that keeps it.
/// Why:
/// The chosen base is reported as a `TrustBase`,
/// an unanswerable base is worded by `not_a_commit_message`,
/// and `HEAD` is the last candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_BASE, TrustBase, notACommitMessage } from 'crate/git_base';
/// ```
use crate::git_base::{
    DEFAULT_BASE,
    TrustBase,
    not_a_commit_message,
};
/// What:
/// Imports the native readers for an explicit commit and the default candidates.
/// Why:
/// `resolve_trust_base_with` tries it before it asks Git at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exactCommit, nativeBaseCounting } from 'crate/git_native';
/// ```
use crate::git_native::{
    exact_commit,
    native_base_counting,
};
/// What:
/// `use crate::git_refs::NativeEnvironment;` imports the description of where the user configuration lives and whether the environment forbids reading the files.
/// Why:
/// Tests pass a disposable one;
/// the shadow passes the process's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeEnvironment } from 'crate/git_refs';
/// ```
use crate::git_refs::NativeEnvironment;
/// The upstream branch of the current branch,
/// the first base a local run tries.
const UPSTREAM_BASE: &str = "@{upstream}";

/// The remote default branches a local run tries when the current branch has no upstream.
const DEFAULT_REMOTE_BASES: [&str; 2] = ["origin/main", "origin/master"];
/// What:
/// `pub fn declined_message(reason: &str) -> String` words the line a reader that declined prints:
/// what the files could not say,
/// that Git is asked instead,
/// and the reason in the reader's own words.
/// Why:
/// The reason used to be dropped where the choice of the base was made (`git_base_resolution.rs`),
/// so no run of this tool could say why it started Git at all;
/// that was the largest unknown of the page about the bound on these calls (issue 6555).
/// The reason itself names the file that was read and the setting that made the reader decline,
/// which is the answer a person needs before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declinedMessage = (reason: string): string =>
///   `the repository's files cannot say which commit to compare with, so git is asked: ${reason}`;
/// ```
pub fn declined_message(reason: &str) -> String {
    // Macro `format!`: builds a `String` from a template.
    return format!(
        "the repository's files cannot say which commit to compare with, so git is asked: {reason}"
    );
}

/// What:
/// `fn git_start_failure(error: std::io::Error) -> String` words the failure to start `git`.
/// Why:
/// The base lock reader runs `git`,
/// and the user needs to know when it cannot even start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitStartFailure = (error: Error) => `could not start git: ${error.message}`;
/// ```
fn git_start_failure(error: std::io::Error) -> String {
    return format!("could not start git: {error}");
}
/// What:
/// `fn batch_inputs() -> [String; 4]` lists the revisions the fallback asks Git about,
/// in the order they are written to it:
/// the default remote branches and `HEAD` first,
/// `@{upstream}` last.
/// Why:
/// `git cat-file --batch-check` stops with a fatal error on `@{upstream}` when the branch has none;
/// everything before that line is already printed,
/// so putting it last loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const batchInputs = (): string[] => ['origin/main^{commit}', 'origin/master^{commit}', 'HEAD^{commit}', '@{upstream}^{commit}'];
/// ```
fn batch_inputs() -> [String; 4] {
    return [
        // Macro `format!`: builds or prints text (or a list) from a template.
        format!("{}^{{commit}}", DEFAULT_REMOTE_BASES[0]),
        // Macro `format!`: builds or prints text (or a list) from a template.
        format!("{}^{{commit}}", DEFAULT_REMOTE_BASES[1]),
        // Macro `format!`: builds or prints text (or a list) from a template.
        format!("{DEFAULT_BASE}^{{commit}}"),
        // Macro `format!`: builds or prints text (or a list) from a template.
        format!("{UPSTREAM_BASE}^{{commit}}"),
    ];
}

/// What:
/// `fn commit_of_line(line: &str) -> Option<String>` reads one `git cat-file --batch-check` line:
/// the object name when the line is `<oid> commit <size>`,
/// `None` for `<input> missing` or `ambiguous`.
/// Why:
/// Only a line that says `commit` names a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commitOfLine = (line: string): string | undefined => { const [oid, kind] = line.split(/\s+/); return kind === 'commit' ? oid : undefined; };
/// ```
fn commit_of_line(line: &str) -> Option<String> {
    let mut words = line.split_whitespace();
    return match (words.next(), words.next()) {
        (Some(object), Some("commit")) => Some(object.to_string()),
        _ => None,
    };
}

/// What:
/// `fn run_git(environment, root, arguments, input) -> Result<Output, String>` runs Git within its bound.
/// Why:
/// Review finding (3a 9) and the owner's rule of 2026-11-03:
/// every Git call has a bound,
/// a timeout names what blocked and the command to run again,
/// and the child is always reaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGit(environment: NativeEnvironment, root: string, args: string[], input?: Buffer): Output  // throws a message
/// ```
pub(crate) fn run_git(
    environment: &NativeEnvironment,
    root: &Path,
    arguments: &[&str],
    input: Option<&[u8]>,
) -> Result<Output, String> {
    // Borrow `&environment.git.program`: lends the value without copying or giving it away.
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    // Typed binding: `command: Command`.
    let mut command: Command = Command::new(&environment.git.program);
    if environment.git.clean_environment {
        command.env_clear();
    }
    // What:     `|a, b| body` is a closure, an anonymous function (a TS arrow function); `|_|` ignores its argument. Closures can use variables from the enclosing function.
    // Why:      Short callbacks for iterator steps, error conversion and lazy defaults stay next to where they are used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (a, b) => body
    // ```
    // What:     `.iter()` walks a collection by reference without consuming it; `.into_iter()` consumes it and yields owned items; `.cloned()`/`.copied()` turn the borrowed items into owned copies.
    // Why:      The collection stays usable after the walk and no item is copied until it must be.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of list) { ... }  // or list.map(...)
    // ```
    // What:     Iterator and `Option` adapters such as `.map(f)`, `.filter(f)` and `.and_then(f)` transform or select items lazily with a closure.
    // Why:      They express one step of a pipeline without an index loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.map(f).filter(g)
    // ```
    for (name, value) in environment.git.environment.iter() {
        command.env(name.as_str(), value.as_str());
    }
    command.args(arguments).current_dir(root);
    // Typed binding: `bound: Bound`.
    // What: `bound.limit` is the ceiling the call may run in all, and `environment.git.bound` is its quiet window.
    // Why: a working call on a loaded host is waited for, and only a call showing no work or passing the ceiling ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = { limit: ceilingMs, what, rerun };
    // ```
    let bound: Bound = Bound {
        limit: std::time::Duration::from_secs(crate::git_refs::GIT_CALL_CEILING_SECONDS),
        // Macro `format!`: builds or prints text (or a list) from a template.
        what: format!(
            "`git {}` (cargo-shadow asks it which commit to compare with)",
            arguments.join(" ")
        ),
        // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
        rerun: crate::bounded_run::rerun_text(),
    };
    // Closure `|error|`: an anonymous function, like a TS arrow function.
    // Borrow `&mut command`: lends the value without copying or giving it away.
    // What:     `.map_err(f)` converts the error type of a `Result` with the function `f` and leaves a success untouched.
    // Why:      The function's own error type differs from the callee's, and `?` needs them to agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } catch (error) { throw new MyError(String(error)); }
    // ```
    // A cleared environment is rebuilt from the variables set on the command, which the scope launcher must be told.
    let ran = if environment.git.clean_environment {
        output_within_until_no_sign_of_work_clean_environment(
            &mut command,
            input,
            &bound,
            environment.git.bound,
        )
    } else {
        output_within_until_no_sign_of_work(&mut command, input, &bound, environment.git.bound)
    };
    return ran.map_err(run_error_text);
}

/// What:
/// `fn run_error_text(error: RunError) -> String` words a failed Git run:
/// the start failure of Git for an I/O error,
/// the error's own text for a timeout or another bound.
/// Why:
/// `Result::map_err` takes it by path instead of a closure.
fn run_error_text(error: RunError) -> String {
    return match error {
        RunError::Io(inner) => git_start_failure(inner),
        timed_out => timed_out.to_string(),
    };
}

/// How asking Git about one revision failed.
enum Candidate {
    /// Git answered that the revision names no commit (an ordinary negative answer).
    NotACommit,
    /// Git could not be asked or did not finish (a timeout,
    /// a start failure,
    /// a transport failure):
    /// nothing is known.
    Operational(
        /// What happened.
        String,
    ),
}

/// What:
/// `fn resolve_candidate(environment, root, base, starts) -> Result<String, Candidate>` asks Git which commit a revision names
/// and keeps an ordinary "no" apart from a failure to ask.
/// Why:
/// Review finding (4a 6):
/// a query that did not finish has not shown that the revision names no commit,
/// so the fallback must not go on to a lower candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveCandidate(environment: NativeEnvironment, root: string, base: string, starts: { count: number }): string  // throws Candidate
/// ```
fn resolve_candidate(
    environment: &NativeEnvironment,
    root: &Path,
    base: &str,
    starts: &Cell<u32>,
) -> Result<String, Candidate> {
    starts.set(starts.get() + 1);
    // `None`: the present or the absent value of an `Option`.
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Borrow `&[`: lends the value without copying or giving it away.
    // `.map_err(...)`: converts the callee's error into this function's error type.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let resolved = run_git(
        environment,
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &format!("{base}^{{commit}}"),
        ],
        None,
    )
    .map_err(Candidate::Operational)?;
    // `git rev-parse --verify --quiet` answers "not a commit" with exit 1 and no output (checked with Git 2.56.0 for a missing name and
    // for a missing upstream); any other end is a failed Git, not a negative answer (round 6, 5a F4).
    match resolved.status.code() {
        Some(0) => {}
        Some(1) => return Err(Candidate::NotACommit),
        Some(code) => {
            return Err(Candidate::Operational(format!(
                "`git rev-parse` for {base} ended with exit status {code}: {}; no other candidate was tried",
                String::from_utf8_lossy(&resolved.stderr).trim()
            )));
        }
        None => {
            return Err(Candidate::Operational(format!(
                "`git rev-parse` for {base} was ended by a signal ({}); no other candidate was tried",
                String::from_utf8_lossy(&resolved.stderr).trim()
            )));
        }
    }
    return Ok(String::from_utf8_lossy(&resolved.stdout).trim().to_string());
}

/// What:
/// `fn resolve_commit(environment, root, base, starts) -> Result<String, String>` asks Git which commit a revision names,
/// with the message to show when it names none.
/// Why:
/// Git resolves names and any explicit object the native reader could not verify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveCommit(environment: NativeEnvironment, root: string, base: string, starts: { count: number }): string  // throws a message
/// ```
fn resolve_commit(
    environment: &NativeEnvironment,
    root: &Path,
    base: &str,
    starts: &Cell<u32>,
) -> Result<String, String> {
    // `match`: picks the arm whose pattern fits the value.
    return match resolve_candidate(environment, root, base, starts) {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(commit) => Ok(commit),
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        Err(Candidate::NotACommit) => Err(not_a_commit_message(base)),
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        Err(Candidate::Operational(message)) => Err(message),
    };
}
/// What the one batched Git start answered.
enum Batch {
    /// Every candidate was answered:
    /// the commits of `origin/main`,
    /// `origin/master` and `HEAD`,
    /// and of `@{upstream}`
    /// (`None` when Git stopped at it because the branch has none,
    /// or it names no commit).
    Complete(
        /// The answers in the order of the batch inputs.
        Vec<Option<String>>,
    ),
    /// Git stopped before it answered every non-upstream candidate (a corrupt object,
    /// for example).
    /// Nothing can be concluded about the unanswered ones.
    Incomplete,
}

/// What:
/// `fn batch_answers(environment, root) -> Result<Batch, String>` starts Git once and returns,
/// for each input of `batch_inputs` in order,
/// the commit it names or `None`.
/// Why:
/// A line is `<oid> commit <size>` for a commit and `<input> missing` (or `ambiguous`) otherwise.
/// `@{upstream}` is last because Git stops with a fatal error on a branch without one,
/// after the earlier lines are printed:
/// a missing last line is that expected end,
/// but a missing earlier line means Git stopped early (review finding 3a 5),
/// and an unanswered higher-priority query is never read as a missing revision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function batchAnswers(environment: NativeEnvironment, root: string): Batch  // throws when git cannot start
/// ```
fn batch_answers(
    environment: &NativeEnvironment,
    root: &Path,
) -> Result<Batch, String> {
    // Typed binding: `inputs: [String; 4]`.
    let inputs: [String; 4] = batch_inputs();
    // `Some`: the present or the absent value of an `Option`.
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Borrow `&[`: lends the value without copying or giving it away.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let finished = run_git(
        environment,
        root,
        &["cat-file", "--batch-check"],
        Some(format!("{}\n", inputs.join("\n")).as_bytes()),
    )?;
    let text: String = String::from_utf8_lossy(&finished.stdout).to_string();
    // What:     `.collect()` gathers the items an iterator yields into a collection; the collection type (`Vec`, `String`, `BTreeSet`, ...) comes from the type the result is bound to or named in `::<...>`.
    // Why:      Iterator steps are lazy; `collect` is what actually runs them and builds the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Array.from(iterable)  // or [...iterable]
    // ```
    // Typed binding: `lines: Vec<&str>`.
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() < inputs.len() - 1 {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        return Ok(Batch::Incomplete);
    }
    // Closure `|position|`: an anonymous function, like a TS arrow function.
    // `.collect()`: runs the iterator and gathers the items into the bound collection type.
    // Iterator step (`.iter()`/`.into_iter()`/`.cloned()`): walks the collection by reference or copies the items.
    // Adapter `.map(`: transforms or selects items with a closure.
    // Typed binding: `answers: Vec<Option<String>>`.
    let mut answers: Vec<Option<String>> = Vec::new();
    for position in 0..inputs.len() {
        answers.push(lines.get(position).copied().and_then(commit_of_line));
    }
    // `Ok(...)`: builds the success or the failure variant of a `Result`.
    return Ok(Batch::Complete(answers));
}

/// What:
/// `fn resolve_sequentially(environment, root, starts) -> TrustBase` resolves the candidates one Git start each,
/// in priority order.
/// Why:
/// When the batch stopped early,
/// each candidate is asked on its own so a corrupt lower-priority one cannot hide a higher one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveSequentially(environment: NativeEnvironment, root: string, starts: { count: number }): TrustBase
/// ```
fn resolve_sequentially(
    environment: &NativeEnvironment,
    root: &Path,
    starts: &Cell<u32>,
) -> TrustBase {
    for candidate in [
        UPSTREAM_BASE,
        DEFAULT_REMOTE_BASES[0],
        DEFAULT_REMOTE_BASES[1],
    ] {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        match resolve_candidate(environment, root, candidate, starts) {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            Ok(commit) => {
                return TrustBase {
                    spelling: candidate.to_string(),
                    commit: Ok(commit),
                    git_starts: starts.get(),
                };
            }
            // `Err(...)`: builds the success or the failure variant of a `Result`.
            Err(Candidate::NotACommit) => {}
            // Review finding (4a 6): a query that did not finish says nothing about this candidate, so no lower one is chosen.
            Err(Candidate::Operational(message)) => {
                return TrustBase {
                    spelling: candidate.to_string(),
                    commit: Err(message),
                    git_starts: starts.get(),
                };
            }
        }
    }
    // Typed binding: `commit: Result<String, String>`.
    let commit: Result<String, String> = resolve_commit(environment, root, DEFAULT_BASE, starts);
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    return TrustBase {
        spelling: DEFAULT_BASE.to_string(),
        commit,
        git_starts: starts.get(),
    };
}

/// What:
/// `fn resolve_batch(environment, root, starts) -> TrustBase` chooses the base with one Git start:
/// `@{upstream}`,
/// else `origin/main`,
/// else `origin/master`,
/// else `HEAD`.
/// Why:
/// The reader of the files declined,
/// so Git answers,
/// and it answers all candidates at once;
/// only when Git stopped early does the choice fall back to one start per candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveBatch(environment: NativeEnvironment, root: string, starts: { count: number }): TrustBase
/// ```
fn resolve_batch(
    environment: &NativeEnvironment,
    root: &Path,
    starts: &Cell<u32>,
) -> TrustBase {
    starts.set(starts.get() + 1);
    // `match`: picks the arm whose pattern fits the value.
    // Typed binding: `answers: Vec<Option<String>>`.
    let answers: Vec<Option<String>> = match batch_answers(environment, root) {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(Batch::Complete(found)) => found,
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(Batch::Incomplete) => return resolve_sequentially(environment, root, starts),
        Err(message) => {
            return TrustBase {
                spelling: DEFAULT_BASE.to_string(),
                commit: Err(message),
                git_starts: starts.get(),
            };
        }
    };
    let order: [(usize, &str); 4] = [
        (3, UPSTREAM_BASE),
        (0, DEFAULT_REMOTE_BASES[0]),
        (1, DEFAULT_REMOTE_BASES[1]),
        (2, DEFAULT_BASE),
    ];
    for (position, spelling) in order {
        if let Some(Some(commit)) = answers.get(position) {
            return TrustBase {
                spelling: spelling.to_string(),
                commit: Ok(commit.clone()),
                git_starts: starts.get(),
            };
        }
    }
    return TrustBase {
        spelling: DEFAULT_BASE.to_string(),
        commit: Err(not_a_commit_message(DEFAULT_BASE)),
        git_starts: starts.get(),
    };
}

/// What:
/// `pub fn resolve_trust_base_with(root, in_ci, explicit, environment) -> TrustBase` chooses the revision whose lockfiles count
/// as trusted:
/// an explicit `CARGO_SHADOW_TRUST_BASE` wins;
/// otherwise CI compares with `HEAD` and a local run with `@{upstream}`,
/// else `origin/main`,
/// else `origin/master`,
/// else `HEAD`.
/// Why:
/// The choice is read from the repository's files (`git_refs.rs`) without starting Git,
/// by the owner's rule "Invoke real git as rarely as possible.";
/// Git verifies an explicit revision when the files cannot prove a full commit ID.
/// A layout or setting the reader cannot interpret also goes to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveTrustBaseWith(root, inCi, explicit, environment): TrustBase
/// ```
pub fn resolve_trust_base_with(
    root: &Path,
    in_ci: bool,
    explicit: Option<&str>,
    environment: &NativeEnvironment,
) -> TrustBase {
    // What:     `let name: Type = value;` declares a variable with an explicit type, written after a colon, as in TS.
    // Why:      The type is stated so the reader sees what the value is without tracing the right-hand side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: Type = value;
    // ```
    // What:     `Vec::new()`, `String::new()` and `BTreeSet::new()` build an empty owned collection; `Box::new(x)` puts a value on the heap behind an owning pointer (siblings: `Rc`/`Arc`, shared ownership; here one owner is enough).
    // Why:      An empty collection is filled below, or a value of a trait type is stored behind one pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list: string[] = [];   // or new Set() / new Map()
    // ```
    // What:     Integer types are fixed width: `i32`/`i64` signed, `u32`/`u64` unsigned, `usize` as wide as a memory address (siblings of each other); there is no automatic widening.
    // Why:      The width matches the API the value comes from or goes to: `usize` for indexes and lengths, `i64` for milliseconds, `i32` for process exit codes, `u32` for process ids and counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: number
    // ```
    // What:     `Cell<T>` holds a value that can be replaced through a shared reference (interior mutability; sibling: `RefCell<T>`, for non-copy values).
    // Why:      A method that takes `&self` still has to remember when it last made a request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: T[] / Set / Map / number
    // ```
    let starts: Cell<u32> = Cell::new(0);
    // An explicit base wins everywhere. A failed verification cannot select a different base.
    if let Some(found) = explicit
        && !found.trim().is_empty()
    {
        // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
        // Typed binding: `spelling: String`.
        let spelling: String = found.trim().to_string();
        // The native proof can decline for a tag, a missing object or a setting only Git reads.
        // Ask Git about that same revision in every such case.
        let commit = match exact_commit(root, &spelling, environment, &starts) {
            Some(object) => Ok(object),
            None => resolve_commit(environment, root, &spelling, &starts),
        };
        return TrustBase {
            spelling,
            commit,
            git_starts: starts.get(),
        };
    }
    // The files answer for the plain layouts.
    // What: `match native_base_counting(...)` runs the arm whose pattern fits the choice the files made, or the refusal they gave.
    // Why: a refusal is worth saying out loud, and it is the only place that knows the reason the files were not enough.
    match native_base_counting(root, in_ci, environment, &starts) {
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        Ok(native) => {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            return TrustBase {
                spelling: native.spelling,
                commit: native.commit,
                git_starts: starts.get(),
            };
        }
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        // What: `declined_message(&reason)` is the line that says why the files did not answer, and `eprintln!` writes it to the log the crate already writes.
        // Why: a run that asks Git says so, and the reason names the file and the setting that made the files decline (issue 6555).
        Err(reason) => eprintln!("{WARNING_LEAD}{}", declined_message(&reason)),
    }
    // CI keeps its base.
    if in_ci {
        // Borrow `&starts`: lends the value without copying or giving it away.
        // Typed binding: `commit: Result<String, String>`.
        let commit: Result<String, String> =
            resolve_commit(environment, root, DEFAULT_BASE, &starts);
        // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
        return TrustBase {
            spelling: DEFAULT_BASE.to_string(),
            commit,
            git_starts: starts.get(),
        };
    }
    // Delegated pick (2026-11-03): a local run compares with what is already on the upstream branch, so a lockfile that arrived
    // with a commit not pushed yet is new since the base; the first candidate that names a commit wins.
    // One Git start answers every candidate (review finding 2a 13).
    return resolve_batch(environment, root, &starts);
}
