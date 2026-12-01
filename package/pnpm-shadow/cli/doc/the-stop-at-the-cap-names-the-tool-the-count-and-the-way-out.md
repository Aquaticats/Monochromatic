# The stop at the cap names the tool the marker was written for, the count, and the way out

Recorded 2026-12-01T06:32:36-05:00.
Unapproved and non-final:
a round of 2026-12-01 wrote this while changing the one line a stop at the cap prints,
and the owner declares it final or not.

The findings it answers are M2 and M3 of
`package/pnpm-shadow/cli/doc/second-pass-read-of-0.1.3-alpha.4-of-2026-12-01.md`,
and M-3 of `package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md`:
a person whose chain of nested starts reached the cap was told that a shadow had started a shadow,
was shown the repairs of a `PATH` order and of removing a program,
and was told nothing about the count that stopped them,
while the line spoke of the tool this shadow runs as
and never of the tool the marker was written for.

## The chain that reproduced it

The stop was reproduced before anything was changed,
with this branch's built shadows and no change to them.
The fixture puts a link named `cargo` to the built `cargo-shadow` and a link named `pnpm` to the built `pnpm-shadow` first on `PATH`,
and a stand-in for each real program after them:

```sh
#!/bin/sh
# <fixture>/bin-real/cargo: the stand-in the cargo shadow chooses as the real cargo
n=$(( $(cat "$RING_CARGO_COUNTER" 2>/dev/null || echo 0) + 1 ))
printf "%s\n" "$n" > "$RING_CARGO_COUNTER"
printf "real cargo #%s marker=%s\n" "$n" "${MONOCHROMATIC_SHADOW_STARTED_BY:-none}" >> "$RING_LOG"
if [ "$n" -eq 1 ]; then
  cargo "$@"
else
  pnpm "$@"
fi
```

```sh
#!/bin/sh
# <fixture>/bin-real/pnpm: the stand-in the pnpm shadow chooses as the real pnpm
n=$(( $(cat "$RING_PNPM_COUNTER" 2>/dev/null || echo 0) + 1 ))
printf "%s\n" "$n" > "$RING_PNPM_COUNTER"
printf "real pnpm #%s marker=%s\n" "$n" "${MONOCHROMATIC_SHADOW_STARTED_BY:-none}" >> "$RING_LOG"
cargo "$@"
```

The run:

```sh
env --unset=DBUS_SESSION_BUS_ADDRESS --unset=MONOCHROMATIC_SHADOW_STARTED_BY \
  HOME=<fixture>/run/home TMPDIR=<fixture>/run/tmp XDG_RUNTIME_DIR=<fixture>/run/xdg \
  RING_CARGO_COUNTER=<fixture>/run/cargo-counter RING_PNPM_COUNTER=<fixture>/run/pnpm-counter \
  RING_LOG=<fixture>/run/log.txt \
  PATH=<fixture>/bin-shadows:<fixture>/bin-real:/usr/bin:/bin \
  timeout 60 <fixture>/bin-shadows/cargo ring
```

It made eight shadow starts and stopped the ninth,
which is the `pnpm` shadow,
and every stand-in logged the marker it was handed:

```text
real cargo #1 marker=exec 2877183 17903783 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=1 tool=cargo
real cargo #2 marker=exec 2877186 17903783 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=2 tool=cargo
real pnpm #1 marker=exec 2877189 17903783 monochromatic-pnpm-shadow 0.1.3-alpha.4 hop=3 tool=pnpm
real cargo #3 marker=exec 2877192 17903784 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=4 tool=cargo
real pnpm #2 marker=exec 2877196 17903784 monochromatic-pnpm-shadow 0.1.3-alpha.4 hop=5 tool=pnpm
real cargo #4 marker=exec 2877200 17903785 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=6 tool=cargo
real pnpm #3 marker=exec 2877203 17903785 monochromatic-pnpm-shadow 0.1.3-alpha.4 hop=7 tool=pnpm
real cargo #5 marker=exec 2877206 17903785 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=8 tool=cargo
```

The chain began with `cargo`,
the marker the ninth start inherited was written by a `cargo` shadow for the real `cargo`,
and the start that stopped is the `pnpm` shadow.
It printed this line,
exit status 2,
and the real `pnpm` was never started.
The line is one line:

```text
monochromatic-pnpm-shadow 0.1.3-alpha.4: stopped at once, before doing anything, because a program in between handed it the marker written by monochromatic-cargo-shadow 0.1.5-alpha.29 (process 2877206) for the real `pnpm`; a shadow never starts a shadow, and this chain of starts has made as many shadow starts as one chain of starts may, and a program between its shadows handed the marker on. This shadow is the program at "/home/user/Monochromatic/.claude/worktrees/pi-shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does/package/pnpm-shadow/cli/target/release/pnpm-shadow". The programs called `pnpm` on the PATH it was given are "/home/user/temp/agent/shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does-scratch/repro-a-chain-begun-by-cargo/bin-shadows/pnpm", "/home/user/temp/agent/shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does-scratch/repro-a-chain-begun-by-cargo/bin-real/pnpm", "/usr/bin/pnpm", "/bin/pnpm". Put the real `pnpm` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. Exit status 2 means this stop.
```

