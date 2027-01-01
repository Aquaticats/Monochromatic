//! What:
//!     Answers `mvm --backend libvirt destroy <name>` and its hidden `rm` alias
//!     without starting Node,
//!     printing today's info lines,
//!     refusal sentences and exit status,
//!     and removing the same definition,
//!     storage,
//!     folder,
//!     backing links and provider record as today's program.
//! Why:
//!     The destroy of one named libvirt machine is today's fixed order:
//!     check the word and `--by`,
//!     refuse a kept run-commit template name unless a machine or folder stands,
//!     ask once whether the session daemon answers
//!     (`package/mvm/cli/src/destroy.ts:394-423` and `virsh.ts:238-272`),
//!     force-stop the domain with `virsh destroy mvm-<name>` (`destroy.ts:173`),
//!     read `virsh domstate mvm-<name>` only if that failed (`:182-189`),
//!     run `virsh undefine mvm-<name> --remove-all-storage` (`:203-207`),
//!     read `virsh list --all --name` only if the undefine failed (`:64-79, 221-226`),
//!     remove the folder under `~/.local/share/mvm/vms/<name>` (`vm-folder.ts:283-315`),
//!     remove hidden `.template.<name>.backing.qcow2` links (`run-commit-templates.ts:486-522`),
//!     and remove a valid libvirt provider record after the destroy returns
//!     (`package/mvm/cli/src/backend/end-with-process.ts:295-305`).
//!     Base images and visible templates are never removed.
//!     A rerun of a stopped destroy finishes the remaining steps because each
//!     step is idempotent:
//!     a shut-off domain's failed stop leads to domstate
//!     `shut off`,
//!     a missing definition's failed undefine leads to the listing
//!     omitting it,
//!     and a missing folder is ignored.
//!     `--all`,
//!     `--prefix`,
//!     `--verbose`,
//!     a host alias and a malformed virsh command variable are handed over before
//!     libvirt is asked to change anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/destroy-command.ts, destroy.ts, destroy-errors.ts and vm-folder.ts
//! ```

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word and the `--all` and `--by` options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::gcloud_sizes_settings::SizesAnswer;

/// Import the two hand-over checks shared with every backend's listing and destroy.
/// What:
///     `names_verbose` and `names_host` tell whether today's program would print a verbose failure or refuse a host alias.
///     Their sibling is the libvirt destroy caller that hands over.
/// Why:
///     Those calls hand over before anything starts or prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostAliasForKind } from './backend/host-backend-kind.ts';
/// ```
use crate::beam_list_command::{
    names_host,
    names_verbose,
};

/// Import the plain-logger check and home and machine-folder path helpers.
/// What:
///     `logging_differs_from_plain` spots another logger level or destination,
///     `home_folder` reads HOME,
///     `machine_folder` joins the vms folder under it,
///     and `folder_stands` probes whether a folder exists without treating another error as absence.
///     Their sibling is today's logger and `machineFolder`.
/// Why:
///     These decide the plain case and build the folder named in today's failure sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineFolder } from './vm-folder.ts';
/// ```
use crate::destroy_checks::{
    folder_stands,
    home_folder,
    logging_differs_from_plain,
    machine_folder,
};

/// Import the today's info line writer and refusal builder.
/// What:
///     `say_info_line` writes one timed line tagged with the destroy scope,
///     and `refused` answers exit status one with one `mvm: ` line on standard error.
///     Their sibling is the answered destroy with status zero.
/// Why:
///     Every printed byte outside the clock reading matches today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::destroy_text::{
    refused,
    say_info_line,
};

/// Import the failure sentences and refusal words of a libvirt destroy.
/// What:
///     `invalid_name_message`,
/// `by_id_refusal`,
/// `template_refusal` and `no_vm_message` word refusals before or after libvirt calls,
///     and the five step-failure builders word a destroy that stopped part-way.
///     Their sibling is the destroy flow below.
/// Why:
///     Every refusal and stopped step keeps today's exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StopFailedError, UndefineFailedError, DestructionUnknownError, StorageLeftError, FolderLeftError } from './destroy-errors.ts';
/// ```
use crate::libvirt_destroy_texts::{
    by_id_refusal,
    destruction_unknown_message,
    folder_left_message,
    invalid_name_message,
    no_vm_message,
    stop_failed_message,
    storage_left_message,
    template_refusal,
    undefine_failed_message,
};

