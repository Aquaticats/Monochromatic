//! What:
//! `secret install`.
//! Why:
//! One command sets everything up,
//! and typing it again repairs or updates it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function install(program: string): number
//! ```

/// What:
/// Files.
/// Why:
/// The program copies itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a borrowed path.
/// Why:
/// The program can be anywhere before it is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// Writes a line of the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::say;

/// What:
/// The other parts of the installation.
/// Why:
/// This file puts them in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareTheFolder /* ... */ } from './index.ts';
/// ```
use crate::installing::{
    certificates_on_disk::renew_certificates,
    files_for_containers::write_files_for_containers,
    files_of_a_person::{
        prepare_the_folder,
        prepare_the_state,
        put,
    },
    master_keys_on_this_computer::{
        LockTo,
        Locked,
        make_the_usual_ones,
    },
    telling_other_programs::tell,
    texts_for_other_programs::{
        CONTAINERS,
        door_for,
        for_apparmor,
        for_sudo,
        service_for,
    },
    whether_sudo_asks::{
        IT_NEVER_ASKS,
        sudo_never_asks,
    },
};

/// What:
/// Who may use a file.
/// Why:
/// The command gets a group of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Access } from '../keeping_secrets_in_files/writing_a_file_in_one_step.ts';
/// ```
use crate::keeping_secrets_in_files::writing_a_file_in_one_step::Access;

/// What:
/// A person and where everything is.
/// Why:
/// Everything goes to these places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND, GROUP /* ... */ } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    where_everything_is::{
        COMMAND,
        FOR_APPARMOR,
        FOR_CONTAINERS,
        FOR_SUDO,
        GROUP,
        HOOKS_FOR_CONTAINERS,
        RUNTIME_FOR_BUILDS,
        UNITS,
        folder_files,
        unit_of,
    },
};

/// What:
/// Who may use the command.
/// Everyone may start it,
/// and the first digit gives it its own group while it runs.
/// Why:
/// The service knows it by that group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMAND = 0o2755;
/// ```
const THE_COMMAND: u32 = 0o2755;

/// What:
/// A file with settings.
/// Why:
/// Everyone may read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS = { mode: 0o644 };
/// ```
const SETTINGS: Access = Access {
    mode: 0o644,
    group: None,
};

/// What:
/// Settings for `sudo`.
/// Why:
/// It refuses files that others can change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_THE_ADMINISTRATOR = { mode: 0o440 };
/// ```
const FOR_THE_ADMINISTRATOR: Access = Access {
    mode: 0o440,
    group: None,
};

/// What:
/// Where Linux says whether a network of its own is only for programs that AppArmor knows.
/// Why:
/// The file is not there on systems without that rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_NAMED_PROGRAMS = '/proc/sys/kernel/apparmor_restrict_unprivileged_userns';
/// ```
const ONLY_NAMED_PROGRAMS: &str = "/proc/sys/kernel/apparmor_restrict_unprivileged_userns";

/// What:
/// Installs everything for whoever asked the administrator.
/// Why:
/// Every step can be done again.
/// The service is started last,
/// when everything it needs is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function install(program: string, lockTo?: LockTo): number
/// ```
pub fn install(
    program: &Path,
    lock_to: Option<LockTo>,
) -> Result<i32, String> {
    let person: Person = Person::who_asked_the_administrator()?;
    let group: u32 = make_the_group()?;
    put_the_command_in_place(program, group)?;
    let folder = prepare_the_folder(&person)?;
    make_the_usual_ones(&folder, lock_to)?;
    let port: u16 = prepare_the_state(&person, &folder)?;
    renew_certificates(person.number)?;
    tell_sudo()?;
    tell_apparmor()?;
    // Podman may be installed later, so the file is there in any case.
    put(Path::new(FOR_CONTAINERS), CONTAINERS.as_bytes(), SETTINGS)?;
    write_files_for_containers(
        Path::new(HOOKS_FOR_CONTAINERS),
        Path::new(RUNTIME_FOR_BUILDS),
        Path::new(COMMAND),
    )?;
    start_the_service(&person, group, port)?;
    say(&format!("secret is installed for {}.", person.name));
    say("");
    say("  secret set NAME   adds a secret");
    say("  secret rules      says which programs and sites get it");
    say("  secret init       gives every new terminal stand-ins");
    say("  secret shell      starts one shell with stand-ins");
    say("  secret doctor     says what is not in order");
    say("");
    say("Each secret is locked with one of two master keys, and secret set asks which:");
    say("  this-computer  for what you could simply get again; it opens only here");
    say("  with-a-copy    for everything else; you keep a copy of this master key");
    if Locked::read(&folder.at(folder_files::HOW_LOCKED)).is_some_and(Locked::uses_the_chip) {
        say("");
        say("Before you update the BIOS or change its settings, type:");
        say("  secret before-bios-update");
    }
    if sudo_never_asks(Some(&person.name)) {
        say("");
        say(&format!("Please note: {IT_NEVER_ASKS}."));
    }
    return Ok(0);
}

