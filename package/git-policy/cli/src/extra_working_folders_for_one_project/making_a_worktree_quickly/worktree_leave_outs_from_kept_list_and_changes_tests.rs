//! What:
//!  Controls of the leave-out list that follows changes:
//!  random trees compared with the full walk,
//!  a red case for a renamed folder,
//!  and counts of what each path lists and stats.
//! Why:
//!  The list route is only trusted while every random change gives the same folders the walk gives,
//!  and the counts show an unchanged tree lists no folder at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (let round = 0; round < 80; round++) { mutate(); expect(fromList(changes)).toEqual(fullWalk()); }
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangeKind,
    ChangedPath,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    mode_is_folder,
    write_kept_list_atomically,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    LEAVE_OUT_RULES_VERSION,
    KeptLeftOut,
    KeptList,
    ObjectIdentity,
    decode_kept_list,
    encode_kept_list,
    read_kept_list,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    leave_outs_from_kept_list_and_changes,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    LeaveOutAnswer,
    LeaveOutWork,
    LeftOutFolder,
    ListedChild,
    TreeOfTheSnapshot,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::list_route_is_used;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::collections::{
    BTreeMap,
    BTreeSet,
    HashSet,
};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{
    MetadataExt as _,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};

/// One node of a test snapshot and the object number that proves it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NodeKind {
    /// A folder.
    Folder,
    /// A regular file.
    File,
    /// A symbolic link.
    Link,
}

/// A node in the snapshot model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Node {
    /// What it is.
    kind: NodeKind,
    /// Its identity.
    identity: ObjectIdentity,
}

/// A small deterministic random source for the seeded tree rounds.
struct Random {
    /// The last value produced.
    state: u64,
}

impl Random {
    /// The next number.
    fn next(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        return self.state;
    }

    /// A number below `bound`.
    fn below(
        &mut self,
        bound: usize,
    ) -> usize {
        return usize::try_from(self.next() % bound as u64).unwrap_or(0);
    }

    /// Pick one item of a slice.
    fn pick<'a, T>(
        &mut self,
        items: &'a [T],
    ) -> &'a T {
        return &items[self.below(items.len())];
    }
}

/// The model of one snapshot tree.
struct SnapshotTree {
    /// The fixture root folder.
    root: PathBuf,
    /// Every path in it.
    nodes: BTreeMap<Vec<u8>, Node>,
    /// Paths whose times or file bytes changed since the earlier snapshot.
    touched: BTreeSet<Vec<u8>>,
    /// The next object number.
    next_object: u64,
}

/// Join two byte paths.
fn join_bytes(
    parent: &[u8],
    name: &[u8],
) -> Vec<u8> {
    if parent.is_empty() {
        return name.to_vec();
    }
    let mut path: Vec<u8> = Vec::with_capacity(parent.len() + 1 + name.len());
    path.extend_from_slice(parent);
    path.push(b'/');
    path.extend_from_slice(name);
    return path;
}

/// The parent of a byte path,
/// root being empty.
fn parent_bytes(relative: &[u8]) -> Vec<u8> {
    return match relative.iter().rposition(|byte| return *byte == b'/') {
        Some(index) => relative[..index].to_vec(),
        None => Vec::new(),
    };
}

/// Whether `path` lies below `ancestor`.
fn below(
    path: &[u8],
    ancestor: &[u8],
) -> bool {
    if ancestor.is_empty() {
        return !path.is_empty();
    }
    return path.len() > ancestor.len()
        && path.starts_with(ancestor)
        && path.get(ancestor.len()) == Some(&b'/');
}

impl SnapshotTree {
    /// A new empty snapshot root.
    fn new(root: &Path) -> SnapshotTree {
        std::fs::create_dir_all(root).expect("the fixture root");
        return SnapshotTree {
            root: root.to_path_buf(),
            nodes: BTreeMap::new(),
            touched: BTreeSet::new(),
            next_object: 1,
        };
    }

    /// The real path of one relative path.
    fn real(
        &self,
        relative: &[u8],
    ) -> PathBuf {
        if relative.is_empty() {
            return self.root.clone();
        }
        return self.root.join(OsStr::from_bytes(relative));
    }

    /// Make one identity for a new object.
    fn identity(
        &mut self,
        kind: NodeKind,
    ) -> ObjectIdentity {
        let object: u64 = self.next_object;
        self.next_object += 1;
        let mode: u32 = match kind {
            NodeKind::Folder => 0o040_755,
            NodeKind::File => 0o100_644,
            NodeKind::Link => 0o120_777,
        };
        return ObjectIdentity {
            object,
            generation: 1,
            mode,
        };
    }

    /// Make a folder.
    fn make_folder(
        &mut self,
        relative: Vec<u8>,
    ) {
        std::fs::create_dir(self.real(relative.as_slice())).expect("a folder");
        let identity: ObjectIdentity = self.identity(NodeKind::Folder);
        self.nodes.insert(
            relative,
            Node {
                kind: NodeKind::Folder,
                identity,
            },
        );
    }

    /// Make a file.
    fn make_file(
        &mut self,
        relative: Vec<u8>,
        content: &[u8],
    ) {
        std::fs::write(self.real(relative.as_slice()), content).expect("a file");
        let identity: ObjectIdentity = self.identity(NodeKind::File);
        self.nodes.insert(
            relative,
            Node {
                kind: NodeKind::File,
                identity,
            },
        );
    }

    /// Make a symbolic link.
    fn make_link(
        &mut self,
        relative: Vec<u8>,
    ) {
        symlink("somewhere", self.real(relative.as_slice())).expect("a link");
        let identity: ObjectIdentity = self.identity(NodeKind::Link);
        self.nodes.insert(
            relative,
            Node {
                kind: NodeKind::Link,
                identity,
            },
        );
    }

    /// Remove a path and everything below it.
    fn remove_path(
        &mut self,
        relative: &[u8],
    ) {
        let node: Node = *self.nodes.get(relative).expect("a node to remove");
        let real: PathBuf = self.real(relative);
        match node.kind {
            NodeKind::Folder => std::fs::remove_dir_all(real.as_path()).expect("a folder tree"),
            NodeKind::File | NodeKind::Link => {
                std::fs::remove_file(real.as_path()).expect("a file")
            }
        }
        let kept: Vec<Vec<u8>> = self
            .nodes
            .keys()
            .filter(|path| return path.as_slice() != relative && !below(path.as_slice(), relative))
            .cloned()
            .collect();
        let mut next: BTreeMap<Vec<u8>, Node> = BTreeMap::new();
        for path in kept {
            if let Some(found_node) = self.nodes.get(path.as_slice()) {
                next.insert(path, *found_node);
            }
        }
        self.nodes = next;
    }

