# The two ends of a bounded read of native Git, and what each promises a control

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

That sentence is quoted from this round's brief,
and the earlier round's own log is not on this machine to read:
its scratch folder is gone.
What this round could measure is the reading inside it,
which its own control reproduced
and its red log holds character for character,
`Custom { kind: TimedOut, error: AtTheCeiling { left_running: false, sentence: None } }`,
built by this crate's own wait.

The controls,
with the lines they stand at on this round's last tip
(`src/binary/` is the folder;
the level `native/` left it at `9741d0e94d`):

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
(the same file,
`:507`).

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

That sentence says what the support does about the state:
it gives the line `REAPING` seconds more.
It did not say what a control reads when the harness's own wait still comes due first.
The two ends of one read are therefore one fact about this package,
and a control that read either answer without saying which one it met
claimed the product's own bound had named its command and its bound
even in a run where the harness's wait answered instead.

## Step 2: the answer's states, and the sentence each one gets

The wait `wait_within` hands back a status when the read ended in its window,
and an error when it did not.
A status is read by the assertion that the read's own line ended it,
and its sentence is the one this support wrote before this round,
now built in the new file:
`native Git <the command line> in <the directory> was ended at its <the bound> s bound: ...`,
where each angle-bracketed word stands for a fact the control holds rather than for text of the file.

An error is read by one decision,
`what_the_answer_promises`,
in three states.
The state comes from three facts of the answer:
its kind,
its `sentence`,
and its `left_running`
(`git_policy_cli::process::child_waited_for_within_a_ceiling::AtTheCeiling`).

- `ItsOwnWords`:
  kind `TimedOut`,
  `left_running` false,
  a `sentence`.
  A wait that carried the step's own ceiling wrote those words itself,
  so the failure is that sentence and this support writes nothing over it.
- `OnlyTheHarnessesWords`:
  kind `TimedOut`,
  `left_running` false,
  no `sentence`.
  This is the reading a whole run of 2026-12-08 met:
  the harness's own wait came due on a command the kernel had already ended,
  and the answer kept no words.
  The failure is this support's own sentence,
  "the command line's own timeout did not answer first:
  the harness ended this read at its ceiling,
  which is its <the bound> s bound and <REAPING> s more given to a command the harness ended;
  the command it ran was <the command line>,
  in <the directory>",
  so the command and the bound come from the answer's own words.
- `AWaitThatFailed`:
  `left_running` true,
  or a kind that is no ceiling of a wait at all.
  A command the kernel has not let go is still there,
  so the failure keeps failing and its sentence says so:
  "the command line's own timeout never answered and the harness could not end this read:
  the harness waited past its ceiling,
  ... and could not end the command,
  so it was left running and the kernel reaps it when the call it is in returns;
  ...".
  An answer of another kind reaches the same state with its own words beside the facts,
  because nothing of this support knows what ended such a read.

Nothing a read does is silenced by this.
A read the product's own line ended is still the one a control of a quiet host reads,
and a command left running still fails,
because `left_running` true stands in the state that fails.

## Step 3: the decision, committed with this support's old answer first

Commit `4722b40336` holds `what_the_answer_promises` with the decision this support made before this round,
which is that every answer of a wait failed the read,
and the four controls of that decision in `binary_support_native_git_command_failure_words_tests.rs`.

The kept log of that tree is `rented-binary-failure-words-01-red-old-decision.log`
(`native:rented:test:binary` with the filter `support_native_git_command_failure_words::`,
its first line the commit and its last line `exit=100`).
Its summary line:

```text
     Summary [   0.012s] 4 tests run: 2 passed, 2 failed, 1571 skipped
```

The two that failed are named there,
`a_ceiling_the_harness_met_on_a_command_the_kernel_already_ended_asks_for_the_harnesses_words` and
`a_ceiling_whose_answer_keeps_words_of_its_own_is_read_as_those_words`,
and the first one failed with the reading a whole run met:

```text
    assertion `left == right` failed: a wait whose ceiling came due on a command the kernel had already ended is a read that ended, so its words must name the command and the bound, and the state a whole run of 2026-12-08 met is Custom { kind: TimedOut, error: AtTheCeiling { left_running: false, sentence: None } }
      left: AWaitThatFailed
     right: OnlyTheHarnessesWords
```

That reading is this crate's own type,
built the way the wait builds it
(`src/process/child_waited_for_within_a_ceiling.rs:211` to `:217`),
so the control needs no command and no machine.

## Step 4: the mend

