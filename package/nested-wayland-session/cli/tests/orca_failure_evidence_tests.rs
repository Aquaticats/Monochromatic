//! Tests for the evidence a failed Orca speech wait carries.

/// Imports the shared evidence builder under test.
#[path = "real_orca_session/what_a_failed_session_leaves.rs"]
mod what_a_failed_session_leaves;

/// Imports the result channel for fallible test steps.
use anyhow::Result;

/// Imports filesystem and path types for the synthetic logs.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Imports the builder that turns one failed session's files into message text.
use what_a_failed_session_leaves::speech_failure_evidence;

/// Creates a fresh scratch directory below the build output directory for one test.
fn scratch_directory(name: &str) -> Result<PathBuf> {
    // `CARGO_TARGET_TMPDIR` keeps scratch under the build output instead of the system temporary directory.
    let directory: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "nws-orca-failure-evidence-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory)?;
    return Ok(directory);
}

/// Writes one synthetic Orca debug log for a session process number.
fn write_orca_debug_log(
    runtime: &Path,
    session_process: u32,
    text: &str,
) -> Result<()> {
    // The session names its kept Orca log directory `nws-orca-log-<pid>-<sequence>`.
    let directory: PathBuf = runtime.join(format!("nws-orca-log-{session_process}-0"));
    fs::create_dir_all(&directory)?;
    fs::write(directory.join("orca-debug.log"), text)?;
    return Ok(());
}

/// A listener line before the fixture's activation line makes the message say so.
///
/// The Orca lines are copied from the captured failing run at
/// `doc/troubleshooting/orca-51-2-focused-before-active-evidence-2026-12-22/orca-debug-log.txt`
/// lines 428,
/// 692,
/// 715,
/// 722,
/// 734,
/// 883,
/// 909,
/// 1098,
/// and 1119.
#[test]
fn speech_failure_evidence_carries_the_listener_order_and_orca_events_with_times() -> Result<()> {
    // What: the test's own scratch folder, removed below after its files were read.
    // Why:  two runs in one process must not share a session log or Orca directory.
    let directory: PathBuf = scratch_directory("listener-first")?;
    let session_log: PathBuf = directory.join("dialog-session.log");
    let runtime: PathBuf = directory.join("runtime");
    fs::create_dir_all(&runtime)?;
    let session_process: u32 = 4242;
    let session_text: &str = concat!(
        "2026-12-29T14:25:08.876000Z Registering event listener (:1.3, object:state-changed:active) on the a11y bus\n",
        "2026-12-29T14:25:08.877000Z NWS_GTK4_DIALOG event=notify_is_active_enter active=true window_has_focus=false focus=none\n",
        "2026-12-29T14:25:08.878000Z NWS_GTK4_DIALOG event=after_grab_focus focus=Button:Yes active=true\n",
        "2026-12-29T14:25:08.900000Z  INFO nested_wayland_session::first_focus_when_accessible: giving first keyboard focus after the named accessible toplevel appeared\n",
        "2026-12-29T14:25:09.100000Z  INFO nested_wayland_session::first_focus_when_accessible: re-sending keyboard focus after the named accessible toplevel appeared\n",
    );
    fs::write(&session_log, session_text)?;
    let orca_text: &str = concat!(
        "14:25:08.927601 - EVENT MANAGER: Queued object:state-changed:active for [dialog: 'Question dialogue'] in dialog (GTK 4.24.2) (1, 0, 0) priority: HIGHEST, counter: 3\n",
        "14:25:08.928822 - EVENT MANAGER: Queued object:state-changed:focused for [button: 'Yes'] in dialog (GTK 4.24.2) (1, 0, 0) priority: HIGH, counter: 4\n",
        "14:25:08.934534 - EVENT MANAGER: Dequeued object:state-changed:active for [dialog: 'Question dialogue'] in dialog (GTK 4.24.2) (1, 0, 0) priority: HIGHEST, counter: 3\n",
        "14:25:08.935000 - FOCUS MANAGER: Active window is [dialog: 'Question dialogue']\n",
        "14:25:08.988491 - SPEECH OUTPUT: 'Question dialogue dialog'\n",
    );
    write_orca_debug_log(&runtime, session_process, orca_text)?;
    // The builder must put every required event into the one failure text.
    let evidence: String = speech_failure_evidence(&session_log, &runtime, session_process);
    assert!(
        evidence.contains("--- session focus, listener and fixture trace:"),
        "{evidence}"
    );
    assert!(
        evidence.contains("listener seen before activation: yes"),
        "{evidence}"
    );
    assert!(
        evidence.contains("NWS_GTK4_DIALOG event=notify_is_active_enter active=true"),
        "{evidence}"
    );
    assert!(
        evidence.contains("Registering event listener (:1.3, object:state-changed:active)"),
        "{evidence}"
    );
    assert!(
        evidence.contains("re-sending keyboard focus after the named accessible toplevel appeared"),
        "{evidence}"
    );
    assert!(
        evidence.contains("--- Orca focus and activation timeline ---"),
        "{evidence}"
    );
    assert!(
        evidence.contains("Dequeued object:state-changed:active"),
        "{evidence}"
    );
    assert!(
        evidence.contains("FOCUS MANAGER: Active window is"),
        "{evidence}"
    );
    assert!(
        evidence.contains("SPEECH OUTPUT: 'Question dialogue dialog'"),
        "{evidence}"
    );
    let _ = fs::remove_dir_all(&directory);
    return Ok(());
}

/// Activation before any listener registration makes the message say the listener came too late.
#[test]
fn speech_failure_evidence_says_when_activation_precedes_listener_registration() -> Result<()> {
    // What: the test's own scratch folder, removed below after its files were read.
    // Why:  the negative order needs its own session log.
    let directory: PathBuf = scratch_directory("activation-first")?;
    let session_log: PathBuf = directory.join("dialog-session.log");
    let runtime: PathBuf = directory.join("runtime");
    fs::create_dir_all(&runtime)?;
    let session_process: u32 = 4343;
    let session_text: &str = concat!(
        "2026-12-29T14:25:08.877000Z NWS_GTK4_DIALOG event=notify_is_active_enter active=true window_has_focus=false focus=none\n",
        "2026-12-29T14:25:08.878000Z Registering event listener (:1.3, object:state-changed:active) on the a11y bus\n",
    );
    fs::write(&session_log, session_text)?;
    write_orca_debug_log(
        &runtime,
        session_process,
        "14:25:08.900000 - SPEECH OUTPUT: 'Yes button'\n",
    )?;
    // The summary line must state the observed order rather than leaving it to the reader.
    let evidence: String = speech_failure_evidence(&session_log, &runtime, session_process);
    assert!(
        evidence.contains("listener seen before activation: no"),
        "{evidence}"
    );
    let _ = fs::remove_dir_all(&directory);
    return Ok(());
}
