//! What:
//! Finds the user name and decides whether Starship shows it.
//! Why:
//! Starship shows the user for root,
//! for a login name that differs from the current user,
//! and over SSH,
//! and this piece must show the same value under the same conditions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readUserShown(machine: MachineThePromptRunsOn): string | undefined;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads files and their metadata.
/// Its functions return a `Result` instead of throwing.
/// Why:
/// The effective user id and the user name live in files on Linux,
/// so this reader needs no login library crate.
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
/// Tests give this file a disposable root and environment instead of the real ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The file that lists the real,
/// effective,
/// saved and file-system user ids.
const USER_STATUS_FILE: &str = "proc/self/status";

/// The file that maps user ids to their names.
const USER_PASSWORD_FILE: &str = "etc/passwd";

/// The prefix of the line in `USER_STATUS_FILE` that holds the user ids.
const USER_ID_LINE_PREFIX: &str = "Uid:";

/// The position of the effective user id among the fields after `Uid:`.
/// The fields are real,
/// effective,
/// saved and file-system in that order.
const EFFECTIVE_USER_ID_FIELD: usize = 1;

/// The user id that the operating system reserves for root.
/// Starship compares the effective user id with `nix::unistd::ROOT`
/// (`src/modules/username.rs:117-120`),
/// which is this value.
const ROOT_USER_ID: u32 = 0;

/// The variable Starship uses when the user name lookup fails.
/// Taken from Starship v1.28.0 `src/modules/username.rs:6-7`.
const USER_ENV_VAR: &str = "USER";

/// The variable Starship compares the current user name with.
/// Taken from Starship v1.28.0 `src/modules/username.rs:84-88`.
const LOGNAME_ENV_VAR: &str = "LOGNAME";

