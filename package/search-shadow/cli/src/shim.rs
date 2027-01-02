//! What:
//! The shadow mode:
//! when the binary is started under a shadowed name (`rg` / `grep` / `find` and so on),
//! it checks the policy,
//! finds the real tool on PATH,
//! lowers its own disk priority to the lowest best-effort level,
//! and replaces itself with the real tool (which inherits that priority).
//! A lone version or help flag instead runs the real tool as a child
//! and then adds the shadow's own line or section (`announce.rs`).
//! A run whose standard output is not a terminal runs the real tool as a child too,
//! and passes its output on up to a cap (`output_cap.rs`);
//! a terminal's output is never capped,
//! so there the process is still replaced,
//! and `ncdu` takes that same start whatever its output is,
//! because its export is one document that a byte count would break.
//! Why:
//! Every search an agent or a script starts goes through here,
//! so a broad search yields the disk to the desktop instead of stalling it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim.ts
//! export function runShim(name: string, args: Buffer[]): number { ... }
//! ```

/// What:
/// `use std::env;` imports the module for the process environment
/// (variables / arguments / the working directory).
/// Why:
/// We read PATH,
/// the escape-hatch variable and the working directory.
/// `env::var_os` is the reader that answers the variable as operating-system text,
/// so a value that is not valid UTF-8 is still a value (issue 6775).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env and process.cwd() are globals in Node.
/// ```
use std::env;

/// Imports the owned operating-system text type (see `launch.rs`),
/// which holds a value such as `PATH` whatever bytes it carries.
use std::ffi::OsString;

/// Imports the file-system module for the symlink resolution and the stdin check.
use std::fs;

/// Imports the owned path type.
use std::path::PathBuf;

/// Imports the check for a lone version or help flag and the runner that adds the shadow's text after it.
use crate::announce::{
    announcement_for,
    run_announced,
};

/// Imports the output cap:
/// the decision that turns it on for each stream and the runner that passes the tool's streams on up to it.
use crate::output_cap::{
    CappedStreams,
    run_capped,
    streams_to_cap,
};

/// Imports the escape-hatch variable name and the exit codes the shim returns.
use crate::constants::{
    ALLOW_WIDE_VARIABLE,
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
    REFUSED_EXIT_CODE,
};

/// Imports the function that replaces the process with the real tool.
use crate::launch::replace_process;

/// Imports the record every policy reads and the function that asks the policies for a refusal.
use crate::policy::{
    Invocation,
    refusal_for,
};

/// Imports the kind of standard input a tool would read.
use crate::stdin_kind::StdinKind;

/// What:
/// The next `use` imports the reader of ripgrep's configuration file and the record it answers with.
/// Why:
/// ripgrep prepends that file's words to the command line,
/// so the policy has to see them before it decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fromEnvironment, RipgrepConfig } from './rg-config.ts';
/// ```
/// Imports the reader of ripgrep's configuration file.
use crate::rg_config;
/// Imports the type the policy passes on,
/// read from that configuration file.
use crate::rg_config::RipgrepConfig;

/// Imports the arrival rules:
/// the marker a shadow leaves for the program it starts,
/// whether that arrival stops this run and why,
/// the line printed on arrival and the exit code.
use crate::shadow_identity::{
    ARRIVAL_EXIT_CODE,
    Arrival,
    ArrivalStop,
    arrival_at_this_process,
    arrival_handed_on_at_its_cap,
    arrival_line,
    arrival_stop,
};

/// Imports the rewrite that keeps a link-following walk from going round a circle while still searching every file.
use crate::follow_links::rewrite_following_walk_with_configuration;

/// Imports the function that lowers the disk priority.
use crate::priority::lower_disk_priority;

/// Imports the shortcut that answers a summarized `du` total from the file system instead of a walk.
use crate::du_total::answer_du_total;

/// Imports the parts a refused start prints,
/// and the reason they describe.
use crate::refused_start::RefusedStart;

/// Imports the PATH lookup that finds the real tool.
use crate::real_binary::find_in_path;

/// What:
/// `fn own_real_path() -> PathBuf` declares a private function returning an owned path.
/// Why:
/// The PATH search skips every entry that resolves to this executable,
/// so it needs this executable's final resolved path.
/// Falls back to an empty path,
/// which matches nothing,
/// if the system cannot say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownRealPath(): string { return fs.realpathSync(process.execPath); }
/// ```
fn own_real_path() -> PathBuf {
    // What:     `if let Ok(executable) = env::current_exe()` runs the block when the system can name the running
    // executable; `Ok(x)` unwraps the success case of a `Result`.
    // Why:      On Linux this is already the symlink target, never the `rg` link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let executable; try { executable = process.execPath; } catch {}
    // ```
    if let Ok(executable) = env::current_exe() {
        // `&executable` lends the path; on success the resolved path is returned.
        if let Ok(real) = fs::canonicalize(&executable) {
            return real;
        }
        return executable;
    }
    return PathBuf::new();
}

