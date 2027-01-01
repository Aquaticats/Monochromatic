//! What:
//!  One plan's files written under a root,
//!  or read back to say which of them already stand as this build writes them:
//!  the guard that keeps every write inside `/etc/systemd/system`,
//!  the read that decides write,
//!  stand or differ,
//!  the refusal before anything is written,
//!  and the one write per file.
//! Why:
//!  A setup that wrote the first four files and stopped at the fifth would
//!  leave a machine whose gate names a propagation service nobody wrote,
//!  so every file's state is read and judged before any is written;
//!  and a second setup run must be harmless while a file another writer left
//!  must not be overwritten without the person asking
//!  (`AGENTS.md` rule `NLK`:
//!  an atomic rename rather than a lock;
//!  `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
//!  "Write the units").
//!  The root is an argument rather than a constant,
//!  so a control stands a fixture folder in for `/etc/systemd/system` and no control writes under `/etc`
//!  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
//!  "A control never writes under `/etc`").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answers = writePlan('/', plan, false); // [{ path, kind: 'wrote' | 'stands' }]
//! ```

use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::InstalledUnitFile;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::SYSTEM_UNIT_DIRECTORY;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
    write_plain_file,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::write_boot_units_mode_refusals::WriteBootUnitsFailure;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The mode every unit file and drop-in is given.
/// Why:
///  systemd reads a unit file any account may read and only root may write,
///  so the bits are stated here rather than left to the process's umask,
///  which a person's shell sets to anything.
pub const UNIT_FILE_MODE: u32 = 0o644;

/// What:
///  What one file of the plan needs,
///  which is what one run answers about it.
/// Why:
///  The three states are the whole decision:
///  a path nothing stands at is written,
///  a path that already holds this build's text is left alone,
///  and a path another writer left is written only when the person asked for
///  that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatOneFileNeeds = { kind: 'write'; path } | { kind: 'stands'; path } | { kind: 'differs'; path };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WhatOneFileNeeds {
    /// Nothing stands at the path,
    /// or the file is not readable as a unit file and is replaced.
    Write {
        /// The path under the root.
        path: PathBuf,
    },
    /// The file holds this build's text already.
    Stands {
        /// The path under the root.
        path: PathBuf,
    },
    /// The file holds bytes another writer left.
    Differs {
        /// The path under the root.
        path: PathBuf,
    },
}

/// What:
///  Where one plan's file is written,
///  from the root this run writes under and the path the plan names.
/// Why:
///  the plan names the paths systemd reads,
///  and the root is `/etc/systemd/system` for the release and a fixture folder
///  for a control,
///  so the two spellings of one path are decided here alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = targetOf('/etc/systemd/system', '/etc/systemd/system/x.service'); // '/etc/systemd/system/x.service'
/// ```
///
/// # Errors
/// The plan's path is not under the folder systemd reads this route's units from.
pub fn target_of(
    root: &Path,
    planned: &Path,
) -> Result<PathBuf, WriteBootUnitsFailure> {
    let Some(rest): Option<&Path> = planned.strip_prefix(SYSTEM_UNIT_DIRECTORY).ok() else {
        return Err(WriteBootUnitsFailure::OutsideTheUnitFolder {
            path: planned.to_path_buf(),
        });
    };
    // What:     the plan's own components below the unit folder, with the separator `strip_prefix` leaves at the front taken away.
    // Why:      `Path::join` given an absolute path replaces the root instead of hanging the file under it, so a root of `/etc/systemd/system` would answer `/reconcile-…service` and the write would land at the file system's root.
    let below: &Path = rest.strip_prefix("/").unwrap_or(rest);
    return Ok(root.join(below));
}