    /// Move a path and its subtree to another path.
    fn rename_path(
        &mut self,
        old: &[u8],
        new: &[u8],
    ) {
        let old_real: PathBuf = self.real(old);
        let new_real: PathBuf = self.real(new);
        std::fs::rename(old_real.as_path(), new_real.as_path()).expect("a rename");
        let moved: Vec<(Vec<u8>, Node)> = self
            .nodes
            .iter()
            .filter(|(path, _node)| return path.as_slice() == old || below(path.as_slice(), old))
            .map(|(path, node)| return (path.clone(), *node))
            .collect();
        for (path, _node) in &moved {
            self.nodes.remove(path);
        }
        for (path, node) in moved {
            let tail: &[u8] = path.strip_prefix(old).expect("below old");
            let mut destination: Vec<u8> = new.to_vec();
            destination.extend_from_slice(tail);
            self.nodes.insert(destination, node);
        }
    }

    /// Mark a path's time as changed.
    fn touch(
        &mut self,
        relative: &[u8],
    ) {
        let real: PathBuf = self.real(relative);
        let now: std::time::SystemTime = std::time::SystemTime::now();
        if let Ok(file) = std::fs::File::open(real.as_path()) {
            let _ignored: Result<(), std::io::Error> = file.set_modified(now);
        }
        self.touched.insert(relative.to_vec());
    }

    /// Replace a folder at a path with a file or a link.
    fn replace_folder(
        &mut self,
        relative: &[u8],
        with_link: bool,
    ) {
        self.remove_path(relative);
        if with_link {
            self.make_link(relative.to_vec());
        } else {
            self.make_file(relative.to_vec(), b"replaced\n");
        }
    }

    /// All folder paths currently in the tree.
    fn folders(&self) -> Vec<Vec<u8>> {
        let mut found: Vec<Vec<u8>> = Vec::new();
        found.push(Vec::new());
        for (path, node) in &self.nodes {
            if node.kind == NodeKind::Folder {
                found.push(path.clone());
            }
        }
        return found;
    }

    /// What changed between `old_nodes` and this tree.
    fn changes_from(
        &mut self,
        old_nodes: &BTreeMap<Vec<u8>, Node>,
    ) -> Vec<ChangedPath> {
        let mut old_by_object: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
        for (path, node) in old_nodes {
            old_by_object.insert(node.identity.object, path.clone());
        }
        let mut new_by_object: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
        for (path, node) in &self.nodes {
            new_by_object.insert(node.identity.object, path.clone());
        }
        let mut changes: Vec<ChangedPath> = Vec::new();
        let mut moved_new: BTreeSet<Vec<u8>> = BTreeSet::new();
        let mut moved: Vec<(Vec<u8>, Vec<u8>, Node)> = Vec::new();
        for (new_path, node) in &self.nodes {
            let old_object: Option<&Vec<u8>> = old_by_object.get(&node.identity.object);
            let Some(old_path) = old_object else {
                continue;
            };
            if old_path == new_path {
                continue;
            }
            moved.push((old_path.clone(), new_path.clone(), *node));
        }
        let moved_old_paths: Vec<Vec<u8>> = moved
            .iter()
            .map(|(old, _new, _node)| return old.clone())
            .collect();
        for (old_path, new_path, node) in &moved {
            let below_another: bool = moved_old_paths.iter().any(|other| {
                return other.as_slice() != old_path.as_slice()
                    && below(old_path.as_slice(), other.as_slice());
            });
            if below_another {
                continue;
            }
            moved_new.insert(new_path.clone());
            changes.push(ChangedPath {
                relative: new_path.clone(),
                kind: ChangeKind::Renamed,
                renamed_from: Some(old_path.clone()),
                folder: Some(node.kind == NodeKind::Folder),
                object: node.identity.object,
                generation: node.identity.generation,
                mode: node.identity.mode,
            });
        }
        let removed_all: Vec<Vec<u8>> = old_nodes
            .iter()
            .filter(|(_path, old_node)| {
                return !new_by_object.contains_key(&old_node.identity.object);
            })
            .map(|(path, _node)| return path.clone())
            .collect();
        let removed_top: Vec<Vec<u8>> = removed_all
            .iter()
            .filter(|path| {
                return !removed_all.iter().any(|other| {
                    return other.as_slice() != path.as_slice()
                        && below(path.as_slice(), other.as_slice());
                });
            })
            .cloned()
            .collect();
        for path in removed_top {
            let node: Node = *old_nodes.get(path.as_slice()).expect("the removed node");
            changes.push(ChangedPath {
                relative: path,
                kind: ChangeKind::Removed,
                renamed_from: None,
                folder: Some(node.kind == NodeKind::Folder),
                object: node.identity.object,
                generation: node.identity.generation,
                mode: node.identity.mode,
            });
        }
        let created_all: Vec<Vec<u8>> = self
            .nodes
            .iter()
            .filter(|(_path, node)| return !old_by_object.contains_key(&node.identity.object))
            .map(|(path, _node)| return path.clone())
            .collect();
        let created_top: Vec<Vec<u8>> = created_all
            .iter()
            .filter(|path| {
                return !created_all.iter().any(|other| {
                    return other.as_slice() != path.as_slice()
                        && below(path.as_slice(), other.as_slice());
                });
            })
            .cloned()
            .collect();
        for path in &created_top {
            let node: Node = *self.nodes.get(path.as_slice()).expect("the created node");
            changes.push(ChangedPath {
                relative: path.clone(),
                kind: ChangeKind::Created,
                renamed_from: None,
                folder: Some(node.kind == NodeKind::Folder),
                object: node.identity.object,
                generation: node.identity.generation,
                mode: node.identity.mode,
            });
        }
        let mut parents: BTreeSet<Vec<u8>> = BTreeSet::new();
        for change in &changes {
            if change.kind != ChangeKind::Renamed
                && (change.kind == ChangeKind::Created || change.kind == ChangeKind::Removed)
            {
                parents.insert(parent_bytes(change.relative.as_slice()));
            }
            if let Some(old) = change.renamed_from.as_ref() {
                parents.insert(parent_bytes(old.as_slice()));
            }
            if change.kind == ChangeKind::Renamed {
                parents.insert(parent_bytes(change.relative.as_slice()));
            }
        }
        let mut modified_paths: BTreeSet<Vec<u8>> = self.touched.clone();
        modified_paths.extend(parents);
        for path in modified_paths {
            let Some(node) = self.nodes.get(path.as_slice()) else {
                continue;
            };
            if moved_new.contains(path.as_slice()) || created_top.contains(&path) {
                continue;
            }
            changes.push(ChangedPath {
                relative: path,
                kind: ChangeKind::Modified,
                renamed_from: None,
                folder: Some(node.kind == NodeKind::Folder),
                object: node.identity.object,
                generation: node.identity.generation,
                mode: node.identity.mode,
            });
        }
        self.touched.clear();
        return changes;
    }
}

