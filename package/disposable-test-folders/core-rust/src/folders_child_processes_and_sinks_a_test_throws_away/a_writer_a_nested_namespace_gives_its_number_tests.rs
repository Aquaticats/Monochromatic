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
//! mountProcOfThisPidNamespace(); const writer = ATaskOfANumber.start(3000000); read(`/proc/3000000/status`); await once(process.stdin, 'end'); writer.end();
//! ```

/// The number this half asks for,
/// and the start of the line it prints once the writer holds it.
/// Why:
///  The outer half waits on that line and names the same number in its pid file,
///  so both are this module's constants and never a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { THE_INNER_HALF_S_REPORT, THE_NUMBER_THE_WRITER_IS_GIVEN } from './a_writer_a_nested_namespace_gives_its_number';
/// ```
use super::THE_INNER_HALF_S_REPORT;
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
use crate::folders_child_processes_and_sinks_a_test_throws_away::a_task_of_a_number_the_control_asks_for::ATaskOfANumber;
use crate::folders_child_processes_and_sinks_a_test_throws_away::a_writer_a_nested_namespace_gives_its_number::THE_NUMBER_THE_WRITER_IS_GIVEN;
use crate::folders_child_processes_and_sinks_a_test_throws_away::mounting_the_proc_of_this_pid_namespace::mount_the_proc_of_this_pid_namespace;
/// What:
///  `Read` gives `read_to_string`,
///  which reads this half's input to its end,
///  and its sibling `read_line` stops at the first line,
///  which is not what ends this half.
/// Why:
///  The outer half ends its input by closing the pipe,
///  so reading to the end is how this half waits for that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await stream.text(); // reads to the stream's end
/// ```
use std::io::Read as _;

/// The inner half of `a_writer_in_a_real_nested_namespace_is_not_judged_gone`:
/// mount the procfs of this PID namespace,
/// start a writer of the number the control asks for,
/// read that number back from this namespace's own table,
/// and hold the writer until this half's input ends.
/// Why:
///  The record read here is the namespace's own,
///  and the number in it is the one the kernel was asked for,
///  so the outer half's wait on this process's table is a read of a fact this half proved.
#[test]
#[ignore = "the inner half of `a_writer_in_a_real_nested_namespace_is_not_judged_gone`, in a PID namespace of its own"]
fn a_writer_of_the_number_the_control_asks_for() {
    mount_the_proc_of_this_pid_namespace();
    let number: i32 = THE_NUMBER_THE_WRITER_IS_GIVEN;
    let writer: ATaskOfANumber = ATaskOfANumber::start(number);
    let record: String = std::fs::read_to_string(format!("/proc/{number}/status"))
        .expect("the writer's record in this namespace's own table");
    assert!(
        record.lines().any(|line| return line.starts_with("NSpid:")),
        "the writer's record names the namespaces it belongs to: {record}"
    );
    println!("{THE_INNER_HALF_S_REPORT} its namespace gave it: number={number}");
    // What: this half's standard input, read until its end, which the outer half writes by closing the pipe.
    // Why: the writer must hold the number while the outer half judges,
    //  and only that half knows when it is done.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await once(process.stdin, 'end');
    // ```
    let mut held: String = String::new();
    let _read: std::io::Result<usize> = std::io::stdin().read_to_string(&mut held);
    writer.end();
}
