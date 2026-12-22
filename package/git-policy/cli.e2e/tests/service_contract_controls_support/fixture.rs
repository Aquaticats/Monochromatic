//! What:
//!  Typed records for the captured service word and lease contract fixture.
//! Why:
//!  The controls read named fields instead of untyped JSON lookups and catch any
//!  mismatch with the current TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync('fixtures/complete-service-word-and-lease-controls/service_contract_cases.json', 'utf8'))
//! ```

/// Import the JSON deserializer derive.
/// What:
///     `Deserialize` builds the typed records from the committed JSON document.
/// Why:
///     The fixture fields stay typed without a separate hand-written parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse returns plain objects; TypeScript uses a type assertion or parser.
/// ```
use serde::Deserialize;

/// What:
///  The whole committed fixture document with its three contract sections.
/// Why:
///  Every control reads only its section while one fixture file remains the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceContractFixture = { lease: LeaseFixture; launch: LaunchFixture; serviceModeWords: ServiceModeWordsFixture };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ServiceContractFixture {
    /// The captured claim lease values and changed-lease control.
    pub lease: LeaseFixture,
    /// The captured instance,
    /// socket path and overlong socket control.
    pub launch: LaunchFixture,
    /// The captured launcher words,
    /// changed word and malformed element.
    pub service_mode_words: ServiceModeWordsFixture,
}

/// What:
///  The claim lease values captured from the TypeScript test.
/// Why:
///  The direct equality control compares the scenario constant and the wrapper library lease here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeaseFixture = { claimLeaseMs: number; serviceClaimLeaseMs: number; equals: boolean; claimRecoveryBudgetMs: number; scenarioTimeoutMs: number; changedLeaseControl: ChangedLeaseControl };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaseFixture {
    /// The lease in milliseconds held by the scenario fixture.
    pub claim_lease_ms: u64,
    /// The lease in milliseconds the TypeScript test parsed from the wrapper source.
    pub service_claim_lease_ms: u64,
    /// Whether those two captured values were equal.
    pub equals: bool,
    /// The recovery margin in milliseconds beyond the lease.
    pub claim_recovery_margin_ms: u64,
    /// The total recovery budget in milliseconds.
    pub claim_recovery_budget_ms: u64,
    /// The scenario timeout in milliseconds.
    pub scenario_timeout_ms: u64,
    /// Whether the budget outlasts the captured lease.
    pub budget_outlasts_lease: bool,
    /// Whether the budget fits inside the scenario timeout.
    pub budget_fits_timeout: bool,
    /// A leased value below the recovery budget that breaks equality while keeping both bounds.
    pub changed_lease_control: ChangedLeaseControl,
}

/// What:
///  The planted lease control from the captured fixture.
/// Why:
///  An increased wrapper lease below the recovery budget must change the equality verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangedLeaseControl = { serviceClaimLeaseMs: number; equals: boolean; budgetOutlastsLease: boolean; budgetFitsTimeout: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChangedLeaseControl {
    /// The increased lease in milliseconds.
    pub service_claim_lease_ms: u64,
    /// Whether the scenario constant still equals that increased lease.
    pub equals: bool,
    /// Whether the recovery budget still outlasts that increased lease.
    pub budget_outlasts_lease: bool,
    /// Whether the recovery budget still fits the scenario timeout.
    pub budget_fits_timeout: bool,
}

/// What:
///  The service instance and catalog socket path reference values.
/// Why:
///  The launch controls check the vector instance name and every scenario socket length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaunchFixture = { vectorPath: string; vectorName: string; scenarioRootPrefix: string; socketPathLimit: number; longestSocketBytes: number; catalog: CatalogRow[]; overlongControl: OverlongControl };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LaunchFixture {
    /// The input path whose instance name is pinned.
    pub vector_path: String,
    /// The expected instance name of that path.
    pub vector_name: String,
    /// The same vector path with one extra byte.
    pub vector_path_rewritten: String,
    /// The instance name of the rewritten path.
    pub vector_name_rewritten: String,
    /// The container prefix in which each scenario root sits.
    pub scenario_root_prefix: String,
    /// The socket directory name under the runtime directory.
    pub socket_directory_name: String,
    /// The longest socket path length the wrapper permits.
    pub socket_path_limit: usize,
    /// The longest socket byte length over the catalog rows.
    pub longest_socket_bytes: usize,
    /// The scenario row holding that longest socket path.
    pub longest_scenario: String,
    /// Every catalog scenario's captured root,
    /// runtime,
    /// socket and byte length.
    pub catalog: Vec<CatalogRow>,
    /// A planted control path exactly one byte past the socket limit.
    pub overlong_control: OverlongControl,
}

