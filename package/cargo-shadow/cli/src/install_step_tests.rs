//! The unit tests of the shadow's install step:
//! the fingerprint fast path,
//! the authoritative check,
//! the CI behavior.

use std::cell::RefCell;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

use crate::cargo_run::{
    CargoOutcome,
    CargoRunner,
};
use crate::constants::{
    CATALOG_MARKER,
    CATALOG_ROOT_CRATE_DIR,
};
use crate::git_base::LockBaseRead;
use crate::http::RegistryError;
use crate::install_step::{
    StepOutcome,
    StepRequest,
    run_install_step,
};
use crate::policy::VersionRecord;
use crate::registry::Registry;
use crate::shadow_step::preflight_of;
use crate::stamp::{
    is_fresh,
    stamp_file,
};
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
use crate::test_scratch::scratch;

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";
const SATISFIED: &str = "# satisfied\nversion = 4\n";
const STALE: &str = "# stale\nversion = 4\n";
const CRATE_DIR: &str = "package/x/y";
/// The folder of the member crate of the fixtures whose catalog root holds a workspace:
/// one folder below the catalog root.
const MEMBER_DIR: &str = "a";
/// The catalog every fixture repository states:
/// the release-age and trust policy this step reads.
const CATALOG: &str = "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n";
/// The manifest of one crate that is its own workspace,
/// named `y` in the fixtures that stand below the catalog root and `rooted` in the one at it.
const MANIFEST: &str = "[package]\nname = \"y\"\nversion = \"0.1.0\"\n\n[workspace]\n";
/// The manifest of the crate whose folder IS the catalog root.
const MANIFEST_AT_THE_CATALOG_ROOT: &str =
    "[package]\nname = \"rooted\"\nversion = \"0.1.0\"\n\n[workspace]\n";
/// The manifest of the member crate of every workspace fixture:
/// a package that declares no workspace of its own,
/// so only the workspace manifest decides what it belongs to.
const MANIFEST_OF_THE_MEMBER: &str = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n";
/// The lockfile of the workspace at the catalog root,
/// kept apart from a member's own so a control can tell which one the step read.
const WORKSPACE_LOCK: &str = "# satisfied at the catalog root\nversion = 4\n";

/// A fake cargo:
/// `update --locked` passes on a lock starting `# satisfied`;
/// plain `update` writes `after`;
/// `metadata` prints the manifest list of a one-crate workspace.
struct FakeCargo {
    commands: RefCell<Vec<String>>,
    after: String,
}

impl CargoRunner for FakeCargo {
    fn run(
        &self,
        cwd: &Path,
        args: &[String],
    ) -> Result<CargoOutcome, String> {
        self.commands.borrow_mut().push(args.join(" "));
        let lock: std::path::PathBuf = cwd.join("Cargo.lock");
        if args[0] == "update"
            && args.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            let satisfied: bool = fs::read_to_string(&lock)
                .unwrap_or_default()
                .starts_with("# satisfied");
            return Ok(CargoOutcome {
                ok: satisfied,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        if args[0] == "update" {
            fs::write(&lock, &self.after).map_err(|error| {
                return error.to_string();
            })?;
        }
        if args[0] == "metadata" {
            let manifest: String = cwd.join("Cargo.toml").display().to_string();
            let body: String = format!(
                "{{\"workspace_root\":\"{}\",\"packages\":[{{\"source\":null,\"manifest_path\":\"{manifest}\"}}]}}",
                cwd.display()
            );
            return Ok(CargoOutcome {
                ok: true,
                output: body.clone(),
                stdout: body,
            });
        }
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    }
}

struct FakeRegistry {
    histories: BTreeMap<String, Vec<VersionRecord>>,
}

impl Registry for FakeRegistry {
    fn pubtimes(
        &self,
        name: &str,
    ) -> Result<BTreeMap<String, String>, RegistryError> {
        let mut times: BTreeMap<String, String> = BTreeMap::new();
        for record in self.histories.get(name).cloned().unwrap_or_default() {
            times.insert(record.num, record.created_at);
        }
        return Ok(times);
    }
    fn yanked(
        &self,
        _name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        return Ok(BTreeSet::new());
    }
    fn history(
        &self,
        name: &str,
        _versions: &[String],
    ) -> Result<Vec<VersionRecord>, RegistryError> {
        return Ok(self.histories.get(name).cloned().unwrap_or_default());
    }
    fn owners(
        &self,
        _name: &str,
    ) -> Result<BTreeSet<String>, RegistryError> {
        return Ok(BTreeSet::new());
    }
}

/// A catalog repository with one crate whose lock text is given.
fn repository(lock: &str) -> tempfile::TempDir {
    let root = scratch();
    fs::write(root.path().join("rust-catalog.toml"), CATALOG).expect("catalog");
    fs::create_dir_all(root.path().join(CRATE_DIR).join("src")).expect("crate dir");
    fs::write(root.path().join(CRATE_DIR).join("Cargo.toml"), MANIFEST).expect("manifest");
    fs::write(root.path().join(CRATE_DIR).join("Cargo.lock"), lock).expect("lock");
    return root;
}

fn cargo(after: &str) -> FakeCargo {
    return FakeCargo {
        commands: RefCell::new(Vec::new()),
        after: after.to_string(),
    };
}

fn registry() -> FakeRegistry {
    return FakeRegistry {
        histories: BTreeMap::new(),
    };
}

fn step(
    start: &Path,
    frozen: bool,
    runner: &FakeCargo,
    registry: &FakeRegistry,
) -> StepOutcome {
    // What:     `Some(value)` is the "present" variant of `Option<T>` and `None` is the "absent" one (siblings: `Result<T, E>`, which carries an error; a TS `T | undefined`).
    // Why:      Absence is a value the caller must check; there is no `null`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Some(value) is  value
    // // None        is  undefined
    // ```
    // What:     `&x` lends `x` read-only to the callee, `&mut x` lends it for changes; nothing is copied and the caller keeps ownership. `*x` reads through such a reference.
    // Why:      Large values (lists, texts, paths) are passed without copying and the callee cannot keep them.
    // Gotcha:   A borrow cannot outlive the value it points to; the compiler rejects code that would keep one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS passes objects by reference already; `&x` is just `x`, `&mut x` is `x` that the callee may mutate
    // ```
    return run_install_step(&StepRequest {
        start_dir: start,
        frozen,
        offline: true,
        check_offline: true,
        now: 0,
        runner,
        registry,
        lock_base: None,
        trust_base: "HEAD",
    });
}

#[test]
fn an_up_to_date_workspace_is_checked_once_and_then_costs_no_cargo_at_all() {
    let root = repository(SATISFIED);
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR).join("src");

    let first = step(&start, false, &runner, &registry());
    let commands_after_first: usize = runner.commands.borrow().len();
    let second = step(&start, false, &runner, &registry());

    assert_eq!(first, StepOutcome::Passed);
    assert_eq!(second, StepOutcome::FastPath);
    assert!(commands_after_first > 0);
    assert_eq!(
        runner.commands.borrow().len(),
        commands_after_first,
        "the second call started cargo"
    );
}

#[test]
fn editing_a_manifest_after_a_pass_makes_the_next_call_check_again() {
    let root = repository(SATISFIED);
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR);
    assert_eq!(
        step(&start, false, &runner, &registry()),
        StepOutcome::Passed
    );
    fs::write(
        start.join("Cargo.toml"),
        "[package]\nname = \"y\"\nversion = \"0.2.0\"\n\n[workspace]\n# edited\n",
    )
    .expect("edit");
    let before: usize = runner.commands.borrow().len();

    let outcome = step(&start, false, &runner, &registry());

    assert_eq!(outcome, StepOutcome::Passed);
    assert!(runner.commands.borrow().len() > before);
}

#[test]
fn changing_the_lockfile_after_a_pass_makes_the_next_call_check_again() {
    let root = repository(SATISFIED);
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR);
    assert_eq!(
        step(&start, false, &runner, &registry()),
        StepOutcome::Passed
    );
    fs::write(start.join("Cargo.lock"), STALE).expect("make stale");

    let outcome = step(&start, false, &runner, &registry());

    assert!(
        matches!(outcome, StepOutcome::Updated { .. }),
        "{outcome:?}"
    );
}

#[test]
fn a_stale_lockfile_is_updated_outside_ci_and_the_fixed_lock_then_takes_the_fast_path() {
    let root = repository(STALE);
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR);

    let outcome = step(&start, false, &runner, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Updated {
            crate_dir: CRATE_DIR.to_string(),
            added: Vec::new()
        }
    );
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        SATISFIED
    );
    assert_eq!(
        step(&start, false, &runner, &registry()),
        StepOutcome::FastPath
    );
}

#[test]
fn a_frozen_step_fails_naming_the_stale_lock_and_writes_nothing() {
    let root = repository(STALE);
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR);

    let outcome = step(&start, true, &runner, &registry());

    match outcome {
        StepOutcome::Failed(message) => assert!(message.contains(CRATE_DIR), "{message}"),
        other => panic!("expected a failure, got {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        STALE
    );
    assert!(runner.commands.borrow().iter().all(|command| {
        return command.contains("--locked");
    }));
}

#[test]
fn a_refused_new_version_fails_the_step_and_restores_the_lock() {
    let root = repository(STALE);
    let after: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let runner: FakeCargo = cargo(&after);
    let history: Vec<VersionRecord> = vec![
        VersionRecord {
            num: "1.0.0".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            publisher_id: String::new(),
            trustpub_repository: "o/r".to_string(),
            repository: String::new(),
        },
        VersionRecord {
            num: "1.0.1".to_string(),
            created_at: "2026-02-01T00:00:00Z".to_string(),
            publisher_id: "9".to_string(),
            trustpub_repository: String::new(),
            repository: String::new(),
        },
    ];
    let fake: FakeRegistry = FakeRegistry {
        histories: BTreeMap::from([("dep".to_string(), history)]),
    };
    let start = root.path().join(CRATE_DIR);

    let outcome = step(&start, false, &runner, &fake);

    match outcome {
        // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
        // Why:      Text building and printing are written as one call instead of string concatenation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `..${x}..`   // template literal
        // console.error(text);   // eprintln!
        // [a, b]            // vec![a, b]
        // ```
        StepOutcome::Refused(message) => assert!(message.contains("dep@1.0.1"), "{message}"),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        STALE
    );
}

#[test]
fn a_refused_new_version_in_a_missing_lockfile_is_refused_and_leaves_no_lockfile() {
    let root = repository(SATISFIED);
    let start = root.path().join(CRATE_DIR);
    fs::remove_file(start.join("Cargo.lock")).expect("remove the lock");
    let after: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let runner: FakeCargo = cargo(&after);
    let history: Vec<VersionRecord> = vec![
        VersionRecord {
            num: "1.0.0".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            publisher_id: String::new(),
            trustpub_repository: "o/r".to_string(),
            repository: String::new(),
        },
        VersionRecord {
            num: "1.0.1".to_string(),
            created_at: "2026-02-01T00:00:00Z".to_string(),
            publisher_id: "9".to_string(),
            trustpub_repository: String::new(),
            repository: String::new(),
        },
    ];
    let fake: FakeRegistry = FakeRegistry {
        histories: BTreeMap::from([("dep".to_string(), history)]),
    };

    let outcome = step(&start, false, &runner, &fake);

    match outcome {
        StepOutcome::Refused(message) => assert!(message.contains("dep@1.0.1"), "{message}"),
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(
        !start.join("Cargo.lock").exists(),
        "a refused install left a lockfile behind where there was none"
    );
}

/// A virtual workspace at the catalog root with no lockfile gets one written under the policy,
/// and the next call takes the fast path.
#[test]
fn a_virtual_workspace_at_the_catalog_root_without_a_lockfile_is_written_under_the_policy() {
    let root = scratch();
    fs::write(root.path().join("rust-catalog.toml"), CATALOG).expect("catalog");
    fs::write(
        root.path().join("Cargo.toml"),
        format!("[workspace]\nmembers = [\"{MEMBER_DIR}\"]\n"),
    )
    .expect("workspace manifest");
    let member: PathBuf = root.path().join(MEMBER_DIR);
    fs::create_dir_all(member.join("src")).expect("member folder");
    fs::write(member.join("Cargo.toml"), MANIFEST_OF_THE_MEMBER).expect("member manifest");
    fs::write(member.join("src/lib.rs"), "").expect("member source");
    let runner: FakeCargo = cargo(SATISFIED);

    let outcome: StepOutcome = step(root.path(), false, &runner, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Updated {
            crate_dir: CATALOG_ROOT_CRATE_DIR.to_string(),
            added: Vec::new(),
        },
        "a virtual workspace at the catalog root was not updated through its root lockfile"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("Cargo.lock")).expect("root lockfile"),
        SATISFIED
    );
    assert_eq!(
        step(root.path(), false, &runner, &registry()),
        StepOutcome::FastPath
    );
}