Commit `5b1f99d080` mends the decision and writes the three sentences in one place,
`src/binary/binary_support_native_git_command_failure_words.rs`.
The support reads the answer through it (`src/binary/binary_support_native_git_command.rs:182`),
and the sentence of a read the product's own line ended is built by the same file
(`:218`),
so the words a control reads and the mark that names the end cannot drift apart.

The kept log of that tree is `rented-binary-failure-words-02-green-mend.log`
(the same call and filter,
first line the commit,
last line `exit=0`).
Its summary line:

```text
     Summary [   0.017s] 5 tests run: 5 passed, 1571 skipped
```

The first clippy run of the round then failed on two findings of this crate's own lint set,
both on lines this round wrote and both invisible to `cargo check`:
`clippy::shadow-reuse` on the borrowed cause of the decision,
and `clippy::implicit-return` inside the closure that reads it.
That log is `rented-clippy-05-final-tip.log`,
ending `exit=101`.
Commit `c61d5e5bad` writes the `return` and renames the binding,
and `rented-clippy-05b-final-tip-after-two-lint-fixes.log` ends `exit=0`.

`REAPING` keeps its five seconds,
no release file changed,
and no other control of the four modules was touched.

## Step 5: the six assertions, before and after

Each of the four test functions now reads which end produced the failure it caught,
and a failure whose words name neither end is refused.
Every word each control demanded before this round is still demanded.

- `native_git_bound::a_native_git_command_that_never_answers_ends_at_its_bound_and_names_it`
  (`src/binary/binary_native_git_bound_tests.rs:222` to `:238`).
  Before:
  the failure holds `status`,
  the directory,
  and `<the bound> s bound`.
  After:
  the same three,
  and its words name one of the two ends.
- `native_git_bound::a_native_git_read_ended_at_its_bound_does_not_wait_for_a_hook_s_descendant`
  (the same file,
  `:302` to `:318`).
  Before:
  the same three words.
  After:
  the same three,
  and its words name one of the two ends.
- `service_landing_state::a_native_git_read_that_never_answers_ends_at_the_harness_bound_and_names_it`
  (`src/binary/binary_service_landing_state_tests.rs:244` to `:260`).
  Before:
  the failure holds `status`,
  the repository,
  and the bound.
  After:
  the same three,
  and its words name one of the two ends.
- `fault_trace_a_query_after_a_kill::a_recovery_query_held_by_a_pipe_fails_inside_the_bound_it_carries`
  (`src/binary/binary_fault_trace_a_query_after_a_kill_tests.rs:132` to `:140`).
  Before:
  the failure holds the whole bounded command line,
  bound included.
  After:
  the same,
  and its words name one of the two ends.
- the support's two readers,
  `native_git_within` and `text_of_within`,
  read the same sentence,
  and their reds are the first two controls above.

The words those controls now refuse,
and the readings they were shown failing on,
are in `rented-binary-failure-words-03-red-planted.log`:
the tree of `5b1f99d080` with four plantings,
restored after the call,
whose diff is `planted-diff-of-log-03-red-planted.patch`.

```text
     Summary [  11.836s] 10 tests run: 2 passed, 8 failed, 1566 skipped
```

The plantings,
and each red they produced:

- the sentence of the product's own line lost the command line,
  the directory and the bound:
  the two `native_git_bound` controls,
  the `service_landing_state` one,
  the `fault_trace_a_query_after_a_kill` one,
  and
  `support_native_git_command_failure_words::tests::the_words_of_a_line_that_answered_are_read_as_the_lines_own_ending`;
- the harness's sentence lost the directory:
  `support_native_git_command_failure_words::tests::a_ceiling_the_harness_met_on_a_command_the_kernel_already_ended_asks_for_the_harnesses_words`;
- the sentence of a wait that failed began with the harness's own mark:
  `support_native_git_command_failure_words::tests::a_ceiling_that_left_the_command_running_is_a_wait_that_failed`;
- the decision read an answer that is no ceiling of a wait as words of its own:
  `support_native_git_command_failure_words::tests::an_answer_that_is_no_ceiling_of_a_wait_is_a_wait_that_failed`.

## Step 6: the six runs on the final tip

