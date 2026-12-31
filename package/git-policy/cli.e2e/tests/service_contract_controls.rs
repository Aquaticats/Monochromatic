//! What:
//!  Rust controls replacing the remaining coverage gaps of the service kill lease,
//!  service launch and service mode word TypeScript tests.
//! Why:
//!  The suite links the wrapper library,
//!  so the lease,
//!  socket bound and service words are checked through production
//!  constants and consumption instead of parsing Rust source text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // service-kill-lease.unit.test.ts, service-launch.unit.test.ts, service-mode-words.unit.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the shared fixture reader and guards.
/// What:
///     The support module provides the typed capture and the named verdict helpers.
/// Why:
///     Every test below uses one committed reference and calls each guard with allowed
///     and rejected inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceContractFixture, leaseMatchesWrapper } from './service-contract-controls-support/mod.ts';
/// ```
mod service_contract_controls_support;

/// Import the fixture reader and all contract guards.
/// What:
///     `service_contract_fixture` parses the reference and the guard functions decide equality,
/// socket fit,
/// word match and dispatch acceptance.
/// Why:
///     The tests compare live production values through those named checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceContractFixture, leaseMatchesWrapper } from './support.ts';
/// ```
use service_contract_controls_support::fixture::service_contract_fixture;
use service_contract_controls_support::guards::{
    consumed_service_options,
    dispatch_accepts_words,
    instance_name_matches,
    lease_matches_wrapper,
    library_claim_lease_milliseconds,
    service_words_match,
    socket_path_fits_wrapper_limit,
};

/// Import the scenario lease constants and production recovery guard.
/// What:
///     `CLAIM_LEASE_MS`,
/// `CLAIM_RECOVERY_BUDGET_MS` and `claim_recovery_budget_fits` are the e2e lease
///     declarations and the existing bound check.
/// Why:
///     The lease controls compare these values with the linked wrapper lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLAIM_LEASE_MS, CLAIM_RECOVERY_BUDGET_MS } from './scenario-service-kill-fixture.ts';
/// ```
use git_policy_cli_e2e::scenario_claim_settlement::claim_recovery_budget_fits;
use git_policy_cli_e2e::workload_service_death::{
    CLAIM_LEASE_MS,
    CLAIM_RECOVERY_BUDGET_MS,
};

/// Import the scenario timeout.
/// What:
///     `SCENARIO_TIMEOUT_MS` bounds one scenario workload in milliseconds.
/// Why:
///     The recovery budget must stay below this timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCENARIO_TIMEOUT_MS } from './scenario-model-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_types::SCENARIO_TIMEOUT_MS;

/// Import the service path and catalog functions.
/// What:
///     `instance_of`,
/// `scenario_runtime_directory`,
/// `scenario_socket_directory` and `scenario_catalog` recompute the scenario socket paths from the live catalog.
/// Why:
///     The socket length control must cover the actual catalog and production instance
///     naming rather than a single hand-picked path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scenarioRuntimeDirectory } from './service-fixture.ts';
/// import { instanceOf } from './service-launch-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_catalog::scenario_catalog;
use git_policy_cli_e2e::concurrent_service_paths::{
    instance_of,
    path_bytes,
    scenario_runtime_directory,
    scenario_socket_directory,
};

/// Import the service model and launcher argument builder.
/// What:
///     `SERVICE_MODE_WORDS` is the launcher's alias of the wrapper service words and
///     `service_arguments` builds the complete launch argument vector.
/// Why:
///     The word controls prove the compiled constants and resulting arguments match the dispatch consumption.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_MODE_WORDS, spawnService } from './service-launch-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_service_launch::service_arguments;
use git_policy_cli_e2e::concurrent_service_model::SERVICE_MODE_WORDS;

/// Import the wrapper's service words and socket bound.
/// What:
///     `SERVICE_WORDS` is the production dispatch word list and `LONGEST_SOCKET_PATH`
///     is the kernel's path bound minus its terminator.
/// Why:
///     The controls assert the live wrapper definitions rather than source-text copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_WORDS } from '../../cli/src/.../service_main.rs';
/// ```
use git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::LONGEST_SOCKET_PATH;

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows fixed root and socket inputs and `PathBuf` owns computed paths.
/// Why:
///     The socket loop passes computed runtime and root values to the path functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Borrow every string in a fixture word list as a `&str`.
/// Why:
///  The word guards compare borrowed slices without cloning the fixture values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = fixtureWords.map((word) => word);
/// ```
fn borrowed_words(words: &[String]) -> Vec<&str> {
    // What: Map each owned string to a borrowed view of its text.
    // Why: The service word guards accept slices of borrowed text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words.map((word) => word);
    // ```
    return words.iter().map(|word| return word.as_str()).collect();
}