/// A catalog repository whose crate IS the catalog root:
/// `rust-catalog.toml`,
/// `Cargo.toml` and `Cargo.lock` in one folder.
/// Why:
/// `find_cargo_root` answers that folder itself for a crate there,
/// so the crate dir is the catalog root's own,
/// and the step must read the manifest and the lockfile that folder holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryAtTheCatalogRoot(lock: string): TempDir
/// ```
fn repository_at_the_catalog_root(lock: &str) -> tempfile::TempDir {
    let root = scratch();
    fs::write(root.path().join("rust-catalog.toml"), CATALOG).expect("catalog");
    fs::write(root.path().join("Cargo.toml"), MANIFEST_AT_THE_CATALOG_ROOT).expect("manifest");
    fs::write(root.path().join("Cargo.lock"), lock).expect("lock");
    return root;
}

/// The manifest of a crate at the catalog root that holds the member crate in its own workspace.
fn manifest_of_a_workspace_at_the_catalog_root() -> String {
    return format!(
        "[package]\nname = \"rooted\"\nversion = \"0.1.0\"\n\n[workspace]\nmembers = [\"{MEMBER_DIR}\"]\n"
    );
}

/// The manifest of a workspace at the catalog root that holds no crate of its own.
fn manifest_of_a_virtual_workspace_at_the_catalog_root() -> String {
    return format!("[workspace]\nmembers = [\"{MEMBER_DIR}\"]\n");
}

/// The manifest of a crate at the catalog root whose workspace keeps the member crate out of itself.
fn manifest_of_a_workspace_that_excludes_the_member() -> String {
    return format!(
        "[package]\nname = \"rooted\"\nversion = \"0.1.0\"\n\n[workspace]\nmembers = []\nexclude = [\"{MEMBER_DIR}\"]\n"
    );
}

/// A catalog repository whose catalog root holds a workspace manifest and the one lockfile of that workspace,
/// with the member crate one folder below it that holds no lockfile of its own.
/// Why:
/// Cargo resolves one lockfile for a member and the workspace above it,
/// so a step that read another one would hold a file cargo never reads to the policy.
fn repository_with_a_workspace_at_the_catalog_root(
    workspace_manifest: &str,
    workspace_lock: &str,
) -> tempfile::TempDir {
    let root = scratch();
    fs::write(root.path().join("rust-catalog.toml"), CATALOG).expect("catalog");
    fs::write(root.path().join("Cargo.toml"), workspace_manifest).expect("the workspace manifest");
    fs::write(root.path().join("Cargo.lock"), workspace_lock).expect("the workspace lockfile");
    fs::create_dir_all(root.path().join(MEMBER_DIR)).expect("the member folder");
    fs::write(
        root.path().join(MEMBER_DIR).join("Cargo.toml"),
        MANIFEST_OF_THE_MEMBER,
    )
    .expect("the member manifest");
    return root;
}

/// A catalog repository whose crate at the catalog root declares a workspace that keeps the member crate out of itself,
/// and the member crate holds its own manifest and its own lockfile.
/// Why:
/// Cargo answers the excluded crate's own folder as its workspace root,
/// so its own lockfile is the one a command in it resolves.
fn repository_with_a_crate_the_workspace_excludes(
    workspace_lock: &str,
    member_lock: &str,
) -> tempfile::TempDir {
    let root = repository_with_a_workspace_at_the_catalog_root(
        &manifest_of_a_workspace_that_excludes_the_member(),
        workspace_lock,
    );
    fs::write(root.path().join(MEMBER_DIR).join("Cargo.lock"), member_lock)
        .expect("the member's own lockfile");
    return root;
}

/// A directory outside every catalog repository:
/// the session's runtime directory is preferred when it is set,
/// and otherwise the shared writable places every user may enter are tried,
/// because every directory under this build output has this repository's own `rust-catalog.toml` above it
/// while this repository bans `/tmp`.
/// Why:
/// Two of the step's skips are about a working directory outside a catalog repository,
/// and no directory inside one can stand for those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outsideEveryCatalogRepository(): TempDir
/// ```
fn outside_every_catalog_repository() -> tempfile::TempDir {
    // What: the candidate parents, the runtime directory first when this host sets one, then the shared writable places.
    // Why: neither `/dev/shm` nor `/var/tmp` has a catalog repository above it, and a host may have only one of them.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        candidates.push(PathBuf::from(runtime));
    }
    candidates.push(PathBuf::from("/dev/shm"));
    candidates.push(PathBuf::from("/var/tmp"));
    for candidate in &candidates {
        // What: `tempdir_in` makes a directory of its own below the candidate, or returns an error that passes to the next one.
        // Why: a host need not have every candidate, and a refused parent is not an answer for this test.
        let Ok(made) = tempfile::tempdir_in(candidate) else {
            continue;
        };
        // What: the new directory's ancestors, checked for this repository's catalog marker.
        // Why: a directory with a catalog above it would exercise the step's policy path instead of its outside-repository skip.
        let inside: bool = made
            .path()
            .ancestors()
            .any(|directory| return directory.join(CATALOG_MARKER).is_file());
        if !inside {
            return made;
        }
    }
    panic!(
        "this host has no writable directory outside every catalog repository (tried {}), and every directory under this build output has this repository's rust-catalog.toml above it while this repository bans /tmp",
        candidates
            .iter()
            .map(|candidate| return candidate.display().to_string())
            .collect::<Vec<String>>()
            .join(", ")
    );
}

/// Asserts that one skip is the silent kind:
/// the step did nothing,
/// and the shim neither stops nor changes the user's command for it.
/// Why:
/// Every skip is a state this repository's policy is not about,
/// so none of them says anything a person must read:
/// a workspace above the catalog repository is outside its policy,
/// and a crate with no lockfile yet has nothing this step can read.
fn assert_a_quiet_skip(
    outcome: &StepOutcome,
    what: &str,
) {
    assert!(
        matches!(outcome, StepOutcome::Skipped(_)),
        "{what}: the step did not skip, it answered {outcome:?}"
    );
    assert_eq!(
        preflight_of(outcome.clone(), true),
        None,
        "{what}: the skip changed or stopped the user's command"
    );
}

/// Every skip of the step is quiet:
/// the step did nothing,
/// the shim prints nothing about it,
/// and the user's command runs as typed.
/// Why:
/// A workspace outside the catalog repository is not under its policy,
/// a working directory with no `Cargo.toml` above it has no lockfile to check,
/// and a crate at the catalog root with no lockfile yet has nothing to read,
/// so a line on every such command would be noise.
/// The child reads the process's own standard error,
/// which is where a line would be written,
/// and the leg for the catalog root holds that the step no longer says it checks nothing there.
#[test]
fn every_skip_of_the_step_is_quiet() {
    if is_the_child() {
        let runner: FakeCargo = cargo(SATISFIED);

        // The workspace is outside the catalog repository altogether: no marker above it.
        let outside: tempfile::TempDir = outside_every_catalog_repository();
        fs::write(outside.path().join("Cargo.toml"), MANIFEST).expect("manifest");
        let outcome: StepOutcome = step(outside.path(), false, &runner, &registry());
        assert_a_quiet_skip(&outcome, "a workspace outside every catalog repository");

        // A catalog repository with no `Cargo.toml` above the working directory.
        let bare: tempfile::TempDir = outside_every_catalog_repository();
        fs::write(bare.path().join(CATALOG_MARKER), CATALOG).expect("catalog");
        fs::create_dir_all(bare.path().join("below")).expect("the folder below the catalog root");
        let below_outcome: StepOutcome =
            step(&bare.path().join("below"), false, &runner, &registry());
        assert_a_quiet_skip(
            &below_outcome,
            "a working directory with no Cargo.toml above it",
        );

        // A catalog repository whose nearest workspace stands above it:
        // the skip a crate at the catalog root took until this round, for the state that sentence is true of.
        let above: tempfile::TempDir = scratch();
        fs::create_dir_all(above.path().join("work/catalog"))
            .expect("the workspace root and the catalog root below it");
        fs::write(above.path().join("work/Cargo.toml"), MANIFEST).expect("manifest");
        fs::write(
            above.path().join("work/catalog").join(CATALOG_MARKER),
            CATALOG,
        )
        .expect("catalog");
        let above_outcome: StepOutcome = step(
            &above.path().join("work/catalog"),
            false,
            &runner,
            &registry(),
        );
        assert_a_quiet_skip(
            &above_outcome,
            "a catalog repository whose workspace is not below it",
        );

        assert!(
            runner.commands.borrow().is_empty(),
            "a skipped step started cargo: {:?}",
            runner.commands.borrow()
        );
        return;
    }
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    assert!(
        heard.trim().is_empty(),
        "a skip of the step printed a line: {heard:?}"
    );
}

/// A crate whose folder is the catalog root is held to the catalog policy:
/// the release its stale lockfile resolves to is refused,
/// the refusal stops the command,
/// the lockfile is restored,
/// and no line says the step checks nothing.
/// Why:
/// This is the state the skip left unchecked:
/// a command that resolves dependencies in that layout ran with no policy check at all,
/// and a released dependency was locked and downloaded.
/// The child reads the process's own standard error,
/// where the old line was written.
#[test]
fn a_crate_at_the_catalog_root_is_held_to_the_catalog_policy() {
    if is_the_child() {
        let root = repository_at_the_catalog_root(STALE);
        let runner: FakeCargo = cargo(&refused_lock());
        let outcome: StepOutcome = step(root.path(), false, &runner, &downgrading_registry());
        match outcome {
            StepOutcome::Refused(message) => assert!(message.contains("dep@1.0.1"), "{message}"),
            other => panic!(
                "a crate whose folder is the catalog root was not held to the catalog policy: {other:?}"
            ),
        }
        assert!(
            !runner.commands.borrow().is_empty(),
            "the step checked a crate whose folder is the catalog root without starting cargo"
        );
        assert_eq!(
            fs::read_to_string(root.path().join("Cargo.lock")).expect("lock"),
            STALE,
            "the refusal restored another lockfile than the one the step read"
        );
        return;
    }
    let heard: String = the_same_test_in_a_child(Duration::from_secs(180), &[]);
    assert!(
        !heard.contains("checks no dependency"),
        "the shim still says the install step checks no dependency of a crate at the catalog root: {heard:?}"
    );
}

/// A crate whose folder is the catalog root has its stale lockfile brought in line,
/// and the pass it records answers the next call without cargo.
/// Why:
/// The stamp,
/// the remembered pass and the journal are all filed under the crate dir,
/// so a crate dir the step writes under and cannot read back would check the same crate on every call.
#[test]
fn a_crate_at_the_catalog_root_has_its_stale_lockfile_updated_and_then_costs_no_cargo() {
    let root = repository_at_the_catalog_root(STALE);
    let runner: FakeCargo = cargo(SATISFIED);

    let outcome: StepOutcome = step(root.path(), false, &runner, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Updated {
            crate_dir: CATALOG_ROOT_CRATE_DIR.to_string(),
            added: Vec::new()
        }
    );
    assert_eq!(
        fs::read_to_string(root.path().join("Cargo.lock")).expect("lock"),
        SATISFIED
    );
    assert_eq!(
        step(root.path(), false, &runner, &registry()),
        StepOutcome::FastPath,
        "the crate dir this pass was recorded under is not the one the next call reads"
    );
}

