//! What:
//!     Reads and removes the local files of one libvirt machine:
//!     its templates folder check,
//!     its machine listing for a failed undefine,
//!     its shared-file count,
//!     its folder removal and its hidden backing links.
//! Why:
//!     Today's destroy reads the same files,
//!     reports shared files before removing them and removes only this machine's
//!     backing links while leaving visible templates and base images alone
//!     (`package/mvm/cli/src/vm-folder.ts:176-315` and `run-commit-templates.ts:486-522`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/vm-folder.ts and backend/libvirt/run-commit-templates.ts
//! ```

/// Import the filesystem calls that read,
/// count and remove the machine's files.
/// What:
///     `std::fs` reads folders and files and removes entries.
///     Its sibling `std::path` builds and names paths.
/// Why:
///     The destroy reads templates and machine files,
/// counts shared files and removes the folder and backing links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, rm } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the error kinds that distinguish absence from other filesystem failures.
/// What:
///     `ErrorKind::NotFound` names a missing path and `NotADirectory` a parent that is a file.
///     Their sibling `PermissionDenied` names a path this process may not touch.
/// Why:
///     Today's program treats only absent paths as nothing there and reports every other failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path parts or walk folders.
/// Why:
///     The machine folder,
/// disk,
/// shared folder and templates folder are joined and read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the prefix mvm gives every libvirt domain name.
/// What:
///     `VM_PREFIX` is `mvm-`,
/// put before the caller's word in the domain name.
///     Its sibling is the unprefixed word the messages use.
/// Why:
///     The listing strips this prefix from each line it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Import the chosen virsh tool and one virsh call's outcome.
/// What:
///     `VirshTool` holds the executable and leading arguments,
///     `run_virsh` runs one listing with today's deadline,
///     `failed_call_message` words a failed listing,
///     and `CallOutcome` carries the answer kinds.
///     Their sibling is today's `listVms` and `virsh`.
/// Why:
///     The failed-undefine listing and template check run through the same virsh runner as destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virsh } from './virsh.ts';
/// ```
use crate::libvirt::running_virsh_for_libvirt::{
    CallOutcome,
    failed_call_message,
    run_virsh,
};

/// Import the chosen virsh tool's command words.
/// What:
///     `VirshTool` holds the executable and leading arguments of virsh.
///     Its sibling is today's `ToolCommand`.
/// Why:
///     The listing runs the same chosen command as every destroy call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ToolCommand } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::VirshTool;

/// Path parts of one machine's templates folder under HOME,
/// from `DATA_DIR` and `LOCAL_RUN_COMMIT_TEMPLATES_FOLDER_NAME`
/// in `package/mvm/cli/src/config.ts:25` and `run-commit-templates.ts:34`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPLATE_FOLDER_PARTS = ['.local', 'share', 'mvm', 'run-commit'];
/// ```
const TEMPLATE_FOLDER_PARTS: [&str; 4] = [".local", "share", "mvm", "run-commit"];

/// The suffix a backing link of one machine ends with,
/// built as `run-commit-templates.ts:492` builds it.
/// What:
///     `fn backing_link_suffix` puts the machine's name between dots before `.backing.qcow2`.
///     Its sibling is the visible template file name `name.qcow2`,
/// which this never matches.
/// Why:
///     Destroy removes only the hidden links of this machine and never a template or base image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const suffix = `.${machineName}.backing.qcow2`;
/// ```
fn backing_link_suffix(machine_name: &str) -> String {
    return format!(".{machine_name}.backing.qcow2");
}

/// Build the path of this account's local run-commit templates folder under HOME.
/// What:
///     `fn templates_folder` joins `.local`,
///     `share`,
///     `mvm` and `run-commit` under the home folder.
///     Its sibling is today's `localRunCommitTemplatesDir`.
/// Why:
///     The template refusal check and backing-link removal read this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function templatesFolder(home: string): string { return join(home, '.local', 'share', 'mvm', 'run-commit'); }
/// ```
pub(crate) fn templates_folder(home: &Path) -> PathBuf {
    // What: the folder path being built piece by piece.
    // Why:  each constant part is pushed under the home folder.
    let mut folder: PathBuf = home.to_path_buf();
    for part in TEMPLATE_FOLDER_PARTS {
        folder.push(part);
    }
    return folder;
}

