//! What:
//!  The records one followed use and one unfollowed use carry.
//! Why:
//!  The reading,
//!  the defining-file walk,
//!  the folder pairs and the printed lines all name the same use record,
//!  and a stop carries one of four typed reasons rather than a bare string.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-uses.ts (record shapes)
//! ```

/// Import serde's two traits and the custom-error trait for the typed reason text.
///
/// What:
///  `Deserialize` rebuilds `UnfollowedKind` from its sentence,
///  `Deserializer` is the reader serde hands a `deserialize` method,
///  `Error` gives the custom-error constructor a refused sentence answers with,
///  and `Serialize` turned the kind into text;
///  `Serializer` on the line above is the writer side.
/// Why:
///  the JSON copy of the reading spells each reason with its own sentence,
///  and refuses an unknown sentence by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text); // 'no module of the crate holds the path' | ...
/// ```
use serde::de::{
    Deserialize,
    Deserializer,
    Error,
};
/// Import serde's serializer for the typed reason text.
use serde::ser::{
    Serialize,
    Serializer,
};

/// One use at the file that defines the item it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Use = { from: string; written: string; item: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Use {
    /// The file that writes the path.
    pub from: String,
    /// The path as that file writes it,
    /// with `::*` at the end of a glob.
    pub written: String,
    /// The item the path names,
    /// or `*` for a glob.
    pub item: String,
    /// The file that defines the item.
    pub to: String,
}

/// The four kinds of use the reading cannot follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnfollowedKind =
///   | 'no module of the crate holds the path'
///   | 'the item is defined in no file the path reaches'
///   | 'a re-export leads outside the crate'
///   | 'a private `use` of the file carries the name';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnfollowedKind {
    /// No module chain of the crate holds the path's segments,
    /// so the tree names no file for it.
    NoModuleOfCrate,
    /// No file the path reaches defines the named item,
    /// and the walk found the name nowhere in the crate.
    NoDefiningFile,
    /// A re-export along the path leads to another crate,
    /// so the defining file is outside the ones read.
    ReexportOutside,
    /// A private use of the file carries the name as an alias,
    /// and the walk does not follow a private use further.
    PrivateUseAlias,
}

/// What:
///  `impl UnfollowedKind` spells one reason as the sentence the records and printed lines use.
/// Why:
///  the report's unfollowed lines and the JSON copy must use the captured wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// kind; // the sentence itself is the value
/// ```
impl UnfollowedKind {
    /// The sentence the records and printed lines spell this reason with.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind === 'a private `use` of the file carries the name' ? kind : ...;
    /// ```
    pub fn text(self) -> &'static str {
        return match self {
            UnfollowedKind::NoModuleOfCrate => "no module of the crate holds the path",
            UnfollowedKind::NoDefiningFile => "the item is defined in no file the path reaches",
            UnfollowedKind::ReexportOutside => "a re-export leads outside the crate",
            UnfollowedKind::PrivateUseAlias => "a private `use` of the file carries the name",
        };
    }
}

/// What:
///  `impl Serialize for UnfollowedKind` writes the reason as its sentence.
/// Why:
///  the JSON copy of the reading spells the same reason the printed line does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(this);
/// ```
impl Serialize for UnfollowedKind {
    /// What:
    ///  write `text()` of this reason as one JSON string.
    /// Why:
    ///  the reason's sentence is its own value in the captured record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.stringify(this);
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return serializer.serialize_str(self.text());
    }
}

/// What:
///  `impl Deserialize for UnfollowedKind` reads one of the four sentences as its reason
///  and refuses any other text.
/// Why:
///  a fixture's JSON reading names each stop with the sentence the report prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// kind === 'no module of the crate holds the path' ? 'no module' : ... : throw new Error(...);
/// ```
impl<'de> Deserialize<'de> for UnfollowedKind {
    /// What:
    ///  read one text and answer the reason whose sentence equals it,
    ///  or an error sentence naming an unknown text.
    /// Why:
    ///  a misspelled reason in a fixture file must fail by name instead of standing for no reason.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.parse(text);
    /// ```
    fn deserialize<D>(deserializer: D) -> Result<UnfollowedKind, D::Error>
    where
        D: Deserializer<'de>,
    {
        let text: String = String::deserialize(deserializer)?;
        return match text.as_str() {
            "no module of the crate holds the path" => Ok(UnfollowedKind::NoModuleOfCrate),
            "the item is defined in no file the path reaches" => Ok(UnfollowedKind::NoDefiningFile),
            "a re-export leads outside the crate" => Ok(UnfollowedKind::ReexportOutside),
            "a private `use` of the file carries the name" => Ok(UnfollowedKind::PrivateUseAlias),
            _ => Err(D::Error::custom(format!("unknown unfollowed kind: {text}"))),
        };
    }
}

/// One use the reading could not follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Unfollowed = { from: string; written: string; kind: UnfollowedKind };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unfollowed {
    /// The file that wrote the path.
    pub from: String,
    /// The path as it was written in that file.
    pub written: String,
    /// Why the walk stopped at this path.
    pub kind: UnfollowedKind,
}
