//! The tests of the toolchain-keyed build folder:
//! the base is read from the user's template,
//! the toolchain from the arguments or the environment,
//! and the key is stable and differs by workspace and by toolchain.

use std::ffi::OsString;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use crate::lean_keyed_folder::{
    LEDGER_FILE,
    Ledger,
    base_of_template,
    configured_base,
    keyed_build_dir,
    leave_ledger,
    mark_built,
    may_compile,
    read_ledger,
    read_ledger_answer,
    toolchain_of,
    workspace_key,
};
use crate::test_scratch::scratch;

#[test]
fn only_a_command_that_compiles_may_copy_or_mark_a_build_folder() {
    let words = |parts: &[&str]| {
        return parts
            .iter()
            .map(|part| return OsString::from(part))
            .collect::<Vec<OsString>>();
    };
    for verb in [
        "build", "check", "clippy", "test", "run", "bench", "doc", "rustc", "nextest",
    ] {
        assert!(may_compile(&words(&[verb])), "{verb}");
    }
    for quiet in [
        &["metadata"][..],
        &["fetch"],
        &["clean"],
        &["fmt"],
        &["locate-project"],
        &["--version"],
        &["build", "--help"],
    ] {
        assert!(!may_compile(&words(quiet)), "{quiet:?}");
    }
}

#[test]
fn the_base_is_what_precedes_the_workspace_hash_and_nothing_else_is_keyed() {
    assert_eq!(
        base_of_template("/var/mnt/encrypted/cargo-build/{workspace-path-hash}"),
        Some(PathBuf::from("/var/mnt/encrypted/cargo-build"))
    );
    assert_eq!(
        base_of_template("{cargo-cache-home}/build/{workspace-path-hash}"),
        None
    );
    assert_eq!(base_of_template("relative/{workspace-path-hash}"), None);
    assert_eq!(base_of_template("/fixed/dir"), None);
    assert_eq!(base_of_template("/x/{workspace-path-hash}/after"), None);
}

#[test]
fn the_configuration_file_is_read_for_its_build_dir() {
    let home = scratch();
    assert_eq!(configured_base(home.path()), None);
    std::fs::write(
        home.path().join("config.toml"),
        "[build]\nbuild-dir = \"/b/{workspace-path-hash}\"\n",
    )
    .expect("config");
    assert_eq!(configured_base(home.path()), Some(PathBuf::from("/b")));
    std::fs::write(home.path().join("config.toml"), "[build]\njobs = 2\n").expect("config");
    assert_eq!(configured_base(home.path()), None);
}

#[test]
fn a_plus_argument_beats_the_environment_and_odd_names_are_refused() {
    let plus: Vec<OsString> = vec![OsString::from("+nightly-a"), OsString::from("check")];
    let plain: Vec<OsString> = vec![OsString::from("check")];
    assert_eq!(
        toolchain_of(&plus, Some("nightly-b")),
        Some(String::from("nightly-a"))
    );
    assert_eq!(
        toolchain_of(&plain, Some("nightly-b")),
        Some(String::from("nightly-b"))
    );
    assert_eq!(toolchain_of(&plain, None), None);
    for odd in ["../x", "a/b", ".hidden", ""] {
        assert_eq!(toolchain_of(&plain, Some(odd)), None, "{odd:?}");
    }
}

#[test]
fn the_key_is_stable_and_differs_by_workspace_and_by_toolchain() {
    let one: PathBuf = PathBuf::from("/work/one");
    let two: PathBuf = PathBuf::from("/work/two");
    assert_eq!(workspace_key(&one), workspace_key(&one));
    assert_ne!(workspace_key(&one), workspace_key(&two));
    let (shard, key) = workspace_key(&one);
    assert_eq!((shard.len(), key.len()), (2, 14));
    let base: &Path = Path::new("/b");
    assert_ne!(
        keyed_build_dir(base, "nightly-a", &one),
        keyed_build_dir(base, "nightly-b", &one)
    );
    assert!(keyed_build_dir(base, "nightly-a", &one).starts_with("/b/toolchain/nightly-a"));
}

#[test]
fn the_ledger_names_the_workspace_of_the_run_that_leaves_it() {
    let folder = scratch();
    let inner: PathBuf = folder.path().join("keyed");
    leave_ledger(&inner, Path::new("/work/one"));
    // A second run for the same workspace changes nothing, which is the one case that costs a single small read.
    leave_ledger(&inner, Path::new("/work/one"));
    assert_eq!(read_ledger(&inner), Some(PathBuf::from("/work/one")));
    // A record of another workspace is replaced, because the folder's own name is the key of the workspace it is for.
    leave_ledger(&inner, Path::new("/work/two"));
    // A start that finds its record already there still marks the folder as used now,
    // which is what the cleanup reads after a build that wrote nothing.
    let record: PathBuf = inner.join(LEDGER_FILE);
    let old: i64 = crate::lean_identity::now_seconds() - 30 * 86_400;
    crate::lean_test_support::set_time(&record, old);
    let words = |verb: &str| return vec![std::ffi::OsString::from(verb)];
    mark_built(&inner, &words("metadata"));
    assert_eq!(
        crate::lean_identity::modified_seconds(&record).expect("the record's time"),
        old,
        "a subcommand that compiles nothing is no build"
    );
    mark_built(&inner, &words("build"));
    assert!(
        crate::lean_identity::modified_seconds(&record).expect("the record's time") > old + 86_400
    );
    assert_eq!(read_ledger(&inner), Some(PathBuf::from("/work/two")));
}