/// Whether one visible template file with this machine's name stands in the templates folder.
/// What:
///     `fn template_named` answers `Some(true)` when a non-hidden entry ends in `.qcow2` with this stem,
///     `Some(false)` when the folder is absent or holds none,
///     and nothing when the folder cannot be read for another reason.
///     Its sibling is today's `listLocalRunCommitTemplates`.
/// Why:
///     Today's destroy asks this before any libvirt call and refuses a template name unless a machine or folder stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function templateNamed(dir: string, name: string): Promise<boolean | undefined> { try { const entries = await readdir(dir); return entries.some((e) => !e.startsWith('.') && e.endsWith('.qcow2') && e.slice(0, -6) === name); } catch (error) { if (error.code === 'ENOENT') return false; throw error; } }
/// ```
pub(crate) fn template_named(
    dir: &Path,
    name: &str,
) -> Option<bool> {
    let entries = match fs::read_dir(dir) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Some(false),
        Err(_) => return None,
    };
    for entry in entries {
        let item = match entry {
            Ok(found) => found,
            Err(_) => return None,
        };
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if text.starts_with('.') || !text.ends_with(".qcow2") {
            continue;
        }
        let stem: &str = &text[..text.len() - ".qcow2".len()];
        if stem == name {
            return Some(true);
        }
    }
    return Some(false);
}

/// List the `mvm-` machine names libvirt reports with `virsh list --all --name`.
/// What:
///     `fn list_vm_names` runs the listing with today's words and strips `mvm-` from each line that begins with it.
///     Its sibling is today's `listVms`.
/// Why:
///     A failed undefine reads this listing to decide whether the definition still stands,
///     and a template name asks it whether a machine of that name exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listVms() { const output = await virsh({ args: ['list', '--all', '--name'] }); return output.split('\n').filter((line) => line.startsWith('mvm-')).map((line) => line.slice(4)); }
/// ```
pub(crate) fn list_vm_names(
    who: &monochromatic_who_asked_for_a_command::WhoAsked,
    tool: &VirshTool,
) -> Result<Vec<String>, ListingFailure> {
    // What: the listing call's own virsh words.
    // Why:  today's `listVms` asks for bare names of all domains.
    let args: [&str; 3] = ["list", "--all", "--name"];
    match run_virsh(who, tool, args.as_slice()) {
        CallOutcome::Success {
            output,
            ..
        } => {
            // What: the owned unprefixed names collected from the answer's lines.
            // Why:  the caller compares them with the typed word.
            let mut names: Vec<String> = Vec::new();
            for line in output.split('\n') {
                if let Some(rest) = line.strip_prefix(VM_PREFIX) {
                    names.push(rest.to_owned());
                }
            }
            return Ok(names);
        }
        CallOutcome::Failed {
            failure,
            ..
        } => {
            return Err(ListingFailure::Message {
                message: failed_call_message(tool, args.as_slice(), &failure),
            });
        }
        CallOutcome::Unresponsive {
            message,
        } => {
            return Err(ListingFailure::Message {
                message,
            });
        }
        CallOutcome::SessionUnavailable {
            ..
        }
        | CallOutcome::CannotStart => {
            return Err(ListingFailure::HandOver);
        }
    }
}

/// What listing the machines after a failed undefine or for a template name came to.
/// What:
///     `Ok` carries the names,
///     `Message` carries today's thrown error text,
///     and `HandOver` asks the caller to hand the whole destroy over.
///     Its sibling is `CallOutcome` for a single virsh call.
/// Why:
///     A listing failure is quoted inside `DestructionUnknownError`,
/// while a missing daemon must hand the call over before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingResult = { kind: 'ok'; names: string[] } | { kind: 'message'; message: string } | { kind: 'handOver' };
/// ```
pub(crate) enum ListingFailure {
    /// Today's thrown error text for the failed listing.
    Message {
        /// The text today's thrown error carries.
        message: String,
    },
    /// This program cannot start the missing daemon and hands the call over.
    HandOver,
}

/// Describe an operating-system failure the way Node reports it in `caughtValueText`.
/// What:
///     `fn node_error_text` maps the error's code to Node's `EACCES: permission denied` shape,
///     adds the syscall name and the single-quoted path.
///     Its sibling is today's `error.message` from `node:fs/promises`.
/// Why:
///     A folder-left failure quotes the operating system's answer under its label,
///     and both programs must print the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = `${error.code}: ${error.description}, ${syscall} '${path}'`;
/// ```
fn node_error_text(
    error: &std::io::Error,
    syscall: &str,
    path: &Path,
) -> String {
    // What: the symbolic and prose part Node prints for this errno.
    // Why:  Node's message starts with these words before the syscall and path.
    let coded: String = match error.raw_os_error() {
        Some(2) => String::from("ENOENT: no such file or directory"),
        Some(13) => String::from("EACCES: permission denied"),
        Some(1) => String::from("EPERM: operation not permitted"),
        Some(20) => String::from("ENOTDIR: not a directory"),
        Some(21) => String::from("EISDIR: illegal operation on a directory"),
        Some(39) => String::from("ENOTEMPTY: directory not empty"),
        Some(40) => String::from("ELOOP: too many symbolic links encountered"),
        _ => format!("{}", error),
    };
    return format!("{coded}, {syscall} '{}'", path.display());
}

