//! What:
//!     The public shape of a read recipe and its first stub answer.
//! Why:
//!     The tests of the public surface start before the reader is written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recipe.ts
//! export const MAX_RECIPE_BYTES: number = 0;
//! export function readRecipe(path: string, name: string, system?: string): Recipe { throw new Error('not implemented'); }
//! ```

/// What:
///     `fmt` and its `Display` and `Formatter` names write one value as text.
/// Why:
///     A refusal is printed by `Display`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: String(error.message).
/// ```
use std::fmt::{
    self,
    Display,
    Formatter,
};
/// What:
///     `Path` is a borrowed file path.
/// Why:
///     The reader is handed a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string;
/// ```
use std::path::Path;

/// What:
///     The largest recipe a machine can be sent,
///     in bytes.
/// Why:
///     One file of a gigabyte is refused before its bytes reach memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RECIPE_BYTES = 0;
/// ```
pub const MAX_RECIPE_BYTES: usize = 0;

/// What:
///     The system a recipe target prepares.
/// Why:
///     The three values are the keys `recipe.json` accepts and the systems the plan names.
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

/// The methods of `System`.
impl System {
    /// What:
    ///     The lowercase word of this system.
    /// Why:
    ///     The digest and every sentence print the word `recipe.json` uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// system.word();
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            System::Ubuntu => "ubuntu",
            System::Cachyos => "cachyos",
            System::Windows => "windows",
        };
    }
}

/// What:
///     One file of a recipe:
///     its relative path,
///     its bytes,
///     its digest and whether it may be executed.
/// Why:
///     A caller copies these bytes into the guest and the digest covers all four facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecipeFile = { path: string; executable: boolean; bytes: Uint8Array; sha256: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct RecipeFile {
    /// Relative path inside the recipe folder,
    /// with `/` separators.
    pub path: String,
    /// Whether any execute bit is set on the file.
    pub executable: bool,
    /// The file's bytes.
    pub bytes: Vec<u8>,
    /// Lower-case hexadecimal SHA-256 of the file's bytes.
    pub sha256: String,
}

/// What:
///     One checked recipe:
///     its name,
///     chosen system,
///     base,
///     script,
///     digest and files.
/// Why:
///     A bake needs the chosen target and every file,
///     and the image name needs the digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recipe = { name: string; system: System; base: string; script: string; digest: string; files: RecipeFile[] };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct Recipe {
    /// The caller's name for this recipe.
    pub name: String,
    /// The system the chosen target prepares.
    pub system: System,
    /// The base image or template name the chosen target starts from.
    pub base: String,
    /// Relative path of the chosen target's script.
    pub script: String,
    /// Lower-case hexadecimal digest naming what a machine would run.
    pub digest: String,
    /// Every file of the recipe,
    /// sorted by path.
    pub files: Vec<RecipeFile>,
}

/// What:
///     A refusal sentence naming the file and what is wrong with it.
/// Why:
///     A caller prints the sentence as it is and a person can find the file it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecipeRefusal extends Error {}
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct RecipeRefusal {
    /// The sentence.
    message: String,
}

/// The constructor of `RecipeRefusal`.
impl RecipeRefusal {
    /// What:
    ///     Builds a refusal from its sentence.
    /// Why:
    ///     Every check in this crate answers one of these.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecipeRefusal(message);
    /// ```
    pub(crate) fn new(message: String) -> RecipeRefusal {
        return RecipeRefusal {
            message,
        };
    }
}

/// The `Display` implementation of `RecipeRefusal`.
impl Display for RecipeRefusal {
    /// What:
    ///     Writes the refusal's sentence.
    /// Why:
    ///     `to_string` and printing show the same words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString() { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

/// The `Error` implementation of `RecipeRefusal`.
impl std::error::Error for RecipeRefusal {}

/// What:
///     Reads a recipe folder or one script and returns its checked shape and digest.
/// Why:
///     This is the crate's one entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecipe(path: string, name: string, system?: string): Recipe
/// ```
pub fn read_recipe(
    _recipe_path: &Path,
    _name: &str,
    _system: Option<&str>,
) -> Result<Recipe, RecipeRefusal> {
    return Err(RecipeRefusal::new(String::from("not implemented")));
}
