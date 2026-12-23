//! What:
//! The cache of one ignore matcher per directory and the match of a walk entry against it.
//! Why:
//! The `ignore` crate's walker opens every ignore file with a blocking open,
//! so a named pipe at `.gitignore` held the advisory scan before pnpm could run (issue 7178).
//! This file keeps each directory's matchers and notes once,
//! while `reading_an_ignore_file` does the nonblocking read and builds a matcher from bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan/ignore-rules.ts
//! export class WorkspaceIgnore {
//!   constructor(root: string) { /* cache per-directory matchers */ }
//!   isIgnored(path: string, isDirectory: boolean): boolean { /* check .ignore, .gitignore, exclude from deepest up */ }
//!   notes(): string[] { /* unreadable ignore files */ }
//! }
//! ```

/// Imports the ignore crate's matcher.
use ignore::gitignore::Gitignore;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the HashMap that caches one matcher node per directory.
use std::collections::HashMap;

/// Imports the synchronization primitives:
/// `Arc` shares one node across the walk,
/// `RwLock` lets threads read the map at once and write a new node alone,
/// and `Mutex` is the sibling that allows one reader at a time.
use std::sync::{
    Arc,
    RwLock,
};

/// Imports the path formatter the report's notes use.
use super::relative_path_text;

/// Declares the submodule that reads one ignore file and builds its matcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRegularFile, patternMatcher, excludeFileOf, RegularFileRead } from './ignore_rules/reading_an_ignore_file';
/// ```
mod reading_an_ignore_file;

/// Imports the nonblocking ignore-file reader and its answer,
/// the matcher builder,
/// and the `.git/info/exclude` finder.
use self::reading_an_ignore_file::{
    RegularFileRead,
    exclude_file_of,
    pattern_matcher,
    read_regular_file,
};

/// What:
/// `enum IgnoreKind` names the three ignore file levels checked for each walk entry.
/// Why:
/// `.ignore` overrides `.gitignore` at any depth,
/// and `.gitignore` overrides `.git/info/exclude`,
/// matching the precedence of the `ignore` crate the walker used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreKind = 'ignore' | 'gitignore' | 'exclude';
/// ```
#[derive(Clone, Copy)]
enum IgnoreKind {
    /// Rules from `.ignore` files.
    Ignore,
    /// Rules from `.gitignore` files.
    Gitignore,
    /// Rules from `.git/info/exclude` files.
    Exclude,
}

/// What:
/// `struct IgnoreNode` holds the matchers of one directory and a pointer to its parent directory's node.
/// Why:
/// A walk entry is matched against the ignored files of its parent directory and every ancestor,
/// so each node links to its parent and is built once for all entries below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IgnoreNode = { parent: IgnoreNode | undefined; ignore: Gitignore; gitignore: Gitignore; exclude: Gitignore; notes: string[] };
/// ```
struct IgnoreNode {
    /// The parent directory's node,
    /// or none above the top checked directory.
    parent: Option<Arc<IgnoreNode>>,
    /// The matcher for this directory's `.ignore` file.
    ignore_matcher: Gitignore,
    /// The matcher for this directory's `.gitignore` file.
    gitignore_matcher: Gitignore,
    /// The matcher for this directory's Git exclude file.
    exclude_matcher: Gitignore,
    /// Notes for ignore files in this directory that could not be read.
    notes: Vec<String>,
}

/// What:
/// `struct WorkspaceIgnore` caches the ignore nodes of one workspace walk.
/// Why:
/// Every walker thread asks the same few ancestor directories for each entry,
/// and the lock lets them share one read of each ignore file and one list of notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkspaceIgnore {
///   readonly walkRoot: string;
///   readonly top: string;
///   readonly nodes = new Map<string, IgnoreNode>();
/// }
/// ```
pub(crate) struct WorkspaceIgnore {
    /// The workspace root the report's paths are relative to.
    walk_root: PathBuf,
    /// The highest directory whose ignore files are checked.
    top: PathBuf,
    /// One built node per directory already visited.
    nodes: RwLock<HashMap<PathBuf, Arc<IgnoreNode>>>,
}