/// What:
/// Makes the group of the command and gives back its number.
/// Why:
/// Whoever were in it could get every real value,
/// so nobody may be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheGroup(): number
/// ```
fn make_the_group() -> Result<u32, String> {
    tell("systemd-sysusers", &["--inline", &format!("g {GROUP} -")])?;
    let line: String = tell("getent", &["group", GROUP])?;
    let parts: Vec<&str> = line.trim_end().split(':').collect();
    let [_, _, number, members] = parts.as_slice() else {
        return Err(format!("the group {GROUP} is not in the expected form"));
    };
    if !members.is_empty() {
        return Err(format!(
            "{members} is in the group {GROUP}, and nobody may be; take them out and try again"
        ));
    }
    return match number.parse::<u32>() {
        Ok(found) => Ok(found),
        Err(problem) => Err(format!("the group {GROUP} has no number: {problem}")),
    };
}

/// What:
/// Copies this program to where the command belongs.
/// Why:
/// It is replaced at once,
/// so a command that runs right now is not disturbed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putTheCommandInPlace(program: string, group: number): void
/// ```
fn put_the_command_in_place(
    program: &Path,
    group: u32,
) -> Result<(), String> {
    let contents: Vec<u8> = match fs::read(program) {
        Ok(contents) => contents,
        Err(problem) => return Err(format!("{} cannot be read: {problem}", program.display())),
    };
    let access: Access = Access {
        mode: THE_COMMAND,
        group: Some(group),
    };
    return put(Path::new(COMMAND), &contents, access);
}

/// What:
/// Tells `sudo` to ask for the password every time.
/// Why:
/// A mistake in these settings can lock everyone out of `sudo`,
/// so `sudo` checks them before they count.
/// It passes over names with a dot in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellSudo(): void
/// ```
fn tell_sudo() -> Result<(), String> {
    let place: &Path = Path::new(FOR_SUDO);
    let text: String = for_sudo();
    let to_check = place.with_extension("to-check");
    put(&to_check, text.as_bytes(), FOR_THE_ADMINISTRATOR)?;
    let checked: Result<String, String> = tell(
        "visudo",
        &["--check", "--file", &to_check.display().to_string()],
    );
    if let Err(problem) = fs::remove_file(&to_check) {
        return Err(format!("{} is left over: {problem}", to_check.display()));
    }
    checked?;
    return put(place, text.as_bytes(), FOR_THE_ADMINISTRATOR);
}

/// What:
/// Tells AppArmor that the command needs a network of its own,
/// where AppArmor wants to know.
/// Why:
/// Without it `secret run` would not work on such a system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellApparmor(): void
/// ```
fn tell_apparmor() -> Result<(), String> {
    let is_needed: bool = match fs::read_to_string(ONLY_NAMED_PROGRAMS) {
        Ok(text) => text.trim() == "1",
        Err(_) => false,
    };
    if !is_needed {
        return Ok(());
    }
    put(Path::new(FOR_APPARMOR), for_apparmor().as_bytes(), SETTINGS)?;
    tell(
        "apparmor_parser",
        &["--replace", "--write-cache", FOR_APPARMOR],
    )?;
    return Ok(());
}

/// What:
/// Writes the settings for systemd and starts the service anew.
/// Why:
/// A service from an older version would go on running otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheService(person: Person, group: number, port: number): void
/// ```
fn start_the_service(
    person: &Person,
    group: u32,
    port: u16,
) -> Result<(), String> {
    let unit: String = unit_of(person.number);
    let service: String = format!("{unit}.service");
    let door: String = format!("{unit}.socket");
    let units: &Path = Path::new(UNITS);
    put(
        &units.join(&service),
        service_for(person, group).as_bytes(),
        SETTINGS,
    )?;
    put(
        &units.join(&door),
        door_for(person, port).as_bytes(),
        SETTINGS,
    )?;
    tell("systemctl", &["--no-ask-password", "daemon-reload"])?;
    tell("systemctl", &["--no-ask-password", "stop", &door, &service])?;
    // An older version that failed too often would otherwise not be started again.
    let _nothing_to_reset = tell(
        "systemctl",
        &["--no-ask-password", "reset-failed", &door, &service],
    );
    tell(
        "systemctl",
        &["--no-ask-password", "enable", "--now", &door],
    )?;
    return Ok(());
}