#[test]
fn a_ledger_the_cleanup_deleted_or_emptied_is_written_again_by_the_next_run_through_the_shadow() {
    let root = scratch();
    let folder: PathBuf = root.path().join("keyed");
    let workspace: PathBuf = root.path().join("a-workspace");
    fs::create_dir_all(&workspace).expect("the workspace");
    // A run writes the record of the workspace it is building.
    leave_ledger(&folder, &workspace);
    assert_eq!(read_ledger(&folder), Some(workspace.clone()));
    // What: `fs::remove_file` takes the ledger away, which is what any deletion inside the build folder can do to every file
    // not rewritten in a day.
    // Why: the next run through the shadow must leave a record again, or Mechanism C loses the only words that say whose
    // workspace this folder is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(join(folder, LEDGER_FILE));
    // ```
    fs::remove_file(folder.join(LEDGER_FILE)).expect("remove the ledger");
    leave_ledger(&folder, &workspace);
    assert_eq!(
        read_ledger(&folder),
        Some(workspace.clone()),
        "a deleted ledger is written again"
    );
    // An emptied ledger is no record either.
    fs::write(folder.join(LEDGER_FILE), b"").expect("empty the ledger");
    leave_ledger(&folder, &workspace);
    assert_eq!(
        read_ledger(&folder),
        Some(workspace.clone()),
        "an empty ledger is written again"
    );
    // A ledger of another workspace likewise.
    fs::write(folder.join(LEDGER_FILE), "/work/of-another\n").expect("another ledger");
    leave_ledger(&folder, &workspace);
    assert_eq!(
        read_ledger(&folder),
        Some(workspace.clone()),
        "a ledger of another workspace is written again"
    );
    // What: the record already naming this workspace is left as it is, with whatever follows its first line.
    // Why: the write is skipped then, which is what keeps a cargo run's cost to one small read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(folder, LEDGER_FILE), `${workspace}\nkept\n`);
    // leaveLedger(folder, workspace);
    // ```
    let with_more: String = format!("{}\nkept\n", workspace.display());
    fs::write(folder.join(LEDGER_FILE), with_more.as_bytes()).expect("a record with a second line");
    leave_ledger(&folder, &workspace);
    assert_eq!(
        fs::read_to_string(folder.join(LEDGER_FILE)).expect("the record"),
        with_more,
        "a record that already names this workspace is not rewritten"
    );
}

#[test]
fn a_dangling_link_at_the_ledgers_name_is_a_ledger_that_could_not_be_read() {
    let root = scratch();
    let tree: PathBuf = root.path().join("toolchain").join("nightly-a").join("ab");
    fs::create_dir_all(&tree).expect("the keyed folder");
    // What: a symbolic link at the ledger's name whose own target is gone, which is what a record moved or deleted behind a link
    // leaves.
    // Why: the read follows a link, so the link answered as a name that is not there and the tree fell to its leads although the
    // record is there and nothing read it (Medium 3 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(join(root, 'nowhere'), join(tree, LEDGER_FILE));
    // ```
    std::os::unix::fs::symlink(root.path().join("nowhere"), tree.join(LEDGER_FILE))
        .expect("dangling link");
    match read_ledger_answer(&tree) {
        Ledger::Unread {
            file,
            why,
        } => {
            assert_eq!(file, tree.join(LEDGER_FILE));
            assert!(why.contains("symbolic link that names nothing"), "{why}");
        }
        other => panic!("a record that is there and could not be read: {other:?}"),
    }
    // A record nothing could read names no workspace, which is the answer the pin reader asks for.
    assert_eq!(read_ledger(&tree), None);
    // The control: a folder with no ledger at all is a record that is not there, which is the state that falls to the leads.
    let plain: PathBuf = root.path().join("toolchain").join("nightly-a").join("cd");
    fs::create_dir_all(&plain).expect("a folder with no record");
    assert_eq!(read_ledger_answer(&plain), Ledger::Absent);
}

/// What:
/// `fn a_pipe_at_a_cargo_configuration_is_no_base_and_does_not_hold_the_run()` is the control that the person's Cargo
/// configuration is opened by the rule that never waits.
/// Why:
/// The configuration is a file a person writes and a tool may have left a pipe at,
/// and it is read before any deadline exists to cut the read with;
/// a name that cannot be read that way is no configured base,
/// which is what a missing configuration answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pipe at a cargo configuration is no base and does not hold the run', () => { ... });
/// ```
#[test]
fn a_pipe_at_a_cargo_configuration_is_no_base_and_does_not_hold_the_run() {
    let home = scratch();
    // The control the red answer is read against: the same configuration as a regular file is a base.
    let configuration: PathBuf = home.path().join("config.toml");
    fs::write(
        &configuration,
        "[build]\nbuild-dir = \"/b/{workspace-path-hash}\"\n",
    )
    .expect("config");
    assert_eq!(configured_base(home.path()), Some(PathBuf::from("/b")));
    fs::remove_file(&configuration).expect("the regular configuration the fixture wrote");
    crate::lean_test_support::make_pipe(&configuration);
    let judged_home: PathBuf = home.path().to_path_buf();
    let base: Option<PathBuf> = crate::lean_test_support::within(move || {
        return configured_base(&judged_home);
    });
    assert_eq!(base, None, "a pipe is no configured base");
    assert!(
        configuration.exists(),
        "what could not be read is left untouched"
    );
}

/// A record is read whole when the workspace's name ends in a space,
/// which the toolchain step's pins are read from.
#[test]
fn a_ledger_names_a_workspace_whose_name_ends_in_a_space() {
    let root = scratch();
    let folder: PathBuf = root.path().join("keyed");
    let workspace: PathBuf = root.path().join("ws7 ");
    fs::create_dir_all(&workspace).expect("the workspace whose name ends in a space");
    leave_ledger(&folder, &workspace);
    assert_eq!(read_ledger(&folder), Some(workspace));
}
