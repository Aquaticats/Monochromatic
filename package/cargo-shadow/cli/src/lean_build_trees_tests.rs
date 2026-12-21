//! The tests of what a tree's dependency information names:
//! a lead is a prerequisite of a rule and never the head of one,
//! the escaping both producers write is read back,
//! a prerequisite under the build base is no lead at all,
//! and a file that lists nothing outside the tree,
//! the base,
//! the registry,
//! git and the toolchains sends the search on to the next file.
//! Why:
//! A dependency-information file holds more than one rule,
//! and in a tree copied from another tree the later rules' heads name the tree it was copied from.
//! A lead read from a head named a file no file system holds,
//! so a live tree looked abandoned and was removed on a reason that was false
//! (issue 6676).
//! The same shape reaches a copy through a prerequisite,
//! which names a file the origin's build wrote into its own tree (`OUT_DIR`),
//! and through the order the file system listed two files in
//! (Medium 1 and Medium 3 of the alpha.20 read).

use std::{
    collections::HashSet,
    fs,
    os::unix::{
        fs::PermissionsExt,
        fs::symlink,
    },
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use crate::lean_build_trees::{
    DEPENDENCY_FILE_BYTES,
    SourceScopes,
    Tree,
    TreeKind,
    TreeListing,
    WalkUnknown,
    Workspace,
    list_trees,
    list_trees_with_the_folders_not_listed,
    profile_dirs_of,
    workspace_of,
};
use crate::lean_identity::Deadline;
use crate::lean_idle_trees::{
    IdlePolicy,
    KeepCause,
    TreeOutcome,
    TreeVerdict,
    collect_idle_trees,
};
use crate::lean_keyed_folder::workspace_key;
use crate::lean_test_support::{
    DAY,
    NOW,
    age_everything,
    make_profile,
    make_tree,
    real_environment,
    set_time,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

/// The idle period of these tests for a tree whose workspace is gone.
const IDLE: i64 = 3 * DAY;

/// The idle period for a tree nothing identifies.
const UNIDENTIFIED_IDLE: i64 = 10 * DAY;

/// The policy of these tests.
const POLICY: IdlePolicy = IdlePolicy {
    idle_seconds: IDLE,
    unidentified_idle_seconds: UNIDENTIFIED_IDLE,
};

/// What:
/// `fn deadline() -> Deadline` is the read's bound on time for these fixtures:
/// long enough that no control meets it by accident.
/// Why:
/// The reader is handed the pass's deadline,
/// and a control of a read the deadline stopped makes one of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = (): Deadline => Deadline.after(120);
/// ```
fn deadline() -> Deadline {
    return Deadline::after(Duration::from_secs(120));
}

/// What:
/// `fn fixture_scopes(base: &Path) -> SourceScopes` is where a fixture's sources can lie:
/// the base,
/// and the cargo home under the fixture root,
/// which is where `registry_source` puts the registry.
/// Why:
/// The scopes are what tells a build output from a source,
/// and a fixture's registry is not under this account's cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureScopes = (base: string): SourceScopes => sourceScopes(base, join(dirname(base), '.cargo'));
/// ```
fn fixture_scopes(base: &Path) -> SourceScopes {
    return SourceScopes::new(
        base,
        &base.parent().expect("the fixture root").join(".cargo"),
    );
}

/// What:
/// `fn tree_at(path: &Path) -> Tree` is a tree of Cargo's own template at a path.
/// Why:
/// A fixture tree made by `make_tree` is in the legacy layout unless its relative path names a toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeAt = (path: string): Tree => ({ path, kind: { layout: 'legacy' } });
/// ```
fn tree_at(path: &Path) -> Tree {
    return Tree {
        path: path.to_path_buf(),
        kind: TreeKind::Legacy,
    };
}

/// What:
/// `fn workspace_at(base: &Path, path: &Path) -> Workspace` is what a fixture tree's records say about its workspace.
/// Why:
/// Every control that reads a verdict reads this answer,
/// and the scopes come from the base the tree is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workspaceAt = (base: string, path: string): Workspace => workspaceOf(treeAt(path), fixtureScopes(base));
/// ```
fn workspace_at(
    base: &Path,
    path: &Path,
) -> Workspace {
    return workspace_of(&tree_at(path), &fixture_scopes(base), &deadline());
}

/// What:
/// `fn dependency_file(tree: &Path, package: &str) -> PathBuf` makes the `out` directory of one unit of a fixture tree
/// and answers the dependency-information file it holds the room for.
/// Why:
/// The reader finds these files below `<tree>/<profile>/build/<package>/<hash>/out`,
/// and a fixture needs the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dependencyFile = (tree: string, pkg: string): string => { const out = join(tree, 'debug', 'build', pkg, '00000000000000aa', 'out'); mkdirSync(out, { recursive: true }); return join(out, `${pkg}.d`); }
/// ```
fn dependency_file(
    tree: &Path,
    package: &str,
) -> PathBuf {
    let out: PathBuf = tree
        .join("debug")
        .join("build")
        .join(package)
        .join("00000000000000aa")
        .join("out");
    fs::create_dir_all(&out).expect("out directory");
    // What: `out.join(format!("{package}.d"))` is that directory with the reader's extension appended.
    // Why: The reader picks the files it reads by the `.d` extension.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(out, `${pkg}.d`);
    // ```
    return out.join(format!("{package}.d"));
}

/// What:
/// `fn written(path: &Path, text: &str)` puts dependency information where the reader looks for it.
/// Why:
/// Every control below differs in the text and agrees on where it goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = (path: string, text: string): void => { writeFileSync(path, text); }
/// ```
fn written(
    path: &Path,
    text: &str,
) {
    fs::write(path, text).expect("dependency information");
}

/// What:
/// `fn unit_dependency_file(profile: &Path, package: &str) -> PathBuf` makes one unit's `out` directory inside the profile
/// directory it is given and answers the dependency-information file it holds.
/// Why:
/// `dependency_file` always writes into the `debug` profile,
/// and a control of a second profile directory needs its file inside
/// that second directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitDependencyFile = (profile: string, pkg: string): string => { const out = join(profile, 'build', pkg, '00000000000000bb', 'out'); mkdirSync(out, { recursive: true }); return join(out, `${pkg}.d`); }
/// ```
fn unit_dependency_file(
    profile: &Path,
    package: &str,
) -> PathBuf {
    let out: PathBuf = profile
        .join("build")
        .join(package)
        .join("00000000000000bb")
        .join("out");
    fs::create_dir_all(&out).expect("out directory");
    return out.join(format!("{package}.d"));
}

/// What:
/// `fn deps_file(profile: &Path, name: &str) -> PathBuf` is the dependency-information file one unit of a profile directory's
/// `deps` folder holds.
/// Why:
/// A tree built by an older Cargo keeps one `.d` file beside its artifacts for each unit,
/// and a `deps` folder holds hundreds of them,
/// which is the shape the cap was measured on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const depsFile = (profile: string, name: string): string => join(profile, 'deps', `${name}.d`);
/// ```
fn deps_file(
    profile: &Path,
    name: &str,
) -> PathBuf {
    fs::create_dir_all(profile.join("deps")).expect("deps directory");
    return profile.join("deps").join(format!("{name}.d"));
}

/// What:
/// `fn deps_head(profile: &Path, name: &str) -> String` is the head of the rule a `deps` file holds:
/// the artifact the rule writes.
/// Why:
/// A rule's head is an output of the tree and never a source,
/// so a fixture that puts one there shows a reader that takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const depsHead = (profile: string, name: string): string => join(profile, 'deps', name);
/// ```
fn deps_head(
    profile: &Path,
    name: &str,
) -> String {
    return profile.join("deps").join(name).display().to_string();
}

/// What:
/// `fn make_source(path: &Path) -> PathBuf` makes a source file that exists and answers its path.
/// Why:
/// A lead to a file that is there keeps the tree,
/// so a control of a live lead needs the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSource = (path: string): string => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, ''); return path; };
/// ```
fn make_source(path: &Path) -> PathBuf {
    fs::create_dir_all(path.parent().expect("source directory")).expect("source directory");
    fs::write(path, b"").expect("source");
    return path.to_path_buf();
}

/// What:
/// `fn collected(base: &Path) -> (Vec<TreeOutcome>, Vec<String>)` judges every tree of a fixture base by a dry run,
/// so nothing is removed,
/// and answers what it decided and every line it printed.
/// Why:
/// The reason a tree is kept or removed is what these controls read;
/// a dry run is the run whose lines a reader saw when this defect was measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const collected = (base: string): { outcomes: TreeOutcome[]; log: string[] } => { const trees = listTrees(base); const log: string[] = []; const collection = collectIdleTrees(trees, [], fixtureScopes(base), new Set(), POLICY, realEnvironment(), NOW, true, Deadline.after(120), log); return { outcomes: collection.outcomes, log }; }
/// ```
fn collected(base: &Path) -> (Vec<TreeOutcome>, Vec<String>) {
    // What: `list_trees(base)` is the trees the reader finds in the fixture's two-character shard directories.
    // Why: The collection judges exactly what the run's own listing gives it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trees: Tree[] = listTrees(base);
    // ```
    let trees: Vec<Tree> = list_trees(base, &deadline()).expect("a fixture base is listed whole");
    let mut log: Vec<String> = Vec::new();
    let retired: HashSet<String> = HashSet::new();
    let collection = collect_idle_trees(
        &trees,
        &[],
        &fixture_scopes(base),
        &retired,
        &HashSet::new(),
        &POLICY,
        &real_environment(),
        NOW,
        true,
        &Deadline::after(Duration::from_secs(120)),
        &mut log,
    );
    return (collection.outcomes, log);
}

/// What:
/// `fn verdict_for<'a>(outcomes: &'a [TreeOutcome], tree: &Path) -> &'a TreeVerdict` is what the collection decided about one
/// tree.
/// Why:
/// A control that found no outcome at all would otherwise pass by reading nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdictFor = (outcomes: TreeOutcome[], tree: string): TreeVerdict => { const found = outcomes.find((outcome) => outcome.tree === tree); if (!found) throw new Error(`no outcome for ${tree}`); return found.verdict; }
/// ```
fn verdict_for<'a>(
    outcomes: &'a [TreeOutcome],
    tree: &Path,
) -> &'a TreeVerdict {
    for outcome in outcomes {
        if outcome.tree == tree {
            return &outcome.verdict;
        }
    }
    panic!("no outcome for {}", tree.display());
}

/// What:
/// `fn rule(head: &str, prerequisites: &[&str]) -> String` is one rule as both producers write it:
/// the head,
/// a colon and one space,
/// the prerequisites separated by spaces,
/// and the blank line after the rule.
/// Why:
/// The producers' shape is what the reader has to understand;
/// rustc writes it at `compiler/rustc_interface/src/passes.rs:724-732` of the pinned `nightly-2026-11-28`
/// (`write_deps_to_file`),
/// and cargo at `src/compiler/output_depinfo.rs:183-187` of `ae8f06eb4`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rule = (head: string, prerequisites: string[]): string => `${head}: ${prerequisites.join(' ')}\n\n`;
/// ```
fn rule(
    head: &str,
    prerequisites: &[&str],
) -> String {
    return format!("{head}: {}\n\n", prerequisites.join(" "));
}