/// The snapshot view a test supplies from its model.
struct ModelTree<'a> {
    /// The real tree.
    tree: &'a SnapshotTree,
}

/// A model tree whose moved left-out folders are already gone from a resumed clone.
struct PrunedModelTree<'a> {
    /// The whole model.
    inner: ModelTree<'a>,
    /// The left-out paths this clone already lost to the earlier add's moves.
    hidden: BTreeSet<Vec<u8>>,
}

impl TreeOfTheSnapshot for PrunedModelTree<'_> {
    fn children_of(
        &mut self,
        relative: &[u8],
    ) -> Result<Vec<ListedChild>, String> {
        return self.inner.children_of(relative);
    }

    fn contains_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<bool, String> {
        for hidden in &self.hidden {
            if relative == hidden.as_slice() || below(relative, hidden.as_slice()) {
                return Ok(false);
            }
        }
        return self.inner.contains_folder(relative);
    }

    fn identity_of(
        &mut self,
        relative: &[u8],
    ) -> Result<ObjectIdentity, String> {
        return self.inner.identity_of(relative);
    }
}

/// What the seeded random rounds covered.
#[derive(Default)]
struct MoveCounts {
    /// Moves out of `.git`.
    out_of_git: usize,
    /// Moves out of the trash.
    out_of_trash: usize,
    /// Moves into `.git`.
    into_git: usize,
    /// Moves into the trash.
    into_trash: usize,
    /// Registrations removed while their folder stayed.
    registration_gone: usize,
    /// Simulated killed and resumed adds checked against the complete list.
    resumed_add: usize,
}

impl TreeOfTheSnapshot for ModelTree<'_> {
    fn children_of(
        &mut self,
        relative: &[u8],
    ) -> Result<Vec<ListedChild>, String> {
        let real: PathBuf = self.tree.real(relative);
        let listing: std::fs::ReadDir = match std::fs::read_dir(real.as_path()) {
            Ok(found) => found,
            Err(error) => return Err(format!("the folder cannot be listed ({error})")),
        };
        let mut children: Vec<ListedChild> = Vec::new();
        for item in listing {
            let entry: std::fs::DirEntry = match item {
                Ok(found) => found,
                Err(error) => return Err(format!("a folder entry cannot be read ({error})")),
            };
            let folder: bool = entry.file_type().is_ok_and(|kind| return kind.is_dir());
            children.push(ListedChild {
                name: entry.file_name().as_bytes().to_vec(),
                folder,
                stand_in: false,
            });
        }
        return Ok(children);
    }

    fn contains_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<bool, String> {
        return Ok(self.tree.nodes.contains_key(relative));
    }

    fn identity_of(
        &mut self,
        relative: &[u8],
    ) -> Result<ObjectIdentity, String> {
        return match self.tree.nodes.get(relative) {
            Some(node) => Ok(node.identity),
            None => Err(format!(
                "no snapshot object at {}",
                String::from_utf8_lossy(relative)
            )),
        };
    }
}

/// The full walk the comparison uses:
/// every kept folder listed once,
/// the same rules as the add's walk.
fn reference_full_walk(
    root: &Path,
    tracked: &HashSet<Vec<u8>>,
) -> Vec<LeftOutFolder> {
    let mut left_out: Vec<LeftOutFolder> = Vec::new();
    let mut pending: Vec<Vec<u8>> = vec![Vec::new()];
    while let Some(relative) = pending.pop() {
        let directory: PathBuf = if relative.is_empty() {
            root.to_path_buf()
        } else {
            root.join(OsStr::from_bytes(relative.as_slice()))
        };
        let listing: std::fs::ReadDir =
            std::fs::read_dir(directory.as_path()).expect("a kept folder lists");
        let mut entries: Vec<(Vec<u8>, std::fs::FileType, std::fs::Metadata)> = Vec::new();
        for item in listing {
            let entry: std::fs::DirEntry = item.expect("an entry");
            let name: Vec<u8> = entry.file_name().as_bytes().to_vec();
            let kind: std::fs::FileType = entry.file_type().expect("a file type");
            let metadata: std::fs::Metadata = entry.metadata().expect("entry facts");
            entries.push((name, kind, metadata));
        }
        let names: Vec<Vec<u8>> = entries
            .iter()
            .map(|(name, _kind, _meta)| return name.clone())
            .collect();
        let prune: Prune = Prune::main_checkout();
        if !relative.is_empty()
            && prune.skips_checkout(names.as_slice())
            && !tracked.contains(relative.as_slice())
        {
            left_out.push(LeftOutFolder {
                relative,
                checkout: true,
            });
            continue;
        }
        for (name, kind, metadata) in entries {
            if !kind.is_dir() {
                continue;
            }
            let child: Vec<u8> = join_bytes(relative.as_slice(), name.as_slice());
            if child == b".git" || child == b".claude/cli-git-trash" {
                continue;
            }
            if metadata.ino() == 2 {
                continue;
            }
            if !tracked.contains(child.as_slice()) && prune.skips_path(child.as_slice()) {
                left_out.push(LeftOutFolder {
                    relative: child,
                    checkout: false,
                });
            } else {
                pending.push(child);
            }
        }
    }
    left_out.sort_by(|left, right| return left.relative.cmp(&right.relative));
    return left_out;
}

/// What one full walk of the model gives,
/// as the kept list of its snapshot.
fn full_list(
    tree: &SnapshotTree,
    tracked: &HashSet<Vec<u8>>,
    snapshot: SnapshotIdentity,
) -> (Vec<LeftOutFolder>, KeptList, usize) {
    let left_out: Vec<LeftOutFolder> = reference_full_walk(tree.root.as_path(), tracked);
    let mut entries: Vec<KeptLeftOut> = Vec::new();
    for found in &left_out {
        let node: Node = *tree
            .nodes
            .get(found.relative.as_slice())
            .expect("the left-out node");
        entries.push(KeptLeftOut {
            relative: found.relative.clone(),
            checkout: found.checkout,
            identity: node.identity,
        });
    }
    entries.sort_by(|left, right| return left.relative.cmp(&right.relative));
    let list: KeptList = KeptList {
        snapshot,
        rules_version: LEAVE_OUT_RULES_VERSION,
        folders_walked: 100,
        walk_ms: 0,
        walked_at_seconds: 0,
        tracked_dirs_digest: 0,
        entries,
    };
    let folders_walked: usize = list.folders_walked as usize;
    return (left_out, list, folders_walked);
}

