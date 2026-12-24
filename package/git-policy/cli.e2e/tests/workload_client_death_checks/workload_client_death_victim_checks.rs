//! What:
//!  Captured-reference controls for victim outcome expectations.
//! Why:
//!  Landed counts,
//!  detail text and real-Git read rejection must match the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // victimOutcome controls from workload-client-death.json
//! ```

/// Import the shared fixture loader.
/// What:
///     `fixture` parses the committed corpus.
/// Why:
///     Victim outcome cases are part of the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/workload-client-death/workload-client-death.json', 'utf8'))
/// ```
use crate::workload_client_death_test_support::fixture;
/// Import the fake process and its configured behavior.
/// What:
///     `FakeProcess` answers the landed commit lookup without starting Git.
/// Why:
///     Victim outcome controls replay recorded stdout and rejection text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new FakeProcess({ logStdout, logFailure })
/// ```
use crate::workload_client_death_test_support::workload_client_death_test_process::{
    FakeBehavior,
    FakeLogFailure,
    FakeProcess,
};
/// Import attempt and outcome records.
/// What:
///     `AttemptRecord` is the victim input and `ProcessOutcome` fills its required outcome.
/// Why:
///     The lookup reads only the token but constructs one complete record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { token: 'E2E-TOKEN-victim', ... }
/// ```
use git_policy_cli_e2e::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    ProcessOutcome,
};
/// Import repository records and the default option builder.
/// What:
///     `ScenarioRepository` and `RepositoryOptions` build a minimal target for victim outcome reads.
/// Why:
///     The landed commit lookup reads only worktree,
///     real Git path and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = { worktree, realGit, realEnv };
/// ```
use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
    ScenarioService as ScenarioServiceRecord,
};
/// Import the random option overrides helper.
/// What:
///     `RepositoryOverrides` and `repository_options` build an empty default option record.
/// Why:
///     The minimal victim outcome repository still needs one complete options value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryOptions({ seedFiles: [] })
/// ```
use git_policy_cli_e2e::scenario_worker_plans::{
    RepositoryOverrides,
    repository_options as default_repository_options,
};
/// Import the ported victim outcome API.
/// What:
///     `victim_outcome` and `VictimOutcome` are under test.
/// Why:
///     The fixture pins expectation names,
///     holds flags and detail sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { victimOutcome } from './scenario-sigkill-fixture-the-kill-points.ts';
/// ```
use git_policy_cli_e2e::workload_client_death::{
    VictimOutcome,
    victim_outcome,
};
/// Import serde's Deserialize derive and JSON value.
/// What:
///     `Deserialize` reads expected expectation rows and `Value` reads the fixture tree.
/// Why:
///     Expected records use the report expectation shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::Deserialize;
use serde_json::Value;
/// Import path and map types for the minimal repository.
/// What:
///     `BTreeMap` holds empty environments and `PathBuf` names the symbolic real Git path.
/// Why:
///     Victim outcome reads use those repository fields only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realGit = '<realGit>';
/// ```
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What:
///  One captured victim outcome expectation.
/// Why:
///  The fixture pins the expectation name,
///  holds flag and detail sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; holds: boolean; detail: string }
/// ```
#[derive(Debug, Deserialize)]
struct ExpectedVictimExpectation {
    /// Expectation name.
    name: String,
    /// Whether the expectation holds.
    holds: bool,
    /// Detail sentence.
    detail: String,
}

/// What:
///  Build a minimal repository address for victim outcome reads.
/// Why:
///  The landed lookup reads only worktree,
///  real Git and real environment;
///  no service is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = { worktree: 'worktree', realGit: '<realGit>', realEnv: {} };
/// ```
fn victim_outcome_repository() -> ScenarioRepository {
    // What: Build a default complete option record with no seed files.
    // Why: ScenarioRepository requires the options field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = repositoryOptions({ seedFiles: [] });
    // ```
    let options: RepositoryOptions = default_repository_options(RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: Vec::new(),
    });
    // What: Build an unlaunched service metadata record.
    // Why: The repository model stores service metadata even when no service runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = { runtime: '' };
    // ```
    let service: ScenarioServiceRecord = ScenarioServiceRecord {
        runtime: PathBuf::new(),
    };
    return ScenarioRepository {
        root: PathBuf::new(),
        worktree: PathBuf::from("worktree"),
        common_dir: PathBuf::new(),
        git_dir: PathBuf::new(),
        remote: PathBuf::new(),
        branch: String::from("main"),
        real_git: PathBuf::from("<realGit>"),
        marker_dir: PathBuf::new(),
        log_dir: PathBuf::new(),
        editor_program: PathBuf::new(),
        scripted_editor_program: PathBuf::new(),
        service,
        wrapper_env: BTreeMap::new(),
        real_env: BTreeMap::new(),
        options,
    };
}