/// What:
/// Reads the effective user id of the process from its status file.
/// Why:
/// Root is defined by this id,
/// and the password file is keyed by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function effectiveUserId(machine: MachineThePromptRunsOn): number | undefined;
/// ```
fn effective_user_id(machine: &MachineThePromptRunsOn) -> Option<u32> {
    // What:
    // `fs::read_to_string` reads the whole file as UTF-8 text.
    // `.ok()` turns the `Result` into an `Option`, dropping the error.
    // Why:
    // A missing status file means the lookup failed,
    // and the caller then falls back to the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = tryReadFile(machine.root + '/proc/self/status');
    // if (text === undefined) return undefined;
    // ```
    let status_text: String = fs::read_to_string(machine.path_from_root(USER_STATUS_FILE)).ok()?;
    // What:
    // `.lines()` walks the text one line at a time,
    // taking off each line ending.
    // Why:
    // The `Uid:` line is one line among many.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) {
    // ```
    for line in status_text.lines() {
        // `strip_prefix` answers `Some` with the rest of the line only when it starts that way.
        if let Some(rest) = line.strip_prefix(USER_ID_LINE_PREFIX) {
            // What:
            // `.split_whitespace()` gives the fields separated by spaces or tabs,
            // and `.nth(...)` picks one field by its zero-based position.
            // Why:
            // The effective id is the second field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const effective = rest.trim().split(/\s+/)[1];
            // ```
            let field: Option<&str> = rest.split_whitespace().nth(EFFECTIVE_USER_ID_FIELD);
            // `?` leaves this function with `None` when the field is absent.
            let effective_text: &str = field?;
            // What:
            // `.parse::<u32>()` reads decimal digits into an unsigned 32-bit integer.
            // Why:
            // A user id is a non-negative number that the kernel's uid type holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const id = Number(effective);
            // if (!Number.isInteger(id)) return undefined;
            // ```
            let parsed: Result<u32, std::num::ParseIntError> = effective_text.parse::<u32>();
            // `.ok()` turns the parse result into an `Option` for the `?`.
            let id: u32 = parsed.ok()?;
            // What: `Some(id)` is the present answer of `Option`.
            // Why: The caller needs the number to look up a name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return id;
            // ```
            return Some(id);
        }
    }
    // What: `None` means the file held no `Uid:` line with a valid second field.
    // Why: The caller falls back to the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Looks up the name for one user id in the password file.
/// Why:
/// Starship gets the user name from the account database,
/// and this reads the same account database without a new crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameForUserId(machine: MachineThePromptRunsOn, id: number): string | undefined;
/// ```
fn name_for_user_id(
    machine: &MachineThePromptRunsOn,
    id: u32,
) -> Option<String> {
    // Reads the whole password file; `.ok()?` gives up when it is missing.
    let passwd_text: String =
        fs::read_to_string(machine.path_from_root(USER_PASSWORD_FILE)).ok()?;
    // Each line has colon-separated fields: name, password, uid, gid, and more.
    for line in passwd_text.lines() {
        // What:
        // `.split_once(':')` splits at the first colon and gives both sides as a pair.
        // Why:
        // The first field is the name and the rest holds the numeric fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = line.indexOf(':');
        // if (first < 0) continue;
        // const name = line.slice(0, first);
        // const rest = line.slice(first + 1);
        // ```
        let Some((name, after_name)) = line.split_once(':') else {
            // What: `continue` starts the next loop turn.
            // Why: A line with no colon cannot be a password entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        };
        // The second field is the password placeholder, which is not needed here.
        let Some((_password, after_password)) = after_name.split_once(':') else {
            // A line with fewer than two colons is skipped.
            continue;
        };
        // What: The third field is the numeric user id, with the rest following it.
        // Why: This field is the value to compare with the effective id.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [uidText] = afterPassword.split(':');
        // ```
        let Some((uid_text, _rest)) = after_password.split_once(':') else {
            // A line with fewer than three colons is skipped.
            continue;
        };
        // What:
        // `.parse::<u32>()` converts the text to an unsigned 32-bit integer.
        // `.ok()` turns a failed parse into `None`.
        // Why:
        // A non-numeric field is not this account entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uid = Number(uidText);
        // if (!Number.isInteger(uid)) continue;
        // ```
        let parsed_uid: Option<u32> = uid_text.parse::<u32>().ok();
        // `if let` extracts the present number and ignores a failed parse.
        if let Some(entry_uid) = parsed_uid {
            // What: `==` compares the account's id with the process's id.
            // Why: The matching line carries the name to return.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (entryUid === id) return name;
            // ```
            if entry_uid == id {
                // `.to_string()` copies the borrowed name into an owned `String`.
                return Some(name.to_string());
            }
        }
    }
    // What: `None` means no password line carried this id.
    // Why: The caller then uses the `USER` environment variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Reads the current user name,
/// falling back to `USER`.
/// Why:
/// The `USER` fallback matches Starship v1.28.0 `src/modules/username.rs:22-26`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readUserName(machine: MachineThePromptRunsOn): string | undefined;
/// ```
pub fn read_user_name(machine: &MachineThePromptRunsOn) -> Option<String> {
    // First ask the password file when the effective id could be read.
    let id: Option<u32> = effective_user_id(machine);
    // `if let` handles the present id and skips to the fallback when absent.
    if let Some(effective_id) = id {
        // The password file may have no line for this id.
        let looked_up: Option<String> = name_for_user_id(machine, effective_id);
        // `if let` returns the name when the lookup found one.
        if let Some(name) = looked_up {
            // What: `return Some(name)` is the early successful return.
            // Why: The environment fallback is only for a failed lookup.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return name;
            // ```
            return Some(name);
        }
    }
    // What:
    // `.variable_text` reads `USER` as UTF-8 text, or `None`.
    // Why:
    // Starship falls back to this variable when the account lookup fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = machine.environment.get('USER');
    // ```
    let fallback: Option<&str> = machine.variable_text(USER_ENV_VAR);
    // `if let` turns the borrowed text into an owned name.
    if let Some(text) = fallback {
        // What: `.to_string()` owns a copy of the borrowed variable text.
        // Why: The answer must outlive the machine borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return Some(text.to_string());
    }
    // What: `None` means neither the password file nor `USER` gave a name.
    // Why: Starship returns no username module in this case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Says whether the process runs as root.
/// Why:
/// Starship shows the username whenever the effective user id is root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRootUser(machine: MachineThePromptRunsOn): boolean;
/// ```
fn is_root_user(machine: &MachineThePromptRunsOn) -> bool {
    // Reads the effective id; a failed read is not root.
    let id: Option<u32> = effective_user_id(machine);
    // What:
    // `match` extracts the value from `Option` and handles both variants.
    // Why:
    // Missing id and a non-root id both mean "not root".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return id === 0;
    // ```
    return match id {
        // What: `Some(value)` carries the read id.
        // Why: It is compared with the root id.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // true ? value === 0 : false;
        // ```
        Some(value) => value == ROOT_USER_ID,
        // What: `None` means the id could not be read.
        // Why: An unknown id is treated as not root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // false;
        // ```
        None => false,
    };
}

/// What:
/// Says whether the login name matches the current user name.
/// Why:
/// Starship shows the user when `LOGNAME` is set to a different name
/// (`src/modules/username.rs:84-88`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLoginUser(machine: MachineThePromptRunsOn, username: string): boolean;
/// ```
fn is_login_user(
    machine: &MachineThePromptRunsOn,
    username: &str,
) -> bool {
    // A missing `LOGNAME` counts as matching, as `is_none_or` does in Starship.
    let logname: Option<&str> = machine.variable_text(LOGNAME_ENV_VAR);
    // `if let` compares only when the variable is present.
    if let Some(other_name) = logname {
        // What: `==` compares the two borrowed texts.
        // Why: A different login name makes Starship show the user.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return other_name === username;
        // ```
        return other_name == username;
    }
    // What: `true` means no `LOGNAME` is set, so the login user is unknown and matches.
    // Why: Starship only shows the user on a known mismatch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}

/// What:
/// Reads the user name when Starship shows it,
/// or nothing when it does not.
/// Why:
/// The prompt should show the user under Starship's default conditions:
/// root,
/// a different `LOGNAME`,
/// or an SSH session
/// (`src/modules/username.rs:14-18` and `:40-48`;
/// defaults in `src/configs/username.rs:22-31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readUserShown(machine: MachineThePromptRunsOn): string | undefined;
/// ```
pub fn read_user_shown(machine: &MachineThePromptRunsOn) -> Option<String> {
    // The name is needed before any condition can show it.
    let name: Option<String> = read_user_name(machine);
    // `if let` returns early when no name could be read.
    let Some(username) = name else {
        // What: `None` is the absent value of `Option`.
        // Why: There is no name to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    };
    // Root always shows the user.
    if is_root_user(machine) {
        // What: `Some(username)` owns the read name and marks it present.
        // Why: The root condition is met.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return username;
        // ```
        return Some(username);
    }
    // What:
    // `&username` lends the owned name to the comparison without moving it.
    // Why:
    // The name is still needed for the later conditions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isLoginUser(machine, username)) return username;
    // ```
    if !is_login_user(machine, &username) {
        // A different `LOGNAME` shows the user.
        return Some(username);
    }
    // An SSH session also shows the user.
    if machine.is_ssh_session() {
        // The SSH condition is met.
        return Some(username);
    }
    // What: `None` means no Starship condition asked for the user.
    // Why: The prompt leaves the user segment out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