/// Pick a name a rule may know or an ordinary one.
fn random_name(
    random: &mut Random,
    allow_git: bool,
) -> Vec<u8> {
    let names: &[&str] = &[
        "src",
        "pkg",
        "a",
        "b",
        ".cache",
        "target",
        "incremental",
        "verification",
        "mutants.out",
        "test-results",
        ".cli-git-worktree-copy-abc",
        "node_modules",
        "worktrees",
        "other",
    ];
    if allow_git && random.below(7) == 0 {
        return b".git".to_vec();
    }
    return random.pick(names).as_bytes().to_vec();
}

/// A hidden path the random rounds never move or remove by another kind of change.
fn is_protected_hidden(path: &[u8]) -> bool {
    let trash: &[u8] = b".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    return path == b".git"
        || path == b".git/objects"
        || path == b".git/worktrees"
        || path == b".git/worktrees/registered"
        || path == b".claude"
        || path == b".claude/cli-git-trash"
        || path == trash
        || path == b".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/d0/.gradle";
}

/// Whether a folder holds a descendant the rule leaves out.
fn holds_a_rule_named_descendant(
    tree: &SnapshotTree,
    path: &[u8],
) -> bool {
    for node in tree.nodes.keys() {
        if below(node.as_slice(), path) && Prune::main_checkout().skips_path(node.as_slice()) {
            return true;
        }
    }
    return false;
}

/// Apply one random change to the tree.
fn one_change(
    tree: &mut SnapshotTree,
    random: &mut Random,
    _tracked: &HashSet<Vec<u8>>,
    counts: &mut MoveCounts,
) {
    let folders: Vec<Vec<u8>> = tree.folders();
    match random.below(13) {
        0 => {
            let parent: Vec<u8> = random.pick(folders.as_slice()).clone();
            let name: Vec<u8> = random_name(random, false);
            let path: Vec<u8> = join_bytes(parent.as_slice(), name.as_slice());
            if !tree.nodes.contains_key(path.as_slice()) && parent != b".git" {
                tree.make_folder(path);
            }
        }
        1 => {
            let parent: Vec<u8> = random.pick(folders.as_slice()).clone();
            let name: Vec<u8> = random_name(random, false);
            let path: Vec<u8> = join_bytes(parent.as_slice(), name.as_slice());
            if !tree.nodes.contains_key(path.as_slice()) {
                tree.make_file(path, b"bytes\n");
            }
        }
        2 => {
            let parent: Vec<u8> = random.pick(folders.as_slice()).clone();
            let path: Vec<u8> = join_bytes(parent.as_slice(), b".git");
            if !tree.nodes.contains_key(path.as_slice()) {
                tree.make_file(path, b"gitdir: x\n");
            }
        }
        3 => {
            let nodes: Vec<Vec<u8>> = tree
                .nodes
                .keys()
                .filter(|path| return !is_protected_hidden(path.as_slice()))
                .cloned()
                .collect();
            if nodes.is_empty() {
                return;
            }
            let path: Vec<u8> = random.pick(nodes.as_slice()).clone();
            tree.remove_path(path.as_slice());
        }
        4 => {
            let nodes: Vec<Vec<u8>> = tree.nodes.keys().cloned().collect();
            let old: Vec<u8> = random.pick(nodes.as_slice()).clone();
            let folders2: Vec<Vec<u8>> = tree.folders();
            let parent: Vec<u8> = random.pick(folders2.as_slice()).clone();
            if below(parent.as_slice(), old.as_slice()) || parent.as_slice() == old.as_slice() {
                return;
            }
            let name: Vec<u8> = random_name(random, false);
            let new: Vec<u8> = join_bytes(parent.as_slice(), name.as_slice());
            if tree.nodes.contains_key(new.as_slice()) || new.as_slice() == old.as_slice() {
                return;
            }
            if is_protected_hidden(old.as_slice()) {
                return;
            }
            tree.rename_path(old.as_slice(), new.as_slice());
        }
        5 => {
            let folders2: Vec<Vec<u8>> = tree
                .folders()
                .into_iter()
                .filter(|path| return !path.is_empty() && !is_protected_hidden(path.as_slice()))
                .collect();
            if folders2.is_empty() {
                return;
            }
            let path: Vec<u8> = random.pick(folders2.as_slice()).clone();
            tree.replace_folder(path.as_slice(), false);
        }
        6 => {
            let folders2: Vec<Vec<u8>> = tree
                .folders()
                .into_iter()
                .filter(|path| return !path.is_empty() && !is_protected_hidden(path.as_slice()))
                .collect();
            if folders2.is_empty() {
                return;
            }
            let path: Vec<u8> = random.pick(folders2.as_slice()).clone();
            tree.replace_folder(path.as_slice(), true);
        }
        7 => {
            let files: Vec<Vec<u8>> = tree
                .nodes
                .iter()
                .filter(|(_path, node)| return node.kind == NodeKind::File)
                .map(|(path, _node)| return path.clone())
                .collect();
            if !files.is_empty() {
                let path: Vec<u8> = random.pick(files.as_slice()).clone();
                if path == b".git" || path.ends_with(b"/.git") {
                    return;
                }
                let real: PathBuf = tree.real(path.as_slice());
                let mut existing: Vec<u8> = std::fs::read(real.as_path()).unwrap_or_default();
                existing.push(b'x');
                let _ignored: Result<(), std::io::Error> = std::fs::write(real.as_path(), existing);
                tree.touch(path.as_slice());
            }
        }
        8 => {
            let folders2: Vec<Vec<u8>> = tree.folders();
            let path: Vec<u8> = random.pick(folders2.as_slice()).clone();
            if !path.is_empty() {
                tree.touch(path.as_slice());
            }
        }
        9 => {
            let folders2: Vec<Vec<u8>> = tree.folders();
            let path: Vec<u8> = random.pick(folders2.as_slice()).clone();
            if !path.is_empty() {
                tree.touch(path.as_slice());
            }
        }
        10 => {
            let from_git: bool = counts.out_of_git <= counts.out_of_trash;
            let hidden_parent: Vec<u8> = if from_git {
                b".git/objects".to_vec()
            } else {
                b".claude/cli-git-trash".to_vec()
            };
            let mut hidden: Vec<Vec<u8>> = tree
                .folders()
                .into_iter()
                .filter(|path| {
                    let hidden_side: bool = if from_git {
                        below(path.as_slice(), b".git")
                    } else {
                        below(path.as_slice(), b".claude/cli-git-trash")
                    };
                    return hidden_side && holds_a_rule_named_descendant(tree, path.as_slice());
                })
                .collect();
            if hidden.is_empty() {
                if !tree.nodes.contains_key(hidden_parent.as_slice()) {
                    return;
                }
                let folder: Vec<u8> = join_bytes(
                    hidden_parent.as_slice(),
                    format!("hidden-{}", random.below(1_000)).as_bytes(),
                );
                if tree.nodes.contains_key(folder.as_slice()) {
                    return;
                }
                tree.make_folder(folder.clone());
                tree.make_folder(join_bytes(folder.as_slice(), b".gradle"));
                hidden.push(folder);
            }
            let visible: Vec<Vec<u8>> = tree
                .folders()
                .into_iter()
                .filter(|path| {
                    return path.as_slice() != b".git"
                        && path.as_slice() != b".claude/cli-git-trash"
                        && !below(path.as_slice(), b".git")
                        && !below(path.as_slice(), b".claude/cli-git-trash");
                })
                .collect();
            if visible.is_empty() {
                return;
            }
            let old: Vec<u8> = random.pick(hidden.as_slice()).clone();
            let parent: Vec<u8> = random.pick(visible.as_slice()).clone();
            if parent == old || below(parent.as_slice(), old.as_slice()) {
                return;
            }
            let new: Vec<u8> = join_bytes(
                parent.as_slice(),
                format!("restored-{}", random.below(1_000)).as_bytes(),
            );
            if tree.nodes.contains_key(new.as_slice()) {
                return;
            }
            tree.rename_path(old.as_slice(), new.as_slice());
            if from_git {
                counts.out_of_git += 1;
            } else {
                counts.out_of_trash += 1;
            }
        }
        11 => {
            let into_git: bool = counts.into_git <= counts.into_trash;
            let mut visible: Vec<Vec<u8>> = tree
                .folders()
                .into_iter()
                .filter(|path| {
                    return !path.is_empty()
                        && path.as_slice() != b".claude"
                        && path.as_slice() != b".git"
                        && path.as_slice() != b".claude/cli-git-trash"
                        && !below(path.as_slice(), b".git")
                        && !below(path.as_slice(), b".claude/cli-git-trash")
                        && holds_a_rule_named_descendant(tree, path.as_slice());
                })
                .collect();
            if visible.is_empty() {
                let folder: Vec<u8> = format!("visible-{}", random.below(1_000)).into_bytes();
                if tree.nodes.contains_key(folder.as_slice()) {
                    return;
                }
                tree.make_folder(folder.clone());
                tree.make_folder(join_bytes(folder.as_slice(), b".gradle"));
                visible.push(folder);
            }
            let hidden_parents: Vec<Vec<u8>> = tree
                .folders()
                .into_iter()
                .filter(|path| {
                    let side: bool = if into_git {
                        path.as_slice() == b".git"
                            || path.as_slice() == b".git/objects"
                            || path.as_slice() == b".git/worktrees"
                    } else {
                        path.as_slice() == b".claude/cli-git-trash"
                            || below(path.as_slice(), b".claude/cli-git-trash")
                    };
                    return side && !path.is_empty();
                })
                .collect();
            if hidden_parents.is_empty() {
                return;
            }
            let old: Vec<u8> = random.pick(visible.as_slice()).clone();
            let parent: Vec<u8> = random.pick(hidden_parents.as_slice()).clone();
            if parent == old || below(parent.as_slice(), old.as_slice()) {
                return;
            }
            let new: Vec<u8> = join_bytes(
                parent.as_slice(),
                format!("hidden-{}", random.below(1_000)).as_bytes(),
            );
            if tree.nodes.contains_key(new.as_slice()) {
                return;
            }
            tree.rename_path(old.as_slice(), new.as_slice());
            if into_git {
                counts.into_git += 1;
            } else {
                counts.into_trash += 1;
            }
        }
        _ => {
            if tree
                .nodes
                .contains_key(b".git/worktrees/registered".as_slice())
            {
                tree.remove_path(b".git/worktrees/registered");
                counts.registration_gone += 1;
            }
        }
    }
}

