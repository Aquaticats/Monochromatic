//! What:
//!  The error type for inconsistent trace documents and blob-size data.
//! Why:
//!  The blob-size helper and the trace reader share one error name and message shape
//!  that the captured rejection fixtures pin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class CommitShapeTraceError extends Error {}
//! ```

git_policy_cli_container_tests::message_only_error!(
    /// Trace document or blob-size data is inconsistent.
    ///
    /// What:
    ///  Every malformed trace and missing blob size is reported with this class name and sentence.
    /// Why:
    ///  The blob-size helper and the trace reader share one refusal shape for the captured fixtures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class CommitShapeTraceError extends Error { name = 'CommitShapeTraceError'; }
    /// ```
    CommitShapeTraceError,
    "CommitShapeTraceError"
);
