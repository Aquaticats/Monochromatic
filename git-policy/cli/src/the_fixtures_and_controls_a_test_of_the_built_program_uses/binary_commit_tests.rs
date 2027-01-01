//! Binary-level controls for `git commit` through the native wrapper:
//!  the transaction lands a commit,
//! applies the policies,
//! reports what blocked it,
//! leaves nothing behind,
//!  and replays or fails a commit that lost a landing race.
//! Every control runs the built executable on a disposable repository with the host's Git.

use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use super::support::{
    bounded_for,
    hermetic,
    wrapper_first_path,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_directories::in_a_fixture_root_taking_any_name;
use crate::support_fixture_directories::remove;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::{
    direct,
    direct_held,
};
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_git_processes_of_a_repository::{
    GitProcessAtWork,
    git_processes_at_work_in,
    run_before_each_look_at_git_processes,
    settle_git_processes_of_repository,
};
use crate::support_program_names_and_time_bound::{
    NATIVE_GIT_BOUND_SECONDS,
    REAL_GIT,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    git_within,
    porcelain,
    repository,
    run_direct,
    stderr_of,
    stderr_without_wait_notices,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::ffi::OsStr;
/// The two times one file of a fixture is given,
/// which `set_times` takes as one value.
use std::fs::FileTimes;
use std::path::{
    Path,
    PathBuf,
};
/// The child a repack is started as and the two streams it writes to,
/// for the control that ends one with a `SIGKILL`.
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
/// A stretch of seconds,
/// the absolute instant one fixture file is stamped with,
/// and the instant a bounded wait counts from.
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// The bound of one commit under host load,
/// in seconds;
/// the shared 5-second bound is for single Git commands.
pub(super) const COMMIT_BOUND_SECONDS: &str = "120";

/// Remove the fixture once nothing writes into it any more.
///  A landed commit may leave a maintenance child finishing for a moment under load,
/// and removing a directory that still gains entries fails with "Directory not empty";
/// the removal is tried again for up to five seconds.
pub(super) fn remove_settled(fixture: &Fixture) {
    for _ in 0..50 {
        if std::fs::remove_dir_all(&fixture.root).is_ok() || !fixture.root.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    remove(fixture);
}

/// A command for the fixture's `bin/git` with the wrapper first on PATH and the commit bound.
pub(super) fn wrapped_commit(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(fixture).as_os_str(),
        COMMIT_BOUND_SECONDS,
    );
    command.current_dir(directory).args(arguments);
    return command;
}

/// Run one wrapped commit command to its end.
pub(super) fn run_commit(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> Observed {
    return observe(&mut wrapped_commit(fixture, directory, arguments), b"");
}

/// The two spellings of literal pathspec mode:
///  the global option and the variable.
#[derive(Clone, Copy, Debug)]
enum LiteralMode {
    /// `git --literal-pathspecs <command>`.
    Option,
    /// `GIT_LITERAL_PATHSPECS=1` in the command's environment.
    Variable,
}

/// Run one wrapped command under one literal pathspec mode.
fn run_under(
    fixture: &Fixture,
    directory: &Path,
    mode: LiteralMode,
    arguments: &[&str],
) -> Observed {
    // `mut` allows the variable to be added to the command before it runs.
    let mut command: Command = match mode {
        LiteralMode::Option => {
            let mut prefixed: Vec<&str> = vec!["--literal-pathspecs"];
            prefixed.extend_from_slice(arguments);
            wrapped_commit(fixture, directory, prefixed.as_slice())
        }
        LiteralMode::Variable => wrapped_commit(fixture, directory, arguments),
    };
    if matches!(mode, LiteralMode::Variable) {
        command.env("GIT_LITERAL_PATHSPECS", "1");
    }
    return observe(&mut command, b"");
}

/// The text of a Git query against the repository.
pub(super) fn git_text(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> String {
    let output = git(fixture, repo, arguments);
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// Both streams of an observed command as text,
/// for a failure that says what Git or the wrapper said on either one.
fn stdout_and_stderr(observed: &Observed) -> String {
    return format!(
        "stdout: {}stderr: {}",
        String::from_utf8_lossy(&observed.stdout),
        stderr_of(observed)
    );
}

/// A repository with one tracked file whose worktree copy holds an uncommitted edit.
fn edited_repository(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), b"one\ntwo\n").expect("edit a");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// Make the automatic maintenance a landing starts run to its end before the wrapper returns.
///  Detached,
/// Git 2.56.0 repacks even a repository this small in the background,
/// and its `tmp_pack_*` and `tmp_idx_*`
///  files are what `git count-objects -v` reports as garbage while the repack runs;
/// a check made right after the wrapper returns then races with it.
pub(super) fn keep_maintenance_in_the_foreground(
    fixture: &Fixture,
    repo: &Path,
) {
    git(
        fixture,
        repo,
        &["config", "maintenance.autoDetach", "false"],
    );
}

/// The sorted file names in a pack directory,
/// for failure messages that name what a garbage count stands for.
fn pack_entries(pack_directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(pack_directory)
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    names.sort();
    return names;
}

/// What:
///  One name Git's own packing writes while it works,
///  and the line of Git's source that writes it.
/// Why:
///  `git count-objects -v` counts such a name as garbage,
///  so a read that judged it a leftover would report Git's own unfinished work as the wrapper's.
///  Every name here comes from the source of the Git this crate tests against,
///  2.56.1,
///  and never from a pattern guessed in this file;
///  `doc/troubleshooting/a-kill-leaves-the-pack-directory-holding-files-git-calls-garbage.md` holds each shape,
///  the commands measured against it,
///  and what clears none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitPackingFile = { what: string; writtenAt: string };
/// ```
struct GitPackingFile {
    /// What the file is,
    /// in the line a red prints for it.
    what: &'static str,
    /// Where Git's source writes that name.
    written_at: &'static str,
}

/// What:
///  The temporary names `pack-write.c` gives the files of one pack,
///  each with the words a red prints for it and the line that writes it.
/// Why:
///  One table decides both what the read sets aside and what its failure says about a file,
///  so the two cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packWriteTemporaries = [['tmp_pack_', "Git's temporary pack file", 'pack-write.c']];
/// ```
const PACK_WRITE_TEMPORARIES: &[(&str, &str, &str)] = &[
    (
        "tmp_pack_",
        "Git's temporary pack file",
        "pack-write.c's create_tmp_packfile, `odb_mkstemp(..., \"pack/tmp_pack_XXXXXX\")`",
    ),
    (
        "tmp_idx_",
        "Git's temporary index of the pack it is writing",
        "pack-write.c's write_idx_file, `odb_mkstemp(..., \"pack/tmp_idx_XXXXXX\")`",
    ),
    (
        "tmp_rev_",
        "Git's temporary reverse index of the pack it is writing",
        "pack-write.c's write_rev_file, `odb_mkstemp(..., \"pack/tmp_rev_XXXXXX\")`",
    ),
    (
        "tmp_mtimes_",
        "Git's temporary mtimes file of the pack it is writing",
        "pack-write.c's write_mtimes_file, `odb_mkstemp(..., \"pack/tmp_mtimes_XXXXXX\")`",
    ),
];

/// What:
///  How many characters `odb_mkstemp` puts where a template holds six `X`s.
/// Why:
///  A name of Git's own is the template's text plus those six,
///  so a prefix alone would set aside a name Git never writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mkstempRandomCharacters = 6;
/// ```
const MKSTEMP_RANDOM_CHARACTERS: usize = 6;

/// What:
///  The two names a multi-pack-index write holds while it works.
/// Why:
///  `midx-write.c` takes the lock with `repo_hold_lock_file_for_update`,
///  and `lockfile.c` spells the lock's name and the pid file beside it,
///  so both are Git's own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const multiPackIndexLocks = ['multi-pack-index.lock', 'multi-pack-index~pid.lock'];
/// ```
const MULTI_PACK_INDEX_LOCKS: &[(&str, &str, &str)] = &[
    (
        "multi-pack-index.lock",
        "the lock a multi-pack-index write holds",
        "midx-write.c's repo_hold_lock_file_for_update, with lockfile.c's LOCK_SUFFIX",
    ),
    (
        "multi-pack-index~pid.lock",
        "the pid file beside a multi-pack-index write's lock",
        "lockfile.c's LOCK_PID_INFIX and LOCK_SUFFIX",
    ),
];

/// What:
///  The extensions a repack's own pack carries before the repack installs it,
///  as `exts` in `repack.c` lists them.
/// Why:
///  `generated_pack_populate` adds `-%s%s`,
///  the pack's checksum and one of these,
///  to `packtmp`,
///  so a name of this shape is one Git's own packing wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repackPackExtensions = ['.bitmap', '.idx', '.mtimes', '.pack', '.promisor', '.rev'];
/// ```
const REPACK_PACK_EXTENSIONS: &[&str] =
    &[".bitmap", ".idx", ".mtimes", ".pack", ".promisor", ".rev"];

/// What:
///  The class of a file name Git's own packing writes,
///  or `None` for a name Git never writes.
/// Why:
///  The read sets aside what `git count-objects -v` counted under one of these names,
///  and a failure prints the class of each file it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitPackingFile(name: string): GitPackingFile | undefined
/// ```
fn git_packing_file(name: &str) -> Option<GitPackingFile> {
    for &(prefix, what, written_at) in PACK_WRITE_TEMPORARIES {
        let temporary: bool = name
            .strip_prefix(prefix)
            .is_some_and(|rest| return rest.len() == MKSTEMP_RANDOM_CHARACTERS);
        if temporary {
            // `Some` here is `Option`'s present variant: the name is one Git's own packing wrote.
            return Some(GitPackingFile {
                what,
                written_at,
            });
        }
    }
    if is_a_repacks_uninstalled_pack(name) {
        return Some(GitPackingFile {
            what: "the pack a repack wrote before it installed it",
            written_at: "builtin/repack.c's `.tmp-%d-pack` and generated_pack_populate's `-%s%s`",
        });
    }
    for &(lock, what, written_at) in MULTI_PACK_INDEX_LOCKS {
        if name == lock {
            return Some(GitPackingFile {
                what,
                written_at,
            });
        }
    }
    return None;
}

/// What:
///  The checksum of the pack a repack wrote before it installed it,
///  an `.tmp-<pid>-pack-<checksum><extension>` name with one of `REPACK_PACK_EXTENSIONS`,
///  or nothing for a name of another shape.
/// Why:
///  Setting this shape aside needs its whole shape,
///  the repack's own number and the pack's checksum,
///  so that no name this wrapper writes is mistaken for Git's;
///  and the checksum is what ties a repack's temporary files to the one pack they belong to,
///  which is how a lone `pack-<checksum>.pack` beside them is known to be that repack's own install in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repacksPackChecksum(name: string): string | undefined
/// ```
fn repacks_pack_checksum(name: &str) -> Option<&str> {
    let rest: &str = name.strip_prefix(".tmp-")?;
    let (pid, named): (&str, &str) = rest.split_once("-pack-")?;
    if pid.is_empty() || !pid.bytes().all(|digit| return digit.is_ascii_digit()) {
        return None;
    }
    for extension in REPACK_PACK_EXTENSIONS {
        let Some(checksum) = named.strip_suffix(extension) else {
            continue;
        };
        if checksum.is_empty()
            || !checksum
                .bytes()
                .all(|digit| return digit.is_ascii_hexdigit())
        {
            return None;
        }
        return Some(checksum);
    }
    return None;
}

/// What:
///  Whether a name is one of the files a repack wrote before it installed its pack.
/// Why:
///  The read sets those names aside by their shape alone,
///  which `repacks_pack_checksum` decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isARepacksUninstalledPack(name: string): boolean
/// ```
fn is_a_repacks_uninstalled_pack(name: &str) -> bool {
    return repacks_pack_checksum(name).is_some();
}

/// What:
///  Whether a repack was installing this pack when the read was taken:
///  a `.tmp-<pid>-pack-<checksum><extension>` name of the same checksum stands in the pack directory.
/// Why:
///  This wrapper's own commit writer writes `tmp-pack-<checksum>.pack` and never a `.tmp-<pid>-pack-` name,
///  so the same checksum under the repack's shape proves the repack wrote the pack;
///  `stage_tmp_packfiles` renames the pack into place before `rename_tmp_packfile_idx` renames its index,
///  so a kill inside that window leaves `pack-<checksum>.pack` with the repack's own temporaries beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepackWasInstalling(root: string, standing: string[]): boolean
/// ```
fn a_repack_was_installing(
    root: &str,
    standing: &[String],
) -> bool {
    let Some(checksum) = root.strip_prefix("pack-") else {
        return false;
    };
    return standing.iter().any(|name| {
        return repacks_pack_checksum(name) == Some(checksum);
    });
}

/// What:
///  Whether a name is one file of a pack Git's own packing had finished writing,
///  but had not finished installing:
///  `pack-<checksum>` with one of `REPACK_PACK_EXTENSIONS`.
/// Why:
///  `stage_tmp_packfiles` renames a pack into place before `rename_tmp_packfile_idx` renames its index,
///  so a kill between the two leaves `pack-<checksum>.pack` with no `.idx` beside it,
///  and `git count-objects -v` counts that name as garbage.
///  A name of this shape is not enough to decide anything:
///  this wrapper's own commit writer writes exactly the same two names
///  (`commit_objects_pack.rs`'s `pack-<pack_sum>.pack`,
///  then `pack-<pack_sum>.idx`),
///  so whether such a file is Git's own unfinished install or a new pack of this wrapper's
///  is decided by the pack directory as it stood before the fault,
///  in `class_of_a_counted_file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAFinishedPackName(name: string): boolean
/// ```
fn is_a_finished_pack_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("pack-") else {
        return false;
    };
    for extension in REPACK_PACK_EXTENSIONS {
        let Some(checksum) = rest.strip_suffix(extension) else {
            continue;
        };
        return !checksum.is_empty()
            && checksum
                .bytes()
                .all(|digit| return digit.is_ascii_hexdigit());
    }
    return false;
}

/// What:
///  The stem of a finished pack name (`pack-<checksum>` of `pack-<checksum>.pack`),
///  or `None` for a name that is not one of a pack's files.
/// Why:
///  Two files of one pack share this stem,
///  so the stems the pack directory held complete are what tell a pack whose index was
///  removed from a pack whose index was never written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishedPackRoot(name: string): string | undefined
/// ```
fn finished_pack_root(name: &str) -> Option<String> {
    if !is_a_finished_pack_name(name) {
        return None;
    }
    let dot: usize = name.rfind('.').expect("a finished pack name holds a dot");
    // `Some` here is `Option`'s present variant: the name's stem, shared by its pack and its index.
    return Some(String::from(&name[..dot]));
}

/// What:
///  The stems of the packs a pack directory holds complete:
///  one `pack-<checksum>` for each pack
///  whose `.pack` and `.idx` both stand there.
/// Why:
///  A control reads this before it starts the command its fault hits,
///  and the read of the finished state sets a lone pack aside only where this listing held it complete,
///  because a pack that stood whole and lost its index is a pack Git's own removal or rename was cut in,
///  while a pack with no index that the listing never held whole is a new pack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packsADirectoryHoldsComplete(packDirectory: string): string[]  // pack and index both there
/// ```
pub(super) fn packs_a_directory_holds_complete(pack_directory: &Path) -> Vec<String> {
    let names: Vec<String> = pack_entries(pack_directory);
    let mut complete: Vec<String> = Vec::new();
    for name in &names {
        let Some(root) = finished_pack_root(name) else {
            continue;
        };
        if !name.ends_with(".pack") {
            continue;
        }
        let index: String = format!("{root}.idx");
        if names.contains(&index) {
            complete.push(root);
        }
    }
    return complete;
}

/// What:
///  The number `git count-objects -v` prints for the files it counts as garbage.
/// Why:
///  Git's own answer is the count this read starts from,
///  and every name it counted is judged against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function garbageCount(counts: string): number | undefined
/// ```
fn garbage_count(counts: &str) -> Option<usize> {
    for line in counts.lines() {
        let Some(number) = line.strip_prefix("garbage: ") else {
            continue;
        };
        return number.trim().parse::<usize>().ok();
    }
    return None;
}

/// What:
///  The paths of the files `git count-objects -v` counted,
///  as the warnings on its standard error name them.
/// Why:
///  The count says how many there are and nothing about which,
///  and this read judges each name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countedFiles(said: string): string[]; // every `warning: <why>: <path>`
/// ```
fn counted_files(said: &str) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for line in said.lines() {
        let Some(warning) = line.strip_prefix("warning: ") else {
            continue;
        };
        let Some((_, path)) = warning.split_once(": ") else {
            continue;
        };
        paths.push(String::from(path));
    }
    return paths;
}

/// What:
///  The last name of a path Git printed.
/// Why:
///  Git names a counted file by its path from the repository,
///  and the classes above are decided by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameOf(path: string): string; // path.split('/').at(-1)
/// ```
fn name_of(path: &str) -> &str {
    return path.rsplit('/').next().unwrap_or(path);
}

/// What:
///  The words a red prints for one file the pack read found:
///  its class,
///  or which writer of the wrapper left it.
/// Why:
///  A reader of a red must know which state it met without opening a log,
///  and this wrapper's own commit writer writes a pack's two names in a way no Git does,
///  before its index exists.
///  `packs_before` is what the pack directory held complete before the fault,
///  and `standing` is what it holds now:
///  a lone finished pack whose stem stood there before is Git's own removal cut,
///  one whose checksum stands under a repack's temporary name is that repack's install in flight,
///  and one that neither describes is a new pack nothing here wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classOfACountedFile(name: string, packsBefore: string[], standing: string[]): string
/// ```
fn class_of_a_counted_file(
    name: &str,
    packs_before: &[String],
    standing: &[String],
) -> String {
    if let Some(file) = git_packing_file(name) {
        return format!(
            "{}, which Git's own packing wrote at {}",
            file.what, file.written_at
        );
    }
    if name.starts_with("tmp-pack-") {
        return String::from(
            "the temporary pack of this wrapper's own commit writer (`commit_objects_pack.rs`), which no Git writes",
        );
    }
    if let Some(root) = finished_pack_root(name) {
        if packs_before.contains(&root) {
            return format!(
                "one file of the pack {root}, which the pack directory held complete before the fault, so Git's own removal or rename was cut in it"
            );
        }
        if a_repack_was_installing(root.as_str(), standing) {
            return format!(
                "the pack {root}, which a repack was installing: its temporary names `.tmp-<pid>-pack-` with that same checksum stand beside it, and this wrapper writes no such name"
            );
        }
        return format!(
            "a new pack with no index beside it ({root}), which either a repack's install or this wrapper's own commit writer leaves"
        );
    }
    return String::from("no name Git's own packing writes");
}

/// What:
///  Whether a counted file is a leftover of the wrapper's or Git's own unfinished work.
/// Why:
///  A name of Git's own is set aside;
///  a finished pack name is set aside where the listing taken before the fault held it complete,
///  or where a repack's temporary names of its checksum stand beside it,
///  so a pack that neither of those describes is reported rather than forgiven.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isALeftover(name: string, packsBefore: string[], standing: string[]): boolean
/// ```
fn is_a_leftover(
    name: &str,
    packs_before: &[String],
    standing: &[String],
) -> bool {
    if git_packing_file(name).is_some() {
        return false;
    }
    if let Some(root) = finished_pack_root(name) {
        return !packs_before.contains(&root) && !a_repack_was_installing(root.as_str(), standing);
    }
    return true;
}

/// What:
///  How long a read may take to find no Git process of the repository at work
///  and a pack directory that stands still through one count.
/// Why:
///  No Git process may be at work when the verdict is taken,
///  so the wait ends when the process table shows none,
///  and this bound only ends a hang by naming the changed directory or the Git still at work;
///  sixty seconds is far past one maintenance of a fixture this size under this host's load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aVerdictIsWaitedFor = 60_000; // ms
/// ```
const A_VERDICT_IS_WAITED_FOR: Duration = Duration::from_secs(60);

/// What:
///  How often a waiting read looks at the pack directory again after a writer changed it.
/// Why:
///  A Git renaming one file is over in microseconds,
///  so a look this often sees the directory stand still as soon as the writer ends,
///  and costs one read every ten milliseconds until then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aWriterIsLookedForEvery = 10; // ms
/// ```
const A_WRITER_IS_LOOKED_FOR_EVERY: Duration = Duration::from_millis(10);

/// What:
///  One reading of the pack directory and of `git count-objects -v`,
///  with the directory taken before and after the count,
///  so that the count and the listing of one message cannot disagree.
/// Why:
///  `git count-objects -v` names on standard error each file it counted,
///  and a listing taken a moment later is another instant's:
///  with a Git still at work,
///  the two disagreed in every red of this round's first runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackRead = { counts: string; named: string[]; garbage: number; standing: string[] };
/// ```
struct PackRead {
    /// The whole text `git count-objects -v` wrote on standard output.
    counts: String,
    /// The paths the warnings on its standard error name,
    /// one `warning: <why>: <path>` for each file it counted.
    named: Vec<String>,
    /// The number `git count-objects -v` printed for the files it counted as garbage.
    garbage: usize,
    /// The names of the pack directory after the count.
    standing: Vec<String>,
}

/// What:
///  The pack directory and the count,
///  taken only once no Git process of the repository is at work
///  and while the directory stands still through the count,
///  and waiting again whenever a Git process appears or the directory or a counted name moves.
/// Why:
///  A verdict taken while Git itself is writing reports Git's own temporary pack and lock files as garbage;
///  a fixed wait cannot show that the writer ended,
///  so the process table is read until no real Git process of the repository is there,
///  and any Git that starts during the count makes the read look again after it ends.
///  A count that named a file the listing no longer holds raced a writer as well,
///  and looking again until the two agree keeps one message's count and listing from disagreeing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readThePackDirectory(fixture, repo, packDirectory): PackRead  // waits until no Git is at work
/// ```
fn read_the_pack_directory(
    fixture: &Fixture,
    repo: &Path,
    pack_directory: &Path,
) -> PackRead {
    let began: Instant = Instant::now();
    loop {
        settle_git_processes_of_repository(fixture.root.as_path());
        let before: Vec<String> = pack_entries(pack_directory);
        // Both streams: the count stands on standard output, and a warning on standard error names each file it counted.
        let counted: Output = git_within(
            fixture,
            repo,
            &["count-objects", "-v"],
            NATIVE_GIT_BOUND_SECONDS,
        );
        let after: Vec<String> = pack_entries(pack_directory);
        let at_work_after: Vec<GitProcessAtWork> = git_processes_at_work_in(fixture.root.as_path());
        let counts: String = String::from_utf8_lossy(counted.stdout.as_slice()).into_owned();
        let said: String = String::from_utf8_lossy(counted.stderr.as_slice()).into_owned();
        let garbage: usize = garbage_count(counts.as_str())
            .expect("git count-objects -v prints the number of files it counts as garbage");
        let named: Vec<String> = counted_files(said.as_str());
        let a_counted_name_is_gone: bool = named.iter().any(|path| {
            return !after.contains(&String::from(name_of(path)));
        });
        let changed: bool = before != after || a_counted_name_is_gone || !at_work_after.is_empty();
        let read: PackRead = PackRead {
            named,
            counts,
            garbage,
            standing: after,
        };
        if !changed {
            return read;
        }
        assert!(
            began.elapsed() < A_VERDICT_IS_WAITED_FOR,
            "the pack directory still moved or a Git process was still at work after {A_VERDICT_IS_WAITED_FOR:?}: at work {at_work_after:?}, directory changed {}, counted name gone {}",
            before != read.standing,
            a_counted_name_is_gone
        );
        // A writer that appeared during the count is waited for at the top; a directory that moved without one gets a pause.
        std::thread::sleep(A_WRITER_IS_LOOKED_FOR_EVERY);
    }
}

/// What:
///  The failure a pack read prints:
///  how many files Git counted,
///  the name and class of each,
///  the whole count beside the pack directory,
///  and,
///  for a read that excuses no name,
///  that it judges the number itself.
/// Why:
///  A red of this shape must say which state it met,
///  and a count that named fewer files than it counted is a fact about the read itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatThePackReadFound(read: PackRead, packsBefore: string[], excuses: boolean): string
/// ```
fn what_the_pack_read_found(
    read: &PackRead,
    packs_before: &[String],
    excuses: bool,
) -> String {
    let mut lines: Vec<String> = vec![format!(
        "Git counted {} files as garbage, and its warnings name {} of them:",
        read.garbage,
        read.named.len()
    )];
    for path in &read.named {
        lines.push(format!(
            "  {path}: {}",
            class_of_a_counted_file(name_of(path), packs_before, read.standing.as_slice())
        ));
    }
    if read.named.len() != read.garbage {
        lines.push(format!(
            "Git counted {} files and named {}, so this read cannot say which files they are",
            read.garbage,
            read.named.len()
        ));
    }
    if !excuses {
        lines.push(String::from(
            "this read excuses no name: every file Git counted here is a failure, so no Git of this repository was at work when it was taken",
        ));
    }
    lines.push(read.counts.trim_end().to_string());
    lines.push(format!("pack directory: {:?}", read.standing));
    return lines.join("\n");
}

/// What:
///  The four checks that read no count:
///  no entry in the transaction registry,
///  no index lock,
///  no shadow repository,
///  and no `.keep` in the pack directory,
///  which answer the pack directory they read.
/// Why:
///  Two reads judge the count for two scopes,
///  and both owe the same four checks,
///  which is why they stand once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertNoTransactionLockShadowOrKeep(repo): string  // the pack directory
/// ```
fn assert_no_transaction_lock_shadow_or_keep(repo: &Path) -> PathBuf {
    let git_dir: PathBuf = repo.join(".git");
    let registry: Vec<String> = std::fs::read_dir(git_dir.join("cli-git-transactions"))
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    assert_eq!(
        registry,
        Vec::<String>::new(),
        "no transaction or lock stays in the registry"
    );
    assert!(
        !git_dir.join("index.lock").exists(),
        "the real index lock is released"
    );
    let shadows: Vec<String> =
        std::fs::read_dir(git_dir.join("monochromatic-git-policy-cli/shadow"))
            .map(|entries| {
                return entries
                    .flatten()
                    .map(|entry| {
                        return entry.file_name().to_string_lossy().into_owned();
                    })
                    .collect();
            })
            .unwrap_or_default();
    assert_eq!(shadows, Vec::<String>::new(), "no shadow repository stays");
    let pack_directory: PathBuf = git_dir.join("objects/pack");
    let kept: Vec<String> = std::fs::read_dir(pack_directory.as_path())
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .filter(|name| {
                    return name.ends_with(".keep");
                })
                .collect();
        })
        .unwrap_or_default();
    assert_eq!(
        kept,
        Vec::<String>::new(),
        "no pack keeps the commit's objects alive"
    );
    return pack_directory;
}