/// What:
/// `fn stdin_kind() -> StdinKind` declares a private function returning which kind of thing standard input is
/// attached to.
/// Why:
/// The policies decide on it:
/// with a pipe and no path a search reads the input and walks nothing,
/// and with a pipe and a named path ripgrep ignores the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stdinKind(): StdinKind { return StdinKind.of(fs.statSync('/proc/self/fd/0').fileType); }
/// ```
fn stdin_kind() -> StdinKind {
    // What:     `/proc/self/fd/0` is a Linux path that stands for whatever file descriptor 0 (stdin) is attached to;
    // `fs::metadata` follows it to the real object. `if let Ok(metadata)` runs the block on success.
    // Why:      Reading the type avoids touching the stream. A closed stdin simply fails and counts as "no input".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const s = fs.statSync('/proc/self/fd/0', { throwIfNoEntry: false });
    // ```
    if let Ok(metadata) = fs::metadata("/proc/self/fd/0") {
        return StdinKind::of(&metadata.file_type());
    }
    return StdinKind::None;
}

/// What:
/// `pub fn run_shim(name: &str, arguments: Vec<OsString>) -> i32` declares a public function.
/// `Vec<OsString>` is an owned growable list of operating-system texts,
/// and the function takes ownership of it (the sibling `&[OsString]` would only borrow).
/// It returns `i32`,
/// the exit code.
/// Why:
/// On success it never returns (the process is replaced by the real tool),
/// so a returned value is always a refusal or a failure.
/// `Vec` and not a borrow because the arguments are moved into the launch list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runShim(name: string, args: Buffer[]): number { ... }
/// ```
pub fn run_shim(
    name: &str,
    arguments: Vec<OsString>,
) -> i32 {
    // The arrival rule comes before anything else, whatever the policies or the arguments would have said: a shadow
    // that a shadow started is inside one chain of starts (`shadow_identity.rs`), and it either stops in one line or
    // runs.
    // What:     `arrival_at_this_process()` answers the marker left for this very process (after a replacement) or for
    // its parent (after a child start), or nothing when no shadow started it.
    // Why:      Both the stop below and the announcement gate further down read the same answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = arrivalAtThisProcess();
    // const inAChain = arrival !== undefined;
    // ```
    let arrival: Option<Arrival> = arrival_at_this_process();
    // What:     `arrival.is_some()` asks the `Option` whether it holds a value (its sibling question is `is_none()`).
    // Why:      A shadow that a script handed to us under another name still sits in a chain, and the announcement
    // below belongs to the shadow the user started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inAChain = arrival !== undefined;
    // ```
    let in_a_chain: bool = arrival.is_some();
    if let Some(found) = &arrival
        && let Some(stop) = arrival_stop(found, name)
    {
        eprintln!("{}", arrival_line(name, found, stop, crate::own_identity()));
        return ARRIVAL_EXIT_CODE;
    }
    // The same marker, handed on through a program this shadow's chain started: a `grep` script that runs this shadow as a
    // child of its own is a process the marker does not name, so the count is what ends the ring it makes.
    if let Some(found) = arrival_handed_on_at_its_cap() {
        eprintln!(
            "{}",
            arrival_line(
                name,
                &found,
                ArrivalStop::TooManyHopsThroughAnotherProcess,
                crate::own_identity()
            )
        );
        return ARRIVAL_EXIT_CODE;
    }

    // What:     `env::var_os("PATH")` reads the PATH variable as operating-system text (an `OsString`, whose
    // borrowed sibling is `OsStr` and whose text-only cousin is `String`) and answers `Option`: `Some(value)` when
    // the variable is there, whatever its bytes, and `None` when it is not there at all.
    // Why:      `env::var` refuses a value that is not valid UTF-8 and answers the same error a missing variable
    // gives, so it cannot tell the two apart and reads a list that is not text as an empty list (issue 6775).
    // Gotcha:   `Some("")` and `None` are different states: an empty value is one empty entry, while `None` is no
    // list at all, and the lookup's line below says which one it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathVariable: Buffer | undefined = process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH);
    // ```
    let path_variable: Option<OsString> = env::var_os("PATH");
    let own_path: PathBuf = own_real_path();

    // The policy sees lossy text copies of the arguments; the launch below uses the original bytes.
    let mut readable_arguments: Vec<String> = Vec::new();
    for argument in &arguments {
        // `argument.to_string_lossy().to_string()` converts to text, replacing invalid UTF-8 with a placeholder.
        readable_arguments.push(argument.to_string_lossy().to_string());
    }

    // What:     `if name == "rg"` runs the configuration read only for the tool that has one.
    // Why:      `RIPGREP_CONFIG_PATH` names ripgrep's own file, and the other shadowed tools would pay a read for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ripgrepConfig: RipgrepConfig = name === 'rg' ? fromEnvironment(readableArguments) : { kind: 'not-read' };
    // ```
    let ripgrep_config: RipgrepConfig = if name == "rg" {
        rg_config::from_environment(&readable_arguments)
    } else {
        RipgrepConfig::NotRead
    };

    // What:     `Invocation { ... }` builds the record every policy reads. `.to_string()` makes an owned copy of the tool name;
    // `env::var("HOME").unwrap_or_default()` reads HOME as text (empty when unset) and `PathBuf::from(...)` turns
    // text into an owned path.
    // Why:      One value carries the facts the policies need: the arguments, the escape hatch, the stdin kind, and where
    // the tool will run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invocation = { name, arguments: readableArguments, allowWide, stdin: stdinKind(), workingDirectory: process.cwd(), home: process.env.HOME ?? '', ripgrepConfig };
    // ```
    let invocation: Invocation = Invocation {
        name: name.to_string(),
        arguments: readable_arguments,
        allow_wide: env::var(ALLOW_WIDE_VARIABLE).unwrap_or_default() == "1",
        stdin: stdin_kind(),
        working_directory: env::current_dir().unwrap_or_default(),
        home: PathBuf::from(env::var("HOME").unwrap_or_default()),
        ripgrep_config,
    };

    // What:     `if let Some(message) = refusal_for(&invocation)` runs the block when a policy returned a refusal message.
    // `&invocation` lends the record; `eprintln!` prints a line to standard error (a macro, hence `!`).
    // Why:      Tell the caller why the tool did not run, then stop with the refusal exit code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = refusalFor(invocation);
    // if (message !== undefined) { console.error(message); return 2; }
    // ```
    if let Some(message) = refusal_for(&invocation) {
        eprintln!("{message}");
        return REFUSED_EXIT_CODE;
    }

    // What:     `let mut found: Option<PathBuf> = None;` starts the answer as the absent case (`None`, the sibling of
    // `Some`); the `if let Some(value) = &path_variable` block below replaces it when the variable is there, and
    // `value.as_os_str()` lends the owned value in the borrowed form the lookup reads.
    // Why:      With no PATH there is no list of folders to search, and the shadow keeps no default path of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: string | undefined = undefined;
    // if (pathVariable !== undefined) found = findInPath(name, pathVariable, ownPath);
    // ```
    let mut found: Option<PathBuf> = None;
    if let Some(value) = &path_variable {
        found = find_in_path(name, value, &own_path);
    }

    // What:     `if found.is_none()` runs for a lookup that answered the absent case; the `if path_variable.is_none()`
    // inside chooses between the two states that produce it.
    // Why:      A person whose search found nothing has to be told which state they are in: no `PATH` at all, or a
    // `PATH` that was read and holds no real tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found === undefined) {
    //   if (pathVariable === undefined) console.error('PATH is not set ...');
    //   else console.error('no real tool found on PATH ...');
    //   return 127;
    // }
    // ```
    if found.is_none() {
        if path_variable.is_none() {
            eprintln!(
                "search-shadow: PATH is not set, so there is no list of folders to look for the real `{name}` on (the shadow links themselves are skipped). The shadow keeps no default path of its own; set PATH and run the search again."
            );
        } else {
            eprintln!(
                "search-shadow: no real `{name}` found on PATH (the shadow links themselves are skipped). Install `{name}` or fix PATH."
            );
        }
        return NOT_FOUND_EXIT_CODE;
    }

    // What:     `.unwrap_or_default()` takes the path out of `Some`, and substitutes an empty path only in the absent
    // case, which the block above already returned from.
    // Why:      `real` holds the program this run replaces itself with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real: string = found ?? '';
    // ```
    let real: PathBuf = found.unwrap_or_default();

    // What:     `rewrite_following_walk_with_configuration` answers `Some(rewrite)` only when the arguments or
    // ripgrep's configuration file ask to follow links;
    // otherwise it returns at once from the flags alone and the original list is launched unchanged.
    // Why:      A following walk must read each file once and end instead of going round a link circle, while a
    // normal search must keep its two-millisecond start and pay nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rewrite = rewriteFollowingWalk(name, args, cwd);
    // if (rewrite) { if (rewrite.notice) console.error(rewrite.notice); args = rewrite.arguments; }
    // ```
    let configuration_follows: bool = if name == "rg" {
        crate::follow_links::rg_writer::configuration_follows_links(&invocation.ripgrep_config)
    } else {
        false
    };
    let mut launch_arguments: Vec<OsString> = arguments;
    if let Some(rewrite) = rewrite_following_walk_with_configuration(
        name,
        &launch_arguments,
        &invocation.working_directory,
        configuration_follows,
    ) {
        if let Some(notice) = &rewrite.notice {
            eprintln!("{notice}");
        }
        launch_arguments = rewrite.arguments;
    }

    // What:     `lower_disk_priority();` lowers this process's disk priority and ignores whether the kernel accepted it.
    // Why:      The real tool inherits the priority through the process replacement below. If the kernel refuses (an old
    // kernel, a sandbox), the search simply runs at normal priority, which is still correct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lowerDiskPriority(); // best effort, result ignored
    // ```
    lower_disk_priority();

    // What:     `answer_du_total(name, &launch_arguments)` answers `Some(exit_code)` only for a summarized `du`
    // total whose folder is a file system root or holds one below it;
    // every other `du` command and every other tool answers `None` and falls through to the real tool.
    // Why:      A `du` over the shared build folder held a run for twenty minutes while its file system already
    // knows the size; all other commands must keep `du`'s own output and walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = answerDuTotal(name, args);
    // if (answer !== undefined) return answer;
    // ```
    if let Some(exit_code) = answer_du_total(name, &launch_arguments) {
        return exit_code;
    }

    // What:     `announcement_for(name, &launch_arguments)` answers with `Some(kind)` only when the whole argument list is
    // one version or help flag of this tool, and `!in_a_chain` keeps a shadow that a script of the family reached from
    // adding a second line beside the one the shadow the user started prints.
    // Why:      Such a run starts the real tool as a child and then adds the shadow's own line or section (see
    // `announce.rs`); every other run falls through to the process replacement below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = inAChain ? undefined : announcementFor(name, args);
    // if (kind !== undefined) return runAnnounced(name, real, args, kind);
    // ```
    if !in_a_chain && let Some(announcement) = announcement_for(name, &launch_arguments) {
        return run_announced(name, &real, &launch_arguments, announcement);
    }

    // What:     `streams_to_cap(name)` asks, for each of this run's two streams, whether it goes somewhere a person is
    // not watching, and whether this name is the one the cap never stops;
    // `capped.any()` asks whether that is true of at least one of them,
    // and `run_capped` then runs the real tool through the cap with those two answers.
    // `!in_a_chain` keeps a shadow that a script of the family reached from capping a second time.
    // Why:      A stream nothing is watching is what filled a 16 GiB tmpfs with 13,328,044,032 bytes of `rg` output
    // (issue 3474, answered by the owner "Cap its output" on 2026-11-10),
    // and the owner's answer of 2026-12-01 gave the messages a bound of their own.
    // A stream on a terminal is left alone, because capping there would cost the real tool its terminal
    // (colors, and a full-screen tool such as `ncdu`),
    // so a run with a terminal on each stream still replaces this process with the real tool.
    // `ncdu` is left alone wherever its streams go, because without a terminal its only working mode is an export,
    // and a document cut at a byte count is not a valid one
    // (the owner's answer of 2026-12-01T08:32:17-05:00).
    // The name comes from the program's own start (`invoked_name`), so nothing of `ncdu`'s arguments is read.
    // A shadow inside a chain writes into the pipes of the shadow that started it, so the outer cap already bounds those
    // bytes, and a second process there would add two pipe copies and a second stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capped = streamsToCap(name);
    // if (!inAChain && capped.any()) return runCapped(name, real, args, capped);
    // ```
    let capped: CappedStreams = streams_to_cap(name);
    if !in_a_chain && capped.any() {
        return run_capped(name, &real, &launch_arguments, capped);
    }

    // A returned value here means the launch failed; success replaced the process. `&real` and `&arguments` lend the
    // path and the argument list without giving them away, and `name` is the tool the arrival marker of that start
    // names.
    let fault = replace_process(&real, &launch_arguments, name);
    // What:     `RefusedStart { ... }` puts the tool a person typed, the program the lookup chose and the reason
    // together, and `.parts()` is what this crate prints for a start that did not happen.
    // Why:      The exec path and the spawn path must read the same for the same fault.
    let refused: RefusedStart = RefusedStart {
        tool: name.to_string(),
        program: real,
        fault,
    };
    // What:     `refused.say()` writes every part of the refused start to standard error, each on its own line.
    // Why:      The parts and their line ends live in one place, so both start paths print the same text.
    refused.say();
    return EXEC_FAILED_EXIT_CODE;
}
