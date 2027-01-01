//! What:
//! What the rules file may hold,
//! as types that are filled in from the file.
//! Why:
//! The types are the whole description of the format.
//! A key that is not in them is a mistake,
//! so a mistyped one never passes unnoticed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RulesFile = { secrets?: Record<string, WrittenSecret>; appPasswords?: Record<string, WrittenAppPassword> };
//! ```

/// What:
/// Import an object that keeps its entries as a list.
/// `monochromatic-jsonc-edit` is the JSONC library of this repository.
/// Why:
/// Two entries of the same name must both be seen.
/// Otherwise the second would quietly replace the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncPairs<T> = [string, T][];
/// ```
use monochromatic_jsonc_edit::JsoncPairs;

/// What:
/// Import the promise of a type that it can be read.
/// `#[derive(Deserialize)]` above a type writes the reading code while the program is built.
/// Why:
/// Nothing here walks through the file by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as v from 'valibot';
/// ```
use serde::Deserialize;

/// What:
/// The whole file.
/// `rename_all` makes `app_passwords` here `appPasswords` in the file,
/// `deny_unknown_fields` refuses every other key,
/// and `default` allows leaving a part out.
/// Why:
/// Secrets and app passwords are two lists,
/// because one app password can be good for several secrets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RulesFile = { secrets?: Record<string, WrittenSecret>; appPasswords?: Record<string, WrittenAppPassword> };
/// ```
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct RulesFile {
    /// One entry for each secret that programs may use.
    pub secrets: JsoncPairs<WrittenSecret>,
    /// One entry for each app password.
    pub app_passwords: JsoncPairs<WrittenAppPassword>,
}

/// What:
/// What is written about one secret.
/// Why:
/// Everything may be left out here.
/// Which parts need each other is checked later,
/// where the message can say more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenSecret = { goesTo?: string[]; sentIn?: string[]; /* ... */ };
/// ```
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct WrittenSecret {
    /// The sites that get the real value.
    pub goes_to: Vec<String>,
    /// The headers it is sent in.
    pub sent_in: Vec<String>,
    /// The fields of the address it is sent in,
    /// such as `key` in `?key=...`.
    pub sent_in_address: Vec<String>,
    /// The texts in front of it when it is a part of the path,
    /// such as `/bot` in `/bot<secret>/getMe`.
    pub sent_in_path: Vec<String>,
    /// The fields of a JSON text or a form it is sent in.
    pub sent_in_text: Vec<String>,
    /// More variables that hold the same stand-in.
    pub also_called: Vec<String>,
    /// Programs that get the real value,
    /// and can then only reach the sites in `goes_to`.
    pub real_value_for: Vec<String>,
    /// Programs that get the real value and can reach everything.
    pub real_value_without_limits_for: Vec<String>,
    /// Whether it is a key for SSH that the service signs with.
    pub ssh_key: bool,
    /// The folders in which terminals and programs have it,
    /// or none if they have it everywhere.
    pub in_folders: Vec<String>,
}

/// What:
/// What is written about one app password.
/// Why:
/// The password itself is not here,
/// and only its hash is kept elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenAppPassword = { apps: string[]; read: string[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WrittenAppPassword {
    /// The programs that may use it.
    pub apps: Vec<String>,
    /// The secrets it is good for.
    pub read: Vec<String>,
    /// The labels of AppArmor or SELinux that such a program has to have,
    /// or none if the label does not matter.
    #[serde(default)]
    pub labels: Vec<String>,
}