/// What:
/// `fn empty_rule(head: &str) -> String` is a rule that lists no prerequisite,
/// which rustc appends for every input file so that `make` does not fail when one is deleted
/// (`compiler/rustc_interface/src/passes.rs:734-739`,
/// issue rust-lang/rust#28735).
/// Why:
/// These are the lines that name a file and list nothing,
/// and a reader that takes a path from them takes a head.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const emptyRule = (head: string): string => `${head}:\n`;
/// ```
fn empty_rule(head: &str) -> String {
    return format!("{head}:\n");
}

/// What:
/// `fn registry_source(root: &Path, name: &str) -> PathBuf` makes the source file of one registry crate that exists on disk
/// and answers its path,
/// under the `.cargo/registry` fragment the reader excludes.
/// Why:
/// A file that lists only registry sources is the ordinary case,
/// and the sources exist so that no control passes because they happen to be absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const registrySource = (root: string, name: string): string => { const path = join(root, '.cargo', 'registry', 'src', 'index.crates.io-1949cf8c6b5b557f', name, 'src', 'lib.rs'); mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, ''); return path; }
/// ```
fn registry_source(
    root: &Path,
    name: &str,
) -> PathBuf {
    let source: PathBuf = root
        .join(".cargo")
        .join("registry")
        .join("src")
        .join("index.crates.io-1949cf8c6b5b557f")
        .join(name)
        .join("src")
        .join("lib.rs");
    fs::create_dir_all(source.parent().expect("source directory"))
        .expect("registry source directory");
    fs::write(&source, b"").expect("registry source");
    return source;
}

/// What:
/// `fn copied_trees_dependency_file(copied_from: &Path, tree: &Path, registry: &Path) -> String` is the dependency
/// information a build-script unit holds in a tree copied from another tree.
/// Why:
/// It is the exact shape of the file this defect was measured on,
/// and only that shape shows a head among the tokens the reader takes a path from.
/// The shape is copied from a real capture on this machine,
/// `~/.cargo/build/00/01f60d9f1a7537/debug/build/anstream/29efc37809d10bfd/out/anstream-29efc37809d10bfd.d`
/// (written 2026-11-18 21:47:54 -0500,
/// kept as `a-copied-trees-build-script-dep-info-captured-2026-11-28.d` in the round's records):
/// two rules whose heads are the two outputs the unit writes and whose prerequisites are the crate's registry sources,
/// then one empty rule for each of those sources.
/// The capture's two tree roots are replaced by `copied_from` and `tree`,
/// and its registry root by `registry`;
/// nothing else of it is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiedTreesDependencyFile = (copiedFrom: string, tree: string, registry: string): string => {
///   const unit = 'anstream/29efc37809d10bfd';
///   const depInfo = `${tree}/debug/build/${unit}/out/anstream-29efc37809d10bfd.d`;
///   const rmeta = `${copiedFrom}/debug/build/${unit}/out/libanstream-29efc37809d10bfd.rmeta`;
///   return `${rule(depInfo, [registry])}${rule(rmeta, [registry])}${emptyRule(registry)}`;
/// };
/// ```
fn copied_trees_dependency_file(
    copied_from: &Path,
    tree: &Path,
    registry: &Path,
) -> String {
    let unit: &str = "anstream/29efc37809d10bfd";
    let dep_info: String = format!(
        "{}/debug/build/{unit}/out/anstream-29efc37809d10bfd.d",
        tree.display()
    );
    let rmeta: String = format!(
        "{}/debug/build/{unit}/out/libanstream-29efc37809d10bfd.rmeta",
        copied_from.display()
    );
    let source: String = registry.display().to_string();
    let mut text: String = String::new();
    text.push_str(&rule(&dep_info, &[&source]));
    text.push_str(&rule(&rmeta, &[&source]));
    text.push_str(&empty_rule(&source));
    return text;
}

/// What:
/// `fn copied_trees_out_dir_file(copied_from: &Path, tree: &Path, registry: &Path) -> String` is the dependency information a
/// unit holds when a build script wrote a file into its own tree and the unit includes it.
/// Why:
/// It is the shape the alpha.20 read found in the real base,
/// `~/.cargo/build/00/1f68fcbc52a924/debug/build/serde_core/746f96b46072504d/out/serde_core-746f96b46072504d.d`,
/// whose first rule lists the registry sources and then `.../debug/build/serde_core/71ee63e2cba13ab5/out/private.rs`,
/// a file inside the tree the build wrote.
/// The capture's own roots are replaced by `copied_from` and `tree`,
/// and its registry root by `registry`;
/// its `# env-dep:OUT_DIR=` comment line is kept,
/// because a comment names nothing and must not become a lead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiedTreesOutDirFile = (copiedFrom: string, tree: string, registry: string): string => {
///   const outDir = `${copiedFrom}/debug/build/serde_core/71ee63e2cba13ab5/out`;
///   const depInfo = `${tree}/debug/build/serde_core/746f96b46072504d/out/serde_core-746f96b46072504d.d`;
///   return `${rule(depInfo, [registry, `${outDir}/private.rs`])}${emptyRule(registry)}# env-dep:OUT_DIR=${outDir}\n`;
/// };
/// ```
fn copied_trees_out_dir_file(
    copied_from: &Path,
    tree: &Path,
    registry: &Path,
) -> String {
    let out_dir: String = format!(
        "{}/debug/build/serde_core/71ee63e2cba13ab5/out",
        copied_from.display()
    );
    let dep_info: String = format!(
        "{}/debug/build/serde_core/746f96b46072504d/out/serde_core-746f96b46072504d.d",
        tree.display()
    );
    let source: String = registry.display().to_string();
    let mut text: String = String::new();
    text.push_str(&rule(
        &dep_info,
        &[&source, &format!("{out_dir}/private.rs")],
    ));
    text.push_str(&empty_rule(&source));
    text.push_str(&format!("# env-dep:OUT_DIR={out_dir}\n"));
    return text;
}

/// What:
/// `fn keyed_folder(base: &Path, toolchain: &str, named_by_its_name: &Path) -> PathBuf` makes a keyed folder whose own name is the
/// key of one workspace and answers where it is.
/// Why:
/// The shadow names a keyed folder after the workspace it was made for,
/// so a fixture that holds a ledger of another workspace has to say which workspace the name was made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyedFolder = (base: string, toolchain: string, namedByItsName: string): string => { const [shard, key] = workspaceKey(namedByItsName); const tree = join(base, 'toolchain', toolchain, shard, key); mkdirSync(join(tree, 'debug'), { recursive: true }); writeFileSync(join(tree, 'debug', '.cargo-lock'), ''); return tree; };
/// ```
fn keyed_folder(
    base: &Path,
    toolchain: &str,
    named_by_its_name: &Path,
) -> PathBuf {
    let (shard, key) = workspace_key(named_by_its_name);
    let tree: PathBuf = base.join("toolchain").join(toolchain).join(shard).join(key);
    fs::create_dir_all(tree.join("debug")).expect("the profile directory");
    fs::write(tree.join("debug").join(".cargo-lock"), b"").expect("the lock file");
    return tree;
}

/// What:
/// `fn ledger(tree: &Path, root: &Path)` writes the record the shadow leaves in a keyed folder.
/// Why:
/// A ledger is the only thing that says which workspace a keyed folder was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = (tree: string, root: string): void => { writeFileSync(join(tree, '.cargo-shadow-workspace'), `${root}\n`); };
/// ```
fn ledger(
    tree: &Path,
    root: &Path,
) {
    fs::write(
        tree.join(".cargo-shadow-workspace"),
        format!(
            "{}
",
            root.display()
        ),
    )
    .expect("the ledger");
}

/// What:
/// `fn keyed_at(base: &Path, path: &Path, toolchain: &str) -> Workspace` is what a keyed folder's records say about its workspace.
/// Why:
/// The kind of tree decides whether its ledger is checked against the key its own name carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyedAt = (base: string, path: string, toolchain: string): Workspace => workspaceOf({ path, kind: { toolchain } }, fixtureScopes(base));
/// ```
fn keyed_at(
    base: &Path,
    path: &Path,
    toolchain: &str,
) -> Workspace {
    return workspace_of(
        &Tree {
            path: path.to_path_buf(),
            kind: TreeKind::Keyed(String::from(toolchain)),
        },
        &fixture_scopes(base),
        &deadline(),
    );
}

#[test]
fn a_ledger_written_for_another_workspace_is_no_record_of_a_keyed_folder() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let live: PathBuf = root.path().join("a-live-workspace");
    fs::create_dir_all(&live).expect("the live workspace");
    let gone: PathBuf = root.path().join("gone-never-created");
    // A folder keyed for the live workspace holding a ledger copied from a gone one: the name and the record disagree.
    let folder: PathBuf = keyed_folder(&base, "nightly-2026-11-16", &live);
    ledger(&folder, &gone);
    assert_eq!(
        keyed_at(&base, &folder, "nightly-2026-11-16"),
        Workspace::Unidentified
    );
    // The control: a folder keyed for the gone workspace holding its own record is believed, and the tree is removable.
    let named: PathBuf = keyed_folder(&base, "nightly-2026-11-16", &gone);
    ledger(&named, &gone);
    assert_eq!(
        keyed_at(&base, &named, "nightly-2026-11-16"),
        Workspace::Known(gone.clone())
    );
    // The live folder stays at ten days, where the workspace-gone period would have removed it.
    age_everything(&base, NOW - 10 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &folder), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    assert!(
        matches!(verdict_for(&outcomes, &named), TreeVerdict::Removed { .. }),
        "{outcomes:?}"
    );
}

#[test]
fn a_registry_source_under_a_cargo_home_that_is_not_the_default_is_no_lead() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let elsewhere: PathBuf = root.path().join("cargo-home-elsewhere");
    let tree: PathBuf = make_tree(&base, "ab/00000000000051", None);
    // Cargo's own garbage collection removes old registry sources, so one that is gone is no evidence about a workspace.
    let collected_away: PathBuf = elsewhere
        .join("registry")
        .join("src")
        .join("index.crates.io-1949cf8c6b5b557f")
        .join("alpha-0.1.0")
        .join("src")
        .join("lib.rs");
    let head: String = format!("{}/alpha.d", tree.display());
    written(
        &dependency_file(&tree, "alpha"),
        &rule(&head, &[&collected_away.display().to_string()]),
    );
    // The fixture's registry is the default one, so a source under another cargo home was read as a workspace source.
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: collected_away.clone(),
            file: dependency_file(&tree, "alpha"),
            lists_relative_prerequisites: false,
        }
    );
    // What: `SourceScopes::new(&base, &elsewhere)` is the scopes of a run whose CARGO_HOME is that other folder.
    // Why: The run was given that cargo home, and the registry under it is the registry whose sources Cargo deletes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scopes = sourceScopes(base, elsewhere);
    // ```
    let scopes: SourceScopes = SourceScopes::new(&base, &elsewhere);
    assert_eq!(
        workspace_of(&tree_at(&tree), &scopes, &deadline()),
        Workspace::Unidentified,
        "a registry source under this run's cargo home is no lead"
    );
}