/// What:
///  What a finished transaction must leave,
///  read for the callers that plant no fault:
///  no transaction directory,
///  no lock,
///  no shadow repository,
///  no `.keep`,
///  and `garbage: 0` from `git count-objects -v`,
///  whatever name a counted file has.
/// Why:
///  A control that lands a commit and reads the repository is not a fault sweep:
///  it has no fault that could have ended a writer mid-work,
///  so every file Git counts there is a leftover or a writer that had not ended.
///  The read waits until no Git process of the repository is at work
///  and the directory stands still through the count
///  (`read_the_pack_directory`),
///  and then excuses no name at all:
///  a `tmp_pack_*` a wrapper-started Git left behind fails it as any other file does,
///  which is the strict side of this round's rule and the sweep's own read's is the excusing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertNothingLeft(fixture, repo): void  // garbage must be 0; no name is excused
/// ```
pub(super) fn assert_nothing_left(
    fixture: &Fixture,
    repo: &Path,
) {
    let pack_directory: PathBuf = assert_no_transaction_lock_shadow_or_keep(repo);
    let read: PackRead = read_the_pack_directory(fixture, repo, pack_directory.as_path());
    assert!(
        read.garbage == 0,
        "{}",
        what_the_pack_read_found(&read, &[], false)
    );
}

/// What:
///  What a repository a fault ended must leave,
///  read for the sweeps that kill or break a service:
///  the four checks of `assert_nothing_left`,
///  and a count whose counted files are all Git's own unfinished work,
///  the packs the directory held complete before the fault,
///  or the pack a repack was installing.
/// Why:
///  A kill ends Git's own packing between writing a file and renaming it,
///  and this wrapper's own writer writes a pack's two names exactly as a repack does,
///  so the listing from before the fault and the repack's own temporary names are what tell the two apart.
///  A caller that names no listing passes an empty slice,
///  and then nothing of a finished pack's shape is set aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertNothingLeftAfterAFault(fixture, repo, packsBefore: string[]): void
/// ```
pub(super) fn assert_nothing_left_with_the_packs_before(
    fixture: &Fixture,
    repo: &Path,
    packs_before: &[String],
) {
    let pack_directory: PathBuf = assert_no_transaction_lock_shadow_or_keep(repo);
    let read: PackRead = read_the_pack_directory(fixture, repo, pack_directory.as_path());
    let leftovers: Vec<&String> = read
        .named
        .iter()
        .filter(|path| {
            return is_a_leftover(name_of(path), packs_before, read.standing.as_slice());
        })
        .collect();
    assert!(
        read.garbage == 0 || (leftovers.is_empty() && read.named.len() == read.garbage),
        "{}",
        what_the_pack_read_found(&read, packs_before, true)
    );
}

/// What:
///  The prefix of the name Git's own pack writer gives the pack file while it is still writing it.
/// Why:
///  The control below waits for exactly that file,
///  and the read sets it aside by the same text,
///  so the two can never mean different files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePackFileGitIsWriting = 'tmp_pack_';
/// ```
const THE_PACK_FILE_GIT_IS_WRITING: &str = "tmp_pack_";

/// What:
///  How many zero bytes the one blob of the repository a repack is killed in holds.
/// Why:
///  A repack of a small repository writes its temporary pack in a few milliseconds,
///  which a wait that reads the directory once a millisecond can miss altogether;
///  sixteen mebibytes take that write past a look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobBytes = 16 * 1024 * 1024;
/// ```
const BLOB_BYTES: usize = 16 * 1024 * 1024;

/// What:
///  The multiplier,
///  the addend and the first value of the generator the blob's bytes come from,
///  a linear congruential generator whose step is written here so a reader can reproduce the file.
/// Why:
///  A blob of zeros compresses to a few kilobytes,
///  and a pack of it is written before a look can catch it,
///  while bytes that do not repeat keep the write this control kills in the middle of in flight.
///  The constants are the ones `pcg32` publishes;
///  its state is only a number,
///  so any 64-bit mixture does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const streamMultiplier = 6364136223846793005n, streamAddend = 1442695040888963407n, streamSeed = 0x2545f4914f6cdd1dn;
/// ```
const STREAM_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const STREAM_ADDEND: u64 = 1_442_695_040_888_963_407;
const STREAM_SEED: u64 = 0x2545_f491_4f6c_dd1d;

/// What:
///  How long the control waits,
///  bounded,
///  for the repack it started to write its temporary pack file.
/// Why:
///  The wait must end at the state the control needs or at a failure that says what it waited for,
///  and sixty seconds is far past that write even on a loaded host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporaryPackPatience = 60_000; // ms
/// ```
const TEMPORARY_PACK_PATIENCE: Duration = Duration::from_secs(60);

/// What:
///  How long the control waits,
///  bounded,
///  for the group it killed to end.
/// Why:
///  The pack directory is read after the writer is gone,
///  so a repack that outlives this window fails the control by name rather than colouring the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killedGroupPatience = 15_000; // ms
/// ```
const KILLED_GROUP_PATIENCE: Duration = Duration::from_secs(15);

/// What:
///  One big blob committed,
///  so a repack's temporary pack file is there for a moment a look can catch.
/// Why:
///  The control kills the repack in the middle of that write,
///  and a repository this small is packed before a look sees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'big.bin'), bytesOfTheStream()); run('git', ['add', 'big.bin']); run('git', ['commit', '-m', 'blob']);
/// ```
fn commit_one_big_blob(
    fixture: &Fixture,
    repo: &Path,
) {
    let mut content: Vec<u8> = Vec::with_capacity(BLOB_BYTES);
    let mut state: u64 = STREAM_SEED;
    while content.len() < BLOB_BYTES {
        // Each byte is one step of the generator, taken from the middle of its word.
        state = state
            .wrapping_mul(STREAM_MULTIPLIER)
            .wrapping_add(STREAM_ADDEND);
        content.push((state >> 33) as u8);
    }
    std::fs::write(repo.join("big.bin"), content).expect("the big blob");
    git(fixture, repo, &["add", "--", "big.bin"]);
    git(fixture, repo, &["commit", "--quiet", "--message=blob"]);
}

/// What:
///  A repack this control starts and ends itself,
///  killed with a `SIGKILL` once its temporary pack file is in the pack directory.
/// Why:
///  That state is what `git count-objects -v` calls garbage,
///  and it is Git's own unfinished work rather than a leftover of the wrapper,
///  so the read must not report it while it still reports every leftover the wrapper owns (the control below).
///  Measured 2026-12-07 against Git 2.56.1:
///  the temporary pack file stays after `git repack -a -d`,
///  `git gc`,
///  `git maintenance run --task=gc`,
///  `git maintenance run --auto --no-detach`,
///  `git fsck --strict --no-dangling` and `git status --porcelain`,
///  and every one of those commands exits 0 over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repack = spawnOwned(realGit(['repack', '-a', '-d', '--write-midx']));
/// await until(() => packDirectory().some((name) => name.startsWith(thePackFileGitIsWriting)));
/// killpg(repack.pid, 'SIGKILL'); await reap(repack);
/// expect(readTheRepository()).not.toThrow();
/// ```
#[test]
fn a_temporary_pack_file_a_killed_repack_left_is_not_a_leftover_of_the_wrapper() {
    let fixture: Fixture = fixture("repack-killed");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    commit_one_big_blob(&fixture, repo.as_path());
    let pack_directory: PathBuf = repo.join(".git/objects/pack");
    // What the pack directory holds complete before the repack starts: the read of the state this control leaves is
    // the sweeps' read, and this listing is what tells a pack that stood whole from one this kill wrote.
    let packs_before: Vec<String> = packs_a_directory_holds_complete(pack_directory.as_path());
    // Real Git as this control starts it, with no `timeout` in front, so the group this start leads is Git itself.
    let mut command: Command = direct_held(&fixture);
    command
        .current_dir(repo.as_path())
        .args(["repack", "-a", "-d", "--write-midx"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let repack: Child = spawn_owned(&mut command).expect("the repack starts");
    // The number of the group the repack leads, which is the number this control's own start answered.
    let group: libc::pid_t = libc::pid_t::try_from(repack.id()).expect("a process ID fits");
    let began: Instant = Instant::now();
    let mut written: Option<String> = None;
    while began.elapsed() < TEMPORARY_PACK_PATIENCE {
        written = pack_entries(pack_directory.as_path())
            .into_iter()
            .find(|name| return name.starts_with(THE_PACK_FILE_GIT_IS_WRITING));
        if written.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let temporary: String = written.unwrap_or_else(|| {
        panic!(
            "the repack wrote no temporary pack file within {TEMPORARY_PACK_PATIENCE:?}: {:?}",
            pack_entries(pack_directory.as_path())
        )
    });
    // SAFETY: `killpg` takes a group number and a signal and touches no memory; the group is the one this control's own start answered.
    unsafe { libc::killpg(group, libc::SIGKILL) };
    // The leader is waited for under a ceiling of its own on every path, so nothing of this control outlives it;
    // a ceiling that was reached is the failure below, and the helper has ended the child by then.
    let ended: Option<std::process::ExitStatus> =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            repack,
            KILLED_GROUP_PATIENCE,
        )
        .ok();
    assert!(
        ended.is_some(),
        "the group this control killed is still running {KILLED_GROUP_PATIENCE:?} later"
    );
    assert!(
        pack_directory.join(temporary.as_str()).exists(),
        "the kill must leave the temporary pack file {temporary} behind: {:?}",
        pack_entries(pack_directory.as_path())
    );
    assert_nothing_left_with_the_packs_before(&fixture, repo.as_path(), packs_before.as_slice());
    remove_settled(&fixture);
}

/// What:
///  The message a failed check left,
///  whichever spelling its payload holds.
/// Why:
///  The control below reads what the pack read said and not only that it failed,
///  so a read that failed for another reason does not pass as its green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMessageOf(aFailure: unknown): string; // String(aFailure)
/// ```
fn the_message_of(a_failure: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = a_failure.downcast_ref::<String>() {
        return text.clone();
    }
    if let Some(text) = a_failure.downcast_ref::<&str>() {
        return String::from(*text);
    }
    return String::from("a check failed without a message");
}

/// What:
///  One file the wrapper left behind is planted in a repository,
///  the read is asked,
///  and what the read said is held to the words that name that file's state.
/// Why:
///  A read that failed for another reason,
///  or that stopped reporting this state,
///  must not pass for a green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReadReports(fixture, repo, planted: string, expected: string): void
/// ```
fn the_read_reports(
    fixture: &Fixture,
    repo: &Path,
    planted: &Path,
    expected: &str,
) {
    the_read_reports_with_the_packs_before(fixture, repo, planted, expected, &[]);
}

/// What:
///  `the_read_reports` with the packs the pack directory held complete before the fault:
///  a finished pack name the listing holds is not a leftover,
///  and one it does not hold is.
/// Why:
///  A control that plants a lone pack has to say whether the pack was there before the fault,
///  because that is the whole difference between Git's own cut removal and this wrapper's writer's new pack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReadReports(fixture, repo, planted, expected, packsBefore: string[]): void
/// ```
fn the_read_reports_with_the_packs_before(
    fixture: &Fixture,
    repo: &Path,
    planted: &Path,
    expected: &str,
    packs_before: &[String],
) {
    std::fs::create_dir_all(planted.parent().expect("a planted file has a folder"))
        .expect("the planted file's folder");
    std::fs::write(planted, b"").expect("the planted file");
    let read: std::thread::Result<()> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_nothing_left_with_the_packs_before(fixture, repo, packs_before);
        }));
    let said: String = the_message_of(
        read.expect_err("the read must report the planted leftover")
            .as_ref(),
    );
    assert!(
        said.contains(expected),
        "the read must name {planted:?} for what it is, and it said: {said}"
    );
    std::fs::remove_file(planted).expect("the planted file goes");
}