/// What:
/// `impl WorkspaceIgnore` holds the methods that build,
/// read and query the root's ignore chain.
/// Why:
/// One object owns the cache and the root path so the walker's filter and the notes returned after the walk agree.
impl WorkspaceIgnore {
    /// What:
    /// `pub(crate) fn new(root: &Path) -> WorkspaceIgnore` makes an empty cache for a walk rooted at `root`.
    /// Why:
    /// The root is the top workspace folder,
    /// and an absolute root also includes its ancestors' ignore files as the previous walk did.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newWorkspaceIgnore = (root: string): WorkspaceIgnore => ({ walkRoot: root, top: isAbsolute(root) ? '/' : root, nodes: new Map() });
    /// ```
    pub(crate) fn new(root: &Path) -> WorkspaceIgnore {
        // What: `root.to_path_buf()` owns the root path, and an absolute root's top is the filesystem root `/`.
        // Why: The previous walk read parent ignore files for an absolute workspace root too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const top = isAbsolute(root) ? '/' : root;
        // ```
        let top: PathBuf = if root.is_absolute() {
            PathBuf::from("/")
        } else {
            root.to_path_buf()
        };
        // What: the tail expression builds the cache with no nodes yet.
        // Why: Directories are read when the first entry needs them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { walkRoot: root, top, nodes: new Map() };
        // ```
        return WorkspaceIgnore {
            walk_root: root.to_path_buf(),
            top,
            nodes: RwLock::new(HashMap::new()),
        };
    }

    /// What:
    /// `pub(crate) fn warm_root(&self)` builds the root directory's ignore node before the walk starts.
    /// Why:
    /// A root `.gitignore` that cannot be read still becomes a note even when the tree holds no entries to ask for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// warmRoot() { this.nodeForDirectory(this.walkRoot); }
    /// ```
    pub(crate) fn warm_root(&self) {
        // What: `let _ = ...` discards the returned node because only the side effect of reading its files is wanted.
        // Why: The node is cached for the walk's first entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.nodeForDirectory(this.walkRoot);
        // ```
        let _ = self.node_for_directory(&self.walk_root);
    }

    /// What:
    /// `pub(crate) fn notes(&self) -> Vec<String>` collects every note the built nodes recorded.
    /// Why:
    /// The scan merges these into the report and sorts them with the walk's other notes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notes(): string[] { return [...this.nodes.values()].flatMap(node => node.notes); }
    /// ```
    pub(crate) fn notes(&self) -> Vec<String> {
        // What: `.read()` takes a shared lock on the cache, and a poisoned lock's guard is still read.
        // Why: Every walker thread has finished before this call, and a panicked thread still leaves the best report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nodes = this.nodes;
        // ```
        let nodes = match self.nodes.read() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut notes: Vec<String> = Vec::new();
        for node in nodes.values() {
            notes.extend(node.notes.iter().cloned());
        }
        // What: the tail expression returns the collected notes.
        // Why: The caller owns the list it sorts and appends to the report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return notes;
        // ```
        return notes;
    }