/// What:
///  Check the scenario lease constant equals the wrapper's claim lease.
/// Why:
///  A wrapper lease increase below the recovery budget kept both old bounds green,
///  while the scenario wait would no longer match the service's claim lease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(CLAIM_LEASE_MS).toBe(await serviceClaimLease());
/// ```
#[test]
fn claim_lease_equals_the_library_claim_lease() {
    // What: Read the committed TypeScript lease reference.
    // Why: The fixture records the current equality and the changed-lease control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = serviceContractFixture().lease;
    // ```
    let fixture = service_contract_fixture();
    let lease = fixture.lease;
    // What: Convert the linked wrapper's claim lease to whole milliseconds.
    // Why: The scenario constant is a millisecond count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const libraryLease = Number(CLAIM_LEASE);
    // ```
    let library_lease: u64 = library_claim_lease_milliseconds();
    // What: Check the captured TypeScript values still match each other and the live code.
    // Why: A stale fixture must fail before the contract is judged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reference.equals).toBe(true);
    // expect(reference.claimLeaseMs).toBe(CLAIM_LEASE_MS);
    // expect(reference.serviceClaimLeaseMs).toBe(libraryLease);
    // ```
    assert!(lease.equals);
    assert_eq!(lease.claim_lease_ms, CLAIM_LEASE_MS);
    assert_eq!(lease.service_claim_lease_ms, library_lease);
    // What: Hold the scenario lease directly to the linked wrapper lease.
    // Why: An increased wrapper lease below the recovery budget must fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(CLAIM_LEASE_MS).toBe(libraryLease);
    // ```
    assert!(lease_matches_wrapper(CLAIM_LEASE_MS, library_lease));
    assert_eq!(CLAIM_LEASE_MS, library_lease);
    // What: Feed the captured increased lease to the same equality guard.
    // Why: The local broken control proves the guard changes its verdict on drift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(leaseMatchesWrapper(CLAIM_LEASE_MS, reference.changedLeaseControl.serviceClaimLeaseMs)).toBe(false);
    // ```
    let changed_lease: u64 = lease.changed_lease_control.service_claim_lease_ms;
    assert!(!lease_matches_wrapper(CLAIM_LEASE_MS, changed_lease));
    assert_ne!(CLAIM_LEASE_MS, changed_lease);
    // What: Confirm the broken lease still passes the old bounds.
    // Why: That is the gap this direct equality control closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reference.changedLeaseControl.budgetOutlastsLease).toBe(true);
    // expect(reference.changedLeaseControl.budgetFitsTimeout).toBe(true);
    // expect(reference.changedLeaseControl.equals).toBe(false);
    // ```
    assert!(lease.changed_lease_control.budget_outlasts_lease);
    assert!(lease.changed_lease_control.budget_fits_timeout);
    assert!(!lease.changed_lease_control.equals);
    // What: Check the captured margin still explains the recovery budget.
    // Why: The recovery budget is the lease plus that margin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(CLAIM_RECOVERY_BUDGET_MS).toBe(lease.claimLeaseMs + lease.claimRecoveryMarginMs);
    // ```
    assert_eq!(
        lease.claim_recovery_budget_ms,
        lease.claim_lease_ms + lease.claim_recovery_margin_ms
    );
}

