//! What:
//! All master keys that somebody has at hand.
//! Why:
//! Each secret is locked with one of them,
//! and the name of its file says with which.
//! One that is meant to stay on this computer cannot open what another one guards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class MasterKeys { find(name: MasterKeyName): TheKey | undefined }
//! ```

/// What:
/// The checked name of a master key.
/// Why:
/// Keys are found by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MasterKeyName } from './names_of_master_keys.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_master_keys::MasterKeyName;

/// What:
/// One key.
/// Why:
/// It does the opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheKey } from './the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// What:
/// Something that may have the key for a secret.
/// Why:
/// The service has several,
/// and the administrator reads only the one that is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface HasKeys { find(name: MasterKeyName): TheKey | undefined }
/// ```
pub trait HasKeys {
    /// The key with this name,
    /// if it is at hand.
    fn find(
        &self,
        name: &MasterKeyName,
    ) -> Option<&TheKey>;
}

/// What:
/// A single key is tried for everything.
/// Why:
/// Whoever has only one was asked for the right one before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// find() { return this; }
/// ```
impl HasKeys for TheKey {
    /// Gives itself.
    fn find(
        &self,
        _name: &MasterKeyName,
    ) -> Option<&TheKey> {
        return Some(self);
    }
}

/// What:
/// Several keys with their names.
/// Why:
/// There are a handful of them,
/// so looking through the list is fast enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MasterKeys { #keys: [MasterKeyName, TheKey][] = []; }
/// ```
#[derive(Default)]
pub struct MasterKeys {
    /// Each with its name.
    keys: Vec<(MasterKeyName, TheKey)>,
}

/// What:
/// Adding keys and asking for one.
/// Why:
/// Nothing here gives a key away as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MasterKeys { /* ... */ }
/// ```
impl MasterKeys {
    /// Just one,
    /// as the usual one of this computer.
    pub fn only(key: TheKey) -> MasterKeys {
        return MasterKeys {
            keys: vec![(MasterKeyName::this_computer(), key)],
        };
    }

    /// The names of all that are at hand.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for (name, _) in &self.keys {
            names.push(name.to_string());
        }
        return names;
    }

    /// Adds one.
    pub fn add(
        &mut self,
        name: MasterKeyName,
        key: TheKey,
    ) {
        self.keys.push((name, key));
    }

    /// What:
    /// The key for things that belong to this computer alone,
    /// such as the proofs of stand-ins.
    /// Without the usual one it is the first there is.
    /// Why:
    /// It has to be the same one after each start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ofThisComputer(): TheKey | undefined
    /// ```
    pub fn of_this_computer(&self) -> Option<&TheKey> {
        if let Some(usual) = self.find(&MasterKeyName::this_computer()) {
            return Some(usual);
        }
        return self
            .keys
            .iter()
            .min_by(|one, other| return one.0.cmp(&other.0))
            .map(|(_, key)| return key);
    }
}

/// What:
/// Finding one by its name.
/// Why:
/// The name comes from the file of a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// find(name: MasterKeyName) { return this.#keys.find(([own]) => own === name)?.[1]; }
/// ```
impl HasKeys for MasterKeys {
    /// Looks through the list.
    fn find(
        &self,
        name: &MasterKeyName,
    ) -> Option<&TheKey> {
        for (own_name, key) in &self.keys {
            if own_name == name {
                return Some(key);
            }
        }
        return None;
    }
}
