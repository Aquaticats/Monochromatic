//! What:
//! The paths of all files.
//! Why:
//! The installation and everything after it have to agree on them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const COMMAND = '/usr/local/bin/secret';
//! ```

/// What:
/// The types for paths.
/// Why:
/// Most paths have the number of a person in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// One person.
/// Why:
/// The folder with the secrets is in their home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Person } from './a_person.ts';
/// ```
use crate::places_on_this_computer::a_person::Person;

/// What:
/// The installed command.
/// Why:
/// This folder is there on every Linux,
/// in the PATH of every person,
/// and package managers leave it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND = '/usr/local/bin/secret';
/// ```
pub const COMMAND: &str = "/usr/local/bin/secret";

/// What:
/// The group that only the installed command has.
/// Why:
/// Linux tells the service about it when the command asks something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUP = 'secret-store';
/// ```
pub const GROUP: &str = "secret-store";

/// What:
/// Where systemd looks for settings that the administrator made.
/// Why:
/// The two files for each person go there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNITS = '/etc/systemd/system';
/// ```
pub const UNITS: &str = "/etc/systemd/system";

/// What:
/// Where `sudo` can be,
/// the usual place first.
/// NixOS has it in the other one.
/// Why:
/// A search along PATH could find a program that only has the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACES_OF_SUDO = ['/usr/bin/sudo', '/run/wrappers/bin/sudo'];
/// ```
const PLACES_OF_SUDO: [&str; 2] = ["/usr/bin/sudo", "/run/wrappers/bin/sudo"];

/// What:
/// The place where `sudo` is on this computer.
/// Why:
/// Without any `sudo` it is the usual place,
/// so that the message about the failed start names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeOfSudo = () => PLACES_OF_SUDO.find(place => existsSync(place)) ?? PLACES_OF_SUDO[0];
/// ```
pub fn place_of_sudo() -> &'static str {
    for place in PLACES_OF_SUDO {
        if Path::new(place).exists() {
            return place;
        }
    }
    return PLACES_OF_SUDO[0];
}

/// What:
/// The settings for `sudo`.
/// Why:
/// With them it asks for the password every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_SUDO = '/etc/sudoers.d/secret-store';
/// ```
pub const FOR_SUDO: &str = "/etc/sudoers.d/secret-store";

/// What:
/// Where AppArmor looks for its rules.
/// Why:
/// Some systems allow a network of its own only to programs that are named there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_APPARMOR = '/etc/apparmor.d/secret-store';
/// ```
pub const FOR_APPARMOR: &str = "/etc/apparmor.d/secret-store";

/// What:
/// The settings for Podman that a terminal with stand-ins names.
/// Why:
/// They count only for what is started from such a terminal,
/// so they are not in a folder where Podman looks by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOR_CONTAINERS = '/usr/local/share/secret-store-for-containers.conf';
/// ```
pub const FOR_CONTAINERS: &str = "/usr/local/share/secret-store-for-containers.conf";

/// What:
/// The folder in which Podman looks for the hook before a container is created.
/// Why:
/// The settings for Podman name it,
/// and the installation writes the hook into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOKS_FOR_CONTAINERS = '/usr/local/share/secret-store/oci-hooks';
/// ```
pub const HOOKS_FOR_CONTAINERS: &str = "/usr/local/share/secret-store/oci-hooks";

/// What:
/// The second name of the command under which a build step starts it as its runtime.
/// Why:
/// A build cannot use the stage before it creates a container,
/// so its runtime is started as a link to the command,
/// at the name `podman-shadow` looks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNTIME_FOR_BUILDS = '/usr/local/lib/secret-store/crun-for-a-step-of-a-build';
/// ```
pub const RUNTIME_FOR_BUILDS: &str = "/usr/local/lib/secret-store/crun-for-a-step-of-a-build";

/// What:
/// Where the service sees the folder with the secrets.
/// Why:
/// systemd shows it nothing else of any home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES_FOR_THE_SERVICE = '/run/secret-store-files';
/// ```
pub const FILES_FOR_THE_SERVICE: &str = "/run/secret-store-files";

/// What:
/// Where things are that only the administrator has to see.
/// Why:
/// It is the usual place for what a service keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE = '/var/lib/secret-store';
/// ```
pub const STATE: &str = "/var/lib/secret-store";

/// What:
/// Where the command reaches the service.
/// Why:
/// Everything in this place is gone after a restart of the computer,
/// and systemd makes it anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOORS = '/run/secret-store';
/// ```
pub const DOORS: &str = "/run/secret-store";