#[test]
fn a_rule_head_that_names_another_tree_is_no_lead_and_lists_nothing() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000021", None);
    let copied_from: PathBuf = root.path().join("3c").join("09badb7405d530");
    let registry: PathBuf = registry_source(root.path(), "anstream-1.0.0");
    written(
        &dependency_file(&tree, "anstream"),
        &copied_trees_dependency_file(&copied_from, &tree, &registry),
    );
    // Every prerequisite of the file is a registry source, so the file names no source a tree can be identified by.
    // A lead here can only come from a head, and in a copied tree a head names the tree it was copied from.
    assert_eq!(workspace_at(&base, &tree), Workspace::Unidentified);
}

#[test]
fn a_prerequisite_under_the_build_base_is_no_lead_whether_or_not_it_exists() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let registry: PathBuf = registry_source(root.path(), "serde_core-1.0.0");
    // The origin tree lies under the same base, as a copy's origin always does.
    let origin: PathBuf = make_tree(&base, "ab/00000000000031", None);
    let with_the_file: PathBuf = make_tree(&base, "ab/00000000000032", None);
    let without_the_file: PathBuf = make_tree(&base, "ab/00000000000033", None);
    let private: PathBuf = origin
        .join("debug")
        .join("build")
        .join("serde_core")
        .join("71ee63e2cba13ab5")
        .join("out")
        .join("private.rs");
    fs::create_dir_all(private.parent().expect("the origin's output directory"))
        .expect("out directory");
    fs::write(&private, b"").expect("the file the build wrote");
    written(
        &dependency_file(&with_the_file, "serde_core"),
        &copied_trees_out_dir_file(&origin, &with_the_file, &registry),
    );
    written(
        &dependency_file(&without_the_file, "serde_core"),
        &copied_trees_out_dir_file(&origin, &without_the_file, &registry),
    );
    // What: `fs::remove_file` takes the origin's `OUT_DIR` file away before the copy is judged.
    // Why: A deletion inside the build folder takes exactly that file without removing the origin tree, and the copy must not read
    // its absence as its own abandonment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(private);
    // ```
    fs::remove_file(&private).expect("remove the origin's file");
    // A prerequisite under the base names a build output and never a workspace source, so neither copy is identified by it.
    assert_eq!(workspace_at(&base, &with_the_file), Workspace::Unidentified);
    assert_eq!(
        workspace_at(&base, &without_the_file),
        Workspace::Unidentified
    );
}

#[test]
fn a_copy_whose_only_prerequisite_was_its_origin_is_kept_at_ten_days_and_goes_by_the_unidentified_period()
 {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let registry: PathBuf = registry_source(root.path(), "serde_core-1.0.0");
    // The origin is a tree whose workspace is gone, so a pass removes it seven days after its last write.
    let origin: PathBuf = make_tree(
        &base,
        "ab/00000000000034",
        Some(&root.path().join("gone-origin")),
    );
    let copy: PathBuf = make_tree(&base, "ab/00000000000035", None);
    written(
        &dependency_file(&copy, "serde_core"),
        &copied_trees_out_dir_file(&origin, &copy, &registry),
    );
    age_everything(&base, NOW - 10 * DAY);
    let (outcomes, log) = collected(&base);
    // Ten days is longer than the seven a tree with a gone workspace waits and shorter than the twenty-one a tree nothing
    // identifies waits, so these three assertions tell which bar judged it.
    assert!(
        matches!(verdict_for(&outcomes, &copy), TreeVerdict::Keep(_)),
        "{outcomes:?} {log:?}"
    );
    assert!(
        matches!(verdict_for(&outcomes, &origin), TreeVerdict::Removed { .. }),
        "{outcomes:?}"
    );
    age_everything(&base, NOW - 30 * DAY);
    let (older, _) = collected(&base);
    assert!(
        matches!(verdict_for(&older, &copy), TreeVerdict::Removed { .. }),
        "{older:?}"
    );
}

#[test]
fn a_prerequisite_with_a_tab_or_a_no_break_space_names_the_file_that_holds_it() {
    // What: `_own_state` is a state directory of this test's own, and a record a pass reads is in it.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own,
    // so a verdict that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    for (name, key) in [
        ("My\tDir", "00000000000041"),
        ("My\u{a0}Dir", "00000000000042"),
    ] {
        let tree: PathBuf = make_tree(&base, &format!("ab/{key}"), None);
        let source: PathBuf = root.path().join(name).join("src").join("lib.rs");
        fs::create_dir_all(source.parent().expect("source directory")).expect("source directory");
        fs::write(&source, b"").expect("source");
        let head: String = format!("{}/alpha.d", tree.display());
        // What: `source.display()` is the path as it is, with its tab or its no-break space written plainly.
        // Why: Neither producer escapes either character, so that is how the file holds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(file, rule(head, [String(source)]));
        // ```
        written(
            &dependency_file(&tree, "alpha"),
            &rule(&head, &[&source.display().to_string()]),
        );
        age_everything(&tree, NOW - 60 * DAY);
        assert_eq!(
            workspace_at(&base, &tree),
            Workspace::Lead {
                source: source.clone(),
                file: dependency_file(&tree, "alpha"),
                lists_relative_prerequisites: false,
            },
            "{name:?}"
        );
        let (outcomes, _) = collected(&base);
        assert!(
            matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
            "{outcomes:?}"
        );
    }
}

#[test]
fn a_prerequisite_whose_last_character_is_a_backslash_names_the_file_that_holds_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000043", None);
    let named: PathBuf = root.path().join("sources").join("trail");
    fs::create_dir_all(&named).expect("the directory");
    let source: PathBuf = named.join("name\\");
    fs::write(&source, b"").expect("the source");
    let plain: PathBuf = root
        .path()
        .join("sources")
        .join("plain")
        .join("src")
        .join("lib.rs");
    fs::create_dir_all(plain.parent().expect("source directory")).expect("source directory");
    fs::write(&plain, b"").expect("the source");
    let head: String = format!("{}/alpha.d", tree.display());
    // What: `format!("{}\\ {}", ...)` is a path whose own last character is a backslash, followed by another prerequisite.
    // Why: The producers write the backslash of an escaped space, so this is the same bytes as `name\ <space>` and the join
    // turns the existing file into a name no file system holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(file, rule(head, [`${source}`, `${plain}`]));
    // ```
    written(
        &dependency_file(&tree, "alpha"),
        &format!("{head}: {} {}\n\n", source.display(), plain.display()),
    );
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
}

#[test]
fn a_lead_that_exists_keeps_the_tree_whichever_file_the_file_system_lists_first() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let existing: PathBuf = root.path().join("live").join("src").join("lib.rs");
    fs::create_dir_all(existing.parent().expect("source directory")).expect("source directory");
    fs::write(&existing, b"").expect("source");
    let gone: PathBuf = root.path().join("deleted").join("src").join("lib.rs");
    // One tree holds the gone source in `alpha` and the existing one in `beta`, the other the other way round:
    // the same two files, which the file system lists in its own order.
    for (key, gone_first) in [("00000000000044", true), ("00000000000045", false)] {
        let tree: PathBuf = make_tree(&base, &format!("ab/{key}"), None);
        for (package, gone_here) in [("alpha", gone_first), ("beta", !gone_first)] {
            let source: &Path = if gone_here { &gone } else { &existing };
            written(
                &dependency_file(&tree, package),
                &rule(
                    &format!("{}/{}", tree.display(), package),
                    &[&source.display().to_string()],
                ),
            );
        }
        age_everything(&tree, NOW - 60 * DAY);
        assert!(
            matches!(workspace_at(&base, &tree), Workspace::Lead { source, .. } if source == existing),
            "{key}: {:?}",
            workspace_at(&base, &tree)
        );
        let (outcomes, _) = collected(&base);
        assert!(
            matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
            "{key}: {outcomes:?}"
        );
    }
}

#[test]
fn a_tree_whose_every_lead_is_gone_is_removed_so_the_controls_above_can_see_a_removal() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000046", None);
    let gone: PathBuf = root.path().join("deleted").join("src").join("lib.rs");
    for package in ["alpha", "beta"] {
        written(
            &dependency_file(&tree, package),
            &rule(
                &format!("{}/{}", tree.display(), package),
                &[&gone.display().to_string()],
            ),
        );
    }
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Removed { .. }),
        "{outcomes:?}"
    );
}

#[test]
fn a_prerequisite_of_a_later_rule_is_the_lead() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000022", None);
    let registry: PathBuf = registry_source(root.path(), "alpha-0.1.0");
    let gone: PathBuf = root.path().join("workspace").join("src").join("lib.rs");
    let head: String = format!("{}/alpha.d", tree.display());
    let own_registry: String = registry.display().to_string();
    let gone_text: String = gone.display().to_string();
    let mut text: String = String::new();
    text.push_str(&rule(&head, &[&own_registry]));
    text.push_str(&rule(
        &format!("{}/alpha.rmeta", root.path().join("elsewhere").display()),
        &[&gone_text, &own_registry],
    ));
    written(&dependency_file(&tree, "alpha"), &text);
    // What: `Workspace::Lead { .. }` compares the whole value, so the path that comes back is the one this control wrote,
    // beside the file whose rule listed it.
    // Why: A lead is the workspace source a rule lists, not the output the rule names, and a reader can check the claim
    // only when the line names the file it was read from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(workspaceOf(tree), { lead: { source: gone, file: dependencyFile(tree, 'alpha') } });
    // ```
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: gone,
            file: dependency_file(&tree, "alpha"),
            lists_relative_prerequisites: false,
        }
    );
}

#[test]
fn a_prerequisite_with_an_escaped_space_names_one_path_that_holds_the_space() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000023", None);
    let source: PathBuf = root
        .path()
        .join("a spaced crate")
        .join("src")
        .join("lib.rs");
    fs::create_dir_all(source.parent().expect("source directory")).expect("source directory");
    fs::write(&source, b"").expect("source");
    // What: `source.display()` is the path with a space in it; `escaped` is that space written the way both producers write
    // it, a backslash and a space (`passes.rs:573-577`, `output_depinfo.rs:16-20`).
    // Why: A reader that keeps the backslash answers a path no file system holds, so an existing source would look gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const escaped = String(source).replaceAll(' ', '\\ ');
    // ```
    let escaped: String = source.display().to_string().replace(' ', "\\ ");
    let head: String = format!("{}/alpha.d", tree.display());
    let file: PathBuf = dependency_file(&tree, "alpha");
    written(&file, &rule(&head, &[&escaped]));
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source,
            file,
            lists_relative_prerequisites: false,
        }
    );
}