/// Count the regular files in one machine's shared folder at any depth,
/// as today's `sharedFolderFileCount` does.
/// What:
///     `fn count_shared_files` walks the shared folder without following symlinks,
///     answers zero when it is absent,
///     and reports a read failure in Node's words.
///     Its sibling is today's `sharedFolderFileCount` in `vm-folder.ts:176-211`.
/// Why:
///     A destroy says how many shared files it takes before removing the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sharedFolderFileCount(folder) { try { return (await readdir(join(folder, 'shared'), { recursive: true, withFileTypes: true })).filter((e) => e.isFile()).length; } catch (error) { if (isAbsentPathError(error)) return 0; throw error; } }
/// ```
pub(crate) fn count_shared_files(dir: &Path) -> Result<u64, String> {
    let entries = match fs::read_dir(dir) {
        Ok(found) => found,
        Err(error)
            if error.kind() == ErrorKind::NotFound || error.kind() == ErrorKind::NotADirectory =>
        {
            return Ok(0);
        }
        Err(error) => return Err(node_error_text(&error, "scandir", dir)),
    };
    // What: the number of regular files seen so far.
    // Why:  nested folders add their own counts to this total.
    let mut count: u64 = 0;
    for entry in entries {
        let item = match entry {
            Ok(found) => found,
            Err(error) => return Err(node_error_text(&error, "scandir", dir)),
        };
        let path: PathBuf = item.path();
        let file_type = match item.file_type() {
            Ok(found) => found,
            Err(error) => return Err(node_error_text(&error, "lstat", path.as_path())),
        };
        if file_type.is_dir() {
            count += count_shared_files(path.as_path())?;
        } else if file_type.is_file() {
            count += 1;
        }
    }
    return Ok(count);
}

/// Remove one machine's folder and everything in it with Node's `rm` behavior.
/// What:
///     `fn remove_folder_tree` removes absent folders silently,
///     unlinks files and symlinks,
///     removes child folders first,
///     and reports a failing unlink,
///     scan or rmdir in Node's words.
///     Its sibling is today's `rm(folder, { force: true, recursive: true })`.
/// Why:
///     The folder holds the machine's disk,
///     metadata and shared files,
///     and a failure still leaves the locked part named by its OS answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeFolderTree(folder) { try { await rm(folder, { force: true, recursive: true }); } catch (error) { throw new FolderLeftError({ cause: error, folder }); } }
/// ```
pub(crate) fn remove_folder_tree(folder: &Path) -> Result<(), String> {
    let metadata = match fs::symlink_metadata(folder) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(node_error_text(&error, "lstat", folder)),
    };
    if !metadata.is_dir() {
        return match fs::remove_file(folder) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(node_error_text(&error, "unlink", folder)),
        };
    }
    let entries = match fs::read_dir(folder) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(node_error_text(&error, "scandir", folder)),
    };
    for entry in entries {
        let item = match entry {
            Ok(found) => found,
            Err(error) => return Err(node_error_text(&error, "scandir", folder)),
        };
        let path: PathBuf = item.path();
        let file_type = match item.file_type() {
            Ok(found) => found,
            Err(error) => return Err(node_error_text(&error, "lstat", path.as_path())),
        };
        if file_type.is_dir() {
            remove_folder_tree(path.as_path())?;
        } else {
            match fs::remove_file(path.as_path()) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(node_error_text(&error, "unlink", path.as_path())),
            }
        }
    }
    return match fs::remove_dir(folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(node_error_text(&error, "rmdir", folder)),
    };
}

/// Remove the hidden backing links one machine's overlay named,
/// as today's `removeLocalRunCommitBackingLinks` does.
/// What:
///     `fn remove_backing_links` reads the templates folder,
///     unlinks every entry ending `.name.backing.qcow2`,
///     ignores an absent folder and absent link,
///     and reports another failure in Node's words.
///     Its sibling is today's `removeLocalRunCommitBackingLinks` in `run-commit-templates.ts:486-522`.
/// Why:
///     The links are the machine's hold on its template;
///     visible templates and base images are never matched or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeBackingLinks(dir, machineName) { const suffix = `.${machineName}.backing.qcow2`; try { for (const entry of await readdir(dir)) { if (!entry.endsWith(suffix)) continue; await rm(join(dir, entry), { force: true }); } } catch (error) { if (error.code !== 'ENOENT') throw error; } }
/// ```
pub(crate) fn remove_backing_links(
    dir: &Path,
    machine_name: &str,
) -> Result<(), String> {
    // What: the ending this machine's hidden backing links share.
    // Why:  only entries ending this way belong to this machine.
    let suffix: String = backing_link_suffix(machine_name);
    let entries = match fs::read_dir(dir) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(node_error_text(&error, "scandir", dir)),
    };
    for entry in entries {
        let item = match entry {
            Ok(found) => found,
            Err(error) => return Err(node_error_text(&error, "scandir", dir)),
        };
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if !text.ends_with(suffix.as_str()) {
            continue;
        }
        let path: PathBuf = dir.join(file_name);
        match fs::remove_file(path.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(node_error_text(&error, "unlink", path.as_path())),
        }
    }
    return Ok(());
}
