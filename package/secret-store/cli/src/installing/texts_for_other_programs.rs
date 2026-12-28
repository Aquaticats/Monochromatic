//! What:
//! The settings for systemd,
//! `sudo` and AppArmor.
//! Why:
//! Each is a file of its own beside this one,
//! with places such as `{PERSON}` that are filled in here.
//! So they can be read and checked like any such file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = template(await readFile('texts/service.unit', 'utf8'), { PERSON: '1000' });
//! ```

/// What:
/// The type for a borrowed path.
/// Why:
/// Paths are written in a way that systemd understands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// A person and where everything of theirs is.
/// Why:
/// Most places in the texts are about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    where_everything_is::{
        COMMAND,
        FILES_FOR_THE_SERVICE,
        door_for_ssh_of,
        door_of,
        folder_of,
        state_of,
        unit_of,
    },
};

/// What:
/// The settings of the service.
/// Why:
/// `include_str!` puts the file into the program while it is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import SERVICE from './texts/service.unit' with { type: 'text' };
/// ```
const SERVICE: &str = include_str!("texts/service.unit");

/// What:
/// The settings of the places where the service is reached.
/// Why:
/// systemd opens them,
/// and starts the service when somebody comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import DOOR from './texts/door.unit' with { type: 'text' };
/// ```
const DOOR: &str = include_str!("texts/door.unit");

/// What:
/// The settings for `sudo`.
/// Why:
/// They are the same for every person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import FOR_SUDO from './texts/sudo.txt' with { type: 'text' };
/// ```
const SUDO: &str = include_str!("texts/sudo.txt");

/// What:
/// The settings for AppArmor.
/// Why:
/// They are the same for every person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import FOR_APPARMOR from './texts/apparmor.txt' with { type: 'text' };
/// ```
const APPARMOR: &str = include_str!("texts/apparmor.txt");

/// What:
/// The settings for Podman.
/// Why:
/// They have no places to fill in,
/// because they are the same for everyone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import CONTAINERS from './texts/containers.txt' with { type: 'text' };
/// ```
pub const CONTAINERS: &str = include_str!("texts/containers.txt");

/// What:
/// The hook that Podman runs before it creates a container.
/// Why:
/// It names the installed command and the hidden stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import HOOK from './texts/container_hook.json' with { type: 'text' };
/// ```
const HOOK: &str = include_str!("texts/container_hook.json");

/// What:
/// The rules that a person begins with.
/// They allow nothing and show how rules look.
/// Why:
/// An empty file would explain nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import FIRST_RULES from './texts/first_rules.jsonc' with { type: 'text' };
/// ```
pub const FIRST_RULES: &str = include_str!("texts/first_rules.jsonc");

/// What:
/// The text of the ignore file that Kopia reads beside the master keys.
/// Why:
/// Kopia runs as the person and may not read the keys,
/// so it ends with an error unless it leaves the whole folder out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import KOPIA_IGNORE from './texts/kopiaignore' with { type: 'text' };
/// ```
pub const KOPIA_IGNORE: &str = include_str!("texts/kopiaignore");

/// What:
/// Fills the places in a text.
/// Why:
/// A place that was forgotten would end up in the settings of another program,
/// so the tests look for left-over ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fill = (text: string, places: [string, string][]) => places.reduce((all, [name, value]) => all.replaceAll(`{${name}}`, value), text);
/// ```
fn fill(
    text: &str,
    places: &[(&str, &str)],
) -> String {
    let mut filled: String = text.to_owned();
    for (name, value) in places {
        filled = filled.replace(&format!("{{{name}}}"), value);
    }
    return filled;
}

/// What:
/// A path as systemd reads it.
/// A space,
/// a quote,
/// a backslash and a percent sign mean something there.
/// Why:
/// The name of a home folder can have any of them in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forSystemd = (path: string) => `"${path.replace(/[\\\\"]/g, sign => `\\\\${sign}`).replaceAll('%', '%%')}"`;
/// ```
fn for_systemd(path: &Path) -> String {
    let mut written: String = String::from("\"");
    for sign in path.to_string_lossy().chars() {
        match sign {
            '\\' | '"' => {
                written.push('\\');
                written.push(sign);
            }
            '%' => written.push_str("%%"),
            _ => written.push(sign),
        }
    }
    written.push('"');
    return written;
}

/// What:
/// The settings of the service for one person.
/// `command_group` is the group that only the command has.
/// Why:
/// Everything the service is told comes from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceFor(person: Person, commandGroup: number): string
/// ```
pub fn service_for(
    person: &Person,
    command_group: u32,
) -> String {
    let folder = folder_of(person);
    return fill(
        SERVICE,
        &[
            ("NAME", &person.name),
            ("UNIT", &unit_of(person.number)),
            ("COMMAND", COMMAND),
            ("PERSON", &person.number.to_string()),
            ("GROUP", &person.group.to_string()),
            ("COMMAND_GROUP", &command_group.to_string()),
            ("FILES", FILES_FOR_THE_SERVICE),
            ("HOME", &for_systemd(&person.home)),
            ("FOLDER", &without_quotes(&folder)),
            ("STATE", &state_of(person.number).display().to_string()),
        ],
    );
}

/// What:
/// A path as systemd reads it where quotes are not taken off.
/// Only the percent sign means something there.
/// Why:
/// The two settings with a colon in them are read like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutQuotes = (path: string) => path.replaceAll('%', '%%');
/// ```
fn without_quotes(path: &Path) -> String {
    return path.display().to_string().replace('%', "%%");
}

/// What:
/// The settings of the places where the service of one person is reached.
/// Why:
/// The port was chosen at the first installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doorFor(person: Person, port: number): string
/// ```
pub fn door_for(
    person: &Person,
    port: u16,
) -> String {
    return fill(
        DOOR,
        &[
            ("NAME", &person.name),
            ("PERSON", &person.number.to_string()),
            (
                "DOOR_FOR_SSH",
                &door_for_ssh_of(person.number).display().to_string(),
            ),
            ("DOOR", &door_of(person.number).display().to_string()),
            ("PORT", &port.to_string()),
        ],
    );
}

/// What:
/// The hook settings for Podman.
/// Why:
/// They name the installed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forContainersHooks = (command: string) => fill(HOOK, [['COMMAND', command]]);
/// ```
pub fn for_containers_hooks(command: &str) -> String {
    return fill(HOOK, &[("COMMAND", command)]);
}

/// What:
/// The settings for `sudo`.
/// Why:
/// They name the installed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forSudo = () => fill(FOR_SUDO, [["COMMAND", COMMAND]]);
/// ```
pub fn for_sudo() -> String {
    return fill(SUDO, &[("COMMAND", COMMAND)]);
}

/// What:
/// The settings for AppArmor.
/// Why:
/// They name the installed command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forApparmor = () => fill(FOR_APPARMOR, [["COMMAND", COMMAND]]);
/// ```
pub fn for_apparmor() -> String {
    return fill(APPARMOR, &[("COMMAND", COMMAND)]);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // texts_for_other_programs.unit.test.ts
/// ```
#[cfg(test)]
#[path = "texts_for_other_programs_tests.rs"]
mod tests;
