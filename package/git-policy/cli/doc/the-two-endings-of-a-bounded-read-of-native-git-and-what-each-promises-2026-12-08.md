# The two endings of a bounded read of native Git, and what each promises a control

Unapproved and non-final.
A round of 2026-12-08 wrote this page;
the owner declares the work complete.
It holds what six controls of the executable's target read,
which ending of a read of native Git each answer names,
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

The controls, and the state of this branch at `1086f2c2f5` measured by `rg`:

- `native_git_bound::a_native_git_command_that_never_answers_ends_at_its_bound_and_names_it`,
  whose assertions stand at `src/binary/binary_native_git_bound_tests.rs:214`, `:218` and `:222`
  (the words `status`, the directory and the bound);
- `native_git_bound::a_native_git_read_ended_at_its_bound_does_not_wait_for_a_hook_s_descendant`,
  at the same file's `:283`, `:287` and `:291`;
- `service_landing_state::a_native_git_read_that_never_answers_ends_at_the_harness_bound_and_names_it`,
  at `src/binary/binary_service_landing_state_tests.rs:237`, `:241` and `:245`;
- `fault_trace_a_query_after_a_kill::a_recovery_query_held_by_a_pipe_fails_inside_the_bound_it_carries`,
  at `src/binary/binary_fault_trace_a_query_after_a_kill_tests.rs:127`;
- and the two readers of the support itself,
  `native_git_within` and `text_of_within`
  (`src/binary/binary_support_native_git_command.rs`,
  `src/binary/binary_service_landing_support_what_a_repository_holds.rs`),
  whose reds are the two `native_git_bound` ones above,
  because every one of the four test functions above reaches one panic in `native_git_output`.

The answer comes from one wait.
Every read of native Git in this harness carries its bound in its own line,
`/usr/bin/timeout --signal=KILL <bound> /usr/bin/git ...`,
and is reaped by `wait_within(child, line_bound + REAPING)`
(`src/binary/binary_support_native_git_command.rs:168`).
`REAPING` is the five seconds the harness gives a command it ended
(`src/binary/binary_support_observation_bound.rs:75`,
whose doc at `:69` says "How long a command this wait has ended may take to be reaped."),
and `line_bound_of` is the one reading of the bound a command's own line states
(the same file, `:507`).

The four `wait_within` callers of this target's test-support files:

- `src/binary/binary_support_native_git_command.rs:168`,
  the read of native Git every control of the four modules above goes through;
- `src/binary/binary_support_observation_bound.rs:424`,
  the reap a wait that met its ceiling makes;
- `src/binary/binary_support_a_full_standard_error.rs:230`,
  the wait one reader of a command's standard error keeps;
- `src/binary/binary_support.rs:418`,
  the reap of a child a control killed.

The support's own doc already names the state these six controls met,
at `src/binary/binary_support_native_git_command.rs:160` to `:164`:

```text
    // What: `wait_within` waits for this read of native Git, with a ceiling of the bound its own command line states
    //       (which `line_bound_of` reads from the `/usr/bin/timeout --signal=KILL <seconds>` the assert above requires)
    //       plus `REAPING`, the window this harness gives a command it ended.
    // Why:  the line's `timeout` and this wait would otherwise come due at the same instant, and the status the assertion
    //       below reads, which names the command and the bound, would be lost to this wait's own `TimedOut`.
```

That sentence says what the support does about the state: it gives the line `REAPING` seconds more.
It does not say what a control reads when the harness's own wait still comes due first.

## Step 2: the answer's three states and the sentence each gets

(to be written after the mend)

## Step 3: the decision, committed with the old answer first

(to be written after the red run)

## Step 4: the mend

(to be written after the mend)

## Step 5: the controls, before and after

(to be written after the mend)

## Step 6: the six runs on the final tip

(to be written after the runs)

## Step 7: what was not verified, and what is open

(to be written at the end)

## Step 8: the files this round touched

(to be written at the end)