/// What:
///  Check the recovery budget outlasts the live lease and fits the scenario timeout.
/// Why:
///  A restarted service cannot recover claims before the lease ends and the wait must finish inside one scenario run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(CLAIM_RECOVERY_BUDGET_MS).toBeGreaterThan(await serviceClaimLease());
/// expect(CLAIM_RECOVERY_BUDGET_MS).toBeLessThan(SCENARIO_TIMEOUT_MS);
/// ```
#[test]
fn claim_recovery_budget_outlasts_the_lease_and_fits_the_scenario_timeout() {
    // What: Read the fixture and live wrapper lease in milliseconds.
    // Why: The fixture checks staleness while the live lease feeds the guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = serviceContractFixture().lease;
    // const lease = libraryClaimLeaseMilliseconds();
    // ```
    let fixture = service_contract_fixture();
    let lease = fixture.lease;
    let library_lease: u64 = library_claim_lease_milliseconds();
    // What: Check the captured values match the live e2e constants.
    // Why: The comparison must use the current scenario timeout and budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(lease.claimRecoveryBudgetMs).toBe(CLAIM_RECOVERY_BUDGET_MS);
    // expect(lease.scenarioTimeoutMs).toBe(SCENARIO_TIMEOUT_MS);
    // ```
    assert_eq!(lease.claim_recovery_budget_ms, CLAIM_RECOVERY_BUDGET_MS);
    assert_eq!(lease.scenario_timeout_ms, SCENARIO_TIMEOUT_MS);
    // What: Check the allowed budget through both the live bound and the production guard.
    // Why: One assertion names the lease and timeout order and the other exercises the guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(CLAIM_RECOVERY_BUDGET_MS > libraryLease).toBe(true);
    // expect(CLAIM_RECOVERY_BUDGET_MS < SCENARIO_TIMEOUT_MS).toBe(true);
    // expect(claimRecoveryBudgetFits(CLAIM_RECOVERY_BUDGET_MS, SCENARIO_TIMEOUT_MS)).toBe(true);
    // ```
    assert!(CLAIM_RECOVERY_BUDGET_MS > library_lease);
    // What: Check the two declared scenario constants stay ordered at compile time.
    // Why: Both values are declarations, so clippy asks for the constant comparison in a const block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(CLAIM_RECOVERY_BUDGET_MS).toBeLessThan(SCENARIO_TIMEOUT_MS);
    // ```
    const { assert!(CLAIM_RECOVERY_BUDGET_MS < SCENARIO_TIMEOUT_MS) };
    assert!(claim_recovery_budget_fits(
        CLAIM_RECOVERY_BUDGET_MS,
        SCENARIO_TIMEOUT_MS
    ));
    // What: Feed rejected budgets equal to the lease and the timeout to the production guard.
    // Why: The local broken controls prove the guard rejects both boundary violations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(claimRecoveryBudgetFits(libraryLease, SCENARIO_TIMEOUT_MS)).toBe(false);
    // expect(claimRecoveryBudgetFits(SCENARIO_TIMEOUT_MS, SCENARIO_TIMEOUT_MS)).toBe(false);
    // ```
    assert!(!claim_recovery_budget_fits(
        library_lease,
        SCENARIO_TIMEOUT_MS
    ));
    assert!(!claim_recovery_budget_fits(
        SCENARIO_TIMEOUT_MS,
        SCENARIO_TIMEOUT_MS
    ));
    // What: Check the fixture recorded the allowed bounds too.
    // Why: A changed captured verdict is a difference from the TypeScript oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(lease.budgetOutlastsLease).toBe(true);
    // expect(lease.budgetFitsTimeout).toBe(true);
    // ```
    assert!(lease.budget_outlasts_lease);
    assert!(lease.budget_fits_timeout);
}

/// What:
///  Check the pinned worktree vector hashes to the captured instance name.
/// Why:
///  The suite names each service with the wrapper's FNV-1a instance name,
///  and a rewritten path must change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await instanceOf(VECTOR_PATH)).toBe(VECTOR_NAME);
/// ```
#[test]
fn instance_name_matches_the_wrapper_vector() {
    // What: Read the launch reference.
    // Why: It carries the vector path, expected name and rewritten control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = serviceContractFixture().launch;
    // ```
    let fixture = service_contract_fixture();
    let launch = fixture.launch;
    // What: Compute the instance name of the captured vector path.
    // Why: The result must match the wrapper vector and fixture value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = await instanceOf(launch.vectorPath);
    // expect(actual).toBe(launch.vectorName);
    // ```
    let actual: String = instance_of(Path::new(launch.vector_path.as_str()));
    assert!(instance_name_matches(
        launch.vector_name.as_str(),
        actual.as_str()
    ));
    assert_eq!(actual, launch.vector_name);
    // What: Compute the instance name of the rewritten path.
    // Why: The local broken control must change the name and fail the same guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rewritten = await instanceOf(launch.vectorPathRewritten);
    // expect(rewritten).toBe(launch.vectorNameRewritten);
    // expect(rewritten).not.toBe(launch.vectorName);
    // ```
    let rewritten: String = instance_of(Path::new(launch.vector_path_rewritten.as_str()));
    assert!(!instance_name_matches(
        launch.vector_name.as_str(),
        rewritten.as_str()
    ));
    assert_eq!(rewritten, launch.vector_name_rewritten);
    assert_ne!(rewritten, launch.vector_name);
}

