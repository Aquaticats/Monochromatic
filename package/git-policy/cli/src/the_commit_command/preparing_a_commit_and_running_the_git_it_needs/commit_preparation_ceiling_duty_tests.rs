//! What:
//!  The one control on the pair of durations the program hands the wait that owns a commit step:
//!  the ceiling the notice applies,
//!  and the bound this package's own rule turns it into for a step the kernel holds.
//! Why:
//!  The wait that owns a child no longer asks that rule,
//!  so the one place that still does is this file,
//!  and a control here is what shows the figure the wait is given is the rule's and not a number of this round's.
//!  It also states the other half of the duty:
//! a commit whose step may open an editor runs under no ceiling,
//!
//!  and a step that leaves nothing behind hands no after-stop value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const duty = ceilingOf(notice, 30_000); expect(duty.ceilings).toEqual({ usually: 30_000, whileTheKernelHoldsIt: stallCeilingOf(30_000) });
//! ```

use super::*;
/// The cadence a notice is given,
/// which a control states long enough that no line comes due.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;

/// What:
///  A notice for a commit step,
///  built the way the production path builds one and watched by nothing the control reads.
///  `Buffer` is not used here:
///  the sink is the standard library's own,
/// which keeps no line.
/// Why:
///  The duty is built from a notice,
///  and what the control asks of it is its bounds alone,
///  so the lines the notice would write go nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = NativeCommitNotice.start(undefined, ['-m', 'x'], { grace: 1_000, interval: 1_000 }, sink());
/// ```
fn a_notice_for_a_step() -> NativeCommitNotice {
    // What: The commit's own arguments, each its own text.
    // Why:  A notice reads them to know whether an editor may open in the step, which decides whether a ceiling applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['-m', 'x'];
    // ```
    let arguments: Vec<std::ffi::OsString> = vec![
        std::ffi::OsString::from("-m"),
        std::ffi::OsString::from("x"),
    ];
    // What: The cadence a control gives the notice, long enough that no line comes due inside this control.
    // Why:  The control asks the duty's bounds and never a line, so the notice must not write one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cadence = { grace: 60_000, interval: 60_000 };
    // ```
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    return NativeCommitNotice::start(
        None,
        arguments.as_slice(),
        cadence,
        Box::new(std::io::sink()),
    );
}

/// What:
///  The duty a commit step is given hands the wait the ceiling the notice applies and the bound this package's rule
///  makes of it,
///  and no after-stop value,
///  because the step commits into the scratch repository against a private copy of the commit index.
/// Why:
///  The wait that owns the child asks no rule of its own,
///  so a caller that handed anything but the rule's figure would silently change a bound nobody else decides;
///  and a value built for a step that leaves no reference lock would be an action that finds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCeiling = 30_000; const duty = ceilingOf(notice, theCeiling); expect(duty.ceilings.whileTheKernelHoldsIt).toBe(stallCeilingOf(theCeiling)); expect(duty.after_the_stop).toBeUndefined();
/// ```
#[test]
fn the_duty_hands_the_rule_s_figure_and_no_after_stop_value() {
    // What: The ceiling a step of a commit applies, which a person's setting or a control states.
    // Why:  The duty's two bounds are read against one figure, so the control names it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theCeiling = Duration.fromSeconds(30);
    // ```
    let notice: NativeCommitNotice = a_notice_for_a_step();
    // What: The ceiling the notice applies to its own step, which the duty the commit hands its wait is built from.
    // Why:  The production door reads that figure from the notice, so the control asks the notice for it rather than
    //       naming one of its own and calling the two equal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const applied = notice.ceilingThatApplies(); expect(applied).toBeDefined();
    // ```
    let applied: Duration = notice
        .ceiling_that_applies()
        .expect("a commit that takes a message runs under a ceiling");
    let duty: CeilingDuty<'_> = of(&notice);
    // What: The ceiling half of the duty, which a step that may open an editor does not carry.
    // Why:  The control states which of the two shapes it read, so a duty with no ceiling cannot pass for one with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ceiling = duty.ceiling; expect(ceiling).toBeDefined();
    // ```
    let ceiling = duty
        .ceiling
        .expect("a commit that takes a message carries a ceiling");
    assert_eq!(
        ceiling.ceilings.usually, applied,
        "the wait is given the ceiling the notice applies"
    );
    assert_eq!(
        ceiling.ceilings.while_the_kernel_holds_it,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::stall_ceiling_of(applied),
        "the wait is given the figure this package's rule makes of that ceiling"
    );
    assert!(
        duty.after_the_stop.is_none(),
        "the step commits into the scratch repository against a private index, so a stop of it leaves no reference lock to sweep"
    );
    // What: The same pair for a ceiling a person may have set, through the one function that takes one.
    // Why:  The rule is asked once per ceiling, and a caller that named any other figure would move a bound nobody else
    //       decides; this arm states that for a figure the notice does not hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = ceilingOf(notice, theCeiling); expect(named.ceilings).toEqual({ usually: theCeiling, whileTheKernelHoldsIt: stallCeilingOf(theCeiling) });
    // ```
    let the_ceiling: Duration = Duration::from_secs(30);
    let named = ceiling_of(&notice, the_ceiling);
    assert_eq!(
        named.ceilings,
        Ceilings::of(
            the_ceiling,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::stall_ceiling_of(the_ceiling)
        ),
        "a ceiling named by a caller is handed with the figure this package's rule makes of it"
    );
    let _facts = notice.finish();
}

/// What:
///  A commit step that may open an editor carries no ceiling at all,
///  and the duty still names the step's number.
/// Why:
///  A bound on a step a person types into would end what they typed,
///  and the duty is the one value the wait reads,
/// so its other half must not become one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const duty = of(noticeWithEdit); expect(duty.ceiling).toBeUndefined(); expect(duty.after_the_stop).toBeUndefined();
/// ```
#[test]
fn a_step_that_may_open_an_editor_carries_no_ceiling() {
    // What: The arguments of a commit that opens the person's editor.
    // Why:  A notice reads them, and `--edit` is the word that says a person types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['-m', 'x', '--edit'];
    // ```
    let arguments: Vec<std::ffi::OsString> = vec![
        std::ffi::OsString::from("-m"),
        std::ffi::OsString::from("x"),
        std::ffi::OsString::from("--edit"),
    ];
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start(
        None,
        arguments.as_slice(),
        cadence,
        Box::new(std::io::sink()),
    );
    let duty: CeilingDuty<'_> = of(&notice);
    assert!(
        duty.ceiling.is_none(),
        "a step a person types into carries no ceiling"
    );
    assert!(
        duty.after_the_stop.is_none(),
        "a step that leaves no reference lock hands no after-stop value"
    );
    let _facts = notice.finish();
}
