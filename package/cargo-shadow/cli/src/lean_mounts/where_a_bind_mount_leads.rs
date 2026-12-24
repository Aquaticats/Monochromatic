//! What:
//! What one line of `/proc/self/mountinfo` says about the folder it mounts and about where that folder stands in its file
//! system,
//! and where a bind mount's line leads:
//! the folder in this process's namespace whose contents the bind shows.
//! Why:
//! A line names the folder inside its file system that the mount shows,
//! in the fourth field,
//! as well as the mount point,
//! in the fifth.
//! A line whose fourth field is not `/` is a mount of a subtree,
//! which a bind mount makes,
//! and the subtree is reached in this namespace as a folder of each mount of the same file system plus that field.
//! So a workspace below such a mount point that is missing may lie inside a file system that is away,
//! under a folder this tool's record of mount points names,
//! and a pass that read only the fifth field of the line could not ask the record about it
//! (H-2 of the second-pass read of `0.1.5-alpha.30`,
//! issue 6843).
//! The line's own fields are `proc_pid_mountinfo(5)`:
//! `<id> <parent> <major>:<minor> <root> <mount point> <options> [optional fields] - <file system> <source> <super options>`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountLine = { point: string; root: string; device: string }
//! export const mountTableLines = (text: string): MountLine[]
//! export type WhereTheBindsLead = Map<string, string[]>
//! export const whereTheBindsLead = (lines: MountLine[]): WhereTheBindsLead
//! export const sourcesOf = (leads: WhereTheBindsLead, point: string): string[]
//! ```

/// What:
/// `use super::declared_and_mounted::unescaped;` imports the function that undoes the octal escapes the kernel writes.
/// Why:
/// The fourth and fifth fields are escaped the same way,
/// so a root whose name holds a space has to be read as the name the file system holds before it is joined to a mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unescaped } from './declared_and_mounted.ts'
/// ```
use super::declared_and_mounted::unescaped;
/// What:
/// `use std::collections::HashMap;` imports the hash table that answers,
/// for one mount point,
/// the folders a bind of it shows.
/// Why:
/// The rule asks that question once for every folder above every path,
/// so the answer has to be a lookup of the mount point's bytes rather than a walk over the table's lines.
/// The sibling a reader might expect is `BTreeMap`,
/// which keeps its keys sorted and costs a comparison per level of every lookup,
/// and nothing here iterates the map,
/// so there is no order for a hash to lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers: Map<string, string[]> = new Map()
/// ```
use std::collections::HashMap;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed path a folder is and the owned one the map keeps.
/// Why:
/// A lookup is asked about a folder a reading already holds,
/// and every answer outlives that question,
/// so the keys and the folders are owned.
/// The siblings a reader might expect are `String` and `&str`,
/// which would lose the meaning that these bytes are a path and would have to be joined by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub(super) struct MountLine` is what one line of the mount table says about its mount:
/// the folder it is mounted at,
/// the folder inside its file system that it shows,
/// and the file system it is a mount of.
/// Why:
/// The folder a pass asks about is the mount point alone,
/// and the two other fields are what tell a bind mount from a whole file system:
/// a subtree mounted at a folder shows the folder of the file system's own mount plus that subtree.
/// The device number is kept as the text the kernel wrote,
/// `major:minor`,
/// because two mounts of one file system are compared by it and nothing here reads its two numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountLine = { point: string; root: string; device: string; fileSystem: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct MountLine {
    /// The folder the mount is mounted at,
    /// which is the line's fifth field,
    /// unescaped.
    pub(super) point: PathBuf,
    /// The folder inside the mounted file system that this mount shows,
    /// which is the line's fourth field,
    /// unescaped:
    /// `/` for a whole file system,
    /// and the folder of a bind mount's source for a subtree.
    pub(super) root: PathBuf,
    /// The file system this is a mount of,
    /// as the kernel writes its two device numbers.
    pub(super) device: String,
    /// The file system this is a mount of,
    /// as the kernel writes its type in the field after the separator,
    /// which is `autofs` for an automount point's trigger.
    pub(super) file_system: String,
    /// What is mounted,
    /// as the kernel writes it in the second field after the separator:
    /// a device,
    /// and for ZFS the dataset's name.
    pub(super) source: String,
}

