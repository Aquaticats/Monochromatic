//! What:
//!  The four controls of this crate that mount a procfs of a PID namespace of their own,
//!  and the one statement that lets a run which cannot make that mount say where the four ran instead.
//! Why:
//!  The gate's suite container refuses that mount on the gate machine's kernel,
//!  `a procfs of this PID namespace is mounted at /proc: Operation not permitted`,
//!  because the engine lays files over parts of the container's `/proc`
//!  and the kernel refuses a procfs a user namespace mounts whose instance is not fully visible
//!  (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
//!  So the gate's own program runs the four on the machine itself,
//!  outside the containers,
//!  and the suite's image states that they ran there
//!  (`bin/native-test-containerfile.ts`,
//!  `bin/native-rented-gate-pid-namespace-controls.ts`),
//!  in the shape the image already states the absence of a btrfs and a ZFS fixture root
//!  (`CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`,
//!  `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED`).
//!
//!  Only the four names below are covered,
//!  and one of them is a constant this file owns,
//!  so a fifth test that asks is never acknowledged and runs as it would anywhere else:
//!  the statement cannot hide a control that was not written for it
//!  (`testing/pid_namespace_controls_that_ran_elsewhere_tests.rs`).
//!  The unit tests reach this file as `crate::testing::pid_namespace_controls_that_ran_elsewhere`,
//!  and the binary controls' own crate includes it by path
//!  (`src/native/binary/binary_tests.rs`),
//!  which cannot reach the library's test-only modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = thePlaceARunStates(control, process.env.CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE); // undefined: not stated here
//! ```

/// What:
///  The environment variable a run sets to state that the four controls ran outside the container which reads it.
/// Why:
///  The gate's suite image is the one run that says so,
///  and the name is the crate's own,
///  so no run of a control can inherit another program's statement by accident.
///  An empty value states nothing,
///  as the btrfs and ZFS acknowledgements read their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RAN_ELSEWHERE_VARIABLE = 'CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE';
/// ```
pub(crate) const RAN_ELSEWHERE_VARIABLE: &str = "CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE";

/// What:
///  Where the four run when a gate's suite container states that they ran elsewhere:
///  the gate's own step on the machine,
///  outside the suite's container,
///  before that container starts.
/// Why:
///  The line a control prints names the place and nothing else does,
///  so this sentence is what a reader of the container's log is told.
///  It is written once here and the step's own module is named in it,
///  so the reader reaches the code that ran the four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHERE_THEY_RAN = "the rented gate's own step on the machine, outside the suite's container";
/// ```
pub(crate) const WHERE_THEY_RAN: &str = "the rented gate's own step on the machine, outside the suite's container \
     (bin/native-rented-gate-pid-namespace-controls.ts)";

/// What:
///  `THE_SIGNAL_CONTROL` is the name of the control that proves a stage's `SIGKILL`
///  goes to the process it pinned and never to a task that took that number,
///  as nextest names it inside the library's target.
/// Why:
///  The suite container's statement names each control it did not run,
///  and one name written twice is two names that can drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SIGNAL_CONTROL = 'worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number';
/// ```
pub(crate) const THE_SIGNAL_CONTROL: &str = "worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number";

/// What:
///  `THE_PIN_CONTROL` is the name of the control that proves the pin names the process and not its number,
///  as nextest names it inside the library's target.
/// Why:
///  It is one of the four the statement covers,
///  and the name is held here so the control and the statement cannot say different things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PIN_CONTROL = 'worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number';
/// ```
pub(crate) const THE_PIN_CONTROL: &str = "worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number";

/// What:
///  `THE_WRITER_CONTROL` is the name of the control that proves a live writer of a nested PID namespace is not judged
///  gone,
///  as nextest names it inside the library's target.
/// Why:
///  `src/native/lock/stale_ref_locks_tests.rs` already names this control once,
///  and it takes this constant instead of a second copy of the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WRITER_CONTROL = 'lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone';
/// ```
pub(crate) const THE_WRITER_CONTROL: &str =
    "lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone";

/// What:
///  `THE_COMMIT_CONTROL` is the name of the control that proves a commit from a client inside a PID namespace lands,
///  as nextest names it inside the executable's target.
/// Why:
///  It is the one of the four that lives in the binary controls' crate,
///  which includes this file by path,
///  so both crates obey the same statement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMIT_CONTROL = 'service_commit::a_commit_from_a_pid_namespace_lands';
/// ```
pub(crate) const THE_COMMIT_CONTROL: &str = "service_commit::a_commit_from_a_pid_namespace_lands";

/// What:
///  `THE_CONTROLS_IT_COVERS` lists the four names the suite container's statement covers,
///  and no fifth:
///  `&[&str]` is a borrowed slice of borrowed text,
///  whose siblings a reader might expect are `Vec<&str>` (growable,
///  heap-allocated) and `[&str; 4]` (an array whose
///  length is part of its type).
/// Why:
///  A list of text is a slice in this crate,
///  because an array's length is a second place that has to be edited when an
///  entry is added,
///  and a count nobody reads is the defect the crate's own guard refuses
///  (`source_guard/lists_are_slices_tests.rs`,
///  `no_constant_list_of_text_carries_a_hand_counted_length`).
///  The count that matters here is what the test below asserts and what the gate's step prints,
///  never this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CONTROLS_IT_COVERS: readonly string[] = [THE_SIGNAL_CONTROL, THE_PIN_CONTROL, THE_WRITER_CONTROL, THE_COMMIT_CONTROL];
/// ```
pub(crate) const THE_CONTROLS_IT_COVERS: &[&str] = &[
    THE_SIGNAL_CONTROL,
    THE_PIN_CONTROL,
    THE_WRITER_CONTROL,
    THE_COMMIT_CONTROL,
];

