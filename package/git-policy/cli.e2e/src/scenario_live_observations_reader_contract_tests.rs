//! What:
//!  Contract controls for the public live reader integration seam.
//! Why:
//!  The fixture suite covers reads while these controls pin the repository conversion
//!  and the typed settlement function parameter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reads = new LiveObservationReads(settleServiceWork);
//! ```

/// Import the live reader and its typed settlement future.
/// What:
///     `ScenarioLiveObservationReads`,
/// `SettleServiceWorkFuture` and the trait method are under test.
/// Why:
///     These controls prove the caller's settlement function is called and its answer returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ScenarioLiveObservationReads::new(settleServiceWork)
/// ```
use crate::scenario_live_observations_reader::{
    ScenarioLiveObservationReads,
    SettleServiceWorkFuture,
};

/// Import the observation read trait to call `settle_service_work`.
/// What:
///     `ObservationRepositoryReads` declares the settlement method.
/// Why:
///     The control calls the same trait method `observe_run` awaits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reads.settleServiceWork(gitDir);
/// ```
use crate::concurrent_observations_repository_reads::{
    ObservationRepositoryReads,
    ScenarioRepository as ObservationScenarioRepository,
};

/// Import the live repository model and its option records.
/// What:
///     `ScenarioRepository`,
///     `RepositoryHooks`,
///     `RepositoryOptions`,
///     `RepositoryWorktree` and `ScenarioService` build the source of the conversion.
/// Why:
///     The conversion control checks every projected field on a real live model value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live: ScenarioRepository = { ... };
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository as LiveScenarioRepository,
    ScenarioService,
};

/// Import the ordered environment map used by the sample repository.
/// What:
///     `BTreeMap` stores complete environment maps.
/// Why:
///     The conversion must copy both environment maps exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env: Record<string, string> = { KEY: 'value' };
/// ```
use std::collections::BTreeMap;

/// Import path and shared-state types used by the controls.
/// What:
///     `Path` names the settlement directory and `Arc`/`Mutex` record forwarded calls.
/// Why:
///     The closure must be shareable across await calls and record every path it receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls: string[] = [];
/// ```
use std::{
    path::{
        Path,
        PathBuf,
    },
    sync::{
        Arc,
        Mutex,
    },
};

/// What:
///  Build one live repository with distinct values in every observation field.
/// Why:
///  Any omitted or swapped conversion field makes the projection control fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root: '/root', worktree: '/worktree', ... }
/// ```
fn sample_live_repository() -> LiveScenarioRepository {
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert(String::from("KEY"), String::from("value"));
    let mut wrapper_env: BTreeMap<String, String> = BTreeMap::new();
    wrapper_env.insert(String::from("WRAPPER"), String::from("on"));
    return LiveScenarioRepository {
        root: PathBuf::from("/fixture/root"),
        worktree: PathBuf::from("/fixture/worktree"),
        common_dir: PathBuf::from("/fixture/common"),
        git_dir: PathBuf::from("/fixture/git"),
        remote: PathBuf::from("/fixture/remote.git"),
        branch: String::from("branch-name"),
        real_git: PathBuf::from("/usr/bin/git"),
        marker_dir: PathBuf::from("/fixture/markers"),
        log_dir: PathBuf::from("/fixture/logs"),
        editor_program: PathBuf::from("/fixture/tools/editor"),
        scripted_editor_program: PathBuf::from("/fixture/tools/scripted-editor"),
        service: ScenarioService {
            runtime: PathBuf::from("/fixture/runtime"),
        },
        wrapper_env,
        real_env: env,
        options: RepositoryOptions {
            worktree: RepositoryWorktree::Main,
            hooks: RepositoryHooks::None,
            hook_events: Vec::new(),
            hook_mode: None,
            signing: false,
            editor_trailer: None,
            after_commit_records: None,
            seed_files: Vec::new(),
        },
    };
}

/// What:
///  Check that conversion copies every observation field from the live repository.
/// Why:
///  Observation reads every projected field and must see the live repository's values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(observation).toEqual({ root: live.root, ... });
/// ```
#[test]
fn from_projects_every_observation_field() {
    let live = sample_live_repository();
    let observation: ObservationScenarioRepository = (&live).into();
    assert_eq!(observation.root, live.root);
    assert_eq!(observation.worktree, live.worktree);
    assert_eq!(observation.common_dir, live.common_dir);
    assert_eq!(observation.git_dir, live.git_dir);
    assert_eq!(observation.remote, live.remote);
    assert_eq!(observation.branch, live.branch);
    assert_eq!(observation.real_git, live.real_git);
    assert_eq!(observation.real_env, live.real_env);
    assert_eq!(observation.wrapper_env, live.wrapper_env);
}

/// What:
///  Check that settlement forwards the Git directory and returns the injected answer.
/// Why:
///  Settlement waiting is owned by the separate claim settlement module and only forwarded here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await reads.settleServiceWork('/recorded/git-dir');
/// expect(answer).toEqual(['pending/push-example']);
/// ```
#[tokio::test]
async fn settle_service_work_forwards_path_and_result() {
    let calls: Arc<Mutex<Vec<PathBuf>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&calls);
    let reader =
        ScenarioLiveObservationReads::new(move |git_dir: &Path| -> SettleServiceWorkFuture<'_> {
            let path: PathBuf = git_dir.to_path_buf();
            let recorded_calls = Arc::clone(&recorded);
            return Box::pin(async move {
                match recorded_calls.lock() {
                    Ok(mut guard) => guard.push(path),
                    Err(poisoned) => poisoned.into_inner().push(path),
                }
                return Ok(vec![String::from("pending/push-example")]);
            });
        });
    let answer = reader
        .settle_service_work(Path::new("/recorded/git-dir"))
        .await
        .expect("the injected settlement succeeds");
    assert_eq!(answer, vec![String::from("pending/push-example")]);
    let paths: Vec<PathBuf> = match calls.lock() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };
    assert_eq!(paths, vec![PathBuf::from("/recorded/git-dir")]);
}

/// What:
///  Check that a failed injected settlement reaches the caller unchanged.
/// Why:
///  Observation must stop on a rejected settlement rather than treating work as settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(reads.settleServiceWork(gitDir)).rejects.toThrow('settlement refused');
/// ```
#[tokio::test]
async fn settle_service_work_propagates_error() {
    let reader =
        ScenarioLiveObservationReads::new(|_git_dir: &Path| -> SettleServiceWorkFuture<'_> {
            return Box::pin(async {
                return Err(String::from("settlement refused"));
            });
        });
    let result = reader
        .settle_service_work(Path::new("/recorded/git-dir"))
        .await;
    assert_eq!(result, Err(String::from("settlement refused")));
}