/// What:
///  What each file of the plan needs,
///  in the plan's own order,
///  read before anything is written.
/// Why:
///  one refusal before the first write is what keeps a half-written route off a machine,
///  and the plan's order is the order a person's setup writes the files in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needs = whatEachFileNeeds('/', plan, false); // throws when one file differs and no replacement was asked for
/// ```
///
/// # Errors
/// A path outside the folder,
/// a file that could not be read,
/// and a file whose bytes differ while no replacement was asked for.
pub fn what_each_file_needs(
    root: &Path,
    plan: &[InstalledUnitFile],
    replace: bool,
) -> Result<Vec<WhatOneFileNeeds>, WriteBootUnitsFailure> {
    let mut needs: Vec<WhatOneFileNeeds> = Vec::with_capacity(plan.len());
    for file in plan {
        let target: PathBuf = target_of(root, file.path.as_path())?;
        let standing: Option<Vec<u8>> = match read_plain_file(target.as_path(), SMALL_FILE_LIMIT) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(WriteBootUnitsFailure::Unreadable {
                    path: target,
                    reason: error.to_string(),
                });
            }
        };
        needs.push(match standing {
            None => WhatOneFileNeeds::Write {
                path: target,
            },
            Some(bytes) if bytes == file.text.as_bytes() => WhatOneFileNeeds::Stands {
                path: target,
            },
            Some(_) if replace => WhatOneFileNeeds::Write {
                path: target,
            },
            Some(_) => WhatOneFileNeeds::Differs {
                path: target,
            },
        });
    }
    for need in &needs {
        if let WhatOneFileNeeds::Differs {
            path,
        } = need
        {
            return Err(WriteBootUnitsFailure::Differs {
                path: path.clone(),
            });
        }
    }
    return Ok(needs);
}

/// What:
///  Write every file that needs writing,
///  in the plan's order,
///  and answer each file's path with what was done there.
/// Why:
///  the answer is the list a person compares with `doctor`'s boot setup,
///  so each line names one path systemd reads and whether this run wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = writeEach('/', plan, needs); // ['wrote: /etc/systemd/system/…', 'stands: /etc/systemd/system/…']
/// ```
///
/// # Errors
/// A folder that could not be made and a write that failed.
pub fn write_each(
    plan: &[InstalledUnitFile],
    needs: &[WhatOneFileNeeds],
) -> Result<Vec<String>, WriteBootUnitsFailure> {
    let mut lines: Vec<String> = Vec::with_capacity(plan.len());
    for (file, need) in plan.iter().zip(needs.iter()) {
        match need {
            WhatOneFileNeeds::Stands {
                path,
            } => lines.push(format!("stands: {}", path.display())),
            WhatOneFileNeeds::Write {
                path,
            }
            | WhatOneFileNeeds::Differs {
                path,
            } => {
                write_one(path.as_path(), file.text.as_str())?;
                lines.push(format!("wrote: {}", path.display()));
            }
        }
    }
    return Ok(lines);
}

/// What:
///  Write one file's text at its path,
///  making the folder it stands in when that is absent.
/// Why:
///  the drop-ins live in folders of their own,
///  and a folder another account could write would let it answer for the unit systemd reads there;
///  the text stands under a name of its own and is renamed into place,
///  so a reader sees the old file or the whole new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeOne('/etc/systemd/system/x.service.d/10.conf', '[Unit]\n…');
/// ```
///
/// # Errors
/// The folder could not be made,
/// or the write or the rename failed.
pub fn write_one(
    path: &Path,
    text: &str,
) -> Result<(), WriteBootUnitsFailure> {
    let folder: &Path = match path.parent() {
        Some(folder) => folder,
        None => Path::new("/"),
    };
    if let Err(error) = std::fs::create_dir_all(folder) {
        return Err(WriteBootUnitsFailure::Unwritable {
            path: path.to_path_buf(),
            reason: error.to_string(),
        });
    }
    let writing: PathBuf = beside(path, "writing");
    let mut written: std::io::Result<()> = write_plain_file(writing.as_path(), text.as_bytes());
    if written.is_ok() {
        written = std::fs::set_permissions(
            writing.as_path(),
            std::fs::Permissions::from_mode(UNIT_FILE_MODE),
        );
    }
    if written.is_ok() {
        written = std::fs::rename(writing.as_path(), path);
    }
    if let Err(error) = written {
        let _removed: std::io::Result<()> = std::fs::remove_file(writing.as_path());
        return Err(WriteBootUnitsFailure::Unwritable {
            path: path.to_path_buf(),
            reason: error.to_string(),
        });
    }
    return Ok(());
}

/// What:
///  A path beside one file,
///  under a name that says what the file is for.
/// Why:
///  the writing name stands in the file's own folder,
///  so the rename stays inside one filesystem and is atomic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = beside('/etc/systemd/system/x.service', 'writing'); // '/etc/systemd/system/x.service.writing'
/// ```
fn beside(
    path: &Path,
    suffix: &str,
) -> PathBuf {
    let mut name: std::ffi::OsString = match path.file_name() {
        Some(name) => name.to_os_string(),
        None => std::ffi::OsString::new(),
    };
    name.push(".");
    name.push(suffix);
    return path.with_file_name(name);
}
