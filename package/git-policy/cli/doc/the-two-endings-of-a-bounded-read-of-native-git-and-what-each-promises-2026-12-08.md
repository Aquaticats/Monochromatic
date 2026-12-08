# The two endings of a bounded read of native Git, and what each promises a control

Unapproved and non-final.
A round of 2026-12-08 wrote this page;
the owner declares the work complete.
It holds what six controls of the executable's target read,
which end of a read of native Git each answer names,
the decision that tells the two apart,
and the runs the round made on a rented machine.

This page lives in `package/git-policy/cli/doc/` because it is a fact about one package
(`AGENTS.md` rule `PLK`).

## Step 1: the six controls and the one answer they read

Six controls of the executable's target were red once each in one whole run of that target on 2026-12-08
(the log `rented-test-binary-08-whole-target.log` of the round
`no-test-wait-in-the-binary-folders-test-support-files-is-given-no-bound`).
All six panicked with the same sentence:

```text
native Git is reaped: Custom { kind: TimedOut, error: AtTheCeiling { left_running: false, sentence: None } }
```

The controls, with the lines they stand at on this branch's tip `16bfa0847a`
(`src/binary/` is the folder; the level `native/` left it at `9741d0e94d`):

- `native_git_bound::a_native_git_command_that_never_answers_ends_at_its_bound_and_names_it`,
  at `src/binary/binary_native_git_bound_tests.rs:222` to `:238`;
- `native_git_bound::a_native_git_read_ended_at_its_bound_does_not_wait_for_a_hook_s_descendant`,
  at the same file's `:302` to `:318`;
- `service_landing_state::a_native_git_read_that_never_answers_ends_at_the_harness_bound_and_names_it`,
  at `src/binary/binary_service_landing_state_tests.rs:244` to `:260`;
- `fault_trace_a_query_after_a_kill::a_recovery_query_held_by_a_pipe_fails_inside_the_bound_it_carries`,
  at `src/binary/binary_fault_trace_a_query_after_a_kill_tests.rs:132` to `:140`;
- and the two readers of the support itself,
  `native_git_within` and `text_of_within`
  (`src/binary/binary_support_native_git_command.rs`,
  `src/binary/binary_service_landing_support_what_a_repository_holds.rs`),
  whose reds are the two `native_git_bound` ones above,
  because the four test functions all reach one panic in `native_git_output`.

The answer comes from one wait.
Every read of native Git in this harness carries its bound in its own line,
`/usr/bin/timeout --signal=KILL <bound> /usr/bin/git ...`,
and the support reaps it with `wait_within(child, line_bound + REAPING)`
(`src/binary/binary_support_native_git_command.rs:177`).
`REAPING` is the five seconds the harness gives a command it ended
(`src/binary/binary_support_observation_bound.rs:75`,
whose doc at `:69` says "How long a command this wait has ended may take to be reaped."),
and `line_bound_of` is the one reading of the bound a command's own line states
(the same file, `:507`).

The four `wait_within` callers of this target's test-support files:

- `src/binary/binary_support_native_git_command.rs:177`,
  the read of native Git every control of the four modules above goes through;
- `src/binary/binary_support_observation_bound.rs:424`,
  the reap a wait that met its ceiling makes;
- `src/binary/binary_support_a_full_standard_error.rs:230`,
  the wait one reader of a command's standard error keeps;
- `src/binary/binary_support.rs:418`,
  the reap of a child a control killed.

The support's own doc already named the state these six controls met,
at `src/binary/binary_support_native_git_command.rs:160` to `:164` before this round:

```text
    // What: `wait_within` waits for this read of native Git, with a ceiling of the bound its own command line states
    //       (which `line_bound_of` reads from the `/usr/bin/timeout --signal=KILL <seconds>` the assert above requires)
    //       plus `REAPING`, the window this harness gives a command it ended.
    // Why:  the line's `timeout` and this wait would otherwise come due at the same instant, and the status the assertion
    //       below reads, which names the command and the bound, would be lost to this wait's own `TimedOut`.
```

That sentence says what the support does about the state: it gives the line `REAPING` seconds more.
It did not say what a control reads when the harness's own wait still comes due first.

## Step 2: the answer's states, and the sentence each one gets

The wait `wait_within` hands back a status when the read ended in its window,
and an error when it did not.
The status is read by the assertion that the read's own line ended it,
and its sentence is unchanged by this round:

```text
native Git <the command line> in <the directory> <the words "was ended at its"> <the bound> s bound: the control was waiting for Git to answer, ...
```

An error is read by one decision, `what_the_answer_promises`, in three states.
The state is built from three facts of the answer: its kind, its `sentence`, and its `left_running`
(`git_policy_cli::process::child_waited_for_within_a_ceiling::AtTheCeiling`).

- `ItsOwnWords`:
  kind `TimedOut`, `left_running` false, a `sentence`.
  A wait that carried the step's own ceiling wrote those words itself,
  so the failure is that sentence and this support writes nothing over it.
- `OnlyTheHarnessesWords`:
  kind `TimedOut`, `left_running` false, no `sentence`.
  This is the reading a whole run of 2026-12-08 met:
  the harness's own wait came due on a command the kernel had already ended,
  and the answer kept no words.
  The failure is this support's own sentence,
  "the command line's own timeout did not answer first: the harness ended this read at its ceiling,
  which is its <the bound> s bound and <REAPING> s more given to a command the harness ended;
  the command it ran was <the command line>, in <the directory>",
  so the command and the bound come from the answer's own words.
