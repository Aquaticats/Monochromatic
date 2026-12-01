# The cap of starts has a control in `mpm-shadow`, and the nesting refusal names the count and the ways out

Recorded 2026-12-01T10:14:57-05:00.
Unapproved and non-final:
a Pi round wrote this while adding the control this crate was missing
and changing the one line its own count prints,
and the owner declares it final or not.

It answers item 67 of the merge owner's digest of the shadow tools,
as the Sonnet gate read of 2026-12-01 judged it
(`~/temp/agent/gate-read-of-four-shadow-tool-items-of-the-merge-owners-digest-2026-12-01/keep/review.md`,
scratch;
the read ran nothing of the crates),
and the part of that item the session took as the project's own,
with the owner's veto open
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Four items the shadow tools' merge owner left:
what the session takes,
with the owner's veto open"):

- the crate gets the end-to-end control of the cap its three siblings have;
- the line of its own count names the variable,
  the count,
  the limit and the ways out;
- one count for the four tools is a design choice nobody has asked for,
  and it is not made here.

Every quotation in this page is the run's own text,
with two substitutions and no other change:
the run's own folder under the round's scratch area is written `<the fixture>`,
and the one line `systemd-run` prints above the run is left out.
A script compared each block against the file it was copied from before this page was committed,
and no scratch path is cited as evidence here.

## The order the shim asks the two counts in

Read from `src/shim.rs`'s `run_shim`.
The numbers are line numbers of this branch's commit,
after the merge of `origin/main`'s `b447e8615b`.

1. The marker left for this process or its direct parent,
   `arrival_at_this_process` with `arrival_stop` (line 491).
   It stops with status 2 (`ARRIVAL_EXIT_CODE`,
   `src/shadow_identity/arrival_marker.rs:80`) when the marker names the name this shadow runs as,
   when the chain has made 8 shadow starts (`MAX_ARRIVAL_HOPS`,
   the same file,
   line 129) and the names keep changing,
   or when the marker names no tool at all.
   Nothing of the run has happened yet:
   not the lookup,
   not the count below,
   not the real program.
2. The same marker inherited through a program in between whose count is at the cap,
   `arrival_handed_on_at_its_cap` (line 499),
   with the line that says the program handed it on,
   and status 2.
3. The lookup of the real `mpm` (line 530).
   It stops nothing by itself;
   a `PATH` that holds no real `mpm` prints that message and exits 127.
4. This crate's own count,
   `nesting_depth` and `must_refuse` (lines 545 and 546),
   with `describe_nesting_refusal` and status 126
   (`MAX_NESTING` 4,
   `src/nesting.rs:49`;
   `EXEC_FAILED_EXIT_CODE`,
   `src/constants.rs:66`).

What that order means for a person:
the count in the shared marker is decided before the shadow reads `PATH` or the nesting count,
and the nesting count is decided only after a program was found,
which is why its line can name the program it refused to start.
Every `mpm-shadow` start is also a shadow start,
so in one chain this crate's count is never larger than the family's:
a chain of `mpm` starts through a program in between ends at the fifth shadow start with the marker reading 4,
and the family's cap is reached first only where the marker's count climbs faster than four `mpm` starts,
which is a start of one of the other three tools,
a program in between that drops `MPM_SHADOW_NESTING`,
or a marker written by hand.

## The controls this crate now has

`tests/never_start_another_shadow/the_cap_of_starts_end_to_end.rs`,
built on the helpers the crate's bounded-run fixtures already have
(`scratch`,
`copy_program`,
`link_as_tool`,
`write_real_script`,
`command_for`,
`run_bounded`,
`finished`,
`birth_of`,
`ARRIVAL_VARIABLE`).
Each case builds a folder of its own and puts a shadow link and a stand-in for the real program on `PATH`,
so no run here reaches a real `mpm`.

- `a_marker_at_the_cap_left_for_the_direct_parent_stops_the_shadow_with_the_cap_line`:
  status 2,
  one line,
  the count,
  the cap,
  the tool the marker was written for,
  the variable and the printed way out,
  and an empty standard output.
