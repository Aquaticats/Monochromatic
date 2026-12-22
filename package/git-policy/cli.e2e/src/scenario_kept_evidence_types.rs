//! What:
//!  The typed records kept-evidence parsing,
//!  judgement and reads exchange.
//! Why:
//!  The TypeScript fixture returns tuples,
//!  optional commit subjects and expectation observations,
//!  and the Rust port keeps those shapes explicit for fixtures and workloads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // types from './scenario-kept-reference-fixture.ts' and './scenario-kept-reference-judge-fixture.ts'
//! ```

/// Import the ordered set type for commit IDs reachable from refs.
/// What:
///     `BTreeSet` is a sorted set of unique strings and is a sibling of `HashSet`
///     and `Vec`.
/// Why:
///     Reachability is a membership question and ordered output keeps fixtures stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reachable = Set<string>;
/// ```
use std::collections::BTreeSet;

/// Import serde's derive traits for captured fixture records.
/// What:
///     `Deserialize` builds records from fixture JSON and `Serialize` writes them
///     for comparisons.
/// Why:
///     The committed reference corpus is the durable oracle for these shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the shared expectation observation record.
/// What:
///     `ExpectationObservation` carries one named holds flag and detail string.
/// Why:
///     Scenario workloads consume expectations in this existing shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectationObservation = { name: string; holds: boolean; detail: string };
/// ```
use crate::commit_invariants_observation::ExpectationObservation;

/// What:
///  One reference of a namespace as `for-each-ref` lists it.
/// Why:
///  The TypeScript fixture returns a readonly pair of name and object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SideReference = readonly [name: string, object: string];
/// ```
pub type SideReference = (String, String);

/// What:
///  One kept reference and what its commit says,
///  or why that commit could not be read.
/// Why:
///  Judgement distinguishes a readable subject from an unreadable object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptReferenceRead = { name: string; object: string; subject?: string; unreadable?: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct KeptReferenceRead {
    /// Full reference name.
    pub name: String,
    /// Object the reference names.
    pub object: String,
    /// Subject of the commit it names,
    /// when readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Why the commit could not be read,
    /// when it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<String>,
}

/// What:
///  One line of the pruned kept reference log.
/// Why:
///  Judgement matches these records by reference and commit and checks the reason word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrunedKeptReference = { reference: string; commit: string; why: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PrunedKeptReference {
    /// Full reference name that was pruned.
    pub reference: String,
    /// Commit the reference named when it was pruned.
    pub commit: String,
    /// Pruning reason word,
    /// such as `reached-a-branch`.
    pub why: String,
}

/// What:
///  The reference and commit a service line says the recovery kept.
/// Why:
///  The identity comes from the service's own line,
///  independently of final references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptRecoveryEntry = { reference: string; commit: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct KeptRecoveryEntry {
    /// Kept reference name the service wrote.
    pub reference: String,
    /// Commit the service kept on that reference.
    pub commit: String,
}

/// What:
///  What the recovered identity is read from.
/// Why:
///  A kill after the branch move keeps nothing,
///  and the service log supplies the entries for a kill before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecoveredKeptIdentityInput = { beforeTheBranchMoved: boolean; serviceLog: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveredKeptIdentityInput {
    /// Whether the kill came before the branch move.
    pub before_the_branch_moved: bool,
    /// Standard error text of every service process of the scenario.
    pub service_log: String,
}

/// What:
///  What one kill left for the kept-reference judgement.
/// Why:
///  The judge reads the observed recovery,
///  final references,
///  pruning records,
///  reachable commits and allowed tokens from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptReferenceVerdictInput = {
///   beforeTheBranchMoved: boolean; duringRecovery: readonly KeptReferenceRead[];
///   final: readonly KeptReferenceRead[]; pruned?: readonly PrunedKeptReference[];
///   reachable?: ReadonlySet<string>; tokens: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptReferenceVerdictInput {
    /// Whether the kill came before the branch move.
    pub before_the_branch_moved: bool,
    /// Kept references read after recovery.
    pub during_recovery: Vec<KeptReferenceRead>,
    /// Kept references read at the end,
    /// stored under the TypeScript `final` field name.
    #[serde(rename = "final")]
    pub final_references: Vec<KeptReferenceRead>,
    /// Pruned kept reference log records.
    #[serde(default)]
    pub pruned: Vec<PrunedKeptReference>,
    /// Commit IDs any local branch,
    /// remote-tracking reference or tag reaches.
    #[serde(default)]
    pub reachable: BTreeSet<String>,
    /// Tokens of the agents that could have built the kept commit.
    pub tokens: Vec<String>,
}

/// What:
///  One scenario expectation about kept references.
/// Why:
///  Workloads add these expectations beside their other scenario expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptReferenceExpectation = { name: string; holds: boolean; detail: string };
/// ```
pub type KeptReferenceExpectation = ExpectationObservation;

/// What:
///  Final kept references,
///  pruned records and reachable commits read by the settle wait.
/// Why:
///  The judge receives all three from one consistent final read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettledKept = { kept: readonly KeptReferenceRead[]; pruned: readonly PrunedKeptReference[]; reachable: ReadonlySet<string> };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SettledKeptReferences {
    /// Kept references still standing at the final read.
    pub kept: Vec<KeptReferenceRead>,
    /// Pruned kept reference log records.
    pub pruned: Vec<PrunedKeptReference>,
    /// Commit IDs any local branch,
    /// remote-tracking reference or tag reaches.
    pub reachable: BTreeSet<String>,
}