/// A member of a workspace whose root is the catalog root is checked through that workspace's one lockfile,
/// which is the file cargo resolves for it.
/// Why:
/// The member holds no lockfile of its own,
/// so a step that answered a crate dir of the member would find no lockfile and check nothing.
#[test]
fn a_member_is_checked_through_the_workspace_lockfile_at_the_catalog_root() {
    let manifest: String = manifest_of_a_workspace_at_the_catalog_root();
    for from_the_member in [true, false] {
        let root = repository_with_a_workspace_at_the_catalog_root(&manifest, STALE);
        let start: PathBuf = if from_the_member {
            root.path().join(MEMBER_DIR)
        } else {
            root.path().to_path_buf()
        };
        let runner: FakeCargo = cargo(SATISFIED);

        let outcome: StepOutcome = step(&start, false, &runner, &registry());

        assert_eq!(
            outcome,
            StepOutcome::Updated {
                crate_dir: CATALOG_ROOT_CRATE_DIR.to_string(),
                added: Vec::new()
            },
            "started in {}",
            start.display()
        );
        assert_eq!(
            fs::read_to_string(root.path().join("Cargo.lock")).expect("the workspace lockfile"),
            SATISFIED,
            "started in {}",
            start.display()
        );
        assert!(
            !root.path().join(MEMBER_DIR).join("Cargo.lock").exists(),
            "the step took the member's own lockfile, which cargo does not resolve for a member"
        );
    }
}

/// A workspace at the catalog root that holds no crate of its own is checked through its one lockfile,
/// both from the root and from a member.
/// Why:
/// Cargo resolves that lockfile in both places,
/// and a step that skipped it would leave every dependency of every member unchecked.
#[test]
fn a_virtual_workspace_at_the_catalog_root_is_checked_through_its_lockfile() {
    let manifest: String = manifest_of_a_virtual_workspace_at_the_catalog_root();
    for from_the_member in [true, false] {
        let root = repository_with_a_workspace_at_the_catalog_root(&manifest, STALE);
        let start: PathBuf = if from_the_member {
            root.path().join(MEMBER_DIR)
        } else {
            root.path().to_path_buf()
        };
        let runner: FakeCargo = cargo(SATISFIED);

        let outcome: StepOutcome = step(&start, false, &runner, &registry());

        assert_eq!(
            outcome,
            StepOutcome::Updated {
                crate_dir: CATALOG_ROOT_CRATE_DIR.to_string(),
                added: Vec::new()
            },
            "started in {}",
            start.display()
        );
        assert_eq!(
            fs::read_to_string(root.path().join("Cargo.lock")).expect("the workspace lockfile"),
            SATISFIED,
            "started in {}",
            start.display()
        );
    }
}

/// A crate that the workspace at the catalog root excludes is its own workspace to cargo,
/// so the step reads that crate's own lockfile and not the root's.
/// Why:
/// Cargo answers that crate's folder as its workspace root,
/// and the root's lockfile is a file no command in that crate resolves;
/// a step that read the root's would hold one file to the policy and leave the resolved one unchecked.
#[test]
fn a_crate_the_workspace_at_the_catalog_root_excludes_is_checked_through_its_own_lockfile() {
    let root = repository_with_a_crate_the_workspace_excludes(WORKSPACE_LOCK, STALE);
    let runner: FakeCargo = cargo(SATISFIED);

    let outcome: StepOutcome = step(&root.path().join(MEMBER_DIR), false, &runner, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Updated {
            crate_dir: MEMBER_DIR.to_string(),
            added: Vec::new()
        },
        "the step answered about another crate root than the one cargo resolves there"
    );
    assert_eq!(
        fs::read_to_string(root.path().join(MEMBER_DIR).join("Cargo.lock"))
            .expect("the crate's own lockfile"),
        SATISFIED
    );
    assert_eq!(
        fs::read_to_string(root.path().join("Cargo.lock")).expect("the workspace lockfile"),
        WORKSPACE_LOCK,
        "the step read or wrote the lockfile of the workspace this crate is not in"
    );
}

#[test]
fn outside_a_catalog_repository_and_without_a_lockfile_the_step_does_nothing() {
    let outside = scratch();
    fs::write(
        outside.path().join("Cargo.toml"),
        "[package]\nname = \"z\"\nversion = \"0.1.0\"\n\n[workspace]\n",
    )
    .expect("manifest");
    let runner: FakeCargo = cargo(SATISFIED);
    assert!(matches!(
        step(outside.path(), false, &runner, &registry()),
        StepOutcome::Skipped(_)
    ));

    let root = repository(SATISFIED);
    fs::remove_file(root.path().join(CRATE_DIR).join("Cargo.lock")).expect("remove the lock");
    let filled = step(&root.path().join(CRATE_DIR), false, &runner, &registry());
    assert!(
        matches!(filled, StepOutcome::Updated { .. }),
        "a missing lockfile is not written under the policy: {filled:?}"
    );
    assert_eq!(
        fs::read_to_string(root.path().join(CRATE_DIR).join("Cargo.lock")).expect("lock"),
        SATISFIED
    );
}

/// A registry whose one crate has a trusted `1.0.0` and a token-published `1.0.1` that the trust policy refuses.
fn downgrading_registry() -> FakeRegistry {
    // What:     `let name: Type = value;` declares a variable with an explicit type, written after a colon, as in TS.
    // Why:      The type is stated so the reader sees what the value is without tracing the right-hand side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: Type = value;
    // ```
    // Macro `vec!`: builds or prints text (or a list) from a template.
    // What:     `Vec<T>` is an owned growable list; the siblings are `&[T]`, a borrowed view of a list, and `[T; N]`, a fixed-size array.
    // Why:      The list is built or returned here, so `Vec<T>` and not a borrowed slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: T[] / Set / Map / number
    // ```
    let history: Vec<VersionRecord> = vec![
        VersionRecord {
            // What:     `.to_string()` (also `.to_owned()`, `String::from`) copies borrowed or displayable text into a new owned `String` (sibling: `&str`, a borrowed view that owns nothing).
            // Why:      A struct field or a returned value must own its text because it may outlive the place the text came from.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // String(value)  // JS strings are always owned values
            // ```
            num: "1.0.0".to_string(),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            created_at: "2026-01-01T00:00:00Z".to_string(),
            // What:     `Vec::new()`, `String::new()` and `BTreeSet::new()` build an empty owned collection; `Box::new(x)` puts a value on the heap behind an owning pointer (siblings: `Rc`/`Arc`, shared ownership; here one owner is enough).
            // Why:      An empty collection is filled below, or a value of a trait type is stored behind one pointer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const list: string[] = [];   // or new Set() / new Map()
            // ```
            // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
            // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // TS has one type for this: string
            // ```
            publisher_id: String::new(),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            trustpub_repository: "o/r".to_string(),
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            repository: String::new(),
        },
        VersionRecord {
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            num: "1.0.1".to_string(),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            created_at: "2026-02-01T00:00:00Z".to_string(),
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            publisher_id: "9".to_string(),
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            trustpub_repository: String::new(),
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            repository: String::new(),
        },
    ];
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    return FakeRegistry {
        histories: BTreeMap::from([("dep".to_string(), history)]),
    };
}

/// Review finding (the freshness stamp bypasses the policy checks):
/// the stamp certifies that the lockfile satisfies its manifests,
/// nothing about the policy.
/// A pass under a lenient trust policy must not let a later frozen call under a stricter
/// policy skip the verification of the locked entries.
#[test]
fn a_stamp_recorded_under_a_lenient_policy_does_not_skip_the_verification_under_a_stricter_one() {
    // Typed binding: `lock: String`.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let lock: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    // Borrow `&lock`: lends the value without copying or giving it away.
    let root = repository(&lock);
    // Borrow `&lock`: lends the value without copying or giving it away.
    // Typed binding: `runner: FakeCargo`.
    let runner: FakeCargo = cargo(&lock);
    let start = root.path().join(CRATE_DIR);
    // What:     `.unwrap_or(x)`, `.unwrap_or_default()` and `.unwrap_or_else(f)` take the value out of an `Option`/`Result` or use a fallback (a given value, the type's empty value, or the result of a function). `.unwrap()`/`.expect()` instead stop the program on absence.
    // Why:      A missing value or a failure becomes a deliberate default here instead of an error.
    // Gotcha:   `unwrap_or*` on a `Result` silently drops its error value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value ?? fallback
    // ```
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"off\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("lenient catalog");
    // Borrow `&start`: lends the value without copying or giving it away.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        step(&start, true, &runner, &downgrading_registry()),
        StepOutcome::Passed
    );
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("strict catalog");

    // Borrow `&start`: lends the value without copying or giving it away.
    let outcome = step(&start, true, &runner, &downgrading_registry());

    // What:     `match value { pattern => result, ... }` runs the arm whose pattern fits the value and binds the parts the pattern names. The compiler checks that every case is covered.
    // Why:      It separates the success and failure (or present and absent) cases explicitly, with no fall-through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { case "a": ...; case "b": ...; }  // or a type-narrowing if/else
    // ```
    match outcome {
        // Macro `assert!`: builds or prints text (or a list) from a template.
        StepOutcome::Refused(message) => assert!(message.contains("dep@1.0.1"), "{message}"),
        // Macro `panic!`: builds or prints text (or a list) from a template.
        other => panic!("the stricter policy was never applied: {other:?}"),
    }
}

/// The lockfile used by the base tests:
/// it holds the refused `dep@1.0.1`.
fn refused_lock() -> String {
    // Macro `format!`: builds or prints text (or a list) from a template.
    return format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
}

fn step_with_base(
    start: &Path,
    frozen: bool,
    runner: &dyn CargoRunner,
    registry: &FakeRegistry,
    base_text: &str,
    trust_base: &str,
) -> StepOutcome {
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // Typed binding: `text: String`.
    let text: String = base_text.to_string();
    let factory = move || -> Result<crate::install::LockBaseReader, String> {
        // What:     `.clone()` makes an independent copy of an owned value (a new `String`, `Vec`, ...), leaving the original usable.
        // Why:      The copy can be stored or moved elsewhere while the original stays in place.
        // Gotcha:   Cloning a large value copies all of it; it is not free like passing a reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // structuredClone(value)  // or [...list] / {...object}
        // ```
        // Typed binding: `held: String`.
        let held: String = text.clone();
        // What:     `Ok(value)` and `Err(error)` build the two variants of `Result<T, E>`, Rust's success-or-failure value (siblings: `Option<T>`, a value or nothing; a TS function that throws has no value form of this).
        // Why:      Failure is returned as an ordinary value, so the caller must handle or forward it; nothing is thrown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Ok(value)  is  return value;
        // // Err(error) is  throw error;   (the caller sees it as a returned value)
        // ```
        // `.clone()`: an independent owned copy.
        // Constructor `Box::new(`: an empty owned collection or a boxed value.
        return Ok(Box::new(move |_dir: &str| -> LockBaseRead {
            return LockBaseRead::Text(held.clone());
        }));
    };
    // `Some`: the present or the absent value of an `Option`.
    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    return run_install_step(&StepRequest {
        start_dir: start,
        frozen,
        offline: true,
        check_offline: true,
        now: 0,
        runner,
        registry,
        lock_base: Some(&factory),
        trust_base,
    });
}

/// Review finding (the stamp bypasses the base-revision check):
/// a pass against one base must not let a frozen call against another base skip `verify_added_since_base`.
#[test]
fn a_pass_against_one_trust_base_does_not_stand_for_another_base() {
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    let root = repository(&refused_lock());
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(root.path().join("rust-catalog.toml"), "trustPolicy = \"no-downgrade\"\ntrustLockfile = true\nminimumReleaseAge = 0\n\n[catalog]\n").expect("catalog");
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    // Typed binding: `runner: FakeCargo`.
    let runner: FakeCargo = cargo(&refused_lock());
    let start = root.path().join(CRATE_DIR);

    // Borrow `&start`: lends the value without copying or giving it away.
    let against_the_old_base = step_with_base(
        &start,
        true,
        &runner,
        &downgrading_registry(),
        &refused_lock(),
        "base-one",
    );
    // Borrow `&start`: lends the value without copying or giving it away.
    let against_a_base_without_it = step_with_base(
        &start,
        true,
        &runner,
        &downgrading_registry(),
        "",
        "base-two",
    );

    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(against_the_old_base, StepOutcome::Passed);
    // `match`: picks the arm whose pattern fits the value.
    match against_a_base_without_it {
        // Macro `assert!`: builds or prints text (or a list) from a template.
        StepOutcome::Refused(message) => assert!(message.contains("dep@1.0.1"), "{message}"),
        // Macro `panic!`: builds or prints text (or a list) from a template.
        other => panic!("the new base was never applied: {other:?}"),
    }
}