#[test]
fn a_fragment_of_an_escaped_space_prerequisite_names_no_lead() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: three trees from before the ledger, each ten days idle, whose one rule lists a path with a space in it written the way
    // both producers write it (a backslash and a space).
    // Why: the space is read several ways, and one of those readings is the token after the backslash, which is a relative name
    // that no rule lists as a prerequisite. Asked of the pass's own working directory it can name a file that is there, or be read
    // as gone against that directory, and either decides a removal on a name no build listed
    // (High 1 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trees = [fromRegistry, fromOwnTree, withoutSpace];
    // ```
    // The registry source is excluded from what a lead may name, so only its escaped reading's fragment can be a lead here.
    let registry: PathBuf = registry_source(root.path(), "foo bar");
    let escaped_registry: String = registry.display().to_string().replace(' ', "\\ ");
    let from_registry: PathBuf = make_tree(&base, "ab/00000000000101", None);
    written(
        &dependency_file(&from_registry, "alpha"),
        &rule(
            &format!("{}/alpha.d", from_registry.display()),
            &[&escaped_registry],
        ),
    );
    let from_own_tree: PathBuf = make_tree(&base, "ab/00000000000102", None);
    let own_out: PathBuf = from_own_tree
        .join("debug")
        .join("build")
        .join("alpha")
        .join("00000000000000aa")
        .join("out")
        .join("my file.rs");
    fs::create_dir_all(own_out.parent().expect("out directory")).expect("out directory");
    fs::write(&own_out, b"").expect("a file of the tree");
    let escaped_out: String = own_out.display().to_string().replace(' ', "\\ ");
    written(
        &dependency_file(&from_own_tree, "alpha"),
        &rule(
            &format!("{}/alpha.d", from_own_tree.display()),
            &[&escaped_out],
        ),
    );
    // The control: the same shape without the space, which was never a lead and still is not one.
    let plain_registry: PathBuf = registry_source(root.path(), "no-space");
    let without_space: PathBuf = make_tree(&base, "ab/00000000000103", None);
    written(
        &dependency_file(&without_space, "alpha"),
        &rule(
            &format!("{}/alpha.d", without_space.display()),
            &[&plain_registry.display().to_string()],
        ),
    );
    // What: five days, which is past this fixture's seven-day bar for a tree with a lead and within its twenty-one-day bar for a
    // tree nothing identifies.
    // Why: the two bars are what the finding moves a tree between, so an age between them is the state that shows it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const tree of trees) ageEverything(tree, NOW - 5 * DAY);
    // ```
    for tree in [&from_registry, &from_own_tree, &without_space] {
        age_everything(tree, NOW - 5 * DAY);
    }
    let (outcomes, log) = collected(&base);
    for tree in [&from_registry, &from_own_tree, &without_space] {
        assert_eq!(
            workspace_at(&base, tree),
            Workspace::Unidentified,
            "{} {log:?}",
            tree.display()
        );
        match verdict_for(&outcomes, tree) {
            TreeVerdict::Keep(kept) => assert_eq!(
                kept.cause,
                KeepCause::UnidentifiedWithinItsPeriod,
                "{}",
                tree.display()
            ),
            other => panic!("{} got {other:?}", tree.display()),
        }
    }
}

#[test]
fn a_prerequisite_longer_than_any_real_path_is_read_whole_and_named() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // One rule whose only prerequisite is longer than the 4096 bytes the reader used to stop at, so a reader that stops there
    // keeps a prefix of a path and answers a name no file system holds.
    let long: PathBuf = make_tree(&base, "ab/00000000000024", None);
    let named: PathBuf = root.path().join("gone").join("z".repeat(6_000));
    let file: PathBuf = dependency_file(&long, "alpha");
    written(
        &file,
        &rule(
            &format!("{}/alpha.d", long.display()),
            &[&named.display().to_string()],
        ),
    );
    // What: the whole prerequisite comes back, and it is the one the file names, not a prefix of it.
    // Why: a lead read from part of a path decides nothing about the tree, and a reader that stops at a byte count is the shape
    // that removed the two trees the alpha.21 read replayed (Medium 1 of that read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(workspaceAt(base, long), { lead: { source: named, file } });
    // ```
    assert_eq!(
        workspace_at(&base, &long),
        Workspace::Lead {
            source: named,
            file,
            lists_relative_prerequisites: false,
        }
    );
}

#[test]
fn a_dependency_file_longer_than_the_read_keeps_the_tree_and_the_line_says_which_file_and_why() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000025", None);
    let file: PathBuf = dependency_file(&tree, "alpha");
    // A file one byte past the read's bound: the rules after that byte are never read, so the tree is kept as one whose
    // dependency information could not be read whole.
    let gone: PathBuf = root.path().join("gone").join("lib.rs");
    let head: String = format!("{}/alpha.d", tree.display());
    let mut text: String = rule(&head, &[&gone.display().to_string()]);
    text.push_str(&"x".repeat(DEPENDENCY_FILE_BYTES));
    written(&file, &text);
    match workspace_at(&base, &tree) {
        Workspace::Unread {
            file: shown,
            why,
        } => {
            assert_eq!(shown, file);
            assert!(why.contains("longer than"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, log) = collected(&base);
    let why: String = match verdict_for(&outcomes, &tree) {
        TreeVerdict::Keep(kept) => {
            assert_eq!(kept.cause, KeepCause::UnreadInformation);
            kept.why.clone()
        }
        other => panic!("{other:?}"),
    };
    // The line names the file and says why it was not read, so a person can look at the file rather than at the tree.
    assert!(why.contains(&format!("{file:?}")), "{why}");
    assert!(why.contains("longer than"), "{why}");
    assert!(
        log.iter().all(|line| {
            return !line.starts_with("would remove tree ");
        }),
        "{log:?}"
    );
}

#[test]
fn a_dependency_file_that_is_not_a_regular_file_keeps_the_tree() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0000000000002a", None);
    let file: PathBuf = dependency_file(&tree, "alpha");
    let gone: PathBuf = root.path().join("gone").join("lib.rs");
    written(
        &file,
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&gone.display().to_string()],
        ),
    );
    // A directory where the file was: the reader opens without waiting and takes a regular file only, so this is a file it cannot
    // read, and the tree is kept rather than judged on the rules of the other files.
    fs::remove_file(&file).expect("take the file away");
    fs::create_dir(&file).expect("a directory where the file was");
    match workspace_at(&base, &tree) {
        Workspace::Unread {
            file: shown,
            why,
        } => {
            assert_eq!(shown, file);
            assert!(why.contains("regular file"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
}

#[test]
fn an_existing_lead_in_the_301st_file_of_a_deps_folder_keeps_the_tree() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0000000000002b", None);
    let profile: PathBuf = tree.join("debug");
    let existing: PathBuf = make_source(&root.path().join("live").join("src").join("lib.rs"));
    let gone: PathBuf = root.path().join("deleted").join("src").join("lib.rs");
    // Seven hundred files in one `deps` folder, the largest count the alpha.21 read staged: every file names a source that is gone
    // except the three hundred and first in sorted order, which names the one that is there.
    for index in 0..700 {
        let name: String = format!("a{index:03}");
        let listed: &Path = if index == 300 { &existing } else { &gone };
        written(
            &deps_file(&profile, &name),
            &rule(
                &deps_head(&profile, &name),
                &[&listed.display().to_string()],
            ),
        );
    }
    // What: `lead_files` sorts, so the file that names the existing source is three hundred and one files into the reader; a
    // reader that stops at 300 of them answers a gone source.
    // Why: the released reader took the first 300 entries of a listing the file system ordered, so which files it read was the
    // file system's answer; the control is on the sorted order, which is the order a person can check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(workspaceAt(base, tree), { lead: { source: existing, file: depsFile('a300') } });
    // ```
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: existing,
            file: deps_file(&profile, "a300"),
            lists_relative_prerequisites: false,
        }
    );
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
}

#[test]
fn an_existing_lead_in_the_last_of_seven_hundred_files_keeps_the_tree() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0000000000002c", None);
    let profile: PathBuf = tree.join("debug");
    let existing: PathBuf = make_source(&root.path().join("live").join("src").join("lib.rs"));
    let gone: PathBuf = root.path().join("deleted").join("src").join("lib.rs");
    for index in 0..700 {
        let name: String = format!("a{index:03}");
        let listed: &Path = if index == 699 { &existing } else { &gone };
        written(
            &deps_file(&profile, &name),
            &rule(
                &deps_head(&profile, &name),
                &[&listed.display().to_string()],
            ),
        );
    }
    // The one existing lead is the last file of the tree: a reader that stops at any count short of all of them answers a gone
    // source and removes a live tree.
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: existing,
            file: deps_file(&profile, "a699"),
            lists_relative_prerequisites: false,
        }
    );
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
}

#[test]
fn four_identical_trees_with_seven_hundred_files_get_one_verdict() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let existing: PathBuf = make_source(&root.path().join("live").join("src").join("lib.rs"));
    let gone: PathBuf = root.path().join("deleted").join("src").join("lib.rs");
    let mut copies: Vec<PathBuf> = Vec::new();
    for copy in 0..4_u32 {
        let tree: PathBuf = make_tree(&base, &format!("cd/{copy:014}"), None);
        let profile: PathBuf = tree.join("debug");
        for index in 0..700 {
            let name: String = format!("a{index:03}");
            // What: the one lead that exists is the file that sorts last, and every file before it names a source that is gone.
            // Why: with the live lead at the first file a reader that stopped at any count kept the tree anyway, so the control
            // could not fail for a reader that stops short; at the last file it fails for one (item 6 of the alpha.22 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const listed = index === 699 ? existing : gone;
            // ```
            let listed: &Path = if index == 699 { &existing } else { &gone };
            written(
                &deps_file(&profile, &name),
                &rule(
                    &deps_head(&profile, &name),
                    &[&listed.display().to_string()],
                ),
            );
        }
        copies.push(tree);
    }
    age_everything(&base, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    // What: each copy's verdict is read as the kind of decision it is, because the sentence of a kept tree names that tree's own
    // paths and two copies never share one.
    // Why: four trees with the same bytes are four trees one kind of verdict; the listing order of each directory cannot be what
    // decides, and the released reader answered two kept and two removed on exactly this shape (Medium 1 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kinds = copies.map((copy) => kindOf(verdictFor(outcomes, copy)));
    // assert.ok(kinds.every((kind) => kind === kinds[0])); assert.equal(kinds[0], 'kept: prerequisite present');
    // ```
    let mut kinds: Vec<String> = Vec::new();
    for copy in &copies {
        kinds.push(match verdict_for(&outcomes, copy) {
            TreeVerdict::Keep(kept) => format!("kept: {kept:?}", kept = kept.cause),
            TreeVerdict::Removed {
                ..
            } => String::from("removed"),
            TreeVerdict::Skip(why) => format!("skipped: {why}"),
            TreeVerdict::PartlyRemoved {
                ..
            } => String::from("partly removed"),
        });
    }
    assert!(
        kinds.iter().all(|kind| {
            return kind == &kinds[0];
        }),
        "{kinds:?}"
    );
    assert_eq!(kinds[0], "kept: PrerequisitePresent", "{kinds:?}");
}

#[test]
fn a_second_profile_directory_whose_files_alone_name_an_existing_source_keeps_the_tree() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0000000000002d", None);
    let release: PathBuf = make_profile(&tree, "release");
    let existing: PathBuf = make_source(&root.path().join("live").join("src").join("lib.rs"));
    let gone: PathBuf = root.path().join("deleted").join("src").join("lib.rs");
    let live: String = existing.display().to_string();
    // The first profile directory names only a gone source and the second the live one, so a reader that stopped after the first
    // profile directory removed a tree that names the workspace it was built for.
    written(
        &dependency_file(&tree, "alpha"),
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&gone.display().to_string()],
        ),
    );
    written(
        &unit_dependency_file(&release, "beta"),
        &rule(&format!("{}/beta.d", release.display()), &[&live]),
    );
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: existing,
            file: unit_dependency_file(&release, "beta"),
            lists_relative_prerequisites: false,
        }
    );
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    // The control: with the second profile directory gone the same tree is removed,
    // so the keep above is that directory's file and not the first one's gone lead.
    fs::remove_dir_all(&release).expect("the second profile directory");
    let (without, _) = collected(&base);
    assert!(
        matches!(verdict_for(&without, &tree), TreeVerdict::Removed { .. }),
        "the second profile directory is what keeps the tree: {without:?}"
    );
}

