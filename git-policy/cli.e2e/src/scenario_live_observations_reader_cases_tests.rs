//! What:
//!  Fixture-driven controls for the live observation reader.
//! Why:
//!  One real disposable repository replays every captured TypeScript read and error case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ name: 'live observation reader', children: [ ... ] });
//! ```

/// Import the fixture loader and disposable repository builder.
/// What:
///     `live_reader_fixture`,
///     `materialize_fixture_repository` and `live_scenario_repository` prepare the oracle and repository.
/// Why:
///     The test compares real reads against captured expectations and converts the live model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = loadFixture();
/// const repository = await materialize(fixture.repository);
/// ```
use crate::scenario_live_observations_fixture::{
    create_controlled_tree,
    live_reader_fixture,
    live_scenario_repository,
    materialize_fixture_repository,
};

/// Import the live reader and its boxed settlement future.
/// What:
///     `ScenarioLiveObservationReads` is the reader under test and the future names the closure return.
/// Why:
///     The fixture run passes a settlement closure returning no outstanding work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new LiveObservationReads(async () => []);
/// ```
use crate::scenario_live_observations_reader::{
    ScenarioLiveObservationReads,
    SettleServiceWorkFuture,
};

/// Import the observation repository boundary type.
/// What:
///     `ScenarioRepository` is the converted record `observe_run` receives.
/// Why:
///     The test exercises the public `From<&LiveScenarioRepository>` conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observation = { ...liveRepository };
/// ```
use crate::concurrent_observations_repository_reads::ScenarioRepository as ObservationScenarioRepository;

/// Import the two fixture group runners.
/// What:
///     `run_read_cases` and `run_observation_cases` cover all captured case groups.
/// Why:
///     The test body materializes once and delegates each group to its helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runReadCases(...);
/// await runObservationCases(...);
/// ```
use crate::scenario_live_observations_reader_command_steps::run_command_cases;
use crate::scenario_live_observations_reader_observation_steps::run_observation_cases;
use crate::scenario_live_observations_reader_read_steps::run_read_cases;

/// Import the borrowed path type used in the settlement closure signature.
/// What:
///     `Path` is the Git directory the injected settlement function receives.
/// Why:
///     The closure returns the empty outstanding work the fixture's repositories have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (gitDir: string) => Promise<string[]>
/// ```
use std::path::Path;

/// What:
///  Replay every captured read path and error path against the live reader.
/// Why:
///  The durable TypeScript oracle must agree with real Git,
///  process,
///  filesystem and notice evidence from the Rust reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('matches the captured live reader fixture', async () => { ... });
/// ```
#[tokio::test]
async fn live_reader_cases_match_captured_fixture() {
    let fixture = live_reader_fixture();
    assert_eq!(fixture.schema_version, 1, "fixture schema version");
    assert!(
        !fixture.source.revision.is_empty(),
        "captured revision is named"
    );
    assert!(!fixture.source.files.is_empty(), "captured files are named");
    for file in &fixture.source.files {
        assert!(
            fixture.source.file_revisions.contains_key(file),
            "file revision is named for {file}"
        );
    }
    assert!(!fixture.source.node.is_empty(), "capture names Node");
    assert!(!fixture.source.git.is_empty(), "capture names Git");
    assert!(
        !fixture.normalization.fields.is_empty(),
        "normalized fields are listed"
    );
    assert!(
        !fixture.normalization.note.is_empty(),
        "normalization note is present"
    );
    let repository = materialize_fixture_repository(&fixture)
        .await
        .expect("the fixture repository materializes");
    let live = live_scenario_repository(&repository);
    let observation: ObservationScenarioRepository = (&live).into();
    create_controlled_tree(repository.root.as_path(), &fixture.controlled_tree)
        .expect("the controlled common-entry tree is created");
    let reader =
        ScenarioLiveObservationReads::new(|_git_dir: &Path| -> SettleServiceWorkFuture<'_> {
            return Box::pin(async {
                return Ok(Vec::new());
            });
        });
    run_read_cases(&fixture, &repository, &observation, &reader).await;
    run_command_cases(&fixture, &repository, &observation, &reader).await;
    run_observation_cases(&fixture, &repository, &observation, &reader).await;
}
