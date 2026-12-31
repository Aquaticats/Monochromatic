//! What:
//!  Finds the real Git behind this repository's Git wrapper on `PATH`,
//!  puts a link to it in a fresh folder first on `PATH`,
//!  and answers the `PATH` the process was started with.
//! Why:
//!  The wrapper starts a commit service for the repository it is asked about,
//!  and from an empty home that service outlives the test and installs every tool of the repository again (issue 7386).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // realGitBehindTheWrapper(searchPath); searchPathWithTheRealGit(root, searchPath); realSearchPath();
//! ```

/// Import the environment functions that read and write this process's search path.
/// What:
///  `std::env` borrows a variable's value as operating-system text and splits a search path into its folders.
///  Its sibling is `std::process::Command::env`,
///  which sets one child's value instead of this process's.
/// Why:
///  The lookup reads the `PATH` the process was started with and the constructor replaces it once before `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env holds the environment.
/// ```
use std::env;

/// Import the file-system calls that resolve links and make the fresh folder and its one link.
/// What:
///  `std::fs` resolves links,
///  checks a candidate exists and creates the folder and its link.
///  Its siblings are `std::path` (names a path without touching disk) and `std::io` (errors and streams).
/// Why:
///  The lookup only reads files and starts no program,
///  and the folder it makes holds a link to the real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///  `Path` borrows a file-system path and `PathBuf` owns one.
///  Their siblings are `&str` (plain text without path operations) and `OsString` (owned text that need not be UTF-8).
/// Why:
///  A candidate is joined as an owned path while the functions that read one take a borrowed `Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string; // borrowed
/// // type PathBuf = string; // owned
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the once-only cell that keeps the `PATH` of the start.
/// What:
///  `OnceLock` stores one value before `main` and lets `real_search_path` read it later.
///  Its siblings are `Mutex` (locks between threads) and `LazyLock` (runs an initialiser once on first read).
/// Why:
///  The constructor records the old `PATH` once and a test about the wrapper reads that same value afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const originalSearchPath: { value: string } = { value: '' };
/// ```
use std::sync::OnceLock;

/// What:
///  `GIT_PROGRAM_NAME` is the program name a test starts for a bare `git`.
///  Its sibling is the absolute path of an installed Git,
///  which would skip any wrapper on `PATH`.
/// Why:
///  The search path is walked by this name alone,
///  and a program called `git` in a folder of `PATH` is what a test finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_PROGRAM_NAME = 'git';
/// ```
const GIT_PROGRAM_NAME: &str = "git";

/// What:
///  `GIT_WRAPPER_NAME_PREFIX` is the start of the file name every installed copy and launcher of this repository's Git wrapper has.
///  Its sibling is the whole installed name,
///  which a version suffix or another launcher would not match.
/// Why:
///  A `git` whose links end at a file with this name is the wrapper and not the real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_WRAPPER_NAME_PREFIX = 'monochromatic-git-policy-cli';
/// ```
const GIT_WRAPPER_NAME_PREFIX: &str = "monochromatic-git-policy-cli";

/// What:
///  `REAL_GIT_FOLDER_NAME` is the folder under the fresh root that PATH finds first when the wrapper stood first on the old PATH.
///  Its sibling is a folder named after the Git program,
///  which would put `git` in a folder of its own name rather than in a bin folder.
/// Why:
///  The folder holds one link named `git` and disappears with the fresh root when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_GIT_FOLDER_NAME = 'bin';
/// ```
const REAL_GIT_FOLDER_NAME: &str = "bin";

/// What:
///  The `PATH` this process was started with,
///  kept for `real_search_path`.
///  Its sibling is a `PathBuf`,
///  which holds one folder instead of a list separated by colons.
/// Why:
///  The empty home puts the real Git first on `PATH`,
///  and a test about the wrapper asks for the value from before that change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const originalSearchPath: { value: string } = { value: '' };
/// ```
static ORIGINAL_SEARCH_PATH: OnceLock<std::ffi::OsString> = OnceLock::new();

