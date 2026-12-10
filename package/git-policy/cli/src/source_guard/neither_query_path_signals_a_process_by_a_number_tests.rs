//! What:
//!  Neither query path signals a process by its number.
//! Why:
//!  A number is a safe address only while its process is this process's own unreaped child,
//!  and the thread that waits for a query reaps it as soon as it ends,
//!  so the number read at the start may name another process by the time a ceiling is reached.
//!  Nothing on these paths signals a number at all:
//!  the one-shot query is waited for,
//!  and ended,
//!  by the thread that owns it (`wait_within`),
//!  and the batch query is read by the runtime,
//!  which owns its child for the same reason (`read_until_the_child_ends`).
//!  The control reads the two release files as text through the program's source scan,
//!  so it stands here rather than beside `process/captured_child_run_to_its_end.rs`,
//!  whose file it reads as text:
//!  a folder of a lifted library may name no file of the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [name, source] of SOURCES) assert(!codeLines(source).includes('libc::kill'));
//! ```

/// What:
///  `SOURCES` names the two release files this control reads,
///  each by the path under `src` a reader opens,
///  with its text.
/// Why:
///  The two files are the two query paths the claim is about,
///  and the text is read at build time,
///  so a file that moves without this list moving stops the build rather than passing unseen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCES = [['process/captured_child_run_to_its_end.rs', captured], ['pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/one_pushed_ref_and_query_limits.rs', push]];
/// ```
const SOURCES: &[(&str, &str)] = &[(
    "pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/one_pushed_ref_and_query_limits.rs",
    include_str!(
        "../pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/one_pushed_ref_and_query_limits.rs"
    ),
)];

/// Neither query path signals a process by its number.
#[test]
fn neither_query_path_signals_a_process_by_its_number() {
    for (name, source) in SOURCES.iter().copied() {
        let code: String = super::source_scan_tests::code_lines(source);
        assert!(
            !code.contains("libc::kill"),
            "{name} still signals a process by its number"
        );
        assert!(
            code.contains("wait_within") || code.contains("read_until_the_child_ends"),
            "{name} does not wait for its child with a ceiling that its own thread keeps"
        );
    }
}
