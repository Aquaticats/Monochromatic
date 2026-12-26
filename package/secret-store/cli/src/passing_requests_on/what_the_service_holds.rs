//! What:
//! Everything that a connection needs from the service.
//! Why:
//! It is made once at the start and shared by all connections.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Held = { rules: RulesOnDisk; standIns: StandIns; /* ... */ };
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// The count is shared with every open connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// Making certificates for sites.
/// Why:
/// Every connection to a site in the rules needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SiteCertificates } from '../certificates_for_sites/the_authority.ts';
/// ```
use crate::certificates_for_sites::the_authority::SiteCertificates;

/// What:
/// The hashes of app passwords.
/// Why:
/// An app proves with its password that it may have a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderOfAppPasswords } from '../keeping_secrets_in_files/app_passwords.ts';
/// ```
use crate::keeping_secrets_in_files::app_passwords::FolderOfAppPasswords;

/// What:
/// The folder with the secrets.
/// Why:
/// A secret is read when a request needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderOfSecrets } from '../keeping_secrets_in_files/one_file_for_each_secret.ts';
/// ```
use crate::keeping_secrets_in_files::one_file_for_each_secret::FolderOfSecrets;

/// What:
/// The key that opens a secret.
/// Why:
/// It never leaves the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::master_keys::MasterKeys;

/// What:
/// Making and recognising stand-ins.
/// Why:
/// They are what programs send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StandIns } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::StandIns;

/// What:
/// Counting what the service is doing.
/// Why:
/// It must not stop while a connection is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './how_busy_it_is.ts';
/// ```
use crate::passing_requests_on::how_busy_it_is::Work;

/// What:
/// The terminals that got stand-ins.
/// Why:
/// The service stays while one of them is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenTerminals } from './terminals_that_are_open.ts';
/// ```
use crate::passing_requests_on::terminals_that_are_open::OpenTerminals;

/// What:
/// The way to the real sites.
/// Why:
/// All connections share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Outside } from './the_outside.ts';
/// ```
use crate::passing_requests_on::the_outside::Outside;

/// What:
/// The rules as they are now.
/// Why:
/// Each request asks for them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RulesOnDisk } from '../reading_the_rules/rules_on_disk.ts';
/// ```
use crate::reading_the_rules::rules_on_disk::RulesOnDisk;

/// What:
/// What the service holds.
/// Why:
/// Nothing in it changes while the service runs,
/// except what `rules` remembers of its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Held = { rules: RulesOnDisk; standIns: StandIns; secrets: FolderOfSecrets; keys: MasterKeys; certificates: SiteCertificates; outside: Outside };
/// ```
pub struct Held {
    /// Where each secret may go.
    pub rules: RulesOnDisk,
    /// Makes and recognises stand-ins.
    pub stand_ins: StandIns,
    /// The encrypted secrets.
    pub secrets: FolderOfSecrets,
    /// The hashes of the app passwords.
    pub app_passwords: FolderOfAppPasswords,
    /// What opens the secrets.
    pub keys: MasterKeys,
    /// Makes certificates for the sites in the rules.
    pub certificates: SiteCertificates,
    /// The way to the real sites.
    pub outside: Outside,
    /// What the service is doing at the moment.
    pub work: Arc<Work>,
    /// The terminals that it stays for.
    pub terminals: Arc<OpenTerminals>,
}