/// What:
///  The read still reports every leftover the wrapper owns,
///  one shape at a time:
///  an entry in the transaction registry,
///  an index lock,
///  a `.keep`,
///  the temporary pack of the wrapper's own commit writer,
///  and the new pack that writer installs before its index.
/// Why:
///  The change sets Git's own temporary names aside,
///  and a read that had simply stopped asking would pass a repository that holds one of these shapes alone;
///  the fourth and the fifth are the two shapes this wrapper itself leaves in a pack directory
///  when a kill ends its own pack write,
///  and the `no corresponding .idx` warning of `git count-objects -v` is what reports them.
///  The writer writes `tmp-<the file's name>` before it renames it,
///  and `pack-<pack_sum>.pack` before `pack-<pack_sum>.idx` (`commit_objects_pack.rs`),
///  so each name planted here is one a kill in the middle of that write leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plant('index.lock'); expect(read()).toThrow('the real index lock is released'); unplant('index.lock');
/// ```
#[test]
fn a_leftover_the_wrapper_owns_is_still_reported() {
    let fixture: Fixture = fixture("pack-read-positive");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let git_dir: PathBuf = repo.join(".git");
    let pack_directory: PathBuf = git_dir.join("objects/pack");
    the_read_reports(
        &fixture,
        repo.as_path(),
        git_dir
            .join("cli-git-transactions/left-by-a-control")
            .as_path(),
        "no transaction or lock stays in the registry",
    );
    the_read_reports(
        &fixture,
        repo.as_path(),
        git_dir.join("index.lock").as_path(),
        "the real index lock is released",
    );
    // The `.keep` stands beside the pack it keeps, so the read reaches its own check rather than the count.
    git(&fixture, repo.as_path(), &["gc", "--quiet"]);
    let packed: String = pack_entries(pack_directory.as_path())
        .into_iter()
        .find(|name| return name.ends_with(".pack"))
        .expect("the gc left one pack to keep");
    let keep: PathBuf = pack_directory.join(format!("{}.keep", packed.trim_end_matches(".pack")));
    the_read_reports(
        &fixture,
        repo.as_path(),
        keep.as_path(),
        "no pack keeps the commit's objects alive",
    );
    the_read_reports(
        &fixture,
        repo.as_path(),
        pack_directory
            .join("tmp-pack-0123456789abcdef0123456789abcdef01234567.pack")
            .as_path(),
        "the temporary pack of this wrapper's own commit writer",
    );
    // The writer's second rename: the pack is in place and its index is not, and the packs the directory held
    // before it do not hold this one.
    let packs_before: Vec<String> = packs_a_directory_holds_complete(pack_directory.as_path());
    the_read_reports_with_the_packs_before(
        &fixture,
        repo.as_path(),
        pack_directory
            .join("pack-0123456789abcdef0123456789abcdef01234567.pack")
            .as_path(),
        "a new pack with no index beside it",
        packs_before.as_slice(),
    );
    remove_settled(&fixture);
}

/// What:
///  A real Git maintenance run of the repository,
///  held at its first system call while the verdict would be taken,
///  and the verdict must return only after that process has ended.
/// Why:
///  `git count-objects -v` counts files Git itself is writing as garbage;
///  a verdict taken while the repository's own maintenance is at work reports Git's unfinished work as a leftover.
///  The planted maintenance is started under `strace` with its first `openat` delayed for a minute,
///  so it is still running when the verdict begins and never reaches any file of the repository;
///  the control's hook reports the first look at the process table that sees it,
///  then the control kills the group it started,
///  and a verdict that returned before that look is red by its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maintenance = spawnOwned(strace(['--inject=openat:delay_exit=60s:when=1', REAL_GIT, 'maintenance', 'run', '--no-detach', '--task=gc']));
/// await until(() => gitProcessesAtWorkIn(repo).length > 0);
/// const verdict = runInThread(() => assertNothingLeft(fixture, repo));
/// expect(await nextEvent()).toBe('seen'); killpg(maintenance.pgid, 'SIGKILL'); await reap(maintenance);
/// expect(await nextEvent()).toBe('done');
/// ```
#[test]
fn a_verdict_waits_until_a_running_git_maintenance_of_the_repository_has_ended() {
    let label: &str = "pack-read-running-maintenance";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let fixture: Fixture = fixture("pack-read-running-maintenance");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    // A loose object for the maintenance run's gc task to pack.
    std::fs::write(repo.join("loose.txt"), b"loose\n").expect("loose file");
    git(&fixture, repo.as_path(), &["add", "--", "loose.txt"]);
    let trace: PathBuf = fixture.root.join("maintenance-trace.txt");
    // What: the command that starts real Git maintenance under a strace delay on its first open.
    // Why:  the Git process stays alive in its first open before touching the repository, so the control chooses when it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(straceProgram()).args(['--quiet', '--quiet', '--inject=openat:delay_exit=60000000us:when=1', '--trace=openat', `--output=${trace}`, REAL_GIT, 'maintenance', 'run', '--no-detach', '--task=gc']);
    // ```
    let mut command: Command = Command::new(strace_program().expect("strace is installed"));
    command
        .arg("--quiet")
        .arg("--quiet")
        .arg("--inject=openat:delay_exit=60000000us:when=1")
        .arg("--trace=openat")
        .arg(format!("--output={}", trace.display()))
        .arg(REAL_GIT)
        .args(["maintenance", "run", "--no-detach", "--task=gc"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hermetic(&mut command, &fixture, OsStr::new("/usr/bin:/bin"));
    command.current_dir(repo.as_path());
    let child: Child = spawn_owned(&mut command).expect("the held maintenance starts");
    let group: libc::pid_t = libc::pid_t::try_from(child.id()).expect("a process ID fits");
    let began: Instant = Instant::now();
    let mut planted: Vec<GitProcessAtWork> = Vec::new();
    while began.elapsed() < TEMPORARY_PACK_PATIENCE {
        planted = git_processes_at_work_in(repo.as_path());
        // A program that has only just started shows an empty command line for a moment,
        // so the wait ends when the maintenance run itself is seen, not at the first process.
        if planted
            .iter()
            .any(|process| return process.command_line.contains("maintenance"))
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(
        !planted.is_empty(),
        "the planted Git maintenance never appeared at work within {TEMPORARY_PACK_PATIENCE:?}"
    );
    assert!(
        planted.iter().any(|process| {
            return process.command_line.contains("maintenance");
        }),
        "the planted process at work is the Git maintenance run: {planted:?}"
    );
    let (events_sender, events_receiver) = std::sync::mpsc::channel::<&'static str>();
    let fixture_ref: &Fixture = &fixture;
    let repo_ref: &Path = repo.as_path();
    std::thread::scope(|scope| {
        let worker_sender = events_sender.clone();
        let worker = scope.spawn(move || {
            let seen_sender = worker_sender.clone();
            run_before_each_look_at_git_processes(Some(Box::new(move |found| {
                if !found.is_empty() {
                    let _sent = seen_sender.send("seen");
                }
            })));
            assert_nothing_left(fixture_ref, repo_ref);
            let _sent = worker_sender.send("done");
        });
        let first: &'static str = events_receiver
            .recv_timeout(TEMPORARY_PACK_PATIENCE)
            .expect("the verdict answers within its own bound");
        assert_eq!(
            first, "seen",
            "the verdict returned while the planted Git maintenance was still at work"
        );
        // SAFETY: `killpg` takes a group number and a signal and touches no memory; the group is the one this control's own spawn answered.
        unsafe {
            libc::killpg(group, libc::SIGKILL);
        }
        let ended: Option<std::process::ExitStatus> =
            monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
                child,
                KILLED_GROUP_PATIENCE,
            )
            .ok();
        assert!(
            ended.is_some(),
            "the group this control killed is still running {KILLED_GROUP_PATIENCE:?} later"
        );
        loop {
            let event: &'static str = events_receiver
                .recv_timeout(TEMPORARY_PACK_PATIENCE)
                .expect("the verdict answers after the planted maintenance ended");
            if event == "done" {
                break;
            }
        }
        worker
            .join()
            .expect("the verdict thread ends without a panic");
    });
    assert!(
        git_processes_at_work_in(repo.as_path()).is_empty(),
        "no Git process of the repository is at work after the verdict: {:?}",
        git_processes_at_work_in(repo.as_path())
    );
    remove_settled(&fixture);
}

/// What:
///  A pack a fault had left whole,
///  whose index is gone after it,
///  is not a leftover when the pack directory held that pack complete before the fault:
///  Git's own removal of a pack it no longer needs was cut in the middle.
/// Why:
///  The one red of this shape a whole run met was a pack the listing held complete whose index a kill removed
///  (`fault_trace::a_service_killed_at_each_rename`,
///  case 1 of 12),
///  and this read must not report Git's own cut removal as the wrapper's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = packsComplete(packDir); rm(join(packDir, `${root}.idx`)); expect(() => read(before)).not.toThrow();
/// ```
#[test]
fn a_pack_a_fault_had_installed_whole_is_left_alone_when_its_index_goes() {
    let fixture: Fixture = fixture("pack-read-installed-before");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let pack_directory: PathBuf = repo.join(".git/objects/pack");
    git(&fixture, repo.as_path(), &["gc", "--quiet"]);
    let packs_before: Vec<String> = packs_a_directory_holds_complete(pack_directory.as_path());
    assert!(
        !packs_before.is_empty(),
        "the gc left a pack the listing holds complete: {packs_before:?}"
    );
    let root: &String = &packs_before[0];
    std::fs::remove_file(pack_directory.join(format!("{root}.idx"))).expect("the index goes");
    assert_nothing_left_with_the_packs_before(&fixture, repo.as_path(), packs_before.as_slice());
    remove_settled(&fixture);
}

/// What:
///  The same lone pack is a leftover when the read is given no listing of the pack directory:
///  nothing tells it that the pack ever had an index,
///  so it is a new pack with no index,
///  which is what this wrapper's own commit writer leaves between its two renames.
/// Why:
///  A read that set this shape aside whenever it stood alone would forgive exactly the kill
///  the `renameat2` sweeps aim at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plant(join(packDir, 'pack-<hex>.pack')); expect(() => read()).toThrow('a new pack with no index beside it');
/// ```
#[test]
fn a_new_pack_with_no_index_is_reported_when_no_listing_is_given() {
    let fixture: Fixture = fixture("pack-read-no-listing");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let pack_directory: PathBuf = repo.join(".git/objects/pack");
    // The excusing read with no listing is the case: nothing of a finished pack's shape is then set aside.
    the_read_reports_with_the_packs_before(
        &fixture,
        repo.as_path(),
        pack_directory
            .join("pack-0123456789abcdef0123456789abcdef01234567.pack")
            .as_path(),
        "a new pack with no index beside it",
        &[],
    );
    remove_settled(&fixture);
}

/// What:
///  A lone `pack-<checksum>.pack` that a repack was installing is not a leftover:
///  the repack's own temporary names of that same checksum stand in the pack directory.
/// Why:
///  `stage_tmp_packfiles` renames the pack into place before `rename_tmp_packfile_idx` renames its index,
///  so a kill inside that window leaves `pack-<checksum>.pack` beside `pack/tmp_idx_XXXXXX`-shaped files of
///  the same checksum,
///  and the whole run met exactly that twice
///  (`fault_trace::a_service_killed_at_each_renameat2`,
///  case 2 of 5,
///  and `..._ftruncate`,
///  case 4 of 4).
///  This wrapper's own commit writer writes `tmp-pack-<checksum>.pack` and never a `.tmp-<pid>-pack-` name,
///  so the same checksum under the repack's shape proves the repack wrote the pack.
///  The listing given here is empty on purpose:
///  the pack is new to the read,
///  and the repack's names are the only thing that sets it aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plant(join(packDir, `.tmp-4242-pack-${sum}.idx`)); plant(join(packDir, `pack-${sum}.pack`)); expect(() => read([])).not.toThrow();
/// ```
#[test]
fn a_new_pack_a_repack_was_installing_is_not_a_leftover() {
    let fixture: Fixture = fixture("pack-read-repack-installing");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let pack_directory: PathBuf = repo.join(".git/objects/pack");
    git(&fixture, repo.as_path(), &["gc", "--quiet"]);
    let complete: Vec<String> = packs_a_directory_holds_complete(pack_directory.as_path());
    let root: &String = complete.first().expect("the gc left one pack");
    let checksum: &str = root
        .strip_prefix("pack-")
        .expect("a pack's name carries its checksum");
    // The repack's window: the pack is renamed into place while its index is still the repack's own temporary.
    std::fs::remove_file(pack_directory.join(format!("{root}.idx"))).expect("the index goes");
    for extension in [".idx", ".mtimes", ".rev"] {
        std::fs::write(
            pack_directory.join(format!(".tmp-4242-pack-{checksum}{extension}")),
            b"",
        )
        .expect("the repack's temporary file");
    }
    assert_nothing_left_with_the_packs_before(&fixture, repo.as_path(), &[]);
    remove_settled(&fixture);
}

/// How many small files the maintenance control stages,
/// so that loose objects far exceed `gc.auto`.
const FILLER_FILES: usize = 3000;

/// The automatic maintenance a landing hands to the service runs:
/// with detaching off and the repack threshold at 1,
/// the loose objects of the filler are packed once the service has settled the work records,
/// and nothing of the repack stays behind.
///  The count before the commit is the positive control:
/// the filler is loose then.
///  Git 2.56.0 decides automatic maintenance with its default geometric strategy,
/// whose repack task reads `maintenance.geometric-repack.auto` (6700 objects by default) and not `gc.auto`;
/// `gc.auto` of 1 alone leaves 3000 loose objects alone even when `git maintenance run --auto` is started by hand,
/// so this control sets the threshold Git reads.
#[test]
fn the_maintenance_a_landing_hands_to_the_service_runs_once_the_work_settled() {
    let fixture: Fixture = fixture("commit-service-maintenance");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    git(&fixture, repo.as_path(), &["config", "gc.auto", "1"]);
    std::fs::create_dir(repo.join("filler")).expect("filler directory");
    for number in 0..FILLER_FILES {
        std::fs::write(
            repo.join(format!("filler/{number}.txt")),
            format!("filler {number}\n"),
        )
        .expect("filler file");
    }
    git(&fixture, repo.as_path(), &["add", "--", "filler"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=filler"],
    );
    let before: String = git_text(&fixture, repo.as_path(), &["count-objects", "-v"]);
    assert!(
        !before.contains("count: 0\n"),
        "the filler is loose before the landing: {before}"
    );
    // Set after the filler commit, so that commit starts no automatic maintenance and leaves the filler loose.
    // This control is about maintenance, so it turns on in this repository what the shared fixture configuration
    // turns off.
    git(
        &fixture,
        repo.as_path(),
        &["config", "maintenance.auto", "true"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "maintenance.geometric-repack.auto", "1"],
    );
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=second", "a.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    crate::support_observation_waiting_for_the_after_commit_work::settle_service_work(
        repo.as_path(),
    );
    let counts: String = git_text(&fixture, repo.as_path(), &["count-objects", "-v"]);
    assert!(
        counts.contains("count: 0\n"),
        "the loose objects were packed: {counts}"
    );
    assert!(counts.contains("garbage: 0\n"), "{counts}");
    assert!(
        !repo.join(".git/objects/maintenance.lock").exists(),
        "no maintenance still holds its lock"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An explicit-path commit lands the worktree content of the named path once and leaves nothing behind.
#[test]
fn an_explicit_path_commit_lands_once_and_leaves_nothing() {
    let fixture: Fixture = fixture("commit-explicit");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=second", "a.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "3"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "second"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A message that spells the path named before it stays:
/// `git commit a.txt -m a.txt` lands the path `a.txt` with the message `a.txt`,
/// as native Git does,
/// because only a token in option position is removed.
#[test]
fn a_message_equal_to_a_path_stays_and_the_path_is_committed() {
    let fixture: Fixture = fixture("commit-message-equal-path");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let arguments: [&str; 6] = [
        "-c",
        "commit.cleanup=strip",
        "commit",
        "a.txt",
        "-m",
        "a.txt",
    ];
    git(&fixture, repo.as_path(), &arguments);
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "a.txt",
        "native Git reads the later token as the message"
    );
    git(&fixture, repo.as_path(), &["reset", "--hard", "HEAD~1"]);
    std::fs::write(repo.join("a.txt"), b"one\ntwo\n").expect("edit a");
    let landed: Observed = run_commit(&fixture, repo.as_path(), &arguments);
    assert_eq!(landed.code, Some(0), "{}", stdout_and_stderr(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "a.txt"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A long option is accepted by any unambiguous prefix,
/// so the value of `--mess` is the person's message even when it spells `-o` or `--only`,
/// and `git commit --mess -o -- a.txt` lands the message `-o` as native Git does.
#[test]
fn an_abbreviated_message_keeps_a_value_that_spells_a_flag() {
    let fixture: Fixture = fixture("commit-abbreviated-message");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let arguments: [&str; 7] = [
        "-c",
        "commit.cleanup=strip",
        "commit",
        "--mess",
        "-o",
        "--",
        "a.txt",
    ];
    git(&fixture, repo.as_path(), &arguments);
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "-o",
        "native Git reads the token after the abbreviation as its value"
    );
    git(&fixture, repo.as_path(), &["reset", "--hard", "HEAD~1"]);
    std::fs::write(repo.join("a.txt"), b"one\ntwo\n").expect("edit a");
    let landed: Observed = run_commit(&fixture, repo.as_path(), &arguments);
    assert_eq!(landed.code, Some(0), "{}", stdout_and_stderr(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "-o"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A final-newline correction lands in the commit and in the worktree copy,
/// and the summary names the path.
#[test]
fn a_final_newline_correction_lands_in_the_commit_and_the_worktree() {
    let fixture: Fixture = fixture("commit-newline");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("a.txt"), b"one\ntwo").expect("edit without the final newline");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=second", "a.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("worktree copy"),
        b"one\ntwo\n"
    );
    assert!(
        stderr_of(&landed).contains("\"type\":\"fix-summary\",\"trigger\":\"pre-forward\",\"passes\":1,\"changedPaths\":[\"a.txt\"]"),
        "{}",
        stderr_of(&landed)
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A final-newline correction lands in the commit and in the worktree copy,
/// and the summary names the path,
/// under both spellings of literal pathspec mode:
/// a commit's candidate list is read with pathspec magic whatever mode the caller set.
#[test]
fn a_final_newline_correction_lands_under_literal_pathspec_mode() {
    for (index, mode) in [LiteralMode::Option, LiteralMode::Variable]
        .into_iter()
        .enumerate()
    {
        let fixture: Fixture = fixture(format!("commit-literal-newline-{index}").as_str());
        let repo: PathBuf = edited_repository(&fixture, "repo");
        std::fs::write(repo.join("a.txt"), b"one\ntwo").expect("edit without the final newline");
        let landed: Observed = run_under(
            &fixture,
            repo.as_path(),
            mode,
            &["commit", "--message=second", "--", "a.txt"],
        );
        assert_eq!(landed.code, Some(0), "{mode:?}: {}", stderr_of(&landed));
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
            "one\ntwo\n",
            "{mode:?}: the commit must hold the corrected bytes"
        );
        assert_eq!(
            std::fs::read(repo.join("a.txt")).expect("worktree copy"),
            b"one\ntwo\n",
            "{mode:?}: the worktree copy must take the corrected bytes"
        );
        assert!(
            stderr_of(&landed).contains(
                "\"type\":\"fix-summary\",\"trigger\":\"pre-forward\",\"passes\":1,\"changedPaths\":[\"a.txt\"]"
            ),
            "{mode:?}: {}",
            stderr_of(&landed)
        );
        assert_eq!(porcelain(&fixture, repo.as_path()), "", "{mode:?}");
        remove_settled(&fixture);
    }
}

/// `commit -a` stages every tracked change into the private index under both spellings of literal pathspec mode,
/// and the real index still holds only what was staged before:
/// the private staging is a magic pathspec too.
#[test]
fn a_commit_of_all_tracked_changes_lands_under_literal_pathspec_mode() {
    for (index, mode) in [LiteralMode::Option, LiteralMode::Variable]
        .into_iter()
        .enumerate()
    {
        let fixture: Fixture = fixture(format!("commit-literal-all-{index}").as_str());
        let repo: PathBuf = edited_repository(&fixture, "repo");
        let landed: Observed = run_under(
            &fixture,
            repo.as_path(),
            mode,
            &["commit", "-a", "--no-only", "--message=all"],
        );
        assert_eq!(landed.code, Some(0), "{mode:?}: {}", stderr_of(&landed));
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
            "one\ntwo\n",
            "{mode:?}: the tracked edit must land"
        );
        assert_eq!(porcelain(&fixture, repo.as_path()), "", "{mode:?}");
        remove_settled(&fixture);
    }
}

/// A staged deletion of a path a literal pathspec does not name is no concern of this commit,
/// under both spellings of literal pathspec mode:
/// `literal*.txt` names one file when the mode reads the star as text.
#[test]
fn a_staged_deletion_outside_a_literal_pathspec_is_not_this_commit() {
    for (index, mode) in [LiteralMode::Option, LiteralMode::Variable]
        .into_iter()
        .enumerate()
    {
        let fixture: Fixture = fixture(format!("commit-literal-deletion-{index}").as_str());
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        std::fs::write(repo.join("literal*.txt"), b"star base\n").expect("star");
        std::fs::write(repo.join("literal-other.txt"), b"other base\n").expect("other");
        git(
            &fixture,
            repo.as_path(),
            &["add", "--", "literal*.txt", "literal-other.txt"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        keep_maintenance_in_the_foreground(&fixture, repo.as_path());
        git(
            &fixture,
            repo.as_path(),
            &["rm", "--quiet", "--cached", "--", "literal-other.txt"],
        );
        std::fs::write(repo.join("literal*.txt"), b"star edit\n").expect("edit the literal star");
        let landed: Observed = run_under(
            &fixture,
            repo.as_path(),
            mode,
            &["commit", "--message=wrapped", "--", "literal*.txt"],
        );
        assert_eq!(landed.code, Some(0), "{mode:?}: {}", stderr_of(&landed));
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
            "wrapped",
            "{mode:?}: the commit must land"
        );
        let tree: String = git_text(
            &fixture,
            repo.as_path(),
            &["ls-tree", "--name-only", "HEAD"],
        );
        assert!(tree.contains("literal*.txt"), "{mode:?}: {tree}");
        assert_eq!(
            git_text(
                &fixture,
                repo.as_path(),
                &["show", "HEAD:literal-other.txt"]
            ),
            "other base\n",
            "{mode:?}: the unselected path keeps the content the base had"
        );
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["show", "HEAD:literal*.txt"]),
            "star edit\n",
            "{mode:?}: the selected path holds its worktree content"
        );
        assert!(
            porcelain(&fixture, repo.as_path()).contains("D  literal-other.txt"),
            "{mode:?}: the deletion of a path this selection does not name stays staged: {}",
            porcelain(&fixture, repo.as_path())
        );
        assert_nothing_left(&fixture, repo.as_path());
        remove_settled(&fixture);
    }
}

/// The only configuration file the native wrapper reads.
const CONFIG_FILE_NAME: &str = "monochromatic-git-policy-cli.config.jsonc";

/// A secret a commit stages by path is refused before it lands,
/// under both spellings of literal pathspec mode,
/// and the matched text never reaches an event.
#[test]
fn a_forbidden_string_stops_a_commit_under_literal_pathspec_mode() {
    let canary: String = ["LITERAL", "MODE", "CANARY"].join("-");
    for (index, mode) in [LiteralMode::Option, LiteralMode::Variable]
        .into_iter()
        .enumerate()
    {
        let fixture: Fixture = fixture(format!("commit-literal-secret-{index}").as_str());
        let repo: PathBuf = edited_repository(&fixture, "repo");
        std::fs::create_dir(repo.join("rules")).expect("rules directory");
        std::fs::write(repo.join("rules/private.txt"), format!("{canary}\n")).expect("rules");
        std::fs::write(
            repo.join(CONFIG_FILE_NAME),
            "{ \"policies\": { \"security/forbidden-strings\": [\"error\", { \"builtinRules\": false, \"rulesFile\": \"rules/private.txt\" }] } }\n",
        )
        .expect("configuration");
        git(
            &fixture,
            repo.as_path(),
            &["add", "--", "rules/private.txt", CONFIG_FILE_NAME],
        );
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=config"],
        );
        std::fs::write(repo.join("leak.txt"), format!("token = {canary}\n")).expect("leak");
        let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
        let refused: Observed = run_under(
            &fixture,
            repo.as_path(),
            mode,
            &["commit", "--message=leak", "--", "leak.txt"],
        );
        let reported: String = stderr_of(&refused);
        assert_eq!(refused.code, Some(1), "{mode:?}: {reported}");
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
            before,
            "{mode:?}: nothing may land"
        );
        assert!(
            reported.contains("\"type\":\"finding\""),
            "{mode:?}: {reported}"
        );
        assert!(
            reported.contains("\"policyId\":\"security/forbidden-strings\""),
            "{mode:?}: {reported}"
        );
        assert!(
            reported.contains("\"trigger\":\"pre-forward\""),
            "{mode:?}: {reported}"
        );
        assert!(
            reported.contains("\"path\":\"leak.txt\""),
            "{mode:?}: {reported}"
        );
        assert!(
            !reported.contains(canary.as_str()),
            "{mode:?}: the matched text must not reach an event: {reported}"
        );
        remove_settled(&fixture);
    }
}

/// A dry run commits nothing and starts no transaction.
#[test]
fn a_dry_run_commits_nothing() {
    let fixture: Fixture = fixture("commit-dry-run");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let dry: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--dry-run", "--message=x", "a.txt"],
    );
    assert_eq!(dry.code, Some(0), "{}", stderr_of(&dry));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert!(
        !repo.join(".git/monochromatic-git-policy-cli").exists(),
        "a dry run creates no shadow area"
    );
    remove_settled(&fixture);
}

/// `commit -a` commits every tracked change,
/// including a deletion.
#[test]
fn a_commit_of_all_tracked_changes_lands_them() {
    let fixture: Fixture = fixture("commit-all");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("b.txt"), b"b\n").expect("b");
    git(&fixture, repo.as_path(), &["add", "--", "b.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=more"],
    );
    std::fs::remove_file(repo.join("b.txt")).expect("remove b");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "-a", "--no-only", "--message=all"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["ls-tree", "--name-only", "HEAD"]
        )
        .trim(),
        "a.txt"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A commit that names no path while commit-only enforcement is active is rejected with exit status 1.
#[test]
fn a_blocking_finding_stops_the_commit_with_status_one() {
    let fixture: Fixture = fixture("commit-blocked");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let blocked: Observed = run_commit(&fixture, repo.as_path(), &["commit", "--message=x"]);
    assert_eq!(blocked.code, Some(1), "{}", stderr_of(&blocked));
    assert!(
        stderr_of(&blocked).contains("commit-only/pathspec-required"),
        "{}",
        stderr_of(&blocked)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "M  a.txt\n");
    remove_settled(&fixture);
}

/// A correction that makes the commit identical to its base creates no commit and reconciles the copies.
#[test]
fn a_correction_that_restores_the_base_is_a_no_change_normalization() {
    let fixture: Fixture = fixture("commit-no-change");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("a.txt"), b"one").expect("remove the final newline");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let result: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=x", "a.txt"],
    );
    assert_eq!(result.code, Some(1), "{}", stderr_of(&result));
    assert!(
        stderr_of(&result).contains("\"code\":\"commit-normalization/no-change\""),
        "{}",
        stderr_of(&result)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("worktree copy"),
        b"one\n"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An amend replaces the head commit,
/// and an empty commit lands only with `--allow-empty`:
/// without the flag both the wrapper and real Git refuse it and nothing lands.
#[test]
fn an_amend_replaces_the_head_and_an_empty_commit_needs_its_flag() {
    let fixture: Fixture = fixture("commit-amend");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let amended: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--amend", "--message=amended", "a.txt"],
    );
    assert_eq!(amended.code, Some(0), "{}", stderr_of(&amended));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "2"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "amended"
    );
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--message=empty"],
    );
    let refused_directly: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--message=empty"],
    );
    assert_ne!(refused.code, Some(0), "{}", stderr_of(&refused));
    assert_eq!(
        refused.code,
        refused_directly.code,
        "{}",
        stderr_of(&refused)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "2"
    );
    let empty: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--allow-empty", "--no-only", "--message=empty"],
    );
    assert_eq!(empty.code, Some(0), "{}", stderr_of(&empty));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "3"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An unknown option reaches Git,
