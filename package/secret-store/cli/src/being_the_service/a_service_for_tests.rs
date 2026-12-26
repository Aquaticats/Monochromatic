//! What:
//! A service with rules and secrets,
//! and who asks it.
//! Why:
//! The tests of this folder share it.
//! Nothing in it goes to the network.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function service(rules: string): Held; function around(): Around; function command(): Caller;
//! ```

/// What:
/// The standard library's files.
/// Why:
/// The rules are read from a real file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// A value that several owners share.
/// Why:
/// The service counts its work in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// Who asks and what an answer needs.
/// Why:
/// The tests change one part of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Around, Caller } from './who_asks.ts';
/// ```
use crate::being_the_service::who_asks::{
    Around,
    Caller,
};

/// What:
/// The parts that the service holds.
/// Why:
/// The tests put it together with a new key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Held /* ... */ } from '../passing_requests_on/index.ts';
/// ```
use crate::{
    certificates_for_sites::the_authority::{
        SiteCertificates,
        new_authority,
    },
    keeping_secrets_in_files::{
        app_passwords::FolderOfAppPasswords,
        master_keys::MasterKeys,
        names_of_secrets::SecretName,
        one_file_for_each_secret::FolderOfSecrets,
        the_key::TheKey,
    },
    making_stand_ins::stand_ins::StandIns,
    passing_requests_on::{
        how_busy_it_is::Work,
        terminals_that_are_open::OpenTerminals,
        the_outside::Outside,
        what_the_service_holds::Held,
    },
    reading_the_rules::rules_on_disk::RulesOnDisk,
};

/// The person whose secrets these are.
pub const PERSON: u32 = 1000;

/// The group of the installed command.
pub const COMMAND: u32 = 777;

/// What:
/// A service with these rules and a value for each secret but `MISSING`.
/// Why:
/// Nothing in it goes to the network.
pub fn service(rules: &str) -> Held {
    let folder = fixture("answers");
    fs::write(folder.join("rules.jsonc"), rules).expect("writes");
    let key: TheKey = TheKey::new_random();
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.clone());
    for (name, value) in [
        ("SENT", "real-sent"),
        ("LIMITED", "real-limited"),
        ("UNLIMITED", "real-unlimited"),
        ("ZERO", "a\0b"),
    ] {
        let checked: SecretName = SecretName::from_text(name).expect("is a name");
        secrets
            .set(&checked, value.as_bytes(), &key.for_writing())
            .expect("sets");
    }
    let authority = new_authority().expect("can be made");
    return Held {
        rules: RulesOnDisk::new(folder.join("rules.jsonc"), String::from("/home/you")),
        stand_ins: StandIns::new(&key, "today"),
        secrets,
        app_passwords: FolderOfAppPasswords::at(folder.clone()),
        keys: MasterKeys::only(key),
        certificates: SiteCertificates::from_text(&authority.certificate, &authority.key)
            .expect("can be read"),
        outside: Outside::trusting(rustls::RootCertStore::empty()).expect("can be used"),
        work: Arc::new(Work::default()),
        terminals: Arc::new(OpenTerminals::default()),
    };
}

/// What:
/// What the installation and systemd say.
/// Why:
/// It is the same in every test.
pub fn around() -> Around {
    return Around {
        person: PERSON,
        group_of_the_command: COMMAND,
        go_between: String::from("127.0.0.1:1"),
        for_http3: String::from("127.0.0.1:2"),
        for_ssh: String::from("/ssh"),
    };
}

/// What:
/// The installed command,
/// started by the right person.
/// Why:
/// Tests change one part of it.
pub fn command() -> Caller {
    return Caller {
        process: std::process::id(),
        person: PERSON,
        group: COMMAND,
    };
}
