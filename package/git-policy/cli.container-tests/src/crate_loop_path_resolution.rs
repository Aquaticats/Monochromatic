//! What:
//!  What one written crate path reaches:
//!  the module its segments land in,
//!  the item it names,
//!  or why no file of the crate is reached.
//! Why:
//!  A `use` path is resolved against the writing module before another crate:
//!  `super` climbs,
//!  a bare name reaches a submodule or an item the file declares,
//!  and a path whose first segment is none of these belongs to another crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-path-resolution.ts
//! ```

/// Import the one-file scan record.
use crate::crate_loop_file_scan::OneFileScan;
/// Import the module tree record.
use crate::crate_loop_module_tree::ModuleTree;
/// Import serde's serializer for the reached records.
use serde::ser::{
    Serialize,
    SerializeMap,
    Serializer,
};
/// Import ordered maps for scan lookup.
use std::collections::BTreeMap;

/// What a written path reaches before re-exports are followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reached =
///   | { kind: 'module'; file: string; item: string }
///   | { kind: 'item'; file: string; item: string }
///   | { kind: 'outside' }
///   | { kind: 'no module' }
///   | { kind: 'nothing' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reached {
    /// The path ends on a module's own file,
    /// as `a::b` naming module `b`.
    Module {
        /// The module's file path under the source folder.
        file: String,
        /// The module's own segment,
        /// the path's last name.
        item: String,
    },
    /// The path ends on an item a module's file holds,
    /// rather than on a module.
    Item {
        /// The path of the file that holds the item.
        file: String,
        /// The item's name,
        /// the path's last segment.
        item: String,
    },
    /// The path's first segment names another crate,
    /// so no file of this crate is reached.
    Outside,
    /// The path's start or chain is not a module the tree holds.
    NoModule,
    /// The path names nothing:
    /// it is empty or its segments run out.
    Nothing,
}

/// What:
///  `impl Reached` answers the item segment one reached path names.
/// Why:
///  the defining-file walk asks a reached value for that name,
///  and the kinds that name no item answer the empty string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reached.kind === 'module' || reached.kind === 'item' ? reached.item : '';
/// ```
impl Reached {
    /// The item segment this reached path names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reached.kind === 'module' || reached.kind === 'item' ? reached.item : '';
    /// ```
    pub fn item(&self) -> &str {
        return match self {
            Reached::Module {
                item,
                ..
            } => item.as_str(),
            Reached::Item {
                item,
                ..
            } => item.as_str(),
            _ => "",
        };
    }
}

/// What:
///  `impl Serialize for Reached` writes a reached value as the JSON record the reading embeds:
///  `kind` always,
///  plus `file` and `item` for a module or an item.
/// Why:
///  the JSON copy of the reading keeps the reached kinds apart the way the captured TypeScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'module' | 'item' | 'outside' | 'no module' | 'nothing', file?: string, item?: string }
/// ```
impl Serialize for Reached {
    /// What:
    ///  write `kind`,
    ///  `file` and `item` for a module or item,
    ///  and only `kind` for the other three kinds.
    /// Why:
    ///  the document's `reached` value keeps one field set per kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.kind === 'outside' ? { kind: 'outside' } : { kind: 'module', file, item };
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if matches!(self, Reached::Module { .. } | Reached::Item { .. }) {
            let mut map = serializer.serialize_map(None)?;
            match self {
                Reached::Module {
                    file,
                    item,
                } => {
                    map.serialize_entry("kind", "module")?;
                    map.serialize_entry("file", file)?;
                    map.serialize_entry("item", item)?;
                }
                Reached::Item {
                    file,
                    item,
                } => {
                    map.serialize_entry("kind", "item")?;
                    map.serialize_entry("file", file)?;
                    map.serialize_entry("item", item)?;
                }
                _ => {}
            }
            return map.end();
        }
        let kind: &str = match self {
            Reached::Outside => "outside",
            Reached::NoModule => "no module",
            Reached::Nothing => "nothing",
            _ => "nothing",
        };
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry("kind", kind)?;
        return map.end();
    }
}

/// Everything a written path is resolved against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolutionContext = { tree: ModuleTree; scans: ReadonlyMap<string, OneFileScan>; crateNames: readonly string[] };
/// ```
pub struct ResolutionContext<'a> {
    /// The crate's module tree,
    /// which turns a module chain into its file.
    pub tree: &'a ModuleTree,
    /// What each reached file declares and writes,
    /// keyed by its path under the source folder.
    pub scans: &'a BTreeMap<String, OneFileScan>,
    /// The other names the crate root is written with,
    /// besides `crate`,
    /// `self` and `super`.
    pub crate_names: &'a [String],
}