Two things are wrong with it,
and they are the two findings:

- It says the marker was written "for the real `pnpm`",
  while the marker holds `cargo`.
  The tool it names is the one this shadow runs as,
  which is the other end of the chain.
- It gives no count,
  no variable and no way past the cap.
  Its two repairs,
  a `PATH` order and removing a program,
  answer a loop,
  and this chain is no loop:
  every start was a start a person's chain meant to make.

## What the line says now

The same chain,
run again after the change,
prints this line and exits with status 2:

```text
monochromatic-pnpm-shadow 0.1.3-alpha.4: stopped at once, before doing anything, because a program in between handed it the marker written by monochromatic-cargo-shadow 0.1.5-alpha.29 (process 2892630) for the real `cargo`; a shadow never starts a shadow, and this chain of starts has made as many shadow starts as one chain of starts may, and a program between its shadows handed the marker on. This shadow is the program at "/home/user/Monochromatic/.claude/worktrees/pi-shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does/package/pnpm-shadow/cli/target/release/pnpm-shadow" and runs as `pnpm`. The programs called `cargo` on the PATH it was given are "/home/user/temp/agent/shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does-scratch/repro-a-chain-begun-by-cargo/bin-shadows/cargo", "/home/user/temp/agent/shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does-scratch/repro-a-chain-begun-by-cargo/bin-real/cargo", "/usr/bin/cargo", "/bin/cargo". The programs called `pnpm` on the PATH it was given are "/home/user/temp/agent/shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does-scratch/repro-a-chain-begun-by-cargo/bin-shadows/pnpm", "/home/user/temp/agent/shadow-tools-a-stop-at-the-cap-of-starts-names-the-tool-the-chain-began-for-and-what-a-person-with-a-deep-chain-does-scratch/repro-a-chain-begun-by-cargo/bin-real/pnpm", "/usr/bin/pnpm", "/bin/pnpm". Put the real `pnpm` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. This chain has already made 8 shadow starts, and one chain of starts may make 8: the count rides in the environment variable `MONOCHROMATIC_SHADOW_STARTED_BY`, which every shadow of this family writes into the environment of the program it starts. When the chain is one you meant to run, start the inner command with that variable unset, as `env --unset=MONOCHROMATIC_SHADOW_STARTED_BY <the command>`, or run the real `pnpm` by its own path, where no shadow stands in front of it. Exit status 2 means this stop.
```

Each part,
and what it rests on:

- The opening names the tool the marker was written for,
  which is `arrival.tool`:
  the tool the start before this one looked up.
  It is the marker's own field and not a reading of the code
  (`src/shadow_identity/arrival_marker.rs`,
  the `tool=` field).
- This shadow's own name is said as well,
  in `This shadow is the program at "<path>" and runs as `pnpm`.`,
  because a stop at the cap is where the two names differ.
- The programs of both names are listed,
  the marker's first and this shadow's own second,
  each list built from the `PATH` the shadow was given,
  so the entry a person has to act on is on the line whichever end of the chain it is.
- The count,
  the cap and the variable:
  `This chain has already made 8 shadow starts, and one chain of starts may make 8`,
  and the variable `MONOCHROMATIC_SHADOW_STARTED_BY`,
  which is `ARRIVAL_VARIABLE` and the same name `arrival_marker.rs` writes.