/// What:
///  Check every catalog scenario socket path fits the wrapper socket limit.
/// Why:
///  The scenario service listens on a Unix socket whose path the suite builds from the runtime directory,
///  socket folder,
///  instance and suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longest = Math.max(...SCENARIO_CATALOG.map((scenario) => Buffer.byteLength(`${scenarioRuntimeDirectory(`/work/2.55.0/${scenario.name}`)}/monochromatic-git-policy-cli/${VECTOR_NAME}.sock`)));
/// expect(longest).toBeLessThanOrEqual(SOCKET_PATH_LIMIT);
/// ```
#[test]
fn every_catalog_scenario_socket_fits_the_longest_socket_path() {
    // What: Read the launch reference and live scenario catalog.
    // Why: Each catalog scenario is checked against the captured oracle and wrapper bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = serviceContractFixture().launch;
    // const catalog = SCENARIO_CATALOG;
    // ```
    let fixture = service_contract_fixture();
    let launch = fixture.launch;
    let catalog = scenario_catalog();
    // What: Check the captured socket limit and row count match the live sources.
    // Why: A stale fixture must not hide a missing or added scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(launch.socketPathLimit).toBe(LONGEST_SOCKET_PATH);
    // expect(launch.catalog.length).toBe(catalog.length);
    // ```
    assert_eq!(LONGEST_SOCKET_PATH, launch.socket_path_limit);
    assert_eq!(launch.catalog.len(), catalog.len());
    // What: Track the longest recomputed socket path across the catalog.
    // Why: The captured longest row and every row's byte bound are checked together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let longestBytes = 0;
    // let longestScenario = '';
    // ```
    let mut longest_bytes: usize = 0;
    let mut longest_scenario: String = String::new();
    for (definition, row) in catalog.iter().zip(launch.catalog.iter()) {
        // What: Check the scenario name and root text match the fixture row.
        // Why: Both implementations must name the same scenario root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(definition.name).toBe(row.name);
        // const root = `${launch.scenarioRootPrefix}${definition.name}`;
        // expect(root).toBe(row.root);
        // ```
        assert_eq!(definition.name, row.name);
        let root_text: String = format!("{}{}", launch.scenario_root_prefix, definition.name);
        assert_eq!(root_text, row.root);
        let root: PathBuf = PathBuf::from(root_text.as_str());
        // What: Recompute the runtime and socket directory from the production functions.
        // Why: The path formula must match the TypeScript capture for every scenario.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runtime = scenarioRuntimeDirectory(root);
        // expect(runtime).toBe(row.runtime);
        // ```
        let runtime: PathBuf = scenario_runtime_directory(root.as_path());
        assert_eq!(runtime.to_string_lossy(), row.runtime.as_str());
        let socket_directory: PathBuf = scenario_socket_directory(runtime.as_path());
        // What: Check the socket directory ends in the captured folder name.
        // Why: The service binds its socket under the program's fixed socket directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(socketDirectory).toBe(join(runtime, launch.socketDirectoryName));
        // ```
        assert_eq!(
            socket_directory,
            runtime.join(launch.socket_directory_name.as_str())
        );
        // What: Join the vector instance socket name under the socket directory.
        // Why: The completed socket path is what the service would bind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const socket = join(socketDirectory, `${VECTOR_NAME}.sock`);
        // expect(socket).toBe(row.socket);
        // ```
        let socket: PathBuf = socket_directory.join(format!("{}.sock", launch.vector_name));
        assert_eq!(socket.to_string_lossy(), row.socket.as_str());
        // What: Measure the socket bytes and check the fixture and wrapper limits.
        // Why: The metadata name cannot exceed the kernel's socket address field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(Buffer.byteLength(socket)).toBe(row.socketBytes);
        // expect(Buffer.byteLength(socket)).toBeLessThanOrEqual(LONGEST_SOCKET_PATH);
        // ```
        let bytes: usize = path_bytes(socket.as_path()).len();
        assert_eq!(bytes, row.socket_bytes);
        assert!(socket_path_fits_wrapper_limit(socket.as_path()));
        assert!(bytes <= LONGEST_SOCKET_PATH);
        if bytes > longest_bytes {
            longest_bytes = bytes;
            longest_scenario = definition.name.clone();
        }
    }
    // What: Compare the computed longest row with the fixture summary.
    // Why: The summary must name a real scenario and byte length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(longestBytes).toBe(launch.longestSocketBytes);
    // expect(longestScenario).toBe(launch.longestScenario);
    // ```
    assert_eq!(longest_bytes, launch.longest_socket_bytes);
    assert_eq!(longest_scenario, launch.longest_scenario);
    // What: Recompute the planted overlong control socket path.
    // Why: The same guard must reject a path one byte past the wrapper limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = scenarioRuntimeDirectory(launch.overlongControl.root);
    // const socket = join(scenarioSocketDirectory(runtime), `${VECTOR_NAME}.sock`);
    // ```
    let overlong_runtime: PathBuf =
        scenario_runtime_directory(Path::new(launch.overlong_control.root.as_str()));
    assert_eq!(
        overlong_runtime.to_string_lossy(),
        launch.overlong_control.runtime.as_str()
    );
    let overlong_socket: PathBuf = scenario_socket_directory(overlong_runtime.as_path())
        .join(format!("{}.sock", launch.vector_name));
    assert_eq!(
        overlong_socket.to_string_lossy(),
        launch.overlong_control.socket.as_str()
    );
    // What: Check the control exceeds the limit and the guard rejects it.
    // Why: This proves the catalog socket assertion is not vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pathBytes(overlongSocket).length).toBe(LONGEST_SOCKET_PATH + 1);
    // expect(socketPathFitsWrapperLimit(overlongSocket)).toBe(false);
    // expect(launch.overlongControl.exceedsLimit).toBe(true);
    // ```
    assert_eq!(
        path_bytes(overlong_socket.as_path()).len(),
        launch.overlong_control.socket_bytes
    );
    assert_eq!(
        launch.overlong_control.socket_bytes,
        LONGEST_SOCKET_PATH + 1
    );
    assert!(!socket_path_fits_wrapper_limit(overlong_socket.as_path()));
    assert!(launch.overlong_control.exceeds_limit);
}