/// What:
///  `fn file_name_is_the_wrapper(name: &OsStr) -> bool` tells whether a resolved file's name starts with the wrapper's name.
///  Its sibling is comparing the whole name,
///  which a version suffix or a shadow copy would not match.
/// Why:
///  The name of the file a `git` link ends at says whether PATH finds our wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileNameIsTheWrapper(name: string): boolean { return name.startsWith('monochromatic-git-policy-cli'); }
/// ```
#[cfg(unix)]
fn file_name_is_the_wrapper(name: &std::ffi::OsStr) -> bool {
    // What: `name.to_string_lossy()` reads the name as text even when a byte is not UTF-8.
    // Why:  the wrapper's name and prefix are ASCII text, which any name holding other bytes cannot start with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = String(name);
    // ```
    let text: std::borrow::Cow<'_, str> = name.to_string_lossy();
    // What: `.starts_with(GIT_WRAPPER_NAME_PREFIX)` answers whether the name begins with the wrapper's name.
    // Why:  every installed copy and launcher of the wrapper carries this prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.startsWith('monochromatic-git-policy-cli');
    // ```
    return text.starts_with(GIT_WRAPPER_NAME_PREFIX);
}

/// What:
///  `fn real_git_behind_the_wrapper(search_path: &OsStr) -> Option<PathBuf>` looks along `search_path`
///  and answers the first `git` that is not this repository's Git wrapper,
///  but only when a wrapper stood before it.
///  Its sibling is the first `git` on `PATH` whatever its name,
///  which is the wrapper when the wrapper stands first.
/// Why:
///  The wrapper starts a commit service for the repository it is asked about,
///  and from an empty home that service outlives the test and installs every tool of the repository again (issue 7386).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realGitBehindTheWrapper(searchPath: string): string | undefined {
///   let sawWrapper = false;
///   for (const folder of searchPath.split(':')) {
///     const candidate = join(folder, 'git');
///     if (!existsSync(candidate)) continue;
///     if (basename(realpathSync(candidate)).startsWith('monochromatic-git-policy-cli')) { sawWrapper = true; continue; }
///     return sawWrapper ? candidate : undefined;
///   }
///   return undefined;
/// }
/// ```
#[cfg(unix)]
fn real_git_behind_the_wrapper(search_path: &std::ffi::OsStr) -> Option<PathBuf> {
    // What: `saw_wrapper` remembers whether a wrapper stood before the first other Git.
    // Why:  without a wrapper first there is nothing to repair and no folder is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sawWrapper = false;
    // ```
    let mut saw_wrapper: bool = false;
    // What: `env::split_paths(search_path)` walks each folder of the search path in its order.
    // Why:  the first `git` that is not the wrapper is the one PATH should find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of searchPath.split(':')) { ... }
    // ```
    for folder in env::split_paths(search_path) {
        // What: an empty folder names no place to look and is skipped.
        // Why:  an empty entry on PATH means the current folder and is not a program folder of the person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (folder === '') continue;
        // ```
        if folder.as_os_str().is_empty() {
            continue;
        }
        // What: `folder.join(GIT_PROGRAM_NAME)` is the `git` this folder would run.
        // Why:  the program PATH finds for a bare `git` sits in one of these folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(folder, 'git');
        // ```
        let candidate: PathBuf = folder.join(GIT_PROGRAM_NAME);
        // What: `candidate.exists()` is true when a file or a link to one stands at this path.
        // Why:  a folder without `git` is skipped and a dangling link names no program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!existsSync(candidate)) continue;
        // ```
        if !candidate.exists() {
            continue;
        }
        // What: `fs::canonicalize(candidate.as_path())` resolves every link and answers the real file's path.
        // Why:  the last name of that path is what says whether PATH finds the wrapper or the real Git.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = realpathSync(candidate);
        // ```
        let Ok(end) = fs::canonicalize(candidate.as_path()) else {
            // What: `return if saw_wrapper { Some(candidate) } else { None };` answers the candidate whose file cannot be resolved.
            // Why:  a `git` whose links cannot be read is taken as the first other Git, and PATH stays unchanged before a wrapper.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sawWrapper ? candidate : undefined;
            // ```
            return if saw_wrapper { Some(candidate) } else { None };
        };
        // What: `end.file_name().is_some_and(file_name_is_the_wrapper)` answers whether the resolved file's name is the wrapper's.
        // Why:  a link named `git` into a file called `monochromatic-git-policy-cli` is the wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isWrapper = basename(end).startsWith('monochromatic-git-policy-cli');
        // ```
        let is_wrapper: bool = end.file_name().is_some_and(file_name_is_the_wrapper);
        if is_wrapper {
            // What: `saw_wrapper = true` remembers that PATH finds the wrapper before this Git.
            // Why:  the first real Git behind a wrapper is the one that goes into the fresh folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sawWrapper = true;
            // ```
            saw_wrapper = true;
            continue;
        }
        // What: `return if saw_wrapper { Some(candidate) } else { None };` answers this Git when a wrapper stood before it.
        // Why:  when this Git already stands first on PATH, PATH stays exactly as it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sawWrapper ? candidate : undefined;
        // ```
        return if saw_wrapper { Some(candidate) } else { None };
    }
    // What: `return None` answers that no Git stands behind the wrapper on PATH.
    // Why:  PATH then stays as it is and commands still find the wrapper they found before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  On Windows `fn real_git_behind_the_wrapper(search_path: &OsStr) -> Option<PathBuf>` answers nothing.
///  Its sibling on Unix walks PATH and resolves links.
/// Why:
///  This repository installs its Git wrapper on Linux alone (`chromapm.plan.jsonc` names it with `"os": ["linux"]`),
///  so no `git.exe` on a Windows PATH is ours and PATH stays as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realGitBehindTheWrapper(searchPath: string): string | undefined { return undefined; }
/// ```
#[cfg(not(unix))]
fn real_git_behind_the_wrapper(_search_path: &std::ffi::OsStr) -> Option<PathBuf> {
    return None;
}

/// What:
///  `fn search_path_with_the_real_git(root: &Path, search_path: &OsStr) -> Option<OsString>`
///  makes a `bin` folder under `root` with a link named `git` to the real Git behind the wrapper,
///  and answers `search_path` with that folder in front.
///  Its sibling is `real_git_behind_the_wrapper`,
///  which only names the real Git and makes no folder.
/// Why:
///  A test started with the old PATH then finds the real Git first and never starts the wrapper's commit service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPathWithTheRealGit(root: string, searchPath: string): string | undefined {
///   const realGit = realGitBehindTheWrapper(searchPath);
///   if (realGit === undefined) return undefined;
///   const bin = join(root, 'bin');
///   mkdirSync(bin, { mode: 0o700 });
///   symlinkSync(realGit, join(bin, 'git'));
///   return `${bin}:${searchPath}`;
/// }
/// ```
#[cfg(unix)]
pub(crate) fn search_path_with_the_real_git(
    root: &Path,
    search_path: &std::ffi::OsStr,
) -> Option<std::ffi::OsString> {
    // What: `real_git_behind_the_wrapper(search_path)?` names the first real Git behind the wrapper or returns nothing.
    // Why:  no folder is made when PATH finds no wrapper or no other Git behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realGit = realGitBehindTheWrapper(searchPath);
    // ```
    let real_git: PathBuf = real_git_behind_the_wrapper(search_path)?;
    // What: `root.join(REAL_GIT_FOLDER_NAME)` is the folder that will stand first on PATH.
    // Why:  it lies under the fresh root and is removed with it when the process ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(root, 'bin');
    // ```
    let bin: PathBuf = root.join(REAL_GIT_FOLDER_NAME);
    // What: `fs::create_dir(bin.as_path())` makes the one new folder that PATH will find first.
    // Why:  it holds only the one link named `git`, so no other program shadows PATH's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mkdirSync(bin)) return undefined;
    // ```
    if fs::create_dir(bin.as_path()).is_err() {
        return None;
    }
    // What: `crate::make_private(bin.as_path())` marks the folder owner-only.
    // Why:  every fresh folder belongs to this test account alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(bin, 0o700);
    // ```
    crate::make_private(bin.as_path());
    // What: `std::os::unix::fs::symlink(real_git.as_path(), bin.join(GIT_PROGRAM_NAME))` links `bin/git` to the real Git.
    // Why:  a bare `git` on the new PATH runs the real Git and not the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!symlinkSync(realGit, join(bin, 'git'))) return undefined;
    // ```
    if std::os::unix::fs::symlink(real_git.as_path(), bin.join(GIT_PROGRAM_NAME)).is_err() {
        return None;
    }
    // What: `bin.into_os_string()` gives the folder's text as the first value of the new PATH.
    // Why:  the new PATH is the folder followed by the search path from before the isolation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let withRealGit = bin;
    // ```
    let mut with_real_git: std::ffi::OsString = bin.into_os_string();
    // What: `.push(":")` adds the separator between two folders of PATH.
    // Why:  the fresh bin folder comes before every folder of the old PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withRealGit += ':';
    // ```
    with_real_git.push(":");
    // What: `.push(search_path)` appends the old search path unchanged.
    // Why:  every folder a test's programs need stays on PATH in its old order after the fresh bin folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // withRealGit += searchPath;
    // ```
    with_real_git.push(search_path);
    // What: `return Some(with_real_git)` hands the new PATH to the constructor that sets it.
    // Why:  the process can then set PATH to it in its one pre-main turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withRealGit;
    // ```
    return Some(with_real_git);
}

/// What:
///  On Windows `fn search_path_with_the_real_git(root: &Path, search_path: &OsStr) -> Option<OsString>` answers nothing.
///  Its sibling on Unix makes the `bin` folder and its link.
/// Why:
///  No Windows `git.exe` is this repository's wrapper,
///  and a symbolic link there needs a privilege the test account does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPathWithTheRealGit(root: string, searchPath: string): string | undefined { return undefined; }
/// ```
#[cfg(not(unix))]
pub(crate) fn search_path_with_the_real_git(
    _root: &Path,
    _search_path: &std::ffi::OsStr,
) -> Option<std::ffi::OsString> {
    return None;
}

/// What:
///  `pub(crate) fn record_search_path(search_path: OsString)` keeps the `PATH` of this process's start for `real_search_path`.
///  Its sibling is `real_search_path`,
///  which reads it back once.
/// Why:
///  The constructor replaces `PATH` when the wrapper stood first,
///  and a test about the wrapper needs the value from before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordSearchPath(searchPath: string): void { originalSearchPath.value = searchPath; }
/// ```
pub(crate) fn record_search_path(search_path: std::ffi::OsString) {
    // What: `ORIGINAL_SEARCH_PATH.set(search_path)` stores the old PATH once in this process.
    // Why:  the constructor runs once before `main` and every later caller reads the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // originalSearchPath.value = searchPath;
    // ```
    let _stored: Result<(), std::ffi::OsString> = ORIGINAL_SEARCH_PATH.set(search_path);
}

/// What:
///  `pub(crate) fn give_the_process(search_path: Option<OsString>)` sets this process's `PATH` to the new search path when one was built.
///  Its sibling is `search_path_with_the_real_git`,
///  which only builds the path.
/// Why:
///  The constructor calls one function inside its one pre-main turn,
///  and a process whose old `PATH` already found the real Git keeps its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveTheProcess(searchPath: string | undefined): void { if (searchPath !== undefined) process.env.PATH = searchPath; }
/// ```
pub(crate) fn give_the_process(search_path: Option<std::ffi::OsString>) {
    // What: `if let Some(value) = search_path` runs only when the wrapper stood first and a real Git stood behind it.
    // Why:  every other process keeps the `PATH` it was started with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (searchPath !== undefined) process.env.PATH = searchPath;
    // ```
    if let Some(value) = search_path {
        // SAFETY: the loader calls the constructor that calls this on the process's one thread before main.
        // Another thread cannot read or write the environment concurrently.
        unsafe {
            // What: `env::set_var("PATH", value)` replaces the search path with the bin folder in front.
            // Why:  a bare `git` in a test then finds the real Git and not the wrapper.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.env.PATH = value;
            // ```
            env::set_var("PATH", value);
        }
    }
}

/// What:
///  `pub fn real_search_path() -> OsString` answers the `PATH` this process was started with.
///  Its sibling is the current `PATH`,
///  which has the fresh `bin` folder with the real Git in front when the wrapper stood first.
/// Why:
///  A test about this repository's Git wrapper finds the wrapper only on the PATH of its start;
///  this gives that value back so the test can hand it to the programs it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function realSearchPath(): string { return originalSearchPath.value || (process.env.PATH ?? ''); }
/// ```
pub fn real_search_path() -> std::ffi::OsString {
    // What: `ORIGINAL_SEARCH_PATH.get()` answers the PATH recorded when this process was isolated.
    // Why:  a process that isolated no home, as in a `--list` run, keeps the PATH it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = originalSearchPath.value;
    // ```
    if let Some(recorded) = ORIGINAL_SEARCH_PATH.get() {
        // What: `recorded.clone()` copies the recorded value into the owned text this function returns.
        // Why:  the static keeps its copy and the caller may change or drop the value it gets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return recorded;
        // ```
        return recorded.clone();
    }
    // What: `env::var_os("PATH").unwrap_or_default()` answers the current PATH or empty text when there is none.
    // Why:  a process that was not isolated has no recorded value and answers what it holds now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env.PATH ?? '';
    // ```
    return env::var_os("PATH").unwrap_or_default();
}
