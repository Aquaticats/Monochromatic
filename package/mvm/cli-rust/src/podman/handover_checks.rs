//! What:
//!     Decides which plain create forms this program answers and which hand over to Node.
//! Why:
//!     The lock search and sweep check keep hand-over decisions apart from the create steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/podman/default-image.ts and backend/run-owned-machines.ts
//! ```

/// Import the provider-record readers the sweep check uses.
/// What:
///     `provider_records_dir_for` finds the record folder,
///     `sweep_line_waits_for` spots a pending sweep line,
///     `records_in` reads the plain records,
///     `computer_mark` names this computer,
///     and `owner_is_alive` checks a recorded owner.
///     Their sibling is the listing's shared record reader.
/// Why:
///     Today's create runs the sweep before the backend create,
///     so any sweep work or uncertain record is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepEndedRunMachines } from './backend/run-owned-machines.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::{
    computer_mark,
    owner_is_alive,
    provider_records_dir_for,
    records_in,
    sweep_line_waits_for,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     A Podman create reads its lock root and records from who asked and writes its note to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the logger info line.
/// What:
///     `write_info_line_for` prints one timestamped info line to the caller's output.
///     Its sibling is today's logger.
/// Why:
///     The no-lock image choice prints today's info line before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`[info] [${new Date().toISOString()}] ${tags} ${message}`);
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::write_info_line_for;

/// Import the filesystem metadata call the lock search uses.
/// What:
///     `std::fs` reads whether the lock file stands.
///     Its sibling `std::path` names it.
/// Why:
///     A found lock changes the default image choice and hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the error kind that reports an absent lock file.
/// What:
///     `ErrorKind::NotFound` marks a missing path and `NotADirectory` a path behind a file.
///     Their sibling `PermissionDenied` is an unreadable path.
/// Why:
///     Absence continues the walk and any other error hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use std::io::ErrorKind;
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The lock search joins each ancestor with the lock file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Environment variable overriding the folder the lock search starts from,
/// copied from `DEV_TOOLS_LOCK_ROOT_ENV` in `package/mvm/cli/src/dev-tools-image.ts:35`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_LOCK_ROOT_ENV = 'MVM_DEV_TOOLS_LOCK_ROOT';
/// ```
const DEV_TOOLS_LOCK_ROOT_ENV: &str = "MVM_DEV_TOOLS_LOCK_ROOT";

/// The lock file whose presence sends the default image choice to today's program,
/// copied from `TOOLCHAIN_LOCK_FILE_NAME` in `package/mvm/cli/src/backend/run-commit/run-commit-work-needs.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';
/// ```
const TOOLCHAIN_LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// Plain Ubuntu image a container is created from when no dev-tools image is chosen,
/// copied from `PODMAN_BASE_IMAGE` in `package/mvm/cli/src/backend/podman/config.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_BASE_IMAGE = 'docker.io/library/ubuntu:26.04';
/// ```
const PODMAN_BASE_IMAGE: &str = "docker.io/library/ubuntu:26.04";

/// The line today's program logs when no lock file is found,
/// copied from `NO_LOCK_PODMAN_IMAGE_NOTE` in `package/mvm/cli/src/backend/podman/default-image.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_LOCK_PODMAN_IMAGE_NOTE = 'mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools';
/// ```
const NO_LOCK_PODMAN_IMAGE_NOTE: &str = "mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools";

/// Provider word whose records the sweep check reads,
/// copied from `podman` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_PROVIDER = 'podman';
/// ```
const PODMAN_PROVIDER: &str = "podman";

