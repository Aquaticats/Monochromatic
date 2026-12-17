//! The setter controls of `no_threads_child_test_support.rs`.
//!
//! What:
//! two tests that lowering this process's limit and giving the room back are refused outside the child.
//! Why:
//!  The limit belongs to the whole process,
//!  and a control that changes it where the run holds its tests stops every other test's starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("refusing_the_thread_limit_outside_the_child_is_refused", () => { expect(refuseThreadsAgain()).toThrow('belongs to the whole process'); });
//! ```

/// What:
///  Lowering this process's limit on the processes and threads it starts is refused
///  outside the child that `run_the_body_where_no_thread_can_start` started.
/// Why:
///  The limit belongs to the whole process,
///  and a control that lowers it where a threaded run keeps its tests stops every other test's starts with
///  `EAGAIN` (issue 6496);
///  the refusal is what makes such a control fail here,
/// at its own first line,
/// instead of in the rest of the run.
#[test]
#[should_panic(expected = "belongs to the whole process")]
fn refusing_the_thread_limit_outside_the_child_is_refused() {
    let _refused: std::io::Result<()> = super::refuse_threads_again();
}

/// What:
///  Giving the room for threads back is refused outside the child that `run_the_body_where_no_thread_can_start` started,
///  as the refusal itself is.
/// Why:
///  It is the same limit of the same process,
///  and a control that reaches it in the parent decides what every other test of the run may start.
#[test]
#[should_panic(expected = "belongs to the whole process")]
fn giving_the_room_for_threads_outside_the_child_is_refused() {
    let _allowed: std::io::Result<()> = super::let_threads_start_again();
}
