# A candidate whose identity cannot be read is no verdict, and the arrival stop is its backstop

Recorded 2026-12-01T08:58:41-05:00.
Unapproved and non-final:
a round of issue 6767 wrote this while writing the README section of the same name,
and the owner declares it final or not.

Issue 6767:
with an execute-only copy of this shadow named `pnpm` second on `PATH`,
`pnpm list` and `pnpm --version` ended at status 2 with the arrival-stop line,
and a working `pnpm` behind the copy never ran.
The stop is the designed backstop and it held.
No sentence of the README said any of it,
which was the gap this round mended.
The README's section "Never starts a shadow" now holds a subsection,
"A candidate whose identity cannot be read",
and the test named at the end of this record holds what that subsection describes.

This record keeps what a reader of the README does not need:
which function answers what,
where each of them is,
and what the difference costs.
Every path below is under `package/pnpm-shadow/cli/`.

## The identity check has two answers where the question has three

`src/shadow_identity/launcher_chain.rs`,
`shadow_behind`,
resolves the candidate at `:75`,
looks for a `.launch` record beside it at `:76`,
and then opens the file to read the section that carries the identity at `:80`:

```text
let file: fs::File = fs::File::open(&resolved).ok()?;
```

A file of mode `0100` can be run and cannot be read,
so the open fails with `EACCES`,
and the `?` returns `None` from the whole function.
Its own TSDoc says what that answer is,
at `:70` to `:71`:

> A file that cannot be opened or a record that names a missing file is "cannot tell":
> the arrival marker is the backstop for what this cannot see.

The same function answers `None` for a file it opened and found no identity section in,
because `identity_of_open_file` in `src/shadow_identity/elf_section.rs`
starts with `file.read_exact_at(&mut header, 0).ok()?` at `:93`,
and turns every read failure into `None` as well.
`Option<String>` has one absent value,
so "this file carries no identity" and "I could not look at this file" reach both callers as the same `None`.
The rule each caller applies to `None` is therefore the rule for "not a shadow",
and a candidate nobody could read is treated as a real tool.

## What the lookup does with it

`src/real_binary.rs`,
`find_in_path`.
The answer is used in one place:

```text
if shadow_behind(&candidate).is_some() {
    continue;
}
```

That is `src/real_binary.rs:203`,
and the next statement returns the candidate unchanged at `:208`.
So a candidate that came back "cannot tell" is not skipped,
and being the first of that name on `PATH`,
it is chosen.

The issue cites `src/real_binary.rs:134` for this.
At this base `:134` is a line of the TSDoc of `find_in_path`.
Merge `e52e4c67c6` (issue 6751) moved the function down,
and the call the issue means is `:203`.

## What the vetting does with it

`src/shadow_identity/vetted_program.rs`,
`vet`.
The check at the moment of the start tells the two states apart by the system's own error.

- `fs::File::open(program)` at `:170` answers `PermissionDenied`,
  and that arm is `:172` to `:197`,
  opens the file a second time with `O_PATH`,
  whose flag is `OPEN_BY_PATH_ONLY` at `:60`,
  and keeps `readable = false`.
- `identity_of_open_file_unless_launcher(&file, program)` at `:206` finds no `.launch` record,
  and asks `identity_of_open_file` about the `O_PATH` descriptor,
  whose first read fails exactly as the lookup's did,
  so no `VetRefusal::LeadsToShadow` is raised.
- `looks_compiled` at `:215` to `:216` is `readable` joined with a read of the magic,
  which is `false`,
  so `through_descriptor` at `:218` to `:219` is `false`.

A start that is not through the descriptor keeps the path it was found under:
`exec_target` answers `self.spelled` at `:281`,
and `command` builds `Command::new(&self.spelled)` at `:333`.
The TSDoc of `command` says so in words,
at `:310` to `:311`:

> A script,
> an unreadable program and a launcher keep their path

The issue cites `:136` to `:166` and `:207` to `:219`.
At this base the `O_PATH` arm is `:170` to `:205`,
and the descriptor decision is `:214` to `:219`;
the function grew when the start's own path was given to `command` and `exec_target`.

## What happens to the call

`src/shim.rs`,
`run_shim`.
Two routes reach the copy.

- The route that replaces the shadow with `pnpm`:
  `vet(&program, ...)` at `:430`,
  `mark_start` with `StartMode::Exec` at `:441`,
  and `command.exec()` at `:442`.
  The kernel follows the entry that was chosen to the mode-`0100` file and runs it.
  The last segment of the path it was given is `pnpm`,
  so the copy runs in shadow mode under the tool's name,
  and it inherits the start marker the instance above it wrote.
- The route that waits for `pnpm`,
  which a lone `--version` takes:
  `run_program` at `:455`,
  which vets at `:186`,
  and marks `StartMode::Spawn` at `:199`,
  so the marker names the first instance as the child's parent.