- `a_marker_at_the_cap_naming_another_process_stops_the_shadow_where_the_program_handed_it_on`:
  the handed-on stop,
  with its own sentence.
- `a_marker_one_start_below_the_cap_runs_the_real_program_and_the_count_goes_on_to_the_cap`:
  the real program runs,
  and the marker it is handed ends `hop=8 tool=mpm`.
- `a_ring_that_drops_the_nesting_count_ends_at_the_cap_of_starts`:
  8 starts of the program on `PATH`,
  status 2,
  the cap line,
  and a marker log climbing from one to eight.
- `the_way_out_the_cap_line_prints_lets_the_chain_go_on`:
  the stop first,
  then the same command behind the wrapper the line prints,
  which runs the real program.
- `the_way_out_the_cap_line_prints_does_not_lift_this_crates_own_count`:
  a ring that unsets the marker at every start still ends at 4 starts and status 126.

Two runs in `tests/shim/a_start_that_fails_and_the_nesting_bound.rs` take each way out the nesting line prints.
The words of that line are held by two controls:
`the_nesting_refusal_prints_the_commands_the_lookup_read_and_the_status` in `src/start_failure_tests.rs`,
and `a_shadow_nested_to_the_limit_refuses_to_start_another_program` in `tests/shim/`.

## The ring that drops the nesting count, run

The program on `PATH` that stands in for the real `mpm`,
which is what makes the ring:

```sh
#!/bin/sh
# The stand-in for the real `mpm`: it counts its own starts, logs the arrival marker it was handed, and starts
# this shadow again as its own child, with the nesting count dropped. It is the ring's middle program.
# It starts the shadow and waits for it rather than replacing itself with it, so the shadow it starts is a
# process the arrival marker does not name, which is the hand-off no check of a file sees.
n=0
if [ -f "$RING_COUNTER" ]; then read -r n < "$RING_COUNTER"; fi
n=$((n + 1))
printf '%s\n' "$n" > "$RING_COUNTER"
printf 'start %s marker=%s\n' "$n" "${MONOCHROMATIC_SHADOW_STARTED_BY:-none}" >> "$RING_LOG"
if [ "$n" -gt 12 ]; then
  printf 'the fixture ended a ring that did not end\n' >&2
  exit 1
fi
unset MPM_SHADOW_NESTING
"$RING_SHADOW" "$@"
```

The run,
with a `HOME`,
a data home and a cargo home of its own,
`PATH` holding the shadow's folder,
the script's folder and the stand-in's,
in that order,
and a bound of 12 starts in the script so a ring nothing ends stops itself:

```sh
env -i PATH=<shadow>:<scripts>:<real>:/usr/bin:/bin HOME=<home> XDG_DATA_HOME=<data> CARGO_HOME=<cargo> \
  RING_COUNTER=<counter> RING_LOG=<log> RING_SHADOW=<shadow>/mpm \
  <shadow>/mpm some-tool-verb x
```

It exited 2 after 8 starts of the program on `PATH`,
the fixture's own bound never fired,
and the log the script wrote,
one line per start,
is:

```text
start 1 script-pid=1866435 parent=1866367 marker=spawn 1866367 19082300 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=1 tool=mpm
start 2 script-pid=1866437 parent=1866436 marker=spawn 1866436 19082309 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=2 tool=mpm
start 3 script-pid=1866439 parent=1866438 marker=spawn 1866438 19082310 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=3 tool=mpm
start 4 script-pid=1866441 parent=1866440 marker=spawn 1866440 19082310 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=4 tool=mpm
start 5 script-pid=1866443 parent=1866442 marker=spawn 1866442 19082310 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=5 tool=mpm
start 6 script-pid=1866446 parent=1866445 marker=spawn 1866445 19082310 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=6 tool=mpm
start 7 script-pid=1866448 parent=1866447 marker=spawn 1866447 19082310 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=7 tool=mpm
start 8 script-pid=1866450 parent=1866449 marker=spawn 1866449 19082311 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=8 tool=mpm
```

