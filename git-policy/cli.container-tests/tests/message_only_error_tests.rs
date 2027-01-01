//! Integration controls for the message-only error definition the library exports.

use monochromatic_empty_home as _;

git_policy_cli_container_tests::message_only_error!(
    /// What:
    ///  An exported probe refusal built the way `cli.e2e` builds its refusals.
    /// Why:
    ///  The other Git test packages reach the shared definition through the library root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class ExportedRefusal extends Error { override name = 'ExportedRefusal'; }
    /// ```
    ExportedRefusal,
    "ExportedRefusal"
);

/// The exported macro builds a refusal whose name,
/// sentence and display agree.
#[test]
fn the_exported_macro_builds_a_message_only_refusal() {
    let error: ExportedRefusal = ExportedRefusal::new("the exported refusal");
    assert_eq!(ExportedRefusal::NAME, "ExportedRefusal");
    assert_eq!(error.name(), "ExportedRefusal");
    assert_eq!(error.message(), "the exported refusal");
    assert_eq!(format!("{error}"), "the exported refusal");
}
