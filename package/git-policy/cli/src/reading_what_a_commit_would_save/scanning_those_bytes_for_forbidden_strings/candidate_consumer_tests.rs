//! What:
//!  A consumer of the candidate and scanner layers that sees only the library's public interface.
//! Why:
//!  The policy engine will call these layers from other modules.
//!  This control makes one whole policy pass the way that caller must:
//!  list,
//!  load rules once,
//!  scan,
//!      attribute findings by identity,
//!  then invalidate after a fix and pass again.
//!      Unit controls inside the modules can reach private items;
//!  this one cannot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { CandidateStore, CandidateScanner, scanVersion } from 'git-policy-cli';
//! ```
#![cfg(unix)]

use monochromatic_empty_home as _;

/// The public interface under control,
///  imported the way another crate would.
use forbidden_strings::{
    CandidateScan,
    ScanFinding,
};
use git_policy_cli::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateFailure;
use git_policy_cli::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
use git_policy_cli::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::owner_of_candidate_versions::CandidateStore;
use git_policy_cli::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::{
    Candidate,
    CandidateSource,
    CandidateVersion,
};
use git_policy_cli::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::the_forbidden_strings_scanner::{
    CandidateScanner,
    RulesSource,
};
use git_policy_cli::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::scanning_one_version::{
    ScanRunError,
    scan_version,
};
use git_policy_cli::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::which_rules_files_the_scanner_loads::{
    rules_candidate_path,
    rules_source,
};
/// What:
///  `output_of_within_bound` runs a command this control built and answers its output,
///  waiting on this thread for no longer than the ceiling it is given;
///  at that ceiling it ends the child and answers an error saying how long it waited.
/// Why:
///  A control that ran real Git with no ceiling held the whole suite when Git never answered
///  (issue 6436),
///  and the ceiling it is given here is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  How long one real-Git query of this control may run before the wait ends it.
/// Why:
///  Sixty seconds is the bound this crate gives one native Git command
///  (`NATIVE_GIT_BOUND_SECONDS` in `the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_program_names_and_time_bound.rs`,
///  which is the supervisor's shared backstop),
///  and it rests on a measurement:
///  the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`).
///  This target reaches only the library's public interface,
///  so the value is written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_QUERY_OF_REAL_GIT_IS_GIVEN = seconds(60); // the crate's NATIVE_GIT_BOUND_SECONDS
/// ```
const A_QUERY_OF_REAL_GIT_IS_GIVEN: std::time::Duration = std::time::Duration::from_secs(60);
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::rc::Rc;

/// The real Git 2.56.0 executable installed in the verification image.
const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  the global configuration file this package's fixtures give their Git.
///  `env!("CARGO_MANIFEST_DIR")` is this package's folder,
///  read while the test is built,
///  and `concat!` joins it to the file's place into one constant `&str`.
/// Why:
///  Its `maintenance.auto=false` keeps this fixture's Git from leaving a detached process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_GLOBAL_CONFIG = join(packageFolder, 'src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig');
/// ```
const FIXTURE_GLOBAL_CONFIG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig"
);

/// Set only in the re-executed child:
///  names the directory the control may use.
const ISOLATED_FIXTURE_VARIABLE: &str = "CLI_GIT_NATIVE_CONSUMER_FIXTURE";