/// Whether no `chromapm.lock.json` stands at or above the lock root.
/// What:
///     `fn no_lock_root() -> Option<bool>` resolves `MVM_DEV_TOOLS_LOCK_ROOT` or the working folder,
///     walks its ancestors checking for the lock file,
///     and answers whether none stands or nothing when the probe cannot tell.
///     Its sibling is today's `devToolsLockRoot` and `lockRootOf`.
/// Why:
///     A lock above the folder chooses a dev-tools image by another question,
///     so this step hands over;
///     a proved absence prints today's note and uses the plain image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function noLockRoot() { const override = process.env.MVM_DEV_TOOLS_LOCK_ROOT ?? ''; const start = resolve(override === '' ? process.cwd() : override); for (let current = start; ; current = dirname(current)) { if (await pathExists(join(current, 'chromapm.lock.json'))) return false; if (dirname(current) === current) return true; } }
/// ```
fn no_lock_root(who: &WhoAsked) -> Option<bool> {
    let override_text: &str = who
        .environment_text(DEV_TOOLS_LOCK_ROOT_ENV)
        .unwrap_or_default();
    let start: PathBuf = if override_text.is_empty() {
        who.working_folder()?.to_path_buf()
    } else {
        let path: &Path = Path::new(override_text);
        let candidate: PathBuf = if path.is_absolute() {
            path.to_path_buf()
        } else {
            who.working_folder()?.join(path)
        };
        std::path::absolute(candidate).ok()?
    };
    let mut current: PathBuf = start;
    loop {
        let candidate: PathBuf = current.join(TOOLCHAIN_LOCK_FILE_NAME);
        match fs::metadata(candidate.as_path()) {
            Ok(_) => return Some(false),
            Err(error)
                if error.kind() == ErrorKind::NotFound
                    || error.kind() == ErrorKind::NotADirectory => {}
            Err(_) => return Option::None,
        }
        let Some(parent) = current.parent() else {
            return Some(true);
        };
        if parent == current.as_path() {
            return Some(true);
        }
        current = parent.to_path_buf();
    }
}

/// Whether today's provider-record sweep would do nothing for this create.
/// What:
///     `fn sweep_is_plain() -> bool` checks the record folder and pending lines,
///     reads plain records and this computer's mark,
///     and answers false when a waiting line,
///     an ended owner,
///     or an uncertain read would make today's program print or start a worker.
///     Its sibling is `worktrees_for_listing` plus today's `sweepEndedRunMachines`.
/// Why:
///     A hand-over before Podman keeps the sweep's lines and worker the same as today's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sweepIsPlain() { const dir = providerRecordsDir(); if (!dir) return false; if (await sweepLineWaitsFor(dir, 'podman') !== false) return false; const records = await recordsIn(dir); if (!records) return false; const mark = await computerMark(); if (!mark) return false; for (const r of records) if (r.provider === 'podman' && r.runOwned && (r.computer ?? '') === mark && !(await ownerIsAlive(r))) return false; return true; }
/// ```
pub(crate) fn sweep_is_plain(who: &WhoAsked) -> bool {
    let Some(records_dir) = provider_records_dir_for(who) else {
        return false;
    };
    if sweep_line_waits_for(records_dir.as_path(), PODMAN_PROVIDER) != Some(false) {
        return false;
    }
    let Some(records) = records_in(records_dir.as_path()) else {
        return false;
    };
    let Some(mark) = computer_mark() else {
        return false;
    };
    for record in records.iter() {
        if record.provider != PODMAN_PROVIDER || record.owner.is_none() {
            continue;
        }
        if record.computer.as_deref().unwrap_or("") != mark.as_str() {
            continue;
        }
        if owner_is_alive(record) != Some(true) {
            return false;
        }
    }
    return true;
}

/// Read the plain image choice or ask for a hand-over.
/// What:
///     `fn plain_image_of(image: Option<&str>) -> Option<&'static str>` answers the plain base image
///     for no image name,
///     `ubuntu`,
///     empty text and `ubuntu-plain`,
///     and nothing when another image name is given or a lock file decides the default image.
///     Its sibling is today's `podmanImageNamed` and `ensureDefaultPodmanImage`.
/// Why:
///     Images other than the plain one and a lock's dev-tools choice are handed over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function plainImageOf(image) { if (image === undefined || image === '' || image === 'ubuntu') { if (!await noLockRoot()) return undefined; info(NO_LOCK_NOTE); return PODMAN_BASE_IMAGE; } if (image === 'ubuntu-plain') return PODMAN_BASE_IMAGE; return undefined; }
/// ```
pub(crate) fn plain_image_of(
    who: &WhoAsked,
    image: Option<&str>,
) -> Option<&'static str> {
    match image {
        Option::None | Some("") | Some("ubuntu") => {
            match no_lock_root(who) {
                Some(true) => {}
                _ => return Option::None,
            }
            write_info_line_for(
                who,
                "[ensureDefaultPodmanImage]",
                String::from(NO_LOCK_PODMAN_IMAGE_NOTE),
            );
            // What: the plain Ubuntu base image reference.
            // Why:  today's no-lock choice uses this exact reference.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return PODMAN_BASE_IMAGE;
            // ```
            return Some(PODMAN_BASE_IMAGE);
        }
        Some("ubuntu-plain") => return Some(PODMAN_BASE_IMAGE),
        _ => return Option::None,
    }
}