- The two ways out:
  starting the inner command with that variable unset,
  or running the real program by its own path.
  The first was run (the section "The way out,
  run");
  the second was not,
  and it is the advice this line gave before the change.
- The repairs that answer a loop are still there,
  in the words they had,
  because a same-name stop is one of the four stops this line prints.

The two sentences about the count are added for the two stops at the cap only
(`TooManyHops`,
`TooManyHopsThroughAnotherProcess`).
A same-name stop and an older-release stop print what they printed,
and a control holds that
(`a_stop_that_is_not_the_cap_says_nothing_about_the_count`).

## The way out, run

The line tells a person whose chain is legitimate to start the inner command with
`MONOCHROMATIC_SHADOW_STARTED_BY` unset.
That advice was run,
on the same fixture,
with the stand-in that is handed a marker counting eight starting the next name with the variable unset:

```sh
case "$marker" in
  *" hop=8 tool="*) env --unset=MONOCHROMATIC_SHADOW_STARTED_BY "$next" ring; exit $? ;;
esac
```

The chain then went past the cap:
its ninth start was handed a marker counting one,
and it ran on until the fixture's own bound of twelve stand-in runs ended it
(thirteen shadow starts,
the last of which the fixture's bound stopped).
The stand-ins logged:

```text
real pnpm #7 marker=exec 2842281 17885459 monochromatic-pnpm-shadow 0.1.3-alpha.4 hop=7 tool=pnpm
real cargo #8 marker=exec 2842284 17885459 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=8 tool=cargo
real pnpm #9 marker=exec 2842288 17885459 monochromatic-pnpm-shadow 0.1.3-alpha.4 hop=1 tool=pnpm
real cargo #10 marker=exec 2842291 17885460 monochromatic-cargo-shadow 0.1.5-alpha.29 hop=2 tool=cargo
```

So the variable unset starts a fresh count,
which is what the line says it does.

## What the cap rests on

`MAX_ARRIVAL_HOPS` is 8 and stays 8.
The figure now cites two measurements rather than one:

- The recorded honest chain of this family's name mapping,
  two starts,
  from the run of 2026-11-30 in
  `package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
  the section "The longest honest chain,
  two starts".
- The nesting this repository's own tasks make,
  measured 2026-12-01 for the quantity the count measures since a hand-off carries it:
  one shadow start,
  over four tasks of the repository,
  in the same record,
  the section "The nesting this repository's tasks make,
  one shadow start".
  Two of those tasks made one `cargo` start each,
  one made one `pnpm` start,
  and one made none.

`THE_DEEPEST_NESTING_MEASURED` is 1 and sits beside the bound in
`src/shadow_identity/arrival_marker.rs`,
and a control in `src/shadow_identity_tests.rs` fails the build if the bound falls below eight times it,
as the older control does for four times the recorded chain.

## What this change gives up

- The line names the last two names of a chain that changed names,
  not the first one.
  A marker holds the tool the start before this one looked up,
  and nothing in it remembers the start the chain began with,
  so a chain that changed names three times shows its last two names and no more.
  Naming the first start would need a field the marker does not have,
  and a release that adds one is a change to the marker's format,
  which this round did not make.
- Length.
  The line the reproduction printed before the change is 1,255 bytes,
  and the one it printed after it is 2,236 (`wc --bytes`,
  one line each).
  The two files are the round's own,
  and the change is 981 bytes of it.
  It is still one line.
- A `PATH` that holds many programs of both names makes the line longer still,
  and the two lists are not deduplicated against each other.

## The controls

Two controls in the shared `src/shadow_identity_tests.rs` are red before the change and green after it,
in each of the four crates' copies:

- `a_stop_at_the_cap_names_the_tool_the_marker_was_written_for_and_the_programs_of_that_name`
- `a_stop_at_the_cap_says_the_count_reached_the_cap_names_the_variable_and_gives_the_way_out`

A third,
`a_stop_that_is_not_the_cap_says_nothing_about_the_count`,
passes before and after,
and its red is shown by adding the cap sentences to every stop:
with that patch it failed on
`a stop that is not the cap names the count's variable: ...`,
and it passed again once the sentences were back on the two cap stops alone.

Each crate's own end-to-end suite holds the line as the built shadow prints it:

- `package/pnpm-shadow/cli/tests/never_start_another_shadow/the_arrival_marker.rs`,
  `a_chain_that_keeps_changing_names_stops_at_the_limit_with_the_cap_line`,
  a marker naming `mpm` at the cap;
  and the ring test,
  `a_program_on_path_that_runs_this_shadow_as_a_child_ends_at_the_cap_with_the_line_the_rule_prints`.
- `package/cargo-shadow/cli/tests/never_start_another_shadow/the_arrival_marker.rs`,
  the same two names.
- `package/search-shadow/cli/tests/never_start_another_shadow/the_arrival_marker.rs`,
  `a_marker_naming_another_tool_of_the_family_stops_only_when_its_names_keep_changing_too_long`,
  whose marker holds `egrep` while the shadow runs as `grep`,
  and `a_ring_of_scripts_that_hands_the_search_to_another_name_ends_at_the_hop_limit`.

`mpm-shadow` has no end-to-end test of a cap stop;
its own suites hold the same-name stop and the marker's shape,
and the shared unit controls hold the cap for it.

## The files this changed

- `src/shadow_identity/arrival_stops.rs`:
  the line,
  and the sentence naming this shadow's own path and name.
- `src/shadow_identity/arrival_marker.rs`:
  what the cap rests on,
  and `THE_DEEPEST_NESTING_MEASURED`.
- `src/shadow_identity.rs`:
  the re-export of that constant.
- `src/shadow_identity_tests.rs`:
  the three controls and the control that holds the bound above the measured nesting.
- `tests/never_start_another_shadow/the_arrival_marker.rs` in the three crates that have a cap test:
  the assertions the new line has to keep.

Every file of the first four is byte-identical in the four crates,
and `tests/shadow_identity_copies.rs` reads that.

No signature another crate calls changed:
`arrival_line` keeps its three parameters,
and the tool the marker holds is read from the `Arrival` it is already given.