/// Import one destroy virsh call's runner and answer kinds.
/// What:
///     `run_virsh` runs one call with today's words and deadline,
///     `probe_daemon` asks whether the session daemon answers,
///     `tool_for_destroy` chooses virsh,
///     `failed_call_message` words a failed listing,
///     and `CallOutcome`,
/// `ProbeOutcome` and `FailedStep` carry their answers.
///     Their sibling is today's `virshAnswer` and `libvirtTools`.
/// Why:
///     The destroy's calls,
/// deadlines and failures all share this one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virshAnswer, destroyVmAnswer } from './virsh.ts';
/// ```
use crate::libvirt_destroy_virsh::{
    CallOutcome,
    FailedStep,
    ProbeOutcome,
    failed_call_message,
    probe_daemon,
    run_virsh,
    tool_for_destroy,
};

/// Import the record-folder finder and the provider-record removal.
/// What:
///     `provider_records_dir` answers the trimmed override or the folder under HOME,
///     `record_wants_removal` decides whether the valid record is this backend's,
///     and `remove_record` unlinks it and its temporary files.
///     Their sibling is today's provider-record store.
/// Why:
///     The wrapper removes a valid libvirt record only after the destroy returns successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::provider_record_removal::{
    record_wants_removal,
    remove_record,
};
use crate::reading_provider_records::provider_records_dir;

/// Import the prefix mvm gives every libvirt domain name.
/// What:
///     `VM_PREFIX` is `mvm-`,
/// put before the caller's word in the domain name.
///     Its sibling is the unprefixed word the messages use.
/// Why:
///     The virsh calls name the prefixed domain while the sentences name the typed word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::beam_list_reading::VM_PREFIX;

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

/// Provider word this backend's provider record carries,
/// the backend kind word `libvirt` in `package/mvm/cli/src/backend/registry.ts:151`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBVIRT_PROVIDER = 'libvirt';
/// ```
const LIBVIRT_PROVIDER: &str = "libvirt";

/// State text today's `domainState` returns when libvirt cannot report a state,
/// copied from `STATE_UNKNOWN_TO_LIBVIRT` in `package/mvm/cli/src/guest-exec-status.ts:263`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_UNKNOWN_TO_LIBVIRT = 'unknown to libvirt';
/// ```
const STATE_UNKNOWN_TO_LIBVIRT: &str = "unknown to libvirt";