/// which refuses it;
/// nothing lands.
#[test]
fn an_unknown_option_is_refused_by_git_and_nothing_lands() {
    let fixture: Fixture = fixture("commit-unknown-option");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-such-option", "a.txt"],
    );
    let direct: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["commit", "--no-such-option", "a.txt"],
    );
    assert_eq!(refused.code, direct.code, "{}", stderr_of(&refused));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    remove_settled(&fixture);
}

/// A termination signal sent to the wrapper alone while the commit sits in the editor ends the commit's Git,
/// leaves no transaction behind,
/// and exits with 128 plus the signal number.
/// The wrapper runs with no `timeout` in front of it:
/// `timeout` forwards a signal to its whole process group,
/// which would end Git and the editor directly and leave the wrapper's own
///  relay untested (`binary_fault_signal_tests.rs`).
#[test]
fn a_termination_signal_during_the_editor_ends_the_commit_and_leaves_nothing() {
    let fixture: Fixture = fixture("commit-signal");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let started: PathBuf = fixture.root.join("editor-started");
    let editor: PathBuf = super::support::stalling_editor(&fixture, started.as_path());
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let mut command: Command =
        super::fault_run::unbounded_wrapper(&fixture, repo.as_path(), &["commit", "a.txt"]);
    command.env("GIT_EDITOR", &editor);
    let mut running = super::fault_run::spawn_watched(&fixture, &mut command);
    running.wait_for(started.as_path());
    super::fault_run::send(running.id(), libc::SIGTERM);
    let finished = running.finish();
    assert_eq!(
        finished.status.code(),
        Some(143),
        "{}",
        String::from_utf8_lossy(finished.stderr.as_slice())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// `git commit --patch` stages the hunks chosen on standard input into the private index,
/// and only those land.
#[test]
fn a_patch_selection_lands_the_chosen_hunk() {
    let fixture: Fixture = fixture("commit-patch");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let landed: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--patch", "--message=chosen"],
        ),
        b"y\n",
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "chosen"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// `git commit --interactive` runs the file menu against the private index the same way.
#[test]
fn an_interactive_selection_lands_the_chosen_file() {
    let fixture: Fixture = fixture("commit-interactive");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let landed: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--interactive", "--message=chosen"],
        ),
        b"u\n1\n\nq\n",
    );
    assert_eq!(
        landed.code,
        Some(0),
        "{}{}",
        stderr_of(&landed),
        String::from_utf8_lossy(landed.stdout.as_slice())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// With `--allow-empty`,
/// a correction that restores the base still creates the commit the user asked for.
#[test]
fn an_allowed_empty_commit_is_not_a_no_change_normalization() {
    let fixture: Fixture = fixture("commit-allow-empty-normalized");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("a.txt"), b"one").expect("remove the final newline");
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--allow-empty",
            "--message=empty on purpose",
            "a.txt",
        ],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "3"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"]),
        before
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// `--include` commits the named path's worktree content together with what is already staged.
#[test]
fn include_commits_the_named_path_together_with_the_staged_changes() {
    let fixture: Fixture = fixture("commit-include");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("b.txt"), b"b\n").expect("b");
    git(&fixture, repo.as_path(), &["add", "--", "b.txt"]);
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--include", "--message=both", "a.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:b.txt"]),
        "b\n"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// `--pathspec-from-file` names the committed paths from a file,
/// and `-` reads them from standard input.
#[test]
fn a_pathspec_file_selects_the_committed_paths() {
    let fixture: Fixture = fixture("commit-pathspec-file");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("b.txt"), b"b\n").expect("b");
    std::fs::write(repo.join("list.txt"), b"a.txt\n").expect("list");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=listed",
            "--pathspec-from-file=list.txt",
        ],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n"
    );
    assert!(
        !git_text(
            &fixture,
            repo.as_path(),
            &["ls-tree", "--name-only", "HEAD"]
        )
        .contains("b.txt")
    );
    std::fs::write(repo.join("a.txt"), b"one\ntwo\nthree\n").expect("edit a again");
    let from_input: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--message=piped", "--pathspec-from-file=-"],
        ),
        b"a.txt\n",
    );
    assert_eq!(from_input.code, Some(0), "{}", stderr_of(&from_input));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\nthree\n"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "piped"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An explicit-path commit cannot record a deletion staged for a path that stays on disk:
/// the finding says so and offers the index-backed form,
/// and that form records the deletion and keeps the file (issue 472).
#[test]
fn an_explicit_path_commit_of_a_staged_deletion_that_stays_on_disk_offers_the_index_form() {
    let fixture: Fixture = fixture("commit-staged-deletion");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    git(
        &fixture,
        repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "a.txt"],
    );
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=untrack", "a.txt"],
    );
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    let text: String = stderr_of(&refused);
    assert!(
        text.contains("commit-only/staged-deletion-worktree-present"),
        "{text}"
    );
    assert!(text.contains("[\\\"a.txt\\\"]"), "{text}");
    assert!(text.contains("--no-only"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "D  a.txt\n?? a.txt\n");
    assert_nothing_left(&fixture, repo.as_path());
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--message=untrack"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["ls-tree", "--name-only", "HEAD"]
        )
        .trim(),
        ""
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("the file stays"),
        b"one\ntwo\n"
    );
    remove_settled(&fixture);
}

/// A repository with `a.txt` and `b.txt` tracked and an uncommitted edit in each,
/// for the selections that name one path and exclude another.
fn two_edited_files(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("a.txt"), b"a base\n").expect("a");
    std::fs::write(repo.join("b.txt"), b"b base\n").expect("b");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), b"a edit\n").expect("edit a");
    std::fs::write(repo.join("b.txt"), b"b edit\n").expect("edit b");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// An exclusion subtracts the exact path it names,
/// so `a.txt ':(exclude)a.txt'` is a selection no path matches:
/// nothing lands and both edits stay where the person left them.
#[test]
fn an_exclusion_of_an_exact_path_leaves_nothing_to_commit() {
    let fixture: Fixture = fixture("commit-exclusion-of-exact-path");
    let repo: PathBuf = two_edited_files(&fixture, "repo");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=selected",
            "--",
            "a.txt",
            ":(exclude)a.txt",
        ],
    );
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "the excluded path may not land: {}",
        stderr_of(&refused)
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), " M a.txt\n M b.txt\n");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The stat data of one worktree file as an index entry stores it,
/// for a failure that names how the index and the file disagree.
fn held_file_state(path: &Path) -> Option<(u64, u64, u32, u32, u32, i64, i64)> {
    use std::os::unix::fs::MetadataExt as _;
    return std::fs::symlink_metadata(path).ok().map(|held| {
        return (
            held.dev(),
            held.ino(),
            held.size() as u32,
            held.ctime() as u32,
            held.ctime_nsec() as u32,
            held.mtime(),
            held.mtime_nsec(),
        );
    });
}

/// The modification time of a repository's index,
/// which a landing must keep when it installs the index it built.
fn index_time(repo: &Path) -> std::time::SystemTime {
    return std::fs::metadata(repo.join(".git/index"))
        .expect("the repository's index")
        .modified()
        .expect("a modification time");
}

/// The exclusion narrows the exact paths and takes no path the person did not name:
/// `a.txt b.txt ':(exclude)b.txt'` lands the edit of `a.txt` and leaves the edit of `b.txt` pending.
///  The index the landing installs keeps the time the person's index had,
/// so Git still reads the entry of `b.txt`:
/// a stat check compares the fields it reads only to the second,
/// and an edit made in the same second as the stat that index records differs from it in nothing Git compares.
#[test]
fn an_exclusion_keeps_the_unselected_exact_path_out_of_the_commit() {
    let fixture: Fixture = fixture("commit-exclusion-narrows");
    let repo: PathBuf = two_edited_files(&fixture, "repo");
    let stamped: std::time::SystemTime = index_time(repo.as_path());
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=selected",
            "--",
            "a.txt",
            "b.txt",
            ":(exclude)b.txt",
        ],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        index_time(repo.as_path()),
        stamped,
        "the installed index must keep the time the person's index had, or Git trusts stat data it would read again"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "a edit\n"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:b.txt"]),
        "b base\n",
        "b.txt is excluded from this selection"
    );
    assert_eq!(
        std::fs::read(repo.join("b.txt")).expect("b.txt stays in the worktree"),
        b"b edit\n",
        "the worktree edit of b.txt stays where the person left it"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        " M b.txt\n",
        "the index records {}; the file is {:?}; the unstaged listing is {:?}",
        git_text(
            &fixture,
            repo.as_path(),
            &["ls-files", "--debug", "--", "b.txt"]
        ),
        held_file_state(repo.join("b.txt").as_path()),
        git_text(
            &fixture,
            repo.as_path(),
            &["diff-files", "--name-status", "--"]
        )
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A `--pathspec-from-file` names the same paths the command line names,
/// so a staged deletion whose file stays on disk gets the same finding:
/// the commit is not made,
/// the file keeps its bytes,
/// and the deletion stays staged.
#[test]
fn a_pathspec_file_of_a_staged_deletion_that_stays_on_disk_gets_the_finding() {
    let fixture: Fixture = fixture("commit-pathspec-file-staged-deletion");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    git(
        &fixture,
        repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "a.txt"],
    );
    std::fs::write(repo.join("list.txt"), b"a.txt\n").expect("list");
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=wrapped",
            "--pathspec-from-file=list.txt",
        ],
    );
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    let text: String = stderr_of(&refused);
    assert!(
        text.contains("commit-only/staged-deletion-worktree-present"),
        "{text}"
    );
    assert!(text.contains("[\\\"a.txt\\\"]"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "nothing may land"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("the file stays"),
        b"one\ntwo\n"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        "D  a.txt\n?? a.txt\n?? list.txt\n"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A pathspec list read from standard input is the same selection as a list file,
/// so the staged deletion it names gets the finding too.
#[test]
fn a_pathspec_list_from_standard_input_of_a_staged_deletion_gets_the_finding() {
    let fixture: Fixture = fixture("commit-pathspec-input-staged-deletion");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    git(
        &fixture,
        repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "a.txt"],
    );
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = observe(
        &mut wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--message=wrapped", "--pathspec-from-file=-"],
        ),
        b"a.txt\n",
    );
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    assert!(
        stderr_of(&refused).contains("commit-only/staged-deletion-worktree-present"),
        "{}",
        stderr_of(&refused)
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head,
        "nothing may land"
    );
    assert_eq!(
        std::fs::read(repo.join("a.txt")).expect("the file stays"),
        b"one\ntwo\n"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "D  a.txt\n?? a.txt\n");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A staged deletion below an ignored directory gets the same finding,
/// not Git's hint to force-add the ignored path.
#[test]
fn a_staged_deletion_below_an_ignored_directory_is_not_answered_with_a_force_add_hint() {
    let fixture: Fixture = fixture("commit-staged-deletion-ignored");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::create_dir(repo.join("tool")).expect("tool directory");
    std::fs::write(repo.join("tool").join("name"), b"local\n").expect("tool file");
    git(&fixture, repo.as_path(), &["add", "--", "tool/name"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join(".gitignore"), b"/tool/\n").expect("ignore rule");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignore", "--", ".gitignore"],
    );
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "tool/name"],
    );
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=untrack", "tool/name"],
    );
    assert_eq!(refused.code, Some(1), "{}", stderr_of(&refused));
    let text: String = stderr_of(&refused);
    assert!(
        text.contains("commit-only/staged-deletion-worktree-present"),
        "{text}"
    );
    assert!(!text.contains("Use -f"), "{text}");
    assert!(
        !text.contains("ignored by one of your .gitignore files"),
        "{text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// Files an ignore rule matches but the real index stages are committed by a directory pathspec and by a file
/// pathspec,
/// with the worktree content,
/// as native Git commits them (issue 1807).
#[test]
fn explicit_paths_commit_staged_additions_that_an_ignore_rule_matches() {
    let fixture: Fixture = fixture("commit-staged-ignored");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join(".gitignore"), b"*.js\n").expect("ignore rule");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignore", "--", ".gitignore"],
    );
    std::fs::create_dir(repo.join("lib")).expect("lib");
    std::fs::write(repo.join("lib/_a.js"), b"a\n").expect("_a");
    std::fs::write(repo.join("lib/_b.js"), b"b\n").expect("_b");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--force", "--", "lib/_a.js", "lib/_b.js"],
    );
    let by_directory: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=lib", "--", "lib"],
    );
    assert_eq!(by_directory.code, Some(0), "{}", stderr_of(&by_directory));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["ls-tree", "--name-only", "-r", "HEAD", "lib"]
        ),
        "lib/_a.js\nlib/_b.js\n"
    );
    std::fs::write(repo.join("lib/_a.js"), b"a2\n").expect("edit _a");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--force", "--", "lib/_a.js"],
    );
    std::fs::write(repo.join("lib/_a.js"), b"a3\n").expect("edit _a again");
    let by_file: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=file", "--", "lib/_a.js"],
    );
    assert_eq!(by_file.code, Some(0), "{}", stderr_of(&by_file));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:lib/_a.js"]),
        "a3\n"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The second the one timestamp tick of this control stands at,
