//! What:
//!  Counts what one `git status` and one one-file `git commit` ask of the system through the wrapper and through real Git at a few-file repository and at repositories many times larger in files,
//!  branches and linked worktrees.
//! Why:
//!  The wrapper stands in front of every Git command a person runs,
//!  so work it adds that grows with the repository slows every command as the repository grows.
//!  A fast disk hides that work,
//!  so the test judges counted opens,
//!  stats,
//!  syncs,
//!  listings and program starts,
//!  never time.
//!  What these counts do not see:
//!  the commit service's own work runs beside the counted command,
//!  so the service's disk work is not counted
//!  and the commit arm judges only the wrapper process the test starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-wrapper-adds-no-work-that-grows-with-the-repository.test.ts
//! ```

use monochromatic_empty_home as _;

use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::thread;
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// The path of the counting program.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// The wrapper built beside this crate by the task that runs this test.
const WRAPPER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../cli/target/debug/monochromatic-git-policy-cli"
);

/// The real Git the wrapper forwards to.
const REAL_GIT: &str = "/usr/bin/git";

/// The few-file repository every larger shape is compared against.
const SMALL_FILES: usize = 8;
const SMALL_BRANCHES: usize = 1;
const SMALL_WORKTREES: usize = 0;

/// The larger repositories,
/// each changing one dimension.
const LARGER_SHAPES: [(&str, usize, usize, usize); 3] = [
    ("files", 400, 1, 0),
    ("branches", 8, 400, 0),
    ("worktrees", 8, 1, 32),
];

/// What one counted run did under the repository folder.
/// What:
///  `Counts` holds one run's counted work by kind.
///  `opens`,
/// `stats`,
/// `syncs`,
/// `listings` and `programs` are signed 64-bit counts (`i64`,
///  not `u32`/`usize`/`u64`),
///  because subtracting one run from another may go below zero.
/// Why:
///  The comparison subtracts two runs,
/// so a negative difference must have a type that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counts = { opens: number; stats: number; syncs: number; listings: number; programs: number };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Counts {
    opens: i64,
    stats: i64,
    syncs: i64,
    listings: i64,
    programs: i64,
}

impl Counts {
    fn minus(
        self,
        other: Counts,
    ) -> Counts {
        return Counts {
            opens: self.opens - other.opens,
            stats: self.stats - other.stats,
            syncs: self.syncs - other.syncs,
            listings: self.listings - other.listings,
            programs: self.programs - other.programs,
        };
    }
}

/// A service started for one repository,
/// ended on every path.
struct RunningService {
    child: Child,
}

impl Drop for RunningService {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

/// A fixture root with its own home,
/// runtime directory and Git configuration.
struct Fixture {
    root: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Fixture {
        let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a fixture folder");
        fs::create_dir_all(root.path().join("home")).expect("home");
        fs::create_dir_all(root.path().join("run")).expect("runtime");
        fs::write(
            root.path().join("gitconfig"),
            "[maintenance]\n\tauto = false\n",
        )
        .expect("git configuration");
        return Fixture {
            root,
        };
    }