/// Many seeded random rounds of trees with the rule names,
/// mutations,
/// renames,
/// replacements and time changes,
/// each compared with the full walk.
#[test]
fn random_changed_trees_always_give_what_the_full_walk_gives() {
    const SEED: u64 = 0x1eaf_2026_1226;
    const ROUNDS: usize = 240;
    println!("SEED={SEED}");
    let root: PathBuf = fixture("leave-out-kept-list-random");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    let mut random: Random = Random {
        state: SEED,
    };
    // A starting tree that touches every rule name the brief lists.
    let starting_folders: &[&str] = &[
        "src",
        "pkg",
        "pkg/a",
        "node_modules",
        "node_modules/pkg",
        "target",
        "target/incremental",
        "target/verification",
        "mutants.out",
        "test-results",
        ".claude",
        ".claude/worktrees",
        ".cli-git-worktree-copy-abc",
        "other",
        "other/inner",
        "other/inner/.cache",
        "deep",
        "deep/a",
        "deep/b",
        "deep/c",
        ".git",
        ".git/objects",
        ".git/objects/pack",
        ".git/objects/saved",
        ".git/worktrees",
        ".git/worktrees/registered",
        ".claude/cli-git-trash",
        ".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/d0",
        "registered",
    ];
    for folder in starting_folders {
        let path: Vec<u8> = folder.as_bytes().to_vec();
        if !tree.nodes.contains_key(path.as_slice()) {
            tree.make_folder(path);
        }
    }
    tree.make_file(b"src/main.rs".to_vec(), b"fn main() {}\n");
    tree.make_file(b"pkg/Cargo.toml".to_vec(), b"[package]\n");
    tree.make_file(b"tracked.txt".to_vec(), b"tracked\n");
    tree.make_file(b"other/.git".to_vec(), b"gitdir: x\n");
    tree.make_file(b"registered/.git".to_vec(), b"gitdir: x\n");
    tree.make_folder(b".git/objects/saved/.gradle".to_vec());
    tree.make_folder(
        b".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/d0/.gradle".to_vec(),
    );
    let mut tracked: HashSet<Vec<u8>> = HashSet::new();
    tracked.insert(b"tracked.txt".to_vec());
    tracked.insert(b"src".to_vec());
    let mut snapshot: SnapshotIdentity = SnapshotIdentity {
        guid: 7,
        creation_txg: 100,
    };
    let (_left_out, mut list, _folders_start): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, snapshot);
    let mut from_list: usize = 0;
    let mut walked: usize = 0;
    let mut counts: MoveCounts = MoveCounts::default();
    for round in 0..ROUNDS {
        let old_nodes: BTreeMap<Vec<u8>, Node> = tree.nodes.clone();
        let changes_count: usize = 1 + random.below(3);
        for _index in 0..changes_count {
            one_change(&mut tree, &mut random, &tracked, &mut counts);
        }
        let changes: Vec<ChangedPath> = tree.changes_from(&old_nodes);
        let next_snapshot: SnapshotIdentity = SnapshotIdentity {
            guid: snapshot.guid,
            creation_txg: snapshot.creation_txg + 1,
        };
        let (expected, expected_list, _folders_round): (Vec<LeftOutFolder>, KeptList, usize) =
            full_list(&tree, &tracked, next_snapshot);
        let _expected: Vec<LeftOutFolder> = expected;
        let mut view: ModelTree<'_> = ModelTree {
            tree: &tree,
        };
        let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
            &list,
            snapshot,
            next_snapshot,
            changes.as_slice(),
            false,
            &tracked,
            Prune::main_checkout(),
            &mut view,
        );
        match answer {
            LeaveOutAnswer::Walk(_reason) => {
                walked += 1;
                list = expected_list;
            }
            LeaveOutAnswer::FromList(found) => {
                from_list += 1;
                let (expected_now, _expected_list_now, _folders_now): (
                    Vec<LeftOutFolder>,
                    KeptList,
                    usize,
                ) = full_list(&tree, &tracked, next_snapshot);
                assert_eq!(
                    found.left_out, expected_now,
                    "seed {SEED} round {round}: change list differs from full walk"
                );
                for entry in &found.list.entries {
                    let node: Node =
                        *tree
                            .nodes
                            .get(entry.relative.as_slice())
                            .unwrap_or_else(|| {
                                panic!(
                                    "seed {SEED} round {round}: no node for {}",
                                    String::from_utf8_lossy(entry.relative.as_slice())
                                )
                            });
                    assert_eq!(entry.identity, node.identity, "seed {SEED} round {round}");
                }
                list = found.list;
            }
        }
        snapshot = next_snapshot;
        if !list.entries.is_empty() {
            let lost: Vec<u8> = list.entries[random.below(list.entries.len())]
                .relative
                .clone();
            let mut hidden: BTreeSet<Vec<u8>> = BTreeSet::new();
            hidden.insert(lost);
            if list_route_is_used(true, true) {
                let mut pruned: PrunedModelTree<'_> = PrunedModelTree {
                    inner: ModelTree {
                        tree: &tree,
                    },
                    hidden,
                };
                let resumed: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
                    &list,
                    snapshot,
                    snapshot,
                    &[],
                    false,
                    &tracked,
                    Prune::main_checkout(),
                    &mut pruned,
                );
                match resumed {
                    LeaveOutAnswer::FromList(found) => {
                        assert_eq!(
                            found.list.entries, list.entries,
                            "seed {SEED} round {round}: a resumed add dropped an entry the complete list keeps"
                        );
                    }
                    LeaveOutAnswer::Walk(reason) => {
                        panic!(
                            "seed {SEED} round {round}: a resumed add walked instead of keeping the list: {reason}"
                        )
                    }
                }
            }
            counts.resumed_add += 1;
        }
    }
    println!(
        "SEED={SEED} from_list={from_list} walked={walked} out_of_git={} out_of_trash={} into_git={} into_trash={} registration_gone={} resumed_add={}",
        counts.out_of_git,
        counts.out_of_trash,
        counts.into_git,
        counts.into_trash,
        counts.registration_gone,
        counts.resumed_add,
    );
    assert!(
        from_list >= 20,
        "seed {SEED}: only {from_list} rounds used the kept list"
    );
    assert!(
        counts.out_of_git > 0,
        "the seeded rounds move a folder out of .git"
    );
    assert!(
        counts.out_of_trash > 0,
        "the seeded rounds move a folder out of the trash"
    );
    assert!(
        counts.into_git > 0,
        "the seeded rounds move a folder into .git"
    );
    assert!(
        counts.into_trash > 0,
        "the seeded rounds move a folder into the trash"
    );
    assert!(
        counts.registration_gone > 0,
        "the seeded rounds remove a registration"
    );
    assert!(
        counts.resumed_add > 0,
        "the seeded rounds check a resumed add"
    );
    remove(root.as_path());
}