/// What:
///  The place a run states that `control` ran,
///  or nothing when the run states nothing,
///  states an empty value,
///  or `control` is not one of {@link THE_CONTROLS_IT_COVERS}.
/// Why:
///  The decision is taken from the statement and the name alone,
///  so the arms that prove it need no change to this process's environment,
///  which belongs to the whole process and to no single test
///  (`doc/how-to-write-this-packages-code-and-tests.md`,
///  "Nothing a test changes may be process-wide").
///  `stated` is the variable's value as the caller read it,
///  which is `None` when the variable is unset:
///  a run that says nothing is a run in which the four run.
/// Gotcha:
///  A name outside the four answers nothing rather than the place,
///  so a fifth control that asked is never acknowledged:
///  it runs,
///  and fails where its own mount is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePlaceARunStates(control: string, stated: string | undefined): string | undefined {
///   if (stated === undefined || stated === '') return undefined;
///   if (!THE_CONTROLS_IT_COVERS.includes(control)) return undefined;
///   return WHERE_THEY_RAN;
/// }
/// ```
pub(crate) fn the_place_a_run_states(
    control: &str,
    stated: Option<&str>,
) -> Option<&'static str> {
    // What: `stated?` takes the value out of the statement and returns `None` from this function when there is none; `?`
    //       is the operator that does that on `Option` (as it does on `Result`), and the value is bound to `value`.
    // Why: a run that sets no value states nothing, and that is the ordinary case of every run but the gate's container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stated === undefined) return undefined;
    // ```
    let value: &str = stated?;
    // What: `value.is_empty()` asks whether the text holds no byte at all.
    // Why: an empty value is the shape a shell leaves when it exports a name with nothing after it, and the btrfs and ZFS
    //      statements read it as no statement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === '') return undefined;
    // ```
    if value.is_empty() {
        return None;
    }
    // What: `THE_CONTROLS_IT_COVERS.contains(&control)` asks the array whether any entry is that same text; `&control`
    //       lends the borrowed text to the array instead of moving it.
    // Why: only the four named controls may be acknowledged, so a fifth test that asked runs as it would anywhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!THE_CONTROLS_IT_COVERS.includes(control)) return undefined;
    // ```
    if !THE_CONTROLS_IT_COVERS.contains(&control) {
        return None;
    }
    // What: `Some(WHERE_THEY_RAN)` is the present variant of `Option` holding the place, and a tail expression without a
    //       semicolon is the function's return value.
    // Why: the run stated the absence for this control, and the place is what the control's own line names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WHERE_THEY_RAN;
    // ```
    return Some(WHERE_THEY_RAN);
}

/// What:
///  Whether this run states that `control` ran elsewhere,
///  and,
///  when it does,
///  one line on standard error naming the control and the place.
/// Why:
///  A control whose mount is refused must not fail for a statement the project has taken,
///  and it must not pass in silence either:
///  the line is what a reader of the gate's own log sees instead of four red controls.
///  A control outside the four is never acknowledged,
///  so the statement cannot hide a fifth test.
///  The line goes to standard error,
///  which `--success-output=final` brings into the log for a control that passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunStatesThisControlRanElsewhere(control: string): boolean {
///   const place = thePlaceARunStates(control, process.env.CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE);
///   if (place === undefined) return false;
///   console.error(`PID NAMESPACE CONTROL NOT RUN: ${control} (it ran at ${place})`);
///   return true;
/// }
/// ```
pub(crate) fn the_run_states_this_control_ran_elsewhere(control: &str) -> bool {
    // What: `std::env::var` reads a variable as text and answers a `Result`; `.ok()` turns that into an `Option`, which
    //       drops the error about a variable that is unset or not UTF-8, and `as_deref()` borrows the text inside.
    // Why: the statement is read once per control and its value is only ever compared with the empty text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = process.env[RAN_ELSEWHERE_VARIABLE];
    // ```
    let stated: Option<String> = std::env::var(RAN_ELSEWHERE_VARIABLE).ok();
    // What: `the_place_a_run_states` is this file's own decision, and `stated.as_deref()` lends its text as `Option<&str>`.
    // Why: the decision is the one the control beside this file proves, so the line below cannot disagree with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const place = thePlaceARunStates(control, stated);
    // ```
    let place: Option<&'static str> = the_place_a_run_states(control, stated.as_deref());
    // What: `let Some(running_at) = place else { ... }` binds the place under a name of its own and leaves through the
    //       `else` when nothing was stated.
    // Why: a run that states nothing reaches the code below only with a place, so the wording is decided in one branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (place === undefined) return false;
    // ```
    let Some(running_at) = place else {
        return false;
    };
    // What: `eprintln!` writes one line to standard error, which libtest captures for a passing test and nextest prints
    //       with `--success-output=final`.
    // Why: the gate's log has to say that this container did not run the control, and where the control ran instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(`PID NAMESPACE CONTROL NOT RUN: ${control} (${RAN_ELSEWHERE_VARIABLE} states it ran at ${place})`);
    // ```
    eprintln!(
        "PID NAMESPACE CONTROL NOT RUN: {control} (this container cannot mount a procfs of a PID namespace, and {} \
         states that it ran at {running_at})",
        RAN_ELSEWHERE_VARIABLE
    );
    // What: `true` is the plain boolean this function answers, and this last expression is its return value.
    // Why: the caller returns from the control on this answer, so the control passes with the line above and no mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return true;
    // ```
    return true;
}
