//! What:
//!     Hands one command line to today's TypeScript program in this checkout.
//! Why:
//!     Every command this program does not answer itself runs there unchanged,
//!     because `exec` replaces this process with Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hand-over.ts: export function handOver(): never { exec('node', [cliPath, ...process.argv.slice(2)]); }
//! ```

/// Import the string types that carry one argument without requiring UTF-8.
/// What:
///     `OsStr` is a borrowed operating-system string and `OsString` owns one.
///     Their sibling `String` can hold only UTF-8 text,
/// which a command line need not be.
/// Why:
///     Every argument is handed to Node exactly as the caller wrote it,
///     including bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.argv values are strings, and the raw bytes come from /proc/self/cmdline.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// Import the filesystem call that reads the parent process's executable link.
/// What:
///     `std::fs::read_link` reads a symbolic link's target without following it.
///     Its sibling `read_to_string` reads file contents.
/// Why:
///     On Linux `/proc/<parent>/exe` names the Node that started this wrapper when `PATH` holds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readlinkSync } from 'node:fs';
/// ```
use std::fs;

/// Import the error type and its `NotFound` kind.
/// What:
///     `io::Error` is the standard library's input/output failure value and `io::ErrorKind::NotFound`
///     is its name for "the system found no such program or file".
///     Its siblings are the other `ErrorKind` values,
/// such as `PermissionDenied`.
/// Why:
///     A missing `node` on `PATH` is the one failure that falls back to the parent Node;
///     any other failure is reported with its own cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws an Error with `error.code === 'ENOENT'`.
/// ```
use std::io::{
    self,
    ErrorKind,
};

/// Import the Unix extension that turns a configured command into the current process.
/// What:
///     `CommandExt::exec` replaces the running program's memory with the new program's image,
///     keeping its process number.
///     Its sibling `Command::spawn` starts a second process and returns a handle to it.
/// Why:
///     Replacing this process keeps the caller's signals reaching Node once and preserves its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: there is no one-process replacement in child_process; process.binding('uv') execve is internal.
/// ```
use std::os::unix::process::CommandExt;

/// Import the function that returns the number of the process that started this one.
/// What:
///     `parent_id()` is the operating system's parent process number.
///     Its sibling is `std::process::id()`,
/// this process's own number.
/// Why:
///     The executable of that parent is the Node to use when `PATH` holds no `node`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.ppid.
/// ```
use std::os::unix::process::parent_id;

/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments or walk ancestors.
/// Why:
///     The TypeScript program and Node are found as paths and passed to the command builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, dirname } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the builder that describes a program to start.
/// What:
///     `std::process::Command` collects the program,
/// its arguments and its inherited settings
///     before `.exec()` replaces this process.
///     Its sibling `Child` is the handle `spawn` returns.
/// Why:
///     It passes each argument as an `OsStr` without a shell or text conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn() takes a program and an array of arguments.
/// ```
use std::process::Command;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
/// environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Node receives the caller's arguments,
/// environment and folder rather than this process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the helpers that give a started program the caller's environment,
/// folder and PATH folders.
/// What:
///     `configure_command_for` clears the inherited environment and copies who asked's entries and folder,
///     and `path_folders_for` splits one variable of who asked into path folders.
///     Their sibling is this file's Node command builder.
/// Why:
///     Node runs with the caller's environment and folder,
/// and the cache-link lookup reads the caller's PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/starting_programs_and_ssh/configuring_a_started_program.rs
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    configure_command_for,
    path_folders_for,
};

/// The TypeScript program's path from the checkout root.
/// What:
///     This relative path names today's `mvm` source file.
/// Why:
///     Walking up from the built executable finds the checkout that built it and this file inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TODAY_PROGRAM_FROM_CHECKOUT_ROOT = 'package/mvm/cli/src/cli.ts';
/// ```
const TODAY_PROGRAM_FROM_CHECKOUT_ROOT: &str = "package/mvm/cli/src/cli.ts";

/// This crate's manifest path from the checkout root.
/// What:
///     This relative path marks the checkout this executable belongs to.
/// Why:
///     The first ancestor holding it is this checkout's root,
/// so a missing script stops there instead of searching outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT = 'package/mvm/cli-rust/Cargo.toml';
/// ```
const OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT: &str = "package/mvm/cli-rust/Cargo.toml";

/// The program name of Node,
/// as the pnpm shim and `cli.ts`'s shebang look it up on `PATH`.
/// What:
///     This is the word `env node` and the `mvm` shim give the system to find.
/// Why:
///     One name keeps the lookup the same as today's callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_PROGRAM = 'node';
/// ```
const NODE_PROGRAM: &str = "node";