#[test]
fn a_prerequisite_under_the_base_is_no_lead_however_either_of_them_is_spelled() {
    let root = scratch();
    // What: the configuration names a link to the base, and the copies' dependency files name the base's own spelling, which is what a
    // build records when its working directory was reached the other way.
    // Why: the exclusion was lexical, so a prerequisite under the base spelled the other way was read as a workspace source, and the
    // copy that named it was removed once the origin went (Low 1 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = join(root, 'real-base'); const link = join(root, 'base-link'); symlinkSync(real, link);
    // ```
    let real_base: PathBuf = root.path().join("real-base");
    let link_base: PathBuf = root.path().join("base-link");
    fs::create_dir_all(&real_base).expect("the real base");
    symlink(&real_base, &link_base).expect("a link to the base");
    let origin: PathBuf = make_tree(&real_base, "ab/00000000000061", None);
    let copy: PathBuf = make_tree(&real_base, "ab/00000000000062", None);
    let private: PathBuf = origin
        .join("debug")
        .join("build")
        .join("serde_core")
        .join("71ee63e2cba13ab5")
        .join("out")
        .join("private.rs");
    fs::create_dir_all(private.parent().expect("the origin's output directory"))
        .expect("out directory");
    fs::write(&private, b"").expect("the file the build wrote");
    let registry: PathBuf = registry_source(root.path(), "serde_core-1.0.0");
    written(
        &dependency_file(&copy, "serde_core"),
        &copied_trees_out_dir_file(&origin, &copy, &registry),
    );
    let scopes: SourceScopes = SourceScopes::new(&link_base, &root.path().join(".cargo"));
    assert_eq!(
        workspace_of(&tree_at(&copy), &scopes, &deadline()),
        Workspace::Unidentified,
        "a build output under the base is no workspace source whatever spelling names it"
    );
    // The control: the same prerequisite with the base given as the files spell it is excluded too, so the exclusion is what the
    // assertion above rests on and not the file's absence.
    let spelled: SourceScopes = SourceScopes::new(&real_base, &root.path().join(".cargo"));
    assert_eq!(
        workspace_of(&tree_at(&copy), &spelled, &deadline()),
        Workspace::Unidentified
    );
}

#[test]
fn a_prerequisite_a_c_compiler_escaped_names_the_file_that_holds_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: a directory whose name holds each character GCC's `munge` and clang's `PrintFilename` escape, written the way they escape it.
    // Why: `$` is written `$$`, `#` as `\#` and a tab as a backslash and a tab (`libcpp/mkdeps.cc:132-189` of GCC 15;
    // `clang/lib/Frontend/DependencyFile.cpp:332-343` of clang 20), and a reader that understood only rustc's escaping answered a name
    // no file system holds, so a live tree read as abandoned (Low 10 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, written] of [['dollar', 'a$$b'], ['hash', 'a\\#b'], ['tab', 'a\\\tb']]) { const source = join(root, name, 'lib.rs'); mkdirSync(dirname(source), { recursive: true }); writeFileSync(source, ''); }
    // ```
    let names: [(&str, &str); 3] = [("dollar", "a$$b"), ("hash", "a\\#b"), ("tab", "a\\\tb")];
    for (key, (directory, written_name)) in names.iter().enumerate() {
        let tree: PathBuf = make_tree(&base, &format!("ab/0000000000007{key}"), None);
        let plain: String = match *directory {
            "dollar" => String::from("a$b"),
            "hash" => String::from("a#b"),
            _ => String::from("a\tb"),
        };
        let source: PathBuf = root.path().join(&plain).join("src").join("lib.rs");
        fs::create_dir_all(source.parent().expect("source directory")).expect("source directory");
        fs::write(&source, b"").expect("source");
        let listed: String = root
            .path()
            .join(*written_name)
            .join("src")
            .join("lib.rs")
            .display()
            .to_string();
        written(
            &dependency_file(&tree, "alpha"),
            &rule(&format!("{}/alpha.d", tree.display()), &[&listed]),
        );
        assert_eq!(
            workspace_at(&base, &tree),
            Workspace::Lead {
                source: source.clone(),
                file: dependency_file(&tree, "alpha"),
                lists_relative_prerequisites: false,
            },
            "{directory}"
        );
    }
}

#[test]
fn a_rule_a_c_compiler_broke_across_lines_names_the_prerequisite_after_the_break() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000075", None);
    let source: PathBuf = make_source(&root.path().join("live").join("src").join("lib.rs"));
    let head: String = format!("{}/alpha.d", tree.display());
    let gone: PathBuf = root.path().join("gone").join("lib.rs");
    // GCC breaks a long rule after a space and a backslash (`" \\\n"`, `libcpp/mkdeps.cc:395-399`), so the existing lead is on the
    // line after the break and a reader that stopped at each line ending never saw it.
    written(
        &dependency_file(&tree, "alpha"),
        &format!("{head}: {} \\\n {}\n\n", gone.display(), source.display()),
    );
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source,
            file: dependency_file(&tree, "alpha"),
            lists_relative_prerequisites: false,
        }
    );
}

#[test]
fn a_ledger_names_a_workspace_whose_name_ends_in_a_space() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: a workspace directory whose own name ends in a space, and a keyed folder of that workspace with the ledger this tool writes
    // for it.
    // Why: the ledger was read with the line trimmed, so the trailing space was cut off, the record named a directory that is not there,
    // and a real pass removed the tree of a workspace that exists (Low 12 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workspace = join(root, 'ws7 '); mkdirSync(workspace); const folder = keyedBuildDir(base, 'nightly-2026-11-16', workspace);
    // ```
    let workspace: PathBuf = root.path().join("ws7 ");
    fs::create_dir_all(&workspace).expect("the workspace whose name ends in a space");
    let (shard, key) = workspace_key(&workspace);
    let tree: PathBuf = base
        .join("toolchain")
        .join("nightly-2026-11-16")
        .join(&shard)
        .join(&key);
    fs::create_dir_all(tree.join("debug")).expect("the profile directory");
    fs::write(tree.join("debug").join(".cargo-build-lock"), b"").expect("the lock file");
    ledger(&tree, &workspace);
    assert_eq!(
        keyed_at(&base, &tree, "nightly-2026-11-16"),
        Workspace::Known(workspace.clone())
    );
    age_everything(&base, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    // The control: the same ledger with the workspace gone is a record of a gone workspace, so the tree is judged on idleness and not
    // kept because the fixture kept everything.
    let gone_workspace: PathBuf = root.path().join("ws8 ");
    let (gone_shard, gone_key) = workspace_key(&gone_workspace);
    let gone_tree: PathBuf = base
        .join("toolchain")
        .join("nightly-2026-11-16")
        .join(&gone_shard)
        .join(&gone_key);
    fs::create_dir_all(gone_tree.join("debug")).expect("the profile directory");
    fs::write(gone_tree.join("debug").join(".cargo-build-lock"), b"").expect("the lock file");
    ledger(&gone_tree, &gone_workspace);
    age_everything(&base, NOW - 60 * DAY);
    let (older, _) = collected(&base);
    assert!(
        matches!(verdict_for(&older, &gone_tree), TreeVerdict::Removed { .. }),
        "{older:?}"
    );
}

#[test]
fn a_file_whose_every_prerequisite_is_excluded_sends_the_search_to_the_next_file() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000026", None);
    let registry: PathBuf = registry_source(root.path(), "beta-0.2.0");
    let gone: PathBuf = root.path().join("deleted").join("lib.rs");
    let registry_text: String = registry.display().to_string();
    let alpha_head: String = format!("{}/alpha.d", tree.display());
    let beta_head: String = format!("{}/beta.d", tree.display());
    // `alpha` is read before `beta`, and alpha lists nothing a workspace can be identified by.
    written(
        &dependency_file(&tree, "alpha"),
        &rule(&alpha_head, &[&registry_text]),
    );
    written(
        &dependency_file(&tree, "beta"),
        &rule(&beta_head, &[&registry_text, &gone.display().to_string()]),
    );
    // The lead comes from the second file, so the reason for the tree names that file and not the first.
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: gone,
            file: dependency_file(&tree, "beta"),
            lists_relative_prerequisites: false,
        }
    );
}

#[test]
fn a_tree_whose_rules_list_no_prerequisite_is_unidentified() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000027", None);
    let registry: PathBuf = registry_source(root.path(), "gamma-0.3.0");
    // A file of empty rules only: every line names a file and lists nothing.
    let text: String = empty_rule(&registry.display().to_string());
    written(&dependency_file(&tree, "gamma"), &text);
    assert_eq!(workspace_at(&base, &tree), Workspace::Unidentified);
}

#[test]
fn the_line_about_a_gone_prerequisite_shows_both_paths_whole() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000028", None);
    // What: `root.path().join("gone: tree")` is a directory whose name holds a colon and a space.
    // Why: A reader of the line must be able to tell that both characters are inside the name, and the colon in particular
    // is the one the defect printed with a rule head.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = join(root, 'gone: tree', 'src', 'lib.rs');
    // ```
    let gone: PathBuf = root.path().join("gone: tree").join("src").join("lib.rs");
    let file: PathBuf = dependency_file(&tree, "alpha");
    let head: String = format!("{}/alpha.d", tree.display());
    let escaped: String = gone.display().to_string().replace(' ', "\\ ");
    written(&file, &rule(&head, &[&escaped]));
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, log) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Removed { .. }),
        "{outcomes:?}"
    );
    // The pass says how long reading the recorded workspaces took before it judges anything,
    // so the line about this tree is the one that begins with the dry run's verb.
    let lines: Vec<&String> = log
        .iter()
        .filter(|line| {
            return line.starts_with("would remove tree ");
        })
        .collect();
    assert_eq!(lines.len(), 1, "{log:?}");
    let line: &String = lines[0];
    // A quoted path is the whole name, so a colon or a space inside it cannot be read as the end of the path.
    assert!(line.contains(&format!("{gone:?}")), "{line}");
    // The file the prerequisite was read from, so a reader can check the claim instead of looking for it.
    assert!(line.contains(&format!("{file:?}")), "{line}");
}

#[test]
fn a_prerequisite_that_exists_is_shown_whole_in_the_reason_it_is_kept_for() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000029", None);
    let source: PathBuf = root
        .path()
        .join("a spaced: workspace")
        .join("src")
        .join("lib.rs");
    fs::create_dir_all(source.parent().expect("source directory")).expect("source directory");
    fs::write(&source, b"").expect("source");
    let file: PathBuf = dependency_file(&tree, "alpha");
    let head: String = format!("{}/alpha.d", tree.display());
    let escaped: String = source.display().to_string().replace(' ', "\\ ");
    written(&file, &rule(&head, &[&escaped]));
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, log) = collected(&base);
    let why: String = match verdict_for(&outcomes, &tree) {
        TreeVerdict::Keep(kept) => kept.why.clone(),
        other => panic!("{other:?}"),
    };
    assert!(why.contains(&format!("{source:?}")), "{why}");
    assert!(why.contains(&format!("{file:?}")), "{why}");
    // A kept tree prints no line of its own: the pass says how long reading took and moves on.
    assert!(
        log.iter().all(|line| {
            return !line.starts_with("would remove tree ");
        }),
        "{log:?}"
    );
}