/// What:
///     `fn source_of` is what one row of the mount table mounts,
///     or an empty text.
/// Why:
///     For ZFS it is the dataset,
///     whose pool the record keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourceOf = (line: string): string => unescaped(line.split(' - ')[1]?.split(' ')[1] ?? '');
/// ```
fn source_of(line: &str) -> String {
    // `let Some(..) else` answers an empty text for a row with no separator.
    let Some((_before, after)) = line.split_once(" - ") else {
        return String::new();
    };
    // `nth(1)` is the second word; `unwrap_or_default` gives an empty one when there is none.
    return unescaped(after.split(' ').nth(1).unwrap_or_default());
}

/// What:
/// `pub(super) fn mount_table_lines(text: &str) -> Vec<MountLine>` reads every line of the mount table that names a mount point,
/// with the folder inside its file system that it shows and the file system it is a mount of.
/// Why:
/// The rule asks the record of mount points about the folder a bind mount leads into,
/// and that folder is read from these three fields and no others;
/// the type after the separator is read beside them for one reason:
/// the one thing the rule tells by it is an automount point,
/// whose trigger is a mount of its own,
/// and whose daemon answers for every lookup below the point
/// (L-1 of the second-pass read of `0.1.5-alpha.32`).
/// A line with fewer than five fields names no mount point and is skipped,
/// which is the same answer `mounted_mount_points` gives the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountTableLines = (text: string): MountLine[] => text.split('\n').filter((l) => l !== '').map((l) => l.split(' ')).filter((f) => f.length >= 5 && f[2] !== '' && f[3] !== '' && f[4] !== '').map((f) => ({ device: f[2], root: unescaped(f[3]), point: unescaped(f[4]), fileSystem: f.slice(f.indexOf('-') + 1)[0] }));
/// ```
pub(super) fn mount_table_lines(text: &str) -> Vec<MountLine> {
    // What: `lines` collects one entry per line that names a mount point.
    // Why: the answer is one entry a line, in the file's own order, so a caller can build the lookups it needs from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: MountLine[] = []
    // ```
    let mut lines: Vec<MountLine> = Vec::new();
    for line in text.lines() {
        // What: `fields` walks this line's words, which the kernel separates with one space each and never with a space inside
        // a field, because a name that holds a space is escaped.
        // Why: the three fields this reader wants are three whole words, and a split on the space is how the file's own
        // format keeps them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split(' ')
        // ```
        let mut fields: std::str::Split<'_, char> = line.split(' ');
        // What: `fields.nth(2)` skips the line's identifier and its parent's and answers the device numbers, or `None` for a
        // line too short to hold them.
        // Why: a line that names no device is no line of this format, and the `?`-less match below skips it rather than
        // reading a word that is not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const device = fields[2]
        // ```
        let Some(device) = fields.nth(2) else {
            continue;
        };
        // What: `root` is the next word after the device, which is the folder inside the file system that this mount shows.
        // Why: it is the field the state this reader answers is built on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = fields[3]
        // ```
        let Some(root) = fields.next() else {
            continue;
        };
        // What: `point` is the word after the root, which is the folder the mount is mounted at.
        // Why: it is the key every question about this mount is asked with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const point = fields[4]
        // ```
        let Some(point) = fields.next() else {
            continue;
        };
        if device.is_empty() || root.is_empty() || point.is_empty() {
            continue;
        }
        // What: `file_system` is the first word after the separator, which is the type of the file system this mount is a mount of.
        // Why: `proc_pid_mountinfo(5)` ends the optional fields at a single hyphen and puts the type first after it,
        // so the type is found there rather than by counting fields a line may carry any number of.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fileSystem = line.split(' - ')[1]?.split(' ')[0] ?? ''
        // ```
        let file_system: &str = line
            .split_once(" - ")
            .map(|after| {
                return after.1;
            })
            .and_then(|rest| {
                return rest.split(' ').next();
            })
            .unwrap_or_default();
        // What: `lines.push(...)` adds this line's three fields, with the two paths unescaped, to the answer.
        // Why: the caller compares the paths with folders, and the kernel's escaped spelling of a space is not that folder's
        // name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push({ device, root: unescaped(root), point: unescaped(point) })
        // ```
        lines.push(MountLine {
            device: device.to_owned(),
            root: PathBuf::from(unescaped(root)),
            point: PathBuf::from(unescaped(point)),
            file_system: file_system.to_owned(),
            // The second word after the separator is the source: the device, or for ZFS the dataset.
            source: source_of(line),
        });
    }
    // What: `lines` is the answer: one entry a line that names a mount point.
    // Why: the caller builds its lookups from it and asks nothing else of the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines
    // ```
    return lines;
}

