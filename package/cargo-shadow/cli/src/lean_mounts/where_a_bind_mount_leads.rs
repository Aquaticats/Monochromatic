//! What:
//! What one line of `/proc/self/mountinfo` says about the folder it mounts and about where that folder stands in its file
//! system,
//! and where a bind mount's line leads: the folder in this process's namespace whose contents the bind shows.
//! Why:
//! A line names the folder inside its file system that the mount shows,
//! in the fourth field,
//! as well as the mount point,
//! in the fifth.
//! A line whose fourth field is not `/` is a mount of a subtree,
//! which a bind mount makes,
//! and the subtree is reached in this namespace as the folder of another mount of the same file system plus that field.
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
/// `use std::collections::HashMap;` imports the hash table that answers, for one mount point, the folders a bind of it shows.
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
/// type MountLine = { point: string; root: string; device: string }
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
}

/// What:
/// `pub(super) fn mount_table_lines(text: &str) -> Vec<MountLine>` reads every line of the mount table that names a mount point,
/// with the folder inside its file system that it shows and the file system it is a mount of.
/// Why:
/// The rule asks the record of mount points about the folder a bind mount leads into,
/// and that folder is read from these three fields and no others.
/// A line with fewer than five fields names no mount point and is skipped,
/// which is the same answer `mounted_mount_points` gives the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountTableLines = (text: string): MountLine[] => text.split('\n').filter((l) => l !== '').map((l) => l.split(' ')).filter((f) => f.length >= 5 && f[2] !== '' && f[3] !== '' && f[4] !== '').map((f) => ({ device: f[2], root: unescaped(f[3]), point: unescaped(f[4]) }));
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
/// `pub(super) struct WhereTheBindsLead` is, for every mount point the table names for a subtree of a file system,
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
            },
        };
    }
}

/// What:
/// `pub(super) fn where_the_binds_lead(lines: &[MountLine]) -> WhereTheBindsLead` works out, for every line that mounts a
/// subtree,
/// the folders of this namespace that its source names.
/// Why:
/// Taking the file system's own root away leaves the bind shown and the folder its source was taken from out of the mount
/// table,
/// so the only place the file system's own mount point still stands is this tool's record,
/// and the folder the record has to be asked about is this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whereTheBindsLead = (lines: MountLine[]): WhereTheBindsLead => { const byPoint = new Map<string, string[]>(); for (const line of lines) { const base = longestProperPrefixOfTheSameDevice(lines, line); if (base === undefined) continue; const rest = line.root.slice(base.length); for (const mount of lines.filter((m) => m.device === line.device && m.root === base)) byPoint.set(line.point, [...(byPoint.get(line.point) ?? []), join(mount.point, rest)]); } return byPoint; };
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
        // What: `base_root` is the root of the innermost mount of this line's own file system that stands above the folder
        // this line shows, and `None` when the table holds no such mount.
        // Why: the root field is a path inside the file system and not in this namespace, so it names a folder of this
        // namespace only once a mount of that same file system is found to place it under.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let baseRoot: string | undefined = undefined
        // ```
        let mut base_root: Option<&Path> = None;
        for candidate in lines {
            if candidate.device != line.device {
                continue;
            }
            if !is_a_proper_prefix(&candidate.root, &line.root) {
                continue;
            }
            // What: `candidate.root.components().count() > kept.components().count()` keeps the longest of the roots that stand
            // above this one.
            // Why: a file system can be mounted at two folders of one namespace, and the innermost mount is the one whose
            // mount point plus the rest of the root is a folder reached from this namespace's root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (baseRoot === undefined || candidate.root.length > baseRoot.length) baseRoot = candidate.root
            // ```
            if base_root.is_none_or(|kept| {
                return candidate.root.components().count() > kept.components().count();
            }) {
                base_root = Some(candidate.root.as_path());
            }
        }
        // What: `found` is the root that stands above this line's root, and `None` ends this line's question.
        // Why: a line whose file system has no mount above its own root shows a folder this namespace cannot place, so
        // nothing about it can be matched with the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = baseRoot; if (found === undefined) continue
        // ```
        let Some(found) = base_root else {
            continue;
        };
        // What: `rest` is this line's root with the folder above it taken off, which is the way down from that mount's own
        // mount point.
        // Why: the folder of this namespace is that mount's mount point plus exactly this part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = line.root.slice(found.length)
        // ```
        let Ok(rest) = line.root.strip_prefix(found) else {
            continue;
        };
        for base in lines {
            if base.device != line.device || base.root.as_path() != found {
                continue;
            }
            // What: `source` is the folder of this namespace that this line shows: the mount point of the file system plus the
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
            // Why: two mounts of one file system can both stand at the same folder, and asking the record twice costs a lookup
            // for nothing.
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
    // What: `WhereTheBindsLead` is the answer, with every mount point of a subtree that the table could place.
    // Why: the rule looks a mount point up in it and asks the register and the record about the folders it finds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return byPoint
    // ```
    return WhereTheBindsLead {
        by_point,
    };
}

/// What:
/// `fn is_a_proper_prefix(prefix: &Path, path: &Path) -> bool` says whether every part of `prefix` is a part of `path` and
/// `path` holds at least one part more.
/// Why:
/// A mount of a whole file system has the root `/`,
/// which is a prefix of every root,
/// and a mount whose root is its own root shows nothing that stands below another mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAProperPrefix = (prefix: string, path: string): boolean => path.startsWith(prefix) && path !== prefix
/// ```
fn is_a_proper_prefix(
    prefix: &Path,
    path: &Path,
) -> bool {
    return match path.strip_prefix(prefix) {
        // What: `!rest.as_os_str().is_empty()` keeps the answer `true` only when the rest of the path is not empty, which is
        // what makes the prefix proper.
        // Why: two lines whose roots are the same folder are two mounts of one subtree and neither place the other, and
        // joining the rest of an empty path would name the mount point itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok: (rest) => rest !== ''
        // ```
        Ok(rest) => !rest.as_os_str().is_empty(),
        // What: `Err(_)` is a path that does not start with the prefix, which is no prefix of it at all.
        // Why: a mount of another subtree names no folder below this one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err: () => false
        // ```
        Err(_) => false,
    };
}

/// The tests of the two readings and of where a bind mount leads.
#[cfg(test)]
#[path = "where_a_bind_mount_leads_tests.rs"]
mod where_a_bind_mount_leads_tests;
