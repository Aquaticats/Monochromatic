//! What:
//!  The `doctor` lines that name a running commit service of this repository
//!  whose `HOME` is another one than this command's.
//! Why:
//!  A wrapper command that started with an empty home made a commit service for the real repository
//!  in that throwaway home,
//!  and the service outlives the command that started it (issue 7386).
//!  `doctor` reads the process table of this account,
//!  finds the services of this repository's worktrees,
//!  compares their `HOME` with this command's,
//!  and names each one with its process number,
//!  so a person can end it without reading journals.
//!  It starts nothing and changes nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = anotherHomeServiceLines('/proc', home, gitDir, commonDir);
//! ```

/// The watcher of the process table under its ceiling.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::work_within;
/// Import the ceiling of a look at the process table.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PROCESS_LOOK_CEILING;
/// Import the command word of the service mode and the earlier release's.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
/// Import the reader of one process's command line and the user this process runs as.
#[cfg(unix)]
use crate::names_kept_from_the_earlier_release::telling_whether_an_earlier_commit_service_still_runs::earlier_service_command_line_read::{
    CommandLine,
    command_line_of,
};
#[cfg(unix)]
use crate::names_kept_from_the_earlier_release::reading_one_process_command_line_to_find_the_earlier_service::earlier_service_process_look::effective_user;
/// Import the instance name of a worktree.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// Import the size a command line may have,
///  which is the bound a process's environment is read with too.
#[cfg(unix)]
use crate::names_kept_from_the_earlier_release::telling_whether_an_earlier_commit_service_still_runs::earlier_service_command_line_read::COMMAND_LINE_BYTES;
/// Import the checkout viewpoint and the paths a service of this repository belongs to.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::CheckoutViewpoint;
/// Import raw text of the operating system.
#[cfg(unix)]
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
/// Import paths.
use std::path::{
    Path,
    PathBuf,
};

/// The option that names the worktree's instance in a service's arguments.
const INSTANCE_OPTION: &str = "--instance";

/// The prefix of the `HOME` entry of a process's environment.
#[cfg(unix)]
const HOME_PREFIX: &[u8] = b"HOME=";

/// What:
///  The doctor's lines for this checkout and the invocation's home.
/// Why:
///  The executable's host section calls this,
///  and a control hands in a process table of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// linesFor(viewpoint) // '' or one line per service
/// ```
pub(crate) fn lines_for(viewpoint: &CheckoutViewpoint<'_>) -> String {
    return lines_with(
        Path::new("/proc"),
        viewpoint.home,
        viewpoint.git_dir,
        viewpoint.common_dir,
    );
}

/// What:
///  The doctor's lines,
///  reading the process table under `proc_root`.
/// Why:
///  A control proves the reading against a table it writes,
///  without a service of its own on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// linesWith(procRoot, home, gitDir, commonDir);
/// ```
pub(crate) fn lines_with(
    proc_root: &Path,
    home: Option<&Path>,
    git_dir: &Path,
    common_dir: &Path,
) -> String {
    let Some(the_home) = home else {
        return String::new();
    };
    let root: PathBuf = proc_root.to_path_buf();
    let own_home: PathBuf = the_home.to_path_buf();
    let instances: Vec<String> = repository_instances(git_dir, common_dir);
    let said: Option<String> = work_within(PROCESS_LOOK_CEILING, move || {
        return lines_in(root.as_path(), own_home.as_path(), instances.as_slice());
    });
    return said.unwrap_or_default();
}

/// What:
///  The instance names of this repository's worktrees:
///  this worktree,
///  the main worktree,
///  and each linked worktree registered under the common Git directory.
/// Why:
///  A service of one of these worktrees serves this repository,
///  and a service of no other worktree may be named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const instances = [instanceOf(gitDir), instanceOf(commonDir), ...readdir(join(commonDir, 'worktrees')).map(instanceOf)];
/// ```
fn repository_instances(
    git_dir: &Path,
    common_dir: &Path,
) -> Vec<String> {
    let mut instances: Vec<String> = Vec::new();
    instances.push(instance_of(git_dir));
    instances.push(instance_of(common_dir));
    if let Ok(listing) = std::fs::read_dir(common_dir.join("worktrees")) {
        for entry in listing.flatten() {
            instances.push(instance_of(entry.path().as_path()));
        }
    }
    return instances;
}

/// What:
///  What a service's arguments name:
///  its worktree's instance,
///  when the arguments are the words of the commit service mode.
/// Why:
///  The service mode is chosen by the leading words,
///  and the instance names the worktree the service serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const instance = serviceInstance(words); // undefined for every other process
/// ```
fn service_instance(words: &[&[u8]]) -> Option<String> {
    let mut at: usize = 0;
    while at + 3 < words.len() {
        let command: bool = words[at] == COMMAND_WORD.current.as_bytes()
            || words[at] == COMMAND_WORD.earlier.as_bytes();
        if command && words[at + 1] == b"service" && words[at + 2] == b"run" {
            let mut index: usize = at + 3;
            while index + 1 < words.len() {
                if words[index] == INSTANCE_OPTION.as_bytes() {
                    return String::from_utf8(words[index + 1].to_vec()).ok();
                }
                index += 1;
            }
            return None;
        }
        at += 1;
    }
    return None;
}