/// Medium 1 of the alpha.22 read:
/// a folder the reader cannot list was read as a folder that holds no files,
/// so a tree was removed on the leads of its other folders while an existing source sat behind the refusal.
/// Each of the three listings a tree's leads are read through is one arm:
/// the `deps` folder,
/// a unit's `out` folder,
/// and the package folder above a unit.
/// The existing source is inside the closed folder,
/// and a gone source sits in another file,
/// so a reader that answers "no files here" decides on the gone one and removes the tree.
/// Each arm answers `UnreadFolder` naming the folder,
/// which is what keeps the tree.
#[test]
fn a_folder_this_pass_cannot_list_keeps_the_tree_and_the_answer_names_the_folder() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    for (index, which) in ["deps", "unit-out", "package"].iter().enumerate() {
        let base: PathBuf = root.path().join(format!("base-{index}"));
        let tree: PathBuf = make_tree(&base, "ab/00000000000002", None);
        let alive: PathBuf = root.path().join(format!("alive-{index}/src/lib.rs"));
        fs::create_dir_all(alive.parent().expect("source directory")).expect("source directory");
        fs::write(&alive, b"").expect("source");
        let gone: PathBuf = root.path().join(format!("gone-{index}/src/lib.rs"));
        let profile: PathBuf = tree.join("debug");
        // One file names a source that is gone, so the other one's answer decides the tree.
        let gone_file: PathBuf = deps_file(&profile, "alpha");
        written(
            &gone_file,
            &rule(
                &format!("{}/alpha.d", tree.display()),
                &[&gone.display().to_string()],
            ),
        );
        let closed: PathBuf = match *which {
            "deps" => {
                let file: PathBuf = deps_file(&profile, "beta");
                written(
                    &file,
                    &rule(
                        &format!("{}/beta.d", tree.display()),
                        &[&alive.display().to_string()],
                    ),
                );
                profile.join("deps")
            }
            "unit-out" => {
                let out: PathBuf = profile
                    .join("build")
                    .join("z-live")
                    .join("00000000000000cc")
                    .join("out");
                fs::create_dir_all(&out).expect("out directory");
                written(
                    &out.join("z-live.d"),
                    &rule(
                        &format!("{}/z-live.d", tree.display()),
                        &[&alive.display().to_string()],
                    ),
                );
                out
            }
            _ => {
                let package: PathBuf = profile.join("build").join("z-live");
                let out: PathBuf = package.join("00000000000000cc").join("out");
                fs::create_dir_all(&out).expect("out directory");
                written(
                    &out.join("z-live.d"),
                    &rule(
                        &format!("{}/z-live.d", tree.display()),
                        &[&alive.display().to_string()],
                    ),
                );
                package
            }
        };
        close(&closed, 0o000);
        // What: whether this account lists the mode-000 folder anyway occupies this control.
        // Why: a run as root does, and the folder is then listed instead of refused as unlistable (issue 7132).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readdirSync(closed)) skipOrFail('this account may list a folder of mode 0o000...')
        // ```
        if fs::read_dir(&closed).is_ok() {
            close(&closed, 0o700);
            skip_or_fail(
                "this account may list a folder of mode 0o000, as a test run as root does, so the folder cannot be shown unlistable",
            );
        }
        let answer: Workspace = workspace_at(&base, &tree);
        close(&closed, 0o700);
        match answer {
            Workspace::UnreadFolder {
                folder,
                ..
            } => assert_eq!(
                folder, closed,
                "{which}: the answer names the folder it could not list"
            ),
            other => {
                panic!("{which}: a folder that cannot be listed is not an empty one: {other:?}")
            }
        }
    }
}

/// Medium 1 of the alpha.22 read,
/// the part a listing that fails part of the way hides:
/// the standard library ends a directory stream at the first error,
/// so a file listed after it is never read and nothing says so.
/// The arm refuses the one entry that names the source that exists,
/// and the other file names the source that is gone,
/// so a reader that answers from the entries it did read decides on the gone one.
/// The fault is armed on the `deps` folder by the failpoint,
/// because a listing that fails part of the way cannot be produced from outside a test build.
#[test]
fn a_listing_that_fails_part_of_the_way_keeps_the_tree() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000003", None);
    let alive: PathBuf = root.path().join("alive-fails-part-way/src/lib.rs");
    fs::create_dir_all(alive.parent().expect("source directory")).expect("source directory");
    fs::write(&alive, b"").expect("source");
    let gone: PathBuf = root.path().join("gone-fails-part-way/src/lib.rs");
    let profile: PathBuf = tree.join("debug");
    let gone_file: PathBuf = deps_file(&profile, "alpha");
    written(
        &gone_file,
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&gone.display().to_string()],
        ),
    );
    let alive_file: PathBuf = deps_file(&profile, "beta");
    written(
        &alive_file,
        &rule(
            &format!("{}/beta.d", tree.display()),
            &[&alive.display().to_string()],
        ),
    );
    let deps: PathBuf = profile.join("deps");
    crate::failpoints::idle_tree_reads::arm_listing_that_fails_at(
        &deps,
        std::ffi::OsStr::new("beta.d"),
    );
    let answer: Workspace = workspace_at(&base, &tree);
    match answer {
        Workspace::UnreadFolder {
            folder,
            why,
        } => {
            assert_eq!(
                folder, deps,
                "the answer names the folder whose listing failed"
            );
            assert!(
                why.contains("beta.d"),
                "the answer names the entry the listing refused: {why}"
            );
        }
        other => {
            panic!("a listing that failed part of the way leaves files nobody read: {other:?}")
        }
    }
}

/// Medium 1 of the alpha.22 read:
/// a profile directory below the depth the walk enters was never seen,
/// so its files were never read and the tree was judged on the leads of the profile directories above it.
/// The existing source is in a profile directory four levels down,
/// and the control puts the same file three levels down,
/// where the walk enters and finds it.
#[test]
fn a_profile_directory_below_the_depth_the_walk_enters_keeps_the_tree() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000004", None);
    let alive: PathBuf = root.path().join("alive-depth/src/lib.rs");
    fs::create_dir_all(alive.parent().expect("source directory")).expect("source directory");
    fs::write(&alive, b"").expect("source");
    let gone: PathBuf = root.path().join("gone-depth/src/lib.rs");
    let deep_profile: PathBuf = tree.join("x").join("y").join("z").join("release");
    let deep_file: PathBuf = unit_dependency_file(&deep_profile, "deep");
    written(
        &deep_file,
        &rule(
            &format!("{}/deep.d", tree.display()),
            &[&alive.display().to_string()],
        ),
    );
    let shallow_profile: PathBuf = tree.join("debug");
    let shallow_file: PathBuf = deps_file(&shallow_profile, "alpha");
    written(
        &shallow_file,
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&gone.display().to_string()],
        ),
    );
    match workspace_at(&base, &tree) {
        Workspace::UnreadFolder {
            folder,
            ..
        } => assert_eq!(
            folder, deep_profile,
            "the answer names the profile directory the walk does not enter"
        ),
        other => panic!("a profile directory four levels down was never read: {other:?}"),
    }
    // The control: the same file three levels down is inside a profile directory the walk enters, so its source is found and
    // the answer is the lead it names.
    let entered: PathBuf = tree.join("p").join("q").join("release");
    let entered_file: PathBuf = unit_dependency_file(&entered, "entered");
    written(
        &entered_file,
        &rule(
            &format!("{}/entered.d", tree.display()),
            &[&alive.display().to_string()],
        ),
    );
    match workspace_at(&base, &tree) {
        // The deeper directory is still there, so the walk still stops at it; the assertion is that the shallower one is read
        // once the deeper one is gone.
        Workspace::UnreadFolder {
            ..
        } => {}
        other => panic!("{other:?}"),
    }
    fs::remove_dir_all(tree.join("x")).expect("the deep profile directory");
    match workspace_at(&base, &tree) {
        Workspace::Lead {
            source,
            ..
        } => assert_eq!(
            source, alive,
            "a profile directory three levels down is read"
        ),
        other => panic!("{other:?}"),
    }
}

/// What:
/// `fn close(path: &Path, mode: u32)` makes a directory closed to its owner,
/// after everything in it is written.
/// Why:
/// A folder this user may not list is what a listing that cannot read a folder's files looks like,
/// and it has to be the last step because the files go in first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const close = (path: string, mode: number): void => chmodSync(path, mode);
/// ```
fn close(
    path: &Path,
    mode: u32,
) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("mode");
}

/// Low 1 of the alpha.22 read:
/// the marker list has five names and the comment beside it said four,
/// so `examples` was the one no control held.
/// A directory holding only `examples` is a profile directory,
/// and the control is a directory holding none of the five,
/// which is not.
#[test]
fn a_directory_holding_only_examples_is_a_profile_directory() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000005", None);
    let marked: PathBuf = tree.join("package").join("foo-0.1.0");
    fs::create_dir_all(marked.join("examples")).expect("the marker");
    let plain: PathBuf = tree.join("notes");
    fs::create_dir_all(plain.join("something")).expect("a directory that is no profile");
    let profiles: Vec<PathBuf> = profile_dirs_of(&tree, &deadline())
        .expect("the fixture's profile directories are all found");
    assert!(
        profiles.contains(&marked),
        "`examples` is one of the directories Cargo writes inside a profile directory: {profiles:?}"
    );
    assert!(!profiles.contains(&plain), "{profiles:?}");
}

/// Low 4 of the alpha.22 read:
/// a dependency-information file was read once with nothing asking whether it was read whole,
/// so a file a build script is writing could end in the middle of a path,
/// and a cut path names nothing and reads as a gone lead.
/// The file's length and time are read before it and after it,
/// and a file that moved between the two answers as one the pass did not read.
/// The change is planted by a failpoint between the read and the stamp after it,
/// which is the only place a reader can see it,
/// and the control reads the same file with nothing changing it.
#[test]
fn a_dependency_file_that_changes_while_it_is_read_keeps_the_tree() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000006", None);
    let gone: PathBuf = root.path().join("gone/src/lib.rs");
    let file: PathBuf = dependency_file(&tree, "alpha");
    written(
        &file,
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&gone.display().to_string()],
        ),
    );
    crate::failpoints::idle_tree_reads::arm_a_file_that_changes_while_it_is_read(&file);
    match workspace_at(&base, &tree) {
        Workspace::Unread {
            file: named,
            why,
        } => {
            assert_eq!(named, file, "the answer names the file that moved");
            assert!(
                why.contains("changed while it was read"),
                "the answer says the file moved while it was read: {why}"
            );
        }
        other => panic!("a file that moved under the read was not read whole: {other:?}"),
    }
    // The control: the same file with nothing changing it answers the lead its rule names.
    let read: Workspace = workspace_at(&base, &tree);
    assert!(
        matches!(read, Workspace::Lead { .. }),
        "an unchanged file is read whole and names its lead: {read:?}"
    );
}