Either way the copy's first act is the stop at `src/shim.rs:279` to `:284`.
`arrival_at_this_process()` finds a marker written for this very process,
`arrival_stop(&arrival, SHADOWED_NAME)` at `src/shadow_identity/arrival_stops.rs:191`
finds the marker's tool equal to `pnpm`,
which is `ArrivalStop::SameTool`,
and `arrival_line` at `:323` prints one line,
and the process ends with `ARRIVAL_EXIT_CODE`,
which is 2.

## The reproduction

Measured 2026-12-01T08:49:32-05:00 against the binary built from this branch,
by `mise run //package/pnpm-shadow/cli:build` at status 0,
in a folder of the round's own,
with a `HOME`,
a `TMPDIR`,
an `XDG_RUNTIME_DIR`,
and a `PATH` of its own,
and with `DBUS_SESSION_BUS_ADDRESS` and `MONOCHROMATIC_SHADOW_STARTED_BY` unset.

The fixture:

- a copy of the built binary at mode `0755`,
  with a symbolic link named `pnpm` beside it,
  first on `PATH`;
- a second copy of the same binary at mode `0100`,
  with a symbolic link named `pnpm` beside it,
  second on `PATH`;
- a stand-in for the real `pnpm` in a third folder:
  a `/bin/sh` script that prints `REAL pnpm` and its arguments,
  and exits 0.
  It is a stand-in,
  so nothing here rests on what a real `pnpm` prints.

The four runs:

- `pnpm list` with the copy second on `PATH`:
  status `2`,
  no standard output,
  and the stop's one line on standard error.
- `pnpm --version` with the copy second on `PATH`:
  status `2`,
  no standard output,
  and the same one line.
- `pnpm list` with the same `PATH` without the copy:
  status `0`,
  `REAL pnpm list` on standard output,
  and no standard error.
- `pnpm --version` with the same `PATH` without the copy:
  status `0`,
  `REAL pnpm --version` and the wrapper's notice on standard output,
  and no standard error.

The two stop lines are the same text but for the process number,
and each is 1,348 bytes on one line,
which `wc --bytes` and `wc --lines` read from one capture per stream per run.
The stand-in behind the copy never ran:
its standard output is empty in both of those runs.

## The three ways out, measured

Same fixture and same folders,
measured the same day.

- The copy at mode `0500` instead of `0100`,
  still second on `PATH`,
  measured 2026-12-01T08:50:30-05:00:
  `pnpm list` ended 0 and the stand-in ran.
  A file the account can read is read,
  the identity is found,
  the lookup skips it as the shadow it is,
  and the search goes on to the stand-in.
- The stand-in's folder moved in front of the copy's,
  measured 2026-12-01T08:52:21-05:00:
  `pnpm list` ended 0 and the stand-in ran,
  and the copy was never started.
- Removing the entry was not run as a measurement of its own,
  because the run of the same `PATH` without the copy in the reproduction above is that run:
  the stand-in ran and the call ended 0.

## The line names the copy, so the issue's "Done means" holds

The stop the copy reaches prints this at this base,
with the fixture's paths elided:

```text
monochromatic-pnpm-shadow 0.1.3-alpha.4: stopped at once, before doing anything, because it was started by monochromatic-pnpm-shadow 0.1.3-alpha.4 (process <number>) as the real `pnpm`; a shadow never starts a shadow, and the program on PATH that runs it leads back to this shadow under the same name. This shadow is the program at "<the copy's own file>" and runs as `pnpm`. The programs called `pnpm` on the PATH it was given are "<the shadow's entry>", "<the copy's entry>", "<the stand-in's entry>". Put the real `pnpm` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. Exit status 2 means this stop.
```

The second sentence is `std::env::current_exe()` of the stopped program,
which is the copy's own file,
and the third lists every program of that name the stopped shadow's `PATH` held,
the copy's entry among them.
Both sentences came with issue 6766's round,
and the merge that changed the stop at its cap (`b9e1185280`) kept them.
So the clause of issue 6767's "Done means" that asks for the stop's line to name the copy holds here,
and this round changed nothing about the line.

What the line does not say is why the copy was reached.
It names the same crate and version on both sides,
and its repairs are the ones a loop needs.
That is what the README subsection adds,
and it adds no sentence to the line,
because the line belongs to the shared folder and four crates print it.

## A finding about the shared folder

`src/shadow_identity/` is byte-identical in four crates,
so this round changed none of it,
and this finding is the project's to act on rather than a round's diff.

`shadow_behind`'s answer is `Option<String>`,
and the caller cannot tell "nothing to see" from "could not see".
The TSDoc names the second answer "cannot tell" at `launcher_chain.rs:70` to `:71`,
but the type does not carry the distinction,
so `find_in_path` at `real_binary.rs:203` has no way to say which of the two it got,
and there is no place for a third decision even if a release wanted one,
such as asking `PATH` for the next candidate,
or naming the entry that could not be read.