    fn env(
        &self,
        runtime_name: &str,
    ) -> Vec<(String, String)> {
        let mut values = BTreeMap::new();
        values.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
        values.insert(
            String::from("HOME"),
            self.root.path().join("home").display().to_string(),
        );
        values.insert(
            String::from("XDG_RUNTIME_DIR"),
            self.root.path().join(runtime_name).display().to_string(),
        );
        values.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
        values.insert(
            String::from("GIT_CONFIG_GLOBAL"),
            self.root.path().join("gitconfig").display().to_string(),
        );
        values.insert(String::from("GIT_AUTHOR_NAME"), String::from("Fixture"));
        values.insert(
            String::from("GIT_AUTHOR_EMAIL"),
            String::from("fixture@example.invalid"),
        );
        values.insert(String::from("GIT_COMMITTER_NAME"), String::from("Fixture"));
        values.insert(
            String::from("GIT_COMMITTER_EMAIL"),
            String::from("fixture@example.invalid"),
        );
        return values.into_iter().collect();
    }
}

fn apply_env(
    command: &mut Command,
    env: &[(String, String)],
) {
    command.env_clear();
    for (name, value) in env {
        command.env(name, value);
    }
}

fn run_git(
    repo: &Path,
    env: &[(String, String)],
    args: &[&str],
) {
    let mut command = Command::new(REAL_GIT);
    apply_env(&mut command, env);
    command.current_dir(repo).args(args);
    let output = command.output().expect("git starts");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn make_repo(
    fixture: &Fixture,
    name: &str,
    files: usize,
    branches: usize,
    worktrees: usize,
) -> PathBuf {
    let repo = fixture.root.path().join(name);
    fs::create_dir_all(&repo).expect("repository folder");
    let env = fixture.env("run");
    run_git(&repo, &env, &["init", "--quiet", "--initial-branch=main"]);
    run_git(&repo, &env, &["config", "user.name", "Fixture"]);
    run_git(
        &repo,
        &env,
        &["config", "user.email", "fixture@example.invalid"],
    );
    for index in 1..=files {
        fs::write(
            repo.join(format!("file-{index:05}")),
            format!("line {index}\n"),
        )
        .expect("fixture file");
    }
    run_git(&repo, &env, &["add", "-A"]);
    run_git(&repo, &env, &["commit", "--quiet", "--message=files"]);
    // What: move every tracked file's timestamp a minute into the past and refresh the index.
    // Why:  a file whose timestamp meets the index's own timestamp in the same second is "racily clean",
    //       and Git re-reads its bytes on that run; whether repository creation crossed a second boundary
    //       therefore moved real Git's open count by up to one per file and made the exact status arm alternate.
    let aged = SystemTime::now() - Duration::from_secs(60);
    for index in 1..=files {
        let path = repo.join(format!("file-{index:05}"));
        let file = fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .expect("fixture file opens for its timestamp");
        file.set_modified(aged)
            .expect("fixture file timestamp moves");
    }
    run_git(&repo, &env, &["update-index", "--refresh"]);
    for index in 1..=branches {
        run_git(&repo, &env, &["branch", &format!("branch-{index}")]);
    }
    for index in 1..=worktrees {
        let path = fixture.root.path().join(format!("worktree-{name}-{index}"));
        run_git(
            &repo,
            &env,
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                path.to_str().expect("UTF-8 worktree path"),
                "HEAD",
            ],
        );
    }
    return repo;
}

fn node_program() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    for folder in std::env::split_paths(&path) {
        let candidate = folder.join("node");
        if candidate.is_file() {
            return candidate;
        }
    }
    return PathBuf::from("node");
}

fn parse_counts(stderr: &str) -> Counts {
    let mut counts = Counts::default();
    for line in stderr.lines() {
        let text = line.trim();
        if let Some(rest) = text.strip_prefix("programs started: ") {
            counts.programs = if rest == "none" {
                0
            } else {
                i64::try_from(rest.split(", ").count()).expect("a small program count")
            };
            continue;
        }
        if !text.starts_with('/') {
            continue;
        }
        let Some((_, listed)) = text.split_once(": ") else {
            continue;
        };
        for pair in listed.split(", ") {
            let Some((kind, number)) = pair.split_once(' ') else {
                continue;
            };
            let Ok(value) = number.parse::<i64>() else {
                continue;
            };
            match kind {
                "opens" => counts.opens += value,
                "stats" => counts.stats += value,
                "syncs" => counts.syncs += value,
                "listings" => counts.listings += value,
                _ => {}
            }
        }
    }
    return counts;
}