/// Medium 1 of the alpha.22 read,
/// the two states it named as read-only and no control held:
/// a `.d` name that is a link to nothing,
/// and one that cannot be opened.
/// Both answer as files the pass did not read,
/// and the control is the same tree with a readable file,
/// which answers the lead it names.
#[test]
fn a_dangling_link_and_an_unreadable_file_at_a_d_name_keep_the_tree() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let alive: PathBuf = root.path().join("alive/src/lib.rs");
    fs::create_dir_all(alive.parent().expect("source directory")).expect("source directory");
    fs::write(&alive, b"").expect("source");
    for (index, which) in ["dangling", "unreadable"].iter().enumerate() {
        let base: PathBuf = root.path().join(format!("base-{index}"));
        let tree: PathBuf = make_tree(&base, "ab/00000000000007", None);
        let file: PathBuf = deps_file(&tree.join("debug"), "alpha");
        match *which {
            "dangling" => {
                symlink("/nowhere/at/all", &file).expect("a link to nothing");
            }
            _ => {
                written(
                    &file,
                    &rule(
                        &format!("{}/alpha.d", tree.display()),
                        &[&alive.display().to_string()],
                    ),
                );
                fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("mode");
                // What: whether this account reads the mode-000 file anyway occupies this control.
                // Why: a run as root does, and the file is then read instead of refused (issue 7132).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (readFileSync(file)) skipOrFail('this account may read a file of mode 0o000...')
                // ```
                if fs::read(&file).is_ok() {
                    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("mode");
                    skip_or_fail(
                        "this account may read a file of mode 0o000, as a test run as root does, so the file cannot be shown unreadable",
                    );
                }
            }
        }
        let answer: Workspace = workspace_at(&base, &tree);
        if *which == "unreadable" {
            fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("mode");
        }
        match answer {
            Workspace::Unread {
                file: named,
                ..
            } => assert_eq!(named, file, "{which}: the answer names the file"),
            other => panic!("{which}: a file the pass did not read keeps the tree: {other:?}"),
        }
    }
}

/// Medium 3 of the alpha.23 read:
/// the activity read listed the folders Cargo writes inside a profile directory with a call that dropped the error,
/// so a write in a `deps`,
/// `incremental` or `examples` folder this user cannot list was invisible,
/// and the tree was judged on the folder's own old time and removed.
/// The record says such a tree is skipped rather than timed.
/// The write is a file rewritten in place after the tree was aged,
/// so the folder's own time is old and the write is new,
/// and the control is the same tree with the folder listable,
/// which sees the write and keeps the tree inside its period.
#[test]
fn a_tree_whose_folder_of_fresh_writes_cannot_be_listed_keeps_the_tree_and_the_line_names_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let gone: PathBuf = root.path().join("gone-workspace").join("Cargo.toml");
    for (index, inside) in ["deps", "incremental", "examples"].iter().enumerate() {
        let base: PathBuf = root.path().join(format!("base-{index}"));
        let tree: PathBuf = make_tree(&base, "ab/00000000000012", Some(&gone));
        let closed: PathBuf = tree.join("debug").join(inside);
        fs::create_dir_all(&closed).expect("the folder Cargo writes inside a profile directory");
        let fresh: PathBuf = closed.join("kept.bin");
        fs::write(&fresh, b"before").expect("a file of the folder");
        age_everything(&tree, NOW - 60 * DAY);
        fs::write(&fresh, b"after the aging").expect("the write nobody could see");
        set_time(&fresh, NOW - 60);
        close(&closed, 0o000);
        // What: whether this account lists the mode-000 folder anyway occupies this control.
        // Why: a run as root does, and the folder's writes are then seen instead of hidden (issue 7132).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readdirSync(closed)) skipOrFail('this account may list a folder of mode 0o000...')
        // ```
        if fs::read_dir(&closed).is_ok() {
            close(&closed, 0o700);
            skip_or_fail(
                "this account may list a folder of mode 0o000, as a test run as root does, so the folder cannot be shown unlistable",
            );
        }
        let (outcomes, _log) = collected(&base);
        close(&closed, 0o700);
        match verdict_for(&outcomes, &tree) {
            TreeVerdict::Keep(kept) => {
                assert_eq!(kept.cause, KeepCause::UnreadInformation, "{inside}");
                assert!(
                    kept.why.contains(&format!("{closed:?}")),
                    "{inside}: the reason names the folder nobody could list: {}",
                    kept.why
                );
            }
            other => panic!("{inside}: a folder nobody could list hides its writes: {other:?}"),
        }
        // The control: the same write in a folder the pass can list is seen, and the tree is kept inside its period.
        let (seen, _) = collected(&base);
        match verdict_for(&seen, &tree) {
            TreeVerdict::Keep(kept) => assert_eq!(
                kept.cause,
                KeepCause::WithinItsPeriod,
                "{inside}: a write the pass can see keeps the tree inside its period: {}",
                kept.why
            ),
            other => panic!("{inside}: {other:?}"),
        }
    }
    // The second control: a tree of the same shape with no write behind the closed folder is removed, so this control can see a
    // removal.
    let base: PathBuf = root.path().join("base-idle");
    let idle: PathBuf = make_tree(&base, "ab/00000000000013", Some(&gone));
    age_everything(&idle, NOW - 60 * DAY);
    let (outcomes, _) = collected(&base);
    assert!(
        matches!(verdict_for(&outcomes, &idle), TreeVerdict::Removed { .. }),
        "{outcomes:?}"
    );
}

/// Medium 4 of the alpha.23 read:
/// a keyed folder whose ledger cannot be read fell through to the bars meant for a tree nothing identifies,
/// so one gone absolute prerequisite in its dependency information removed the tree of a live workspace at seven days.
/// The ledger is the only record of which workspace the folder was made for,
/// and the folder's own name proves it was made for some workspace,
/// so a ledger that is there and cannot be read leaves a tree this pass could not judge.
/// The three states are the read's:
/// a mode nothing may read,
/// an empty file,
/// and a folder at the ledger's name.
/// The controls are the same folder with a readable ledger naming a live workspace,
/// which keeps it,
/// and one naming a gone workspace,
/// which goes,
/// so the control can see both answers.
#[test]
fn a_keyed_folder_whose_ledger_cannot_be_read_is_kept_and_the_answer_names_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let live: PathBuf = root.path().join("live-workspace");
    fs::create_dir_all(&live).expect("the live workspace");
    let gone: PathBuf = root.path().join("gone-workspace");
    let gone_source: PathBuf = gone.join("src").join("lib.rs");
    for (index, how) in ["mode-000", "empty", "a-directory"].iter().enumerate() {
        let base: PathBuf = root.path().join(format!("base-{index}"));
        let tree: PathBuf = keyed_folder(&base, "nightly-2026-11-16", &live);
        let record: PathBuf = tree.join(".cargo-shadow-workspace");
        written(
            &dependency_file(&tree, "alpha"),
            &rule(
                &format!("{}/alpha.d", tree.display()),
                &[&gone_source.display().to_string()],
            ),
        );
        match *how {
            "mode-000" => ledger(&tree, &live),
            "empty" => {
                fs::write(&record, "\n").expect("a ledger that names nothing");
            }
            _ => {
                fs::create_dir(&record).expect("a folder at the ledger's name");
            }
        }
        // What: the tree is aged before a mode is set, because a file nothing may open cannot have its time set.
        // Why: the three states have to differ in nothing but the ledger, and an age written after the close would be part of the
        // state the collection reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ageEverything(tree, NOW - 5 * DAY); if (how === 'mode-000') chmodSync(record, 0o000);
        // ```
        age_everything(&tree, NOW - 5 * DAY);
        if *how == "mode-000" {
            fs::set_permissions(&record, fs::Permissions::from_mode(0o000)).expect("mode");
            // What: whether this account reads the mode-000 ledger anyway occupies this control.
            // Why: a run as root does, and the ledger is then read instead of refused (issue 7132).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (readFileSync(record)) skipOrFail('this account may read a file of mode 0o000...')
            // ```
            if fs::read(&record).is_ok() {
                fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).expect("mode");
                skip_or_fail(
                    "this account may read a file of mode 0o000, as a test run as root does, so the ledger cannot be shown unreadable",
                );
            }
        }
        let (outcomes, log) = collected(&base);
        if *how == "mode-000" {
            fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).expect("mode");
        }
        // What: the tree is kept, and the sentence that keeps it names the ledger the pass could not read.
        // Why: the workspace exists and only the record of it is unreadable, so a removal here is of a live workspace's cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(verdictFor(outcomes, tree).keep.cause === 'unread-information'); assert(verdictFor(outcomes, tree).keep.why.includes(record));
        // ```
        match verdict_for(&outcomes, &tree) {
            TreeVerdict::Keep(kept) => {
                assert_eq!(kept.cause, KeepCause::UnreadInformation, "{how} {log:?}");
                assert!(
                    kept.why.contains(&format!("{record:?}")),
                    "{how}: the answer names the ledger it could not read: {}",
                    kept.why
                );
            }
            other => panic!("{how}: a tree the pass could not judge is kept: {other:?}"),
        }
    }
    let base: PathBuf = root.path().join("base-controls");
    let kept_tree: PathBuf = keyed_folder(&base, "nightly-2026-11-16", &live);
    ledger(&kept_tree, &live);
    age_everything(&kept_tree, NOW - 5 * DAY);
    let gone_tree: PathBuf =
        keyed_folder(&base, "nightly-2026-11-17", &root.path().join("was-here"));
    ledger(&gone_tree, &root.path().join("was-here"));
    age_everything(&gone_tree, NOW - 5 * DAY);
    assert_eq!(workspace_at(&base, &kept_tree), Workspace::Known(live));
    assert_eq!(
        workspace_at(&base, &gone_tree),
        Workspace::Known(root.path().join("was-here"))
    );
    let (outcomes, _log) = collected(&base);
    match verdict_for(&outcomes, &kept_tree) {
        TreeVerdict::Keep(kept) => assert_eq!(kept.cause, KeepCause::WorkspacePresent),
        other => panic!("a live workspace's tree is kept: {other:?}"),
    }
    assert!(
        matches!(
            verdict_for(&outcomes, &gone_tree),
            TreeVerdict::Removed { .. }
        ),
        "{outcomes:?}"
    );
}