/// The same base and settings do take the fast path,
/// with no cargo call and no git:
/// the saving the stamp exists for.
#[test]
fn the_same_base_and_settings_take_the_fast_path() {
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    let root = repository(&refused_lock());
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(root.path().join("rust-catalog.toml"), "trustPolicy = \"no-downgrade\"\ntrustLockfile = true\nminimumReleaseAge = 0\n\n[catalog]\n").expect("catalog");
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    // Typed binding: `runner: FakeCargo`.
    let runner: FakeCargo = cargo(&refused_lock());
    let start = root.path().join(CRATE_DIR);
    // Borrow `&start`: lends the value without copying or giving it away.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        step_with_base(
            &start,
            true,
            &runner,
            &downgrading_registry(),
            &refused_lock(),
            "base-one"
        ),
        StepOutcome::Passed
    );
    // Typed binding: `before: usize`.
    // What:     Integer types are fixed width: `i32`/`i64` signed, `u32`/`u64` unsigned, `usize` as wide as a memory address (siblings of each other); there is no automatic widening.
    // Why:      The width matches the API the value comes from or goes to: `usize` for indexes and lengths, `i64` for milliseconds, `i32` for process exit codes, `u32` for process ids and counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: number
    // ```
    let before: usize = runner.commands.borrow().len();

    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    let again = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: true,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        // `Err(...)`: builds the success or the failure variant of a `Result`.
        // `Some`: the present or the absent value of an `Option`.
        // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
        lock_base: Some(&|| {
            return Err("git must not be started on the fast path".to_string());
        }),
        trust_base: "base-one",
    });

    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(again, StepOutcome::FastPath);
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(runner.commands.borrow().len(), before);
}

/// A fresh stamp under a new base still rechecks the policy for versions new since that base,
/// and does not spend a second `cargo metadata` call writing the stamp it already has.
/// Why:
/// The stamp already names the unchanged lockfile and manifests,
/// so rewriting it after a policy-only pass adds a scoped cargo start to every base move.
#[test]
fn a_fresh_stamp_under_a_new_base_rechecks_the_policy_without_rewriting_the_stamp() {
    let root = repository(SATISFIED);
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\ntrustLockfile = true\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR);

    assert_eq!(
        step_with_base(&start, false, &runner, &registry(), SATISFIED, "base-one"),
        StepOutcome::Passed
    );
    let metadata_calls_after_first: usize = runner
        .commands
        .borrow()
        .iter()
        .filter(|command| {
            return command.starts_with("metadata ");
        })
        .count();
    assert!(
        metadata_calls_after_first > 0,
        "the first pass did not write a stamp with cargo metadata: {:?}",
        runner.commands.borrow()
    );

    assert_eq!(
        step_with_base(&start, false, &runner, &registry(), SATISFIED, "base-two"),
        StepOutcome::Passed
    );
    let metadata_calls_after_second: usize = runner
        .commands
        .borrow()
        .iter()
        .filter(|command| {
            return command.starts_with("metadata ");
        })
        .count();
    assert_eq!(
        metadata_calls_after_second,
        metadata_calls_after_first,
        "a policy recheck under a fresh stamp started cargo metadata again: {:?}",
        runner.commands.borrow()
    );
}

/// A set-aside under a moved base rewrites the lockfile,
/// so the pass records a fresh stamp for the new lockfile text.
/// Why:
/// Without the second operand,
/// the next call does one extra full check before the stamp catches up.
#[test]
fn a_set_aside_under_a_moved_base_rewrites_the_stamp_for_the_changed_lockfile() {
    let root = repository(&refused_lock());
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\ntrustLockfile = true\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    let old_lock: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.0\"\nsource = \"{REGISTRY}\"\n"
    );
    let commands: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let runner = |cwd: &Path, args: &[String]| -> Result<CargoOutcome, String> {
        commands.borrow_mut().push(args.join(" "));
        if args.first().map(String::as_str) == Some("metadata") {
            let manifest: String = cwd.join("Cargo.toml").display().to_string();
            let body: String = format!(
                "{{\"workspace_root\":\"{}\",\"packages\":[{{\"source\":null,\"manifest_path\":\"{}\"}}]}}",
                cwd.display(),
                manifest
            );
            return Ok(CargoOutcome {
                ok: true,
                output: body.clone(),
                stdout: body,
            });
        }
        if args.first().map(String::as_str) == Some("update")
            && args.iter().any(|argument| {
                return argument == "--precise";
            })
        {
            fs::write(cwd.join("Cargo.lock"), &old_lock).map_err(|error| {
                return error.to_string();
            })?;
        }
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };
    let start = root.path().join(CRATE_DIR);

    assert_eq!(
        step_with_base(
            &start,
            false,
            &runner,
            &downgrading_registry(),
            &refused_lock(),
            "base-one"
        ),
        StepOutcome::Passed
    );
    assert_eq!(
        step_with_base(
            &start,
            false,
            &runner,
            &downgrading_registry(),
            "",
            "base-two"
        ),
        StepOutcome::Passed,
        "a set-aside under a moved base did not pass: {:?}",
        commands.borrow()
    );
    let lock: PathBuf = start.join("Cargo.lock");
    assert_eq!(
        fs::read_to_string(&lock).expect("the set-aside lock"),
        old_lock,
        "the set-aside move did not rewrite the lockfile"
    );
    assert!(
        is_fresh(&stamp_file(root.path(), CRATE_DIR), &lock),
        "the stamp was not rewritten for the set-aside lockfile: {:?}",
        commands.borrow()
    );
}

/// A local install under `trustLockfile = true` holds only the versions new since the base to the policy:
/// an entry the base already held is trusted,
/// one it did not is set aside (cargo here refuses every move,
/// so the install stops).
#[test]
fn a_local_install_under_trust_lockfile_checks_only_what_is_new_since_the_base() {
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    let root = repository(&refused_lock());
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(root.path().join("rust-catalog.toml"), "trustPolicy = \"no-downgrade\"\ntrustLockfile = true\nminimumReleaseAge = 0\n\n[catalog]\n").expect("catalog");
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    // Typed binding: `runner: FakeCargo`.
    let runner: FakeCargo = cargo(&refused_lock());
    let start = root.path().join(CRATE_DIR);

    // Borrow `&start`: lends the value without copying or giving it away.
    let trusted = step_with_base(
        &start,
        false,
        &runner,
        &downgrading_registry(),
        &refused_lock(),
        "base-one",
    );
    // Borrow `&start`: lends the value without copying or giving it away.
    let new_since_the_base = step_with_base(
        &start,
        false,
        &runner,
        &downgrading_registry(),
        "",
        "base-two",
    );

    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(trusted, StepOutcome::Passed);
    // `match`: picks the arm whose pattern fits the value.
    match new_since_the_base {
        // Macro `assert!`: builds or prints text (or a list) from a template.
        StepOutcome::Refused(message) => assert!(message.contains("dep@1.0.1"), "{message}"),
        // Macro `panic!`: builds or prints text (or a list) from a template.
        other => panic!("expected a refusal: {other:?}"),
    }
}

/// Delegated pick 3 (2026-11-03):
/// a frozen check that finds a policy refusal stops the command,
/// as pnpm's frozen install fails on a rejected lockfile entry before any fetch.
/// A stale lockfile in a frozen check stays a warning plus `--locked`.
#[test]
fn a_frozen_policy_refusal_stops_the_command_and_a_frozen_stale_lock_does_not() {
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    let root = repository(&refused_lock());
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    // Borrow `&refused_lock`: lends the value without copying or giving it away.
    // Typed binding: `runner: FakeCargo`.
    let runner: FakeCargo = cargo(&refused_lock());
    let start = root.path().join(CRATE_DIR);

    // Borrow `&start`: lends the value without copying or giving it away.
    let refused = step(&start, true, &runner, &downgrading_registry());

    // `match`: picks the arm whose pattern fits the value.
    match refused {
        // Macro `assert!`: builds or prints text (or a list) from a template.
        StepOutcome::Refused(message) => {
            assert!(message.contains("dep@1.0.1"), "{message}");
            assert!(
                !message.contains("To go back to an older release instead"),
                "a refusal with no young release must have no way back: {message}"
            );
        }
        // Macro `panic!`: builds or prints text (or a list) from a template.
        other => panic!("a frozen refusal must stop the command: {other:?}"),
    }
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(start.join("Cargo.lock"), STALE).expect("make stale");
    // Borrow `&start`: lends the value without copying or giving it away.
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(matches!(
        step(&start, true, &runner, &downgrading_registry()),
        StepOutcome::Failed(_)
    ));
}

/// Review finding (2c 1):
/// a cargo that wrote a lockfile and then failed leaves the lockfile behind.
/// The rollback must put the original back;
/// when it cannot,
/// the step must stop the command,
/// because `--locked` would build the unapproved output.
#[test]
fn a_restore_that_cannot_complete_stops_the_command_instead_of_building_the_unrestored_lockfile() {
    use std::os::unix::fs::PermissionsExt;
    if ignores_permissions() {
        return;
    }
    // Typed binding: `young: String`.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let young: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    // `.clone()`: an independent owned copy.
    let directory = start.clone();
    // `.clone()`: an independent owned copy.
    let written = young.clone();
    // A cargo that writes the new lockfile, makes the directory unwritable (so no restore can be made) and exits with an error.
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        // What:     `|a, b| body` is a closure, an anonymous function (a TS arrow function); `|_|` ignores its argument. Closures can use variables from the enclosing function.
        // Why:      Short callbacks for iterator steps, error conversion and lazy defaults stay next to where they are used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (a, b) => body
        // ```
        // What:     `.iter()` walks a collection by reference without consuming it; `.into_iter()` consumes it and yields owned items; `.cloned()`/`.copied()` turn the borrowed items into owned copies.
        // Why:      The collection stays usable after the walk and no item is copied until it must be.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const item of list) { ... }  // or list.map(...)
        // ```
        if arguments[0] == "update"
            && arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: false,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        if arguments[0] == "update" {
            // What:     `expr?` is the propagation operator: if `expr` is `Err` (or `None`) the whole function returns that failure at once, otherwise the success value is unwrapped and used.
            // Why:      A failure stops the step at its source and reaches the caller as a returned value, with no `try`/`catch` in between.
            // Gotcha:   `?` only works in a function whose own return type is a `Result` (or `Option`) of a compatible kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = await expr;   // throws to the caller on failure
            // ```
            // Closure `|error|`: an anonymous function, like a TS arrow function.
            // Borrow `&written`: lends the value without copying or giving it away.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // What:     `.map_err(f)` converts the error type of a `Result` with the function `f` and leaves a success untouched.
            // Why:      The function's own error type differs from the callee's, and `?` needs them to agree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { ... } catch (error) { throw new MyError(String(error)); }
            // ```
            fs::write(cwd.join("Cargo.lock"), &written).map_err(|error| {
                return error.to_string();
            })?;
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            // Closure `|error|`: an anonymous function, like a TS arrow function.
            // Borrow `&directory`: lends the value without copying or giving it away.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // `.map_err(...)`: converts the callee's error into this function's error type.
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).map_err(
                |error| {
                    return error.to_string();
                },
            )?;
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: false,
                output: "failed after writing".to_string(),
                stdout: String::new(),
            });
        }
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // Constructor `String::new()`: an empty owned collection or a boxed value.
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });
    // Borrow `&start`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::set_permissions(&start, fs::Permissions::from_mode(0o755))
        .expect("make the directory writable again");

    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        matches!(outcome, StepOutcome::Refused(_)),
        "the command would build the unrestored lockfile: {outcome:?}"
    );
}

