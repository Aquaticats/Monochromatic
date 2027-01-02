//! What:
//!     The systems a recipe prepares,
//!     the bases each knows and the recipe names mvm can use.
//! Why:
//!     `recipe.json` keys,
//!     base checks and name checks share one list of what mvm knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // system.ts
//! export type System = 'ubuntu' | 'cachyos' | 'windows';
//! ```

/// What:
///     `RecipeRefusal` is the error a bad name answers.
/// Why:
///     Name checking describes what is wrong with the recipe path in the caller's sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecipeRefusal } from './refusal.ts';
/// ```
use crate::refusal::RecipeRefusal;
/// What:
///     `Path` is a borrowed file path.
///     The sibling of `PathBuf`,
///     which owns one.
/// Why:
///     A refusal names the recipe path it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string;
/// ```
use std::path::Path;

/// What:
///     The image names mvm's registry already uses.
///     The sibling of `KNOWN_BASES`:
///     these may not be a recipe name and those are the bases a target may start from.
/// Why:
///     A recipe name equal to a built-in image would collide with mvm's own image names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REGISTRY_IMAGE_NAMES = ['alpine', 'fedora', 'reactos', 'ubuntu', 'ubuntu-plain', 'windows', 'windows-desktop', 'windows-plain', 'windows-desktop-plain', 'cachyos', 'cachyos-plain'];
/// ```
const REGISTRY_IMAGE_NAMES: [&str; 11] = [
    "alpine",
    "fedora",
    "reactos",
    "ubuntu",
    "ubuntu-plain",
    "windows",
    "windows-desktop",
    "windows-plain",
    "windows-desktop-plain",
    "cachyos",
    "cachyos-plain",
];

/// The bases each system of a recipe target may start from.
const UBUNTU_BASES: [&str; 2] = ["ubuntu", "ubuntu-plain"];
/// The bases CachyOS targets may start from.
const CACHYOS_BASES: [&str; 2] = ["cachyos", "cachyos-plain"];
/// The bases Windows targets may start from.
const WINDOWS_BASES: [&str; 4] = [
    "windows",
    "windows-plain",
    "windows-desktop",
    "windows-desktop-plain",
];

/// What:
///     `enum System` is the three systems a recipe prepares.
///     The siblings a reader might expect are a `String`,
///     which would accept any word,
///     and a `u8`,
///     which would carry no name.
/// Why:
///     `recipe.json` keys and the chosen target are one of these three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type System = 'ubuntu' | 'cachyos' | 'windows';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum System {
    /// The Ubuntu system.
    Ubuntu,
    /// The CachyOS system.
    Cachyos,
    /// The Windows system.
    Windows,
}

/// What:
///     The methods of `System`.
/// Why:
///     They map the three values to their words and back and list their bases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // System helper functions.
/// ```
impl System {
    /// What:
    ///     `fn word(self) -> &'static str` is the lowercase word of this system.
    ///     Its sibling is a cloned `String`,
    ///     which would allocate for one of three fixed words.
    /// Why:
    ///     `recipe.json` and the digest print the system as `ubuntu`,
    ///     `cachyos` or `windows`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// system.word(); // 'ubuntu'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            System::Ubuntu => "ubuntu",
            System::Cachyos => "cachyos",
            System::Windows => "windows",
        };
    }

    /// What:
    ///     `fn of_word(word: &str) -> Option<System>` maps a word back to a system.
    ///     The sibling of `word`,
    ///     which goes the other way.
    ///     `Option` is the present-or-nothing type whose siblings are `Result` and a sentinel.
    /// Why:
    ///     A manifest key or a chosen system word becomes a `System` or is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ofWord = (word: string): System | undefined => ['ubuntu', 'cachyos', 'windows'].includes(word) ? word as System : undefined;
    /// ```
    pub(crate) fn of_word(word: &str) -> Option<System> {
        return match word {
            "ubuntu" => Some(System::Ubuntu),
            "cachyos" => Some(System::Cachyos),
            "windows" => Some(System::Windows),
            _other => None,
        };
    }

    /// What:
    ///     `fn known_bases(self) -> &'static [&'static str]` lists the base names this system knows.
    ///     The sibling of `REGISTRY_IMAGE_NAMES`,
    ///     which lists names a recipe may not take.
    /// Why:
    ///     A target's base must be a base mvm can start on that system.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mirrors[system];
    /// ```
    fn known_bases(self) -> &'static [&'static str] {
        return match self {
            System::Ubuntu => UBUNTU_BASES.as_slice(),
            System::Cachyos => CACHYOS_BASES.as_slice(),
            System::Windows => WINDOWS_BASES.as_slice(),
        };
    }
}

/// What:
///     `fn base_is_known` tells whether a base word fits one system.
///     Its sibling is `of_word`,
///     which checks a system word.
/// Why:
///     A manifest's base from another system is refused as unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseIsKnown = (system: System, base: string) => system.knownBases().includes(base);
/// ```
pub(crate) fn base_is_known(
    system: System,
    base: &str,
) -> bool {
    for known in system.known_bases() {
        if *known == base {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether one byte of a recipe name is an ASCII letter,
///     digit or hyphen.
/// Why:
///     The plan lets a name hold letters,
///     digits and hyphens only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameByteAllowed = (byte: number) => /[A-Za-z0-9-]/.test(String.fromCharCode(byte));
/// ```
fn name_byte_is_allowed(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'-';
}

/// What:
///     Whether a name is one of mvm's built-in image names.
/// Why:
///     A recipe name may not collide with a registry image name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRegistryImageName = (name: string) => REGISTRY_IMAGE_NAMES.includes(name);
/// ```
fn is_registry_image_name(name: &str) -> bool {
    for known in REGISTRY_IMAGE_NAMES {
        if known == name {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn name_refusal` answers why a name mvm cannot use is refused,
///     or nothing when it may.
///     The sibling of `base_is_known`,
///     which checks a base word.
/// Why:
///     The name becomes the account's recipe and image name,
///     so a bad one is refused before any file is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameRefusal(recipePath: string, name: string): RecipeRefusal | undefined
/// ```
pub(crate) fn name_refusal(
    recipe_path: &Path,
    name: &str,
) -> Option<RecipeRefusal> {
    if name.is_empty() {
        return Some(RecipeRefusal::new(format!(
            "{}: recipe name \"{name}\" is empty",
            recipe_path.display()
        )));
    }
    for byte in name.bytes() {
        if !name_byte_is_allowed(byte) {
            return Some(RecipeRefusal::new(format!(
                "{}: recipe name \"{name}\" holds something other than letters, digits and hyphens",
                recipe_path.display()
            )));
        }
    }
    if is_registry_image_name(name) {
        return Some(RecipeRefusal::new(format!(
            "{}: recipe name \"{name}\" is a built-in image name",
            recipe_path.display()
        )));
    }
    return None;
}
