//! What:
//! Finds the named network namespace the way Starship's netns module does.
//! Why:
//! Starship v1.28.0 `src/modules/netns.rs:12-17` runs `ip netns identify`,
//! trims its output and keeps a non-empty name.
//! That command walks `/var/run/netns` and matches the inode of
//! `/proc/self/ns/net` (iproute2 7.3.0 `ip/ipnetns.c:623-680`);
//! this reader walks those files itself so `start` starts no tool,
//! as the design requires.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readNetworkNamespaceName(machine: MachineThePromptRunsOn): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files,
/// folders and their metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// The namespace identity and the named namespace entries are files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, statSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs;

/// Import the Unix file metadata methods.
/// What:
/// `MetadataExt` adds Unix-only methods such as `.dev()` and `.ino()` to file metadata.
/// Why:
/// Network namespaces are identified by the device and inode of their nsfs file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// const s = statSync(path);
/// // Node exposes `dev` and `ino` on Stats directly.
/// ```
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root.
/// Why:
/// Tests can place the two namespace paths under a disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The current process's network namespace file.
#[cfg(unix)]
const NETWORK_NAMESPACE_FILE: &str = "proc/self/ns/net";

/// The directory whose entries name network namespaces.
#[cfg(unix)]
const NETWORK_NAMESPACE_DIRECTORY: &str = "var/run/netns";

/// What:
/// Finds the name of the current process's network namespace.
/// Why:
/// The prompt shows this name where Starship's netns module shows one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNetworkNamespaceName(machine: MachineThePromptRunsOn): string | undefined {
///   const net = tryStat(machine.pathFromRoot('proc/self/ns/net'));
///   if (net === undefined) return undefined;
///   const dir = machine.pathFromRoot('var/run/netns');
///   let found: string | undefined;
///   for (const entry of tryReadDir(dir)) {
///     const st = tryStat(join(dir, entry.name));
///     if (st !== undefined && st.dev === net.dev && st.ino === net.ino) found = entry.name;
///   }
///   return found?.trim() || undefined;
/// }
/// ```
#[cfg(unix)]
pub fn read_network_namespace_name(machine: &MachineThePromptRunsOn) -> Option<String> {
    // What:
    // `fs::metadata` follows the `/proc/self/ns/net` symlink and gives the namespace inode.
    // `.ok()?` returns `None` when the file cannot be read.
    // Why:
    // Without the namespace identity no entry can match it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namespace = tryStat(machine.pathFromRoot('proc/self/ns/net'));
    // if (namespace === undefined) return undefined;
    // ```
    let namespace: fs::Metadata =
        fs::metadata(machine.path_from_root(NETWORK_NAMESPACE_FILE)).ok()?;
    // The directory holds one entry for each named network namespace.
    let directory_path = machine.path_from_root(NETWORK_NAMESPACE_DIRECTORY);
    // What:
    // `fs::read_dir` opens the directory and answers an iterator of entries.
    // `.ok()?` maps a missing or unreadable directory to `None`.
    // Why:
    // `ip netns identify` treats a missing directory as having no names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = tryReadDir(directoryPath);
    // if (entries === undefined) return undefined;
    // ```
    let entries: fs::ReadDir = fs::read_dir(&directory_path).ok()?;
    // What:
    // `.flatten()` skips entries whose directory read failed.
    // Why:
    // A failed entry cannot name a namespace, and iproute2 skips such entries too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries.filter((e) => e.ok()).map((e) => e.value)) {
    // ```
    let mut found: Option<String> = None;
    for entry in entries.flatten() {
        // The entry's full path is used for the metadata lookup.
        let entry_path = entry.path();
        // What:
        // `fs::metadata` follows a namespace entry and gives its inode.
        // `match` skips an entry whose metadata failed.
        // Why:
        // A broken or vanished entry is not the current namespace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const st = tryStat(entry_path);
        // if (st === undefined) continue;
        // ```
        let entry_metadata: fs::Metadata = match fs::metadata(&entry_path) {
            // What: `Ok(metadata)` carries the successful stat result.
            // Why: Its device and inode are compared below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // st;
            // ```
            Ok(metadata) => metadata,
            // What: `Err(_)` means the entry could not be inspected.
            // Why: This entry is skipped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            Err(_) => continue,
        };
        // What:
        // `.dev()` and `.ino()` come from `MetadataExt`;
        // `&&` requires both to match.
        // Why:
        // iproute2 matches exactly this pair
        // (`ip/ipnetns.c:669-676`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entryMetadata.dev === namespace.dev && entryMetadata.ino === namespace.ino) {
        // ```
        if entry_metadata.dev() == namespace.dev() && entry_metadata.ino() == namespace.ino() {
            // What:
            // `.file_name()` gives the entry's name,
            // and `to_string_lossy()` converts it to text.
            // Why:
            // The directory entry's name is the namespace name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found = entry.name;
            // ```
            let entry_name: std::ffi::OsString = entry.file_name();
            let raw_name: std::borrow::Cow<'_, str> = entry_name.to_string_lossy();
            // What:
            // `.trim().to_string()` removes surrounding whitespace and owns the name.
            // Why:
            // Starship trims the output of `ip netns identify`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found = rawName.trim();
            // ```
            found = Some(raw_name.trim().to_string());
        }
    }
    // What:
    // `match` checks whether the name is present and non-empty.
    // Why:
    // Starship filters an empty output to no module
    // (`src/modules/netns.rs:15-16`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found !== undefined && found !== '' ? found : undefined;
    // ```
    return match found {
        // What: `Some(name)` carries the last matching entry's name.
        // Why: A non-empty name is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found !== '' ? found : undefined;
        // ```
        Some(name) => {
            // `is_empty` checks whether the trimmed name has no characters.
            if name.is_empty() {
                // An empty name is no namespace marker.
                return None;
            }
            // What: `return Some(name)` hands the non-empty name back.
            // Why: The caller shows the network namespace marker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return name;
            // ```
            return Some(name);
        }
        // What: `None` means no entry matched the namespace inode.
        // Why: There is no marker to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        None => None,
    };
}

/// What:
/// Finds the name of the current process's network namespace on a non-Unix system.
/// Why:
/// Linux network namespaces have no Windows equivalent,
/// so the marker is absent there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readNetworkNamespaceName(machine: MachineThePromptRunsOn): string | undefined {
///   return undefined;
/// }
/// ```
#[cfg(not(unix))]
pub fn read_network_namespace_name(_machine: &MachineThePromptRunsOn) -> Option<String> {
    // `None` means no network namespace marker is shown.
    return None;
}