/// Review finding (2c 1,
/// the restorable case):
/// the original is back and the failure is operational.
#[test]
fn a_cargo_that_wrote_a_lockfile_and_failed_has_its_output_rolled_back() {
    // Typed binding: `young: String`.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let young: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        // Closure `|argument|`: an anonymous function, like a TS arrow function.
        // Iterator step (`.iter()`/`.into_iter()`/`.cloned()`): walks the collection by reference or copies the items.
        if arguments[0] == "update"
            && arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: false,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        if arguments[0] == "update" {
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            // Closure `|error|`: an anonymous function, like a TS arrow function.
            // Borrow `&young`: lends the value without copying or giving it away.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // `.map_err(...)`: converts the callee's error into this function's error type.
            fs::write(cwd.join("Cargo.lock"), &young).map_err(|error| {
                return error.to_string();
            })?;
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: false,
                output: "failed after writing".to_string(),
                stdout: String::new(),
            });
        }
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // Constructor `String::new()`: an empty owned collection or a boxed value.
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(matches!(outcome, StepOutcome::Failed(_)), "{outcome:?}");
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    // Macro `assert_eq!`: builds or prints text (or a list) from a template.
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        STALE
    );
}

/// Review finding (2c 2,
/// end to end):
/// a lockfile from a registry other than crates.io is a refusal that stops the command,
/// not a parse problem that the shim answers with a build.
#[test]
fn a_package_from_an_unsupported_registry_stops_the_command() {
    // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
    // Typed binding: `other: String`.
    let other: String = "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.0\"\nsource = \"registry+https://registry.example.invalid/index\"\n".to_string();
    // Borrow `&other`: lends the value without copying or giving it away.
    let root = repository(&other);
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    // Borrow `&other`: lends the value without copying or giving it away.
    // Typed binding: `runner: FakeCargo`.
    let runner: FakeCargo = cargo(&other);
    let start = root.path().join(CRATE_DIR);

    // Borrow `&start`: lends the value without copying or giving it away.
    let local = step(&start, false, &runner, &registry());
    // Borrow `&start`: lends the value without copying or giving it away.
    let frozen = step(&start, true, &runner, &registry());

    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(matches!(local, StepOutcome::Refused(_)), "local: {local:?}");
    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        matches!(frozen, StepOutcome::Refused(_)),
        "frozen: {frozen:?}"
    );
}

/// Whether the process may ignore directory permissions,
/// which makes a read-only directory no obstacle.
fn ignores_permissions() -> bool {
    use std::os::unix::fs::MetadataExt;
    // Closure `|metadata|`: an anonymous function, like a TS arrow function.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    // What:     Iterator and `Option` adapters such as `.map(f)`, `.filter(f)` and `.and_then(f)` transform or select items lazily with a closure.
    // Why:      They express one step of a pipeline without an index loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.map(f).filter(g)
    // ```
    return fs::metadata("/proc/self")
        .map(|metadata| {
            return metadata.uid() == 0;
        })
        .unwrap_or(true);
}

/// Review finding (3c P1-1):
/// cargo succeeds,
/// the policy refuses what it wrote,
/// and the rollback cannot complete.
/// A policy report is a result,
/// not an error,
/// so the rollback failure must not turn it into a warn-and-run fallback.
#[test]
fn a_policy_refusal_whose_rollback_cannot_complete_stops_the_command() {
    use std::os::unix::fs::PermissionsExt;
    if ignores_permissions() {
        return;
    }
    // Typed binding: `young: String`.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let young: String = format!(
        "# refused\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    // `.clone()`: an independent owned copy.
    let directory = start.clone();
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        // Closure `|argument|`: an anonymous function, like a TS arrow function.
        // Iterator step (`.iter()`/`.into_iter()`/`.cloned()`): walks the collection by reference or copies the items.
        if arguments[0] == "update"
            && arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: false,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        // Closure `|argument|`: an anonymous function, like a TS arrow function.
        // Iterator step (`.iter()`/`.into_iter()`/`.cloned()`): walks the collection by reference or copies the items.
        if arguments[0] == "update"
            && !arguments.iter().any(|argument| {
                return argument == "--precise";
            })
        {
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            // Closure `|error|`: an anonymous function, like a TS arrow function.
            // Borrow `&young`: lends the value without copying or giving it away.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // `.map_err(...)`: converts the callee's error into this function's error type.
            fs::write(cwd.join("Cargo.lock"), &young).map_err(|error| {
                return error.to_string();
            })?;
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            // Closure `|error|`: an anonymous function, like a TS arrow function.
            // Borrow `&directory`: lends the value without copying or giving it away.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // `.map_err(...)`: converts the callee's error into this function's error type.
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).map_err(
                |error| {
                    return error.to_string();
                },
            )?;
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: true,
                output: String::new(),
                stdout: String::new(),
            });
        }
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // Constructor `String::new()`: an empty owned collection or a boxed value.
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        lock_base: None,
        trust_base: "HEAD",
    });
    // Borrow `&start`: lends the value without copying or giving it away.
    // `.unwrap_or*`: takes the value out, or the fallback when it is absent or failed.
    fs::set_permissions(&start, fs::Permissions::from_mode(0o755))
        .expect("make the directory writable again");

    // Macro `assert!`: builds or prints text (or a list) from a template.
    assert!(
        matches!(outcome, StepOutcome::Refused(_)),
        "the command would build the refused lockfile: {outcome:?}"
    );
}

/// A cargo that writes a lockfile with a refused release and succeeds,
/// then answers every other call without changing anything.
fn cargo_that_writes_a_refused_release() -> impl Fn(&Path, &[String]) -> Result<CargoOutcome, String>
{
    // Typed binding: `young: String`.
    // Macro `format!`: builds or prints text (or a list) from a template.
    let young: String = format!(
        "# refused\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    return move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        // Closure `|argument|`: an anonymous function, like a TS arrow function.
        // Iterator step (`.iter()`/`.into_iter()`/`.cloned()`): walks the collection by reference or copies the items.
        if arguments[0] == "update"
            && arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // Constructor `String::new()`: an empty owned collection or a boxed value.
            return Ok(CargoOutcome {
                ok: false,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        // Closure `|argument|`: an anonymous function, like a TS arrow function.
        // Iterator step (`.iter()`/`.into_iter()`/`.cloned()`): walks the collection by reference or copies the items.
        if arguments[0] == "update"
            && !arguments.iter().any(|argument| {
                return argument == "--precise";
            })
        {
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            // Closure `|error|`: an anonymous function, like a TS arrow function.
            // Borrow `&young`: lends the value without copying or giving it away.
            // `.to_string()`/`.to_owned()`: copies the text into a new owned `String`.
            // `.map_err(...)`: converts the callee's error into this function's error type.
            fs::write(cwd.join("Cargo.lock"), &young).map_err(|error| {
                return error.to_string();
            })?;
        }
        // `Ok(...)`: builds the success or the failure variant of a `Result`.
        // Constructor `String::new()`: an empty owned collection or a boxed value.
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };
}

/// Review finding (4c F1):
/// the policy refused the output,
/// the rollback worked,
/// and finishing the journal failed;
/// the refusal still stops the command (an operational error would let the locked fallback build the consistent,
/// refused lockfile).
#[test]
fn a_refusal_survives_a_journal_that_cannot_be_finished() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = cargo_that_writes_a_refused_release();
    crate::failpoints::arm(crate::failpoints::Point::FinishDurability);

    // `None`: the present or the absent value of an `Option`.
    // Borrow `&StepRequest`: lends the value without copying or giving it away.
    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    // Certification, second pass (A3, A4): the fault was reached, and the refusal carries both the policy diagnostic and the failure of
    // the output barrier; an earlier error that hid the mandatory failure, or a finish that was skipped, would show only one.
    assert!(
        !crate::failpoints::fires(crate::failpoints::Point::FinishDurability),
        "the output barrier of the finish was never reached"
    );
    let StepOutcome::Refused(message) = &outcome else {
        panic!("the refusal was replaced: {outcome:?}");
    };
    assert!(
        message.contains("could not be forced to disk (injected durability failure)"),
        "the failure of the output barrier is hidden behind the refusal: {message}"
    );
    assert!(
        message.contains("dep@1.0.1 has trust level"),
        "the policy diagnostic is missing: {message}"
    );
}

/// Review finding (4c,
/// regression coverage):
/// the rollback failure of the policy-refusal case,
/// provoked without permissions so that it also runs for a root user.
/// Round 6 (5c N1):
/// when the policy accepted the run but the outputs could not be forced to disk,
/// the command must not run on a lockfile that is not durable.
#[test]
fn an_accepted_run_whose_outputs_cannot_be_forced_to_disk_stops_the_command() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner: FakeCargo = cargo(SATISFIED);
    crate::failpoints::arm(crate::failpoints::Point::FinishDurability);

    let outcome = step(&start, false, &runner, &registry());

    match outcome {
        StepOutcome::Refused(message) => assert!(message.contains("disk"), "{message}"),
        other => panic!("a failed durability barrier read as {other:?}"),
    }
}

/// Round 6 (5c N1):
/// a journal that cannot be removed after its completion marker was made durable is only a warning.
#[test]
fn an_accepted_run_whose_journal_cannot_be_removed_afterwards_still_passes() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner: FakeCargo = cargo(SATISFIED);
    crate::failpoints::arm(crate::failpoints::Point::FinishCleanup);

    let outcome = step(&start, false, &runner, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Updated {
            crate_dir: CRATE_DIR.to_string(),
            added: Vec::new()
        }
    );
}

/// Round 6 (5c N1):
/// a refusal survives a failed durability barrier and the message says the barrier failed too.
#[test]
fn a_refusal_with_a_failed_durability_barrier_keeps_the_refusal_and_names_the_barrier() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = cargo_that_writes_a_refused_release();
    crate::failpoints::arm(crate::failpoints::Point::FinishDurability);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    match outcome {
        StepOutcome::Refused(message) => assert!(
            message.contains("dep@1.0.1") && message.contains("disk"),
            "{message}"
        ),
        other => panic!("the refusal was replaced: {other:?}"),
    }
}

#[test]
fn a_refusal_whose_rollback_fails_stops_the_command_without_depending_on_permissions() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let young: String = format!(
        "# refused\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let inner = cargo_that_writes_a_refused_release();
    // The runner notes that cargo wrote the refused lockfile (certification group 3): the refusal below must follow from that write.
    let wrote = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen_by_runner = std::sync::Arc::clone(&wrote);
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        let answer = inner(cwd, arguments);
        if arguments[0] == "update"
            && !arguments.iter().any(|argument| {
                return argument == "--locked" || argument == "--precise";
            })
        {
            seen_by_runner.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        return answer;
    };
    crate::failpoints::arm(crate::failpoints::Point::Restore);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    assert!(
        wrote.load(std::sync::atomic::Ordering::Relaxed),
        "cargo never wrote the refused lockfile, so the test shows nothing"
    );
    assert!(
        !crate::failpoints::fires(crate::failpoints::Point::Restore),
        "the rollback never reached the restore: an earlier refusal left the fault armed"
    );
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        young,
        "the unrestored lockfile is not the one cargo wrote"
    );
    match outcome {
        StepOutcome::Refused(message) => {
            assert!(
                message.contains("could not be put back"),
                "the refusal is not the rollback failure: {message}"
            );
            // Sixth pass, group 5: the refusal of the policy travels with the rollback failure.
            assert!(
                message.contains("The policy refused it"),
                "the policy refusal was dropped: {message}"
            );
        }
        other => panic!("the command would build the refused lockfile: {other:?}"),
    }
}

/// A cargo whose update writes the given lockfile and leaves a process that could not be stopped.
struct CargoThatLeavesWriters {
    /// The lockfile text its update writes.
    after: String,
}

/// How the fake runs.
impl CargoRunner for CargoThatLeavesWriters {
    /// What:
    /// `fn run(&self, cwd, args)` writes the lockfile on `update` and reports that its descendants could not be stopped.
    /// Why:
    /// The command must stop when writers may remain,
    /// whatever the policy says about the bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(cwd: string, args: string[]): CargoOutcome
    /// ```
    fn run(
        &self,
        cwd: &Path,
        args: &[String],
    ) -> Result<CargoOutcome, String> {
        if args[0] == "update"
            && !args.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            fs::write(cwd.join("Cargo.lock"), &self.after).map_err(|error| {
                return error.to_string();
            })?;
            crate::bounded_run::mark_scope_lost_for_test();
            return Ok(CargoOutcome {
                ok: true,
                output: String::new(),
                stdout: String::new(),
            });
        }
        return cargo(&self.after).run(cwd, args);
    }
}

