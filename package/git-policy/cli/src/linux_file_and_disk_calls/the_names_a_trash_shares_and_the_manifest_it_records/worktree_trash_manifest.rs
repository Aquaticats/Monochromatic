//! What:
//!  What a snapshot's leave-out made and moved,
//! with identities:
//! the trash directory it created,
//! each directory it renamed into it,
//! the copied Git administration the clone add exchanges for the pointer,
//! and whether the trash's set-aside directories stay until the worktree is removed.
//! Why:
//!  A name of forty hexadecimal digits proves nothing about who made a directory.
//! Only what the leave-out itself created or moved may be deleted,
//! so the leave-out writes down the identity of every object it put in the trash and the disposal
//!  deletes an object only when it is still the one written down.
//!  A ZFS clone's trash shares its blocks with the source snapshot,
//!  so removing its set-aside directories frees nothing;
//!  the copied Git administration the exchange set aside shares those blocks too,
//!  so the manifest marks that trash as kept until the worktree is removed
//!  and records the copied Git administration apart from those directories
//!  for the add's resume proof,
//!  while the service removes none of it.
//!  Directories moved out of an earlier add's trash that the source carried are counted apart:
//!  they are not what this add set aside,
//!  so the service still empties them and a worktree never passes an old trash on to the next one.
//!  The trailing entries a writer made during the fill are counted apart too,
//!  so a kept trash keeps the writer's file when the worktree is removed
//!  while the add's own leave-outs stay ordinary state of the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manifest = { name, trash: id, entries: [id0, id1], kept: false, copiedGit: undefined, inherited: 0, written: 0 }; // entry i is named `d${i}` in the trash
//! const copied = entryName(entries.length); // the copied Git administration's own name when recorded
//! const text = encodeManifest(manifest); const same = decodeManifest(name, text);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;

/// Separates the identities in the encoded manifest;
/// an encoded identity holds only digits,
/// colons and a minus sign.
const SEPARATOR: char = ';';

/// What:
///  The marker on the encoded trash identity that says the set-aside entries stay until the worktree is removed.
/// Why:
///   A manifest written before this marker existed has no kept trash,
///  so the marker is absent there and an old manifest still decodes as a trash the service empties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_PREFIX = 'k';
/// ```
const KEPT_PREFIX: char = 'k';

/// What:
///  The marker on the encoded copied Git administration's identity,
///  kept apart from the set-aside entries.
/// Why:
///   The copied administration is the one entry a ZFS clone's trash still has removed after the add,
///   and the service must tell it from the directories that stay until the worktree is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COPIED_GIT_PREFIX = 'g';
/// ```
const COPIED_GIT_PREFIX: char = 'g';

/// What:
///  The marker on the count of leading entries that were moved out of an earlier add's trash the source carried.
/// Why:
///   Those entries are not what this add set aside,
///  so a kept trash still has them emptied;
///  the count is a decimal number after this prefix,
///  and a manifest without it has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INHERITED_PREFIX = 'i';
/// ```
const INHERITED_PREFIX: char = 'i';

/// What:
///  The marker on the count of trailing entries a writer made during the fill.
/// Why:
///  The keep rule treats those entries as the person's work,
///  while the add's own leave-out entries stay state the worktree may take with it;
///  the count is a decimal number after this prefix,
///  and a manifest from before this count existed has none and keeps every non-inherited entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITTEN_PREFIX = 'w';
/// ```
const WRITTEN_PREFIX: char = 'w';

