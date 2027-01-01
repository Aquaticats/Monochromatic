//! What:
//! A small store with rules and secrets,
//! which the tests of this folder share.
//! Why:
//! Every one of them needs a key,
//! a folder,
//! rules and stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class StoreForTests { standIn(name: string): string; swapFor(site: string): Swap }
//! ```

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
/// The checked name of a secret.
/// Why:
/// Messages say which secret they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The folder with the secrets.
/// Why:
/// The values are really written and read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfSecrets } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// ```
use crate::keeping_secrets_in_files::one_file_for_each_secret::FolderOfSecrets;

/// What:
/// The key.
/// Why:
/// Each test has a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// What:
/// Several master keys.
/// Why:
/// The service has them in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeys } from '../keeping_secrets_in_files/master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::master_keys::MasterKeys;

/// What:
/// A program and when it started.
/// Why:
/// Stand-ins are made for the program that runs the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from '../making_stand_ins/programs_that_are_running.ts';
/// ```
use crate::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// Making stand-ins.
/// Why:
/// The requests in the tests have them in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StandIns } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::StandIns;

/// What:
/// Replacing in one text.
/// Why:
/// It is what the tests are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Swap } from './replacing_stand_ins.ts';
/// ```
use crate::putting_secrets_into_requests::replacing_stand_ins::Swap;

/// What:
/// The checked rules.
/// Why:
/// They are read from a text as in real use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// What:
/// Everything that a request is prepared with.
/// Why:
/// The parts borrow from each other,
/// so one value has to own them all.
pub struct StoreForTests {
    /// The checked rules.
    pub rules: Rules,
    /// Makes and recognises stand-ins.
    pub stand_ins: StandIns,
    /// The encrypted values.
    pub secrets: FolderOfSecrets,
    /// What opens them.
    pub keys: MasterKeys,
}

/// The functions that the tests call.
impl StoreForTests {
    /// What:
    /// Makes a store with these rules and values.
    /// `entries` is what stands inside of `"secrets": { ... }`.
    /// Why:
    /// A test then shows only what matters for it.
    pub fn with(
        entries: &str,
        values: &[(&str, &[u8])],
    ) -> StoreForTests {
        let key: TheKey = TheKey::new_random();
        let secrets: FolderOfSecrets = FolderOfSecrets::at(fixture("requests"));
        for (name, value) in values {
            let checked: SecretName = SecretName::from_text(name).expect("this is a name");
            secrets
                .set(&checked, value, &key.for_writing())
                .expect("sets");
        }
        let source: String = format!("{{ \"secrets\": {{ {entries} }} }}");
        return StoreForTests {
            rules: Rules::read(&source, "/home/you").expect("the rules have no mistakes"),
            stand_ins: StandIns::new(&key, "today"),
            secrets,
            keys: MasterKeys::only(key),
        };
    }

    /// What:
    /// The stand-in of a secret for the program that runs the tests.
    /// Why:
    /// It counts for as long as the test runs.
    pub fn stand_in(
        &self,
        name: &str,
    ) -> String {
        let program: RunningProgram = RunningProgram::look_up(std::process::id())
            .expect("can look")
            .expect("is there");
        return self.stand_ins.make(
            &SecretName::from_text(name).expect("this is a name"),
            &program,
        );
    }

    /// What:
    /// Starts a request for a site.
    /// Why:
    /// The rules are looked up as the service does it.
    pub fn swap_for(
        &self,
        site: &str,
    ) -> Swap<'_> {
        return Swap::new(
            self.rules.for_site(site),
            &self.stand_ins,
            &self.secrets,
            &self.keys,
        );
    }
}