What a round would change:
make the identity check answer three ways,
for example an `Option` inside a `Result`,
or an enum with an arm for "cannot tell",
and let `find_in_path` and `vet` decide what each of the three means.
That is a change to the shared folder,
to all four crates' copies of it,
and to the shared test file,
and it changes what every shadow of the family does with an unreadable candidate.
Nothing in this round's task requires it.
The README now says what happens,
and the backstop is what makes the current behaviour safe rather than silent.

A second and smaller fact about the same folder:
the sentence naming the stopped program's own path is what makes the state actionable at all,
since nothing else on the line can be looked up.
This round found no test that holds "the lookup gets no verdict and starts the copy" from the outside,
other than by comparing the two arms of the control below,
which is what the control does.

## The control

`tests/never_start_another_shadow/the_arrival_stop_line.rs`,
`an_execute_only_copy_second_on_path_stops_at_the_line_and_its_twin_without_the_copy_runs_the_stand_in`.

One test,
two arms,
over the fixture above.
The first arm ends at status `2`,
with the stop's one line naming the copy's own file and the `pnpm` entry in the copy's folder,
on both routes a start takes,
and the stand-in behind the copy never runs.
The twin runs the stand-in and ends 0.
The twin is what tells the first arm's silence apart from a fixture that failed for any other reason.

Red first:
the behaviour stands at this base,
so no assertion of it could be red before the change.
It was shown red by the one change to the fixture that removes the case,
the copy's mode `0100` becoming `0755`:

```text
thread 'the_arrival_stop_line::an_execute_only_copy_second_on_path_stops_at_the_line_and_its_twin_without_the_copy_runs_the_stand_in' panicked at tests/never_start_another_shadow/the_arrival_stop_line.rs:276:5:
assertion `left == right` failed: stderr:
  left: Some(0)
 right: Some(2)
```

The mode went back to `EXECUTE_ONLY`,
and the whole package's run then read its summary line:
142 tests run,
142 passed,
0 skipped.

## What holds each sentence of the README

- A check with two answers where the question has three:
  the source,
  `shadow_behind` in `src/shadow_identity/launcher_chain.rs`,
  and `identity_of_open_file` in `src/shadow_identity/elf_section.rs`.
- A file of mode `0100` can be run and cannot be read:
  the source,
  the `PermissionDenied` arm of `vet` at `src/shadow_identity/vetted_program.rs:172`,
  and the reproduction,
  in which a mode-`0755` copy in the same place behaves differently.
- A file that was not read answers what a real tool answers:
  the source,
  `src/real_binary.rs:203` and `:208`.
- The file is opened `O_PATH`:
  the source,
  `src/shadow_identity/vetted_program.rs:177`,
  and the constant at `:60`.
- A program that cannot be read is started by the path it was found under:
  the source,
  `:281` and `:333`,
  and the reproduction,
  in which the copy was started at all.
- The copy inherits the start marker the instance above it wrote:
  the source,
  `src/shim.rs:441` and `:199`,
  and the reproduction,
  whose stop is the one the marker decides.
- One line on standard error,
  and exit status `2`:
  the reproduction,
  one capture per stream per run,
  and the control.
- The real `pnpm` behind it never runs:
  the reproduction,
  whose stand-in printed nothing,
  and the control,
  whose twin is what shows the stand-in can print.
- The same `PATH` without the copy runs the stand-in and ends `0`:
  the reproduction,
  and the control's twin.
- The three ways out:
  two were run,
  at the times the subsection gives,
  and the third is the run without the copy.

## What this gives up

- The README's third way out is `chmod u+r`,
  and it is right only for a copy that is meant to be a shadow.
  Making a real `pnpm` readable changes nothing,
  and making an unrelated program readable does not stop it being chosen.
  The subsection says "that file" of the file the line names,
  and does not say the `chmod` is a general repair.
- The subsection adds 61 lines to a README that is already long.
  The alternative weighed was one sentence in "Exit codes" and a pointer to the shared crates' documentation.
  It was rejected because the shared documentation explains why the rule exists,
  and a person who meets the stop needs the three ways out in front of them.
- The measurement is of a stand-in,
  and not of a real `pnpm`.
  What the stand-in proves is that the third `PATH` entry is reached at all,
  and nothing here claims anything about what a real `pnpm` would print.

## What is open

- Whether the shared folder should answer three ways is the project's decision,
  not this round's.
- The two sentences of the line that this round measured are printed with the paths of one fixture on one machine.
  A `PATH` entry whose bytes are not valid UTF-8 was not part of this fixture,
  and the line's escaping of those is held by the shared unit test of `path_text`.
- AppArmor refused nothing in this round.
