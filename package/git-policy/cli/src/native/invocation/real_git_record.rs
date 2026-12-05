//! What:
//!  The record of the real Git a worktree's commit service runs:
//!  one line beside the socket the service listens at,
//!  named `<instance>.git`,
//!  written by the server when it starts,
//!  and read by the wrapper where `PATH` offers no real Git.
//! Why:
//!  Nothing the wrapper installs records the real Git it shadows.
//!  Until this release the one file that names one is the unit of the commit service
//!  (`service_provision.rs`),
//!  whose `ExecStart` line holds `--git <path>`,
//!  the Git the wrapper resolved when it last provisioned the service.
//!  A service a command starts itself writes no unit at all
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:94` to `:100`),
//!  so the record has to be the service's own file:
//!  the folder of the instance,
//!  beside its socket.
//!  When no real Git follows the wrapper on `PATH`,
//!  that path is the only recorded one,
//!  so the resolver (`real_git_resolution.rs`) falls back to it,
//!  after the same checks a `PATH` candidate passes.
//!  This is the coordinator's pick under the owner's delegation,
//!  open to the owner's veto
//!  (`doc/planning/cli-git-no-self-invocation.md`,
//!  section "Falling back to the Git the commit service was set up with").
//!  Nothing is started from the record but the Git it names:
//!  the record is read,
//!  and the wrapper starts that file as Git.
//!  The incident that made the wrapper search for a real Git rather than trust a path it wrote was the wrapper
//!  starting itself again and again (`doc/planning/cli-git-no-self-invocation.md:519`),
//!  which is about starting a program,
//!  and a record read back is not that.
//!  Three states,
//!  one sentence each:
//!  a record that is not there names nothing,
//!  and the wrapper keeps the stop it had;
//!  a record whose first line is not an absolute path names nothing,
//!  because a relative one would mean a different file for each directory the wrapper runs in;
//!  a record holding a path that is not text is read as the bytes it holds,
//!  so it names the file that is there and never a place with U+FFFD in it.
//!  The folder is the one the runtime directory carries,
//!  so a record is gone after the account's last logout,
//!  and no record then means no fallback.
//!  The unit-text reader below stays until round D2a deletes the unit templates:
//!  no command of this release writes a unit file any more,
//!  and a service a service manager started from an earlier release's unit has no `<instance>.git` to read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeFileSync(join(runtimeDir, 'monochromatic-git-policy-cli', `${instance}.git`), `${realGit}\n`); // the server, at its start
//! const recordedGit = readFileSync(record, 'latin1').split('\n')[0]; // the wrapper: an absolute path, or nothing
//! const unitText = readFileSync(join(runtimeDir, 'systemd/user/cli-git@.service'), 'utf8');
//! const recordedInTheUnit = unitText.match(/^ExecStart=.*\s--git\s+(\S+)/m)?.[1]; // undefined: no record
//! ```

/// What:
///  `use crate::...` imports the bound a record is read with,
///  the file-name rule for a worktree's Git directory,
///  the name of the folder the sockets sit in,
///  and the two readers of a plain file and a `.git` pointer.
/// Why:
///   A record and a `.git` pointer are both read with a bound and never past it,
///  and the folder and the instance name are decided where the socket's own files are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_SCRIPT_INSPECTION_BYTES } from './real-git-candidate.ts';
/// import { SERVICE_UNIT_NAME, runtimeUnitDir } from './service-provision.ts';
/// import { SOCKET_DIRECTORY } from './service-instance.ts';
/// import { runtimeDirectory } from './service-host-of-a-worktree.ts';
/// import { readPlainFile, GIT_FILE_LIMIT } from './plain-file.ts';
/// import { directoryNamedBy } from './git-directory-of-a-pointer-file.ts';
/// ```
use crate::real_git_candidate::MAX_SCRIPT_INSPECTION_BYTES;
/// `SOCKET_DIRECTORY` is the folder an instance's own files sit in.
use crate::service_instance::SOCKET_DIRECTORY;
/// `SERVICE_UNIT_NAME` and `runtime_unit_dir` name an earlier release's unit file,
///  which the reader below still reads.
use crate::service_provision::{
    SERVICE_UNIT_NAME,
    runtime_unit_dir,
};
/// `Read` supplies `read_to_end` and `take`,
/// the bounded read below.
use std::io::Read;
/// `OsStr` and `OsStrExt` read a path out of the bytes a record holds,
///  which are never required to be text.
use std::os::unix::ffi::OsStrExt;
/// `Path` is a borrowed filesystem path;
///  `PathBuf` is the owned sibling a function returns.
use std::path::{
    Path,
    PathBuf,
};