The count climbing from one to eight at every start is what says the cap is what ended the ring,
and the line on standard error says which hand-off it was:

```text
monochromatic-mpm-shadow 0.2.7-alpha.32: stopped at once, before doing anything, because a program in between handed it the marker written by monochromatic-mpm-shadow 0.2.7-alpha.32 (process 1866449) for the real `mpm`; a shadow never starts a shadow, and this chain of starts has made as many shadow starts as one chain of starts may, and a program between its shadows handed the marker on. This shadow is the program at "<the fixture>/the-ring-that-drops-the-nesting-count/first/mpm-shadow" and runs as `mpm`. The programs called `mpm` on the PATH it was given are "<the fixture>/the-ring-that-drops-the-nesting-count/first/mpm", "<the fixture>/the-ring-that-drops-the-nesting-count/scripts/mpm", "<the fixture>/the-ring-that-drops-the-nesting-count/real/mpm". Put the real `mpm` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. This chain has already made 8 shadow starts, and one chain of starts may make 8: the count rides in the environment variable `MONOCHROMATIC_SHADOW_STARTED_BY`, which every shadow of this family writes into the environment of the program it starts. When the chain is one you meant to run, start the inner command with that variable unset, as `env --unset=MONOCHROMATIC_SHADOW_STARTED_BY <the command>`, or run the real `mpm` by its own path, where no shadow stands in front of it. Exit status 2 means this stop.
```

Standard output held no byte,
so the stand-in for the real `mpm` never ran.

Without dropping that variable the same ring ends at this crate's own count instead,
which is what the crate's older control measured and still measures:
4 starts,
`hop=1` to `hop=4`,
status 126.
The two runs are what say the cap is reachable here and that its control reaches it.

## The nesting refusal, before and after

Before,
with `MPM_SHADOW_NESTING=4` set and a real program behind the shadow on `PATH`,
status 126:

```text
mpm-shadow: refusing to start <the fixture>/the-nesting-line-before/real/mpm for `mpm installed`: this mpm-shadow was started by another mpm-shadow (nesting level 4, limit 4).
  cause: a shadow found a shadow (or a launcher of one) on PATH and took it for the real `mpm`, so each started the next; a shadow that starts itself would go on until the host refuses new processes.
  the `mpm` commands this run found on PATH, in the order the lookup read them:
    <the fixture>/the-nesting-line-before/first/mpm: skipped: it is this shadow
    <the fixture>/the-nesting-line-before/real/mpm: chosen by the lookup
  what to do: put the real `mpm` on PATH after the shadow, or remove the `mpm` from the `mpm` commands this run found on PATH that is a shadow, then run the command again.
  exit status: mpm-shadow exits with 126; nothing of `mpm installed` ran in this process, and the post-run cleanup did not run.
```

After,
the same fixture and the same environment,
the rebuilt shim,
status 126.
This capture is from the shim at the commits this page names,
and a later round merged into `main` changed how a path inside a line is shown
(`package/mpm-shadow/cli/doc/paths-in-the-lines-this-tool-prints-2026-12-01.md`);
that round leaves every word below as it stands here,
and a reader who rebuilds today sees a quote around a path where this capture has the bare path:

```text
mpm-shadow: refusing to start <the fixture>/the-nesting-line-after/real/mpm for `mpm installed`: this mpm-shadow was started by another mpm-shadow (nesting level 4, limit 4).
  cause: the `MPM_SHADOW_NESTING` value this process inherited is 4, so 4 mpm-shadow starts already sit above it, and this crate starts none at 4; a chain that deep is what this count stops, whether its starts came through programs in between or from a shadow that took a shadow for the real `mpm`.
  the `mpm` commands this run found on PATH, in the order the lookup read them:
    <the fixture>/the-nesting-line-after/first/mpm: skipped: it is this shadow
    <the fixture>/the-nesting-line-after/real/mpm: chosen by the lookup
  what to do: when the chain is one you meant to run, start the inner command with that variable unset, as `env --unset=MPM_SHADOW_NESTING <the command>`, or run the real `mpm` by its own path, where no shadow stands in front of it; when the chain is a loop, put the real `mpm` on PATH before every shadow of that name.
  exit status: mpm-shadow exits with 126; nothing of `mpm installed` ran in this process, and the post-run cleanup did not run.
```