Two merges of `origin/main` came after the first runs of the round:
`9ebb35ed72` (main as of `5cc8c4b5e1`) and `4f3796c714` (main as of `99c6d34038`,
which holds the tracing layer `a04a59f34c`).
The six runs were made once each on `4f3796c714`,
whose only difference from `main` is the seven source files this round changed and this page.
The repository's own `markdown/semantic-line-breaks` rule then asked for other line breaks
in the two new Rust files and in this page,
and those breaks change no word and no code line.
They came in `893b5c3e13`,
so the four runs this round's files reach were made once more on that tip,
and the whole library target was not run again there,
because no file it compiles changed:
the two files belong to the executable's own target.
Each log's first line is `git rev-parse HEAD` and its last line is the call's exit status,
and every log is in the round's `keep/` folder.

1. `native:rented:check -- jx-r1`:
   `rented-check-04d-final-tip-after-the-tracing-merge.log` on `4f3796c714`,
   ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 21.47s``,
   and `0.16s` for the fuzz sidecar,
   `exit=0`;
   and `rented-check-04e-final-tip-after-the-prose-breaks.log` on `893b5c3e13`,
   which names the two reformatted files as the sources it changed,
   ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 3.31s``,
   `exit=0`.
   A check run prints no test summary;
   the crate and the sidecar compiled,
   which is its whole answer.
2. `native:rented:clippy -- jx-r1`:
   `rented-clippy-05d-final-tip-after-the-tracing-merge.log` on `4f3796c714`,
   ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 19s``,
   no line beginning `error` or `warning`,
   `exit=0`;
   and `rented-clippy-05e-final-tip-after-the-prose-breaks.log` on `893b5c3e13`,
   no line beginning `error` or `warning`,
   `exit=0`.
3. `native:rented:test -- jx-r1` (the whole library target):
   `rented-test-whole-library-07c-final-tip-after-the-tracing-merge.log` on `4f3796c714`,
   `Summary [ 298.738s] 12573 tests run: 12573 passed (1 slow), 61 skipped`,
   `exit=0`.
4. `native:rented:test -- jx-r1 source_guard` (the whole `source_guard` module):
   `rented-test-whole-source-guard-08c-final-tip-after-the-tracing-merge.log` on `4f3796c714`,
   `Summary [  30.631s] 315 tests run: 315 passed, 12319 skipped`,
   `exit=0`;
   and `rented-test-whole-source-guard-08d-final-tip-after-the-prose-breaks.log` on `893b5c3e13`,
   `Summary [  31.622s] 315 tests run: 315 passed, 12319 skipped`,
   `exit=0`.
5. `native:rented:test:binary -- jx-r1` (the whole executable target):
   `rented-test-binary-whole-target-09c-final-tip-after-the-tracing-merge.log` on `4f3796c714`,
   `Summary [ 395.940s] 1572 tests run: 1572 passed (6 slow), 4 skipped`,
   `exit=0`;
   and `rented-test-binary-whole-target-09d-final-tip-after-the-prose-breaks.log` on `893b5c3e13`,
   `Summary [ 391.129s] 1572 tests run: 1571 passed (4 slow), 1 failed, 4 skipped`,
   `exit=100`,
   whose one red is another round's control and is named in Step 7.
6. `native:rented:format:rust -- --check`:
   `format-rust-check-06-final-tip.log` on `c61d5e5bad`,
   `[//package/git-policy/cli:format:rust] $ cargo fmt --check`,
   `exit=0`,
   nothing printed;
   and `format-rust-check-06b-final-tip-after-the-page.log` on `893b5c3e13`,
   `exit=0`,
   nothing printed.
   The last commits of the round change this page only,
   and the check ran again after the first of them,
   in `format-rust-check-06c-final-tip-after-the-run-page.log` on `76e62d068a`,
   `exit=0`,
   nothing printed:
   the Rust of this round's last tip is the Rust that check read,
   since no page is Rust.

The five added controls and the six controls this round changed,
by name,
in the whole executable run:

