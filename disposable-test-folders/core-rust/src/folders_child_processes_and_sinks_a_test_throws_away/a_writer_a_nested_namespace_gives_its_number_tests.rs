//! What:
//!  The inner half of `lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`,
//!  which runs in a PID namespace of its own.
//! Why:
//!  Only a process in the namespace can ask the kernel for its number,
//!  and only the outer half can judge this process's own table,
//!  so the two halves meet at the one number and the one line.
//!  This half mounts the namespace's own procfs,
//!  starts the writer of the number the control asks for,
//!  reads that number back from the namespace's own records,
//!  and holds the writer until its input ends.
//!  It is `#[ignore]`d because the outer half starts it and nothing else may:
//!  a plain run of this module in this process would ask for a number in this process's namespace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! mountProcOfThisPidNamespace(); const number = Number(process.env.DISPOSABLE_TEST_FOLDERS_WRITER_NUMBER); const writer = ATaskOfANumber.start(number); read(`/proc/${number}/status`); await once(process.stdin, 'end'); writer.end();
//! ```

/// The number this half asks for,
/// and the start of the line it prints once the writer holds it.
/// Why:
///  The outer half waits on that line and names the same number in its pid file,
///  so both are this module's constants and never a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { THE_INNER_HALF_S_REPORT, THE_NUMBER_VARIABLE } from './a_writer_a_nested_namespace_gives_its_number';
/// ```
/// The task of a number the kernel is asked for,
/// and the one way a control mounts the procfs of the namespace it made.
/// Why:
///  This half is what uses them,
///  and the two are shared with the pin control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ATaskOfANumber } from './a_task_of_a_number_the_control_asks_for';
/// // import { mountProcOfThisPidNamespace } from './mounting_the_proc_of_this_pid_namespace';
/// ```
use crate::folders_child_processes_and_sinks_a_test_throws_away::a_writer_a_nested_namespace_gives_its_number::the_inner_half_of_a_writer_in_this_namespace;

/// The inner half of `lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone`,
/// which runs in a PID namespace of its own:
/// the body is the library's,
/// and these two lines are what every crate's own inner half writes,
/// because the half must be a test of the binary that starts it.
/// Why:
///  It is `#[ignore]`d because the outer half starts it and nothing else may:
///  a plain run of this module in this process would ask for a number in this process's namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it.skip('a_writer_of_the_number_the_control_asks_for', () => theInnerHalfOfAWriterInThisNamespace());
/// ```
#[test]
#[ignore = "the inner half of `a_writer_in_a_real_nested_namespace_is_not_judged_gone`, in a PID namespace of its own"]
fn a_writer_of_the_number_the_control_asks_for() {
    the_inner_half_of_a_writer_in_this_namespace();
}