Why the cause changed:
a chain a person built on purpose,
through a script the real `mpm` runs,
reaches this count with no shadow ever having mistaken another for the real `mpm`,
so the old cause named a fault that was not there.
The line now says what stopped the chain (this count) and leaves the two shapes open.

Why the words follow the cap's line:
the family's cap prints `env --unset=MONOCHROMATIC_SHADOW_STARTED_BY <the command>` and
"run the real `mpm` by its own path,
where no shadow stands in front of it",
and a person in a chain of this family should not have to learn two vocabularies for one repair.
The old sentence's garble,
"remove the `mpm` from the `mpm` commands",
is gone;
the repair for a chain that really is a loop is kept in its own clause.

## The ways out, run

The cap's way out,
run exactly as printed,
in the same folder,
with the same marker both times
(`spawn <this shell's pid> <its birth> monochromatic-cargo-shadow 0.1.5-alpha.29 hop=8 tool=cargo`):

```text
== the marker this run holds: spawn 1306737 18883949 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=8 tool=cargo
== 1. as it stands
monochromatic-mpm-shadow 0.2.7-alpha.32: stopped at once, before doing anything, because it was started by monochromatic-cargo-shadow 0.1.5-alpha.29 (process 1306737) as the real `cargo`; a shadow never starts a shadow, and this chain of starts has made as many shadow starts as one chain of starts may. This shadow is the program at "<the fixture>/the-way-out-the-cap-line-prints/first/mpm-shadow" and runs as `mpm`. The programs called `cargo` on the PATH it was given are "/usr/bin/cargo", "/bin/cargo". The programs called `mpm` on the PATH it was given are "<the fixture>/the-way-out-the-cap-line-prints/first/mpm", "<the fixture>/the-way-out-the-cap-line-prints/real/mpm". Put the real `mpm` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. This chain has already made 8 shadow starts, and one chain of starts may make 8: the count rides in the environment variable `MONOCHROMATIC_SHADOW_STARTED_BY`, which every shadow of this family writes into the environment of the program it starts. When the chain is one you meant to run, start the inner command with that variable unset, as `env --unset=MONOCHROMATIC_SHADOW_STARTED_BY <the command>`, or run the real `mpm` by its own path, where no shadow stands in front of it. Exit status 2 means this stop.
== 1. status: 2
== 2. behind the printed way out
REAL mpm some-tool-verb x
MARKER spawn 1306754 18883957 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=1 tool=mpm
== 2. status: 0
```

The second run is the printed command,
`env --unset=MONOCHROMATIC_SHADOW_STARTED_BY <the shadow> some-tool-verb x`,
with the marker still in the wrapper's own environment:
the real program ran,
and the marker it was handed counts this start as the first of a new chain.

The same way out does not lift this crate's own count.
The other ring's script keeps the nesting count and unsets the marker at every start
(`unset MONOCHROMATIC_SHADOW_STARTED_BY`),
and its log shows the family's count restarting at one while the nesting count climbs:

```text
start 1 marker=spawn 1301291 18880755 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=1 tool=mpm nesting=1
start 2 marker=spawn 1301311 18880762 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=1 tool=mpm nesting=2
start 3 marker=spawn 1301313 18880762 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=1 tool=mpm nesting=3
start 4 marker=spawn 1301315 18880762 monochromatic-mpm-shadow 0.2.7-alpha.32 hop=1 tool=mpm nesting=4
```

It ended at 4 starts with status 126 and the nesting line,
and no cap line anywhere in its standard error.