```text
        PASS [  10.730s] ( 505/1572) monochromatic-git-policy-cli::native_binary fault_trace_a_query_after_a_kill::a_recovery_query_held_by_a_pipe_fails_inside_the_bound_it_carries
        PASS [   0.646s] ( 820/1572) monochromatic-git-policy-cli::native_binary native_git_bound::every_native_git_command_a_fixture_starts_carries_its_own_bound
        PASS [   1.692s] ( 821/1572) monochromatic-git-policy-cli::native_binary native_git_bound::a_native_git_command_that_never_answers_ends_at_its_bound_and_names_it
        PASS [   1.698s] ( 822/1572) monochromatic-git-policy-cli::native_binary native_git_bound::a_native_git_read_ended_at_its_bound_does_not_wait_for_a_hook_s_descendant
        PASS [   1.743s] (1110/1572) monochromatic-git-policy-cli::native_binary service_landing_state::a_native_git_read_that_never_answers_ends_at_the_harness_bound_and_names_it
        PASS [   0.006s] (1264/1572) monochromatic-git-policy-cli::native_binary support_native_git_command_failure_words::tests::a_ceiling_that_left_the_command_running_is_a_wait_that_failed
        PASS [   0.006s] (1265/1572) monochromatic-git-policy-cli::native_binary support_native_git_command_failure_words::tests::a_ceiling_the_harness_met_on_a_command_the_kernel_already_ended_asks_for_the_harnesses_words
        PASS [   0.008s] (1266/1572) monochromatic-git-policy-cli::native_binary support_native_git_command_failure_words::tests::a_ceiling_whose_answer_keeps_words_of_its_own_is_read_as_those_words
        PASS [   0.006s] (1267/1572) monochromatic-git-policy-cli::native_binary support_native_git_command_failure_words::tests::an_answer_that_is_no_ceiling_of_a_wait_is_a_wait_that_failed
        PASS [   0.006s] (1268/1572) monochromatic-git-policy-cli::native_binary support_native_git_command_failure_words::tests::the_words_of_a_line_that_answered_are_read_as_the_lines_own_ending
```

The count of PASS lines under the module path of each `_tests.rs` file this round changed or added,
by a search of that same log (`09d`):
`native_git_bound::` 3,
`service_landing_state::` 14,
`fault_trace_a_query_after_a_kill::` 1,
and `support_native_git_command_failure_words::` 5.
Every one of those modules ran,
so no count is 0.

The call's own line about the sources it unpacked names this round's file in the run that compiles it for the
executable target
(`RENTED-MACHINE: sources changed since the last unpack: ... package/git-policy/cli/src/binary/binary_support_native_git_command_failure_words.rs ...`),
and it names the files the last two merges of `main` brought in the three runs that came after them,
so every one of these runs compiled a tree that held this round's change.

The runs before those two merges are kept too,
because they show what the mend and the lint fix were worth:

- `rented-check-04-final-tip.log` on `53e097f922`,
  `exit=0`;
  `rented-check-04b-final-tip-after-two-lint-fixes.log` on `c61d5e5bad`,
  `exit=0`;
  `rented-check-04c-final-tip-after-the-last-merge.log` on `9ebb35ed72`,
  `exit=0`.
- `rented-clippy-05-final-tip.log` on `53e097f922`,
  `exit=101`,
  the two findings named in Step 4;
  `rented-clippy-05b-final-tip-after-two-lint-fixes.log` on `c61d5e5bad`,
  `exit=0`;
  `rented-clippy-05c-final-tip-after-the-last-merge.log` on `9ebb35ed72`,
  `exit=0`.
- `rented-test-whole-library-07-final-tip.log` on `c61d5e5bad`,
  `Summary [ 296.671s] 12563 tests run: 12563 passed (1 slow), 61 skipped`,
  `exit=0`;
  `rented-test-whole-library-07b-final-tip-after-the-last-merge.log` on `9ebb35ed72`,
  the same 12563 of 12563,
  `exit=0`.
- `rented-test-whole-source-guard-08-final-tip.log` on `c61d5e5bad`,
  `Summary [  29.782s] 312 tests run: 312 passed, 12312 skipped`,
  `exit=0`.
- `rented-test-binary-whole-target-09-final-tip.log` on `c61d5e5bad`,
  `Summary [ 390.920s] 1572 tests run: 1571 passed (5 slow), 1 failed, 4 skipped`,
  `exit=100`:
  `process_cpu_counters_guard::a_thread_that_ended_between_two_readings_leaves_the_second_reading_no_smaller`
  failed at `src/binary/binary_support_process_cpu_counters_tests.rs:414` with
  "the process-wide number counts a worker thread's time and not the leader's alone:
  1 ticks against the 2 of thread 486541".
  That file is byte-equal to `origin/main`'s and its line is `main`'s
  (last changed at the move `0438c730a8` and the merge `af433b891b`),
  no file this round touched is in its reach,
  and the same control passed in the whole run `09c` on `4f3796c714`.
  This round can name neither a cause nor a mend of it:
  it is a whole-run red of `main`'s own,
  and the brief that holds it is another round's.

## Step 7: what was not verified, and what is open

- **The harness's own ceiling was never met by a real run of this round.**
  A whole run cannot show a red that comes once in fifty,
  and the arm where the harness's wait wins is exactly that rare.
  The evidence for that arm is therefore the one log that met it in the six controls
  (`rented-test-binary-08-whole-target.log` of the earlier round) and the deterministic control added here,
  which feeds the decision that very reading with no command at all.
  No run of this round measured how often the harness's wait wins.
