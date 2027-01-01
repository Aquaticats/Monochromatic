//! What:
//!  Compare the machine's Sanoid file with its measured pool and the filesystem holding the package store folders chromapm names.
//! Why:
//!  A snapshot rule covers a dataset by name.
//!  A different filesystem mounted inside home or a store reached through a link can put the files outside that rule.
//!  Only a complete walk and a matching mount can establish coverage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = theSanoidCoverageRead(places, checkout, mountTable, inventory.tree);
//! ```

/// The machine's configuration path and the managed account's home.
use super::the_route_places::TheRoutePlaces;
/// The existing comparison and its concrete corrections.
use crate::the_doctor_report_of_your_setup::checking_the_coverage_and_the_space_guard_and_naming_each_drift::coverage_checks::sanoid_report;
/// A missing measurement leaves an unknown with its cause.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::unknown;
/// The comparison the route prints.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::sanoid_report::SanoidReport;
/// The decided coverage,
/// measured tree and Sanoid parser.
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::{
    CoverageDecision,
    CoverageFacts,
    MeasuredTree,
    decided_coverage,
    read_sanoid_conf,
};
/// The visible mount,
/// including overmounts and binds.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    mount_holding,
};
/// The filesystem type the checkout's own mount check reads.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clones_words::ZFS_FILE_SYSTEM_TYPE;
/// A bounded read that refuses links and non-files.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Where a command starts,
/// so the question runs in that directory rather than reading the process's.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// The bound a quick query to another program takes.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
/// The one lookup of the chromapm program the wrapper uses everywhere.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
/// The bounded capture of another program's output.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// `OsStr` is borrowed operating-system text and `OsString` owns it;
/// both keep bytes that are no UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};
/// The constructor of `OsString` from raw bytes.
use std::os::unix::ffi::OsStringExt;
/// The borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// The command builder and the child's standard input.
use std::process::{
    Command,
    Stdio,
};

/// What:
///  Read the configuration and compare it with the inventory gathered for this report.
/// Why:
///  An absent file and an unreadable pool need different repairs.
///  Neither warrants a correction based on a guessed dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theSanoidCoverageRead(places, checkout, mounts, tree);
/// ```
pub(crate) fn the_sanoid_coverage_read(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    tree: Result<MeasuredTree, String>,
) -> SanoidReport {
    // What:     the start directory the question's program runs in, read once from this process.
    // Why:      The command's entry may have started elsewhere, and no caller moves the process directory.
    let start_directory: Result<PathBuf, String> =
        StartDirectory::read_from_the_process().into_outcome();
    // What:     the search path this process inherited, which names the chromapm program.
    // Why:      The doctor asks the same question a person's shell would ask.
    let search_path: Option<OsString> = std::env::var_os("PATH");
    return the_sanoid_coverage_read_with(
        places,
        folder,
        mounts,
        tree,
        search_path.as_deref(),
        &start_directory,
    );
}