/// Round 6 (5c N2):
/// when a descendant of cargo could not be stopped,
/// the lockfiles are neither rolled back nor accepted,
/// the journal is kept,
/// and the command does not run.
#[test]
fn a_run_whose_descendants_could_not_be_stopped_stops_the_command_and_keeps_the_journal() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = CargoThatLeavesWriters {
        after: SATISFIED.to_string(),
    };

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    match outcome {
        StepOutcome::Refused(message) => assert!(
            message.contains("may still") && message.contains("journal"),
            "{message}"
        ),
        other => panic!("a run with writers that may remain read as {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        SATISFIED,
        "the lockfile was rolled back under a writer that may still write it"
    );
    let journals = crate::journal_support::journal_dirs(root.path());
    assert_eq!(journals.len(), 1, "the journal was not kept: {journals:?}");
    // Kept unfinished (fifth certification pass): a journal that was marked done would be read by the next recovery as a completed
    // transaction although writers may remain.
    assert!(
        !journals[0].to_string_lossy().ends_with(".done"),
        "the journal was marked done under writers that may remain: {journals:?}"
    );
}

/// Round 7 (6c R1):
/// cargo failed (an operational error) and the mandatory durability barrier failed too:
/// the command stops,
/// because an operational error alone lets the shim run the command again with `--locked`.
#[test]
fn an_operational_error_with_a_failed_durability_barrier_stops_the_command_and_keeps_both_diagnostics()
 {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = |_cwd: &Path, _arguments: &[String]| -> Result<CargoOutcome, String> {
        return Ok(CargoOutcome {
            ok: false,
            output: "cargo broke".to_string(),
            stdout: String::new(),
        });
    };
    crate::failpoints::arm(crate::failpoints::Point::FinishDurability);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    match outcome {
        StepOutcome::Refused(message) => assert!(
            message.contains("disk") && message.contains("cargo broke"),
            "{message}"
        ),
        other => panic!(
            "an operational error hid a failed barrier and the shim would fall back: {other:?}"
        ),
    }
}

/// Round 7 (6b2 5):
/// a completion marker that could not be published is not a cleanup problem:
/// a later recovery would still see an active journal and could judge the run again.
/// Acceptance rows A3,
/// A4 (certification group 3):
/// an operational error of cargo together with each failure of the completion
/// (the injected completion failure,
/// the real rename of the marker,
/// the real sync of its parent) stops the command and keeps both diagnostics:
/// the step is refused,
/// which does not let the shim run the command again with `--locked`,
/// and it is not reported as an ordinary failure that would.
/// Each fault must have been consumed.
#[test]
fn an_operational_error_with_each_failed_completion_stage_stops_the_command_and_keeps_both_diagnostics()
 {
    for fault in [
        crate::failpoints::Point::FinishCompletion,
        crate::failpoints::Point::CompletionRename,
        crate::failpoints::Point::CompletionSync,
    ] {
        let root = repository(STALE);
        let start = root.path().join(CRATE_DIR);
        let runner = |_cwd: &Path, _arguments: &[String]| -> Result<CargoOutcome, String> {
            return Ok(CargoOutcome {
                ok: false,
                output: "cargo broke".to_string(),
                stdout: String::new(),
            });
        };
        crate::failpoints::arm(fault);

        let outcome = run_install_step(&StepRequest {
            start_dir: &start,
            frozen: false,
            offline: true,
            check_offline: true,
            now: 0,
            runner: &runner,
            registry: &registry(),
            lock_base: None,
            trust_base: "HEAD",
        });

        assert!(
            !crate::failpoints::fires(fault),
            "{fault:?}: the completion fault was never reached, so the operational error stood alone"
        );
        match outcome {
            StepOutcome::Refused(message) => assert!(
                message.contains("cargo broke") && message.contains("completion"),
                "{fault:?}: {message}"
            ),
            other => panic!(
                "{fault:?}: an operational error hid a failed completion and the shim would fall back: {other:?}"
            ),
        }
    }
}

#[test]
fn a_completion_marker_that_cannot_be_published_stops_the_command() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner: FakeCargo = cargo(SATISFIED);
    crate::failpoints::arm(crate::failpoints::Point::FinishCompletion);

    let outcome = step(&start, false, &runner, &registry());

    match outcome {
        StepOutcome::Refused(message) => assert!(message.contains("completion"), "{message}"),
        other => panic!("a failed completion marker read as {other:?}"),
    }
}

/// Round 7 (6b2 5):
/// the cleanup failure point is after the durable marker:
/// the journal is already named `.done` when the removal fails.
#[test]
fn the_cleanup_failure_happens_after_the_completion_marker_was_published() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner: FakeCargo = cargo(SATISFIED);
    crate::failpoints::arm(crate::failpoints::Point::FinishCleanup);

    let outcome = step(&start, false, &runner, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Updated {
            crate_dir: CRATE_DIR.to_string(),
            added: Vec::new()
        }
    );
    let journals = crate::journal_support::journal_dirs(root.path());
    assert!(
        journals.iter().any(|journal| {
            return journal.to_string_lossy().ends_with(".done");
        }),
        "no completion marker at the point of the cleanup failure: {journals:?}"
    );
}

/// Acceptance row A3,
/// A4 (the actual completion rename):
/// an accepted run whose completion rename fails stops the command.
#[test]
fn an_accepted_run_whose_completion_rename_fails_stops_the_command() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner: FakeCargo = cargo(SATISFIED);
    crate::failpoints::arm(crate::failpoints::Point::CompletionRename);

    let outcome = step(&start, false, &runner, &registry());

    match outcome {
        StepOutcome::Refused(message) => assert!(message.contains("completion"), "{message}"),
        other => panic!("a failed completion rename read as {other:?}"),
    }
}

/// Acceptance row A3,
/// A4 (the actual completion-parent sync):
/// an accepted run whose sync of the marker's directory fails stops the command.
#[test]
fn an_accepted_run_whose_completion_directory_sync_fails_stops_the_command() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner: FakeCargo = cargo(SATISFIED);
    crate::failpoints::arm(crate::failpoints::Point::CompletionSync);

    let outcome = step(&start, false, &runner, &registry());

    match outcome {
        StepOutcome::Refused(message) => assert!(message.contains("completion"), "{message}"),
        other => panic!("a failed completion directory sync read as {other:?}"),
    }
}

/// Acceptance row A3 (refused outcome):
/// a refusal survives a failed completion marker and the message names the marker too.
#[test]
fn a_refusal_survives_a_failed_completion_marker_and_names_it() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = cargo_that_writes_a_refused_release();
    crate::failpoints::arm(crate::failpoints::Point::CompletionRename);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    match outcome {
        StepOutcome::Refused(message) => assert!(
            message.contains("dep@1.0.1") && message.contains("completion"),
            "{message}"
        ),
        other => panic!("the refusal was replaced: {other:?}"),
    }
}

/// Acceptance row A3 (refused outcome,
/// sixth pass group 5):
/// a refusal survives a failed sync of the completion marker's directory,
/// and the message names both the policy refusal and the completion barrier.
/// The rename itself succeeds,
/// so the failure is the parent barrier that makes the marker durable,
/// not the rename the other refusal test covers.
#[test]
fn a_refusal_survives_a_failed_completion_directory_sync_and_names_it() {
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let runner = cargo_that_writes_a_refused_release();
    crate::failpoints::arm(crate::failpoints::Point::CompletionSync);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &downgrading_registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    assert!(
        !crate::failpoints::fires(crate::failpoints::Point::CompletionSync),
        "the completion directory sync was never reached"
    );
    match outcome {
        StepOutcome::Refused(message) => assert!(
            message.contains("dep@1.0.1") && message.contains("completion"),
            "the refusal or the barrier is missing: {message}"
        ),
        other => panic!("the refusal was replaced: {other:?}"),
    }
}

/// Acceptance row R3:
/// cargo failed after writing a lockfile and the rollback fails too:
/// the step stops the command (so the `--locked` fallback never builds the unrestored lockfile),
/// without depending on permissions.
#[test]
fn a_cargo_failure_followed_by_a_failed_rollback_stops_the_command_instead_of_falling_back() {
    let young: String = format!(
        "# satisfied\nversion = 4\n\n[[package]]\nname = \"dep\"\nversion = \"1.0.1\"\nsource = \"{REGISTRY}\"\n"
    );
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let unlocked_update_ran = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen_by_runner = std::sync::Arc::clone(&unlocked_update_ran);
    let written = young.clone();
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        if arguments[0] == "update"
            && arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            return Ok(CargoOutcome {
                ok: false,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        if arguments[0] == "update" {
            fs::write(cwd.join("Cargo.lock"), &written).map_err(|error| {
                return error.to_string();
            })?;
            seen_by_runner.store(true, std::sync::atomic::Ordering::Relaxed);
            return Ok(CargoOutcome {
                ok: false,
                output: "failed after writing".to_string(),
                stdout: String::new(),
            });
        }
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };
    crate::failpoints::arm(crate::failpoints::Point::Restore);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    // Both faults were reached: cargo failed after it wrote the lockfile, and the restore fault was consumed by the rollback.
    assert!(
        unlocked_update_ran.load(std::sync::atomic::Ordering::Relaxed),
        "cargo never wrote the lockfile, so the test shows nothing"
    );
    assert!(
        !crate::failpoints::fires(crate::failpoints::Point::Restore),
        "the rollback never reached the restore"
    );
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        young,
        "the unrestored lockfile is not the one cargo wrote"
    );
    match outcome {
        StepOutcome::Refused(message) => {
            assert!(
                message.contains("could not be put back"),
                "the refusal is not the rollback failure: {message}"
            );
            // Sixth pass, group 5: what cargo itself reported before the rollback failed is not dropped.
            assert!(
                message.contains("failed after writing"),
                "the original failure of cargo was dropped: {message}"
            );
        }
        other => panic!("the command would fall back onto the unrestored lockfile: {other:?}"),
    }
}

/// Acceptance row A2,
/// R4 (joined,
/// 7a F3):
/// a real run through the bounded runner that cannot show its scope empty,
/// as cargo's update inside the install step:
/// the step stops,
/// the lockfile cargo wrote is neither rolled back nor accepted,
/// the journal is kept,
/// and nothing runs after it (the user's command is not started).
#[test]
fn a_real_run_that_cannot_show_quiescence_stops_the_install_with_the_lockfile_kept_and_nothing_after_it()
 {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let ready = root.path().join("writer-ready");
    let calls: std::sync::Arc<std::sync::Mutex<Vec<String>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::clone(&calls);
    let script: String = format!(
        "printf '# satisfied\\nversion = 4\\n' > Cargo.lock; setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & n=0; while [ ! -e {ready} ] && [ $n -lt {looks} ]; do sleep 0.02; n=$((n+1)); done; cat /proc/self/cgroup > {ready}.group; : > {ready}.seen; exit 0",
        ready = ready.display(),
        // The writer makes the gate; where it fails to, the loop gives up instead of polling for ever (issue 6576).
        looks = crate::cgroup_test_support::gate_looks(std::time::Duration::from_millis(20))
    );
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        seen.lock().expect("the call log").push(arguments.join(" "));
        if arguments[0] == "update"
            && arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            return Ok(CargoOutcome {
                ok: false,
                output: "needs update".to_string(),
                stdout: String::new(),
            });
        }
        if arguments[0] == "update" {
            crate::failpoints::arm(crate::failpoints::Point::ContainmentStopStuck);
            let bound = crate::bounded_run::Bound {
                limit: std::time::Duration::from_secs(30),
                what: "cargo".to_string(),
                rerun: "cargo".to_string(),
            };
            let mut command = std::process::Command::new("sh");
            command.current_dir(cwd).args(["-c", &script]);
            return match crate::bounded_run::output_within(&mut command, None, &bound) {
                Ok(_) => Ok(CargoOutcome {
                    ok: true,
                    output: String::new(),
                    stdout: String::new(),
                }),
                Err(error) => Err(error.to_string()),
            };
        }
        return Ok(CargoOutcome {
            ok: true,
            output: String::new(),
            stdout: String::new(),
        });
    };

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    let journals = crate::journal_support::journal_dirs(root.path());
    let scope_path = journals.first().map(|journal| {
        return crate::cgroup_test_support::scope_directory_of(
            &journal.join("groups").display().to_string(),
        );
    });
    if let Some(scope) = &scope_path {
        let _ = fs::write(scope.join("cgroup.kill"), "1");
    }
    // Sixth certification pass: the armed fault was consumed by the stop of this run, the writer was ready before the payload ended, and
    // the payload ran in the very scope the journal recorded (not merely a scope that was planned).
    assert!(
        !crate::failpoints::fires(crate::failpoints::Point::ContainmentStopStuck),
        "the stop fault was never reached, so the refusal has another cause"
    );
    assert!(
        root.path().join("writer-ready.seen").exists(),
        "the payload ended without having seen the writer ready"
    );
    crate::cgroup_test_support::assert_ran_in_recorded_scope(
        &journals[0].join("groups").display().to_string(),
        &fs::read_to_string(root.path().join("writer-ready.group")).expect("the payload's group"),
        &crate::cgroup_test_support::wrapper_group(),
    );
    match outcome {
        StepOutcome::Refused(message) => assert!(
            message.contains("may still") && message.contains("journal"),
            "{message}"
        ),
        other => panic!("a run that could not show quiescence read as {other:?}"),
    }
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        SATISFIED,
        "the lockfile cargo wrote was rolled back or replaced"
    );
    assert_eq!(journals.len(), 1, "the journal was not kept: {journals:?}");
    assert!(
        !journals[0].to_string_lossy().ends_with(".done"),
        "the journal was marked done although the run could not show quiescence: {journals:?}"
    );
    let log: Vec<String> = calls.lock().expect("the call log").clone();
    assert!(
        log.last().is_some_and(|last| {
            return last.starts_with("update") && !last.contains("--locked");
        }),
        "something ran after the run that could not be stopped: {log:?}"
    );
}