    /// What:
    /// `pub(crate) fn is_ignored(&self, path: &Path, is_directory: bool) -> bool` says whether Git ignore rules skip
    /// this walk entry.
    /// Why:
    /// The walker's filter calls it for every entry before visiting it or descending into a directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isIgnored(path: string, isDirectory: boolean): boolean { /* check the chain for each ignore kind */ }
    /// ```
    pub(crate) fn is_ignored(
        &self,
        path: &Path,
        is_directory: bool,
    ) -> bool {
        // What: `path.parent()` gives the directory whose ignore files apply to `path`.
        // Why: A `.gitignore` inside a directory applies to entries below it, not to the directory itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(path);
        // if (parent === undefined) return false;
        // ```
        let Some(parent): Option<&Path> = path.parent() else {
            return false;
        };
        let Some(node): Option<Arc<IgnoreNode>> = self.node_for_directory(parent) else {
            return false;
        };
        // What: the loop checks `.ignore`, then `.gitignore`, then `.git/info/exclude`, in that precedence order.
        // Why: The `ignore` crate gives any `.ignore` rule precedence over every `.gitignore` rule regardless of depth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const kind of ['ignore', 'gitignore', 'exclude']) { const decision = matchKind(node, path, isDirectory, kind); if (decision !== undefined) return decision; }
        // ```
        for kind in [
            IgnoreKind::Ignore,
            IgnoreKind::Gitignore,
            IgnoreKind::Exclude,
        ] {
            if let Some(ignored) = match_kind(&node, path, is_directory, kind) {
                return ignored;
            }
        }
        // What: the tail expression answers not ignored when no rule matched.
        // Why: The walker visits the entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }

    /// What:
    /// `fn node_for_directory(&self, directory: &Path) -> Option<Arc<IgnoreNode>>` returns the cached node for
    /// `directory`,
    /// building its missing ancestors from the top down first.
    /// Why:
    /// A walker thread visits entries in arbitrary order and may ask for a deep directory before its parent node exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nodeForDirectory(directory: string): IgnoreNode | undefined { /* find or build missing chain */ }
    /// ```
    fn node_for_directory(
        &self,
        directory: &Path,
    ) -> Option<Arc<IgnoreNode>> {
        if !directory.starts_with(&self.top) {
            return None;
        }
        // What: the read lock first looks for an already-built node for this exact directory.
        // Why: After the first few entries each directory's node is present, so the common path only reads the map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existing = this.nodes.get(directory);
        // if (existing !== undefined) return existing;
        // ```
        {
            let nodes = match self.nodes.read() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            if let Some(found) = nodes.get(directory) {
                return Some(Arc::clone(found));
            }
        }
        // What: `missing` collects this directory and any missing ancestors down to the top or a cached node.
        // Why: Building them in reverse order makes each node link to the parent just built or found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing: string[] = [];
        // let base: IgnoreNode | undefined = undefined;
        // ```
        let mut missing: Vec<PathBuf> = Vec::new();
        let mut base: Option<Arc<IgnoreNode>> = None;
        {
            let nodes = match self.nodes.read() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            let mut cursor: Option<PathBuf> = Some(directory.to_path_buf());
            while let Some(current) = cursor {
                if let Some(found) = nodes.get(&current) {
                    base = Some(Arc::clone(found));
                    break;
                }
                missing.push(current.clone());
                if current == self.top {
                    break;
                }
                cursor = match current.parent() {
                    Some(parent) if parent.starts_with(&self.top) => Some(parent.to_path_buf()),
                    _ => None,
                };
            }
        }
        // What: the loop builds the missing directories from the highest down, reusing a node another thread inserted
        //       for the same directory meanwhile.
        // Why: Two walker threads may ask for one directory at the same time, and both must use one cached node.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const missingDir of missing.reverse()) { base = this.insertOrReuse(missingDir, this.buildNode(missingDir, base)); }
        // ```
        let mut current_parent: Option<Arc<IgnoreNode>> = base;
        for missing_dir in missing.into_iter().rev() {
            let built: Arc<IgnoreNode> =
                Arc::new(self.build_node(&missing_dir, current_parent.as_ref()));
            let mut nodes = match self.nodes.write() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            let chosen: Arc<IgnoreNode> = match nodes.get(&missing_dir) {
                Some(existing) => Arc::clone(existing),
                None => {
                    nodes.insert(missing_dir, Arc::clone(&built));
                    Arc::clone(&built)
                }
            };
            drop(nodes);
            current_parent = Some(chosen);
        }
        // What: the tail expression returns the node of `directory` itself, or the base found when the list was empty.
        // Why: The caller only needs the directory's node and its parent chain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return currentParent;
        // ```
        return current_parent;
    }

    /// What:
    /// `fn build_node(&self, directory: &Path, parent: Option<&Arc<IgnoreNode>>) -> IgnoreNode` reads the ignore
    /// files in one directory and builds its shared node.
    /// Why:
    /// The three ignore file levels and their notes belong to one directory,
    /// and the parent pointer completes the chain for entries below it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// buildNode(directory: string, parent?: IgnoreNode): IgnoreNode {
    ///   const notes: string[] = [];
    ///   const ignore = this.matcherOf(directory, join(directory, '.ignore'), notes);
    ///   const gitignore = this.matcherOf(directory, join(directory, '.gitignore'), notes);
    ///   const exclude = excludeFileOf(directory) !== undefined ? this.matcherOf(directory, excludeFileOf(directory), notes) : Gitignore.empty();
    ///   return { parent, ignore, gitignore, exclude, notes };
    /// }
    /// ```
    fn build_node(
        &self,
        directory: &Path,
        parent: Option<&Arc<IgnoreNode>>,
    ) -> IgnoreNode {
        // What: `Vec::new()` starts the directory's note list, which the matcher builder appends to for an unreadable
        //       ignore file.
        // Why: The notes travel with the node so each unreadable file is reported once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const notes: string[] = [];
        // ```
        let mut notes: Vec<String> = Vec::new();
        let ignore_path: PathBuf = directory.join(".ignore");
        let gitignore_path: PathBuf = directory.join(".gitignore");
        // What: `matcher_of` reads each ignore file and appends a note when it exists but cannot be read as a regular
        //       file.
        // Why: Missing files stay silent, while a pipe or an unreadable file becomes a note in the same report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ignore = this.matcherOf(directory, ignorePath, notes);
        // const gitignore = this.matcherOf(directory, gitignorePath, notes);
        // ```
        let ignore_matcher: Gitignore = self.matcher_of(directory, &ignore_path, &mut notes);
        let gitignore_matcher: Gitignore = self.matcher_of(directory, &gitignore_path, &mut notes);
        let exclude_matcher: Gitignore = match exclude_file_of(directory) {
            Some(exclude_path) => self.matcher_of(directory, &exclude_path, &mut notes),
            None => Gitignore::empty(),
        };
        // What: the tail expression builds the node with its parent pointer, matchers and notes.
        // Why: The cache stores it so every entry below this directory shares the same matchers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { parent, ignore, gitignore, exclude, notes };
        // ```
        return IgnoreNode {
            parent: parent.cloned(),
            ignore_matcher,
            gitignore_matcher,
            exclude_matcher,
            notes,
        };
    }

    /// What:
    /// `fn matcher_of(&self, directory: &Path, file_path: &Path, notes: &mut Vec<String>) -> Gitignore` reads one
    /// ignore file safely and builds its matcher.
    /// Why:
    /// One place keeps the note's wording and the missing-file silence the same for all three ignore levels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matcherOf(directory: string, filePath: string, notes: string[]): Gitignore {
    ///   const read = readRegularFile(filePath);
    ///   if (read.kind === 'missing') return Gitignore.empty();
    ///   if (read.kind === 'failed') { notes.push(`could not read ${relative(this.walkRoot, filePath)}: ${read.error.message}`); return Gitignore.empty(); }
    ///   return patternMatcher(directory, filePath, read.bytes);
    /// }
    /// ```
    fn matcher_of(
        &self,
        directory: &Path,
        file_path: &Path,
        notes: &mut Vec<String>,
    ) -> Gitignore {
        // What: `match read_regular_file(file_path)` gives missing, bytes or error.
        // Why: Each state maps to the report's rule and the previous walk's behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = readRegularFile(filePath);
        // ```
        return match read_regular_file(file_path) {
            RegularFileRead::Missing => Gitignore::empty(),
            RegularFileRead::Bytes(bytes) => pattern_matcher(directory, file_path, &bytes),
            RegularFileRead::Failed(error) => {
                let relative: String = relative_path_text(self.walk_root.as_path(), file_path);
                notes.push(format!("could not read {relative}: {error}"));
                Gitignore::empty()
            }
        };
    }
}

/// What:
/// `fn match_kind(node: &Arc<IgnoreNode>, path: &Path, is_directory: bool, kind: IgnoreKind) -> Option<bool>`
/// checks one ignore level from the deepest directory upward.
/// Why:
/// Within one level a deeper ignore file overrides a shallower one,
/// and the first match answers whether the entry is ignored or re-included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchKind(node: IgnoreNode, path: string, isDir: boolean, kind: IgnoreKind): boolean | undefined {
///   for (let current = node; current; current = current.parent) {
///     const m = matcherOf(current, kind).matched(path, isDir);
///     if (m.isIgnore()) return true;
///     if (m.isWhitelist()) return false;
///   }
///   return undefined;
/// }
/// ```
fn match_kind(
    node: &Arc<IgnoreNode>,
    path: &Path,
    is_directory: bool,
    kind: IgnoreKind,
) -> Option<bool> {
    // What: `cursor` walks from the entry's parent node to its parent and so on.
    // Why: The deepest `.gitignore` has the last word among equal-level files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cursor: IgnoreNode | undefined = node;
    // ```
    let mut cursor: Option<&Arc<IgnoreNode>> = Some(node);
    while let Some(current) = cursor {
        // What: `matcher` borrows the matcher of this directory for the chosen ignore level.
        // Why: `.gitignore`, `.ignore` and exclude are separate precedence levels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const matcher = kind === 'ignore' ? current.ignore : kind === 'gitignore' ? current.gitignore : current.exclude;
        // ```
        let matcher: &Gitignore = match kind {
            IgnoreKind::Ignore => &current.ignore_matcher,
            IgnoreKind::Gitignore => &current.gitignore_matcher,
            IgnoreKind::Exclude => &current.exclude_matcher,
        };
        // What: `.matched(path, is_directory)` checks this file's patterns against the entry.
        // Why: Its answer is `Ignore`, `Whitelist` or `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decision = matcher.matched(path, isDirectory);
        // ```
        let decision = matcher.matched(path, is_directory);
        if decision.is_ignore() {
            return Some(true);
        }
        if decision.is_whitelist() {
            return Some(false);
        }
        cursor = current.parent.as_ref();
    }
    // What: the tail expression answers no match at this level.
    // Why: The caller then checks the next lower-precedence ignore level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