/// What:
///  `Start` is where one written path starts in the module tree:
///  the chain (module names) it starts from,
///  the segments left after the start,
///  and whether it names another crate.
/// Why:
///  `start_of` computes it and `walk_the_chain` walks the remaining segments from that chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Start = { chain: string[]; rest: string[]; outside: boolean };
/// ```
struct Start {
    /// The chain of module names the path starts from.
    chain: Vec<String>,
    /// The path segments left after the start.
    rest: Vec<String>,
    /// Whether the path names another crate.
    outside: bool,
}

/// What:
///  work out where one path written in `here` starts:
///  `crate` or a crate root name starts at the root,
///  `self` at this file's chain,
///  `super` climbs one module each,
///  and a bare name starts a deeper module when the tree has one or stays at this file when the file declares the name;
///  any other path is outside.
/// Why:
///  TypeScript's resolver tries the writer's own module before another crate,
///  so a local item must not resolve to another crate's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (first === 'crate' || crateNames.includes(first)) return { chain: [], rest: segments.slice(1), outside: false };
/// if (first === 'self') return { chain: own, rest: segments.slice(1), outside: false };
/// ... super climbs ...
/// ```
fn start_of(
    segments: &[String],
    here: &str,
    context: &ResolutionContext<'_>,
) -> Start {
    let first: &str = match segments.first() {
        Some(value) => value.as_str(),
        None => {
            return Start {
                chain: Vec::new(),
                rest: Vec::new(),
                outside: true,
            };
        }
    };
    if (first == "crate") || context.crate_names.iter().any(|name| return name == first) {
        return Start {
            chain: Vec::new(),
            rest: segments[1..].to_vec(),
            outside: false,
        };
    }
    let own: Vec<String> = match context.tree.position_of(here) {
        Some(position) => position.chain.clone(),
        None => Vec::new(),
    };
    if first == "self" {
        return Start {
            chain: own,
            rest: segments[1..].to_vec(),
            outside: false,
        };
    }
    if first != "super" {
        let mut deeper: Vec<String> = own.clone();
        deeper.push(first.to_string());
        if context.tree.file_of_chain.contains_key(&deeper.join("::")) {
            return Start {
                chain: deeper,
                rest: segments[1..].to_vec(),
                outside: false,
            };
        }
        let declared: bool = match context.scans.get(here) {
            Some(scan) => scan.definitions.iter().any(|name| return name == first),
            None => false,
        };
        if declared {
            return Start {
                chain: own,
                rest: segments.to_vec(),
                outside: false,
            };
        }
        return Start {
            chain: Vec::new(),
            rest: Vec::new(),
            outside: true,
        };
    }
    let climbs: Option<usize> = segments
        .iter()
        .position(|segment| return segment != "super");
    let climbed: usize = match climbs {
        Some(index) => index,
        None => segments.len(),
    };
    let keep: usize = own.len().saturating_sub(climbed);
    return Start {
        chain: own[..keep].to_vec(),
        rest: segments[climbed..].to_vec(),
        outside: false,
    };
}

/// What:
///  walk the remaining segments of a path down the module tree from `chain`,
///  answering the module or the item it reaches,
///  or `NoModule`/`Nothing` when nothing in the tree is reached.
/// Why:
///  a segment that names a module in the tree moves deeper,
///  `self` names the module it stands in,
///  and the first segment that is not a module names an item inside the module reached so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const segment of rest) { if (tree.fileOfChain.has([...reached, segment].join('::'))) reached.push(segment); else return { kind: 'item', file: fileOf(reached), item: segment }; }
/// ```
fn walk_the_chain(
    chain: &[String],
    rest: &[String],
    context: &ResolutionContext<'_>,
) -> Reached {
    let mut reached: Vec<String> = chain.to_vec();
    let mut item: String = String::new();
    let mut ends_on_module: bool = false;
    for segment in rest {
        let mut deeper: Vec<String> = reached.clone();
        deeper.push(segment.clone());
        if context.tree.file_of_chain.contains_key(&deeper.join("::")) {
            reached = deeper;
            item = segment.clone();
            ends_on_module = true;
            continue;
        }
        if segment == "self" {
            item = match reached.last() {
                Some(last) => last.clone(),
                None => String::new(),
            };
            ends_on_module = true;
            break;
        }
        item = segment.clone();
        ends_on_module = false;
        break;
    }
    if item.is_empty() {
        return Reached::Nothing;
    }
    let file: Option<&String> = context.tree.file_of_chain.get(&reached.join("::"));
    let file_name: String = match file {
        Some(found) => found.clone(),
        None => return Reached::NoModule,
    };
    if ends_on_module {
        return Reached::Module {
            file: file_name,
            item,
        };
    }
    return Reached::Item {
        file: file_name,
        item,
    };
}

/// What one written path reaches,
/// without following re-exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reachedByPath({ segments, here, context });
/// ```
pub fn reached_by_path(
    segments: &[String],
    here: &str,
    context: &ResolutionContext<'_>,
) -> Reached {
    let start: Start = start_of(segments, here, context);
    if start.outside {
        return Reached::Outside;
    }
    return walk_the_chain(&start.chain, &start.rest, context);
}
