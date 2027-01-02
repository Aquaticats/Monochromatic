//! What:
//!     Answers `mvm --backend beam leftovers` from Beam's machine and template listings,
//!     this host's `vms` folders and the stored-image age rules,
//!     printing today's lines and status without starting Node,
//!     and removing nothing.
//! Why:
//!     The reader learns what Beam and this host keep and which command removes each entry,
//!     with every address and identifier kept out of today's lines by the shared Beam runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/destroy-and-list.ts: beamLeftovers,
//! // package/mvm/cli/src/backend/cloud-machine-folder.ts, vm-folder.ts, leftover-removal.ts and stored-cloud-images
//! ```

/// What:
///     `beam_leftovers_templates` reads Beam's template listing,
///     its stored-image digest,
///     age and expiry words.
/// Why:
///     The template reading lives beside this file so the answer file stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { templateRecords, storedImageOf, isExpired, storedImageAgeWords } from './beam/templates.ts';
/// ```
#[path = "beam_leftovers_templates.rs"]
mod beam_leftovers_templates;

/// Import JavaScript's string sort order.
/// What:
///     `sort_javascript_order` sorts names in UTF-16 code-unit order,
/// as `Array.prototype.sort` does.
///     Its sibling is Rust's `str` byte order,
/// which differs for characters outside the basic plane.
/// Why:
///     The host folder names print in the order today's program sorts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folders.toSorted();
/// ```
use monochromatic_javascript_text::sort_javascript_order;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The leftovers listing reads the caller's home,
/// records and Beam environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem calls that read this host's `vms` folders.
/// What:
///     `std::fs` reads folders and file metadata.
///     Its sibling `std::path` names the paths being read.
/// Why:
///     The leftovers folder list reads the `vms` directory and each candidate folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, access } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the error kinds that mean an absent path.
/// What:
///     `ErrorKind::NotFound` names a missing path and `NotADirectory` a parent that is a file.
///     Their sibling `PermissionDenied` is a path this process may not read.
/// Why:
///     Today's program treats only the absent kinds as nothing there and hands over on other failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path parts.
/// Why:
///     The machine folders and `vms` directory are joined and read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the configured Beam command helpers and listing deadline.
/// What:
///     `parse_beam_command` reads the variable once,
///     `run_with` runs one call with a deadline,
///     and `list_timeout_ms()` is today's sixty-second bound.
///     Their sibling is today's `runBeam` and `beamCommand`.
/// Why:
///     Beam's two questions use the same runner,
/// masking and deadline as the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam-command-runner.ts';
/// ```
use crate::beam::beam_list_command::{
    list_timeout_ms,
    parse_beam_command,
    run_with,
};
/// Import the verbosity checks shared with the listing.
/// What:
///     `names_host` and `names_verbose` spot calls that hand over.
///     Its sibling is the logger destination check.
/// Why:
///     A verbose or host call goes to today's program before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed words before `--`.
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the machine listing reader and Beam's failure wording.
/// What:
///     `machines_from_list_answer` reads owned machines or a failure,
///     `ListFailure` carries the failure kind.
///     Their sibling is the template reader in the submodule.
/// Why:
///     The machine names drop out of the leftover folder list,
/// and a failed listing prints today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    machines_from_list_answer,
};
/// Import the listing row type and its prefix.
/// What:
///     `Machine` is one machine and `VM_PREFIX` is `mvm-`.
///     Their sibling is the template reader in the submodule.
/// Why:
///     The machine names drop out of the leftover folder list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamMachine } from './backend/beam/records.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import one Beam call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the parsed template list built from it.
/// Why:
///     Both of Beam's answers are read through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the shared provider-record sweep checks.
/// What:
///     `worktrees_for_listing` checks the record folder,
/// a waiting sweep line,
///     plain records and ended owners and answers nothing when today's program must run.
///     Its sibling is the worktree map a listing prints,
/// which leftovers never reads.
/// Why:
///     Every command but destroy runs the ended-run sweep before its own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepEndedRunMachines } from './backend/run-owned-machines.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