/// What:
/// `pub(super) struct WhereTheBindsLead` is,
/// for every mount point the table names for a subtree of a file system,
/// the folders of this process's namespace that the mount shows.
/// Why:
/// The rule asks a mount point whether a file system is mounted there now,
/// and a bind mount answers yes while the file system its folder was taken from may be away:
/// the folders at or above where the bind leads are what the register and the record of mount points have to be asked about,
/// and a lookup of the mount point's bytes is how they are found for every path of a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereTheBindsLead = Map<string, string[]>
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct WhereTheBindsLead {
    /// One entry per mount point whose line mounts a subtree rather than a whole file system,
    /// from that folder to the folders of this namespace the mount shows.
    by_point: HashMap<PathBuf, Vec<PathBuf>>,
}

/// What:
/// `impl WhereTheBindsLead` builds the lookups from a reading of the table and answers one mount point's folders.
/// Why:
/// The question is asked for every folder above every path,
/// and none of them may walk the table's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourcesOf = (leads: WhereTheBindsLead, point: string): string[] => leads.get(point) ?? []
/// ```
impl WhereTheBindsLead {
    /// What:
    /// `pub(super) fn none() -> WhereTheBindsLead` is the answer for a reading that no bind mount was read from:
    /// no mount point leads anywhere new.
    /// Why:
    /// A table a control hands in names mount points and no line of a file,
    /// and this tool's reading of the register and of its own record names folders that are no mount table's lines,
    /// so the two of them answer this shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const none = (): WhereTheBindsLead => new Map()
    /// ```
    pub(super) fn none() -> WhereTheBindsLead {
        // What: `WhereTheBindsLead` with an empty map is the answer that no mount point leads anywhere.
        // Why: every lookup then answers none, which is the reading of a table with no bind mount in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Map()
        // ```
        return WhereTheBindsLead {
            // What: `HashMap::new()` is an empty map of mount points to the folders they show.
            // Why: a reading with no bind mount has no entry, and the map is built as the one place they are looked up.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // new Map()
            // ```
            by_point: HashMap::new(),
        };
    }

    /// What:
    /// `pub(super) fn sources_of(&self, point: &Path) -> &[PathBuf]` is the folders a bind mount at this mount point shows,
    /// and nothing for a mount point of a whole file system.
    /// Why:
    /// The rule asks this about a mount point the table named,
    /// and an empty answer is the ordinary mount of a whole file system,
    /// which needs no folder of the record to be looked at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const sourcesOf = (s: WhereTheBindsLead, point: string): string[] => s.get(point) ?? []
    /// ```
    pub(super) fn sources_of(
        &self,
        point: &Path,
    ) -> &[PathBuf] {
        return match self.by_point.get(point) {
            // What: `sources.as_slice()` lends the folders kept for this mount point.
            // Why: the caller walks them and copies what it needs, so a borrowed slice is the whole answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sources
            // ```
            Some(sources) => sources.as_slice(),
            // What: `&[]` is the empty slice a mount point of a whole file system answers.
            // Why: there is no folder to ask the register or the record about, and the caller's loop does nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return []
            // ```
            None => {
                return &[];
            }
        };
    }
}