/// Find today's TypeScript program and hand the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = todayProgramPath();
/// handOver(program);
/// ```
pub(crate) fn run(
    who: &WhoAsked,
    started_by: Option<&OsStr>,
    executable: Result<PathBuf, io::Error>,
) -> Result<(), String> {
    // What:     this running executable's path, or the refusal naming its missing answer.
    // Why:      the hand-over looks for its checkout from the executable's link and folder.
    let resolved_executable: PathBuf = executable.map_err(explain_missing_current_exe)?;
    // What:     find the checkout's TypeScript program.
    // Why:      the hand-over needs the file path Node will run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = todayProgramPath();
    // ```
    let program: PathBuf = today_program_path(who, resolved_executable.as_path(), started_by)?;
    // What:     hand the call over, which returns only when it could not.
    // Why:      a failure is the only value this function's caller ever sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOver(program);
    // ```
    return hand_over(who, program.as_path());
}

/// Explain a failure to read this executable's own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainMissingCurrentExe(error: Error): string { return `mvm: cannot tell ...`; }
/// ```
fn explain_missing_current_exe(error: io::Error) -> String {
    // What:     build the refusal text around the operating system's error.
    // Why:      the reader learns what was looked for, where, and the build command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `mvm: cannot tell where this mvm executable is (${error}), ...`;
    // ```
    return format!(
        "mvm: cannot tell where this mvm executable is ({error}), so it cannot find {TODAY_PROGRAM_FROM_CHECKOUT_ROOT}; build mvm inside a checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`"
    );
}

/// What today's program is,
/// seen from one starting folder.
/// Why:
///     The nearest folder holding this crate's manifest bounds the search:
///     a checkout without the TypeScript file is a refusal there,
///     never a reason to walk into a folder above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutLookup = { found: string } | { boundary: string } | undefined;
/// ```
enum CheckoutLookup {
    /// The TypeScript program of the checkout the walk found.
    Found {
        /// The found TypeScript program's path.
        program: PathBuf,
    },
    /// The checkout root the walk stopped at,
    /// holding no TypeScript program.
    Boundary {
        /// The root of the checkout that holds no TypeScript program.
        root: PathBuf,
    },
}