/// Import the home folder reader and the two host paths.
/// What:
///     `home_folder` answers HOME as a path,
///     `vms_folder` builds the `vms` directory and `machine_folder` one machine's folder.
///     Their sibling is today's `homedir` and `machineFolder`.
/// Why:
///     Leftover folder names and lines name the same paths today's program names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineFolder, VMS_DIR } from './vm-folder.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    home_folder_for,
    machine_folder,
    vms_folder,
};

/// Import today's failure answer shape.
/// What:
///     `refused` answers exit status one with `mvm: ` and the message on standard error.
///     Its sibling is the answered leftovers lines with status zero.
/// Why:
///     A failed Beam listing prints today's refusal and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reportCliFailure prints `mvm: ${message}` and exits 1.
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether a call was answered or is handed over.
///     Its sibling is the answer type of every other backend command.
/// Why:
///     The dispatcher prints the streams and status this file answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the wall clock reading in milliseconds since 1970.
/// What:
///     `system_clock_ms` reads `SystemTime::now()` as today's `Date.now()` milliseconds.
///     Its sibling is the spot-machine log's test clock.
/// Why:
///     Template ages and expiry are judged at the moment the leftovers listing runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nowMs = Date.now();
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the template reader and stored-image rules from the submodule.
/// What:
///     `template_records` reads Beam's template listing,
///     `stored_image_of` reads one record's digest and made-at time,
///     `is_expired` and `stored_image_age_words` judge and word its age,
///     and `StoredImage` holds those facts.
///     Their sibling is the machine listing reader above.
/// Why:
///     Every template row prints one line from these facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { storedImageAgeWords, storedImagesAt } from './backend/stored-cloud-images/index.ts';
/// ```
use self::beam_leftovers_templates::{
    StoredImage,
    is_expired,
    stored_image_age_words,
    stored_image_of,
    template_records,
};

/// Provider word the ended-run sweep belongs to,
/// the backend kind word `beam` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const provider = 'beam';
/// ```
const BEAM_PROVIDER: &str = "beam";

/// File names whose presence makes a folder a local machine's,
/// copied from `MACHINE_RECORD_FILES` in `package/mvm/cli/src/vm-folder.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_RECORD_FILES = ['disk.qcow2', 'domain.xml', 'image', 'meta.json'];
/// ```
const MACHINE_RECORD_FILES: [&str; 4] = ["disk.qcow2", "domain.xml", "image", "meta.json"];

/// Whether an error kind is one today's program treats as an absent path.
/// What:
///     `fn is_absent(kind: ErrorKind) -> bool` answers true for `NotFound` and `NotADirectory`.
///     Its sibling is today's `isAbsentPathError`.
/// Why:
///     Only absent folders are read as "nothing there";
/// another error is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsentPathError = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
fn is_absent(kind: ErrorKind) -> bool {
    return kind == ErrorKind::NotFound || kind == ErrorKind::NotADirectory;
}

/// Whether an existing folder holds none of a local machine's record files.
/// What:
///     `fn folder_is_leftover(folder: &Path) -> Option<bool>` answers `Some(true)` when the folder
///     exists and holds none of `MACHINE_RECORD_FILES`,
/// `Some(false)` when it is absent or holds one,
///     and nothing when the read fails in a way today's program would throw.
///     Its sibling is today's `folderState` check in `cloud-machine-folder.ts`.
/// Why:
///     A folder holding a local machine's records belongs to libvirt and is not a leftover here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderIsLeftover(folder) { if (!(await pathExists(folder))) return false; return !(await folderHoldsMachineRecords({ folder })); }
/// ```
fn folder_is_leftover(folder: &Path) -> Option<bool> {
    // What: whether anything exists at the folder's path.
    // Why:  a missing folder is no leftover and is not read.
    match fs::metadata(folder) {
        Ok(_) => {}
        Err(error) if is_absent(error.kind()) => return Some(false),
        Err(_) => return None,
    }
    // What: the folder's entries, or today's absent answer.
    // Why:  one entry named as a machine record file makes this a local machine's folder.
    let entries = match fs::read_dir(folder) {
        Ok(found) => found,
        Err(error) if is_absent(error.kind()) => return Some(false),
        Err(_) => return None,
    };
    for entry in entries {
        // What: one directory entry, or nothing when the read failed.
        // Why:  a failed read hands the call over.
        let item = match entry {
            Ok(found) => found,
            Err(_) => return None,
        };
        // What: the entry's file name as text.
        // Why:  today's check compares names against the record file list.
        let name = item.file_name();
        let text = name.to_string_lossy();
        if MACHINE_RECORD_FILES.contains(&text.as_ref()) {
            return Some(false);
        }
    }
    return Some(true);
}