/// A renamed folder is walked whole,
/// so a left-out folder that moved inside it is found at its new path.
#[test]
fn a_renamed_folder_is_walked_whole() {
    let root: PathBuf = fixture("leave-out-kept-list-rename");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    tree.make_folder(b"old".to_vec());
    tree.make_folder(b"old/.cache".to_vec());
    tree.make_file(b"old/kept.txt".to_vec(), b"x\n");
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let from: SnapshotIdentity = SnapshotIdentity {
        guid: 9,
        creation_txg: 10,
    };
    let (_left, list, _folders): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, from);
    let old_nodes: BTreeMap<Vec<u8>, Node> = tree.nodes.clone();
    tree.rename_path(b"old", b"new");
    let changes: Vec<ChangedPath> = tree.changes_from(&old_nodes);
    let to: SnapshotIdentity = SnapshotIdentity {
        guid: 9,
        creation_txg: 11,
    };
    let mut view: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        changes.as_slice(),
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view,
    );
    match answer {
        LeaveOutAnswer::Walk(reason) => panic!("a rename this small should not walk: {reason}"),
        LeaveOutAnswer::FromList(found) => {
            assert_eq!(
                found.left_out,
                vec![LeftOutFolder {
                    relative: b"new/.cache".to_vec(),
                    checkout: false,
                }]
            );
        }
    }
    remove(root.as_path());
}