/// Find the TypeScript program at or above one starting path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutProgramFrom(start: string): CheckoutLookup {
///   for (const folder of ancestors(start)) {
///     if (!isFile(join(folder, MANIFEST))) continue;
///     const candidate = join(folder, TODAY_PROGRAM);
///     return isFile(candidate) ? { found: candidate } : { boundary: folder };
///   }
/// }
/// ```
fn checkout_program_from(start: &Path) -> Option<CheckoutLookup> {
    // What:     walk the starting path and each folder above it.
    // Why:      the caller and the built program each stand inside their checkout.
    for ancestor in start.ancestors() {
        // What:     ask whether this ancestor holds this crate's manifest.
        // Why:      the nearest such folder is the checkout root of this walk.
        if !ancestor
            .join(OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT)
            .is_file()
        {
            continue;
        }
        // What:     join the checkout-relative program path onto this root.
        // Why:      a file there is today's program for this walk.
        let candidate: PathBuf = ancestor.join(TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
        if candidate.is_file() {
            // The helpful result is this candidate itself.
            return Some(CheckoutLookup::Found {
                program: candidate,
            });
        }
        // The boundary result names the checkout root that holds no program.
        return Some(CheckoutLookup::Boundary {
            root: ancestor.to_path_buf(),
        });
    }
    // No folder above the start holds this crate, so this walk found no checkout.
    return None;
}

/// The checkout root whose `.cache/mvm-bin` link started this program,
/// if any.
///
/// What:
///     `checkout_whose_link_started_this` answers the checkout root behind the name this program was started under
///     or behind a `.cache/mvm-bin` link on who asked's PATH.
/// Why:
///     From outside every checkout,
///     that checkout's TypeScript program is the one beside the link that started this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutWhoseLinkStartedThis(who, executable, startedBy): string | undefined { ... }
/// ```
fn checkout_whose_link_started_this(
    who: &WhoAsked,
    executable: &Path,
    started_by: Option<&OsStr>,
) -> Option<PathBuf> {
    // What:     the name this process was started under, when the caller gave one.
    // Why:      a shell or test that starts the `.cache/mvm-bin` link names that link in argv[0].
    let started_by_path: PathBuf = PathBuf::from(started_by?);
    // What:     take the root behind a `.cache/mvm-bin` argv[0] when it names one.
    // Why:      that root is the main checkout whose link started this program.
    if fs::canonicalize(started_by_path.as_path()).ok() == Some(executable.to_path_buf())
        && let Some(root) = root_of_cache_link(started_by_path.as_path())
    {
        return Some(root);
    }
    // What:     read who asked's PATH as folders when argv[0] holds no link path.
    // Why:      a shell that found `mvm` on PATH may pass only the bare word.
    for folder in path_folders_for(who, "PATH") {
        // What:     name the `mvm` a cache-link folder on PATH holds.
        // Why:      only that link, not any other `mvm` on PATH, names a checkout here.
        let linked: PathBuf = folder.join("mvm");
        // What:     compare the link's real file with this running executable.
        // Why:      PATH may hold several cache links; only ours started this process.
        if fs::canonicalize(linked.as_path()).ok() != Some(executable.to_path_buf()) {
            continue;
        }
        // What:     take the root behind this PATH folder when it is a cache link.
        // Why:      its program is the one this process runs.
        if let Some(root) = root_of_cache_link(linked.as_path()) {
            return Some(root);
        }
    }
    // Neither argv[0] nor PATH names a cache link that started this program.
    return None;
}

/// The checkout root behind a `<root>/.cache/mvm-bin/mvm` path,
/// if it is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootOfCacheLink(path: string): string | undefined {
///   const parts = path.split('/');
///   return parts.at(-1) === 'mvm' && parts.at(-2) === 'mvm-bin' && parts.at(-3) === '.cache'
///     ? parts.slice(0, -3).join('/') : undefined;
/// }
/// ```
fn root_of_cache_link(link: &Path) -> Option<PathBuf> {
    // What:     take the link's folder, its parent and the folder above that.
    // Why:      the three last names must be `mvm`, `mvm-bin` and `.cache` in that order.
    let bin_folder: &Path = link.parent()?;
    let cache_folder: &Path = bin_folder.parent()?;
    let root: &Path = cache_folder.parent()?;
    // What:     compare each last name with the cache link's own names.
    // Why:      any other `mvm` path names no checkout by this rule.
    if link.file_name() != Some(OsStr::new("mvm"))
        || bin_folder.file_name() != Some(OsStr::new("mvm-bin"))
        || cache_folder.file_name() != Some(OsStr::new(".cache"))
    {
        return None;
    }
    // What:     resolve the root's own links so the program path stands beside the checkout.
    // Why:      the caller may name the root through a linked folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return realpathSync(root);
    // ```
    return Some(match fs::canonicalize(root) {
        // The resolved root is the answer.
        Ok(resolved) => resolved,
        // An unresolvable root is answered as written.
        Err(_) => root.to_path_buf(),
    });
}

/// What:
///     `today_program_path` finds today's TypeScript program:
///     the caller's checkout first,
///     then the checkout whose cache link started this program,
///     then the checkout holding this executable,
///     then the checkout this executable was built in.
/// Why:
///     A call from inside a checkout runs that checkout's TypeScript program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function todayProgramPath(who, executable, startedBy): string { ... }
/// ```
fn today_program_path(
    who: &WhoAsked,
    executable: &Path,
    started_by: Option<&OsStr>,
) -> Result<PathBuf, String> {
    // What:     the caller's working folder, when the request names one.
    // Why:      a call from a checkout has the folder inside that checkout.
    if let Some(cwd) = who.working_folder() {
        match checkout_program_from(cwd) {
            // The caller's checkout holds the program to run.
            Some(CheckoutLookup::Found {
                program,
            }) => return Ok(program),
            // The caller's checkout holds no program; refuse there, naming it.
            Some(CheckoutLookup::Boundary {
                root,
            }) => {
                return Err(boundary_refusal(root.as_path(), executable));
            }
            // The caller stands in no checkout of this repository.
            None => {}
        }
    }
    // What:     look for the main checkout whose cache link started this program.
    // Why:      from outside every checkout, that checkout's program is the one beside the link.
    if let Some(root) = checkout_whose_link_started_this(who, executable, started_by) {
        // What:     join the checkout-relative program path onto that root.
        // Why:      a file there is today's program for this link.
        let candidate: PathBuf = root.join(TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
        if candidate.is_file() {
            // The link's checkout holds the program to run.
            return Ok(candidate);
        }
    }
    // What:     look up from this executable's own folder.
    // Why:      a program built inside a checkout sits under that checkout's `target/`.
    match checkout_program_from(executable) {
        // The checkout holding this executable holds its program.
        Some(CheckoutLookup::Found {
            program,
        }) => return Ok(program),
        // That checkout holds no program; refuse there, naming it.
        Some(CheckoutLookup::Boundary {
            root,
        }) => {
            return Err(boundary_refusal(root.as_path(), executable));
        }
        // This executable stands in no checkout of this repository.
        None => {}
    }
    // What:     take the checkout this program was built in, baked in at compile time.
    // Why:      an installed program keeps a way back to a checkout that holds today's program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builtRoot = resolve(process.env.CARGO_MANIFEST_DIR, '../../..');
    // ```
    let built_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("this crate stands three folders below its checkout root")
        .to_path_buf();
    // What:     join the checkout-relative program path onto the build root.
    // Why:      a file there is today's program of the checkout that built this program.
    let built_program: PathBuf = built_root.join(TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
    if built_program.is_file() {
        // The build checkout holds the program to run.
        return Ok(built_program);
    }
    // What:     return one sentence naming each place looked and what to do.
    // Why:      the caller learns what is missing and how a checkout or install supplies it.
    return Err(format!(
        "mvm: looked for {TODAY_PROGRAM_FROM_CHECKOUT_ROOT} in the checkout you stand in, in the checkout whose .cache/mvm-bin link started this mvm, beside this executable ({}) and in the checkout this mvm was built in ({}), and found none; run mvm from inside a checkout of this repository, or build and install it from main with `pants --no-pantsd run //package/mvm/cli-rust:install -- --program <file> --commit <hash>`",
        executable.display(),
        built_root.display(),
    ));
}

/// Refuse a checkout that holds this crate but no TypeScript program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundaryRefusal(root: string, executable: string): string {
///   return `mvm: looked for ... in the checkout at ${root} (of executable ${executable}) and found none; ...`;
/// }
/// ```
fn boundary_refusal(
    root: &Path,
    executable: &Path,
) -> String {
    return format!(
        "mvm: looked for {TODAY_PROGRAM_FROM_CHECKOUT_ROOT} in the checkout at {} (of executable {}) and found none; build mvm inside that checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`",
        root.display(),
        executable.display(),
    );
}

/// What:
///     `hand_over` hands the caller's arguments to Node running today's TypeScript program.
/// Why:
///     Every command this program does not answer itself runs there unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(who, program): never { ... }
/// ```
fn hand_over(
    who: &WhoAsked,
    program: &Path,
) -> Result<(), String> {
    // What:     the caller's arguments unchanged and in order.
    // Why:      `Command::arg` takes its arguments without interpreting bytes as UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsList = process.argv.slice(2);
    // ```
    let arguments: Vec<OsString> = who.words().to_vec();
    // What:     try Node found as `node` on `PATH`, with the script path inserted before the arguments.
    // Why:      that is how today's pnpm shim and `#!/usr/bin/env node` start `cli.ts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = execOnPath('node', [program, ...argumentsList]);
    // ```
    let first_error: io::Error =
        exec_node(who, OsStr::new(NODE_PROGRAM), program, arguments.as_slice());
    // What:     `error.kind()` classifies the failure, compared with `ErrorKind::NotFound`.
    // Why:      only "no node on PATH" falls back to the parent Node; other errors are reported whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first.code !== 'ENOENT') throw new Error(`... ${first.message}`);
    // ```
    if first_error.kind() != ErrorKind::NotFound {
        // What:     read `PATH` only for the refusal's words, keeping its exact text.
        // Why:      the reader can see which folders were searched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const searchPath = process.env.PATH;
        // ```
        let search_path: OsString = match who.environment_variable("PATH") {
            // A set PATH is reported as written.
            Some(value) => value.to_os_string(),
            // An unset PATH is reported as absent.
            None => OsString::from("(unset)"),
        };
        // What:     return the failure naming this mvm, the Node word and what to check.
        // Why:      the caller learns what failed and how to try the real program directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`mvm: looked for \`node\` on PATH (${searchPath}) and could not start the program found there for ${program}: ${first.message}; ...`);
        // ```
        return Err(format!(
            "mvm: looked for `{NODE_PROGRAM}` on PATH ({}) and could not start it for {}: {first_error}; check that `{NODE_PROGRAM}` is an executable file and run `{NODE_PROGRAM} {}` to test it directly",
            search_path.to_string_lossy(),
            program.display(),
            program.display(),
        ));
    }
    // What:     ask the kernel which executable started this process when `PATH` held no `node`.
    // Why:      a Node test runner with a stripped `PATH` starts this wrapper from Node itself;
    //           a shell on a machine without Node starts it from a shell, which is no Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = nodeThatStartedThisProcess();
    // ```
    if let Some(node) = node_that_started_this_process() {
        // What:     try that Node executable by its absolute path.
        // Why:      its directory need not be on the caller's restricted PATH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tryExec(node, [program, ...argumentsList]);
        // ```
        let second_error: io::Error =
            exec_node(who, node.as_os_str(), program, arguments.as_slice());
        // What:     return the failure from the second attempt as one message.
        // Why:      exec returned, so this Node exists but could not be started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`mvm: could not start Node at ${node} for ${program}: ${second.message}; ...`);
        // ```
        return Err(format!(
            "mvm: could not start Node at {} for {}: {second_error}; check that this file is an executable Node and run `{} {}` directly",
            node.display(),
            program.display(),
            node.display(),
            program.display(),
        ));
    }
    // What:     read `PATH` for the refusal's words when neither attempt found a Node.
    // Why:      the message names where `node` was looked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = process.env.PATH ?? '(unset)';
    // ```
    let search_path: String = match who.environment_variable("PATH") {
        // A set PATH is reported as written, lossily converted for the message only.
        Some(value) => value.to_string_lossy().into_owned(),
        // An unset PATH is reported as absent.
        None => String::from("(unset)"),
    };
    // What:     return the refusal naming the missed Node, its search place and both fixes.
    // Why:      the caller can install Node, widen PATH, or run today's program directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`mvm: looked for \`node\` on PATH (${searchPath}) and found none, and the program that started this mvm is not Node; put \`node\` on PATH or run \`node ${program}\` directly`);
    // ```
    return Err(format!(
        "mvm: looked for `{NODE_PROGRAM}` on PATH ({search_path}) and found none, and the program that started this mvm is not Node; install Node or put `{NODE_PROGRAM}` on PATH, or run `{NODE_PROGRAM} {}` directly",
        program.display(),
    ));
}

/// Run one Node attempt by replacing this process,
/// answering only its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execNode(node: string, program: string, argumentsList: string[]): Error {
///   try { execve(node, [node, program, ...argumentsList], process.env); } catch (error) { return error; }
/// }
/// ```
fn exec_node(
    who: &WhoAsked,
    node: &OsStr,
    program: &Path,
    arguments: &[OsString],
) -> io::Error {
    // What:     build a command for the chosen Node executable.
    // Why:      each attempt may name a different Node while the arguments stay the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(node);
    // ```
    let mut command = Command::new(node);
    // What:     put today's TypeScript file first in Node's argument list.
    // Why:      Node treats the first argument as the script to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.arg(program);
    // ```
    command.arg(program);
    // What:     append every caller argument unchanged and in order.
    // Why:      `mvm` sees exactly the words the caller typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(argumentsList);
    // ```
    command.args(arguments);
    // What:     give Node the caller's environment and folder rather than this process's.
    // Why:      a server hands Node each caller's own facts.
    configure_command_for(who, &mut command);
    // What:     `command.exec()` replaces this process with Node, inheriting cwd, environment and all streams.
    // Why:      `exec` never returns on success; its `io::Error` is the failure value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return execveError;
    // ```
    return command.exec();
}

/// Find Node as the executable of the process that started this wrapper,
/// when that is Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeThatStartedThisProcess(): string | undefined {
///   const executable = try { readlinkSync(`/proc/${process.ppid}/exe`); } catch { return undefined; }
///   return basename(executable) === 'node' ? executable : undefined;
/// }
/// ```
fn node_that_started_this_process() -> Option<PathBuf> {
    // What:     ask Linux's process filesystem for the parent executable's link.
    // Why:      it answers the real path of the Node binary that started this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = readlinkSync(`/proc/${process.ppid}/exe`);
    // ```
    let executable: PathBuf = match fs::read_link(format!("/proc/{}/exe", parent_id())) {
        // The link's target is the executable path; it is used when its file name is `node`.
        Ok(path) => path,
        // A system without `/proc` or a parent that is gone has no such answer.
        Err(_) => return None,
    };
    // What:     `file_name()` borrows the last path segment and compares it with `OsStr::new("node")`.
    // Why:      a parent named `bash` or another program must not be started as Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (basename(executable) !== 'node') return undefined;
    // ```
    if executable.file_name() != Some(OsStr::new(NODE_PROGRAM)) {
        // Another program started this wrapper, so it is not the Node to use.
        return None;
    }
    // What:     return the parent's own Node path as the fallback executable.
    // Why:      the caller starts it by absolute path without changing PATH for today's program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return executable;
    // ```
    return Some(executable);
}