/// The ending of the record of one worktree's real Git,
/// inside the folder the instance's own files sit in.
const RECORD_ENDING: &str = ".git";

/// The option of the service program that names the Git it starts,
///  on a unit file of an earlier release.
const GIT_OPTION: &str = "--git";

/// The key of the unit line that holds the service program and its options.
const EXEC_START_KEY: &str = "ExecStart=";

/// What:
///  The record of one worktree's real Git:
///  `<instance>.git` in the folder the instance's sockets and notes sit in.
/// Why:
///  The server writes it there,
///  beside the address it bound,
///  and nowhere else is searched:
///  a record found by looking through other places would be a guess.
///  The folder is the one a runtime directory carries (`SOCKET_DIRECTORY`),
///  so the record sits beside the socket and beside the note that names the process.
///  A runtime directory that carries no socket file (one whose path is too long for a socket address,
///  so the service listens at an abstract name) has no record either:
///  the file sits beside the address,
///  and a name with no file has nothing beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordFile(folder, instance) { return join(folder, `${instance}.git`); }
/// ```
pub(crate) fn record_file(
    folder: &Path,
    instance: &str,
) -> PathBuf {
    return folder.join(format!("{instance}{RECORD_ENDING}"));
}

/// What:
///  The folder an instance's own files sit in,
///  below the runtime directory a session names or,
///  when it names none,
///  below the home.
///  `Option<PathBuf>` is the folder or nothing.
/// Why:
///  The record of a worktree's real Git sits there,
///  and so does its socket:
///  a session with no `XDG_RUNTIME_DIR` (a container,
///  a service's own child,
///  a cron job) keeps both in `.run` under its home,
///  which is the rule the service's own start reads (`service_host_of_a_worktree.rs`).
///  A relative runtime directory names a different folder for each directory a command runs in,
///  which is no record,
///  so nothing is looked for below one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordFolderBelow(runtime, home) { const named = runtime ?? (home && join(home, '.run')); return named && isAbsolute(named) ? join(named, 'monochromatic-git-policy-cli') : undefined; }
/// ```
pub(crate) fn record_folder_below(
    runtime: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let named: PathBuf = crate::service_host_of_a_worktree::runtime_directory(runtime, home)?;
    if !named.is_absolute() {
        // `None` says there is no folder a record could be looked for in.
        return None;
    }
    return Some(named.join(SOCKET_DIRECTORY));
}

/// What:
///  An earlier release's service unit below a runtime directory,
///  when that directory is an absolute path.
/// Why:
///   A relative runtime directory would name a different file for each directory a command runs in,
///  which is no record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitTextBelow(runtime) { return runtime && isAbsolute(runtime) ? serviceUnitFile(runtime) : undefined; }
/// ```
pub(crate) fn unit_text_below(runtime: Option<&Path>) -> Option<PathBuf> {
    let directory: &Path = runtime?;
    if !directory.is_absolute() {
        return None;
    }
    return Some(service_unit_file(directory));
}

/// What:
///  The path a record's bytes name:
///  its first line,
///  when that line is an absolute path.
/// Why:
///  The server writes one line and one absolute path,
///  and a relative one would name a different file for each directory a command runs in,
///  so it is no record.
///  The bytes are read as themselves and never as text:
///  a Git whose path is not UTF-8 still names the file that is there,
///  where a text read would name the same place with U+FFFD in it
///  (the review of `b896c60d97`,
///  finding 6).
///  A path that holds a line feed is cut at it and then fails the resolver's checks,
///  which is the safe outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedGitBytes(bytes) { const first = bytes.split('\n')[0]; return isAbsolute(first) ? first : undefined; }
/// ```
pub(crate) fn recorded_git_bytes(bytes: &[u8]) -> Option<PathBuf> {
    // What: `.position(...)` is the index of the first byte the predicate takes, or nothing.
    // Why:  Everything before the first line feed is the record's one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = bytes.indexOf(0x0a); const first = at === -1 ? bytes : bytes.subarray(0, at);
    // ```
    let first: &[u8] = match bytes.iter().position(|byte| {
        return *byte == b'\n';
    }) {
        Some(at) => &bytes[..at],
        None => bytes,
    };
    // What: `PathBuf::from(OsStr::from_bytes(...))` builds a path without a text conversion.
    // Why:  A path is bytes, and every byte the record holds is part of the file it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = Buffer.from(first);
    // ```
    let path: PathBuf = PathBuf::from(std::ffi::OsStr::from_bytes(first));
    if path.is_absolute() {
        // `Some(...)` wraps the path this record names.
        return Some(path);
    }
    // `None` says this record names nothing.
    return None;
}