/// What:
///  One captured catalog scenario path row.
/// Why:
///  The Rust control recomputes the same row from the live catalog and compares each field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CatalogRow = { name: string; root: string; runtime: string; socket: string; socketBytes: number };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogRow {
    /// The catalog scenario name.
    pub name: String,
    /// The scenario root built from the prefix and name.
    pub root: String,
    /// The deterministic runtime directory for that root.
    pub runtime: String,
    /// The socket path for the vector instance under that runtime directory.
    pub socket: String,
    /// The byte length of that socket path.
    pub socket_bytes: usize,
}

/// What:
///  The planted overlong socket path control.
/// Why:
///  The same socket length bound must reject this path rather than accepting every scenario path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OverlongControl = { root: string; runtime: string; socket: string; socketBytes: number; exceedsLimit: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OverlongControl {
    /// The scenario root whose parent was lengthened.
    pub root: String,
    /// The runtime directory computed for that root.
    pub runtime: String,
    /// The socket path computed for the rewritten vector instance.
    pub socket: String,
    /// The byte length of that socket path,
    /// one more than the limit.
    pub socket_bytes: usize,
    /// Whether that byte length exceeds the socket path limit.
    pub exceeds_limit: bool,
}

/// What:
///  The service mode word reference values.
/// Why:
///  The controls compare the compiled constants,
///  dispatch and arguments against these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceModeWordsFixture = { launcherWords: string[]; rustWords: string[]; launcherEqualsRust: boolean; changedWord: ChangedWord; malformedElement: MalformedElement };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ServiceModeWordsFixture {
    /// The words the TypeScript launcher fixture passes.
    pub launcher_words: Vec<String>,
    /// The words parsed from the current Rust declaration by the TypeScript test.
    pub rust_words: Vec<String>,
    /// Whether the launcher and Rust words matched.
    pub launcher_equals_rust: bool,
    /// The planted changed-word control.
    pub changed_word: ChangedWord,
    /// The planted malformed-element control.
    pub malformed_element: MalformedElement,
}

/// What:
///  The changed-word control from the TypeScript capture.
/// Why:
///  Replacing one word must produce different words and a rejected dispatch list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangedWord = { replacement: string; words: string[]; differs: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChangedWord {
    /// The text replacing the original word.
    pub replacement: String,
    /// The changed words.
    pub words: Vec<String>,
    /// Whether the changed words differ from the launcher words.
    pub differs: bool,
}

/// What:
///  The malformed-element refusal from the removed TypeScript parser.
/// Why:
///  The fixture records the exact refusal while the Rust proof uses compiled constants and dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MalformedElement = { replacement: string; refused: boolean; error: { name: string; message: string } };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MalformedElement {
    /// The text replacing the original service word.
    pub replacement: String,
    /// Whether the TypeScript parser refused it.
    pub refused: bool,
    /// The TypeScript error record.
    pub error: RefusalError,
}

/// What:
///  The name and message of the captured parser refusal.
/// Why:
///  The fixture comparison names the exact original rejection without re-running the parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusalError = { name: string; message: string };
/// ```
#[derive(Debug, Deserialize)]
pub(crate) struct RefusalError {
    /// The error class name.
    pub name: String,
    /// The error message.
    pub message: String,
}

/// What:
///  Read the committed service contract fixture.
/// Why:
///  Every control reads one typed document included at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/complete-service-word-and-lease-controls/service_contract_cases.json', 'utf8'))
/// ```
pub(crate) fn service_contract_fixture() -> ServiceContractFixture {
    // What: Parse the included JSON into the typed fixture.
    // Why: A missing or malformed field fails the test before any comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text) as ServiceContractFixture;
    // ```
    return serde_json::from_str(include_str!(
        "../../fixtures/complete-service-word-and-lease-controls/service_contract_cases.json"
    ))
    .expect("the service contract fixture is JSON");
}