#[test]
fn the_leading_fragment_of_an_escaped_space_path_names_no_lead() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: a registry source and a toolchain library under a directory whose own name holds a space, written the way both
    // producers write one (a backslash and a space).
    // Why: the first token of such a path is the absolute path up to the space with the backslash still on it, and the exclusions
    // that make a registry source no lead sit after the space, so that fragment was a lead and a tree nothing identifies was removed
    // at the seven-day bar on a name no build listed (High 1 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(root, 'my home'); const registry = join(home, '.cargo/registry/src/index/foo-1.0/src/lib.rs');
    // ```
    let home: PathBuf = root.path().join("my home");
    let registry: PathBuf = home
        .join(".cargo")
        .join("registry")
        .join("src")
        .join("index.crates.io-1949cf8c6b5b557f")
        .join("foo-1.0")
        .join("src")
        .join("lib.rs");
    fs::create_dir_all(registry.parent().expect("registry source directory"))
        .expect("registry source directory");
    fs::write(&registry, b"").expect("registry source");
    let escaped: String = registry.display().to_string().replace(' ', "\\ ");
    let from_home: PathBuf = make_tree(&base, "ab/00000000000201", None);
    written(
        &dependency_file(&from_home, "alpha"),
        &rule(&format!("{}/alpha.d", from_home.display()), &[&escaped]),
    );
    age_everything(&from_home, NOW - 5 * DAY);
    let (outcomes, log) = collected(&base);
    assert_eq!(
        workspace_at(&base, &from_home),
        Workspace::Unidentified,
        "{} {log:?}",
        from_home.display()
    );
    match verdict_for(&outcomes, &from_home) {
        TreeVerdict::Keep(kept) => assert_eq!(
            kept.cause,
            KeepCause::UnidentifiedWithinItsPeriod,
            "{}",
            from_home.display()
        ),
        other => panic!("{} got {other:?}", from_home.display()),
    }
    // The control: a token a file really is there at is still a lead, which is the reading the fragments exist for.
    let live: PathBuf = root.path().join("live-workspace").join("odd\\");
    fs::create_dir_all(live.parent().expect("the workspace")).expect("the workspace");
    fs::write(&live, b"").expect("a file whose own last character is a backslash");
    let with_file: PathBuf = make_tree(&base, "ab/00000000000204", None);
    written(
        &dependency_file(&with_file, "alpha"),
        &rule(
            &format!("{}/alpha.d", with_file.display()),
            &[&live.display().to_string()],
        ),
    );
    age_everything(&with_file, NOW - 5 * DAY);
    assert_eq!(
        workspace_at(&base, &with_file),
        Workspace::Lead {
            source: live,
            file: dependency_file(&with_file, "alpha"),
            lists_relative_prerequisites: false,
        },
        "{log:?}"
    );
    let (second, second_log) = collected(&base);
    assert!(
        matches!(verdict_for(&second, &with_file), TreeVerdict::Keep(_)),
        "{second:?} {second_log:?}"
    );
}

#[test]
fn a_live_file_whose_name_ends_in_a_backslash_is_the_last_tokens_reading() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: the only prerequisite of a rule is a live file whose own name ends in a backslash.
    // Why: the bytes are the same as the start of an escaped space, so the rule was read as one continued line, the backslash was
    // dropped, and the tree was removed on the path before it, which is gone (Low 6 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = join(root, 'live-workspace', 'odd\\');
    // ```
    let live: PathBuf = root.path().join("live-workspace").join("odd\\");
    fs::create_dir_all(live.parent().expect("the workspace")).expect("the workspace");
    fs::write(&live, b"").expect("a file whose own last character is a backslash");
    let tree: PathBuf = make_tree(&base, "ab/00000000000211", None);
    let file: PathBuf = dependency_file(&tree, "alpha");
    written(
        &file,
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&live.display().to_string()],
        ),
    );
    age_everything(&tree, NOW - 5 * DAY);
    let (outcomes, log) = collected(&base);
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: live.clone(),
            file,
            lists_relative_prerequisites: false,
        },
        "{log:?}"
    );
    assert!(
        matches!(verdict_for(&outcomes, &tree), TreeVerdict::Keep(_)),
        "{outcomes:?}"
    );
    // The control: the same bytes with nothing at the name are a fragment and no lead, and the tree goes only on the reading the
    // rule's own continuation gives it, which is the path without the backslash and is gone.
    let gone: PathBuf = root.path().join("gone-workspace").join("odd\\");
    let other: PathBuf = make_tree(&base, "ab/00000000000212", None);
    written(
        &dependency_file(&other, "alpha"),
        &rule(
            &format!("{}/alpha.d", other.display()),
            &[&gone.display().to_string()],
        ),
    );
    age_everything(&other, NOW - 5 * DAY);
    let (second, second_log) = collected(&base);
    let without_the_backslash: PathBuf = root.path().join("gone-workspace").join("odd");
    match workspace_at(&base, &other) {
        Workspace::Lead {
            source,
            ..
        } => assert_eq!(source, without_the_backslash, "{second_log:?}"),
        found => panic!("{} got {found:?}", other.display()),
    }
    assert!(
        matches!(verdict_for(&second, &other), TreeVerdict::Removed { .. }),
        "{second:?}"
    );
}

#[test]
fn the_leading_fragment_of_a_path_inside_a_build_base_with_a_space_names_no_lead() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    // What: the build base itself is a directory whose name holds a space, so every path written inside it starts with the absolute
    // fragment up to the space, backslash and all.
    // Why: that fragment is not under the base as the reader compares it, and it holds none of the exclusions, so a file of another
    // tree of the base became a lead of this one and the tree went at seven days (High 1 of the second-pass read of
    // `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(root, 'my base');
    // ```
    let base: PathBuf = root.path().join("my base");
    fs::create_dir_all(&base).expect("the base");
    let origin: PathBuf = make_tree(&base, "cd/00000000000202", None);
    let inside_origin: PathBuf = origin
        .join("debug")
        .join("build")
        .join("alpha")
        .join("00000000000000aa")
        .join("out")
        .join("generated.rs");
    fs::create_dir_all(inside_origin.parent().expect("out directory")).expect("out directory");
    fs::write(&inside_origin, b"").expect("a file of the origin tree");
    let escaped: String = inside_origin.display().to_string().replace(' ', "\\ ");
    let copy: PathBuf = make_tree(&base, "cd/00000000000203", None);
    written(
        &dependency_file(&copy, "alpha"),
        &rule(&format!("{}/alpha.d", copy.display()), &[&escaped]),
    );
    age_everything(&copy, NOW - 5 * DAY);
    let (outcomes, log) = collected(&base);
    assert_eq!(
        workspace_at(&base, &copy),
        Workspace::Unidentified,
        "{} {log:?}",
        copy.display()
    );
    match verdict_for(&outcomes, &copy) {
        TreeVerdict::Keep(kept) => assert_eq!(
            kept.cause,
            KeepCause::UnidentifiedWithinItsPeriod,
            "{}",
            copy.display()
        ),
        other => panic!("{} got {other:?}", copy.display()),
    }
}

//region The two ways a tree's dependency information names a source, each held by a control that reddens when the reading goes
//region back to `missing`

/// The call site in `workspace_of` that takes the first lead whose absence is not confirmed.
/// A revert to `missing` skips a lead on a file system that is not mounted and judges the tree on the next one,
/// which is a different workspace.
#[test]
fn the_first_lead_that_is_not_confirmed_gone_is_the_workspace_the_tree_is_judged_on() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let empty: PathBuf = root.path().join("a-file-system-that-is-away");
    fs::create_dir_all(&empty).expect("an empty folder");
    let hidden: PathBuf = empty.join("first/src/lib.rs");
    let there: PathBuf = root.path().join("second/src/lib.rs");
    fs::create_dir_all(there.parent().expect("the source")).expect("the source");
    fs::write(&there, b"").expect("the source");
    let tree: PathBuf = make_tree(&base, "ab/00000000000301", None);
    written(
        &dependency_file(&tree, "alpha"),
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&hidden.display().to_string(), &there.display().to_string()],
        ),
    );
    age_everything(&tree, NOW - 5 * DAY);
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: hidden,
            file: dependency_file(&tree, "alpha"),
            lists_relative_prerequisites: false,
        },
        "the lead the file lists first is the one the tree is judged on while its absence is not confirmed"
    );
}

/// The call site in `takes_a_fragment_lead`.
/// A revert to `missing` drops a token of a rule the producer broke inside an escape,
/// so the tree nothing identifies is judged as one nothing identifies rather than on the source it listed.
#[test]
fn a_fragment_that_is_not_confirmed_gone_is_a_lead_to_the_workspace() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let empty: PathBuf = root.path().join("a-file-system-that-is-away");
    fs::create_dir_all(&empty).expect("an empty folder");
    // What: the token ends inside an escape, which is how a file whose own name ends in a backslash is written, so the rule names
    // no whole path and each token it broke into is answered as a fragment.
    // Why: that is the only shape in which this call site is reached, and the file system's answer is the only evidence a token is a
    // whole path.
    let fragment: PathBuf = empty.join("odd\\");
    let tree: PathBuf = make_tree(&base, "ab/00000000000302", None);
    written(
        &dependency_file(&tree, "alpha"),
        &rule(
            &format!("{}/alpha.d", tree.display()),
            &[&fragment.display().to_string()],
        ),
    );
    age_everything(&tree, NOW - 5 * DAY);
    assert_eq!(
        workspace_at(&base, &tree),
        Workspace::Lead {
            source: fragment,
            file: dependency_file(&tree, "alpha"),
            lists_relative_prerequisites: false,
        },
        "a token whose absence is not confirmed is a lead the tree is judged on"
    );
}

//endregion

/// What:
/// the base listing is the first read of the tree pass and the longest one before a tree is judged:
/// with 55,881 trees on this host it listed the whole base before the first judgement.
/// Why:
/// A pass given a bound must say that it spent the bound listing rather than judge a part of a base and count it as the base.
/// The control is the same fixture with a deadline that has not passed,
/// which is listed whole.
#[test]
fn a_base_listing_the_deadline_stopped_answers_no_listing_at_all() {
    // What: `_own_state` is a state directory of this test's own, because the listing reads no record but the pass around it does.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000064", None);
    // What: an expired deadline is the state a pass reaches at the end of its bound.
    // Why: the listing reads a directory per shard and one per shard's children, and the bound has to reach between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = listTreesWithTheFoldersNotListed(base, Deadline.after(0));
    // ```
    let stopped: Option<TreeListing> =
        list_trees_with_the_folders_not_listed(&base, &Deadline::after(Duration::ZERO));
    assert!(
        stopped.is_none(),
        "a listing the deadline stopped answers no listing at all, never a part of the base"
    );
    // The control: the same base with a deadline that has not passed is listed whole.
    let whole: TreeListing = list_trees_with_the_folders_not_listed(&base, &deadline())
        .expect("a fixture base is listed whole");
    assert_eq!(
        whole.trees,
        vec![Tree {
            path: tree,
            kind: TreeKind::Legacy,
        }]
    );
}

/// What:
/// the walk that finds a tree's profile directories is what the locks are taken on.
/// Why:
/// A walk the deadline stopped found some of them and not the rest,
/// and a removal that locked the ones it found would rest on a proof it never finished making.
/// The answer is its own:
/// not a folder that could not be listed,
/// which keeps a tree for another reason.
#[test]
fn a_profile_walk_the_deadline_stopped_answers_that_and_finds_no_directory() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000065", None);
    let stopped: Result<Vec<PathBuf>, WalkUnknown> =
        profile_dirs_of(&tree, &Deadline::after(Duration::ZERO));
    assert_eq!(
        stopped,
        Err(WalkUnknown::DeadlinePassed),
        "a walk the deadline stopped says so, and names no directory"
    );
    // The control: the same tree with a deadline that has not passed answers its profile directory.
    let whole: Vec<PathBuf> = profile_dirs_of(&tree, &deadline())
        .expect("a fixture tree's profile directories are found");
    assert_eq!(whole, vec![tree.join("debug")]);
}