/// What:
///  Check the launcher service words match the Rust dispatch and resulting arguments.
/// Why:
///  A launcher whose words differ from the wrapper dispatch starts nothing,
///  while the compiled constants and built arguments supply one consumed prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([...SERVICE_MODE_WORDS]).toEqual([...rustWords({ source: rustSource, names: namesSource })]);
/// ```
#[test]
fn launcher_service_words_match_the_rust_dispatch_and_arguments() {
    // What: Read the mode word reference and borrow its two word lists.
    // Why: The launcher and Rust-captured words are compared through the same guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reference = serviceContractFixture().serviceModeWords;
    // ```
    let fixture = service_contract_fixture();
    let mode_words = fixture.service_mode_words;
    let launcher_words: Vec<&str> = borrowed_words(&mode_words.launcher_words);
    let captured_words: Vec<&str> = borrowed_words(&mode_words.rust_words);
    // What: Check the captured equality and compare both live declarations with the fixture.
    // Why: The compiled alias and production dispatch constant must agree in both directions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(modeWords.launcherEqualsRust).toBe(true);
    // expect(SERVICE_MODE_WORDS).toEqual(modeWords.launcherWords);
    // expect(SERVICE_WORDS).toEqual(modeWords.rustWords);
    // ```
    assert!(mode_words.launcher_equals_rust);
    assert!(service_words_match(
        launcher_words.as_slice(),
        captured_words.as_slice()
    ));
    assert_eq!(SERVICE_MODE_WORDS, launcher_words.as_slice());
    assert_eq!(SERVICE_WORDS, captured_words.as_slice());
    assert_eq!(SERVICE_MODE_WORDS, SERVICE_WORDS);
    // What: Build the complete launch arguments with the production builder.
    // Why: The launcher passes these exact words and option pairs to the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = [...SERVICE_MODE_WORDS, '--journal', journal, '--git', git, '--path', socket, '--instance', instance];
    // ```
    let journal: &str = "/work/journal";
    let git: &str = "/usr/bin/git";
    let socket: &str = "/work/socket.sock";
    let instance: &str = fixture.launch.vector_name.as_str();
    let arguments: Vec<String> = service_arguments(
        Path::new(journal),
        Path::new(git),
        Path::new(socket),
        instance,
    );
    // What: Check the leading arguments are the compiled service words.
    // Why: A changed prefix word would make the release dispatch not accept the launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arguments.slice(0, SERVICE_WORDS.length)).toEqual(SERVICE_WORDS);
    // ```
    assert_eq!(
        arguments.get(..SERVICE_WORDS.len()),
        Some(launcher_words.as_slice())
            .map(|words| {
                return words
                    .iter()
                    .map(|word| return (*word).to_owned())
                    .collect::<Vec<String>>();
            })
            .as_deref()
    );
    // What: Consume the complete arguments through the production dispatch and option reader.
    // Why: The resulting option list must be the six option words and values in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(serviceOptions(arguments)).toEqual(['--journal', journal, '--git', git, '--path', socket, '--instance', instance]);
    // ```
    assert!(dispatch_accepts_words(SERVICE_WORDS));
    let expected_options: Vec<String> = vec![
        String::from("--journal"),
        String::from(journal),
        String::from("--git"),
        String::from(git),
        String::from("--path"),
        String::from(socket),
        String::from("--instance"),
        String::from(instance),
    ];
    assert_eq!(
        consumed_service_options(arguments.as_slice())
            .expect("launcher arguments select service mode"),
        expected_options
    );
    // What: Feed the captured changed words to the same guards.
    // Why: The local broken control proves the equality and dispatch verdicts can fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SERVICE_WORDS).not.toEqual(modeWords.changedWord.words);
    // ```
    let changed_words: Vec<&str> = borrowed_words(&mode_words.changed_word.words);
    assert!(mode_words.changed_word.differs);
    assert!(!service_words_match(
        captured_words.as_slice(),
        changed_words.as_slice()
    ));
    assert!(!dispatch_accepts_words(changed_words.as_slice()));
}

