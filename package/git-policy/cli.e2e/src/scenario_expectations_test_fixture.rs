//! What:
//!  Typed loading of the committed scenario expectation reference corpus.
//! Why:
//!  Fixture controls share one parser for recipes,
//!  inputs and expected outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync('fixtures/scenario-expectations/scenario-expectations.json', 'utf8'))
//! ```

/// Import the shared ledger attempt record.
/// What:
///     `AttemptRecord` is the amend attempt stored in each fixture input.
/// Why:
///     The test replay passes the same shared record the production expectation reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;

/// Import deserialization for the typed fixture document.
/// What:
///     `Deserialize` builds fixture records from the committed JSON text.
/// Why:
///     One typed loader replaces untyped JSON indexing in the fixture controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::Deserialize;

/// The committed fixture JSON text.
/// What:
///     `scenario-expectations.json` is embedded at compile time.
/// Why:
///     Tests read the durable oracle without depending on the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/scenario-expectations/scenario-expectations.json', 'utf8')
/// ```
const FIXTURE_TEXT: &str = include_str!(
    "../fixtures/scenario-expectations/scenario-expectations.json"
);

/// What:
///  Source revision and runtime versions of the capture.
/// Why:
///  The fixture names the TypeScript commit and tools that produced it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Source = { revision: string; files: string[]; node: string; git: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureSource {
    /// Checkout revision the capture ran from.
    pub(crate) revision: String,
    /// Captured TypeScript file paths.
    pub(crate) files: Vec<String>,
    /// Node runtime version string.
    pub(crate) node: String,
    /// Git version string.
    pub(crate) git: String,
}

/// What:
///  Normalization limits recorded with the corpus.
/// Why:
///  The fixture states which fields were replaced and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Normalization = { fields: string[]; note: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureNormalization {
    /// Field descriptions that were normalized.
    pub(crate) fields: Vec<String>,
    /// Explanation of the normalization limits.
    pub(crate) note: String,
}

/// What:
///  The complete committed fixture document.
/// Why:
///  Tests loop over its cases and check the capture metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { schemaVersion: number; source: Source; normalization: Normalization; cases: Case[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureDocument {
    /// Fixture schema version.
    pub(crate) schema_version: u32,
    /// Capture source metadata.
    pub(crate) source: FixtureSource,
    /// Normalization limits.
    pub(crate) normalization: FixtureNormalization,
    /// Captured expectation cases in fixture order.
    pub(crate) cases: Vec<FixtureCase>,
}

/// What:
///  One captured `amendLandedSafely` call.
/// Why:
///  It carries the repository recipe,
///  amend input and expected result or error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Case = { name: string; operation: string; repository: Repository; input: Input; expected: Expected };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureCase {
    /// Unique case name used in assertions and temporary folders.
    pub(crate) name: String,
    /// Captured operation name.
    pub(crate) operation: String,
    /// Recipe for the disposable repository.
    pub(crate) repository: FixtureRepository,
    /// Requested base and amend attempt input.
    pub(crate) input: FixtureInput,
    /// Captured verdict or rejection text.
    pub(crate) expected: FixtureExpected,
}

/// What:
///  The amend input of one captured case.
/// Why:
///  The requested base and attempt record are resolved and passed to the expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = { requestedBase: string; amend: AttemptRecord };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FixtureInput {
    /// Requested base commit symbol or literal.
    pub(crate) requested_base: String,
    /// Finished amend attempt with a symbolic head before invocation.
    pub(crate) amend: AttemptRecord,
}

/// What:
///  The expected result of one captured case.
/// Why:
///  Success cases compare a verdict record and rejection cases compare error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; holds: boolean; detail: string } | { error: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum FixtureExpected {
    /// Expected named expectation verdict.
    Verdict(
        /// The expected name,
        /// holds flag and detail of one successful call.
        FixtureVerdictExpected,
    ),
    /// Expected rejection text.
    Error(
        /// The expected rejection sentence of one refused call.
        FixtureErrorExpected,
    ),
}

/// What:
///  Expected expectation record for a successful call.
/// Why:
///  The test compares name,
///  holds and detail exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VerdictExpected = { name: string; holds: boolean; detail: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FixtureVerdictExpected {
    /// Expected expectation name.
    pub(crate) name: String,
    /// Expected holds flag.
    pub(crate) holds: bool,
    /// Expected failure detail.
    pub(crate) detail: String,
}

/// What:
///  Expected rejection text for a failed call.
/// Why:
///  Read failures propagate unchanged from the observation boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ErrorExpected = { error: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FixtureErrorExpected {
    /// Expected normalized error message.
    pub(crate) error: String,
}

/// What:
///  One disposable repository recipe.
/// Why:
///  It says whether Git is initialized and which operations build commits and branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'git'; defaultBranch: string; operations: Operation[] } | { kind: 'plain' }
/// ```
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum FixtureRepository {
    /// A Git repository initialized with a default branch and built by operations.
    Git {
        /// Initial branch name.
        #[serde(rename = "defaultBranch")]
        default_branch: String,
        /// Ordered recipe operations.
        operations: Vec<FixtureOperation>,
    },
    /// A plain directory that is not a Git repository.
    Plain,
}

/// What:
///  One repository recipe operation.
/// Why:
///  Materialization replays the same writes,
///  commits,
///  branches,
///  checkouts and merges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Operation = { kind: 'write' | 'delete' | 'commit' | 'branch' | 'checkout' | 'checkoutOrphan' | 'merge'; ... };
/// ```
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum FixtureOperation {
    /// Write one worktree file with exact bytes.
    Write {
        /// Repository-relative path.
        path: String,
        /// Exact file bytes.
        bytes: Vec<u8>,
    },
    /// Remove one worktree file.
    Delete {
        /// Repository-relative path.
        path: String,
    },
    /// Commit all worktree changes with a symbolic name.
    Commit {
        /// Symbolic commit name.
        name: String,
        /// Exact commit message.
        message: String,
        /// Whether an empty commit is allowed.
        #[serde(rename = "allowEmpty")]
        allow_empty: bool,
    },
    /// Create a branch at the current commit or a named commit symbol.
    Branch {
        /// Branch name.
        name: String,
        /// Optional commit symbol the branch starts at.
        #[serde(rename = "ref", default)]
        reference: Option<String>,
    },
    /// Check out an existing branch.
    Checkout {
        /// Branch name.
        branch: String,
    },
    /// Check out a new orphan branch keeping the current tree staged.
    CheckoutOrphan {
        /// New branch name.
        branch: String,
    },
    /// Merge another branch with a merge commit message and symbolic name.
    Merge {
        /// Symbolic merge commit name.
        name: String,
        /// Branch merged into the current branch.
        branch: String,
        /// Exact merge commit message.
        message: String,
    },
}

/// What:
///  Load the committed scenario expectation fixture document.
/// Why:
///  Every fixture control reads the same typed corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(FIXTURE_TEXT)
/// ```
pub(crate) fn load_fixture() -> FixtureDocument {
    // What: Parse the embedded JSON into typed fixture records.
    // Why: A malformed committed fixture fails loudly before any repository is built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(FIXTURE_TEXT);
    // ```
    return serde_json::from_str(FIXTURE_TEXT)
        .expect("the scenario expectation fixture is JSON");
}