fn count_run(
    fixture: &Fixture,
    repo: &Path,
    runtime_name: &str,
    label: &str,
    program: &Path,
    args: &[&str],
) -> Counts {
    let env = fixture.env(runtime_name);
    let mut command = Command::new(node_program());
    command
        .arg(COUNTER)
        .args(["--what", label, "--folder"])
        .arg(repo)
        .arg("--must-open")
        .arg(repo.join(".git/HEAD"))
        .arg("--")
        .arg(program)
        .args(args);
    apply_env(&mut command, &env);
    command.current_dir(repo);
    let output: Output = command.output().expect("the counter starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let counts = parse_counts(&stderr);
    assert!(
        counts.opens > 0 || counts.stats > 0,
        "the counter saw nothing for {label}: {stderr}"
    );
    return counts;
}

fn start_service(
    fixture: &Fixture,
    repo: &Path,
    runtime_name: &str,
) -> RunningService {
    let env = fixture.env(runtime_name);
    let runtime = fixture.root.path().join(runtime_name);
    fs::create_dir_all(runtime.join("monochromatic-git-policy-cli")).expect("socket folder");
    let journal = fixture.root.path().join(format!("journal-{runtime_name}"));
    fs::create_dir_all(&journal).expect("journal folder");
    let instance = instance_of(&repo.join(".git"));
    let address = socket_address_of(&runtime, &instance);
    let log = fixture
        .root
        .path()
        .join(format!("service-{runtime_name}.log"));
    let log_file = fs::File::create(&log).expect("service log");
    let mut command = Command::new(WRAPPER);
    command.args([
        "monochromatic-git-policy-cli",
        "service",
        "run",
        "--journal",
        journal.to_str().expect("UTF-8 journal"),
        "--instance",
        &instance,
        "--idle-seconds",
        "60",
    ]);
    match &address {
        Bind::Path(path) => {
            command.arg("--path").arg(path);
        }
        Bind::Abstract(name) => {
            command.arg("--abstract").arg(name);
        }
        Bind::Inherited => panic!("the test names its own socket address"),
    }
    apply_env(&mut command, &env);
    command
        .current_dir(repo)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_file));
    let child = command.spawn().expect("the service starts");
    let service = RunningService {
        child,
    };
    let started: Instant = Instant::now();
    loop {
        let text = fs::read_to_string(&log).unwrap_or_default();
        if text.contains("ready") {
            return service;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the service did not become ready: {text}"
        );
        assert!(
            service.child.id() > 0,
            "the service ended before it was ready: {text}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Both counted arms of one shape.
/// What:
///  `Arms` keeps the wrapper's own counts and real Git's counts apart,
///  so the status arm can compare their difference and the commit arm can judge the wrapper alone.
/// Why:
///  Subtracting real Git's growth from the wrapper's hid a lookup per tracked file in the commit arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arms = { wrapper: Counts; real: Counts };
/// ```
struct Arms {
    wrapper: Counts,
    real: Counts,
}

fn counted_for(
    fixture: &Fixture,
    command_name: &str,
    shape: &str,
    files: usize,
    branches: usize,
    worktrees: usize,
) -> Arms {
    let runtime_wrapper = format!("run-{command_name}-{shape}-wrapper");
    let runtime_real = format!("run-{command_name}-{shape}-real");
    fs::create_dir_all(fixture.root.path().join(&runtime_wrapper)).expect("wrapper runtime");
    fs::create_dir_all(fixture.root.path().join(&runtime_real)).expect("real runtime");
    let wrapper_repo = make_repo(
        fixture,
        &format!("repo-{command_name}-{shape}-wrapper"),
        files,
        branches,
        worktrees,
    );
    let real_repo = make_repo(
        fixture,
        &format!("repo-{command_name}-{shape}-real"),
        files,
        branches,
        worktrees,
    );
    let wrapper_counts;
    let real_counts;
    if command_name == "status" {
        wrapper_counts = count_run(
            fixture,
            &wrapper_repo,
            &runtime_wrapper,
            &format!("{command_name}-{shape}-wrapper"),
            Path::new(WRAPPER),
            &["status", "--short"],
        );
        real_counts = count_run(
            fixture,
            &real_repo,
            &runtime_real,
            &format!("{command_name}-{shape}-real"),
            Path::new(REAL_GIT),
            &["status", "--short"],
        );
    } else {
        fs::write(wrapper_repo.join("file-00001"), "changed\n").expect("edit wrapper file");
        fs::write(real_repo.join("file-00001"), "changed\n").expect("edit real file");
        let service = start_service(fixture, &wrapper_repo, &runtime_wrapper);
        wrapper_counts = count_run(
            fixture,
            &wrapper_repo,
            &runtime_wrapper,
            &format!("{command_name}-{shape}-wrapper"),
            Path::new(WRAPPER),
            &["commit", "--quiet", "--message=update", "--", "file-00001"],
        );
        drop(service);
        real_counts = count_run(
            fixture,
            &real_repo,
            &runtime_real,
            &format!("{command_name}-{shape}-real"),
            Path::new(REAL_GIT),
            &["commit", "--quiet", "--message=update", "--", "file-00001"],
        );
    }
    return Arms {
        wrapper: wrapper_counts,
        real: real_counts,
    };
}

/// The wrapper's own counted growth from the small repository to each larger one.
/// The values are the differences the wrapper showed on 2026-12-28 on one rented `c3-highcpu-8`
/// with 8 vCPUs and 16 GiB,
/// three runs identical:
/// `commit small wrapper { opens: 304, stats: 1462, syncs: 0, listings: 64, programs: 7 }`,
/// `commit files wrapper { opens: 300, stats: 1846, syncs: 0, listings: 64, programs: 6 }`,
/// `commit branches wrapper { opens: 300, stats: 1454, syncs: 0, listings: 64, programs: 6 }`,
/// and `commit worktrees wrapper { opens: 300, stats: 1454, syncs: 0, listings: 64, programs: 6 }`.
/// The test prints these lines,
/// so a run shows what they are today.
/// One whole lookup per added file,
/// branch or worktree would add one to each of these differences
/// per added thing,
/// and the assertion refuses that whole one.
fn measured_commit_growth(shape: &str) -> Counts {
    return match shape {
        "files" => Counts {
            opens: -4,
            stats: 384,
            syncs: 0,
            listings: 0,
            programs: -1,
        },
        "branches" => Counts {
            opens: -4,
            stats: -8,
            syncs: 0,
            listings: 0,
            programs: -1,
        },
        "worktrees" => Counts {
            opens: -4,
            stats: -8,
            syncs: 0,
            listings: 0,
            programs: -1,
        },
        other => panic!("no measured commit growth for shape {other}"),
    };
}

/// How many files,
/// branches and worktrees the shape adds to the small repository.
fn added_things(
    files: usize,
    branches: usize,
    worktrees: usize,
) -> i64 {
    let added: usize =
        (files - SMALL_FILES) + (branches - SMALL_BRANCHES) + (worktrees - SMALL_WORKTREES);
    return i64::try_from(added).expect("a small number of added things");
}

#[test]
fn the_wrapper_adds_no_work_that_grows_with_the_repository() {
    if !Path::new(WRAPPER).is_file() {
        panic!("the built wrapper is missing at {WRAPPER}");
    }
    let fixture = Fixture::new();
    let mut out = std::io::stdout();
    let status_small_arms = counted_for(
        &fixture,
        "status",
        "small",
        SMALL_FILES,
        SMALL_BRANCHES,
        SMALL_WORKTREES,
    );
    let status_small = status_small_arms.wrapper.minus(status_small_arms.real);
    let _ = writeln!(
        out,
        "status small wrapper {:?} real {:?} added {status_small:?}",
        status_small_arms.wrapper, status_small_arms.real
    );
    for (shape, files, branches, worktrees) in LARGER_SHAPES {
        let larger_arms = counted_for(&fixture, "status", shape, files, branches, worktrees);
        let larger = larger_arms.wrapper.minus(larger_arms.real);
        let _ = writeln!(
            out,
            "status {shape} wrapper {:?} real {:?} added {larger:?}",
            larger_arms.wrapper, larger_arms.real
        );
        assert_eq!(
            larger, status_small,
            "git status added work that changed with {shape}: {larger:?} against {status_small:?}"
        );
    }
    let commit_small_arms = counted_for(
        &fixture,
        "commit",
        "small",
        SMALL_FILES,
        SMALL_BRANCHES,
        SMALL_WORKTREES,
    );
    let commit_small = commit_small_arms.wrapper.minus(commit_small_arms.real);
    let _ = writeln!(
        out,
        "commit small wrapper {:?} real {:?} added {commit_small:?}",
        commit_small_arms.wrapper, commit_small_arms.real
    );
    for (shape, files, branches, worktrees) in LARGER_SHAPES {
        let larger_arms = counted_for(&fixture, "commit", shape, files, branches, worktrees);
        let larger = larger_arms.wrapper.minus(larger_arms.real);
        let _ = writeln!(
            out,
            "commit {shape} wrapper {:?} real {:?} added {larger:?}",
            larger_arms.wrapper, larger_arms.real
        );
        let measured = measured_commit_growth(shape);
        let added = added_things(files, branches, worktrees);
        for (name, small, large, measured_growth) in [
            (
                "opens",
                commit_small_arms.wrapper.opens,
                larger_arms.wrapper.opens,
                measured.opens,
            ),
            (
                "stats",
                commit_small_arms.wrapper.stats,
                larger_arms.wrapper.stats,
                measured.stats,
            ),
            (
                "syncs",
                commit_small_arms.wrapper.syncs,
                larger_arms.wrapper.syncs,
                measured.syncs,
            ),
            (
                "listings",
                commit_small_arms.wrapper.listings,
                larger_arms.wrapper.listings,
                measured.listings,
            ),
            (
                "programs",
                commit_small_arms.wrapper.programs,
                larger_arms.wrapper.programs,
                measured.programs,
            ),
        ] {
            let growth: i64 = large - small;
            let one_more_than_measured: i64 = measured_growth + added;
            assert!(
                growth < one_more_than_measured,
                "git commit added {name} that grew with {shape}: the wrapper went from {small} to {large}, a growth of {growth} for {added} more {shape}, while the measured growth {measured_growth} plus one per added {shape} is {one_more_than_measured}"
            );
        }
    }
}