/// What:
///  Build the fixed victim attempt record the fixture cases search for.
/// Why:
///  Only the token and a few required fields are read by the landed lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { token: 'E2E-TOKEN-victim', ... }
/// ```
fn victim_attempt() -> AttemptRecord {
    return AttemptRecord {
        label: String::from("victim"),
        token: String::from("E2E-TOKEN-victim"),
        mode: AttemptMode::Explicit,
        selected_paths: vec![String::from("victim.txt")],
        captured: Vec::new(),
        started_at: 0.0,
        head_before: String::from("head"),
        expected_branch: String::from("main"),
        outcome: ProcessOutcome {
            exit_code: 0.0,
            signal: None,
            stdout: String::new(),
            stderr: String::new(),
            duration_ms: 0.0,
        },
        killed: false,
        requires_remote: true,
    };
}

/// What:
///  Parse one captured outcome word.
/// Why:
///  Captured records spell the closed victim outcome union.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome: VictimOutcome = word;
/// ```
fn victim_outcome_word(word: &str) -> VictimOutcome {
    return match word {
        "either" => VictimOutcome::Either,
        "landed" => VictimOutcome::Landed,
        "nothing" => VictimOutcome::Nothing,
        _ => panic!("unknown victim outcome {word}"),
    };
}

/// What:
///  Replay the captured victim outcome cases and the rejected real-Git read.
/// Why:
///  Allowed landed counts,
///  detail text and nonzero-exit rejection must match the TypeScript oracle.
#[tokio::test]
async fn victim_outcome_cases_match_capture() {
    let root: Value = fixture();
    let repository = victim_outcome_repository();
    let attempt = victim_attempt();
    let cases = root["victimOutcome"]["cases"]
        .as_array()
        .expect("victim outcome cases are a list");
    assert!(!cases.is_empty());
    for case in cases {
        let id = case["id"].as_str().expect("case id");
        let outcome = victim_outcome_word(case["outcome"].as_str().expect("case outcome word"));
        let stdout = case["landedStdout"].as_str().expect("landed stdout text");
        let process = FakeProcess::new(FakeBehavior {
            log_stdout: stdout.to_owned(),
            ..FakeBehavior::default()
        });
        let actual = victim_outcome(&process, &repository, outcome, &attempt)
            .await
            .expect("the victim outcome lookup succeeds");
        let expected: ExpectedVictimExpectation = serde_json::from_value(case["expected"].clone())
            .expect("expected victim expectation parses");
        assert_eq!(actual.name, expected.name, "{id}");
        assert_eq!(actual.holds, expected.holds, "{id}");
        assert_eq!(actual.detail, expected.detail, "{id}");
    }
    let rejection = &root["victimOutcome"]["rejection"];
    let failure = FakeLogFailure {
        exit_code: rejection["exitCode"].as_i64().expect("exit code") as i32,
        stdout: rejection["landedStdout"]
            .as_str()
            .expect("rejection stdout")
            .to_owned(),
        stderr: rejection["landedStderr"]
            .as_str()
            .expect("rejection stderr")
            .to_owned(),
    };
    let process = FakeProcess::new(FakeBehavior {
        log_failure: Some(failure),
        ..FakeBehavior::default()
    });
    let outcome = victim_outcome_word(rejection["outcome"].as_str().expect("rejection outcome"));
    let error = victim_outcome(&process, &repository, outcome, &attempt)
        .await
        .expect_err("a nonzero real Git read rejects the victim outcome");
    assert_eq!(
        error,
        rejection["expectedMessage"]
            .as_str()
            .expect("rejection message")
    );
}