/// Name the folders under the `vms` directory that no listed machine accounts for.
/// What:
///     `fn leftover_folders(home: &Path, machines: &[String]) -> Option<Vec<String>>` reads
///     the `vms` folders sorted as JavaScript sorts them,
///     drops names a machine carries and folders holding local machine records,
///     and answers nothing when a read fails in a way today's program would throw.
///     Its sibling is today's `cloudLeftoverNames`.
/// Why:
///     Each returned name prints one machine-folder leftover line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function leftoverFolders(home, machines) { const folders = await machineFolderNames(); const unaccounted = namesWithNoMachine({ folders, machines }); return (await Promise.all(unaccounted.map(...))).filter((e) => e.state === 'left-over').map((e) => e.name); }
/// ```
fn leftover_folders(
    home: &Path,
    machines: &[String],
) -> Option<Vec<String>> {
    // What: the entries of the `vms` directory, or none when it is absent.
    // Why:  a host with no vms folder keeps no leftover folder.
    let entries = match fs::read_dir(vms_folder(home).as_path()) {
        Ok(found) => found,
        Err(error) if is_absent(error.kind()) => return Some(Vec::new()),
        Err(_) => return None,
    };
    // What: the names of the folders that stand under `vms`.
    // Why:  only folders can hold a leftover.
    let mut folders: Vec<String> = Vec::new();
    for entry in entries {
        // What: one directory entry of `vms`.
        // Why:  its kind decides whether the name is a folder.
        let item = match entry {
            Ok(found) => found,
            Err(_) => return None,
        };
        // What: whether the entry is a directory, without following a link.
        // Why:  today's `Dirent.isDirectory` counts only real folders.
        let kind = match item.file_type() {
            Ok(found) => found,
            Err(_) => return None,
        };
        if !kind.is_dir() {
            continue;
        }
        folders.push(item.file_name().to_string_lossy().into_owned());
    }
    sort_javascript_order(folders.as_mut_slice());
    // What: the folder names no listed machine accounts for.
    // Why:  each of those is checked for local machine records.
    let mut leftover: Vec<String> = Vec::new();
    for name in folders {
        if machines.contains(&name) {
            continue;
        }
        // What: whether this unaccounted folder is a leftover this host kept.
        // Why:  a local machine's folder and an absent one are not named.
        let folder: PathBuf = machine_folder(home, name.as_str());
        match folder_is_leftover(folder.as_path()) {
            Some(true) => leftover.push(name),
            Some(false) => {}
            None => return None,
        }
    }
    return Some(leftover);
}

