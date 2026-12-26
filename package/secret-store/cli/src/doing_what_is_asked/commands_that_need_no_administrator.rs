//! What:
//! Does what was typed when the command needs no administrator.
//! Why:
//! Saving the rules,
//! asking the service,
//! and renewing certificates are put together here,
//! away from the commands that ask `sudo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function rulesFromTheCommandLine(save?: string): Promise<number>
//! ```

/// What:
/// A connection within this computer.
/// Why:
/// One command opens it before everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The types for paths.
/// Why:
/// The rules copy and the service files are named by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Write a line beside the answer.
/// Why:
/// A master key that does not open must be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// The service.
/// Why:
/// systemd starts it through a hidden command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serve, Start } from '../being_the_service/from_start_to_end.ts';
/// ```
use crate::being_the_service::from_start_to_end::{
    Start,
    serve,
};

/// What:
/// What the rules and app commands do.
/// Why:
/// This file only puts them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeTheRules, saveTheRules } from './changing_the_rules.ts';
/// import { get } from './secrets_for_apps.ts';
/// ```
use crate::doing_what_is_asked::{
    changing_the_rules::{
        change_the_rules,
        save_the_rules,
    },
    secrets_for_apps::get,
};

/// What:
/// The master keys and certificates of the installation.
/// Why:
/// The service takes its keys and renews its certificates through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renewCertificates } from '../installing/certificates_on_disk.ts';
/// import { handOverMasterKeys } from '../installing/master_keys_on_this_computer.ts';
/// ```
use crate::installing::{
    certificates_on_disk::renew_certificates,
    master_keys_on_this_computer::hand_over_master_keys,
};

/// What:
/// Shows the rules or saves an edited copy.
/// Why:
/// Only saving needs the administrator,
/// which is handled elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rulesFromTheCommandLine(save?: string): Promise<number>
/// ```
pub(super) fn rules_from_the_command_line(save: Option<PathBuf>) -> Result<i32, String> {
    return match save {
        Some(copy) => save_the_rules(&copy),
        None => change_the_rules(),
    };
}

/// What:
/// Gets one secret for an app.
/// Why:
/// The connection was opened while this command still had its special group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function getFromTheCommandLine(connection: Socket | undefined, name: string, appPassword: string): Promise<number>
/// ```
pub(super) fn get_from_the_command_line(
    connection: Option<Result<UnixStream, String>>,
    name: String,
    app_password: String,
) -> Result<i32, String> {
    return match connection {
        Some(open) => get(open?, &name, &app_password),
        None => Err(String::from("name a secret")),
    };
}

/// What:
/// Becomes the service.
/// Why:
/// systemd starts the same program with hidden options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function beTheServiceFromTheCommandLine(files: string, home: string, person: number, group: number): Promise<number>
/// ```
pub(super) fn be_the_service_from_the_command_line(
    files: PathBuf,
    home: String,
    person: u32,
    group_of_the_command: u32,
) -> Result<i32, String> {
    return match serve(&Start {
        files,
        home,
        person,
        group_of_the_command,
    }) {
        Ok(()) => Ok(0),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Hands the master keys to the service.
/// Why:
/// The service explains better than systemd what is missing,
/// so it has to start in any case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handOverMasterKeysFromTheCommandLine(person: number): Promise<number>
/// ```
pub(super) fn hand_over_master_keys_from_the_command_line(person: u32) -> Result<i32, String> {
    // The service explains better than systemd what is missing, so it has to start in any case.
    let target = std::env::var_os("RUNTIME_DIRECTORY").unwrap_or_default();
    if let Err(problem) = hand_over_master_keys(person, Path::new(&target)) {
        remark(&format!("secret: {problem}"));
    }
    return Ok(0);
}

/// What:
/// Writes the list of certificates again.
/// Why:
/// The installation renews them for a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function renewCertificatesFromTheCommandLine(person: number): Promise<number>
/// ```
pub(super) fn renew_certificates_from_the_command_line(person: u32) -> Result<i32, String> {
    return renew_certificates(person);
}
