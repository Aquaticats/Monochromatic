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
pub(crate) fn run() -> Result<(), String> {
    // What: the checkout root and TypeScript program this executable belongs to.
    // Why:  the caller and the digest check both need the same checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const located = locateCheckout();
    // ```
    let located: LocatedCheckout = locate_checkout()?;
    // What: hand over without this program answering anything when the source differs.
    // Why:  a worktree with its own Rust change must run its own source through Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isStale()) return handOver(located.program);
    // ```
    if is_stale_checkout(located.root.as_path()) {
        return hand_over(located.program.as_path());
    }
    // What: hand the call over, which returns only when it could not.
    // Why:  a failure is the only value this function's caller ever sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOver(located.program);
    // ```
    return hand_over(located.program.as_path());
}

/// Whether this process must hand every call to Node instead of answering itself.
/// What:
///     `pub(crate) fn is_the_caller_source_stale() -> bool` finds the caller's checkout,
///     hashes its Rust source,
/// and answers whether that digest differs from the build's.
///     Its sibling is `is_stale_checkout`,
/// which takes an already-found root.
/// Why:
///     `main` asks this before clap or any backend answer so an old binary runs nothing itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTheCallerSourceStale(): boolean { try { return isStaleCheckout(locateCheckout().root); } catch { return true; } }
/// ```
pub(crate) fn is_the_caller_source_stale() -> bool {
    // What: the checkout the caller stands in, or the one this executable lives in.
    // Why:  the source beside that checkout decides whether this binary may answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = checkoutRootOrNone();
    // ```
    let root: Option<PathBuf> = checkout_root_of_caller();
    // What: the root when one was found, or stale when none stands.
    // Why:  a binary outside any checkout has no matching source to run from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (root === undefined) return true;
    // ```
    let Some(found) = root else {
        return true;
    };
    // What: whether the found checkout's Rust source matches this build's source digest.
    // Why:  matching source may run Rust; differing source must run Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isStaleCheckout(found);
    // ```
    return is_stale_checkout(found.as_path());
}