/// What:
///  The `HOME` a process's environment names.
/// Why:
///  A service started with a throwaway home keeps that home in its environment,
///  which is the fact that tells it apart from this command's own home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const homeOf = (environBytes) => entryStartingWith('HOME=')?.slice(5);
/// ```
#[cfg(unix)]
fn home_in_environment(bytes: &[u8]) -> Option<PathBuf> {
    let mut start: usize = 0;
    for (index, byte) in bytes.iter().enumerate() {
        if *byte != 0 {
            continue;
        }
        let entry: &[u8] = &bytes[start..index];
        if let Some(value) = entry.strip_prefix(HOME_PREFIX)
            && !value.is_empty()
        {
            return Some(PathBuf::from(OsStr::from_bytes(value)));
        }
        start = index + 1;
    }
    return None;
}

/// What:
///  The environment of the process in `process_folder`,
///  read up to the bound a command line is read with.
/// Why:
///  The kernel refuses a larger environment,
///  and a read that fills the bound proves nothing about the process's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environOf = (folder) => { try { const b = readFileSync(join(folder, 'environ')); return b.length <= bound ? b : undefined; } catch { return undefined; } };
/// ```
#[cfg(unix)]
fn environment_of(process_folder: &Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let file: std::fs::File = std::fs::File::open(process_folder.join("environ")).ok()?;
    let mut bytes: Vec<u8> = Vec::new();
    let read: std::io::Result<usize> = file.take(COMMAND_LINE_BYTES + 1).read_to_end(&mut bytes);
    if read.is_err() || bytes.len() as u64 > COMMAND_LINE_BYTES {
        return None;
    }
    return Some(bytes);
}

/// What:
///  Whether a process's home is another one than `own_home`.
/// Why:
///  The same home reached through a link is the same home,
///  and a process whose home cannot be read is not named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anotherHome = (theirs, ours) => theirs === undefined ? undefined : { differs: realpath(theirs) !== realpath(ours), value: theirs };
/// ```
#[cfg(unix)]
fn other_home_value(
    theirs: Option<PathBuf>,
    own_home: &Path,
) -> Option<PathBuf> {
    let found: PathBuf = theirs?;
    if found == own_home {
        return None;
    }
    let same: bool = matches!(
        (std::fs::canonicalize(found.as_path()), std::fs::canonicalize(own_home)),
        (Ok(first), Ok(second)) if first == second
    );
    if same {
        return None;
    }
    return Some(found);
}

/// Whether a byte is an ASCII digit,
/// for the process number a process folder is named with.
/// Why:
///  Every entry of `/proc` whose name is not digits is no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDigitByte = (byte: number) => byte >= 48 && byte <= 57;
/// ```
fn is_digit_byte(byte: &u8) -> bool {
    return byte.is_ascii_digit();
}

/// Whether a byte ends a word of a process's command line.
/// Why:
///  A process's words are separated by NUL bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isZeroByte = (byte: number) => byte === 0;
/// ```
fn is_zero_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  One line for each service of this repository whose home differs from `own_home`.
/// Why:
///  A person reads the process number and the home the service holds,
///  and ends it with `kill`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdir(procRoot)) { if (!serviceOfThisRepository(entry)) continue; if (sameHome(entry)) continue; out += line(pid, instance, serviceHome); }
/// ```
#[cfg(unix)]
fn lines_in(
    proc_root: &Path,
    own_home: &Path,
    instances: &[String],
) -> String {
    let own_user: u32 = effective_user();
    let Ok(listing) = std::fs::read_dir(proc_root) else {
        return String::new();
    };
    let mut text: String = String::new();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.is_empty() || !name.bytes().all(is_digit_byte) {
            continue;
        }
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        let CommandLine::Words(bytes) = command_line_of(&entry, pid, own_user) else {
            continue;
        };
        let words: Vec<&[u8]> = bytes.split(is_zero_byte).collect();
        let Some(instance) = service_instance(words.as_slice()) else {
            continue;
        };
        let mut known_instance: bool = false;
        for known in instances {
            if known == &instance {
                known_instance = true;
                break;
            }
        }
        if !known_instance {
            continue;
        }
        let Some(environment) = environment_of(entry.path().as_path()) else {
            continue;
        };
        let Some(service_home) =
            other_home_value(home_in_environment(environment.as_slice()), own_home)
        else {
            continue;
        };
        text.push_str(
            format!(
                "git monochromatic-git-policy-cli doctor: the commit service of this repository runs with another home: \
                 process {pid}, instance {instance}, its HOME is {}, not {}; nothing was changed, and `kill {pid}` ends it.\n",
                service_home.display(),
                own_home.display(),
            )
            .as_str(),
        );
    }
    return text;
}

/// A platform whose process table cannot be read this way names no service.
#[cfg(not(unix))]
fn lines_in(
    _proc_root: &Path,
    _own_home: &Path,
    _instances: &[String],
) -> String {
    return String::new();
}

/// A platform without Unix process folders names no service.
#[cfg(not(unix))]
fn other_home_value(
    _theirs: Option<PathBuf>,
    _own_home: &Path,
) -> Option<PathBuf> {
    return None;
}

/// A platform without Unix process folders reads no environment.
#[cfg(not(unix))]
fn home_in_environment(_bytes: &[u8]) -> Option<PathBuf> {
    return None;
}

/// A platform without Unix process folders reads no environment.
#[cfg(not(unix))]
fn environment_of(_process_folder: &Path) -> Option<Vec<u8>> {
    return None;
}

/// Controls of these lines stay out of the release executable.
#[cfg(all(test, unix))]
#[path = "doctor_service_with_another_home_tests.rs"]
mod tests;