/// What:
///  Read the coverage with an explicit start directory and search path.
/// Why:
///  A control hands in its own stand-in chromapm and fixture directory without changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theSanoidCoverageReadWith(places, checkout, mounts, tree, searchPath, start);
/// ```
fn the_sanoid_coverage_read_with(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    tree: Result<MeasuredTree, String>,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> SanoidReport {
    return match the_coverage_facts(places, folder, mounts, tree, search_path, start_directory) {
        Ok(facts) => sanoid_report(&facts),
        Err(reason) => SanoidReport::new(unknown(reason), Vec::new()),
    };
}

/// What:
///  Check the configuration path,
///  pool and actual holder of the store
///  before handing the measured facts to the comparison.
/// Why:
///  The decision names one host's datasets.
///  A guest on another pool must never receive this host's corrections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theCoverageFacts(places, checkout, mounts, tree, searchPath, start);
/// ```
///
/// # Errors
/// A missing file,
/// incomplete inventory or unproved placement of the store.
fn the_coverage_facts(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    inventory: Result<MeasuredTree, String>,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> Result<CoverageFacts, String> {
    let config_path: String = places.sanoid.display().to_string();
    let text: String = match read_plain_text(&places.sanoid) {
        Ok(text) => text,
        Err(error) => return Err(format!("{config_path} could not be read ({error})")),
    };
    let tree: MeasuredTree = inventory?;
    let decision: CoverageDecision = decided_coverage();
    let root: &str = decision.recursive_root.as_str();
    if tree.dataset(root).is_none() {
        return Err(format!(
            "the measured pool has no {root}, so the Sanoid rules for that dataset cannot be compared here"
        ));
    }
    let store_path: String =
        the_verified_store(places, folder, mounts, &tree, search_path, start_directory)?;
    return Ok(CoverageFacts {
        decision,
        tree,
        config_path,
        config: read_sanoid_conf(&text),
        store_path,
    });
}

/// What:
///  Resolve the configured store and verify that the longest measured
///  mountpoint and the caller's visible mount name the same filesystem.
/// Why:
///  A symlink,
///  a bind or a mount over another mount can make a path appear covered even when its data lives elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = theVerifiedStore(places, checkout, mounts, tree, searchPath, start);
/// ```
///
/// # Errors
/// An absent or unreadable store,
/// a path the comparison cannot represent,
/// or a disagreement between the tree and the caller's mount table.
fn the_verified_store(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    tree: &MeasuredTree,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> Result<String, String> {
    match places.home.as_deref() {
        Some(home) if home.is_absolute() => {}
        _ => {
            return Err(String::from(
                "the environment names no absolute home, so the package store coverage was not checked",
            ));
        }
    }
    let store: PathBuf = package_store_folder(folder, search_path, start_directory)?;
    let resolved: PathBuf = match store.canonicalize() {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(format!(
                "the package store at {} could not be resolved ({error})",
                store.display()
            ));
        }
    };
    let path: &str = store_path_text(&resolved)?;
    if !resolved.is_dir() {
        return Err(format!(
            "the package store at {path} is not a readable directory"
        ));
    }
    let Some(mount) = mount_holding(mounts, &resolved) else {
        return Err(format!(
            "the caller's mount table names no filesystem holding the package store at {path}"
        ));
    };
    if mount.filesystem_type != ZFS_FILE_SYSTEM_TYPE {
        return Err(format!(
            "the package store at {path} is on {}, so no ZFS dataset holding it was verified",
            mount.filesystem_type
        ));
    }
    if tree.holding_dataset(path) != Some(mount.source.as_str()) {
        return Err(format!(
            "the measured mountpoints do not establish that {} holds the package store at {path} as the caller's mount table reports",
            mount.source
        ));
    }
    return Ok(String::from(path));
}

/// What:
///  The package store folder chromapm names for this folder and environment.
/// Why:
///  Chromapm owns every package manager's store paths,
///  so the doctor spells none itself and one plain reason is returned when chromapm is missing,
///  old,
///  slow or broken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const store = packageStoreFolder(folder, searchPath, start);
/// ```
///
/// # Errors
/// Chromapm could not be found,
/// refused the question,
/// or answered a shape this reader refuses.
fn package_store_folder(
    folder: &Path,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path, start_directory)
    else {
        return Err(String::from(
            "chromapm was not found, so the package store coverage was not checked",
        ));
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("cache-folders")
        .arg("--folder")
        .arg(folder)
        .stdin(Stdio::null());
    if let Ok(directory) = start_directory {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output = match output_of_within_bound(
        &mut command,
        PLUMBING_STEP_CEILING,
    ) {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(String::from(
                "chromapm was not found, so the package store coverage was not checked",
            ));
        }
        Err(error) => {
            return Err(format!(
                "chromapm cache-folders --folder {} could not be run ({error}); the package store coverage was not checked",
                folder.display()
            ));
        }
    };
    if output.status.success() {
        return store_folder_from_answer(output.stdout.as_slice());
    }
    if output.status.code() == Some(2) {
        return Err(String::from(
            "chromapm is too old to answer cache-folders, so the package store coverage was not checked. Update chromapm and run the command again",
        ));
    }
    let reason: String = failure_line(output.stderr.as_slice(), output.stdout.as_slice());
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    return Err(format!(
        "chromapm cache-folders --folder {} failed ({status}): {reason}; the package store coverage was not checked",
        folder.display()
    ));
}

/// What:
///  One failure line from chromapm's standard error or standard output with breaks turned into spaces.
/// Why:
///  The doctor's unknown check is one complete line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = failureLine(stderr, stdout).trim().replace(/\s+/g, ' ');
/// ```
fn failure_line(
    stderr: &[u8],
    stdout: &[u8],
) -> String {
    let bytes: &[u8] = if stderr.iter().all(u8::is_ascii_whitespace) {
        stdout
    } else {
        stderr
    };
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// What:
///  The one store folder named by a `cache-folders` answer.
/// Why:
///  Chromapm's kind column separates store folders from caches and builds,
///  and a malformed or ambiguous answer leaves the check out instead of guessing a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const store = storeFolderFromAnswer(stdout);
/// ```
///
/// # Errors
/// A line does not hold owner,
/// kind and path,
/// a percent escape is malformed,
/// or the answer names no single store.
fn store_folder_from_answer(answer: &[u8]) -> Result<PathBuf, String> {
    let mut stores: Vec<PathBuf> = Vec::new();
    for line in answer.split(|byte| return *byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split(|byte| return *byte == b'\t');
        let (Some(_owner), Some(kind), Some(encoded), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(String::from(
                "chromapm cache-folders answered a line that is not owner, kind and path; the package store coverage was not checked",
            ));
        };
        if kind != b"store".as_slice() {
            continue;
        }
        let decoded: Vec<u8> = percent_decoded(encoded)?;
        stores.push(PathBuf::from(OsString::from_vec(decoded)));
    }
    return match stores.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(String::from(
            "chromapm cache-folders named no package store folder, so the package store coverage was not checked",
        )),
        _ => Err(String::from(
            "chromapm cache-folders named more than one package store folder, so the package store coverage was not checked",
        )),
    };
}

/// What:
///  One percent-encoded path from chromapm's answer,
///  as its original bytes.
/// Why:
///  A store path may hold a space or a byte that is no UTF-8,
///  and chromapm encodes those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = percentDecoded(encoded);
/// ```
///
/// # Errors
/// A percent escape is incomplete or holds a byte that is not hexadecimal.
fn percent_decoded(encoded: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoded: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < encoded.len() {
        if encoded[index] != b'%' {
            decoded.push(encoded[index]);
            index += 1;
            continue;
        }
        let Some((first, second)) = encoded.get(index + 1).zip(encoded.get(index + 2)) else {
            return Err(String::from(
                "chromapm cache-folders answered a path with an incomplete percent escape; the package store coverage was not checked",
            ));
        };
        decoded.push((hex_digit(*first)? << 4) | hex_digit(*second)?);
        index += 3;
    }
    return Ok(decoded);
}

/// What:
///  The value of one hexadecimal digit byte.
/// Why:
///  Percent-decoding refuses a byte that is not a hexadecimal digit instead of guessing a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = hexDigit(byte); // throws when not [0-9a-fA-F]
/// ```
///
/// # Errors
/// The byte is not one of `0` to `9`,
/// `a` to `f` or `A` to `F`.
fn hex_digit(byte: u8) -> Result<u8, String> {
    return match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(String::from(
            "chromapm cache-folders answered a path with a percent escape that is not hexadecimal; the package store coverage was not checked",
        )),
    };
}

/// Controls stay out of the release executable.
/// What:
///  Keep the resolved store path intact when matching the measured mountpoints.
/// Why:
///  A substitution for a non-text byte can name a different directory.
///  The reason quotes the path with its original bytes escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = new TextDecoder('utf-8', { fatal: true }).decode(resolved);
/// ```
fn store_path_text(resolved: &std::path::Path) -> Result<&str, String> {
    return match resolved.to_str() {
        Some(path) => Ok(path),
        None => Err(format!(
            "the resolved package store at {resolved:?} has a path the Sanoid comparison cannot read as UTF-8"
        )),
    };
}

#[cfg(test)]
#[path = "the_sanoid_coverage_read_tests.rs"]
mod tests;