/// as seconds from the epoch.
/// It is a made-up value:
/// nothing here is a claim about the clock or about the granularity of any file system.
const THE_ONE_TICK_SECONDS: u64 = 1_700_000_000;

/// What:
///  Give one file of a fixture the access and modification time of the one tick,
///  to the nanosecond.
/// Why:
///  Git's racy rule compares an entry's recorded modification time with the index file's own,
///  so the state the rule is about is written into those times rather than slept for,
///  which makes the control the same on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stampWithTheOneTick = (path: string) => utimes(path, THE_ONE_TICK, THE_ONE_TICK);
/// ```
fn stamp_with_the_one_tick(path: &Path) {
    // What: the epoch plus the tick's seconds, which is one absolute instant.
    // Why:  `set_times` wants an instant, and every file time counts from the epoch.
    let moment: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(THE_ONE_TICK_SECONDS);
    // What: the file opened for writing without truncating it, which is the handle the times are set through.
    // Why:  the times are set through an open descriptor, as the landing sets the live index's times.
    let opened: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the file whose times the control writes");
    // What: both times in one value, given to the file in one call.
    // Why:  a file stamped twice could be seen between the two, and one call leaves no such moment.
    opened
        .set_times(FileTimes::new().set_accessed(moment).set_modified(moment))
        .expect("the times the control writes");
}

/// What:
///  A file staged,
///  its index written,
///  and the file rewritten to the same size inside one timestamp tick,
///  then committed by its explicit path:
///  the commit holds the bytes the file has now.
/// Why:
///  A rewrite inside the tick leaves every stat field Git compares equal to the record,
///  so the racy rule is the one test that tells Git to hash the file:
///  Git reads an entry whose modification time is not older than the index file's own as racily clean
///  (`is_racy_stat` in Git's `read-cache.c`),
///  and hashes it.
///  A private index dated by its own write is newer than the record,
///  so the `git add` that stages the selection trusts it and the commit lands the blob the person replaced.
///  The change time is not compared here,
///  as a person's own backup configuration leaves it:
///  on a file system that stores whole seconds the change time of such a rewrite is inside the tick too,
///  and a file system that stores nanoseconds would catch the rewrite by that field before the rule was read.
#[test]
fn an_explicit_path_commit_hashes_a_file_rewritten_inside_the_tick_its_index_records() {
    let fixture: Fixture = fixture("commit-racy-one-tick");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    git(
        &fixture,
        repo.as_path(),
        &["config", "core.trustctime", "false"],
    );
    std::fs::write(repo.join("f.txt"), b"aaaa\n").expect("the file this control rewrites");
    stamp_with_the_one_tick(repo.join("f.txt").as_path());
    // What: the person's own staging, which records the tick as the entry's modification time.
    // Why:  it is the stat data the commit carries, and the racy rule compares it with the index's date.
    git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
    // What: the index file's own date put in the tick its entry records.
    // Why:  this is the write Git makes in the same tick as the record, and the racy rule is that comparison.
    stamp_with_the_one_tick(repo.join(".git").join("index").as_path());
    // What: the same size inside the tick, so the record still equals every field Git compares.
    // Why:  a size or a time that moved would let Git find the rewrite without the racy rule.
    std::fs::write(repo.join("f.txt"), b"bbbb\n").expect("the same size, inside the tick");
    stamp_with_the_one_tick(repo.join("f.txt").as_path());
    // What: Git's own answer about the person's index, which hashes the file and names the change.
    // Why:  the fixture is the racy state only if Git's rule against the person's index date finds the rewrite,
    //  and this read writes nothing.
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff-files", "--name-status", "--", "f.txt"]
        ),
        "M\tf.txt\n",
        "the person's index is racy for this file, so Git hashes the rewrite"
    );
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=one-tick", "--", "f.txt"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:f.txt"]),
        "bbbb\n",
        "the commit holds the bytes the file was rewritten to: {}",
        stdout_and_stderr(&landed)
    );
    assert_eq!(
        std::fs::read(repo.join("f.txt")).expect("the worktree file stays"),
        b"bbbb\n",
        "the worktree file is where the person left it"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A named file of a worktree the command line selects with `--git-dir` and `--work-tree`,
///  committed from a directory outside that worktree:
///  the ignored one is refused with the named-ignored finding,
///  and the one nothing ignores is committed as an exact path.
/// Why:
///   Git reads a relative pathspec from the top of the selected worktree when the directory the command runs in
/// is outside it,
///  and the invocation directory holds neither file,
/// so a reader that asked it took both for patterns:
/// `git add --update` refused the ignored file with a pathspec failure instead of naming what to do,
///  and refused the file nothing ignores,
/// which an exact path commits.
#[test]
fn a_commit_of_a_selected_worktree_names_a_file_the_invocation_directory_does_not_hold() {
    let fixture: Fixture = fixture("commit-selected-worktree-outside");
    let first: PathBuf = repository(&fixture, OsStr::new("first"));
    let second: PathBuf = repository(&fixture, OsStr::new("second"));
    std::fs::write(second.join(".gitignore"), b"*.js\n").expect("ignore rule");
    git(&fixture, second.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        second.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(second.join("ignored.js"), b"ignored\n")
        .expect("the ignored file only the selected worktree holds");
    std::fs::write(second.join("plain.txt"), b"plain\n")
        .expect("the file nothing ignores only the selected worktree holds");
    let nested: PathBuf = first.join("nested");
    std::fs::create_dir(&nested).expect("nested");
    let git_dir: String = second
        .join(".git")
        .to_str()
        .expect("a UTF-8 fixture path")
        .to_owned();
    let work_tree: String = second.to_str().expect("a UTF-8 fixture path").to_owned();
    let base: String = git_text(&fixture, second.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_commit(
        &fixture,
        nested.as_path(),
        &[
            "--git-dir",
            git_dir.as_str(),
            "--work-tree",
            work_tree.as_str(),
            "commit",
            "--message=ignored",
            "--",
            "ignored.js",
        ],
    );
    let refusal: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{refusal}");
    assert!(
        refusal.contains("explicit-path-commit/named-path-ignored"),
        "the ignored file is named as ignored, not failed as a pathspec: {refusal}"
    );
    assert!(refusal.contains("ignored.js"), "{refusal}");
    assert_eq!(
        git_text(&fixture, second.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the refused commit landed nothing"
    );
    let landed: Observed = run_commit(
        &fixture,
        nested.as_path(),
        &[
            "--git-dir",
            git_dir.as_str(),
            "--work-tree",
            work_tree.as_str(),
            "commit",
            "--message=plain",
            "--",
            "plain.txt",
        ],
    );
    let failure: String = stderr_of(&landed);
    assert_eq!(
        landed.code,
        Some(0),
        "the file nothing ignores is committed as an exact path: {failure}"
    );
    assert_eq!(
        git_text(&fixture, second.as_path(), &["show", "HEAD:plain.txt"]),
        "plain\n"
    );
    assert_nothing_left(&fixture, second.as_path());
    remove_settled(&fixture);
}

/// What:
///  One repository holding a tracked file and a tracked `build/keep.txt`,
///  with `build/keep.txt` edited,
///  the untracked `build/scratch.txt` beside it,
///  and the untracked `plain.txt` at its top.
/// Why:
///  A directory selection must leave the untracked file out and an exact path must take the file nothing staged,
///  and both are read from the worktree the command selects.
fn selected_shape(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::create_dir(repo.join("build")).expect("build");
    std::fs::write(repo.join("keep.txt"), b"keep base\n").expect("keep");
    std::fs::write(repo.join("build/keep.txt"), b"build base\n").expect("build keep");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "keep.txt", "build/keep.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("build/keep.txt"), b"build changed\n").expect("edit build keep");
    std::fs::write(repo.join("build/scratch.txt"), b"must stay untracked\n")
        .expect("untracked scratch");
    std::fs::write(repo.join("plain.txt"), b"plain untracked\n").expect("untracked plain");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// What:
///  A named file of a worktree the variables select with `GIT_DIR` and `GIT_WORK_TREE`,
///  committed from a directory outside that worktree,
///  where the invocation directory holds nothing at the name:
///  the file nothing staged is committed as the exact path it is,
///  and Git reads that name from the selected worktree's top.
/// Why:
///  "Commits should never fail":
/// native Git stages the worktree the variables name,
/// and it reads a relative pathspec from that worktree's top when the directory the command runs in is outside it
///  (`rev-parse --show-prefix` answers nothing there),
/// which `git add` of the same name from the same directory shows here.
///  The wrapper commits an exact path nothing staged as its deliberate difference;
/// native `git commit -- <untracked file>` refuses the pathspec,
///  so the staging start is what the oracle answers.
///  The worktree the variables name is not one a command line names,
/// so a reader that derived the worktree from the command line's own `--work-tree` found none,
///  asked the invocation directory,
/// found no file at the name,
///  took the element for a pattern,
/// and ended the commit on `git add --update`'s pathspec failure,
///  where the same shape named with the options commits the file.
#[test]
fn a_commit_of_a_worktree_the_variables_select_names_a_file_the_invocation_directory_does_not_hold()
{
    let fixture: Fixture = fixture("commit-variables-selected-worktree-plain-file");
    let first: PathBuf = repository(&fixture, OsStr::new("first"));
    let second: PathBuf = selected_shape(&fixture, "second");
    let oracle_holder: PathBuf = repository(&fixture, OsStr::new("oracle-holder"));
    let oracle: PathBuf = selected_shape(&fixture, "oracle");
    let nested: PathBuf = first.join("nested");
    std::fs::create_dir(&nested).expect("nested");
    // An ignore rule of the selected worktree, so one arm refuses a file and the other commits one.
    std::fs::write(second.join(".gitignore"), b"*.js\n").expect("ignore rule");
    git(&fixture, second.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        second.as_path(),
        &["commit", "--quiet", "--message=ignore"],
    );
    std::fs::write(second.join("ignored.js"), b"ignored\n")
        .expect("the ignored file of the selected worktree");
    let oracle_nested: PathBuf = oracle_holder.join("nested");
    std::fs::create_dir(&oracle_nested).expect("the oracle's own outside directory");
    // Native Git, of the same start and the same variables, reads the name in the selected worktree.
    let oracle_staged: Observed = observe(
        direct(&fixture)
            .current_dir(oracle_nested.as_path())
            .env("GIT_DIR", oracle.join(".git"))
            .env("GIT_WORK_TREE", oracle.as_path())
            .args(["add", "--", "plain.txt"]),
        b"",
    );
    assert_eq!(
        oracle_staged.code,
        Some(0),
        "native Git stages the named file of the selected worktree: {}",
        stderr_of(&oracle_staged)
    );
    assert_eq!(
        git_text(
            &fixture,
            oracle.as_path(),
            &["diff", "--cached", "--name-only"]
        ),
        "plain.txt\n",
        "the entry native Git staged is the selected worktree's top-level file"
    );
    let commits_before: String =
        git_text(&fixture, second.as_path(), &["rev-list", "--count", "HEAD"]);
    // An ignored path of the selected worktree is refused as one, not failed as a pathspec that matches nothing.
    let refused: Observed = observe(
        wrapped_commit(
            &fixture,
            nested.as_path(),
            &["commit", "--message=ignored", "--", "ignored.js"],
        )
        .env("GIT_DIR", second.join(".git"))
        .env("GIT_WORK_TREE", second.as_path()),
        b"",
    );
    let refusal: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{refusal}");
    assert!(
        refusal.contains("explicit-path-commit/named-path-ignored"),
        "the ignored file is named as ignored: {refusal}"
    );
    assert!(refusal.contains("ignored.js"), "{refusal}");
    assert_eq!(
        git_text(&fixture, second.as_path(), &["rev-list", "--count", "HEAD"]).trim_end(),
        commits_before.trim_end(),
        "the refused commit landed nothing"
    );
    let served: Observed = observe(
        wrapped_commit(
            &fixture,
            nested.as_path(),
            &["commit", "--message=plain", "--", "plain.txt"],
        )
        .env("GIT_DIR", second.join(".git"))
        .env("GIT_WORK_TREE", second.as_path()),
        b"",
    );
    let failure: String = stderr_of(&served);
    assert_eq!(
        served.code,
        Some(0),
        "the file nothing staged is committed as an exact path: {failure}"
    );
    assert_eq!(
        git_text(&fixture, second.as_path(), &["show", "HEAD:plain.txt"]),
        "plain untracked\n"
    );
    assert_eq!(
        git_text(
            &fixture,
            second.as_path(),
            &["ls-tree", "--name-only", "-r", "HEAD"]
        ),
        ".gitignore\nbuild/keep.txt\nkeep.txt\nplain.txt\n",
        "the commit holds the file it named and the base it shares"
    );
    assert_eq!(
        git_text(&fixture, second.as_path(), &["show", "HEAD:build/keep.txt"]),
        "build base\n",
        "no unselected edit is recorded"
    );
    let moved: u32 = commits_before
        .trim_end()
        .parse::<u32>()
        .expect("a commit count")
        + 1;
    assert_eq!(
        git_text(&fixture, second.as_path(), &["rev-list", "--count", "HEAD"]).trim_end(),
        moved.to_string(),
        "the branch moved once"
    );
    assert_eq!(
        porcelain(&fixture, second.as_path()),
        " M build/keep.txt\n?? build/scratch.txt\n",
        "the worktree keeps the edit and the untracked files it had"
    );
    assert!(
        second.join("ignored.js").is_file(),
        "the ignored file the refused commit named is still there"
    );
    assert_nothing_left(&fixture, second.as_path());
    remove_settled(&fixture);
}

/// What:
///  A directory of a worktree the variables select,
///  committed from a directory outside that worktree that holds a regular file of the directory's own name:
///  the untracked file below the directory stays out of the commit.
/// Why:
///   Native Git stages the tracked paths a directory selection matches and never a file nothing staged,
///  and a relative pathspec is read from the selected worktree's top when the command runs outside it.
///  A reader that asked the invocation directory found the unrelated file,
/// took the directory for an exact path,
///  and staged it whole,
/// which recorded the untracked file nobody staged and made it tracked.
#[test]
fn a_commit_of_a_directory_the_variables_select_leaves_an_untracked_file_out() {
    let fixture: Fixture = fixture("commit-variables-selected-worktree-directory");
    let first: PathBuf = repository(&fixture, OsStr::new("first"));
    let second: PathBuf = selected_shape(&fixture, "second");
    let nested: PathBuf = first.join("nested");
    std::fs::create_dir(&nested).expect("nested");
    std::fs::write(nested.join("build"), b"an unrelated same-named file\n")
        .expect("the file that misclassifies the selection");
    let served: Observed = observe(
        wrapped_commit(
            &fixture,
            nested.as_path(),
            &["commit", "--message=build", "--", "build"],
        )
        .env("GIT_DIR", second.join(".git"))
        .env("GIT_WORK_TREE", second.as_path()),
        b"",
    );
    let failure: String = stderr_of(&served);
    assert_eq!(
        served.code,
        Some(0),
        "the directory selection lands: {failure}"
    );
    assert_eq!(
        git_text(
            &fixture,
            second.as_path(),
            &["ls-tree", "--name-only", "-r", "HEAD"]
        ),
        "build/keep.txt\nkeep.txt\n",
        "the commit holds the tracked file it changed and no untracked file"
    );
    assert_eq!(
        git_text(&fixture, second.as_path(), &["show", "HEAD:build/keep.txt"]),
        "build changed\n"
    );
    assert_eq!(
        porcelain(&fixture, second.as_path()),
        "?? build/scratch.txt\n?? plain.txt\n",
        "the untracked files stay untracked"
    );
    assert_nothing_left(&fixture, second.as_path());
    remove_settled(&fixture);
}

/// A repository where a force-added ignored file is held as intent-to-add and another tracked file is edited:
/// the shape a partial commit must record with both changes.
fn ignored_intent_repository(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join(".gitignore"), b"ignored.txt\n").expect("ignore rule");
    std::fs::write(repo.join("a.txt"), b"a one\n").expect("a");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "a.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("ignored.txt"), b"content\n").expect("the ignored file");
    git(
        fixture,
        repo.as_path(),
        &["add", "--force", "--intent-to-add", "--", "ignored.txt"],
    );
    std::fs::write(repo.join("a.txt"), b"a two\n").expect("edit a");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// A force-added ignored file the real index holds as intent-to-add is an addition the selection names,
/// so an explicit-path commit records it with the worktree content,
/// as native Git commits it.
#[test]
fn an_explicit_path_commit_records_an_ignored_file_held_as_intent_to_add() {
    let fixture: Fixture = fixture("commit-ignored-intent");
    let wrapper: PathBuf = ignored_intent_repository(&fixture, "wrapped");
    let real: PathBuf = ignored_intent_repository(&fixture, "plain");
    let observed: Observed = run_commit(
        &fixture,
        wrapper.as_path(),
        &["commit", "--message=all", "--", "."],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    git(
        &fixture,
        real.as_path(),
        &["commit", "--quiet", "--message=all", "--", "."],
    );
    assert_eq!(
        git_text(&fixture, wrapper.as_path(), &["ls-tree", "-r", "HEAD"]),
        git_text(&fixture, real.as_path(), &["ls-tree", "-r", "HEAD"]),
        "the commit must hold native Git's tree for the same fixture"
    );
    assert_eq!(
        git_text(&fixture, wrapper.as_path(), &["show", "HEAD:ignored.txt"]),
        "content\n"
    );
    assert_nothing_left(&fixture, wrapper.as_path());
    remove_settled(&fixture);
}

/// A repository where a tracked empty file is held as intent-to-add at the root and a file below `dir` is edited.
fn intent_empty_with_subdirectory(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        b"{ \"policies\": { \"require-root\": \"off\" } }\n",
    )
    .expect("settings");
    std::fs::create_dir(repo.join("dir")).expect("dir");
    std::fs::write(repo.join("empty"), b"").expect("the tracked empty file");
    std::fs::write(repo.join("dir").join("a.txt"), b"a one\n").expect("a");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "empty", "dir/a.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "empty"],
    );
    git(
        fixture,
        repo.as_path(),
        &["add", "--intent-to-add", "--", "empty"],
    );
    std::fs::write(repo.join("dir").join("a.txt"), b"a two\n").expect("edit a");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// A commit run from a subdirectory keeps a tracked empty file the real index holds as intent-to-add with the entry's
/// mode and object name equal to the base's,
/// where native Git leaves that path out of its tree.
/// Why the wrapper keeps it:
/// the file's removal is not the person's work,
/// and the scratch `git commit` builds its tree from the base for every path the command does not name (`SPEC.md`,
/// "Explicit-path commit").
/// The repository turns `require-root` off,
/// because the shipped default refuses every command run below the root.
#[test]
fn an_intent_to_add_entry_equal_to_the_base_stays_in_the_commit_where_native_git_drops_it() {
    let fixture: Fixture = fixture("commit-intent-subdirectory");
    let wrapper: PathBuf = intent_empty_with_subdirectory(&fixture, "wrapped");
    let real: PathBuf = intent_empty_with_subdirectory(&fixture, "plain");
    let observed: Observed = run_commit(
        &fixture,
        wrapper.join("dir").as_path(),
        &["commit", "--message=sub", "--", "a.txt"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    git(
        &fixture,
        real.join("dir").as_path(),
        &["commit", "--quiet", "--message=sub", "--", "a.txt"],
    );
    assert_eq!(
        git_text(
            &fixture,
            wrapper.as_path(),
            &["ls-tree", "-r", "HEAD", "empty"]
        ),
        "100644 blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\tempty\n",
        "the tracked file stays in the commit"
    );
    assert_eq!(
        git_text(
            &fixture,
            real.as_path(),
            &["ls-tree", "-r", "HEAD", "empty"]
        ),
        "",
        "and native Git leaves it out of the same case, which is the difference this control records"
    );
    assert_eq!(
        git_text(&fixture, wrapper.as_path(), &["show", "HEAD:dir/a.txt"]),
        "a two\n"
    );
    assert_nothing_left(&fixture, wrapper.as_path());
    remove_settled(&fixture);
}

/// A tracked empty file the real index holds as intent-to-add,
/// with the entry's mode and object name equal to the base's.
fn intent_empty_repository(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("a.txt"), b"a one\n").expect("a");
    std::fs::write(repo.join("empty"), b"").expect("the tracked empty file");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "empty"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["rm", "--quiet", "--cached", "--", "empty"],
    );
    git(
        fixture,
        repo.as_path(),
        &["add", "--intent-to-add", "--", "empty"],
    );
    std::fs::write(repo.join("a.txt"), b"a two\n").expect("edit a");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// A commit whose tree native Git builds from the private index keeps that tracked file too.
/// Why this matters:
///  a detached `HEAD` makes the service defer to native `git commit`
///  (`config_needs_native` and `forced` in `service_prepare.rs`),
///  which writes its tree from the private index,
///  where an intent-to-add mark equal to the base's entry leaves that path out:
///  a deletion the person did not make.
#[test]
fn an_intent_to_add_entry_equal_to_the_base_stays_in_a_commit_native_git_builds() {
    let fixture: Fixture = fixture("commit-intent-detached");
    let repo: PathBuf = intent_empty_repository(&fixture, "wrapped");
    git(&fixture, repo.as_path(), &["switch", "--detach", "--quiet"]);
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=detached", "--", "a.txt"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["ls-tree", "-r", "HEAD", "empty"]
        ),
        "100644 blob e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\tempty\n",
        "the tracked file stays in the commit Git built from the private index"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "a two\n",
        "the named path carries the edit"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An ignored path nothing stages is an input refusal,
/// not an engine failure:
/// exit `1`,
/// a finding that names the path and both ways forward,
/// nothing landed and nothing staged,
/// and the same command lands once the file is force-added (issue 6278).
#[test]
fn an_explicit_path_commit_of_an_unstaged_ignored_path_names_the_way_forward() {
    let fixture: Fixture = fixture("commit-unstaged-ignored");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join(".gitignore"), b"*.js\n").expect("ignore rule");
    git(&fixture, repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignore", "--", ".gitignore"],
    );
    std::fs::write(repo.join("c.js"), b"c\n").expect("c");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let staged_before: String = git_text(
        &fixture,
        repo.as_path(),
        &["diff", "--cached", "--name-status"],
    );
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=c", "--", "a.txt", "c.js"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/named-path-ignored"),
        "{text}"
    );
    assert!(text.contains("[\\\"c.js\\\"]"), "{text}");
    assert!(
        text.contains("this commit was not made and nothing was staged by it"),
        "{text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert!(!text.contains("transaction-failed"), "{text}");
    assert!(
        !text.contains("git log --oneline -3"),
        "the transaction-failure hint: {text}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "the named tracked path did not land without the ignored one"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-status"]
        ),
        staged_before,
        "the refusal staged nothing"
    );
    assert_nothing_left(&fixture, repo.as_path());
    git(&fixture, repo.as_path(), &["add", "--force", "--", "c.js"]);
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=c", "--", "a.txt", "c.js"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["show", "--name-only", "--format=", "HEAD"]
        ),
        "a.txt\nc.js\n"
    );
    remove_settled(&fixture);
}