/// What:
///  The Git a record names,
/// read with the bound a launcher record is read with.
/// Why:
///  A record is one line,
///  so a file past the bound is not a record this program wrote and names nothing.
///  An unreadable or missing file names nothing either,
/// and the caller keeps its stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecordedGit(record) { try { return recordedGitBytes(readFileSync(record)); } catch { return undefined; } }
/// ```
pub fn read_recorded_git(record: &Path) -> Option<PathBuf> {
    return read_within_the_bound(record)
        .as_deref()
        .and_then(recorded_git_bytes);
}

/// What:
///  Writes the record of `git`,
///  through a temporary file of this write's own and one rename.
/// Why:
///  A record written in place could be read while it holds half a path,
///  which names a file that is not the Git the service runs.
///  The rename is what makes a reader see a whole record or none.
///  The temporary file is this process's own:
///  one service holds one worktree's address,
///  so no second writer of one worktree's record runs beside this one.
///  The path is written as the bytes it holds and never as its printed form,
///  so a Git whose path is not text is recorded as itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAtomic(record, `${realGit}\n`); // writeFileSync(`${record}.${process.pid}`); renameSync(...)
/// ```
pub(crate) fn write_recorded_git(
    record: &Path,
    git: &Path,
) -> std::io::Result<()> {
    // What: the path's own bytes, then one line feed.
    // Why:  one line of one absolute path is the whole record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = Buffer.concat([Buffer.from(realGit), Buffer.from('\n')]);
    // ```
    let mut line: Vec<u8> = git.as_os_str().as_bytes().to_vec();
    line.push(b'\n');
    // What: the temporary file is named after the record and this process's number.
    // Why:  a rename publishes it whole, and two processes never write one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temporary = `${record}.${process.pid}`;
    // ```
    let temporary: PathBuf = record.with_extension(format!("git.{}", std::process::id()));
    // `?` writes the bytes and hands back the operating system's refusal.
    std::fs::write(&temporary, line)?;
    // `rename` publishes the whole record at its name in one step of the kernel.
    let published: std::io::Result<()> = std::fs::rename(&temporary, record);
    if published.is_err() {
        // What: a temporary file left by a rename that failed is removed.
        // Why:  no reader looks at it, and a later sweep must not meet it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { unlinkSync(temporary); } catch {}
        // ```
        let _left = std::fs::remove_file(&temporary);
    }
    // The rename's own answer is this write's answer.
    return published;
}

/// What:
///  Writes the record of the real Git this service runs,
///  beside the socket it bound,
///  and names the file it wrote.
///  `std::io::Result<PathBuf>` is the file or the operating system's refusal.
/// Why:
///  The server is the only process that knows both facts,
///  and a command whose `PATH` offers no real Git reads them back.
///  The refusal goes to the caller,
///  which is the service's own mode and writes the one line of its log:
///  a record that cannot be written must not end a service that can serve,
///  and this module is reached from the wrapper's own resolution too,
///  where no service log exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenBeside(socket, instance, git) { const record = recordFile(dirname(socket), instance); writeRecordedGit(record, git); return record; }
/// ```
pub(crate) fn written_beside(
    socket: &Path,
    instance: &str,
    git: &Path,
) -> std::io::Result<PathBuf> {
    // `ok_or_else` turns an address with no folder into the refusal the caller reads; no socket file has none.
    let folder: &Path = socket.parent().ok_or_else(|| {
        return std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "the socket {} has no folder to write its record in",
                socket.display()
            ),
        );
    })?;
    let record: PathBuf = record_file(folder, instance);
    write_recorded_git(record.as_path(), git)?;
    return Ok(record);
}