/// Domain states in which nothing of the machine still runs,
/// copied from `DOMAIN_STOPPED_STATES` in `package/mvm/cli/src/virsh.ts:488`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOMAIN_STOPPED_STATES = new Set(['crashed', 'shut off']);
/// ```
const DOMAIN_STOPPED_STATES: [&str; 2] = ["crashed", "shut off"];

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
fn templates_folder(home: &Path) -> PathBuf {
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
fn template_named(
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
fn list_vm_names(tool: &crate::libvirt_tool::VirshTool) -> Result<Vec<String>, ListingFailure> {
    // What: the listing call's own virsh words.
    // Why:  today's `listVms` asks for bare names of all domains.
    let args: [&str; 3] = ["list", "--all", "--name"];
    match run_virsh(tool, args.as_slice()) {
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
            return Err(ListingFailure::Message(failed_call_message(
                tool,
                args.as_slice(),
                &failure,
            )));
        }
        CallOutcome::Unresponsive {
            message,
        } => return Err(ListingFailure::Message(message)),
        CallOutcome::SessionUnavailable | CallOutcome::CannotStart => {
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
enum ListingFailure {
    /// Today's thrown error text for the failed listing.
    Message(String),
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
fn count_shared_files(dir: &Path) -> Result<u64, String> {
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
fn remove_folder_tree(folder: &Path) -> Result<(), String> {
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
fn remove_backing_links(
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

/// Answer a `destroy` or `rm` call on the libvirt backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches, raw_words)` reads the one name word,
///     refuses `--by id` and an invalid name before libvirt starts,
///     hands over `--all`,
///     `--prefix`,
///     host alias,
///     verbose or other logger and malformed command variables,
///     refuses a kept template name unless a machine or folder stands,
///     runs the stop,
///     definition removal,
///     failed listing,
///     folder removal,
///     backing-link removal,
///     storage-left refusal and record removal in today's order,
///     and answers today's streams and status.
///     Its sibling is today's `runDestroy` with `libvirtBackend.destroy` and `processOwnedBackend`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerLibvirtDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is handed over before libvirt starts.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether `--all` was written beside no name word.
    // Why:  today's destroyAll lists and removes every domain with its own messages.
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before libvirt starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  this module prints only the plain stdout info lines.
    if logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  `--by id` refuses and `--by name` runs the plain name reading.
    if let Some(reading) = matches.get_one::<String>("by") {
        if reading == "id" {
            return refused(by_id_refusal());
        }
        if reading != "name" {
            return SizesAnswer::HandOver;
        }
    }
    // What: today's refusal sentence for an invalid name, or nothing when it is valid.
    // Why:  an invalid name changes nothing and is refused before any template or libvirt read.
    if let Some(message) = invalid_name_message(name.as_str()) {
        return refused(message);
    }
    // What: the home folder holding the machine's files and templates.
    // Why:  an unknown home cannot name the folder in a failure sentence, so the call is handed over.
    let Some(home) = home_folder() else {
        return SizesAnswer::HandOver;
    };
    // What: the provider-record folder today's wrapper reads after the destroy.
    // Why:  an unresolvable folder is handed over before anything changes.
    let Some(records_dir) = provider_records_dir() else {
        return SizesAnswer::HandOver;
    };
    // What: the virsh command this destroy runs.
    // Why:  a malformed configured command variable is handed over before any libvirt call.
    let Some(tool) = tool_for_destroy() else {
        return SizesAnswer::HandOver;
    };
    // What: the folder holding this account's kept run-commit templates.
    // Why:  the template check reads it and the backing-link removal removes only this machine's links there.
    let templates_dir: PathBuf = templates_folder(home.as_path());
    // What: whether a visible template file carries this machine's name,
    // or nothing when the folder cannot be read.
    // Why:  an unreadable folder is handed over before anything changes.
    let Some(is_template) = template_named(templates_dir.as_path(), name.as_str()) else {
        return SizesAnswer::HandOver;
    };
    // What: the machine's own folder under the vms directory.
    // Why:  it is probed for presence and named in every failure sentence.
    let folder: PathBuf = machine_folder(home.as_path(), name.as_str());
    let folder_text: String = folder.display().to_string();
    // What: the disk path inside that folder.
    // Why:  the failure sentences name the disk libvirt may still point at.
    let disk_path: PathBuf = folder.join("disk.qcow2");
    let disk_text: String = disk_path.display().to_string();
    // What: whether the daemon question has already run for this call.
    // Why:  the template check asks it before printing and must not ask a second time.
    let mut probed: bool = false;
    if is_template {
        match probe_daemon(&tool) {
            ProbeOutcome::Answered => {}
            ProbeOutcome::Absent | ProbeOutcome::CannotStart => return SizesAnswer::HandOver,
            ProbeOutcome::Failed {
                message,
            } => return refused(message),
        }
        probed = true;
        let names = match list_vm_names(&tool) {
            Ok(found) => found,
            Err(ListingFailure::HandOver) => return SizesAnswer::HandOver,
            Err(ListingFailure::Message(message)) => return refused(message),
        };
        // What: whether the machine's folder is present, or nothing when the probe cannot decide.
        // Why:  today's template refusal needs both the listing omitting the name and no folder.
        let Some(folder_present) = folder_stands(folder.as_path()) else {
            return SizesAnswer::HandOver;
        };
        if !names.iter().any(|listed| return listed == name) && !folder_present {
            return refused(template_refusal(name.as_str()));
        }
    }
    // What: whether anything this host kept for the machine stands on disk.
    // Why:  a name neither defined nor on disk is refused,
    // while a folder left by an interrupted create still gets removed.
    let Some(held_on_disk) = folder_stands(folder.as_path()) else {
        return SizesAnswer::HandOver;
    };
    if !probed {
        match probe_daemon(&tool) {
            ProbeOutcome::Answered => {}
            ProbeOutcome::Absent | ProbeOutcome::CannotStart => return SizesAnswer::HandOver,
            ProbeOutcome::Failed {
                message,
            } => {
                say_info_line("destroy", format!("destroying VM {name}"));
                return refused(message);
            }
        }
    }
    // What: the full libvirt domain name every virsh call names.
    // Why:  libvirt knows the domain as `mvm-` plus the caller's word.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: what forcing the domain off answered.
    // Why:  a failure while libvirt still reports the domain up stops the destroy before its definition is touched.
    let stop_outcome: CallOutcome = run_virsh(&tool, &["destroy", full_name.as_str()]);
    // What: the failed force-stop, when it failed; nothing means it succeeded.
    // Why:  every later message quotes this step when it exists.
    let stop_failed_step: Option<FailedStep> = match stop_outcome {
        CallOutcome::SessionUnavailable | CallOutcome::CannotStart => {
            return SizesAnswer::HandOver;
        }
        CallOutcome::Unresponsive {
            message,
        } => {
            say_info_line("destroy", format!("destroying VM {name}"));
            return refused(message);
        }
        CallOutcome::Success {
            ..
        } => {
            say_info_line("destroy", format!("destroying VM {name}"));
            None
        }
        CallOutcome::Failed {
            command_line,
            failure,
        } => {
            say_info_line("destroy", format!("destroying VM {name}"));
            Some(FailedStep {
                command_line,
                failure,
            })
        }
    };
    // What: whether libvirt had a definition of this machine to remove.
    // Why:  a machine never defined but left with a folder is still removed without a "nothing to remove" error.
    let mut defined: bool = stop_failed_step.is_none();
    if let Some(step) = stop_failed_step.as_ref() {
        // What: what libvirt reports for the domain's state now.
        // Why:  a domain reported as stopped lets the destroy carry on to the undefine.
        let state: String = match run_virsh(&tool, &["domstate", full_name.as_str()]) {
            CallOutcome::Success {
                output,
                ..
            } => output,
            _ => String::from(STATE_UNKNOWN_TO_LIBVIRT),
        };
        let known: bool = state != STATE_UNKNOWN_TO_LIBVIRT;
        if known && !DOMAIN_STOPPED_STATES.contains(&state.as_str()) {
            return refused(stop_failed_message(
                disk_text.as_str(),
                folder_text.as_str(),
                name.as_str(),
                state.as_str(),
                step,
            ));
        }
        defined = known;
    }
    // What: the storage-left failure the undefine may have left, when the definition went anyway.
    // Why:  the folder is still removed first, then this failure is reported.
    let mut storage_left: Option<FailedStep> = None;
    // What: what removing the definition and its storage answered.
    // Why:  a failure is judged by the listing that follows it.
    let undefine_outcome: CallOutcome = run_virsh(
        &tool,
        &["undefine", full_name.as_str(), "--remove-all-storage"],
    );
    match undefine_outcome {
        CallOutcome::SessionUnavailable | CallOutcome::CannotStart => {
            return SizesAnswer::HandOver;
        }
        CallOutcome::Unresponsive {
            message,
        } => return refused(message),
        CallOutcome::Success {
            ..
        } => {
            defined = true;
        }
        CallOutcome::Failed {
            command_line,
            failure,
        } => {
            // What: the failed undefine step quoted in whichever failure ends this destroy.
            // Why:  both the still-defined and unknown failures name it.
            let step: FailedStep = FailedStep {
                command_line,
                failure,
            };
            match list_vm_names(&tool) {
                Err(ListingFailure::HandOver) => return SizesAnswer::HandOver,
                Err(ListingFailure::Message(listing_failure)) => {
                    return refused(destruction_unknown_message(
                        disk_text.as_str(),
                        folder_text.as_str(),
                        listing_failure.as_str(),
                        name.as_str(),
                        &step,
                    ));
                }
                Ok(still_defined) => {
                    if still_defined.iter().any(|listed| return listed == name) {
                        return refused(undefine_failed_message(
                            disk_text.as_str(),
                            folder_text.as_str(),
                            name.as_str(),
                            &step,
                            stop_failed_step.as_ref(),
                        ));
                    }
                    if defined {
                        storage_left = Some(step);
                    }
                }
            }
        }
    }
    if !defined {
        say_info_line(
            "destroy",
            format!("libvirt defines no machine named {name}"),
        );
    }
    if !defined && !held_on_disk {
        return refused(no_vm_message(name.as_str(), folder_text.as_str()));
    }
    // What: how many regular files the machine's shared folder held before removal.
    // Why:  the destroy reports them before taking the folder.
    let shared_files: u64 = match count_shared_files(folder.join("shared").as_path()) {
        Ok(found) => found,
        Err(cause_text) => {
            return refused(folder_left_message(
                cause_text.as_str(),
                folder_text.as_str(),
                name.as_str(),
                storage_left.as_ref(),
            ));
        }
    };
    if shared_files > 0 {
        let word: &str = if shared_files == 1 { "file" } else { "files" };
        say_info_line(
            "destroy",
            format!(
                "the shared folder of {name} held {shared_files} {word}, which a destroy takes with the machine; pull a file you want to keep before destroying"
            ),
        );
    }
    if let Err(cause_text) = remove_folder_tree(folder.as_path()) {
        return refused(folder_left_message(
            cause_text.as_str(),
            folder_text.as_str(),
            name.as_str(),
            storage_left.as_ref(),
        ));
    }
    if let Err(error_text) = remove_backing_links(templates_dir.as_path(), name.as_str()) {
        return refused(error_text);
    }
    if let Some(step) = storage_left.as_ref() {
        return refused(storage_left_message(
            disk_text.as_str(),
            folder_text.as_str(),
            name.as_str(),
            step,
        ));
    }
    say_info_line("destroy", format!("VM {name} destroyed"));
    if record_wants_removal(records_dir.as_path(), name.as_str(), LIBVIRT_PROVIDER)
        && let Err(error) = remove_record(records_dir.as_path(), name.as_str())
    {
        return refused(format!("{error}"));
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}