/// The bytes of a repository's real index,
///  so a refusal can prove the index it never wrote is what it was.
fn index_bytes(repo: &Path) -> Vec<u8> {
    return std::fs::read(repo.join(".git").join("index")).expect("the real index");
}

/// An option written after `--` is a pathspec to Git,
/// so the commit is refused as the caller's input error:
/// exit `1`,
/// a finding naming the token,
/// and the remedy that options belong before the separator (issue 6283).
#[test]
fn an_option_written_after_the_separator_is_refused_as_a_pathspec_that_matches_nothing() {
    let fixture: Fixture = fixture("commit-option-after-separator");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let status_before: String = porcelain(&fixture, repo.as_path());
    let staged_before: String = git_text(
        &fixture,
        repo.as_path(),
        &["diff", "--cached", "--name-status"],
    );
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--", "a.txt", "--message=second"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec '--message=second' did not match any files"),
        "the token the caller wrote, named as native Git names it: {text}"
    );
    assert!(
        text.contains("git commit --message <text> -- <paths>"),
        "the remedy for an option written after the separator: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert!(
        !text.contains("git add --update"),
        "the report names no step of the wrapper: {text}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        status_before,
        "nothing was staged: {text}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["diff", "--cached", "--name-status"]
        ),
        staged_before,
        "the staged state the caller had is the one left: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// Every one of the twenty stopped records of 2026-11-10 wrote the message after the paths,