/// What:
/// `pub(super) fn where_the_binds_lead(lines: &[MountLine]) -> WhereTheBindsLead` works out,
/// for every line that mounts a subtree,
/// every folder of this namespace that its source stands at.
/// Why:
/// Taking the file system's own root away leaves the bind shown and the folder its source was taken from out of the mount
/// table,
/// so the only place the file system's own mount point still stands is this tool's record,
/// and the folder the record has to be asked about is this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whereTheBindsLead = (lines: MountLine[]): WhereTheBindsLead => { const byPoint = new Map<string, string[]>(); for (const line of lines) { for (const base of lines) { if (base.device !== line.device || !line.root.startsWith(base.root)) continue; const rest = line.root.slice(base.root.length); if (rest === '') continue; const sources = byPoint.get(line.point) ?? []; const source = join(base.point, rest); if (!sources.includes(source)) sources.push(source); byPoint.set(line.point, sources); } } return byPoint; };
/// ```
pub(super) fn where_the_binds_lead(lines: &[MountLine]) -> WhereTheBindsLead {
    // What: `by_point` collects, for each mount point of a subtree, the folders of this namespace its source names.
    // Why: the answer is one lookup a mount point, and a mount can be reached through more than one mount of its file
    // system, which is why the value is a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byPoint: Map<string, string[]> = new Map()
    // ```
    let mut by_point: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();
    for line in lines {
        // What: `rest_of_the_root` is this line's root with the root of each mount of its own file system taken off, one entry a
        // mount, and it is where the folders of this namespace start from.
        // Why: each of those mounts places that root in this namespace, and every one of them is a folder the register or the
        // record may name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const base of lines.filter((m) => m.device === line.device)) { const rest = line.root.slice(base.root.length); ... }
        // ```
        for base in lines {
            if base.device != line.device {
                continue;
            }
            // What: `rest` is this line's root with the base's root taken off, and `Err` is a root that does not start with it.
            // Why: a mount of another subtree places no folder this mount shows, and the question about it would be about no folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rest = line.root.startsWith(base.root) ? line.root.slice(base.root.length) : undefined; if (rest === undefined) continue
            // ```
            let Ok(rest) = line.root.strip_prefix(&base.root) else {
                continue;
            };
            // What: `rest.as_os_str().is_empty()` skips the line whose root is this root itself.
            // Why: two lines whose roots are one folder are two mounts of one subtree, and neither places the other; the folder this
            // mount shows is then no folder below the other mount.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (rest === '') continue
            // ```
            if rest.as_os_str().is_empty() {
                continue;
            }
            // What: `source` is the folder of this namespace that this mount shows: this mount's point of the file system plus the
            // folder inside it.
            // Why: it is the folder the register and the record have to be asked about, and the folder a person can mount.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const source = join(base.point, rest)
            // ```
            let source: PathBuf = base.point.join(rest);
            // What: `sources` is this mount point's list, made when the first folder is found for it.
            // Why: one line is one entry, and a mount reached through two mounts of its file system needs both folders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sources = byPoint.get(line.point) ?? []
            // ```
            let sources: &mut Vec<PathBuf> = by_point.entry(line.point.clone()).or_default();
            // What: `sources.contains(&source)` keeps one entry per folder.
            // Why: two mounts of one file system can both stand at the same folder, and asking the record twice costs a lookup for
            // nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!sources.includes(source)) sources.push(source)
            // ```
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
    }
    return WhereTheBindsLead {
        by_point,
    };
}

/// The tests of the two readings and of where a bind mount leads.
#[cfg(test)]
#[path = "where_a_bind_mount_leads_tests.rs"]
mod where_a_bind_mount_leads_tests;