/// Answer a `leftovers` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(raw_words: &[String], who: &WhoAsked) -> SizesAnswer` hands over a verbose or host call
///     and any call whose provider records need today's sweep,
///     runs Beam's machine listing then the host folder check then Beam's template listing,
///     and prints today's leftover lines and status without removing anything.
///     Its sibling is today's `beamLeftovers` called by the command line's `leftovers` branch.
/// Why:
///     `command_line_answer` prints this answer's streams and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamLeftovers(rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: whether the call asks for verbose failure output or names a host alias.
    // Why:  today's program words those calls itself, so this hands over before anything runs.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: the sweep checks every command but destroy runs before its own work.
    // Why:  an ended owner or waiting sweep line starts a worker in today's program.
    if worktrees_for_listing_for(who, BEAM_PROVIDER).is_none() {
        return SizesAnswer::HandOver;
    }
    // What: the home folder the `vms` directory stands under.
    // Why:  an unknown home folder is handed over.
    let Some(home) = home_folder_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the configured Beam command, once for both questions.
    // Why:  a malformed variable is today's configuration refusal, handed over.
    let Some(command) = parse_beam_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: Beam's machine listing answer, or a hand-over on a start failure.
    // Why:  the listing names decide which host folders are accounted for.
    let machine_answer: ProgramAnswer =
        match run_with(who, &command, &["vm", "list"], list_timeout_ms(who)) {
            Ok(found) => found,
            Err(_) => return SizesAnswer::HandOver,
        };
    // What: readable owned machines, or today's listing failure.
    // Why:  a failed or incomplete machine listing stops the command with today's sentence.
    let machines: Vec<Machine> = match machines_from_list_answer(&machine_answer) {
        Ok(found) => found,
        Err(ListFailure::Failed {
            message,
        }) => return refused(message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => return refused(summary),
    };
    // What: the unprefixed names of those machines.
    // Why:  a host folder under one of these names belongs to a listed machine.
    let mut machine_names: Vec<String> = Vec::with_capacity(machines.len());
    for machine in machines {
        machine_names.push(
            machine
                .full_name
                .strip_prefix(VM_PREFIX)
                .unwrap_or(machine.full_name.as_str())
                .to_owned(),
        );
    }
    // What: the host folders no listed machine accounts for.
    // Why:  each prints one machine-folder leftover line.
    let Some(folders) = leftover_folders(home.as_path(), machine_names.as_slice()) else {
        return SizesAnswer::HandOver;
    };
    // What: the moment template ages and expiry are judged at.
    // Why:  today's program reads the clock before it asks Beam for the templates.
    let now_ms: f64 = system_clock_ms() as f64;
    // What: Beam's template listing answer, or a hand-over on a start failure.
    // Why:  every template record prints one leftover line.
    let template_answer: ProgramAnswer = match run_with(
        who,
        &command,
        &["vm", "template", "list"],
        list_timeout_ms(who),
    ) {
        Ok(found) => found,
        Err(_) => return SizesAnswer::HandOver,
    };
    // What: every template record, or today's failure sentence.
    // Why:  one unreadable template row fails the whole command.
    let records = match template_records(&template_answer) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    // What: each template record's stored-image facts.
    // Why:  the lines print each image's digest, age and expiry.
    let images: Vec<StoredImage> = records.iter().map(stored_image_of).collect();
    // What: the names of the dev-tools templates the lifetime rules count as expired.
    // Why:  an expired line names the next create or update as its remover.
    let mut expired_names: Vec<String> = Vec::new();
    for image in images.iter() {
        if is_expired(image, now_ms) {
            expired_names.push(image.name.clone());
        }
    }
    // What: every line to print, folders first and templates after.
    // Why:  today's order prints host folders before Beam templates.
    let mut lines: Vec<String> = Vec::new();
    for name in folders {
        lines.push(format!(
            "{name}  {}; remove it with `mvm --backend beam destroy {name}`",
            machine_folder(home.as_path(), name.as_str()).display()
        ));
    }
    for (record, image) in records.iter().zip(images.iter()) {
        // What: how old this stored image is at the listing moment.
        // Why:  both template kinds print their age in the same words.
        let age: String = stored_image_age_words(image, now_ms);
        if image.made_by_mvm {
            // What: the sentence naming an expired dev-tools template's coming removal.
            // Why:  today's line adds it only while the lifetime rules count the template expired.
            let expired_clause: &str = if expired_names.contains(&image.name) {
                "; expired: the next create or `mvm update` removes it"
            } else {
                ""
            };
            lines.push(format!(
                "stored dev-tools template {} (digest {}, {age}{expired_clause}); remove it with `mvm --backend beam remove-image {}`",
                record.name, image.digest, record.name
            ));
        } else {
            lines.push(format!(
                "run-commit template {} (a Beam template, a warm cache and not a machine, {age}); remove it with `mvm --backend beam remove-template {}`",
                record.name, record.name
            ));
        }
    }
    if lines.is_empty() {
        return SizesAnswer::Answered {
            stdout: String::from(
                "no folder stands under the vms directory without a machine behind it\n",
            ),
            stderr: String::new(),
            status: 0,
        };
    }
    // What: today's closing line after every leftover line.
    // Why:  the reader is told the listing removed nothing.
    lines.push(String::from("nothing here was removed"));
    // What: every line joined with newlines and a trailing newline.
    // Why:  the dispatcher prints this text on standard output as today's console.log writes it.
    let mut stdout: String = String::new();
    for line in lines {
        stdout.push_str(line.as_str());
        stdout.push('\n');
    }
    return SizesAnswer::Answered {
        stdout,
        stderr: String::new(),
        status: 0,
    };
}