/// What:
///  Check a changed service word changes the equality and dispatch verdicts.
/// Why:
///  The captured-word check must fail when a dispatch word is renamed,
///  not only report success on the current spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([...SERVICE_MODE_WORDS]).not.toEqual([...rustWords({ source: rustSource.replace('"run"', '"serve"'), names: namesSource })]);
/// ```
#[test]
fn a_changed_service_word_changes_the_verdict() {
    // What: Read the posted changed-word control.
    // Why: Its words are the TypeScript test's renamed Rust word list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changed = serviceContractFixture().serviceModeWords.changedWord;
    // ```
    let fixture = service_contract_fixture();
    let mode_words = fixture.service_mode_words;
    let expected_words: Vec<&str> = borrowed_words(&mode_words.rust_words);
    let changed_words: Vec<&str> = borrowed_words(&mode_words.changed_word.words);
    // What: Split the captured replacement into its original and changed words.
    // Why: The local broken list is derived from the same replacement the TypeScript test used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [originalWord, replacementWord] = changed.replacement.split(' -> ');
    // ```
    let (original_word, replacement_word): (&str, &str) =
        match mode_words.changed_word.replacement.split_once(" -> ") {
            Some((before, after)) => (before, after),
            None => panic!("the changed word names both words"),
        };
    // What: Rebuild the changed list from the production words and the captured replacement.
    // Why: The fixture words and the local mutation must agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rebuilt = expected.map((word) => word === originalWord ? replacementWord : word);
    // expect(rebuilt).toEqual(changed.words);
    // ```
    let rebuilt_words: Vec<&str> = expected_words
        .iter()
        .map(|word| {
            if *word == original_word {
                return replacement_word;
            }
            return *word;
        })
        .collect();
    assert_eq!(rebuilt_words, changed_words);
    // What: Check the changed list has the same length and differs in a word.
    // Why: Replacing one word must be a real difference rather than a formatting change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(changed.differs).toBe(true);
    // expect(changed.words.length).toBe(expected.length);
    // expect(changed.words.some((word, at) => word !== expected[at])).toBe(true);
    // ```
    assert!(mode_words.changed_word.differs);
    assert_eq!(changed_words.len(), expected_words.len());
    assert!(
        changed_words
            .iter()
            .zip(expected_words.iter())
            .any(|(changed, original)| return changed != original)
    );
    // What: Ask the word equality guard and production dispatch about both lists.
    // Why: The unchanged list must still pass while the changed list changes both verdicts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(serviceWordsMatch(expected, changed.words)).toBe(false);
    // expect(dispatchAcceptsWords(changed.words)).toBe(false);
    // expect(serviceWordsMatch(SERVICE_WORDS, expected)).toBe(true);
    // expect(dispatchAcceptsWords(SERVICE_WORDS)).toBe(true);
    // ```
    assert!(!service_words_match(
        expected_words.as_slice(),
        changed_words.as_slice()
    ));
    assert!(!dispatch_accepts_words(changed_words.as_slice()));
    assert!(service_words_match(
        SERVICE_WORDS,
        expected_words.as_slice()
    ));
    assert!(dispatch_accepts_words(SERVICE_WORDS));
    // What: Check the changed list differs from the live production words too.
    // Why: The local broken control must fail against the linked declaration rather than only the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(changed.words).not.toEqual([...SERVICE_WORDS]);
    // ```
    assert_ne!(changed_words.as_slice(), SERVICE_WORDS);
}