- `AWaitThatFailed`:
  `left_running` true, or a kind that is no ceiling of a wait at all.
  A command the kernel has not let go is still there,
  so the failure keeps failing and its sentence says so:
  "the command line's own timeout never answered and the harness could not end this read:
  the harness waited past its ceiling, ... and could not end the command,
  so it was left running and the kernel reaps it when the call it is in returns; ...".
  An answer of another kind reaches the same state with its own words beside the facts,
  because nothing of this support knows what ended such a read.

Nothing a read does is silenced by this: a read the product's own line ended is still the one a control
of a quiet host reads, and a command left running still fails.

## Step 3: the decision, committed with this support's old answer first

Commit `4722b40336` holds `what_the_answer_promises` with the decision this support made before this round,
which is that every answer of a wait failed the read,
and the four controls of that decision in `binary_support_native_git_command_failure_words_tests.rs`.

The kept log of that tree is
`keep/rented-binary-failure-words-01-red-old-decision.log`
(`native:rented:test:binary` with the filter `support_native_git_command_failure_words::`,
its first line the commit and its last line `exit=100`).
Its summary line:

```text
     Summary [   0.012s] 4 tests run: 2 passed, 2 failed, 1571 skipped
```

The two that failed are named there, and the first of them is the reading a real run met:

```text
    assertion `left == right` failed: a wait whose ceiling came due on a command the kernel had already ended is a read that ended, so its words must name the command and the bound, and the state a whole run of 2026-12-08 met is Custom { kind: TimedOut, error: AtTheCeiling { left_running: false, sentence: None } }
      left: AWaitThatFailed
     right: OnlyTheHarnessesWords
```

That reading is the brief's own sentence, character for character,
which is what a control of this round can show and a whole run of the target met once in each of six controls.

## Step 4: the mend

Commit `5b1f99d080` mends the decision and writes the three sentences in one place,
`src/binary/binary_support_native_git_command_failure_words.rs`.
The support reads the answer through it (`src/binary/binary_support_native_git_command.rs:182`),
and the sentence of a read the product's own line ended is built by the same file
(`:218`), so the words a control reads and the mark that names the end cannot drift apart.

The kept log of that tree is
`keep/rented-binary-failure-words-02-green-mend.log`
(the same call and filter, first line the commit, last line `exit=0`).
Its summary line:

```text
     Summary [   0.017s] 5 tests run: 5 passed, 1571 skipped
```

`REAPING` keeps its five seconds, no release file changed, and no other control of the four modules changed.

## Step 5: the six assertions, before and after

Each of the four test functions now says which end produced the failure it read,
and a failure whose words name neither end is refused.
The words each control demanded before this round are still demanded.

- `native_git_bound::a_native_git_command_that_never_answers_ends_at_its_bound_and_names_it`
  (`src/binary/binary_native_git_bound_tests.rs:222` to `:238`).
  Before: the failure holds `status`, the directory, and `<the bound> s bound`.
  After: the same three, and its words name one of the two ends.
- `native_git_bound::a_native_git_read_ended_at_its_bound_does_not_wait_for_a_hook_s_descendant`
  (the same file, `:302` to `:318`).
  Before and after: the same three words and the same demand of an end.
- `service_landing_state::a_native_git_read_that_never_answers_ends_at_the_harness_bound_and_names_it`
  (`src/binary/binary_service_landing_state_tests.rs:244` to `:260`).
  Before: the failure holds `status`, the repository, and the bound.
  After: the same three, and its words name one of the two ends.
- `fault_trace_a_query_after_a_kill::a_recovery_query_held_by_a_pipe_fails_inside_the_bound_it_carries`
  (`src/binary/binary_fault_trace_a_query_after_a_kill_tests.rs:132` to `:140`).
  Before: the failure holds the whole bounded command line, bound included.
  After: the same, and its words name one of the two ends.
- the support's two readers, `native_git_within` and `text_of_within`,
  read the same sentence, and their reds are the first two controls above.

The readings the controls were shown failing on, in
`keep/rented-binary-failure-words-03-red-planted.log`
(the tree of `5b1f99d080` with the four plantings below, restored after the call;
the patch is `keep/planted-diff-of-log-03-red-planted.patch`):

```text
     Summary [  11.836s] 10 tests run: 2 passed, 8 failed, 1566 skipped
```

The plantings, and each red they produced:

- the sentence of the product's own line lost the command line, the directory and the bound:
  the two `native_git_bound` controls, the `service_landing_state` one,
  the `fault_trace_a_query_after_a_kill` one, and
  `support_native_git_command_failure_words::tests::the_words_of_a_line_that_answered_are_read_as_the_lines_own_ending`;
- the harness's sentence lost the directory:
  `support_native_git_command_failure_words::tests::a_ceiling_the_harness_met_on_a_command_the_kernel_already_ended_asks_for_the_harnesses_words`;
- the sentence of a wait that failed began with the harness's own mark:
  `support_native_git_command_failure_words::tests::a_ceiling_that_left_the_command_running_is_a_wait_that_failed`;
- the decision read an answer that is no ceiling of a wait as words of its own:
  `support_native_git_command_failure_words::tests::an_answer_that_is_no_ceiling_of_a_wait_is_a_wait_that_failed`.

## Step 6: the six runs on the final tip

(to be written after the runs)

## Step 7: what was not verified, and what is open

(to be written at the end)

## Step 8: the files this round touched

(to be written at the end)