/// Whether one checkout's Rust source digest differs from the digest baked into this binary.
/// What:
///     `fn is_stale_checkout(root: &Path) -> bool` hashes the checkout and compares it with
///     `MVM_BUILT_SOURCE_DIGEST`,
/// answering true when hashing fails or the texts differ.
///     Its sibling is `crate::source_digest::digest_of_checkout`,
/// which computes the text.
/// Why:
///     Any failure to read the source is treated as stale so no old answer is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStaleCheckout(root: string): boolean { try { return digestOfCheckout(root) !== BUILT_DIGEST; } catch { return true; } }
/// ```
fn is_stale_checkout(root: &Path) -> bool {
    // What: the checkout's source digest, or the refusal to read it.
    // Why:  an unreadable source cannot prove the binary matches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = tryDigest(root);
    // ```
    let digest: Result<String, String> = crate::source_digest::digest_of_checkout(root);
    // What: the digest text when hashing succeeded.
    // Why:  only a readable digest can be compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const Ok(digest) = digest;
    // ```
    let Ok(actual) = digest else {
        return true;
    };
    // What: whether the actual digest differs from the build's digest.
    // Why:  matching source runs Rust and differing source hands everything to Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return actual !== builtDigest;
    // ```
    return actual != env!("MVM_BUILT_SOURCE_DIGEST");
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

/// The checkout root and its TypeScript program found for one call.
/// What:
///     `root` is the checkout the caller stands in when there is one,
/// otherwise the checkout holding this executable;
///     `program` is that checkout's `package/mvm/cli/src/cli.ts`.
///     Their siblings are the bare paths each field holds,
/// which do not keep them paired.
/// Why:
///     The digest check reads source under `root`,
/// and a hand-over runs the `program` in that same checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LocatedCheckout = { readonly root: string; readonly program: string };
/// ```
struct LocatedCheckout {
    /// What:
    /// the checkout root whose Rust source the digest check reads.
    /// Why:
    ///  a worktree's own source must decide whether this binary may answer.
    root: PathBuf,
    /// What:
    /// the TypeScript program inside that checkout.
    /// Why:
    ///  Node runs this file for every handed-over call.
    program: PathBuf,
}

/// The checkout root at or above one folder.
/// What:
///     `fn checkout_root_around(start: &Path) -> Option<PathBuf>` walks `start.ancestors()` and returns the first folder
///     holding `package/mvm/cli-rust/Cargo.toml`;
/// `None` means none was above it.
///     Its sibling is `std::env::current_exe`,
/// which only names a starting file.
/// Why:
///     A caller inside a worktree must find that worktree before the installed executable's own checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutRootAround(start: string): string | undefined { ... }
/// ```
fn checkout_root_around(start: &Path) -> Option<PathBuf> {
    // What: visit each folder and its parents one at a time.
    // Why:  the nearest checkout above the starting path is the one the path belongs to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ancestor of ancestorsOf(start)) { if (isFile(join(ancestor, MANIFEST))) return ancestor; }
    // ```
    for ancestor in start.ancestors() {
        // What: ask whether this folder holds this crate's manifest.
        // Why:  that file marks one checkout root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (existsSync(join(ancestor, 'package/mvm/cli-rust/Cargo.toml'))) return ancestor;
        // ```
        let own_manifest: PathBuf = ancestor.join(OWN_CRATE_MANIFEST_FROM_CHECKOUT_ROOT);
        // What: whether the manifest is a regular file here.
        // Why:  a directory named Cargo.toml is not a crate manifest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (own_manifest.isFile()) return ancestor;
        // ```
        if own_manifest.is_file() {
            // What: this ancestor folder is a checkout root.
            // Why:  the caller needs the root and the program beside it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ancestor;
            // ```
            return Some(ancestor.to_path_buf());
        }
    }
    // What: no folder at or above the start held the manifest.
    // Why:  the caller falls back to the executable's checkout or reports no checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// The checkout root for this call,
/// preferring the caller's working folder.
/// What:
///     `fn caller_checkout_root(executable: &Path) -> Option<PathBuf>` tries `std::env::current_dir()` first and
///     then the executable's ancestors;
/// `None` means neither found a crate manifest.
///     Its sibling is `checkout_root_around`,
/// which searches only one starting path.
/// Why:
///     A session in a worktree or a test child in a fake checkout must get that checkout's source and script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callerCheckoutRoot(executable: string): string | undefined {
///   const cwd = currentDirectoryOrUndefined();
///   return (cwd && checkoutRootAround(cwd)) ?? checkoutRootAround(executable);
/// }
/// ```
fn caller_checkout_root(executable: &Path) -> Option<PathBuf> {
    // What: the caller's working folder, or the operating system's refusal to name it.
    // Why:  the working folder decides which checkout's source the caller meant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = try { process.cwd(); } catch { undefined; };
    // ```
    let working_folder: Result<PathBuf, io::Error> = std::env::current_dir();
    // What: check the working folder's ancestors only when it was named.
    // Why:  a failed lookup has no folder to search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cwd !== undefined) { const root = checkoutRootAround(cwd); if (root !== undefined) return root; }
    // ```
    if let Ok(folder) = working_folder {
        // What: the checkout root around the working folder, when one stands there.
        // Why:  it wins over the executable's checkout so a worktree runs its own source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = checkoutRootAround(folder);
        // ```
        let root: Option<PathBuf> = checkout_root_around(folder.as_path());
        // What: return the working folder's checkout when it is there.
        // Why:  the caller stands inside that checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (root !== undefined) return root;
        // ```
        if let Some(found) = root {
            return Some(found);
        }
    }
    // What: the checkout root holding this executable, when one stands above it.
    // Why:  an installed program in a checkout still finds that checkout when the caller stands outside one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return checkoutRootAround(executable);
    // ```
    return checkout_root_around(executable);
}

/// Find the checkout root and TypeScript program for one call,
/// or explain both missing pieces.
/// What:
///     `fn locate_checkout() -> Result<LocatedCheckout, String>` reads `std::env::current_exe()`,
///     searches the caller's checkout first and the executable's second,
/// and requires the TypeScript file inside it.
///     Its sibling is `checkout_root_of_caller`,
/// which answers only the root for the digest check.
/// Why:
///     The same lookup supplies both the digest comparison and the hand-over target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locateCheckout(): { root: string; program: string } { ... }
/// ```
fn locate_checkout() -> Result<LocatedCheckout, String> {
    // What: this running executable's path, with symbolic links resolved.
    // Why:  its ancestors name the checkout this binary was built or installed in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = realpathSync('/proc/self/exe');
    // ```
    let executable: PathBuf = std::env::current_exe().map_err(explain_missing_current_exe)?;
    // What: the checkout root found for this call, or nothing.
    // Why:  a missing checkout has to refuse with the path it searched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = callerCheckoutRoot(executable);
    // ```
    let root: Option<PathBuf> = caller_checkout_root(executable.as_path());
    // What: the root when one was found, otherwise one refusal naming the executable.
    // Why:  Node cannot run a TypeScript file when no checkout stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (root === undefined) throw new Error(`mvm: looked for ... beside this executable (${executable}) ...`);
    // ```
    let Some(found_root) = root else {
        return Err(format!(
            "mvm: looked for {TODAY_PROGRAM_FROM_CHECKOUT_ROOT} beside this executable ({}) and in each folder above it, and found none; build mvm inside a checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`",
            executable.display(),
        ));
    };
    // What: the checkout's TypeScript program path.
    // Why:  Node needs the file path inside the checkout the caller's source names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidate = join(foundRoot, TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
    // ```
    let candidate: PathBuf = found_root.join(TODAY_PROGRAM_FROM_CHECKOUT_ROOT);
    // What: whether the TypeScript program is a regular file there.
    // Why:  only an existing file can be handed to Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isFile(candidate)) throw new Error(`mvm: looked for ... in the checkout at ${foundRoot} ...`);
    // ```
    if !candidate.is_file() {
        return Err(format!(
            "mvm: looked for {TODAY_PROGRAM_FROM_CHECKOUT_ROOT} in the checkout at {} (of executable {}) and found none; build mvm inside that checkout with `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`",
            found_root.display(),
            executable.display(),
        ));
    }
    // What: the paired checkout root and its TypeScript program.
    // Why:  the digest check reads the root and the hand-over runs the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root: foundRoot, program: candidate };
    // ```
    return Ok(LocatedCheckout {
        root: found_root,
        program: candidate,
    });
}

/// The checkout root for the digest check,
/// or nothing when no checkout stands.
/// What:
///     `fn checkout_root_of_caller() -> Option<PathBuf>` finds the executable and calls `caller_checkout_root`.
///     Its sibling is `locate_checkout`,
/// which also requires the TypeScript file and explains a failure.
/// Why:
///     The digest check runs before any answer and treats a failed lookup as stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutRootOfCaller(): string | undefined { try { return callerCheckoutRoot(realpathSync('/proc/self/exe')); } catch { return undefined; } }
/// ```
fn checkout_root_of_caller() -> Option<PathBuf> {
    // What: this executable's path, or the operating system's refusal to name it.
    // Why:  the fallback starts from the executable when the caller stands outside a checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = try { realpathSync('/proc/self/exe'); } catch { undefined; };
    // ```
    let executable: Result<PathBuf, io::Error> = std::env::current_exe();
    // What: the executable path only when it was named.
    // Why:  a missing path leaves no checkout to search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (executable === undefined) return undefined;
    // ```
    let Ok(found) = executable else {
        return None;
    };
    // What: the checkout root around the caller's folder or this executable.
    // Why:  that root's source decides whether the Rust program may answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return callerCheckoutRoot(found);
    // ```
    return caller_checkout_root(found.as_path());
}

/// Hand the caller's arguments to Node running today's TypeScript program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(program: string): never {
///   const args = process.argv.slice(2);
///   tryExec('node', [program, ...args]);
///   const parent = parentExe();
///   if (basename(parent) === 'node') tryExec(parent, [program, ...args]);
///   throw new Error('mvm: looked for `node` on PATH ...');
/// }
/// ```
fn hand_over(program: &Path) -> Result<(), String> {
    // What:     read every argument after this program's own name as an owned `OsString`.
    // Why:      `Command::arg` takes its arguments without interpreting bytes as UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsList = process.argv.slice(2);
    // ```
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    // What:     try Node found as `node` on `PATH`, with the script path inserted before the arguments.
    // Why:      that is how today's pnpm shim and `#!/usr/bin/env node` start `cli.ts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = execOnPath('node', [program, ...argumentsList]);
    // ```
    let first_error: io::Error = exec_node(OsStr::new(NODE_PROGRAM), program, arguments.as_slice());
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
        let search_path: OsString = match std::env::var_os("PATH") {
            // A set PATH is reported as written.
            Some(value) => value,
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
        let second_error: io::Error = exec_node(node.as_os_str(), program, arguments.as_slice());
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
    let search_path: String = match std::env::var_os("PATH") {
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
