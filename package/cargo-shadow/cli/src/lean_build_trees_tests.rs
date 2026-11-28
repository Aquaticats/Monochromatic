//! The tests of what a tree's dependency information names:
//! a lead is a prerequisite of a rule and never the head of one,
//! the escaping both producers write is read back,
//! and a file that lists nothing outside the tree,
//! the registry,
//! git and the toolchains sends the search on to the next file.
//! Why:
//! A dependency-information file holds more than one rule,
//! and in a tree copied from another tree the later rules' heads name the tree it was copied from.
//! A lead read from a head named a file no file system holds,
//! so a live tree looked abandoned and was removed on a reason that was false
//! (issue 6676).

use std::{
    collections::HashSet,
    fs,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use crate::lean_build_trees::{
    LEAD_BYTES,
    Tree,
    Workspace,
    list_trees,
    workspace_of,
};
use crate::lean_idle_trees::{
    IdlePolicy,
    TreeOutcome,
    TreeVerdict,
    collect_idle_trees,
};
use crate::lean_identity::Deadline;
use crate::lean_test_support::{
    DAY,
    NOW,
    age_everything,
    make_tree,
    real_environment,
};
use crate::test_scratch::scratch;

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
/// `fn collected(base: &Path) -> (Vec<TreeOutcome>, Vec<String>)` judges every tree of a fixture base by a dry run,
/// so nothing is removed,
/// and answers what it decided and every line it printed.
/// Why:
/// The reason a tree is kept or removed is what these controls read;
/// a dry run is the run whose lines a reader saw when this defect was measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const collected = (base: string): { outcomes: TreeOutcome[]; log: string[] } => { const trees = listTrees(base); const log: string[] = []; const collection = collectIdleTrees(trees, [], base, new Set(), POLICY, realEnvironment(), NOW, true, Deadline.after(120), log); return { outcomes: collection.outcomes, log }; }
/// ```
fn collected(base: &Path) -> (Vec<TreeOutcome>, Vec<String>) {
    // What: `list_trees(base)` is the trees the reader finds in the fixture's two-character shard directories.
    // Why: The collection judges exactly what the run's own listing gives it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trees: Tree[] = listTrees(base);
    // ```
    let trees: Vec<Tree> = list_trees(base);
    let mut log: Vec<String> = Vec::new();
    let retired: HashSet<String> = HashSet::new();
    let collection = collect_idle_trees(
        &trees,
        &[],
        base,
        &retired,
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
    fs::create_dir_all(source.parent().expect("source directory")).expect("registry source directory");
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
/// `/home/user/.cargo/build/00/01f60d9f1a7537/debug/build/anstream/29efc37809d10bfd/out/anstream-29efc37809d10bfd.d`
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
    let dep_info: String = format!("{}/debug/build/{unit}/out/anstream-29efc37809d10bfd.d", tree.display());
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
    assert_eq!(workspace_of(&tree), Workspace::Unidentified);
}

#[test]
fn a_prerequisite_of_a_later_rule_is_the_lead() {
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
        workspace_of(&tree),
        Workspace::Lead {
            source: gone,
            file: dependency_file(&tree, "alpha"),
        }
    );
}

#[test]
fn a_prerequisite_with_an_escaped_space_names_one_path_that_holds_the_space() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000023", None);
    let source: PathBuf = root.path().join("a spaced crate").join("src").join("lib.rs");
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
        workspace_of(&tree),
        Workspace::Lead {
            source,
            file,
        }
    );
}

#[test]
fn a_prerequisite_the_read_cut_in_two_is_no_lead() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");

    // One path longer than the read: whatever the read keeps of it is a prefix of a path, not a path.
    let long: PathBuf = make_tree(&base, "ab/00000000000024", None);
    written(
        &dependency_file(&long, "alpha"),
        &format!("{}/alpha.d: /gone/{}\n", long.display(), "z".repeat(6_000)),
    );
    assert_eq!(workspace_of(&long), Workspace::Unidentified);

    // The read ends just after the escape of a space, so the token it leaves ends in the backslash:
    // what is left of that path is a fragment, and a fragment names nothing.
    let cut: PathBuf = make_tree(&base, "ab/00000000000025", None);
    let opening: String = format!("{}/alpha.d: /gone/", cut.display());
    let filler: usize = LEAD_BYTES - opening.len() - 2;
    written(
        &dependency_file(&cut, "alpha"),
        &format!("{opening}{}\\ rest.rs\n", "a".repeat(filler)),
    );
    assert_eq!(workspace_of(&cut), Workspace::Unidentified);
}

#[test]
fn a_file_whose_every_prerequisite_is_excluded_sends_the_search_to_the_next_file() {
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
        workspace_of(&tree),
        Workspace::Lead {
            source: gone,
            file: dependency_file(&tree, "beta"),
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
    assert_eq!(workspace_of(&tree), Workspace::Unidentified);
}

#[test]
fn the_line_about_a_gone_prerequisite_shows_both_paths_whole() {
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
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/00000000000029", None);
    let source: PathBuf = root.path().join("a spaced: workspace").join("src").join("lib.rs");
    fs::create_dir_all(source.parent().expect("source directory")).expect("source directory");
    fs::write(&source, b"").expect("source");
    let file: PathBuf = dependency_file(&tree, "alpha");
    let head: String = format!("{}/alpha.d", tree.display());
    let escaped: String = source.display().to_string().replace(' ', "\\ ");
    written(&file, &rule(&head, &[&escaped]));
    age_everything(&tree, NOW - 60 * DAY);
    let (outcomes, log) = collected(&base);
    let why: String = match verdict_for(&outcomes, &tree) {
        TreeVerdict::Keep(why) => why.clone(),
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