/// What:
///  The Git directory of the worktree a command runs in,
///  found by the first `.git` at or above `directory`.
/// Why:
///  The record is named after the worktree's instance,
///  which is the hash of that Git directory's real path,
///  so a command that reads the record has to know which worktree it is in
///  before any Git can be run:
///  the one thing the fallback has not got is a real Git to ask.
///  A `.git` directory and a `.git` pointer file are the two shapes Git itself reads,
///  and the file is read as a plain one with the bound a pointer is read with,
///  so a pipe or a link at that name cannot hold the command.
///  A command that names its Git directory another way (`GIT_DIR`,
///  `--git-dir`,
///  a `-C` elsewhere) is not followed here:
///  it reads the unit text of an earlier release's service instead,
///  and after the units go it keeps the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeGitDirAbove(directory) { for (const here of ancestors(directory)) { const dotGit = join(here, '.git'); if (isDirectory(dotGit)) return dotGit; if (isFile(dotGit)) return directoryNamedBy(here, readPlainFile(dotGit, GIT_FILE_LIMIT)); } return undefined; }
/// ```
pub(crate) fn worktree_git_dir_above(directory: &Path) -> Option<PathBuf> {
    // The directory the walk is at, which moves one step up until the file system's root.
    let mut here: PathBuf = directory.to_path_buf();
    loop {
        if let Some(git_dir) = git_dir_at(here.as_path()) {
            return Some(git_dir);
        }
        // `parent()` is the directory above, or nothing at the root.
        here = here.parent()?.to_path_buf();
    }
}

/// What:
///  The Git directory a `.git` at `worktree` names:
///  the directory itself,
///  or the directory a pointer file names.
/// Why:
///  Git's own two shapes are what a worktree's administrative directory is,
///  and the pointer's rule is the one module that reads it for every other caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitDirAt(worktree) { const name = join(worktree, '.git'); if (isDirectory(name)) return name; if (isFile(name)) return directoryNamedBy(worktree, readPlainFile(name, GIT_FILE_LIMIT)); return undefined; }
/// ```
fn git_dir_at(worktree: &Path) -> Option<PathBuf> {
    let name: PathBuf = worktree.join(".git");
    // `metadata` follows a link and opens nothing, so a pipe at the name cannot hold this.
    let found: std::fs::Metadata = std::fs::metadata(name.as_path()).ok()?;
    if found.is_dir() {
        return Some(name);
    }
    // A pointer file is read as a plain one, never past the bound a `.git` file is read with.
    let bytes: Vec<u8> = crate::plain_file::read_plain_file(
        name.as_path(),
        crate::worktree_convert_inspection::GIT_FILE_LIMIT,
    )
    .ok()?;
    return crate::git_directory_of_a_pointer_file::directory_named_by(worktree, bytes.as_slice());
}

/// What:
///  A file's bytes,
///  or nothing when it cannot be read or holds more than a record may.
/// Why:
///   The bound is the one a launcher record is read with,
///  and one byte more than the limit is read,
///  so that a file over the limit is told from one exactly at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWithinTheBound(path) { const bytes = readFileSync(path); return bytes.length > MAX ? undefined : bytes; }
/// ```
fn read_within_the_bound(path: &Path) -> Option<Vec<u8>> {
    // `.ok()` turns the open's `Result` into an `Option`, and `?` leaves with nothing.
    let file: std::fs::File = std::fs::File::open(path).ok()?;
    let mut bytes: Vec<u8> = Vec::<u8>::new();
    // `.take(n)` takes `u64`, so the count is converted once.
    let bound: u64 = MAX_SCRIPT_INSPECTION_BYTES as u64 + 1;
    file.take(bound).read_to_end(&mut bytes).ok()?;
    if bytes.len() > MAX_SCRIPT_INSPECTION_BYTES {
        return None;
    }
    return Some(bytes);
}