/// What:
/// Where certificates are that programs may read.
/// Why:
/// AppArmor lets the programs it guards read files here.
/// Only names that end with `.crt` are added to the list of the whole computer,
/// so these do not end with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CERTIFICATES = '/usr/local/share/ca-certificates';
/// ```
pub const CERTIFICATES: &str = "/usr/local/share/ca-certificates";

/// What:
/// A mark that the folder for certificates was made by the installation.
/// Why:
/// Only then is it taken away when everything is uninstalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_THE_FOLDER = `${STATE}/made-the-folder-for-certificates`;
/// ```
pub const MADE_THE_FOLDER: &str = "/var/lib/secret-store/made-the-folder-for-certificates";

/// What:
/// The folder with everything of a person.
/// Why:
/// It is where the owner drew it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOf = (person: Person) => join(person.home, '.config/secret');
/// ```
pub fn folder_of(person: &Person) -> PathBuf {
    return person.home.join(".config").join("secret");
}

/// What:
/// The connection between the command and the service of a person.
/// Why:
/// Only this person can open it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const doorOf = (person: number) => `${DOORS}/${person}.socket`;
/// ```
pub fn door_of(person: u32) -> PathBuf {
    return Path::new(DOORS).join(format!("{person}.socket"));
}

/// What:
/// Where SSH programs of a person ask for signatures.
/// Why:
/// Only this person can open it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const doorForSshOf = (person: number) => `${DOORS}/${person}.ssh`;
/// ```
pub fn door_for_ssh_of(person: u32) -> PathBuf {
    return Path::new(DOORS).join(format!("{person}.ssh"));
}

/// What:
/// What the administrator keeps about the installation of a person.
/// Why:
/// Nobody else can look into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateOf = (person: number) => `${STATE}/${person}`;
/// ```
pub fn state_of(person: u32) -> PathBuf {
    return Path::new(STATE).join(person.to_string());
}

/// What:
/// The certificate of a person's authority,
/// for programs that add it to their own list.
/// Why:
/// Everyone may read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const certificateOf = (person: number) => `${CERTIFICATES}/secret-store-${person}.pem`;
/// ```
pub fn certificate_of(person: u32) -> PathBuf {
    return Path::new(CERTIFICATES).join(format!("secret-store-{person}.pem"));
}

/// What:
/// That certificate together with all others that this computer trusts.
/// Why:
/// It is for programs that can only be told a whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allCertificatesOf = (person: number) => `${CERTIFICATES}/secret-store-${person}-and-all-others.pem`;
/// ```
pub fn all_certificates_of(person: u32) -> PathBuf {
    return Path::new(CERTIFICATES).join(format!("secret-store-{person}-and-all-others.pem"));
}

/// What:
/// What the settings of a person are called in systemd,
/// without the ending.
/// Why:
/// It can be typed after `systemctl status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitOf = (person: number) => `secret-store-${person}`;
/// ```
pub fn unit_of(person: u32) -> String {
    return format!("secret-store-{person}");
}

/// What:
/// The names of the files inside of the state.
/// Why:
/// They are written once and read in several places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FILES = { authorityKey: 'authority.key' /* ... */ };
/// ```
pub mod state_files {
    /// The key of the authority for certificates.
    pub const AUTHORITY_KEY: &str = "authority.key";
    /// The certificate of that authority.
    pub const AUTHORITY_CERTIFICATE: &str = "authority.pem";
    /// The number that the folder with the secrets has on its disk.
    pub const NUMBER_OF_THE_FOLDER: &str = "number-of-the-folder";
    /// The port at which programs reach the service.
    pub const PORT: &str = "port";
}

/// What:
/// The names of the files in the folder of a person.
/// Why:
/// They are the ones that the owner drew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_FILES = { key: 'key', secrets: 'secrets' /* ... */ };
/// ```
pub mod folder_files {
    /// The single key that older versions had.
    pub const OLD_KEY: &str = "key";
    /// The folder with the master keys.
    pub const MASTER_KEYS: &str = "master-keys";
    /// Tells Kopia to leave the folder with the master keys out of a backup.
    pub const IGNORE_FOR_BACKUPS: &str = "master-keys/.kopiaignore";
    /// Says how the master keys that stay here are locked.
    pub const HOW_LOCKED: &str = "master-keys/how-they-are-locked";
    /// Says since which start of the computer the security chip is left out of the lock.
    pub const CHIP_LEFT_OUT: &str = "master-keys/the-chip-is-left-out-since";
    /// The folder with one file for each secret.
    pub const SECRETS: &str = "secrets";
    /// The folder with a hash of each app password.
    pub const APP_PASSWORDS: &str = "app-passwords";
    /// The rules.
    pub const RULES: &str = "rules.jsonc";
}
