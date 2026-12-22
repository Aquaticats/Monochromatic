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

/// Import serde's serializer for the typed reason text.
use serde::ser::{Serialize, Serializer};
use serde::de::{Deserialize, Deserializer, Error};

/// One use at the file that defines the item it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Use = { from: string; written: string; item: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Use {
    // The file that writes the path.
    pub from: String,
    // The path as that file writes it.
    pub written: String,
    // The item the path names, or `*` for a glob.
    pub item: String,
    // The file that defines the item.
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
    // No module chain of the crate holds the path's segments.
    NoModuleOfCrate,
    // No file the path reaches defines the named item.
    NoDefiningFile,
    // A re-export leads to another crate.
    ReexportOutside,
    // A private use alias carries the name and is not followed further.
    PrivateUseAlias,
}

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

impl Serialize for UnfollowedKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return serializer.serialize_str(self.text());
    }
}

impl<'de> Deserialize<'de> for UnfollowedKind {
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
    // The file that wrote the path.
    pub from: String,
    // The path as written.
    pub written: String,
    // Why the walk stopped.
    pub kind: UnfollowedKind,
}