/// An unchanged tree lists no folder and asks no identity.
/// Adding one file in a kept folder lists only that folder.
/// A change set as large as the walk's own folder count answers walk.
#[test]
fn counts_are_zero_for_no_change_and_the_walk_is_chosen_when_changes_are_many() {
    let root: PathBuf = fixture("leave-out-kept-list-counts");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    tree.make_folder(b"src".to_vec());
    tree.make_folder(b"src/.cache".to_vec());
    tree.make_file(b"src/file.txt".to_vec(), b"a\n");
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let from: SnapshotIdentity = SnapshotIdentity {
        guid: 3,
        creation_txg: 20,
    };
    let (_left, list, walked_folders): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, from);
    let to: SnapshotIdentity = SnapshotIdentity {
        guid: 3,
        creation_txg: 21,
    };
    let mut view: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let empty: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        &[],
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view,
    );
    match empty {
        LeaveOutAnswer::Walk(reason) => panic!("no change should not walk: {reason}"),
        LeaveOutAnswer::FromList(found) => {
            assert_eq!(found.work, LeaveOutWork::default());
            assert_eq!(found.left_out.len(), 1);
        }
    }
    let old_nodes: BTreeMap<Vec<u8>, Node> = tree.nodes.clone();
    tree.make_file(b"src/new.txt".to_vec(), b"b\n");
    let changes: Vec<ChangedPath> = tree.changes_from(&old_nodes);
    let mut view2: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let one: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        changes.as_slice(),
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view2,
    );
    match one {
        LeaveOutAnswer::Walk(reason) => panic!("one new file should not walk: {reason}"),
        LeaveOutAnswer::FromList(found) => {
            assert_eq!(found.work.folders_listed, 1);
            assert!(found.work.entries_listed >= 2);
            assert_eq!(found.work.identity_lookups, 0);
        }
    }
    let mut many: Vec<ChangedPath> = Vec::new();
    let synthetic_identity: ObjectIdentity = ObjectIdentity {
        object: 10,
        generation: 1,
        mode: 0o100_644,
    };
    for index in 0..=walked_folders {
        many.push(ChangedPath {
            relative: format!("src/many-{index}.txt").into_bytes(),
            kind: ChangeKind::Created,
            renamed_from: None,
            folder: Some(false),
            object: synthetic_identity.object + index as u64,
            generation: synthetic_identity.generation,
            mode: synthetic_identity.mode,
        });
    }
    let mut view3: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let too_many: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        many.as_slice(),
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view3,
    );
    match too_many {
        LeaveOutAnswer::FromList(_found) => {
            panic!("changes at the walk's folder count must choose the walk")
        }
        LeaveOutAnswer::Walk(_reason) => {}
    }
    remove(root.as_path());
}

/// A kept list naming a worktree folder the clone no longer has drops that folder,
/// keeps the folder that is still there,
/// and does not invent one for another existing folder no change names.
#[test]
fn a_list_entry_gone_from_the_clone_is_dropped_and_a_present_one_stays() {
    let root: PathBuf = fixture("leave-out-gone-worktree");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    tree.make_folder(b".claude".to_vec());
    tree.make_folder(b".claude/worktrees".to_vec());
    tree.make_folder(b".claude/worktrees/pool-list-a".to_vec());
    tree.make_file(
        b".claude/worktrees/pool-list-a/.git".to_vec(),
        b"gitdir: a\n",
    );
    tree.make_folder(b".claude/worktrees/pool-list-b".to_vec());
    tree.make_file(
        b".claude/worktrees/pool-list-b/.git".to_vec(),
        b"gitdir: b\n",
    );
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let from: SnapshotIdentity = SnapshotIdentity {
        guid: 7,
        creation_txg: 70,
    };
    let (_left, list, _folders): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, from);
    assert_eq!(
        list.entries.len(),
        2,
        "the fixture list names both worktree folders"
    );
    // The add sets aside the registered nested worktree before it reads the list.
    tree.remove_path(b".claude/worktrees/pool-list-a");
    tree.make_folder(b".gradle".to_vec());
    let to: SnapshotIdentity = SnapshotIdentity {
        guid: 7,
        creation_txg: 71,
    };
    let mut view: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        &[],
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view,
    );
    match answer {
        LeaveOutAnswer::Walk(reason) => panic!("the present entry should not walk: {reason}"),
        LeaveOutAnswer::FromList(found) => {
            assert_eq!(
                found.left_out,
                vec![LeftOutFolder {
                    relative: b".claude/worktrees/pool-list-b".to_vec(),
                    checkout: true,
                }],
                "the gone worktree folder is dropped, the present one stays, and .gradle is not invented"
            );
            assert_eq!(
                found
                    .list
                    .entries
                    .iter()
                    .map(|entry| return entry.relative.clone())
                    .collect::<Vec<Vec<u8>>>(),
                vec![b".claude/worktrees/pool-list-b".to_vec()],
                "the new list drops the folder the clone already lost"
            );
        }
    }
    remove(root.as_path());
}

/// A folder moved out of `.git` or the trash is walked at its new path,
/// and a folder moved into either is not walked there.
#[test]
fn folders_moved_out_of_and_into_git_or_the_trash_follow_the_walk() {
    let root: PathBuf = fixture("leave-out-moved-out-of-hidden");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    let trash_name: String = "a".repeat(40);
    let trash_entry: String = format!(".claude/cli-git-trash/{trash_name}/d0");
    tree.make_folder(b".git".to_vec());
    tree.make_folder(b".git/objects".to_vec());
    tree.make_folder(b".git/objects/saved".to_vec());
    tree.make_folder(b".git/objects/saved/.gradle".to_vec());
    tree.make_folder(b".claude".to_vec());
    tree.make_folder(b".claude/cli-git-trash".to_vec());
    tree.make_folder(format!(".claude/cli-git-trash/{trash_name}").into_bytes());
    tree.make_folder(trash_entry.clone().into_bytes());
    tree.make_folder(format!("{trash_entry}/.gradle").into_bytes());
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let from: SnapshotIdentity = SnapshotIdentity {
        guid: 21,
        creation_txg: 30,
    };
    let (_left, list, _folders): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, from);
    let old_nodes: BTreeMap<Vec<u8>, Node> = tree.nodes.clone();
    tree.rename_path(b".git/objects/saved", b"restored-from-git");
    tree.rename_path(trash_entry.as_bytes(), b"restored-from-trash");
    let changes: Vec<ChangedPath> = tree.changes_from(&old_nodes);
    let to: SnapshotIdentity = SnapshotIdentity {
        guid: 21,
        creation_txg: 31,
    };
    let mut view: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        changes.as_slice(),
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view,
    );
    match answer {
        LeaveOutAnswer::Walk(reason) => {
            panic!("moving out of hidden folders should not walk: {reason}")
        }
        LeaveOutAnswer::FromList(found) => {
            let mut paths: Vec<Vec<u8>> = found
                .left_out
                .iter()
                .map(|entry| return entry.relative.clone())
                .collect();
            paths.sort();
            assert_eq!(
                paths,
                vec![
                    b"restored-from-git/.gradle".to_vec(),
                    b"restored-from-trash/.gradle".to_vec(),
                ],
                "the folders moved out are walked at their new paths"
            );
        }
    }
    remove(root.as_path());
}

