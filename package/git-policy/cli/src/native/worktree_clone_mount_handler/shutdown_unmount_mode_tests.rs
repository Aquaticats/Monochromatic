//! What:
//!  Controls of the shutdown mode:
//!  the mode answers the pass's own lines rather than a stand-in sentence,
//!  and a pass that says nothing mounted this boot's answer says so.
//! Why:
//!  The mode's whole work is the pass built beside it in
//!  `crate::worktree_clone_shutdown_unmount_pass`,
//!  so what a control of this file proves is that the mode reaches that pass
//!  and adds no sentence of its own
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19,
//!  whose `ExecStopPost` runs `zfs-root shutdown-unmount`).
//!  The red commit of this round holds these two claims in the only form
//!  `main`'s mode can be read in:
//!  its one entry point,
//!  which answers the refusal that names plan step 19.
//!  The pass's own controls decide what the pass does with a mount,
//!  and this file never mounts,
//!  unmounts or reads `/run`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(run()).toStartWith('shutdown-unmount in boot ');
//! ```

use super::run;

/// The mode answers the pass's report,
/// which begins with the pass's summary line,
/// rather than a refusal.
///
/// Why:
///  A boot and a shutdown reach this mode through the gate's stop line,
///  and a refusal there costs the pass,
///  so a stand-in sentence in this build is the defect this control holds.
#[test]
fn the_mode_answers_the_passes_report_rather_than_a_refusal() {
    let report: String = match run() {
        Ok(report) => report,
        Err(refusal) => {
            panic!(
                "the shutdown mode answered a refusal where the pass answers its own lines: {}",
                refusal.message()
            );
        }
    };
    assert!(
        report.starts_with("shutdown-unmount in boot "),
        "the answer is the pass's own summary line, and this one is {report}"
    );
}

/// The mode never answers the stand-in sentence a build without the pass gives,
/// because this build has the pass.
///
/// Why:
///  `SPEC.md` said the mode refuses in this build,
///  and a reader of a shutdown journal must read what the pass did rather than
///  which plan step it waits for.
#[test]
fn the_mode_never_answers_a_stand_in_sentence() {
    let sentence: String = match run() {
        Ok(report) => report,
        Err(awaiting) => awaiting.message(),
    };
    assert!(
        !sentence.contains("is not built yet"),
        "the mode answers the pass's own words, and this one is a stand-in: {sentence}"
    );
}
