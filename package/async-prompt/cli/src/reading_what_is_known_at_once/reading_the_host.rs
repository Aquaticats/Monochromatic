//! What:
//! Finds the host name and decides whether Starship shows it.
//! Why:
//! Starship's default hostname module shows the host only over SSH
//! and trims it at the first dot
//! (`src/modules/hostname.rs:19-34`,
//! `src/configs/hostname.rs:22-33`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readHostShown(machine: MachineThePromptRunsOn): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// Linux exposes the host name in a file,
/// so this reader needs no hostname library crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root and the environment variables.
/// Why:
/// The SSH condition depends on environment variables
/// and the host name is read below the given root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The file that holds the kernel's host name on Linux.
const HOSTNAME_FILE: &str = "proc/sys/kernel/hostname";

/// The text Starship trims the host name at by default.
/// Taken from Starship v1.28.0 `src/configs/hostname.rs:27`.
const HOSTNAME_TRIM_MARKER: &str = ".";

/// What:
/// Reads the host name when Starship shows it,
/// or nothing when it does not.
/// Why:
/// The default Starship hostname module has `ssh_only` true
/// (`src/configs/hostname.rs:25`),
/// so without SSH the host is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readHostShown(machine: MachineThePromptRunsOn): string | undefined {
///   if (!machine.isSshSession()) return undefined;
///   const text = tryReadFile(machine.root + '/proc/sys/kernel/hostname');
///   if (text === undefined) return undefined;
///   const host = text.trim();
///   const dot = host.indexOf('.');
///   return dot < 0 ? host : host.slice(0, dot);
/// }
/// ```
pub fn read_host_shown(machine: &MachineThePromptRunsOn) -> Option<String> {
    // What:
    // `machine.is_ssh_session()` is false when none of Starship's SSH variables is set.
    // Why:
    // With `ssh_only` at its default, the host is hidden then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!machine.is_ssh_session()) return undefined;
    // ```
    if !machine.is_ssh_session() {
        // What: `None` is the absent value of `Option`.
        // Why: The host segment should not show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:
    // `fs::read_to_string` reads the hostname file below the machine's root.
    // `.ok()?` turns a read failure into an early `None`.
    // Why:
    // A hostname that could not be read cannot be shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryReadFile(machine.pathFromRoot('proc/sys/kernel/hostname'));
    // if (text === undefined) return undefined;
    // ```
    let text: String = fs::read_to_string(machine.path_from_root(HOSTNAME_FILE)).ok()?;
    // What:
    // `.trim()` borrows the text without its surrounding whitespace,
    // such as the newline the kernel file ends with.
    // Why:
    // The host name is the text itself, not the file's line ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = text.trim();
    // ```
    let host: &str = text.trim();
    // What:
    // `.find(...)` returns the byte index of the first match.
    // Why:
    // Starship cuts the host at its first `trim_at` text when present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = host.indexOf('.');
    // ```
    let cut: Option<usize> = host.find(HOSTNAME_TRIM_MARKER);
    // What:
    // `match` picks the text before the dot or the whole host.
    // This is the function's tail expression, so it returns the borrowed slice.
    // Why:
    // Both branches answer the host name to copy into an owned string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = cut === undefined ? host : host.slice(0, cut);
    // ```
    let shown: &str = match cut {
        // What: `Some(index)` carries the byte position of the first dot.
        // Why: `&host[..index]` lends the text before that position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // host.slice(0, index);
        // ```
        Some(index) => &host[..index],
        // What: `None` means no dot was found.
        // Why: The whole trimmed host is shown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // host;
        // ```
        None => host,
    };
    // What: `.to_string()` copies the borrowed slice into an owned `String`.
    // Why: The answer must outlive the borrowed file text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return shown;
    // ```
    return Some(shown.to_string());
}