/// A folder moved into `.git` or the trash is not walked there.
#[test]
fn folders_moved_into_git_or_the_trash_are_not_walked_there() {
    let root: PathBuf = fixture("leave-out-moved-into-hidden");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    let trash_name: String = "b".repeat(40);
    tree.make_folder(b".git".to_vec());
    tree.make_folder(b"visible-git".to_vec());
    tree.make_folder(b"visible-git/.gradle".to_vec());
    tree.make_folder(b"visible-trash".to_vec());
    tree.make_folder(b"visible-trash/.gradle".to_vec());
    tree.make_folder(b".claude".to_vec());
    tree.make_folder(b".claude/cli-git-trash".to_vec());
    tree.make_folder(format!(".claude/cli-git-trash/{trash_name}").into_bytes());
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let from: SnapshotIdentity = SnapshotIdentity {
        guid: 22,
        creation_txg: 40,
    };
    let (_left, list, _folders): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, from);
    let old_nodes: BTreeMap<Vec<u8>, Node> = tree.nodes.clone();
    tree.rename_path(b"visible-git", b".git/moved-git");
    tree.rename_path(
        b"visible-trash",
        format!(".claude/cli-git-trash/{trash_name}/moved-trash").as_bytes(),
    );
    let changes: Vec<ChangedPath> = tree.changes_from(&old_nodes);
    let to: SnapshotIdentity = SnapshotIdentity {
        guid: 22,
        creation_txg: 41,
    };
    let mut view: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        changes.as_slice(),
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view,
    );
    match answer {
        LeaveOutAnswer::Walk(reason) => {
            panic!("moving into hidden folders should not walk: {reason}")
        }
        LeaveOutAnswer::FromList(found) => {
            assert!(
                found.left_out.is_empty(),
                "nothing is walked inside .git or the trash: {:?}",
                found.left_out
            );
        }
    }
    remove(root.as_path());
}

/// A file replaced by a folder with a rule name at the same path and reused object number
/// is left out as the walk leaves it out.
#[test]
fn a_folder_with_a_rule_name_reusing_an_object_number_is_left_out() {
    let root: PathBuf = fixture("leave-out-reused-object-rule-name");
    let mut tree: SnapshotTree = SnapshotTree::new(root.as_path());
    tree.make_folder(b"app".to_vec());
    tree.make_file(b"app/.gradle".to_vec(), b"a file\n");
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let from: SnapshotIdentity = SnapshotIdentity {
        guid: 23,
        creation_txg: 50,
    };
    let (_left, list, _folders): (Vec<LeftOutFolder>, KeptList, usize) =
        full_list(&tree, &tracked, from);
    let old_nodes: BTreeMap<Vec<u8>, Node> = tree.nodes.clone();
    let old_node: Node = *old_nodes
        .get(b"app/.gradle".as_slice())
        .expect("the file node");
    tree.remove_path(b"app/.gradle");
    std::fs::create_dir(tree.real(b"app/.gradle").as_path()).expect("the folder takes the name");
    tree.nodes.insert(
        b"app/.gradle".to_vec(),
        Node {
            kind: NodeKind::Folder,
            identity: ObjectIdentity {
                object: old_node.identity.object,
                generation: old_node.identity.generation,
                mode: 0o040_755,
            },
        },
    );
    tree.touched.insert(b"app/.gradle".to_vec());
    let changes: Vec<ChangedPath> = tree.changes_from(&old_nodes);
    let to: SnapshotIdentity = SnapshotIdentity {
        guid: 23,
        creation_txg: 51,
    };
    let mut view: ModelTree<'_> = ModelTree {
        tree: &tree,
    };
    let answer: LeaveOutAnswer = leave_outs_from_kept_list_and_changes(
        &list,
        from,
        to,
        changes.as_slice(),
        false,
        &tracked,
        Prune::main_checkout(),
        &mut view,
    );
    match answer {
        LeaveOutAnswer::Walk(reason) => panic!("one folder change should not walk: {reason}"),
        LeaveOutAnswer::FromList(found) => {
            assert_eq!(
                found.left_out,
                vec![LeftOutFolder {
                    relative: b"app/.gradle".to_vec(),
                    checkout: false,
                }],
                "the rule-named folder is left out even with the old object number"
            );
        }
    }
    remove(root.as_path());
}

/// The encoded list round-trips,
/// refuses a bad checksum whole,
/// and writes by rename.
#[test]
fn a_kept_list_round_trips_and_refuses_what_does_not_fit() {
    let root: PathBuf = fixture("leave-out-kept-list-bytes");
    let list: KeptList = KeptList {
        snapshot: SnapshotIdentity {
            guid: 42,
            creation_txg: 43,
        },
        rules_version: LEAVE_OUT_RULES_VERSION,
        folders_walked: 66_052,
        walk_ms: 0,
        walked_at_seconds: 0,
        tracked_dirs_digest: 0,
        entries: vec![KeptLeftOut {
            relative: b"node_modules/.cache".to_vec(),
            checkout: false,
            identity: ObjectIdentity {
                object: 77,
                generation: 2,
                mode: 0o040_755,
            },
        }],
    };
    let bytes: Vec<u8> = encode_kept_list(&list).expect("a list fits");
    assert_eq!(
        decode_kept_list(bytes.as_slice()).expect("the list reads"),
        list
    );
    assert!(mode_is_folder(0o040_755));
    let mut damaged: Vec<u8> = bytes.clone();
    damaged[12] ^= 1;
    assert!(decode_kept_list(damaged.as_slice()).is_err());
    let mut unsorted: KeptList = list.clone();
    unsorted.entries.push(KeptLeftOut {
        relative: b"a".to_vec(),
        checkout: false,
        identity: unsorted.entries[0].identity,
    });
    assert!(encode_kept_list(&unsorted).is_err());
    let path: PathBuf = root.join("list");
    write_kept_list_atomically(path.as_path(), &list).expect("the list writes");
    assert_eq!(
        read_kept_list(path.as_path()).expect("the list reads"),
        list
    );
    let left: Vec<PathBuf> = std::fs::read_dir(root.as_path())
        .expect("the fixture root")
        .map(|entry| return entry.expect("an entry").path())
        .collect();
    assert_eq!(left, vec![path]);
    remove(root.as_path());
}