/// What:
///  The trash directory a leave-out made inside a new worktree and what it moved into it.
/// Why:
///   The disposal needs no scan of the directory it empties:
/// the manifest says which directory is the trash,
/// and which entries of it are the leave-out's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrashManifest = { name: string; trash: ObjectId; entries: ObjectId[]; kept: boolean; copiedGit?: ObjectId; inherited: number; written?: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TrashManifest {
    /// The name of the trash directory below the trash parent:
    /// forty lowercase hexadecimal digits.
    pub name: String,
    /// The identity of the trash directory,
    /// taken when the leave-out created it.
    pub trash: ObjectId,
    /// The identity of each directory moved into the trash,
    /// in the order moved;
    /// the entry at index `i` is named by `entry_name(i)`.
    pub entries: Vec<ObjectId>,
    /// Whether the set-aside directories stay in the trash until the worktree is removed,
    /// as a ZFS clone's do.
    pub(crate) kept: bool,
    /// The identity of the copied Git administration the clone's exchange moved into the trash,
    /// when the manifest still records it.
    /// Its entry is named `entry_name(self.entries.len())`,
    /// after the entries.
    pub(crate) copied_git: Option<ObjectId>,
    /// How many of the leading entries were moved out of an earlier add's trash that the source carried,
    /// rather than set aside by this add.
    pub(crate) inherited: usize,
    /// How many trailing entries were moved out of the worktree because somebody wrote them during the fill,
    /// or nothing when the manifest is from before this count existed.
    pub(crate) written: Option<usize>,
}

/// The name,
/// inside the trash directory,
/// of the entry moved `index`th.
pub fn entry_name(index: usize) -> String {
    return format!("d{index}");
}

/// Whether a name is one the leave-out gives a trash directory:
/// forty lowercase hexadecimal digits.
pub fn is_trash_name(name: &str) -> bool {
    return name.len() == 40 && name.bytes().all(is_lowercase_hexadecimal_digit);
}