/// Run real Git in a fixture with no system or global configuration and a fixed identity,
///  and require success.
fn git(
    directory: &Path,
    arguments: &[&str],
) {
    let mut command: Command = Command::new(REAL_GIT);
    command
        .current_dir(directory)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", FIXTURE_GLOBAL_CONFIG)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .args(arguments);
    // What: the query runs under `A_QUERY_OF_REAL_GIT_IS_GIVEN`, so a Git that never answers fails this control here.
    let output: Output = output_of_within_bound(&mut command, A_QUERY_OF_REAL_GIT_IS_GIVEN)
        .expect("fixture Git command");
    assert!(
        output.status.success(),
        "git failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The pathnames of the candidates whose scans hold at least one finding,
///  sorted.
fn reported_paths(
    version: &CandidateVersion,
    scans: &[CandidateScan],
) -> Vec<Vec<u8>> {
    let mut reported: Vec<Vec<u8>> = Vec::new();
    for scan in scans {
        if scan.findings.is_empty() {
            continue;
        }
        // A scan's identity is its candidate's position in the version.
        let candidate: &Candidate = &version.candidates()[scan.identity];
        assert_eq!(candidate.identity.index, scan.identity);
        reported.push(candidate.path.clone());
    }
    reported.sort();
    return reported;
}

/// Body:
///  one policy pass,
///  a fix,
///  an invalidation and a second pass,
///  all through public items.
fn policy_pass(directory: &Path) {
    // The token is assembled at run time so this repository's own commit policy cannot report it here.
    let token: String = ["PLANTED", "CONSUMER", "NEEDLE"].join("_");
    let repo: PathBuf = directory.join("repo");
    std::fs::create_dir(&repo).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    // The rules file is tracked, as this repository's own is not; either way it is never scanned.
    std::fs::write(repo.join("rules.txt"), format!("{token}\n")).expect("rules file");
    std::fs::write(repo.join("staged-leak.txt"), format!("line\n{token}\n")).expect("leak");
    std::fs::write(repo.join("worktree-leak.txt"), "clean\n").expect("clean");
    git(repo.as_path(), &["add", "--all"]);
    std::fs::write(repo.join("worktree-leak.txt"), format!("{token}\n")).expect("worktree edit");
    std::fs::write(repo.join("staged-leak.txt"), "clean\n").expect("worktree edit");
    // The rules file is selected the way the standalone scanner selects it, relative to the root.
    let rules: RulesSource =
        rules_source(None, Some(OsStr::new("rules.txt")), repo.as_path()).expect("rules source");
    assert!(rules.explicit);
    let scanner: CandidateScanner = match CandidateScanner::load(&rules, false) {
        Ok(loaded) => loaded,
        Err(error) => panic!("planted rules must load: {error}"),
    };
    assert_eq!(scanner.cache_warnings().len(), 1);
    assert_eq!(scanner.cache_warnings()[0].reason(), "missing");
    let rules_path: Vec<u8> = rules_candidate_path(rules.entries[0].path.as_path(), repo.as_path())
        .expect("rules file is tracked");
    let mut store: CandidateStore = CandidateStore::new(
        Path::new(REAL_GIT),
        &[OsString::from("-C"), repo.clone().into_os_string()],
        &[],
    );
    let version: Rc<CandidateVersion> = store
        .version(&CandidateSource::StagedAgainstHead)
        .expect("staged version");
    assert_eq!(version.candidates().len(), 3);
    let scans: Vec<CandidateScan> = scan_version(
        &scanner,
        &mut store,
        &version,
        std::slice::from_ref(&rules_path),
    )
    .expect("pass");
    // The rules file is skipped; the staged leak is reported; the worktree-only leak is not.
    assert_eq!(scans.len(), 2);
    assert_eq!(
        reported_paths(&version, scans.as_slice()),
        [b"staged-leak.txt".to_vec()]
    );
    let leak: &Candidate = version
        .candidate_at_path(b"staged-leak.txt")
        .expect("candidate");
    assert_eq!(leak.change, CandidateChange::Added);
    // The finding is found by the candidate's identity, and it is the scanner's own typed value.
    let mut leak_findings: Vec<ScanFinding> = Vec::new();
    for scan in &scans {
        if scan.identity == leak.identity.index {
            leak_findings.extend(scan.findings.iter().cloned());
        }
    }
    assert_eq!(
        leak_findings,
        vec![ScanFinding::Content {
            line: 2,
            rule: String::from("0")
        }]
    );
    assert!(!format!("{scans:?}").contains(token.as_str()));
    // A fix stages the cleaned content; the earlier version must not be read again.
    git(repo.as_path(), &["add", "staged-leak.txt"]);
    store.invalidate();
    match scan_version(
        &scanner,
        &mut store,
        &version,
        std::slice::from_ref(&rules_path),
    ) {
        Ok(_) => panic!("a version from before the fix must be refused"),
        Err(ScanRunError::Candidate(error)) => {
            assert_eq!(error.failure, CandidateFailure::StaleCandidate);
        }
        Err(ScanRunError::Scanner(error)) => panic!("unexpected scanner failure: {error}"),
    }
    let fixed: Rc<CandidateVersion> = store
        .version(&CandidateSource::StagedAgainstHead)
        .expect("version after the fix");
    let after: Vec<CandidateScan> = scan_version(
        &scanner,
        &mut store,
        &fixed,
        std::slice::from_ref(&rules_path),
    )
    .expect("second pass");
    assert_eq!(after.len(), 2);
    assert!(reported_paths(&fixed, after.as_slice()).is_empty());
}

/// One whole policy pass through the public interface reports staged bytes only,
///  before and after a fix.
#[test]
fn public_interface_runs_a_policy_pass() {
    if let Some(directory) = std::env::var_os(ISOLATED_FIXTURE_VARIABLE) {
        policy_pass(Path::new(&directory));
        return;
    }
    // Cargo's per-target scratch directory, never the system temporary directory (issue 1809).
    let root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("native-consumer-{}", std::process::id()));
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("remove stale fixture");
    }
    let work: PathBuf = root.join("work");
    std::fs::create_dir_all(&work).expect("fresh fixture");
    std::fs::create_dir(root.join("home")).expect("disposable home");
    // The scanner's rule cache and home directory are disposable for the child, never the real ones.
    let fixture_directory: PathBuf = std::fs::canonicalize(&work).expect("canonical fixture");
    let home: PathBuf = root.join("home");
    let cache: PathBuf = root.join("cache");
    let environment: [(&str, &OsStr); 3] = [
        (ISOLATED_FIXTURE_VARIABLE, fixture_directory.as_os_str()),
        ("HOME", home.as_os_str()),
        ("FORBIDDEN_STRINGS_CACHE_DIR", cache.as_os_str()),
    ];
    // The child's pass is this control's assertion, and its two cache variables must not come in from this process.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
        exact_test: "public_interface_runs_a_policy_pass",
        environment: environment.as_slice(),
        cleared_environment: &["XDG_CACHE_HOME", "FORBIDDEN_STRINGS_RULES"],
        ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
    });
    std::fs::remove_dir_all(&root).expect("remove only the fixture");
}
