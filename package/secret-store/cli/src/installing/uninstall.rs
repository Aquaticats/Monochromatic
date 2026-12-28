//! What:
//! `secret uninstall`.
//! Why:
//! It takes away everything that the installation made,
//! and leaves the secrets where they are.
//! They can be opened with the key and the program `age`,
//! or after installing it again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function uninstall(): number
//! ```

/// What:
/// Files and folders.
/// Why:
/// They are removed one by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rmSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// What is not there any more is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The type for a borrowed path.
/// Why:
/// Everything that was installed has its place.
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
use crate::telling_the_person::lines_for_a_person::{
    remark,
    say,
};

/// What:
/// Starting other programs.
/// Why:
/// systemd has to stop the service first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tell } from './telling_other_programs.ts';
/// ```
use crate::installing::{
    files_for_containers::remove_files_for_containers,
    telling_other_programs::tell,
};

/// What:
/// A person and where everything is.
/// Why:
/// The same places are used as for installing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND, GROUP /* ... */ } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    where_everything_is::{
        CERTIFICATES,
        COMMAND,
        DOORS,
        FILES_FOR_THE_SERVICE,
        FOR_APPARMOR,
        FOR_CONTAINERS,
        FOR_SUDO,
        GROUP,
        HOOKS_FOR_CONTAINERS,
        MADE_THE_FOLDER,
        RUNTIME_FOR_BUILDS,
        STATE,
        UNITS,
        all_certificates_of,
        certificate_of,
        folder_of,
        state_of,
        unit_of,
    },
};

/// What:
/// Removes everything of whoever asked the administrator,
/// except their secrets.
/// Why:
/// The command itself stays as long as another person uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstall(): number
/// ```
pub fn uninstall() -> Result<i32, String> {
    let person: Person = Person::who_asked_the_administrator()?;
    let unit: String = unit_of(person.number);
    let service: String = format!("{unit}.service");
    let door: String = format!("{unit}.socket");
    let units: &Path = Path::new(UNITS);
    if units.join(&door).exists() {
        tell(
            "systemctl",
            &["--no-ask-password", "disable", "--now", &door],
        )?;
        tell("systemctl", &["--no-ask-password", "stop", &service])?;
    }
    remove(&units.join(&service))?;
    remove(&units.join(&door))?;
    tell("systemctl", &["--no-ask-password", "daemon-reload"])?;
    remove(&certificate_of(person.number))?;
    remove(&all_certificates_of(person.number))?;
    remove(&state_of(person.number))?;
    if nobody_else_uses_it()? {
        remove_what_all_share()?;
    }
    say(&format!("secret is uninstalled for {}.", person.name));
    say(&format!(
        "Your secrets, the rules and the master keys are still in {}.",
        folder_of(&person).display()
    ));
    // The ignore file beside the master keys stays with them and is not taken for a foreign file.
    say("The ignore file for backups beside the master keys stays there too.");
    return Ok(0);
}

/// What:
/// Whether no other person has it installed.
/// Each one has a folder beside that of the others.
/// Why:
/// Removing the command would take it away from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nobodyElseUsesIt = () => readdirSync(STATE).every(name => !isFolder(name));
/// ```
fn nobody_else_uses_it() -> Result<bool, String> {
    let entries: fs::ReadDir = match fs::read_dir(STATE) {
        Ok(entries) => entries,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(problem) => return Err(format!("{STATE} cannot be read: {problem}")),
    };
    for entry in entries {
        // Each person has a folder, and a mark is a file.
        match entry {
            Ok(found) if found.path().is_dir() => return Ok(false),
            Ok(_) => {}
            Err(problem) => return Err(format!("{STATE} cannot be read: {problem}")),
        }
    }
    return Ok(true);
}

/// What:
/// Removes what is there once for the whole computer.
/// Why:
/// AppArmor and `sudo` go back to how they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeWhatAllShare(): void
/// ```
fn remove_what_all_share() -> Result<(), String> {
    if Path::new(FOR_APPARMOR).exists() {
        tell("apparmor_parser", &["--remove", FOR_APPARMOR])?;
        remove(Path::new(FOR_APPARMOR))?;
    }
    remove(Path::new(FOR_SUDO))?;
    remove(Path::new(FOR_CONTAINERS))?;
    remove_files_for_containers(
        Path::new(HOOKS_FOR_CONTAINERS),
        Path::new(RUNTIME_FOR_BUILDS),
    )?;
    remove(Path::new(COMMAND))?;
    if Path::new(MADE_THE_FOLDER).exists() {
        remove_if_empty(Path::new(CERTIFICATES))?;
    }
    remove_if_empty(Path::new(DOORS))?;
    remove_if_empty(Path::new(FILES_FOR_THE_SERVICE))?;
    remove(Path::new(STATE))?;
    if tell("getent", &["group", GROUP]).is_ok() {
        // An empty group does no harm, and everything else is gone already.
        if let Err(problem) = tell("groupdel", &[GROUP]) {
            remark(&format!(
                "secret: the group {GROUP} is left over: {problem}"
            ));
        }
    }
    return Ok(());
}

/// What:
/// Removes a file,
/// or a folder with everything in it.
/// Why:
/// After an uninstallation that broke off,
/// some of them are gone already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(path, { recursive: true, force: true });
/// ```
fn remove(path: &Path) -> Result<(), String> {
    let result: io::Result<()> = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    return match result {
        Ok(()) => Ok(()),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(problem) => Err(format!("{} cannot be removed: {problem}", path.display())),
    };
}

/// What:
/// Removes a folder unless something is in it.
/// Why:
/// What is in it belongs to somebody else then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { rmdirSync(path); } catch (error) { if (error.code !== 'ENOTEMPTY') throw error; }
/// ```
fn remove_if_empty(path: &Path) -> Result<(), String> {
    return match fs::remove_dir(path) {
        Ok(()) => Ok(()),
        Err(problem)
            if matches!(
                problem.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Ok(())
        }
        Err(problem) => Err(format!("{} cannot be removed: {problem}", path.display())),
    };
}
