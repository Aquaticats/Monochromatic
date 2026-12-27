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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-wrapper-adds-no-work-that-grows-with-the-repository.test.ts
//! ```

use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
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

/// The largest growth of a count between the few-file repository and a larger one that the test allows.
/// A count that grows with the repository grows by hundreds here;
/// scheduling and service startup vary by a few opens.
const ALLOWED_GROWTH: i64 = 64;

/// What one counted run did under the repository folder.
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
    log: PathBuf,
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
        log: log.clone(),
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

fn added_for(
    fixture: &Fixture,
    command_name: &str,
    shape: &str,
    files: usize,
    branches: usize,
    worktrees: usize,
) -> Counts {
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
    return wrapper_counts.minus(real_counts);
}

#[test]
fn the_wrapper_adds_no_work_that_grows_with_the_repository() {
    if !Path::new(WRAPPER).is_file() {
        panic!("the built wrapper is missing at {WRAPPER}");
    }
    let fixture = Fixture::new();
    let status_small = added_for(&fixture, "status", "small", 8, 1, 0);
    for (shape, files, branches, worktrees) in [
        ("files", 400, 1, 0),
        ("branches", 8, 400, 0),
        ("worktrees", 8, 1, 32),
    ] {
        let larger = added_for(&fixture, "status", shape, files, branches, worktrees);
        assert_eq!(
            larger, status_small,
            "git status added work that changed with {shape}: {larger:?} against {status_small:?}"
        );
    }
    let commit_small = added_for(&fixture, "commit", "small", 8, 1, 0);
    for (shape, files, branches, worktrees) in [
        ("files", 400, 1, 0),
        ("branches", 8, 400, 0),
        ("worktrees", 8, 1, 32),
    ] {
        let larger = added_for(&fixture, "commit", shape, files, branches, worktrees);
        for (name, small, large) in [
            ("opens", commit_small.opens, larger.opens),
            ("stats", commit_small.stats, larger.stats),
            ("syncs", commit_small.syncs, larger.syncs),
            ("listings", commit_small.listings, larger.listings),
            ("programs", commit_small.programs, larger.programs),
        ] {
            assert!(
                large <= small + ALLOWED_GROWTH,
                "git commit added {name} that grew with {shape}: {large} against {small} at the small repository"
            );
        }
    }
    let mut out = std::io::stdout();
    let _ = writeln!(
        out,
        "status added {status_small:?}; commit small added {commit_small:?}"
    );
}