/// What:
///  Check a malformed element is refused and never guessed into a service start.
/// Why:
///  The TypeScript parser was removed,
///  so the replacement proof runs over compiled constants and the resulting arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => rustWords({ source: rustSource.replace('"service"', 'SERVICE_NOUN'), names: namesSource })).toThrow('does not read');
/// ```
#[test]
fn a_malformed_service_word_is_refused_and_not_guessed() {
    // What: Read the malformed-element reference.
    // Why: It records the removed parser refusal and the original and replacement words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const malformed = serviceContractFixture().serviceModeWords.malformedElement;
    // ```
    let fixture = service_contract_fixture();
    let mode_words = fixture.service_mode_words;
    let malformed = mode_words.malformed_element;
    // What: Split the captured replacement text into the original and malformed word.
    // Why: The malformed token comes from the TypeScript control input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [originalWord, malformedWord] = malformed.replacement.split(' -> ');
    // ```
    let (original_word, malformed_word): (&str, &str) =
        match malformed.replacement.split_once(" -> ") {
            Some((before, after)) => (before, after),
            None => panic!("the malformed element names both words"),
        };
    // What: Check the captured parser refusal is recorded.
    // Why: The fixture still documents what the removed TypeScript parser rejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(malformed.refused).toBe(true);
    // expect(malformed.error.message).toContain('does not read');
    // ```
    assert!(malformed.refused);
    assert_eq!(malformed.error.name, "Error");
    assert!(malformed.error.message.contains("does not read"));
    // What: Replace the original compiled word with the malformed token.
    // Why: This is the local broken list a parser would have refused rather than guessed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const malformedWords = modeWords.rustWords.map((word) => word === originalWord ? malformedWord : word);
    // ```
    let expected_words: Vec<&str> = borrowed_words(&mode_words.rust_words);
    let malformed_words: Vec<&str> = expected_words
        .iter()
        .map(|word| {
            if *word == original_word {
                return malformed_word;
            }
            return *word;
        })
        .collect();
    // What: Check the malformed token is absent from the compiled production words.
    // Why: No declaration can silently contain the unquoted-style element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SERVICE_WORDS.includes(malformedWord)).toBe(false);
    // ```
    assert!(!SERVICE_WORDS.contains(&malformed_word));
    // What: Build arguments from the malformed list and show dispatch refuses them.
    // Why: The compiled constants and their consumption never guess a replacement word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(dispatchAcceptsWords(malformedWords)).toBe(false);
    // expect(consumedServiceOptions(malformedWords)).toThrow();
    // ```
    assert!(!service_words_match(
        expected_words.as_slice(),
        malformed_words.as_slice()
    ));
    assert!(!dispatch_accepts_words(malformed_words.as_slice()));
    let malformed_arguments: Vec<String> = malformed_words
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let refusal: String = consumed_service_options(malformed_arguments.as_slice())
        .expect_err("malformed service words are refused before the options are read");
    assert!(refusal.contains("do not select"));
    // What: Check the production argument builder never emits the malformed token.
    // Why: The resulting arguments come only from compiled constants and fixed flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(serviceArguments(journal, git, socket, instance)).not.toContain(malformedWord);
    // ```
    let arguments: Vec<String> = service_arguments(
        Path::new("/work/journal"),
        Path::new("/usr/bin/git"),
        Path::new("/work/socket.sock"),
        fixture.launch.vector_name.as_str(),
    );
    assert!(
        !arguments
            .iter()
            .any(|argument| return argument == malformed_word)
    );
    let allowed_refusal: Option<Vec<String>> = consumed_service_options(arguments.as_slice()).ok();
    assert!(allowed_refusal.is_some());
}