/// What:
///  Whether a byte is a decimal digit or a lowercase letter from `a` to `f`.
/// Why:
///   A trash directory is named by forty such digits,
/// so any other byte means the name is not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9a-f]/.test(char)
/// ```
fn is_lowercase_hexadecimal_digit(byte: u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// Methods over a manifest.
impl TrashManifest {
    /// The manifest as the text a work item carries:
    /// the identity of the trash directory,
    /// then one identity per entry,
    /// then the copied Git administration's identity when one is recorded.
    pub fn encode(&self) -> String {
        // The kept marker rides on the trash identity so a manifest whose trash stays decodes differently from one the
        //  service empties, while a manifest without either marker keeps the old text.
        let mut parts: Vec<String> = vec![if self.kept {
            format!("{KEPT_PREFIX}{}", self.trash.encode())
        } else {
            self.trash.encode()
        }];
        parts.extend(self.entries.iter().map(ObjectId::encode));
        if self.inherited > 0 {
            parts.push(format!("{INHERITED_PREFIX}{}", self.inherited));
        }
        if let Some(written) = self.written {
            parts.push(format!("{WRITTEN_PREFIX}{written}"));
        }
        if let Some(copied) = self.copied_git {
            parts.push(format!("{COPIED_GIT_PREFIX}{}", copied.encode()));
        }
        return parts.join(&SEPARATOR.to_string());
    }

    /// The name inside the trash of the copied Git administration's entry,
    /// which is the entry after the set-aside ones.
    pub(crate) fn copied_entry_name(&self) -> String {
        return entry_name(self.entries.len());
    }

    /// What this manifest says the emptying may remove:
    /// every set-aside entry of a trash the service empties,
    /// plus the copied Git administration of a trash the service empties,
    /// and only the counted inherited entries of a kept trash.
    /// Why:
    ///   The service empties a snapshot's or copy's trash as before,
    /// while a ZFS clone's trash keeps its set-aside entries and its copied Git administration
    /// until the worktree is removed;
    /// only old trash entries moved in from an earlier add are emptied.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// manifest.removalTargets() // [{ name: 'd0', id }, ...] or [{ name: entryName(entries.length), id: copiedGit }] for an emptied trash
    /// ```
    pub(crate) fn removal_targets(&self) -> Vec<(String, ObjectId)> {
        let mut targets: Vec<(String, ObjectId)> = Vec::new();
        let ordinary: usize = if self.kept {
            self.inherited.min(self.entries.len())
        } else {
            self.entries.len()
        };
        for (index, entry) in self.entries.iter().take(ordinary).enumerate() {
            targets.push((entry_name(index), *entry));
        }
        if !self.kept
            && let Some(copied) = self.copied_git
        {
            targets.push((self.copied_entry_name(), copied));
        }
        return targets;
    }

    /// The manifest of the trash directory `name` from its encoded text;
    /// the reason is the error.
    pub fn decode(
        name: &str,
        text: &str,
    ) -> Result<TrashManifest, String> {
        if !is_trash_name(name) {
            return Err(format!("{name} is not the name of a trash directory"));
        }
        let mut parts = text.split(SEPARATOR);
        let Some(first) = parts.next() else {
            return Err(format!(
                "the record of the trash {name} does not say which directory it is"
            ));
        };
        // The kept marker precedes the trash identity; an old manifest has no marker and decodes as a trash the service
        //  empties, and a marker whose identity does not follow it is refused.
        let (kept, trash_text): (bool, &str) = match first.strip_prefix(KEPT_PREFIX) {
            Some(rest) => (true, rest),
            None => (false, first),
        };
        let Some(trash) = ObjectId::decode(trash_text) else {
            return Err(format!(
                "the record of the trash {name} does not say which directory it is"
            ));
        };
        let mut entries: Vec<ObjectId> = Vec::new();
        let mut copied_git: Option<ObjectId> = None;
        let mut inherited: usize = 0;
        let mut inherited_seen: bool = false;
        let mut written: Option<usize> = None;
        for part in parts {
            // The inherited count is one decimal number, and a manifest carries it once.
            if let Some(count_text) = part.strip_prefix(INHERITED_PREFIX) {
                if inherited_seen {
                    return Err(format!(
                        "the record of the trash {name} holds more than one inherited count"
                    ));
                }
                let Some(count) = count_text.parse::<usize>().ok() else {
                    return Err(format!(
                        "the record of the trash {name} holds an inherited count that cannot be read: {part}"
                    ));
                };
                inherited = count;
                inherited_seen = true;
                continue;
            }
            // The written count is one decimal number, and a manifest carries it once.
            if let Some(count_text) = part.strip_prefix(WRITTEN_PREFIX) {
                if written.is_some() {
                    return Err(format!(
                        "the record of the trash {name} holds more than one writer count"
                    ));
                }
                let Some(count) = count_text.parse::<usize>().ok() else {
                    return Err(format!(
                        "the record of the trash {name} holds a writer count that cannot be read: {part}"
                    ));
                };
                written = Some(count);
                continue;
            }
            // A copied-administration token is the one identity kept apart from the entries; only one is recorded and a
            //  second token is a damaged manifest.
            if let Some(identity_text) = part.strip_prefix(COPIED_GIT_PREFIX) {
                if copied_git.is_some() {
                    return Err(format!(
                        "the record of the trash {name} holds more than one copied Git administration"
                    ));
                }
                let Some(identity) = ObjectId::decode(identity_text) else {
                    return Err(format!(
                        "the record of the trash {name} holds a copied administration that cannot be read: {part}"
                    ));
                };
                copied_git = Some(identity);
                continue;
            }
            let Some(identity) = ObjectId::decode(part) else {
                return Err(format!(
                    "the record of the trash {name} holds an identity that cannot be read: {part}"
                ));
            };
            entries.push(identity);
        }
        if inherited > entries.len() {
            return Err(format!(
                "the record of the trash {name} says more entries were inherited than it records"
            ));
        }
        if let Some(count) = written
            && count > entries.len().saturating_sub(inherited)
        {
            return Err(format!(
                "the record of the trash {name} says more entries were written than it records apart from the inherited ones"
            ));
        }
        return Ok(TrashManifest {
            name: name.to_string(),
            trash,
            entries,
            kept,
            copied_git,
            inherited,
            written,
        });
    }
}

/// Manifest controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_trash_manifest_tests.rs"]
mod tests;
