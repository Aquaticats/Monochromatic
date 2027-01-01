//! What:
//!  What the fake process answers with:
//!  the captured lines of standard error and the two rules that pick one.
//! Why:
//!  The captured answers are data,
//!  read apart from the process that gives them out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type CommitRule = 'warn-all' | { warnAllButToken: string } | 'succeed-silent' | 'fail-all-other' | { acceptUnprovenToken: string };
//! export type ForeignRule = { writesMarker: boolean; exitCode: number; stderr: string };
//! ```

/// A captured configuration-warning event line a wrapper commit prints to standard error.
/// Why:
///     `CommitRule::WarnAll` and `WarnAllButToken` answer wrapper commits with this captured line.
pub(super) const WARNING_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}\n";

/// A captured engine-failure event line with the `other-failure` code.
/// Why:
///     `CommitRule::FailAllOther` answers each wrapper commit with this exit-two failure line.
pub(super) const OTHER_FAILURE_LINE: &str =
    "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"other-failure\"}\n";

/// A captured engine-failure event line with the `index-lock-unproven-owner` code.
/// Why:
///     `CommitRule::AcceptUnprovenToken` answers the accepted token's commit with this line.
pub(super) const UNPROVEN_OWNER_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"index-lock-unproven-owner\"}\n";

/// The standard error line the fake's foreign real-Git commit prints when it refuses.
/// Why:
///     the `foreign-settles-before-editor` variation answers its foreign commit with this refusal.
pub(super) const FOREIGN_REFUSED: &str = "fatal: foreign refused\n";

/// How wrapper commit invocations answer.
pub(super) enum CommitRule {
    /// Emit the hooks warning on every commit.
    WarnAll,
    /// Emit the hooks warning except for one token.
    WarnAllButToken(/** The attempt token whose wrapper commit answers silently. */ String),
    /// Exit zero with empty standard error.
    SucceedSilent,
    /// Exit two with the other failure event for every commit.
    FailAllOther,
    /// Exit two with the accepted event for one token and zero for the rest.
    AcceptUnprovenToken(
        /** The token whose commit exits two with the unproven-owner event. */ String,
    ),
}

/// How the real-Git foreign commit answers.
pub(super) struct ForeignRule {
    /// Whether the editor marker appears before settlement.
    pub(super) writes_marker: bool,
    /// Exit code reported after settlement.
    pub(super) exit_code: f64,
    /// Standard error reported after settlement.
    pub(super) stderr: &'static str,
}