/// What:
///  The unit file of the commit service below a runtime directory.
///  `&Path` borrows a path (sibling:
/// `PathBuf` owns one),
/// and `PathBuf` is returned because the result is built here.
/// Why:
///  An earlier release's service unit is written there,
/// and nowhere else is searched:
///  a record found by looking through other places would be a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceUnitFile(runtimeDir: string): string { return join(runtimeDir, 'systemd/user/cli-git@.service'); }
/// ```
pub fn service_unit_file(runtime_dir: &Path) -> PathBuf {
    return runtime_unit_dir(runtime_dir).join(SERVICE_UNIT_NAME);
}

/// What:
///  Whether one word of a line is the Git option.
///  `&&str` is a borrow of a borrowed word,
/// which is the shape `.position(...)` hands its predicate.
/// Why:
///  A named predicate keeps the search below a plain call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isGitOption = (word: string) => word === '--git';
/// ```
fn is_git_option(word: &&str) -> bool {
    return *word == GIT_OPTION;
}

/// What:
///  The absolute path after `--git` on the `ExecStart` line of an earlier release's unit.
///  `Option<PathBuf>` is the path or nothing (`PathBuf | undefined`).
/// Why:
///  That release wrote the path unquoted,
/// so whitespace cuts the line into words and the word after `--git` is the path.
///  A relative path is no record,
/// because it would mean a different file for each directory the wrapper runs in.
///  A path with a space in it is cut short and then fails the checks of the resolver,
/// which is the safe outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedGitPath(unitText: string): string | undefined;
/// ```
pub fn recorded_git_path(unit_text: &str) -> Option<PathBuf> {
    for line in unit_text.lines() {
        // What:
        //  `let Some(command) = ... else { continue; };` takes the value out of an `Option` or skips to the next line.
        //  `.strip_prefix(key)` removes the key from the start and gives nothing when the key is not there.
        // Why:
        //  Only a line that starts with `ExecStart=` holds the service's command line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = line.trimStart().startsWith('ExecStart=') ? line.trimStart().slice('ExecStart='.length) : undefined; if (command === undefined) continue;
        // ```
        let Some(command) = line.trim_start().strip_prefix(EXEC_START_KEY) else {
            continue;
        };
        // What:
        //  `.split_whitespace()` cuts the line into words;
        //  `.collect()` gathers them into an owned list, `Vec<&str>` (siblings: `[&str; N]`, a fixed-size array, and `&[&str]`, a borrowed view).
        //  `: Vec<&str>` is the type written out, since `.collect()` cannot guess the list kind.
        // Why:
        //  A list can be searched for the option and indexed for the word after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = command.split(/\s+/).filter(Boolean);
        // ```
        let words: Vec<&str> = command.split_whitespace().collect();
        // `words.iter().position(is_git_option)` is the index of the first word the predicate accepts, or nothing.
        let Some(option_at) = words.iter().position(is_git_option) else {
            continue;
        };
        // What:
        //  `.get(n)` is a checked index that gives `Some(word)` or `None` where `words[n]` would panic.
        // Why:
        //  The option may be the last word of a damaged line, and a damaged record names nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = words[optionAt + 1]; if (value === undefined) continue;
        // ```
        let Some(value) = words.get(option_at + 1) else {
            continue;
        };
        // `PathBuf::from(value)` copies the word into an owned path.
        let path: PathBuf = PathBuf::from(value);
        if path.is_absolute() {
            // `Some(...)` wraps the found path; this is the function's result.
            return Some(path);
        }
    }
    // `None` says there is no record.
    return None;
}

/// What:
///  The Git an earlier release's unit file records,
/// read with the bound a launcher record is read with.
/// Why:
///  The unit is a few hundred bytes,
/// so a file past the bound is not the wrapper's unit and names nothing.
///  An unreadable or missing file names nothing either,
/// and the caller keeps its stop.
///  It is read only while the units are still written:
///  a service a command starts writes this module's own record instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecordedGitFromTheUnit(unitFile): string | undefined;
/// ```
pub(crate) fn read_recorded_git_from_the_unit(unit_file: &Path) -> Option<PathBuf> {
    // The unit's bytes are text a release wrote, so a file that is not text names nothing here.
    let bytes: Vec<u8> = read_within_the_bound(unit_file)?;
    let text: String = String::from_utf8(bytes).ok()?;
    return recorded_git_path(text.as_str());
}

/// Controls for the record the server writes,
/// the unit text,
/// and the bounds.
#[cfg(test)]
#[path = "real_git_record_tests.rs"]
mod tests;