/// with the path still in the selection and a word of the message as an element of its own
/// (`doc/planning/cli-git-commits-that-stopped-after-their-add-steps.md`),
/// so this is that shape:
/// exit `1`,
/// a finding naming the token Git refused,
/// the remedy that options belong before `--`,
/// and neither the path nor the message staged (issue 6283).
#[test]
fn a_message_written_after_the_paths_is_refused_as_the_pathspec_it_became() {
    let fixture: Fixture = fixture("commit-message-after-paths");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let status_before: String = porcelain(&fixture, repo.as_path());
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--", "a.txt", "-m", "one two"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec '-m' did not match any files"),
        "the token Git refused: {text}"
    );
    assert!(
        text.contains("git commit --message <text> -- <paths>"),
        "the remedy: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert!(
        !text.contains("git add --update"),
        "the report names no step of the wrapper: {text}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        status_before,
        "nothing was staged: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A plain misspelled path is the same refusal,
/// with no advice about the separator,
/// because nothing in it starts with a hyphen.
#[test]
fn a_misspelled_path_is_refused_as_a_pathspec_that_matches_nothing() {
    let fixture: Fixture = fixture("commit-misspelled-path");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=misspelled", "--", "nope.txt"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec 'nope.txt' did not match any files"),
        "{text}"
    );
    assert!(
        !text.contains("options belong before"),
        "nothing here starts with a hyphen: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A magic pathspec Git answers for itself stays Git's answer:
/// the wrapper predicts no match of its own,
/// so a glob selector nothing matches is the same refusal,
/// naming the selector exactly as the caller wrote it.
#[test]
fn a_magic_pathspec_that_matches_nothing_is_refused_as_the_same_input_error() {
    let fixture: Fixture = fixture("commit-magic-matches-nothing");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=magic", "--", ":(glob)nothing/*"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec ':(glob)nothing/*' did not match any files"),
        "{text}"
    );
    assert!(
        !text.contains("options belong before"),
        "the selector does not start with a hyphen: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// One good path and one that matches nothing lands nothing at all:
/// the good path is staged into the private index before the bad one is refused,
/// so this is the control that the refusal leaves the real index alone.
#[test]
fn one_path_that_matches_nothing_withholds_the_whole_commit() {
    let fixture: Fixture = fixture("commit-mixed-paths");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let status_before: String = porcelain(&fixture, repo.as_path());
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=mix", "--", "a.txt", "nope.txt"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(
        text.contains("pathspec 'nope.txt' did not match any files"),
        "{text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        status_before,
        "nothing was staged: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The most bytes a pathspec file may hold and still be read as elements;
/// a file above it is passed to Git as the file the caller named
/// (`ITEMS_BYTES_LIMIT` in `commit_selection_staging.rs`).
const LARGEST_READ_PATHSPEC_FILE_BYTES: usize = 64 * 1024;

/// A list file whose one matching path is repeated past that bound,
/// and whose last path matches nothing.
fn list_past_the_reader_bound(missing: &str) -> String {
    let entry: &str = "a.txt\n";
    let repetitions: usize = LARGEST_READ_PATHSPEC_FILE_BYTES / entry.len();
    return format!("{}{missing}\n", entry.repeat(repetitions));
}

/// A pathspec file with more bytes than one command line may carry is Git's to read,
/// and a token in it that matches nothing is the same refusal the command line gets:
/// exit `1`,
/// the finding,
/// and the token Git named,
/// instead of an engine failure that names a step of the wrapper (issue 6283).
#[test]
fn a_pathspec_file_too_large_for_one_command_line_is_refused_as_a_pathspec_that_matches_nothing() {
    let fixture: Fixture = fixture("commit-large-pathspec-file");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let listed: String = list_past_the_reader_bound("nope.txt");
    assert!(
        listed.len() > LARGEST_READ_PATHSPEC_FILE_BYTES,
        "the list file is past the bound the wrapper reads elements within"
    );
    let list: PathBuf = fixture.root.join("pathspecs.txt");
    std::fs::write(list.as_path(), listed.as_bytes()).expect("the list file");
    let option: String = format!("--pathspec-from-file={}", list.display());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=listed", option.as_str()],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec 'nope.txt' did not match any files"),
        "the token Git refused: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert!(!text.contains("transaction-failed"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// Git words that refusal in the language of the locale it inherits,
/// and the wrapper reads those words,
/// so the staging start that is read happens under the C locale:
/// a German locale still ends as the finding rather than an engine failure.
#[test]
fn a_pathspec_refusal_is_understood_whatever_the_persons_locale() {
    let fixture: Fixture = fixture("commit-pathspec-german-locale");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let mut command: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=miss", "--", "nope.txt"],
    );
    // The three variables a person's shell carries, so Git translates its words unless the wrapper's own start says not to.
    command
        .env("LANG", "de_DE.utf8")
        .env("LC_ALL", "de_DE.utf8")
        .env("LANGUAGE", "de_DE");
    let refused: Observed = observe(&mut command, b"");
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec 'nope.txt' did not match any files"),
        "the token Git refused: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert!(
        !text.contains("Pfadspezifikation"),
        "the wrapper's start reads English words only: {text}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A pathspec that itself holds the wording Git closes a refusal with is one pathspec,
/// so Git's refusal of it is the caller's input error naming that whole token:
/// exit `1`,
/// the finding,
/// and no engine failure (issue 6283).
#[test]
fn a_pathspec_that_holds_the_refusal_wording_is_refused_as_the_one_pathspec_it_is() {
    let fixture: Fixture = fixture("commit-pathspec-holds-the-wording");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let head_before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let token: &str = "x' did not match any files";
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=miss", "--", token],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec 'x' did not match any files' did not match any files"),
        "the token Git refused, read whole: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    assert!(!text.contains("transaction-failed"), "{text}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head_before,
        "nothing landed: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// Another failure of the same staging start is not a pathspec that matches nothing,
/// so it keeps the engine-failure report and exit `2` it had before issue 6283:
/// here Git could not read the content its pathspec matched.
#[test]
fn a_staging_failure_that_is_not_a_pathspec_matching_nothing_stays_an_engine_failure() {
    use std::os::unix::fs::PermissionsExt;
    let fixture: Fixture = fixture("commit-unreadable-match");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    let directory: PathBuf = repo.join("dir");
    std::fs::create_dir(directory.as_path()).expect("dir");
    let unreadable: PathBuf = directory.join("x.txt");
    std::fs::write(unreadable.as_path(), b"x\n").expect("x");
    git(&fixture, repo.as_path(), &["add", "--", "dir/x.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=dir", "--", "dir/x.txt"],
    );
    std::fs::write(unreadable.as_path(), b"x\ny\n").expect("edit x");
    let permitted = |mode: u32| {
        let mut permissions = std::fs::metadata(unreadable.as_path())
            .expect("the file")
            .permissions();
        permissions.set_mode(mode);
        std::fs::set_permissions(unreadable.as_path(), permissions).expect("the file's mode");
    };
    permitted(0o000);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=perm", "--", "dir"],
    );
    let text: String = stderr_of(&refused);
    // The mode is readable again before the fixture is removed, so no cleanup depends on it.
    permitted(0o644);
    assert_eq!(refused.code, Some(2), "{text}");
    assert!(text.contains("\"type\":\"engine-failure\""), "{text}");
    assert!(text.contains("\"code\":\"transaction-failed\""), "{text}");
    assert!(
        text.contains("Permission denied"),
        "Git's own words for the failure: {text}"
    );
    assert!(!text.contains("pathspec-matches-nothing"), "{text}");
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A repository nothing was staged in has no index file;
/// an explicit-path commit there reads it as empty instead of failing on the missing file.
#[test]
fn an_explicit_path_commit_works_before_any_index_exists() {
    let fixture: Fixture = fixture("commit-no-index");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    // Git writes an index file whenever it commits; a repository nothing was staged in has none, so remove it.
    std::fs::remove_file(repo.join(".git/index"))
        .expect("the index Git wrote for the initial commit");
    assert!(
        !repo.join(".git/index").exists(),
        "the premise: no index file yet"
    );
    std::fs::write(repo.join("first.txt"), b"one\n").expect("first file");
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=first", "--", "first.txt"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert_eq!(
        git_text(
            &fixture,
            &repo,
            &["show", "--name-only", "--format=", "HEAD"]
        ),
        "first.txt\n"
    );
    assert_eq!(porcelain(&fixture, repo.as_path()), "");
    remove_settled(&fixture);
}

/// An explicit-path commit leaves every other staged entry (a rename,
/// a new file) exactly as it was and says nothing about staged entries moving.
#[test]
fn an_explicit_path_commit_keeps_other_staged_entries_without_a_warning() {
    let fixture: Fixture = fixture("commit-keeps-staged");
    let repo: PathBuf = edited_repository(&fixture, "repo");
    std::fs::write(repo.join("b.txt"), b"base\n").expect("b");
    git(&fixture, repo.as_path(), &["add", "--", "b.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=b", "--", "b.txt"],
    );
    git(&fixture, repo.as_path(), &["mv", "b.txt", "moved.txt"]);
    std::fs::write(repo.join("c.txt"), b"new\n").expect("c");
    git(&fixture, repo.as_path(), &["add", "--", "c.txt"]);
    let staged_before: String = git_text(&fixture, &repo, &["diff", "--cached", "--name-status"]);
    let observed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=edit a", "--", "a.txt"],
    );
    assert_eq!(observed.code, Some(0), "{}", stderr_of(&observed));
    assert!(
        !stderr_of(&observed).contains("outside the paths it committed"),
        "{}",
        stderr_of(&observed)
    );
    assert_eq!(
        git_text(&fixture, &repo, &["diff", "--cached", "--name-status"]),
        staged_before
    );
    remove_settled(&fixture);
}

/// The paths the head commit holds,
/// one per line,
/// as native Git lists them.
fn head_paths(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["show", "--name-only", "--format=", "HEAD"]);
}

/// Two repositories holding the same shapes:
/// a tracked file edited,
/// a tracked file below a directory edited,
/// one addition staged,
/// and a file nothing staged beside each of them.
fn twins_with_unstaged_neighbours(
    fixture: &Fixture,
    name: &str,
) -> (PathBuf, PathBuf) {
    let wrapped: PathBuf = repository(fixture, OsStr::new(format!("{name}-wrapped").as_str()));
    let native: PathBuf = repository(fixture, OsStr::new(format!("{name}-native").as_str()));
    for repo in [wrapped.clone(), native.clone()] {
        std::fs::write(repo.join("a.txt"), b"alpha\n").expect("a");
        std::fs::create_dir(repo.join("dir")).expect("dir");
        std::fs::write(repo.join("dir/c.txt"), b"c1\n").expect("c");
        git(
            fixture,
            repo.as_path(),
            &["add", "--", "a.txt", "dir/c.txt"],
        );
        git(
            fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        std::fs::write(repo.join("a.txt"), b"alpha edited\n").expect("edit a");
        std::fs::write(repo.join("dir/c.txt"), b"c2\n").expect("edit c");
        std::fs::write(repo.join("dir/staged.txt"), b"staged\n").expect("staged");
        git(fixture, repo.as_path(), &["add", "--", "dir/staged.txt"]);
        std::fs::write(repo.join("scratch.txt"), b"scratch\n").expect("scratch");
        std::fs::write(repo.join("dir/never-added.txt"), b"never\n").expect("never");
        keep_maintenance_in_the_foreground(fixture, repo.as_path());
    }
    return (wrapped, native);
}

/// What:
///  A directory,
/// the whole worktree,
/// and a wildcard pathspec commit what native Git commits:
/// tracked paths and staged additions,
/// and no file nothing staged.
/// Why:
///   The private index was staged with `git add --all`,
/// which swept in every untracked file the pathspec matched,
/// so a commit of `.` published a scratch file nobody staged
/// (owner:
/// "never discard user data").
///  The same argv runs in a twin repository through native Git,
/// and the two commits,
/// statuses
///  and exit codes are compared.
#[test]
fn a_pathspec_that_is_a_directory_or_a_pattern_commits_no_file_nothing_staged() {
    let fixture: Fixture = fixture("commit-pathspec-untracked");
    for (number, pathspec) in [".", "dir", "*"].iter().enumerate() {
        let name: String = format!("pathspec-untracked-{number}");
        let (wrapped, native): (PathBuf, PathBuf) =
            twins_with_unstaged_neighbours(&fixture, name.as_str());
        let arguments: [&str; 5] = ["commit", "--quiet", "--message=x", "--", pathspec];
        let wrapped_ran: Observed = run_commit(&fixture, wrapped.as_path(), &arguments);
        let native_ran: Observed = run_direct(&fixture, native.as_path(), &arguments);
        assert_eq!(
            wrapped_ran.code,
            native_ran.code,
            "pathspec {pathspec}: {}",
            stderr_of(&wrapped_ran)
        );
        assert_eq!(
            head_paths(&fixture, wrapped.as_path()),
            head_paths(&fixture, native.as_path()),
            "pathspec {pathspec}: the commit holds what native Git commits"
        );
        assert_eq!(
            porcelain(&fixture, wrapped.as_path()),
            porcelain(&fixture, native.as_path()),
            "pathspec {pathspec}: the worktree is left as native Git leaves it"
        );
        assert!(
            porcelain(&fixture, wrapped.as_path()).contains("?? scratch.txt"),
            "pathspec {pathspec}: {}",
            porcelain(&fixture, wrapped.as_path())
        );
    }
    remove_settled(&fixture);
}

/// What:
///  A pathspec mode given as a global option selects the paths native Git selects:
/// `--noglob-pathspecs` makes `*.txt` literal (nothing matches,
/// exit 1),
/// makes `st*r.txt` literal (the file of that name only),
/// and `--icase-pathspecs` matches a staged `A.TXT` through `a.txt`.
/// Why:
///   The private staging,
/// the staged-addition listing and the carried check runs dropped the caller's global options
///  (`GitRequest::without_prefix`),
/// so a mode written as an option did not reach the pathspecs the caller wrote,
/// where the same mode as a variable did.
///  Every case runs in a twin repository through native Git and compares exit codes,
///  commits and statuses.
#[test]
fn a_pathspec_mode_given_as_a_global_option_selects_what_native_git_selects() {
    let fixture: Fixture = fixture("commit-pathspec-mode");
    // `*.txt` under noglob matches no file, so native Git refuses the commit and changes nothing.
    {
        let (wrapped, native): (PathBuf, PathBuf) =
            twins_with_unstaged_neighbours(&fixture, "mode-noglob-none");
        let arguments: [&str; 6] = [
            "--noglob-pathspecs",
            "commit",
            "--quiet",
            "--message=x",
            "--",
            "*.txt",
        ];
        let wrapped_ran: Observed = run_commit(&fixture, wrapped.as_path(), &arguments);
        let native_ran: Observed = run_direct(&fixture, native.as_path(), &arguments);
        // The refusal is the caller's input, exit status 1 like native Git's own refusal of the same pathspec, and the
        // finding names the token it wrote (`README.md` "Output and exit status", issue 6283).
        assert_eq!(
            wrapped_ran.code,
            Some(1),
            "noglob-none: {}",
            stderr_of(&wrapped_ran)
        );
        assert_eq!(
            native_ran.code,
            Some(1),
            "the control: native Git refuses a literal pathspec that matches nothing"
        );
        assert!(
            stderr_of(&wrapped_ran).contains("pathspec '*.txt' did not match any files"),
            "noglob-none: {}",
            stderr_of(&wrapped_ran)
        );
        assert_eq!(
            head_paths(&fixture, wrapped.as_path()),
            head_paths(&fixture, native.as_path()),
            "noglob-none: nothing lands"
        );
        assert_eq!(
            porcelain(&fixture, wrapped.as_path()),
            porcelain(&fixture, native.as_path()),
            "noglob-none"
        );
    }
    // `st*r.txt` under noglob names the file of that name, not every sibling its glob would match.
    {
        let (wrapped, native): (PathBuf, PathBuf) = (
            repository(&fixture, OsStr::new("mode-star-wrapped")),
            repository(&fixture, OsStr::new("mode-star-native")),
        );
        for repo in [wrapped.clone(), native.clone()] {
            std::fs::write(repo.join("st*r.txt"), b"star\n").expect("the literal name");
            std::fs::write(repo.join("stxr.txt"), b"sibling\n").expect("the sibling");
            git(
                &fixture,
                repo.as_path(),
                &["--noglob-pathspecs", "add", "--", "st*r.txt"],
            );
            keep_maintenance_in_the_foreground(&fixture, repo.as_path());
        }
        let arguments: [&str; 6] = [
            "--noglob-pathspecs",
            "commit",
            "--quiet",
            "--message=x",
            "--",
            "st*r.txt",
        ];
        let wrapped_ran: Observed = run_commit(&fixture, wrapped.as_path(), &arguments);
        let native_ran: Observed = run_direct(&fixture, native.as_path(), &arguments);
        assert_eq!(
            wrapped_ran.code,
            native_ran.code,
            "noglob-star: {}",
            stderr_of(&wrapped_ran)
        );
        assert_eq!(
            head_paths(&fixture, wrapped.as_path()),
            head_paths(&fixture, native.as_path()),
            "noglob-star: the commit holds what native Git commits"
        );
        assert!(
            porcelain(&fixture, wrapped.as_path()).contains("?? stxr.txt"),
            "noglob-star: {}",
            porcelain(&fixture, wrapped.as_path())
        );
    }
    // `a.txt` under icase names the staged `A.TXT`.
    {
        let (wrapped, native): (PathBuf, PathBuf) = (
            repository(&fixture, OsStr::new("mode-icase-wrapped")),
            repository(&fixture, OsStr::new("mode-icase-native")),
        );
        for repo in [wrapped.clone(), native.clone()] {
            std::fs::write(repo.join("A.TXT"), b"upper\n").expect("the upper-case name");
            git(&fixture, repo.as_path(), &["add", "--", "A.TXT"]);
            keep_maintenance_in_the_foreground(&fixture, repo.as_path());
        }
        let arguments: [&str; 6] = [
            "--icase-pathspecs",
            "commit",
            "--quiet",
            "--message=x",
            "--",
            "a.txt",
        ];
        let wrapped_ran: Observed = run_commit(&fixture, wrapped.as_path(), &arguments);
        let native_ran: Observed = run_direct(&fixture, native.as_path(), &arguments);
        assert_eq!(
            wrapped_ran.code,
            native_ran.code,
            "icase: {}",
            stderr_of(&wrapped_ran)
        );
        assert_eq!(
            native_ran.code,
            Some(0),
            "the control: native Git commits the staged file the icase pathspec names"
        );
        assert_eq!(
            head_paths(&fixture, wrapped.as_path()),
            head_paths(&fixture, native.as_path()),
            "icase: the commit holds what native Git commits"
        );
        assert_eq!(
            porcelain(&fixture, wrapped.as_path()),
            porcelain(&fixture, native.as_path()),
            "icase"
        );
    }
    remove_settled(&fixture);
}

/// The reflog subjects of the head's last `count` entries,
/// newest first.
fn reflog_subjects(
    fixture: &Fixture,
    repo: &Path,
    count: &str,
) -> String {
    return git_text(
        fixture,
        repo,
        &[
            "reflog",
            "show",
            "--format=%gs",
            format!("--max-count={count}").as_str(),
            "HEAD",
        ],
    );
}

/// What:
///  A commit landed by the service writes the reflog message native Git writes for the same commit:
/// `commit: <subject>` for an ordinary commit,
/// `commit (amend): <subject>` for an amend,
/// and `commit (initial): <subject>` for the first commit of a branch.
/// Why:
///   The landing moved the branch with `update-ref --stdin` and no message,
/// so every row of `git reflog`,
///  the recovery tool a lost commit is found with,
/// read blank.
///  The same sequence runs in a twin repository through native Git and the subjects are compared.
#[test]
fn a_landed_commit_writes_the_reflog_message_native_git_writes() {
    let fixture: Fixture = fixture("commit-reflog");
    let wrapped: PathBuf = repository(&fixture, OsStr::new("reflog-wrapped"));
    let native: PathBuf = repository(&fixture, OsStr::new("reflog-native"));
    for repo in [wrapped.clone(), native.clone()] {
        std::fs::write(repo.join("a.txt"), b"one\n").expect("a");
        git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    }
    let plain: [&str; 5] = ["commit", "--quiet", "--message=plain", "--", "a.txt"];
    assert_eq!(
        run_commit(&fixture, wrapped.as_path(), &plain).code,
        Some(0)
    );
    assert_eq!(run_direct(&fixture, native.as_path(), &plain).code, Some(0));
    std::fs::write(wrapped.join("a.txt"), b"one\ntwo\n").expect("edit wrapped");
    std::fs::write(native.join("a.txt"), b"one\ntwo\n").expect("edit native");
    let amend: [&str; 5] = ["commit", "--quiet", "--amend", "--message=amended", "a.txt"];
    let amended: Observed = run_commit(&fixture, wrapped.as_path(), &amend);
    assert_eq!(amended.code, Some(0), "{}", stderr_of(&amended));
    assert_eq!(run_direct(&fixture, native.as_path(), &amend).code, Some(0));
    assert_eq!(
        reflog_subjects(&fixture, wrapped.as_path(), "1"),
        reflog_subjects(&fixture, native.as_path(), "1"),
        "the amend's row"
    );
    assert_eq!(
        reflog_subjects(&fixture, wrapped.as_path(), "1").as_str(),
        "commit (amend): amended\n",
        "the amend's wording"
    );
    // The first commit of a branch is `commit (initial)`.
    let unborn_wrapped: PathBuf = fixture.root.join("unborn-wrapped");
    let unborn_native: PathBuf = fixture.root.join("unborn-native");
    for repo in [unborn_wrapped.clone(), unborn_native.clone()] {
        std::fs::create_dir(repo.as_path()).expect("unborn repository");
        git(
            &fixture,
            repo.as_path(),
            &["init", "--quiet", "--initial-branch=main"],
        );
        std::fs::write(repo.join("first.txt"), b"first\n").expect("first");
        // The file is staged, so the commit names a path both sides know: an untracked exact path is the wrapper's own
        // deliberate difference in the other direction.
        git(&fixture, repo.as_path(), &["add", "--", "first.txt"]);
        keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    }
    let initial: [&str; 5] = ["commit", "--quiet", "--message=first", "--", "first.txt"];
    let landed: Observed = run_commit(&fixture, unborn_wrapped.as_path(), &initial);
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_eq!(
        run_direct(&fixture, unborn_native.as_path(), &initial).code,
        Some(0)
    );
    assert_eq!(
        reflog_subjects(&fixture, unborn_wrapped.as_path(), "1"),
        reflog_subjects(&fixture, unborn_native.as_path(), "1"),
        "the initial row"
    );
    assert_eq!(
        reflog_subjects(&fixture, unborn_wrapped.as_path(), "1").as_str(),
        "commit (initial): first\n",
        "the initial commit's wording"
    );
    remove_settled(&fixture);
}

/// What:
///  A commit that concludes a stopped merge writes the reflog row native Git writes for it,
/// `commit (merge): <first line>`.
/// Why:
///   The merge's state is another kind the landing has to tell apart,
/// and its row is the one a person reads to find the merge commit after a `reset`.
///  The same sequence runs in a twin repository through native Git and the subjects are compared.
#[test]
fn a_merge_conclusion_writes_the_reflog_message_native_git_writes() {
    let fixture: Fixture = fixture("commit-reflog-merge");
    let wrapped: PathBuf = repository(&fixture, OsStr::new("reflog-merge-wrapped"));
    let native: PathBuf = repository(&fixture, OsStr::new("reflog-merge-native"));
    for repo in [wrapped.clone(), native.clone()] {
        std::fs::write(repo.join("f.txt"), b"a\nb\n").expect("f");
        git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base", "--", "f.txt"],
        );
        git(&fixture, repo.as_path(), &["branch", "side"]);
        std::fs::write(repo.join("f.txt"), b"a\nMAIN\n").expect("main edit");
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--all", "--message=main"],
        );
        git(&fixture, repo.as_path(), &["checkout", "--quiet", "side"]);
        std::fs::write(repo.join("f.txt"), b"a\nSIDE\n").expect("side edit");
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--all", "--message=side"],
        );
        git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
        let merged: Observed = run_direct(&fixture, repo.as_path(), &["merge", "--quiet", "side"]);
        assert_eq!(
            merged.code,
            Some(1),
            "the control: the merge stops on the conflict"
        );
        std::fs::write(repo.join("f.txt"), b"a\nRESOLVED\n").expect("resolution");
        git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
        keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    }
    let concluded: Observed = run_commit(
        &fixture,
        wrapped.as_path(),
        &["commit", "--no-only", "--message=merged"],
    );
    assert_eq!(concluded.code, Some(0), "{}", stderr_of(&concluded));
    assert_eq!(
        run_direct(
            &fixture,
            native.as_path(),
            &["commit", "--quiet", "--message=merged"]
        )
        .code,
        Some(0)
    );
    assert_eq!(
        reflog_subjects(&fixture, wrapped.as_path(), "1"),
        reflog_subjects(&fixture, native.as_path(), "1"),
        "the merge row"
    );
    assert_eq!(
        reflog_subjects(&fixture, wrapped.as_path(), "1").as_str(),
        "commit (merge): merged\n",
        "the merge's wording"
    );
    remove_settled(&fixture);
}

/// The `core.editor` a control gives a repository:
/// a shell command that writes a fixed message into the file Git names after it.
pub(super) const EDITOR_WRITES_A_MESSAGE: &str = "printf 'editor subject\\n\\nbody line\\n' >";

/// What:
///  A repository a commit control runs the same sequence in,
///  in the ref store the arm names:
/// two commits,
///  an editor,
///  and a replace ref where the arm asks for one.
/// Why:
///  The ref store is the arm's whole difference:
/// a reftable store and a files store holding a replace ref
///  are the two stores the landing's in-process object reader declines.
fn prepare_reflog_arm(
    fixture: &Fixture,
    repo: &Path,
    format: &[&str],
    replace: bool,
) {
    std::fs::create_dir(repo).expect("repository directory");
    let mut init: Vec<&str> = vec!["init", "--quiet", "--initial-branch=main"];
    init.extend_from_slice(format);
    git(fixture, repo, init.as_slice());
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a");
    git(fixture, repo, &["add", "--", "a.txt"]);
    git(
        fixture,
        repo,
        &["commit", "--quiet", "--message=first", "--", "a.txt"],
    );
    std::fs::write(repo.join("a.txt"), b"two\n").expect("a");
    git(fixture, repo, &["add", "--", "a.txt"]);
    git(
        fixture,
        repo,
        &["commit", "--quiet", "--message=second", "--", "a.txt"],
    );
    if replace {
        let older: String = git_text(fixture, repo, &["rev-parse", "HEAD~1"])
            .trim()
            .to_string();
        let head: String = git_text(fixture, repo, &["rev-parse", "HEAD"])
            .trim()
            .to_string();
        git(fixture, repo, &["replace", older.as_str(), head.as_str()]);
    }
    git(
        fixture,
        repo,
        &["config", "core.editor", EDITOR_WRITES_A_MESSAGE],
    );
    keep_maintenance_in_the_foreground(fixture, repo);
}

/// What:
///  The reflog row of a commit Git itself builds is native Git's row,
///  in a reftable repository and in a files repository that holds a replace ref.
/// Why:
///  Both stores make the landing's in-process object reader decline the database,
///  and the row's subject and kind are read from the commit object:
///  a commit Git built carries its message only in that object,
///  and its parents say whether it concludes a merge.
/// Taking the decline as an answer wrote `commit:` with no subject for every one of them,
///  and lost the `(merge)` kind,
/// so a person reading `git reflog` saw blank rows where native Git names the commit.
/// Each arm runs one sequence twice,
/// once through the wrapper and once through native Git.
#[test]
fn a_commit_git_builds_writes_gits_reflog_row_where_the_reader_declines() {
    let fixture: Fixture = fixture("commit-reflog-declined");
    let arms: [(&str, &[&str], bool); 2] = [
        ("reftable", &["--ref-format=reftable"], false),
        ("files-replace-ref", &[], true),
    ];
    for (arm, format, replace) in arms {
        let wrapped: PathBuf = fixture.root.join(format!("{arm}-wrapped"));
        let native: PathBuf = fixture.root.join(format!("{arm}-native"));
        prepare_reflog_arm(&fixture, wrapped.as_path(), format, replace);
        prepare_reflog_arm(&fixture, native.as_path(), format, replace);
        // An ordinary commit whose message comes from the editor.
        for repo in [&wrapped, &native] {
            std::fs::write(repo.join("a.txt"), b"three\n").expect("a");
            git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        }
        let served: Observed = run_commit(&fixture, wrapped.as_path(), &["commit", "--", "a.txt"]);
        assert_eq!(served.code, Some(0), "{arm}: {}", stderr_of(&served));
        assert_eq!(
            run_direct(
                &fixture,
                native.as_path(),
                &["commit", "--quiet", "--", "a.txt"]
            )
            .code,
            Some(0),
            "{arm}: native Git makes the same commit"
        );
        assert_eq!(
            reflog_subjects(&fixture, wrapped.as_path(), "1"),
            reflog_subjects(&fixture, native.as_path(), "1"),
            "{arm}: the editor commit's row"
        );
        assert_eq!(
            reflog_subjects(&fixture, wrapped.as_path(), "1").as_str(),
            "commit: editor subject\n",
            "{arm}: the editor commit's wording"
        );
        // An amend whose message comes from the editor.
        for repo in [&wrapped, &native] {
            std::fs::write(repo.join("a.txt"), b"four\n").expect("a");
            git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
        }
        let amended: Observed = run_commit(
            &fixture,
            wrapped.as_path(),
            &["commit", "--amend", "--", "a.txt"],
        );
        assert_eq!(amended.code, Some(0), "{arm}: {}", stderr_of(&amended));
        assert_eq!(
            run_direct(
                &fixture,
                native.as_path(),
                &["commit", "--quiet", "--amend", "--", "a.txt"]
            )
            .code,
            Some(0),
            "{arm}: native Git amends as the wrapper does"
        );
        assert_eq!(
            reflog_subjects(&fixture, wrapped.as_path(), "1"),
            reflog_subjects(&fixture, native.as_path(), "1"),
            "{arm}: the editor amend's row"
        );
        assert_eq!(
            reflog_subjects(&fixture, wrapped.as_path(), "1").as_str(),
            "commit (amend): editor subject\n",
            "{arm}: the editor amend's wording"
        );
        // A merge whose conclusion the person commits once the conflict is resolved.
        for repo in [&wrapped, &native] {
            std::fs::write(repo.join("f.txt"), b"a\nb\n").expect("f");
            git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
            git(
                &fixture,
                repo.as_path(),
                &["commit", "--quiet", "--message=base", "--", "f.txt"],
            );
            git(&fixture, repo.as_path(), &["branch", "side"]);
            std::fs::write(repo.join("f.txt"), b"a\nMAIN\n").expect("main edit");
            git(
                &fixture,
                repo.as_path(),
                &["commit", "--quiet", "--all", "--message=main"],
            );
            git(&fixture, repo.as_path(), &["checkout", "--quiet", "side"]);
            std::fs::write(repo.join("f.txt"), b"a\nSIDE\n").expect("side edit");
            git(
                &fixture,
                repo.as_path(),
                &["commit", "--quiet", "--all", "--message=side"],
            );
            git(&fixture, repo.as_path(), &["checkout", "--quiet", "main"]);
            let merged: Observed =
                run_direct(&fixture, repo.as_path(), &["merge", "--quiet", "side"]);
            assert_eq!(
                merged.code,
                Some(1),
                "{arm}: the control: the merge stops on the conflict"
            );
            std::fs::write(repo.join("f.txt"), b"a\nRESOLVED\n").expect("resolution");
            git(&fixture, repo.as_path(), &["add", "--", "f.txt"]);
        }
        let concluded: Observed = run_commit(
            &fixture,
            wrapped.as_path(),
            &["commit", "--no-only", "--message=merged"],
        );
        assert_eq!(concluded.code, Some(0), "{arm}: {}", stderr_of(&concluded));
        assert_eq!(
            run_direct(
                &fixture,
                native.as_path(),
                &["commit", "--quiet", "--message=merged"]
            )
            .code,
            Some(0),
            "{arm}: native Git concludes the same merge"
        );
        assert_eq!(
            reflog_subjects(&fixture, wrapped.as_path(), "1"),
            reflog_subjects(&fixture, native.as_path(), "1"),
            "{arm}: the merge conclusion's row"
        );
        assert_eq!(
            reflog_subjects(&fixture, wrapped.as_path(), "1").as_str(),
            "commit (merge): merged\n",
            "{arm}: the merge conclusion's wording"
        );
    }
    remove_settled(&fixture);
}

/// What:
///  A commit Git itself builds lands in a reftable repository whose own directory name is not UTF-8.
/// Why:
///   A reftable shadow is the one shadow Git itself creates with `init`,
///  and the path handed to that `init` was a spelling of the shadow's path:
///  Git initialized a directory under the replacement character,
///  the creation then protected a path that did not exist,
///  and the commit stopped instead of landing.
///  A message file that is not text is Git's to read,
/// so Git builds this commit in the shadow repository.
#[test]
fn a_commit_git_builds_lands_in_a_reftable_repository_whose_directory_is_not_utf8() {
    if !in_a_fixture_root_taking_any_name(
        "commit::a_commit_git_builds_lands_in_a_reftable_repository_whose_directory_is_not_utf8",
    ) {
        return;
    }
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let fixture: Fixture = fixture("commit-reftable-not-utf8-directory");
    let repo: PathBuf = fixture
        .root
        .join(OsString::from_vec(b"reftable-\xef".to_vec()));
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        &fixture,
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--ref-format=reftable",
            "--initial-branch=main",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    let base: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    // A message file that is not text is Git's to read, so Git builds this commit in the shadow repository, and Git's own
    //  warning about the encoding is the only thing on standard error.
    std::fs::write(repo.join("message.txt"), b"one \xe9\n").expect("message file");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--file=message.txt", "--", "a.txt"],
    );
    assert_eq!(
        landed.code,
        Some(0),
        "the commit lands: {}",
        stderr_of(&landed)
    );
    let said: String = stderr_without_wait_notices(&landed);
    assert!(
        !said.contains("failed:"),
        "no step of the shadow creation failed: {said}"
    );
    assert!(
        !said.contains("monochromatic-git-policy-cli:"),
        "the wrapper adds no words of its own: {said}"
    );
    assert_ne!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch moved to the new commit"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A commit lands in a worktree whose Git directory name ends with a space,
/// selected with `--git-dir`.
/// Why:
///   The route reads the Git directory from Git's answer,
/// and it removed a trailing byte that belongs to the name:
///  it resolved a directory that does not exist and reached no service,
///  so the commit stopped instead of landing in the repository the person selected.
#[test]
fn a_commit_lands_in_a_worktree_whose_git_directory_name_ends_with_a_space() {
    use std::ffi::OsString;
    let fixture: Fixture = fixture("commit-git-dir-trailing-space");
    let worktree: PathBuf = fixture.root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("worktree directory");
    let metadata: PathBuf = fixture.root.join("metadata ");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--separate-git-dir",
            metadata.to_str().expect("UTF-8 fixture name"),
            worktree.to_str().expect("UTF-8 worktree"),
        ],
    );
    git(
        &fixture,
        worktree.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    std::fs::write(worktree.join("a.txt"), b"one\n").expect("a");
    git(&fixture, worktree.as_path(), &["add", "--", "a.txt"]);
    keep_maintenance_in_the_foreground(&fixture, worktree.as_path());
    let base: String = git_text(&fixture, worktree.as_path(), &["rev-parse", "HEAD"]);
    let arguments: Vec<OsString> = vec![
        OsString::from(format!("--git-dir={}", metadata.display())),
        OsString::from("commit"),
        OsString::from("--message=one"),
        OsString::from("--"),
        OsString::from("a.txt"),
    ];
    let mut command: Command = bounded_for(
        &fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(&fixture).as_os_str(),
        COMMIT_BOUND_SECONDS,
    );
    command
        .current_dir(worktree.as_path())
        .args(arguments.as_slice());
    let landed: Observed = observe(&mut command, b"");
    assert_eq!(
        landed.code,
        Some(0),
        "the commit lands: {}",
        stderr_of(&landed)
    );
    assert_ne!(
        git_text(&fixture, worktree.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch moved to the new commit"
    );
    assert_nothing_left(&fixture, worktree.as_path());
    remove_settled(&fixture);
}

/// What:
///  A repository whose top holds a tracked file and whose `sub/` directory holds another,
///  each with the same uncommitted edit,
///  one file nothing staged at the top and one below it,
///  and the automatic maintenance run to its end before the wrapper returns.
/// Why:
///  A control of where a relative pathspec is read from needs a name that exists below one directory
///  and no file at another,
///  and two of these repositories hold the same base tree,
///  so the commits two commands land can be compared tree for tree.
///  A file nothing staged is the shape an exact relative path stages from the worktree,
///  so a control that names one can go red when the path is read from the wrong directory.
fn repository_with_a_file_below_a_directory(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    let below: PathBuf = repo.join("sub");
    std::fs::create_dir(below.as_path()).expect("the directory below the top");
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a");
    std::fs::write(below.join("b.txt"), b"one\n").expect("sub/b");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "sub/b.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join("a.txt"), b"one\ntwo\n").expect("edit a");
    std::fs::write(below.join("b.txt"), b"one\ntwo\n").expect("edit sub/b");
    std::fs::write(repo.join("new.txt"), b"new\n").expect("a file nothing staged");
    std::fs::write(below.join("new-below.txt"), b"new\n").expect("a file nothing staged below");
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// The tree one commit landed,
/// so two commands' commits can be compared by what they hold and not by when they were made.
fn head_tree(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["rev-parse", "HEAD^{tree}"]);
}

/// What:
///  A relative pathspec that names a file under the directory the command runs in is staged and committed,
///  and the pathspec-matches-nothing finding is absent.
/// Why:
///  The finding is the caller's input error for a pathspec Git refuses,
///  so a relative path that names a file the command's directory holds must reach Git as the path it is:
///  there is nothing for the wrapper to predict,
///  and nothing of its own to report.
///  The file nothing staged is the shape that goes red when the path is read from another directory,
///  because Git's staged-only reading of the same name refuses it.
#[test]
fn a_relative_pathspec_naming_a_file_under_the_command_directory_is_committed() {
    let fixture: Fixture = fixture("commit-relative-pathspec-naming-a-file");
    let repo: PathBuf = repository_with_a_file_below_a_directory(&fixture, "repo");
    let base: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let nothing_staged: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=new", "--", "new.txt"],
    );
    let nothing_staged_text: String = stderr_of(&nothing_staged);
    assert_eq!(nothing_staged.code, Some(0), "{nothing_staged_text}");
    assert!(
        !nothing_staged_text.contains("pathspec-matches-nothing"),
        "the finding is absent: {nothing_staged_text}"
    );
    assert_eq!(
        head_paths(&fixture, repo.as_path()),
        "new.txt\n",
        "the file nothing staged that the relative pathspec names"
    );
    let at_the_top: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=top", "--", "a.txt"],
    );
    let at_the_top_text: String = stderr_of(&at_the_top);
    assert_eq!(at_the_top.code, Some(0), "{at_the_top_text}");
    assert!(
        !at_the_top_text.contains("pathspec-matches-nothing"),
        "the finding is absent: {at_the_top_text}"
    );
    assert_ne!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch moved to the new commit: {at_the_top_text}"
    );
    assert_eq!(
        head_paths(&fixture, repo.as_path()),
        "a.txt\n",
        "the file the relative pathspec named"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]),
        "one\ntwo\n",
        "the edit the named path carries"
    );
    let below: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=below", "--", "sub/b.txt"],
    );
    let below_text: String = stderr_of(&below);
    assert_eq!(below.code, Some(0), "{below_text}");
    assert!(
        !below_text.contains("pathspec-matches-nothing"),
        "the finding is absent for a name below the command's directory too: {below_text}"
    );
    assert_eq!(
        head_paths(&fixture, repo.as_path()),
        "sub/b.txt\n",
        "the file below the command's directory the relative pathspec named"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A relative pathspec that matches nothing under the command's directory is refused with the finding,
///  and real Git refuses the same path in the same fixture with its own sentence.
/// Why:
///  The finding is the caller's input error only where Git itself refused the pathspec,
///  so the control reads Git's own refusal of the same path beside the wrapper's,
///  and both leave the branch and the real index as they were.
#[test]
fn a_relative_pathspec_that_matches_nothing_is_refused_as_git_refuses_the_same_path() {
    let fixture: Fixture = fixture("commit-relative-pathspec-matching-nothing");
    let repo: PathBuf = repository_with_a_file_below_a_directory(&fixture, "repo");
    let base: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let index_before: Vec<u8> = index_bytes(repo.as_path());
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=nothing", "--", "nope.txt"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(text.contains("\"type\":\"core-finding\""), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec 'nope.txt' did not match any files"),
        "the token the wrapper refuses, named as Git names it: {text}"
    );
    assert!(!text.contains("engine-failure"), "{text}");
    let native: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["commit", "--message=nothing", "--", "nope.txt"],
    );
    let native_text: String = stderr_of(&native);
    assert_eq!(native.code, Some(1), "{native_text}");
    assert!(
        native_text.contains("pathspec 'nope.txt' did not match any file(s) known to git"),
        "Git's own sentence for the same path: {native_text}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "neither the wrapper nor Git landed a commit: {text}"
    );
    assert_eq!(
        index_bytes(repo.as_path()),
        index_before,
        "the real index is byte for byte what it was: {text}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A relative pathspec under `-C <dir>` is read from `<dir>` and not from where the wrapper was started,
///  and the same commit typed from `<dir>` without `-C` lands the same tree.
/// Why:
///  Git reads a relative pathspec from the directory the command runs in,
///  which for `-C` is the directory the chain reached,
///  so a name that exists only there is read there.
///  The second arm is the control that this fixture can show the difference:
///  the same name read from the top of the worktree is the refusal.
///  The first arm is the require-root policy,
///  which is why `<dir>` is the repository root:
///  a `-C` that reaches a directory below the root is refused before any pathspec is read,
///  and its tip is the `-C <root>` a person then types.
#[test]
fn a_relative_pathspec_under_a_directory_change_is_read_from_that_directory() {
    let fixture: Fixture = fixture("commit-relative-pathspec-under-a-directory-change");
    let moved: PathBuf = repository_with_a_file_below_a_directory(&fixture, "moved");
    let typed: PathBuf = repository_with_a_file_below_a_directory(&fixture, "typed");
    let base: String = git_text(&fixture, moved.as_path(), &["rev-parse", "HEAD"]);
    let below_the_root: Observed = run_commit(
        &fixture,
        fixture.root.as_path(),
        &[
            "-C",
            "moved/sub",
            "commit",
            "--message=below",
            "--",
            "b.txt",
        ],
    );
    let below_the_root_text: String = stderr_of(&below_the_root);
    assert_eq!(below_the_root.code, Some(1), "{below_the_root_text}");
    assert!(
        below_the_root_text.contains("require-root/not-at-root"),
        "a directory below the root is refused before a pathspec is read: {below_the_root_text}"
    );
    assert!(
        !below_the_root_text.contains("pathspec-matches-nothing"),
        "the pathspec is never read from a directory below the root: {below_the_root_text}"
    );
    assert!(
        below_the_root_text.contains("-C "),
        "the tip names the `-C <root>` a person then types: {below_the_root_text}"
    );
    assert_eq!(
        git_text(&fixture, moved.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the refusal landed nothing: {below_the_root_text}"
    );
    let at_the_top: Observed = run_commit(
        &fixture,
        fixture.root.as_path(),
        &["-C", "moved", "commit", "--message=below", "--", "b.txt"],
    );
    let at_the_top_text: String = stderr_of(&at_the_top);
    assert_eq!(at_the_top.code, Some(1), "{at_the_top_text}");
    assert!(
        at_the_top_text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "the same name read from the root is the refusal: {at_the_top_text}"
    );
    assert_eq!(
        git_text(&fixture, moved.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the refusal landed nothing: {at_the_top_text}"
    );
    let through_the_change: Observed = run_commit(
        &fixture,
        fixture.root.as_path(),
        &[
            "-C",
            "moved",
            "commit",
            "--message=below",
            "--",
            "sub/b.txt",
        ],
    );
    let through_the_change_text: String = stderr_of(&through_the_change);
    assert_eq!(
        through_the_change.code,
        Some(0),
        "the name is read from the directory the change reached: {through_the_change_text}"
    );
    assert!(
        !through_the_change_text.contains("pathspec-matches-nothing"),
        "the finding is absent: {through_the_change_text}"
    );
    let from_inside: Observed = run_commit(
        &fixture,
        typed.as_path(),
        &["commit", "--message=below", "--", "sub/b.txt"],
    );
    let from_inside_text: String = stderr_of(&from_inside);
    assert_eq!(from_inside.code, Some(0), "{from_inside_text}");
    assert!(
        !from_inside_text.contains("pathspec-matches-nothing"),
        "the finding is absent: {from_inside_text}"
    );
    assert_eq!(
        head_paths(&fixture, moved.as_path()),
        "sub/b.txt\n",
        "the file below the directory the change reached"
    );
    assert_eq!(
        head_paths(&fixture, moved.as_path()),
        head_paths(&fixture, typed.as_path()),
        "the same commit typed from that directory without a change names the same paths"
    );
    assert_eq!(
        head_tree(&fixture, moved.as_path()),
        head_tree(&fixture, typed.as_path()),
        "the same commit typed from that directory without a change lands the same tree"
    );
    assert_nothing_left(&fixture, moved.as_path());
    remove_settled(&fixture);
}

/// What:
///  An absolute pathspec naming the same file behaves as the relative one:
///  both land the file,
///  and the finding is absent from both.
/// Why:
///  The sighting set these two against each other,
///  so the pair is measured on one fixture whose two repositories hold one base tree,
///  and only the spelling of the pathspec differs between them.
///  The file nothing staged is the shape both spellings must stage from the worktree,
///  so a spelling read from another directory goes red here.
#[test]
fn an_absolute_pathspec_naming_the_same_file_behaves_as_the_relative_one() {
    let fixture: Fixture = fixture("commit-absolute-and-relative-pathspecs");
    let relative: PathBuf = repository_with_a_file_below_a_directory(&fixture, "relative");
    let absolute: PathBuf = repository_with_a_file_below_a_directory(&fixture, "absolute");
    let relative_run: Observed = run_commit(
        &fixture,
        relative.as_path(),
        &["commit", "--message=relative", "--", "new.txt"],
    );
    let relative_text: String = stderr_of(&relative_run);
    assert_eq!(relative_run.code, Some(0), "{relative_text}");
    assert!(
        !relative_text.contains("pathspec-matches-nothing"),
        "the finding is absent for the relative spelling: {relative_text}"
    );
    let named: PathBuf = absolute.join("new.txt");
    let named_text: &str = named.to_str().expect("UTF-8 fixture name");
    let absolute_run: Observed = run_commit(
        &fixture,
        absolute.as_path(),
        &["commit", "--message=absolute", "--", named_text],
    );
    let absolute_text: String = stderr_of(&absolute_run);
    assert_eq!(absolute_run.code, Some(0), "{absolute_text}");
    assert!(
        !absolute_text.contains("pathspec-matches-nothing"),
        "the finding is absent for the absolute spelling: {absolute_text}"
    );
    assert_eq!(
        head_paths(&fixture, relative.as_path()),
        "new.txt\n",
        "the relative spelling landed the file it names"
    );
    assert_eq!(
        head_paths(&fixture, absolute.as_path()),
        head_paths(&fixture, relative.as_path()),
        "the absolute spelling landed the same path the relative one did"
    );
    assert_eq!(
        head_tree(&fixture, absolute.as_path()),
        head_tree(&fixture, relative.as_path()),
        "the two spellings landed the same tree"
    );
    assert_nothing_left(&fixture, relative.as_path());
    remove_settled(&fixture);
}

/// What:
///  A relative pathspec that climbs with `..` names what Git names,
///  and the finding is absent.
/// Why:
///  The directory a `..` climbs to belongs to the same reading,
///  so both arms are compared with native Git's on the same shape.
///  A climb that stays inside the worktree names the file above the directory it left.
///  A climb out of the worktree is Git's own refusal,
///  which the wrapper reports as the engine failure
///  it reports for every Git failure that is not a pathspec matching nothing,
///  and never as the finding.
#[test]
fn a_relative_pathspec_that_climbs_with_two_dots_names_what_git_names() {
    let fixture: Fixture = fixture("commit-relative-pathspec-climbing");
    let climbed: PathBuf = repository_with_a_file_below_a_directory(&fixture, "climbed");
    let native: PathBuf = repository_with_a_file_below_a_directory(&fixture, "native");
    let climbed_run: Observed = run_commit(
        &fixture,
        climbed.as_path(),
        &["commit", "--message=climb", "--", "sub/../a.txt"],
    );
    let climbed_text: String = stderr_of(&climbed_run);
    assert_eq!(climbed_run.code, Some(0), "{climbed_text}");
    assert!(
        !climbed_text.contains("pathspec-matches-nothing"),
        "the finding is absent: {climbed_text}"
    );
    let native_run: Observed = run_direct(
        &fixture,
        native.as_path(),
        &["commit", "--quiet", "--message=climb", "--", "sub/../a.txt"],
    );
    let native_text: String = stderr_of(&native_run);
    assert_eq!(native_run.code, Some(0), "{native_text}");
    assert_eq!(
        head_paths(&fixture, climbed.as_path()),
        "a.txt\n",
        "the file above the directory the pathspec left"
    );
    assert_eq!(
        head_paths(&fixture, climbed.as_path()),
        head_paths(&fixture, native.as_path()),
        "the wrapper names the path native Git names"
    );
    assert_eq!(
        head_tree(&fixture, climbed.as_path()),
        head_tree(&fixture, native.as_path()),
        "the wrapper lands the tree native Git lands"
    );
    let outside: PathBuf = repository_with_a_file_below_a_directory(&fixture, "outside");
    let base: String = git_text(&fixture, outside.as_path(), &["rev-parse", "HEAD"]);
    let outside_run: Observed = run_commit(
        &fixture,
        outside.as_path(),
        &["commit", "--message=out", "--", "../a.txt"],
    );
    let outside_text: String = stderr_of(&outside_run);
    assert!(
        !outside_text.contains("pathspec-matches-nothing"),
        "{outside_text}"
    );
    assert!(
        outside_text.contains("is outside repository"),
        "Git's own refusal of a path above the worktree: {outside_text}"
    );
    let outside_native: Observed = run_direct(
        &fixture,
        outside.as_path(),
        &["commit", "--message=out", "--", "../a.txt"],
    );
    let outside_native_text: String = stderr_of(&outside_native);
    assert_ne!(outside_native.code, Some(0), "{outside_native_text}");
    assert!(
        outside_native_text.contains("is outside repository"),
        "the sentence both answers carry: {outside_native_text}"
    );
    assert_eq!(
        git_text(&fixture, outside.as_path(), &["rev-parse", "HEAD"]),
        base,
        "a path above the worktree lands nothing: {outside_text}"
    );
    assert_nothing_left(&fixture, climbed.as_path());
    remove_settled(&fixture);
}

/// What:
///  The pair the sighting reports:
///  a relative path written for a directory below the root is refused with the finding,
///  and the absolute path naming the same file lands it.
/// Why:
///  The wrapper reads a relative path from the directory the command runs in,
///  which the require-root policy keeps at the repository root,
///  so `b.txt` written for `sub/` matches nothing where the commit runs
///  and `<root>/sub/b.txt` names the file.
///  The finding is Git's refusal of the same path in the same directory,
///  which the control reads from Git itself,
///  so the pair is a use error and not a path the wrapper misread.
#[test]
fn the_sightings_relative_and_absolute_pair_is_gits_own_refusal() {
    let fixture: Fixture = fixture("commit-sighting-relative-and-absolute");
    let repo: PathBuf = repository_with_a_file_below_a_directory(&fixture, "repo");
    let base: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let refused: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=sighting", "--", "b.txt"],
    );
    let text: String = stderr_of(&refused);
    assert_eq!(refused.code, Some(1), "{text}");
    assert!(
        text.contains("explicit-path-commit/pathspec-matches-nothing"),
        "{text}"
    );
    assert!(
        text.contains("pathspec 'b.txt' did not match any files"),
        "the path written for the directory below the root: {text}"
    );
    let native: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["commit", "--message=sighting", "--", "b.txt"],
    );
    let native_text: String = stderr_of(&native);
    assert_eq!(native.code, Some(1), "{native_text}");
    assert!(
        native_text.contains("pathspec 'b.txt' did not match any file(s) known to git"),
        "Git refuses the same path in the same directory: {native_text}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "nothing landed: {text}"
    );
    let named: PathBuf = repo.join("sub").join("b.txt");
    let named_text: &str = named.to_str().expect("UTF-8 fixture name");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=sighting", "--", named_text],
    );
    let landed_text: String = stderr_of(&landed);
    assert_eq!(landed.code, Some(0), "{landed_text}");
    assert!(
        !landed_text.contains("pathspec-matches-nothing"),
        "the absolute spelling of the same file names it: {landed_text}"
    );
    assert_eq!(
        head_paths(&fixture, repo.as_path()),
        "sub/b.txt\n",
        "the file the absolute spelling named"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}