/// Acceptance row V5 (certification,
/// second pass):
/// the caller of a recovery stops when a mandatory phase of finishing the recovered
/// journal fails and goes on after a cleanup-only failure.
/// An earlier run's journal is planted,
/// a fault is armed for one phase of its finish,
/// and the continuation sentinel is the cargo the command would run:
/// the output barrier,
/// the completion rename and the sync of the marker's directory stop the command before any cargo call,
/// with the failure named;
/// a removal that fails after the marker only warns and the command runs its cargo.
#[test]
fn a_recovery_that_cannot_finish_its_journal_stops_the_command_but_a_failed_cleanup_does_not() {
    use crate::failpoints::{
        Point,
        arm,
        fires,
    };
    // (fault, the command must stop)
    for (fault, stops) in [
        (Point::RecoverDurability, true),
        (Point::CompletionRename, true),
        (Point::CompletionSync, true),
        (Point::FinishCleanup, false),
    ] {
        let root = repository(STALE);
        let start = root.path().join(CRATE_DIR);
        let _journal = crate::journal_support::plant(
            root.path(),
            &[crate::crates::LockSnapshot {
                crate_dir: CRATE_DIR.to_string(),
                source: STALE.to_string(),
            }],
            &[],
        );
        let runner: FakeCargo = cargo(SATISFIED);
        arm(fault);

        let outcome = step(&start, false, &runner, &registry());

        assert!(!fires(fault), "{fault:?}: the fault was never reached");
        if stops {
            match &outcome {
                StepOutcome::Refused(message) => assert!(
                    message.contains("recovery of an earlier run could not finish its journal"),
                    "{fault:?}: {message}"
                ),
                other => panic!(
                    "{fault:?}: a recovery that could not finish its journal read as {other:?}"
                ),
            }
            assert!(
                runner.commands.borrow().is_empty(),
                "{fault:?}: the command went on to cargo after a mandatory failure: {:?}",
                runner.commands.borrow()
            );
        } else {
            assert!(
                !runner.commands.borrow().is_empty(),
                "{fault:?}: a cleanup-only failure stopped the command"
            );
            assert!(
                !matches!(&outcome, StepOutcome::Refused(message) if message.contains("recovery of an earlier run")),
                "{fault:?}: {outcome:?}"
            );
        }
    }
}

/// Acceptance row K1 (certification,
/// second pass):
/// the warning about kept files is emitted by the command on every completed run past the count,
/// with the count,
/// the combined size and the folder,
/// and the completed runs delete none of the kept files.
/// The central folder and the lockfile's directory are both populated;
/// each run is a stale lockfile that the step updates and finishes,
/// and the inventory is taken by the test from the directories before and after each run.
#[test]
fn the_command_warns_on_every_completed_run_past_the_count_and_deletes_no_kept_file() {
    use crate::journal::{
        KEPT_FILES_WARNING_COUNT,
        QUARANTINE_DIR,
    };
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let central = root.path().join(QUARANTINE_DIR);
    fs::create_dir_all(&central).expect("the central folder");
    for index in 0..KEPT_FILES_WARNING_COUNT {
        fs::write(
            central.join(format!("Cargo.lock.displaced.{index}")),
            "kept",
        )
        .expect("a central kept file");
    }
    fs::write(start.join("Cargo.lock.refused"), "refused text")
        .expect("a kept copy beside the lockfile");
    fs::write(start.join(".Cargo.lock.shadow-abc.tmp"), "stranded").expect("a stranded temporary");
    // The kept files of the case: the central folder and the beside-target names, as the test lists them.
    let inventory = || -> Vec<(std::path::PathBuf, u64)> {
        let beside = |name: &str| -> bool {
            return name.starts_with("Cargo.lock.displaced")
                || name.starts_with("Cargo.lock.refused")
                || (name.starts_with(".Cargo.lock.shadow-") && name.ends_with(".tmp"));
        };
        let mut found: Vec<(std::path::PathBuf, u64)> = Vec::new();
        for directory in [&central, &start] {
            for entry in fs::read_dir(directory).expect("lists").flatten() {
                let name: String = entry.file_name().to_string_lossy().into_owned();
                if directory == &central || beside(&name) {
                    found.push((entry.path(), entry.metadata().expect("size").len()));
                }
            }
        }
        found.sort();
        return found;
    };

    for run in 0..3 {
        fs::write(start.join("Cargo.lock"), STALE).expect("a stale lockfile for this run");
        let before = inventory();
        let _ = crate::bounded_run::take_trace_for_test();
        let runner: FakeCargo = cargo(SATISFIED);

        let outcome = step(&start, false, &runner, &registry());

        assert!(
            matches!(outcome, StepOutcome::Updated { .. }),
            "run {run}: {outcome:?}"
        );
        let emitted: Vec<String> = crate::bounded_run::take_trace_for_test()
            .into_iter()
            .filter(|event| {
                return event.starts_with("kept notice ");
            })
            .collect();
        assert_eq!(
            emitted.len(),
            1,
            "run {run}: the warning was not emitted exactly once: {emitted:?}"
        );
        let bytes: u64 = before
            .iter()
            .map(|(_, size)| {
                return *size;
            })
            .sum();
        assert!(
            emitted[0].contains(&format!("{} files, {bytes} bytes in all", before.len()))
                && emitted[0].contains(&central.display().to_string()),
            "run {run}: {}",
            emitted[0]
        );
        // The completed run deleted none of the files that were kept before it.
        let after = inventory();
        for (path, _size) in &before {
            assert!(
                after.iter().any(|(kept, _)| {
                    return kept == path;
                }),
                "run {run}: the completed run deleted the kept file {}",
                path.display()
            );
        }
    }
}

/// Acceptance rows V5 and A3 (certification,
/// third pass):
/// a journal that is already marked done still has its completion barrier,
/// and a recovery whose barrier fails on it stops the command before cargo;
/// a failed removal of it only warns.
/// The `.done` journal is made by a recovery whose marker sync fails (the marker is renamed,
/// the sync is not made),
/// then a later command finds it and its barrier fails again.
#[test]
fn a_done_journal_whose_completion_barrier_fails_stops_the_command_but_a_failed_removal_does_not() {
    use crate::failpoints::{
        Point,
        arm,
        fires,
    };
    // (fault on the second command, the command must stop)
    for (fault, stops) in [(Point::CompletionSync, true), (Point::FinishCleanup, false)] {
        let root = repository(STALE);
        let start = root.path().join(CRATE_DIR);
        let journal = crate::journal_support::plant(
            root.path(),
            &[crate::crates::LockSnapshot {
                crate_dir: CRATE_DIR.to_string(),
                source: STALE.to_string(),
            }],
            &[],
        );
        // First command: its recovery renames the journal to `.done` and its marker sync fails, so the command stops and the journal stays `.done`.
        arm(Point::CompletionSync);
        let first_runner: FakeCargo = cargo(SATISFIED);
        let first = step(&start, false, &first_runner, &registry());
        assert!(
            matches!(first, StepOutcome::Refused(_)),
            "{fault:?}: the first command should have stopped: {first:?}"
        );
        assert!(!fires(Point::CompletionSync));
        assert!(
            crate::journal_support::journal_dirs(root.path())
                .iter()
                .all(|dir| {
                    return dir.to_string_lossy().ends_with(".done");
                }),
            "{fault:?}: the journal is not marked done: {journal:?}"
        );

        // Second command: the `.done` journal is found and its barrier (or removal) fails.
        arm(fault);
        let runner: FakeCargo = cargo(SATISFIED);
        let outcome = step(&start, false, &runner, &registry());

        assert!(!fires(fault), "{fault:?}: the fault was never reached");
        if stops {
            match &outcome {
                StepOutcome::Refused(message) => assert!(
                    message.contains("recovery of an earlier run could not finish its journal"),
                    "{fault:?}: {message}"
                ),
                other => panic!(
                    "{fault:?}: a failed completion barrier of a done journal read as {other:?}"
                ),
            }
            assert!(
                runner.commands.borrow().is_empty(),
                "{fault:?}: the command went on to cargo: {:?}",
                runner.commands.borrow()
            );
            assert_eq!(
                crate::journal_support::journal_dirs(root.path()).len(),
                1,
                "{fault:?}: the journal was not kept"
            );
        } else {
            assert!(
                !runner.commands.borrow().is_empty(),
                "{fault:?}: a failed removal stopped the command"
            );
        }
    }
}

/// Acceptance row K1 (fifth certification pass):
/// on a completed run the command warns exactly when the kept files counted at its start are past the count:
/// nothing below it,
/// nothing at it,
/// a warning one past it.
/// Each case is its own repository and one completed run;
/// the count is the files kept in the central folder plus the two kept beside the lockfile.
#[test]
fn a_completed_run_warns_exactly_past_the_count_and_not_at_or_below_it() {
    use crate::journal::{
        KEPT_FILES_WARNING_COUNT,
        QUARANTINE_DIR,
    };
    let beside: usize = 2;
    for kept in [
        KEPT_FILES_WARNING_COUNT - 1,
        KEPT_FILES_WARNING_COUNT,
        KEPT_FILES_WARNING_COUNT + 1,
    ] {
        let root = repository(STALE);
        let start = root.path().join(CRATE_DIR);
        let central = root.path().join(QUARANTINE_DIR);
        fs::create_dir_all(&central).expect("the central folder");
        for index in 0..(kept - beside) {
            fs::write(
                central.join(format!("Cargo.lock.displaced.{index}")),
                "kept",
            )
            .expect("a central kept file");
        }
        fs::write(start.join("Cargo.lock.refused"), "refused text")
            .expect("a kept copy beside the lockfile");
        fs::write(start.join(".Cargo.lock.shadow-abc.tmp"), "stranded")
            .expect("a stranded temporary");
        let _ = crate::bounded_run::take_trace_for_test();
        let runner: FakeCargo = cargo(SATISFIED);

        let outcome = step(&start, false, &runner, &registry());

        assert!(
            matches!(outcome, StepOutcome::Updated { .. }),
            "{kept} kept files: {outcome:?}"
        );
        let emitted: usize = crate::bounded_run::take_trace_for_test()
            .into_iter()
            .filter(|event| {
                return event.starts_with("kept notice ");
            })
            .count();
        assert_eq!(
            emitted,
            usize::from(kept > KEPT_FILES_WARNING_COUNT),
            "{kept} kept files (count {KEPT_FILES_WARNING_COUNT}): the warning was {emitted} times"
        );
    }
}

