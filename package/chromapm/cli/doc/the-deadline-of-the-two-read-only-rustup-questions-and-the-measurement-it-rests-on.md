# The deadline of the two read-only `rustup` questions, and the measurement it rests on

## The actual queries during the daily update at 2026-12-22T00:30:33-05:00

[Issue 7163](https://github.com/Aquaticats/Monochromatic/issues/7163) records the installation failure.
Codex ran the published Git wrapper's installer through Pants.
Both read-only questions timed out.
Chromapm reported 0.8 s elapsed for a 0.5 s deadline,
including the attempt to stop the process.
Direct runs returned the installed compiler and the installed component list.
The ordinary installer succeeded on retry and committed the lock at `11744a4c279`.

Codex measured both commands with `nightly-2026-12-22` from `chromapm.lock.json`.
The clock was Node's `performance.now()` across each `spawnSync` and its output capture.
The environment,
rotating command order and 20 ms gap matched the November procedure.
The first entry of each round advanced by one among `rustup --version`,
`rustup which --toolchain nightly-2026-12-22 rustc`,
`rustup component list --installed --toolchain nightly-2026-12-22` and `/bin/true`.
The workload was the regular daily update and ongoing development.
The two runs each used 32 rounds between 2026-12-22T05:29:48Z and 2026-12-22T05:30:33Z.
Every call exited successfully.
The output checks required the version label,
the compiler path and the installed `rustc-dev` component.

- Run A had a control median of 91.067 ms and range of 28.248 to 5,494.044 ms.
  The median for `which` was 52.680 ms with range 6.931 to 570.477 ms.
  Its paired ratio had median 0.516 and range 0.022 to 6.356.
  Listing components took 230.062 ms at the median and 38.875 to 511.147 ms.
  Its paired ratio had median 1.778 and range 0.022 to 7.022.
  The spawn control took 2.407 to 100.356 ms with median 9.349 ms.
- Run B had a control median of 185.409 ms and range of 40.021 to 353.174 ms.
  The median for `which` was 100.719 ms with range 9.917 to 247.458 ms.
  Its paired ratio had median 0.469 and range 0.094 to 1.869.
  Listing components took 234.740 ms at the median and 100.510 to 748.023 ms.
  Its paired ratio had median 1.459 and range 0.346 to 8.260.
  The spawn control took 1.201 to 261.975 ms with median 10.544 ms.

The spread prevents a claim about relative speed.
Four of 128 valid answers exceeded the old deadline,
two for each question.
The longest valid answer of either question took 748.023 ms.
The 5,494.044 ms observation was a version check,
which has no deadline.
The pre-existing margin test requires at least ten times the longest measured answer.
Rounding 7,480.23 ms up to a whole second gives 8 s.
A request that crosses 2 s already reports the deadline that applies to it.
A query that never answers can now wait 7.5 s longer.
The same limit on stopping a child applies after the deadline.
The original decision still covers only these two questions.
The old build failed the updated margin and CPU accounting controls at `52b6c50583f`.
No new owner acceptance of this implementation is recorded.

## Original deadline measurement at 2026-11-30T11:50:02+00:00

The November results and limits describe the original build.

What:
`mpm-shadow` ends `rustup which --toolchain <channel> rustc` and `rustup component list --installed --toolchain <channel>` at a deadline,
fails the command when it reaches it,
and never reads a question it ended as an answer.
Why:
The owner's answer of 2026-11-30 chose that these two waits end at a deadline with a failure saying the toolchain's parts could not be read,
and that the bound comes from a measurement of the slowest honest answer.
This file is that measurement,
the derivation of the bound,
the words a person reads,
and what each place that reads one of the two answers does when the question ends.

Status:
**unapproved and non-final**.
Written by the round that made the change,
from its own runs.
The owner declares completion.

## Which of the two recorded figures held

Two figures were in the tree before this round,
and they were not the same measurement.

The package's record of its second-pass reads,
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
keeps the 2026-11-28 measurement that shipped the wait line (merge `da10506b07`).
That round timed three arms interleaved in each of 40 rounds:
this machine's real `rustup 1.29.3` answering `--version`,
and a stand-in answering `which --toolchain <channel> rustc` and `component list --installed --toolchain <channel>`.
The real control took 4.39 ms at the median and 45.61 ms at its slowest,
the stand-in's two answers 12.85 ms and 12.63 ms at their medians and 26.58 ms and 26.28 ms at their slowest,
and the slowest answer of all three arms was the control's 45.61 ms (`doc/handover/questions-for-the-owner.md`,
the section "Open:
whether a deadline ends `mpm-shadow`'s wait for a program it started").

That 45.61 ms holds:
it is a real `rustup`'s slowest read-only answer in that round,
and the figure is recorded beside the arm it came from.

What does not hold is the sentence both the record and `src/toolchain/runner/the_bounds_on_a_wait.rs` drew from it:
"2 s is 75 times the slowest ordinary question and 157 times the median of the two questions".
Those two factors are 2000 ms over the stand-in's slowest 26.58 ms and over the mean of the stand-in's two medians,
12.74 ms.
A stand-in's answer is not an ordinary question of this program's,
and no real `rustup` was timed at either question that round,
so "the slowest ordinary question" was 45.61 ms,
which 2 s is 44 times.
The median of the two questions had no real figure at all before this round.
Both places now say what the 2026-11-28 round measured and what it did not.

## The measurement of the two real questions

Taken on 2026-11-30 with the account's own `rustup`,
against the toolchain the repository's lock pins (`nightly-2026-11-30`),
by `measure.ts` in this round's scratch folder,
in two runs of 300 rounds each.
Each round timed four arms in a rotating order,
so no arm always took the wake-up after the pause:

- the control,
  `rustup --version`,
  which is the nearest read-only question to "nothing at all" and the arm every ratio below is against;
- `rustup which --toolchain nightly-2026-11-30 rustc`;
- `rustup component list --installed --toolchain nightly-2026-11-30`;
- `/bin/true`,
  the spawn floor:
  what starting any program costs at all.

Every arm got the environment `Context::rustup_query` gives a question (the inherited one,
plus `RUSTUP_AUTO_INSTALL=0` and `RUSTUP_TERM_COLOR=never`) and the account's own `HOME`,
`RUSTUP_HOME`,
`CARGO_HOME`,
`XDG_STATE_HOME` and `XDG_CACHE_HOME`.
A pause of 20 ms followed every call.
Nothing made load:
the four programs are read-only,
and other rounds were building on this machine while the runs went,
which is its ordinary state.

Run A ended at 2026-11-30T11:50:02.939Z (its own clock,
from the run's JSON):

- control:
  median 12.928 ms,
  slowest 25.424 ms,
  fastest 9.981 ms;
- `which`:
  median 5.427 ms,
  slowest 17.711 ms,
  fastest 3.828 ms;
- `component list --installed`:
  median 21.073 ms,
  slowest 30.582 ms,
  fastest 16.694 ms;
- spawn floor:
  median 2.327 ms,
  slowest 15.286 ms,
  fastest 1.400 ms.

Run B ended at 2026-11-30T11:50:51.669Z:

- control:
  median 12.572 ms,
  slowest 21.348 ms,
  fastest 9.185 ms;
- `which`:
  median 5.530 ms,
  slowest 9.272 ms,
  fastest 4.004 ms;
- `component list --installed`:
  median 21.081 ms,
  slowest 34.559 ms,
  fastest 16.739 ms;
- spawn floor:
  median 2.257 ms,
  slowest 6.469 ms,
  fastest 1.469 ms.

The ratios,
each from paired samples in the same round (`AGENTS.md` rule `TVC`):

- `which` over the control:
  median 0.42,
  range 0.21 to 1.38 in run A,
  and median 0.44,
  range 0.26 to 0.68 in run B;
- `component list --installed` over the control:
  median 1.65,
  range 0.69 to 2.70 in run A,
  and median 1.65,
  range 1.08 to 2.72 in run B.

The control is the slower of the two questions here,
and that is not a typo:
`rustup --version` reads more of its own configuration than `which` does,
and `component list --installed` reads the toolchain's manifest.
What the figures are for is the spread,
not an expectation about which question is slow.

The slowest answer of either question,
over both runs' 600 answers of each,
was 34.559 ms.
The slower question's median was 21.081 ms.
The run-to-run spread on unchanged input (`AGENTS.md` rule `QNB`):
the control's slowest sample was 1.97 times its median in run A and 1.70 in run B,
`which`'s 3.26 and 1.68,
and `component list --installed`'s 1.45 and 1.64.
A difference smaller than that spread is noise,
which is why every figure above is stated as a pair of runs.

## The bound, and how far it lies from that answer

`THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS` is 500 ms,
in `src/toolchain/runner/the_bounds_on_a_wait.rs`,
beside `THE_SLOWEST_HONEST_ANSWER_MEASURED`,
which is the 34.559 ms above.

500 ms is 14 times the slowest of the 1,200 answers the two runs took.
That margin is the judgement in this bound,
and it is stated as such:
the same rounds showed a slowest sample up to 3.26 times its own median,
so a host three times worse again than the worst sample here still answers inside the bound.
Of the round figures near it:
250 ms would be 7 times that answer,
1 s 29 times,
and 2 s 58 times;
500 ms is the smallest one that keeps a whole order of magnitude over the worst answer measured,
and every one of them is below `A_WAIT_LONGER_THAN_ORDINARY`,
the 2 s at which the wait line prints,
so neither question ever reaches a line whose sentence would say no deadline ends the wait it names.

What it gives up,
which the owner's answer names:
an honest answer slower than 500 ms is reported as unreadable.
A toolchain folder on a network file system,
the first question after a boot,
and a host loaded far past what these runs saw can all take longer,
and the command then says it could not read the toolchain's parts instead of waiting.

The way not taken is the 2 s the wait line already uses:
it would tolerate a host 58 times slower than the slowest answer measured here,
at the cost of an unattended run hanging four times as long,
and of a wait line whose sentence and the deadline would fall at the same moment.

## The words a person reads

Copied from a run of this branch's release build at the user boundary,
at 2026-11-30T07:58:27-05:00,
against a stand-in `rustup` that never answers either question,
in a scope holding this repository's plan and lock:

```text
mpm-shadow: `rustup which --toolchain nightly-2026-11-30 rustc` gave no answer within 0.5 s of this command starting it, so this command stopped waiting for it, ending it if it was still running, and the toolchain's parts could not be read. That is not an answer that the toolchain holds nothing: this command stops rather than act on an answer that never came, so nothing is installed, removed or written down on the strength of it. The bound is 0.5 s because that is about 14 times the slowest of 1,200 ordinary answers these two questions gave in a measurement taken for this release, on one machine, on 2026-11-30, so a machine whose ordinary answers are slower than that one's gets less room than 14 times. A busy machine, the first question after a boot, or a toolchain folder on a network file system can be slower than the measurement was. Run the command again when the machine is quieter, and if the same question still does not answer, run `rustup which --toolchain nightly-2026-11-30 rustc` yourself: what that prints, or the toolchain folders it reads, is then what to look at
```

The sentence names the question with the arguments it was given,
the bound it waited out and how many times an ordinary answer that bound is,
what could not be read,
that the state is not "the toolchain holds nothing",
and the two things a person can do next.
The figure "14 times" is computed from the two constants when the sentence is built,
so it cannot drift from them.

The same run exits 1 and prints nothing on standard output,
which is what the next section says each command does.

## Every place that reads one of the two answers

The first question,
`rustup which --toolchain <channel> rustc`:

- `list`,
  through `observe_tool` and `observe_all`:
  the command fails with the sentence and prints no report,
  where it used to report the tool as `observed=(absent)`.
- `install`,
  through `observe_tool` in the sync:
  the tool is reported failed with the sentence,
  and no `rustup toolchain install` and no `rustup component add` or `target add` runs for it.
- `update`,
  through `observe_tool`:
  the same failure,
  and nothing is resolved for that row.
- the farm links,
  `link_the_farm` in the sync:
  the pass ends with the sentence,
  and the report holds neither a link nor a program named missing.
- a manager's program a removal asks for,
  `the_manager_program_of`:
  the answer is `CannotAsk` with the sentence,
  which is the answer the removal keeps the install for.
- a program lookup on a `rustup-toolchain` row,
  `Context::find_bin_of`:
  the failure,
  where a `None` used to mean "that program is absent".
- the postinstall links and commands:
  the link is not made and the command is not run,
  and the failure is the pass's own.

The second question,
`rustup component list --installed --toolchain <channel>`:

- `install`,
  through `reconcile_rust_parts` and `run_checked`:
  the tool is reported failed with the sentence,
  and nothing is added.
- `list`,
  through `missing_rust_parts`:
  the drift line says `its components and targets could not be read: <the sentence>`,
  and no line names a declared part as lacking.

Two places hand the answer through and ask no question of their own:
`plan_old_copies` and the older-copy plans in `managed_losers`.
They judge only rows this repository publishes,
and `is_repository_published` holds for a `cargo-binstall` or archive row alone,
so no `rustup-toolchain` row reaches them.
Their code keeps everything and names the reason if a question ever ends there,
and a control holds the predicate that makes it unreachable.

## The 2 s line

The wait line is unchanged for every program that keeps no deadline:
`cargo binstall`,
`tar`,
`unzip`,
`gh`,
an installer,
a compile.
For the two questions it no longer prints at all:
their deadline comes first,
and a line saying that no deadline ends a wait would be false about them.
A request that carries a deadline is named by the line differently,
should a future caller give one a deadline longer than 2 s:
the line then says when this command ends that wait.

## The controls

Each control was run red before it was trusted.
The plants are in the round's report;
each was one edit,
rebuilt,
run,
and taken out again.

The seam,
in `src/toolchain/runner/the_runner_that_starts_a_real_program_tests.rs` and
`src/toolchain/runner/waiting_for_a_program_tests.rs`
(after 2026-11-30 the file these stood in,
`src/toolchain/runner_tests.rs`,
is gone,
and each control sits beside the part it holds,
commit `48aa903362`):

- `an_answer_just_inside_the_deadline_is_read_as_the_answer`;
- `an_answer_just_outside_the_deadline_is_ended_and_carries_no_stream`;
- `a_program_that_answers_after_it_was_ended_is_never_read_as_an_answer`;
- `a_program_that_never_answers_is_ended_at_the_deadline_and_reaped`;
- `the_deadline_ends_the_program_it_was_given_and_no_other`;
- `the_wait_a_question_ended_is_the_clock_it_was_given`;
- `a_wait_past_the_notice_inside_the_deadline_is_named_and_then_answered`.

The two questions and the places that read their answers,
in `src/toolchain/the_two_questions_end_at_their_deadline_tests.rs`:

- `the_two_questions_carry_the_deadline_and_no_other_request_does`;
- `the_shipped_deadline_rests_on_the_measured_slowest_honest_answer`;
- `a_which_question_ended_at_its_deadline_is_not_an_absent_toolchain`;
- `a_program_lookup_on_a_rustup_row_reports_the_ended_question`;
- `list_fails_instead_of_reporting_a_toolchain_nobody_could_read`;
- `install_starts_no_rustup_for_a_toolchain_whose_parts_could_not_be_read`;
- `the_farm_links_nothing_for_a_toolchain_whose_parts_could_not_be_read`;
- `install_adds_nothing_when_the_parts_question_ended`;
- `list_does_not_count_a_toolchain_as_holding_no_parts_when_the_parts_question_ended`;
- `an_empty_parts_listing_is_an_answer_that_the_toolchain_holds_no_parts`,
  the positive control that keeps an empty listing an answer;
- `a_removal_asks_the_manager_and_keeps_the_install_when_the_question_ended`;
- `no_copy_a_prune_judges_belongs_to_a_rustup_toolchain_row`.

Two of these were written after a plant caught a real miss in this branch:
`install` and `list` built the parts question inline from `rustup_query`,
so it carried no deadline at all,
and every control that answers with a stand-in ending stayed green.
They now read the deadline off the request each place asked.

## What this measurement does not cover

- A toolchain folder on a network file system.
  No such folder was mounted for this round,
  and the bound's own sentence says that state is reported as unreadable.
- The first question after a boot,
  with everything it reads cold in the page cache.
  Both runs came after minutes of other work on this machine.
- A machine that is much busier than this one was.
  The rounds ran beside other agents' builds,
  and the spread above is what that produced.
- A real `rustup` that hangs.
  Every state of the deadline was built with a stand-in,
  and no claim above about a real `rustup` rests on a stand-in.
- Windows and macOS:
  the deadline is one call of `std::process::Child::kill`,
  and only Linux was run.

## Read a toolchain while a descendant keeps the pipes open at 2026-12-13T03:53:10+00:00

Codex checked the installed `mpm-shadow 0.2.7-alpha.45` launcher on Linux.
This is unapproved evidence for the two read-only checks.
The fixture used a disposable home,
a copy of the repository's Rust declaration and corresponding lock entry,
and a stand-in for `rustup` that recorded every call.
Both checks saw `RUSTUP_AUTO_INSTALL=0`.
The tests used `nightly-2026-12-11`.

- With the Android targets omitted,
  `mpm-shadow list` named both missing targets.
  With the targets supplied it reported the tool in sync.
- For each query the stand-in printed an answer,
  started `sleep` with both output pipes inherited and exited.
  The sleep duration was four times the bound in `THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS`.
  The child was still sleeping when `list` returned status 1.
  An unreadable `which` answer produced a diagnostic on standard error.
  An unreadable component list produced a drift report naming the timeout on standard output.
  Neither case accepted the bytes that arrived before the pipes closed.
- `mpm-shadow install --frozen-lockfile rust` returned status 1 in both cases.
  The `which` case reported separate failures for the installation check and the exposure directory.
  The component case reported a failure for the Rust row.
  The call log contained only `which` and `component list --installed` requests.
  Both the plan and lock compared byte for byte with the originals.
  The command still prepared launcher locks and exported `RUSTUP_TOOLCHAIN` to mise.
- A successful install established ten links in each fresh checkout.
  Then each failing install left all ten in place,
  the exposed `rustc` stand-in still ran and a retry with closed pipes succeeded.
  Every recorded descendant exited.

This checks what happens when the immediate program ends before its output streams close.
The stand-ins do not measure compiler performance or establish that descendants are killed.
Programs that install or build tools retain their existing wait policy.