- **Which end answers in a real run is not asserted,
  only named.**
  The four controls accept either end and say in their failure's words which one they met,
  because a host under load may make the harness's wait win;
  a control that demanded the product's own line would turn that race into a red.
  What is asserted is that the failure names its end.
- **Two whole-run reds of other rounds' controls were met,
  and neither is this round's.**
  `process_cpu_counters_guard::a_thread_that_ended_between_two_readings_leaves_the_second_reading_no_smaller`
  failed once,
  in `rented-test-binary-whole-target-09-final-tip.log` on `c61d5e5bad`,
  and passed in the two whole runs after it;
  The other is
  `worktree_removal_held_commit::a_merge_that_kept_the_worktree_for_a_hidden_process_is_named_by_its_line`,
  which failed once in `rented-test-binary-whole-target-09d-final-tip-after-the-prose-breaks.log` on `893b5c3e13`,
  where the sweep named this rented call's own hidden `sshd` (process 1683326) instead of the hidden child the control
  started (process 1683917),
  and passed in the whole run before it.
  Both files are byte-equal to `origin/main`'s,
  no file this round touched is in either control's reach,
  the four modules this round changed passed in both runs,
  and this round names neither a cause nor a mend of either:
  each is a whole-run red of `main`'s own,
  and the brief that holds it is another round's.
- **`REAPING`'s five seconds was not measured.**
  The brief holds them out of this round.
- **The five added controls' wording is not held to a capture.**
  Their sentences are this round's own words,
  written in `binary_support_native_git_command_failure_words.rs`,
  and the controls hold the sentences to the marks that read them;
  no program of another vendor prints them.
- **The second commit's message cites a scratch path.**
  `5b1f99d080`'s body ends by naming
  `keep/rented-binary-failure-words-01-red-old-decision.log` of the round's scratch folder,
  and a scratch path expires a day after its last change,
  so a reader a week from now finds no file there.
  The finding it points at is on this page,
  in Steps 3 and 4,
  and the log's name is enough to match.
- **One command was typed as a raw tool.**
  The formatter was checked once with `cargo fmt --check` in the crate
  folder instead of `mise run //package/git-policy/cli:format:rust -- --check`;
  both run the same tool with the same arguments,
  and the task's own run came after.
- **Another round's worktree was left in place.**
  The commit service wrote that it could not write
  `/home/user/Monochromatic/.git/worktrees/pi-git-policy-cli-mains-tip-builds-for-every-target-and-its-test-targets-run-whole-after-the-merges-of-the-early-afternoon-of-2026-12-08/monochromatic-git-policy-cli-removal-compared-with`
  and left that worktree standing with its branch ref now naming this branch's name.
  Nothing under it is this round's,
  so this round neither removed it nor wrote there;
  the coordinating session decides what it is.
- **Nothing of this crate was compiled on this workstation.**
  Every check,
  clippy and test run above was a rented call;
  the only local work was `cargo fmt` (twice),
  the repository linter,
  and `pandoc`.

## Step 8: the files this round touched

- `src/binary/binary_support_native_git_command_failure_words.rs` (new):
  the three sentences,
  the mark that names each end,
  and `what_the_answer_promises`.
- `src/binary/binary_support_native_git_command_failure_words_tests.rs` (new):
  the five controls of those words and that decision.
- `src/binary/binary_support_native_git_command.rs`:
  the support reads the wait's answer through the decision and writes the sentence of each end,
  and the sentence of a read the product's line ended moved into the new file unchanged.
- `src/binary/binary_native_git_bound_tests.rs`:
  both controls read which end answered and say it in each assertion's words.
- `src/binary/binary_service_landing_state_tests.rs`:
  the one control that reads this sentence does the same.
- `src/binary/binary_fault_trace_a_query_after_a_kill_tests.rs`:
  the one control that reads this sentence does the same.
- `src/binary/binary_tests.rs`:
  one `mod` line and its doc for the new file.
- `doc/the-two-endings-of-a-bounded-read-of-native-git-and-what-each-promises-2026-12-08.md`:
  this page.

The commits,
in order:
`4722b40336` (the decision,
with this support's old answer first),
`5b1f99d080` (the mend),
`53e097f922` (this page's first text),
`c61d5e5bad` (the two lint findings),
`16bfa0847a`,
`9ebb35ed72` and `4f3796c714`
(merges of `main`),
and the commit that carries this text.