The nesting line's own two ways out run as printed.
`env --unset=MPM_SHADOW_NESTING` with the count set on the wrapper starts the real program
(status 0,
the stand-in's output),
and the real program by its own path answers while the count is still set on it
(status 0,
the stand-in's output),
which is the one the refusal names:
its first line prints the program's own path.

## The figure 4 and the record that says so

`MAX_NESTING` is 4 before and after,
and `must_refuse` still refuses from 4 on.
Neither a measurement nor an owner decision was added beside it.
The comment above the declaration still opens its why with
"Neither a measurement nor an owner decision stands beside this figure",
which is the sentence the crate's own control
(`src/the_limits_this_crate_ships_tests.rs`) looks for,
and it now cites the record that says the same in its own words,
`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
section "The figures a later round took for the limits L-9 named",
which lists `MAX_NESTING` (4) among the figures no measurement here stands beside,
"which is reasoning about which programs start which".

## The red runs

Each control was shown red by planting the fault it holds against and running it,
and each fault was taken out again before the next run:
a `git diff` with no hunk in the file is what said the tree was back.
No run of this page's controls passes on a sentence alone:
the service at the end of each line below is the assertion that failed.

- The cap control for the direct parent,
  with the shim's first arrival check deleted
  (the `arrival_at_this_process` arm together with the `arrival_stop` it asks):
  the shadow ran the real program and exited 0 where the control holds 2.
- The handed-on cap control and the ring,
  with the shim's second check deleted
  (the `arrival_handed_on_at_its_cap` arm):
  the handed-on case exited 0,
  and the ring ran past the cap to the fixture's own bound,
  which printed "the fixture ended a ring that did not end".
- The below-cap control,
  with `arrival_handed_on_at_its_cap()` replaced by `arrival_in_this_environment()` in the shim,
  so any inherited marker stopped the run:
  the marker one start below the cap stopped it with 2 instead of letting it through.
- The cap's way-out control:
  with the cap line's `{variable}` written as a name no shadow of this family writes,
  the printed command no longer let the run through,
  which says the control runs the line's own words and not a remedy of its own.
  An earlier attempt at this fault did not compile and proved nothing;
  it is not counted.
- The nesting line's words,
  the two way-out controls and the count itself,
  against three faults at once:
  `nesting_depth` answering the limit for an absent value (`src/nesting.rs`),
  the refusal naming the shadow's own path instead of the program the lookup chose (`src/shim.rs`),
  and the cause and the remedy restored to the words this page shows as the earlier line
  (`src/start_failure.rs`).
  The words control failed on the missing variable and on the loop clause,
  the count control failed on the variable's name,
  the `env --unset` control failed on the status (126 instead of 0),
  and the by-its-own-path control failed,
  saying the refusal does not name the real program's own path.
- The loop assumption alone,
  put back into the cause while every other word was kept:
  both controls that hold the cause failed with "the cause names no route but a loop".

The two runs that say the ways out work read status 0 and the stand-in's own output,
and the count is read from the program on `PATH`'s own counter rather than from what a test expects.
How each plant was made,
and the assertion it met,
is what a reader needs to repeat one;
the run's own output was kept for the round and expires with its scratch folder,
so nothing here rests on it.

## What this page does not claim

- It does not claim the figure 4 is measured or decided.
  Nothing here measures an honest chain,
  and no owner answer names four.
- It does not claim one count for the four tools.
  Both counts stay,
  and the decision that keeps them is the one quoted at the top of this page.
- It does not claim the cap line's words are new.
  They were merged in `b9e1185280`;
  what is new here is that this crate's shim is driven to that cap end to end.
- It does not claim the nesting line's cause is complete.
  It says what this count stops and leaves the shapes open,
  and a person still has to judge whether their chain is one they meant to run.
- It cites no scratch path as evidence.
  Every quotation above is a capture of a run,
  checked against the round's own records by a script,
  and each is reproducible with the fixtures and the commands the page shows.