/// Issue 6528:
/// the refusal of a run that could not be settled says how long the stop waited,
/// says what it was waiting for,
/// and names the member that was still there.
/// The run is a real bounded run whose stop reports that a member could not be stopped
/// (`Point::ContainmentStopStuck`),
/// the member is a real writer the payload left in the scope,
/// and its process id is read from the scope the journal recorded.
#[test]
fn a_refusal_of_a_run_left_with_a_live_member_says_how_long_the_stop_waited_and_names_it() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let ready: std::path::PathBuf = root.path().join("writer-ready");
    let script: String = format!(
        "printf '# satisfied\\nversion = 4\\n' > Cargo.lock; setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 600' & while [ ! -e {ready} ]; do sleep 0.02; done; exit 0",
        ready = ready.display()
    );
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        if arguments[0] == "update"
            && !arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            crate::failpoints::arm(crate::failpoints::Point::ContainmentStopStuck);
            let bound = crate::bounded_run::Bound {
                limit: std::time::Duration::from_secs(30),
                what: "cargo".to_string(),
                rerun: "cargo".to_string(),
            };
            let mut command = std::process::Command::new("sh");
            command.current_dir(cwd).args(["-c", &script]);
            return match crate::bounded_run::output_within(&mut command, None, &bound) {
                Ok(_) => Ok(CargoOutcome {
                    ok: true,
                    output: String::new(),
                    stdout: String::new(),
                }),
                Err(error) => Err(error.to_string()),
            };
        }
        return cargo(SATISFIED).run(cwd, arguments);
    };

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    let journals = crate::journal_support::journal_dirs(root.path());
    let groups: String = journals
        .first()
        .expect("the journal was not kept")
        .join("groups")
        .display()
        .to_string();
    let scope: std::path::PathBuf = crate::cgroup_test_support::scope_directory_of(&groups);
    let listed: String = fs::read_to_string(scope.join("cgroup.procs")).unwrap_or_default();
    let _ = fs::write(scope.join("cgroup.kill"), "1");
    // The member the stop was waiting for: the one the payload left, alive in the scope of the run.
    let member: String = listed
        .lines()
        .map(str::trim)
        .find(|line| {
            return !line.is_empty();
        })
        .expect("no member was left in the scope, so the test shows nothing")
        .to_string();
    let message: String = match outcome {
        StepOutcome::Refused(message) => message,
        other => panic!("a run that could not be settled read as {other:?}"),
    };
    assert!(
        message.contains("could not be stopped, so it may still write the lockfiles"),
        "the refusal is not the not-quiescent one: {message}"
    );
    assert!(
        message.contains("waited"),
        "the refusal does not say how long the stop waited: {message}"
    );
    assert!(
        message.contains(&member),
        "the refusal does not name the member that was left ({member}): {message}"
    );
    // The refusal says which runs settle the journal it kept and which leave it, in one sentence both refusals carry
    // (`refusal_journal_next_runs_tests` holds every kind measured at a real refusal).
    assert!(
        message.contains(crate::journal_recover::KEPT_JOURNAL),
        "the refusal does not carry the one sentence about the kept journal: {message}"
    );
    assert!(
        !message.contains("and the command was not run"),
        "the refusal says the command was not run, and the line the shim prints after it says so again: {message}"
    );
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        SATISFIED,
        "the lockfile cargo wrote was rolled back or accepted"
    );
    assert_eq!(journals.len(), 1, "the journal was not kept: {journals:?}");
}

/// Issue 6528:
/// what the next run does with the journal a run that could not be settled kept.
/// A real bounded run leaves a writer in its scope and cannot show it stopped,
/// so the install step refuses and keeps the journal with the lockfile cargo wrote.
/// The writer ends by itself,
/// and a second install step of the same workspace finishes that journal:
/// the leftover lockfile passes the policy,
/// so it is kept,
/// the journal is removed,
/// and the second run goes on to its own check and passes.
#[test]
fn the_next_run_settles_the_journal_of_a_run_that_could_not_be_settled() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let root = repository(STALE);
    let start = root.path().join(CRATE_DIR);
    let ready: std::path::PathBuf = root.path().join("writer-ready");
    let script: String = format!(
        "printf '# satisfied\\nversion = 4\\n' > Cargo.lock; setsid sh -c 'exec </dev/null >/dev/null 2>&1; : > {ready}; exec sleep 2' & while [ ! -e {ready} ]; do sleep 0.02; done; exit 0",
        ready = ready.display()
    );
    let runner = move |cwd: &Path, arguments: &[String]| -> Result<CargoOutcome, String> {
        if arguments[0] == "update"
            && !arguments.iter().any(|argument| {
                return argument == "--locked";
            })
        {
            // The stop reports a member it could not stop at once and kills nothing, so the writer ends on its own.
            crate::failpoints::arm(crate::failpoints::Point::ContainmentStopStuck);
            let bound = crate::bounded_run::Bound {
                limit: std::time::Duration::from_secs(30),
                what: "cargo".to_string(),
                rerun: "cargo".to_string(),
            };
            let mut command = std::process::Command::new("sh");
            command.current_dir(cwd).args(["-c", &script]);
            return match crate::bounded_run::output_within(&mut command, None, &bound) {
                Ok(_) => Ok(CargoOutcome {
                    ok: true,
                    output: String::new(),
                    stdout: String::new(),
                }),
                Err(error) => Err(error.to_string()),
            };
        }
        return cargo(SATISFIED).run(cwd, arguments);
    };

    let first = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: true,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    let kept = crate::journal_support::journal_dirs(root.path());
    assert!(
        matches!(first, StepOutcome::Refused(_)),
        "the first run was not refused: {first:?}"
    );
    assert_eq!(kept.len(), 1, "the journal was not kept: {kept:?}");
    let groups: String = kept[0].join("groups").display().to_string();
    let scope: std::path::PathBuf = crate::cgroup_test_support::scope_directory_of(&groups);
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        SATISFIED,
        "the lockfile cargo wrote was rolled back or accepted"
    );
    // The writer ends by itself; the scope is empty (or gone) before the next run asks about it.
    crate::cgroup_test_support::wait_until("the writer's end", &|| {
        return !scope.exists()
            || fs::read_to_string(scope.join("cgroup.events")).is_ok_and(|text| {
                return text.contains("populated 0");
            });
    });

    let second: FakeCargo = cargo(SATISFIED);
    let outcome = step(&start, false, &second, &registry());

    assert_eq!(
        outcome,
        StepOutcome::Passed,
        "the second run did not go on after settling the journal"
    );
    assert!(
        crate::journal_support::journal_dirs(root.path()).is_empty(),
        "the settled journal was left behind: {:?}",
        crate::journal_support::journal_dirs(root.path())
    );
    assert_eq!(
        fs::read_to_string(start.join("Cargo.lock")).expect("lock"),
        SATISFIED,
        "the next run changed the leftover lockfile it kept"
    );
}

/// What:
/// A satisfied lockfile with a full cache costs no extra cargo call:
/// one online check and one offline metadata call.
/// Why:
/// Fetching missing sources through the check must not add a cargo invocation to a warm build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a satisfied lockfile costs one check and one metadata call', () => { ... })
/// ```
#[test]
fn a_satisfied_lockfile_costs_one_check_and_one_metadata_call() {
    let root = repository(SATISFIED);
    let runner: FakeCargo = cargo(SATISFIED);
    let start = root.path().join(CRATE_DIR);

    let outcome = run_install_step(&StepRequest {
        start_dir: &start,
        frozen: false,
        offline: true,
        check_offline: false,
        now: 0,
        runner: &runner,
        registry: &registry(),
        lock_base: None,
        trust_base: "HEAD",
    });

    assert_eq!(outcome, StepOutcome::Passed);
    assert_eq!(
        *runner.commands.borrow(),
        vec![
            "update --workspace --locked".to_string(),
            "metadata --locked --offline --format-version 1".to_string(),
        ]
    );
}

/// A satisfied lockfile holding the given young packages.
fn young_lock(packages: &[(&str, &str)]) -> String {
    let mut text: String = "# satisfied\nversion = 4\n".to_string();
    for (name, version) in packages {
        text.push_str(&format!(
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{REGISTRY}\"\n"
        ));
    }
    return text;
}

/// A registry where every named crate has a mature 1.0.0 and a young 1.0.1.
fn young_registry(names: &[&str]) -> FakeRegistry {
    let mut histories: BTreeMap<String, Vec<VersionRecord>> = BTreeMap::new();
    for name in names {
        histories.insert(
            (*name).to_string(),
            vec![
                VersionRecord {
                    num: "1.0.0".to_string(),
                    created_at: "2026-10-01T00:00:00Z".to_string(),
                    publisher_id: String::new(),
                    trustpub_repository: "o/r".to_string(),
                    repository: String::new(),
                },
                VersionRecord {
                    num: "1.0.1".to_string(),
                    created_at: "2026-10-29T09:00:00Z".to_string(),
                    publisher_id: String::new(),
                    trustpub_repository: "o/r".to_string(),
                    repository: String::new(),
                },
            ],
        );
    }
    return FakeRegistry {
        histories,
    };
}

/// A refusal over young releases counts the findings alone and prints the way back once without a bullet.
fn refusal_over_young_releases(
    packages: &[(&str, &str)],
    names: &[&str],
) -> String {
    let lock: String = young_lock(packages);
    let root = repository(&lock);
    fs::write(
        root.path().join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 1440\n\n[catalog]\n",
    )
    .expect("catalog");
    let runner: FakeCargo = cargo(&lock);
    let registry: FakeRegistry = young_registry(names);
    let start = root.path().join(CRATE_DIR);

    let outcome = step(&start, true, &runner, &registry);
    return match outcome {
        StepOutcome::Refused(message) => message,
        other => panic!("expected a refusal: {other:?}"),
    };
}

/// One young release is one finding:
/// the way back follows it once,
/// without a finding bullet,
/// as two lines together.
#[test]
fn a_refusal_with_one_young_release_counts_one_finding_and_prints_the_way_back_after_it() {
    let message: String = refusal_over_young_releases(&[("dep", "1.0.1")], &["dep"]);
    let lines: Vec<&str> = message.lines().collect();

    assert_eq!(
        lines[0], "Install refused; no Cargo.lock was left changed: 1 finding(s).",
        "{message}"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|line| {
                return line.starts_with("- ");
            })
            .count(),
        1,
        "{message}"
    );
    assert_eq!(
        message
            .matches("To go back to an older release instead")
            .count(),
        1,
        "{message}"
    );
    assert!(!message.contains("- To go back"), "{message}");
    let advice_index: usize = lines
        .iter()
        .position(|line| {
            return line.starts_with("To go back to an older release instead");
        })
        .expect("the way back");
    assert!(
        lines[advice_index - 1].starts_with("- dep@1.0.1"),
        "the way back must stand after the findings: {message}"
    );
    assert!(
        lines[advice_index + 1].starts_with("<commit>:"),
        "the two way-back lines must stay together: {message}"
    );
}

/// Several young releases are several findings:
/// the count leaves out the way back,
/// which is printed once after them.
#[test]
fn a_refusal_with_several_young_releases_counts_only_the_findings() {
    let message: String =
        refusal_over_young_releases(&[("dep", "1.0.1"), ("other", "1.0.1")], &["dep", "other"]);
    let lines: Vec<&str> = message.lines().collect();

    assert_eq!(
        lines[0], "Install refused; no Cargo.lock was left changed: 2 finding(s).",
        "{message}"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|line| {
                return line.starts_with("- ");
            })
            .count(),
        2,
        "{message}"
    );
    assert_eq!(
        message
            .matches("To go back to an older release instead")
            .count(),
        1,
        "{message}"
    );
    assert!(!message.contains("- To go back"), "{message}");
    let advice_index: usize = lines
        .iter()
        .position(|line| {
            return line.starts_with("To go back to an older release instead");
        })
        .expect("the way back");
    assert!(
        lines[advice_index - 1].starts_with("- other@1.0.1"),
        "the way back must stand after every finding: {message}"
    );
    assert!(
        lines[advice_index + 1].starts_with("<commit>:"),
        "the two way-back lines must stay together: {message}"
    );
}
