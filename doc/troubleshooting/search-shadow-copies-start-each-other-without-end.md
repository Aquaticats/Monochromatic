# search-shadow 0.2.2 copies at different paths choose each other as the real `grep` and start each other without end

Note 2026-12-16T23:25:58-05:00:
`package/monorepo-task/core-exec/src/mpm-shadow.ts` is now `package/monorepo-task/core-exec/src/chromapm.ts`,
moved 2026-12-14 in `f6f0e0ef8b`.
the files under `package/mpm-shadow/cli` are now under `package/chromapm/cli`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/launcher.rs` is now `package/chromapm/cli/src/toolchain/launcher.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

Recorded 2026-11-07T15:40:00-05:00.

Note 2026-12-15T18:59:01-05:00:
the `toolchain:install` task this record names is now `mise run chromapm:install`
(renamed 2026-12-14 in `f6f0e0ef8b`);
the sentence recording what was run on 2026-11-07 keeps the name it had.

Status:
fixed in this repository's four shadow crates
(`monochromatic-search-shadow`,
`monochromatic-pnpm-shadow`,
`monochromatic-cargo-shadow`,
`monochromatic-mpm-shadow`;
the release records are in `doc/planning/one-release-each-batch-2026-11.md`,
section "Release record:
the shadows never start a shadow").
The tools are `package/search-shadow/cli`,
`package/pnpm-shadow/cli`,
`package/cargo-shadow/cli` and `package/mpm-shadow/cli`,
which this repository owns,
so there is no upstream to file against.
The owner's rules,
verbatim:
"We should never invoke ourselves recursively.
That's bad design.
Audit,
remove,
and ban that design aggressively.";
"nothing should ever wait forever or indefinitely".

## Symptom

A `cargo-shadow` test hung for more than twelve minutes
(measured by the cargo-shadow agent on 2026-11-07).
`strace -e execve` showed two `search-shadow` links named `grep`:
the main checkout's `.cache/search-shadow-bin/grep` (0.2.2) and a linked worktree's stale link of 0.2.1.
Each picked the other as the real `grep` and replaced itself with it,
in the same process,
at about 89 percent of one CPU.
The agent killed that `grep`;
refreshing the worktree's links with `mise run toolchain:install` ended it for good.
The earlier launcher fix
(`doc/troubleshooting/chromapm-launcher-names-a-deleted-release-folder-after-a-newer-install.md`) does not reach it,
because the `search-shadow` links are not launchers.

## Root cause

`find_in_path` of `search-shadow` skipped a `PATH` candidate only when its resolved path equalled the running program's resolved path
(`package/search-shadow/cli/src/real_binary.rs`,
lines 196 to 200 before the fix):

```rust
if let Ok(real) = fs::canonicalize(&candidate)
    && real == skip
{
    continue;
}
```

`.cache/search-shadow-bin/*` are direct symlinks to the versioned program folder of the toolchain
(`ls -l`:
`rg -> .../cargo-monochromatic-search-shadow/0.2.2/monochromatic-search-shadow-0.2.2-x86_64-unknown-linux-gnu/search-shadow`),
so two trees that hold two copies at two paths each have the other's link first on its `PATH`:
the first shadow resolved to its own path and skipped itself,
found the second tree's link,
which resolves to another path,
took it for the real `grep`
and replaced itself with it (`replace_process`,
`package/search-shadow/cli/src/launch.rs`,
`command.exec()`);
the second did the same in return.
The version is not the trigger,
only the path:
two copies of one version at two paths loop the same way.
`exec` keeps the process number,
so there is no process limit to stop it
and nothing counts the hops:
`search-shadow` had no loop guard at all.

An earlier reading was wrong:
the sentence in the launcher document above,
"`pnpm-shadow` and `search-shadow` have the same skip rule and are covered by the same rewrite",
is not true.
`search-shadow` had no launcher-record rule and no guard,
and the other shadows had guards of their own
(`pnpm-shadow` and `cargo-shadow`:
an environment value that lists the candidates already picked and ends the chain after at most eight hops;
`mpm-shadow`:
a nesting count that allows four levels),
each of which lets a shadow start another shadow before it stops.

## The same design in the other shadows

Starting a shadow as the real tool was a property of every `*-shadow` lookup,
not of `search-shadow` alone:

- `pnpm-shadow`:
  `find_in_path` skipped by resolved path only
  (`package/pnpm-shadow/cli/src/real_binary.rs`,
  `skip.contains(&resolved)`).
  Another version at another path was started once,
  then the guard (`PNPM_SHADOW_GUARD`) made the second instance skip the first's pick,
  and the chain ended at the real pnpm after one or two extra shadow starts.
  Red test:
  the real pnpm saw no arrival marker (no shadow had been skipped) and a script that starts the other shadow ended with 127 instead of an arrival stop.
- `cargo-shadow`:
  `find_in_path_with_image` skipped the running image by inode,
  and launchers whose `.launch` record leads back to it.
  Another version at another path was started,
  and its own guard stopped it with the long arrival message and exit status 2:
  the whole `cargo` command failed
  although a real cargo stood behind both.
- `mpm-shadow` shim (`mpm`):
  `find_in_path` skipped its own path and launchers whose record names its own path.
  Another version was started as a child,
  each took the other as the real `mpm`,
  and `MPM_SHADOW_NESTING` ended the chain at the fourth level with exit status 126:
  four nested shadows and a failed command.
- `mpm-shadow` launcher (`run_launcher`,
  `package/mpm-shadow/cli/src/toolchain/launcher.rs`):
  it replaces itself with the program its record names
  and checked nothing about that program.
  A record that names its own launcher,
  or two records that name each other,
  loop in the same process without end.
  Both cases were reproduced by tests that ran into their five second bound.
- The Git wrapper (`package/git-policy/cli`) already has the arrival marker `CLI_GIT_STARTED_AS_GIT`
  (`src/native/invocation/started_as_git.rs`,
  tests in `src/native/binary/binary_never_self_start_tests.rs`);
  it is the model for the rule in section `The same design in the other shadows` and was not changed.
- Checked and not a shadow or a launcher:
  `package/monorepo-task/core-exec/src/mpm-shadow.ts` (runs a named program,
  never a `PATH` lookup of its own name),
  and the programs that start themselves by `current_exe` for a server (`file-enforcer`):
  they are not found through `PATH` under a shadowed name.

## Verification

Reproduction (a disposable directory under `${HOME}/temp/agent`,
two copies of the installed 0.2.2 program,
`PATH=<copy a>:<copy b>:/usr/bin`,
`strace --follow-forks --trace=execve`,
inside `systemd-run --user --scope` with `CPUQuota=25%`,
`MemoryMax=256M`,
`TasksMax=64`,
`IOWeight=10`,
`RuntimeMaxSec=20`,
killed by the script after four seconds):

```text
outcome: still running after 4 s, killed
execve lines: 419 in 4.00 s = 105 per second (under strace)
  210 x <scratch>/a/grep
  209 x <scratch>/b/grep
processes still naming the scratch directory: none
```

Before the fix,
the new tests (`package/search-shadow/cli/tests/never_start_another_shadow.rs`),
run once under a capped scope with a five second bound per run:
two controls passed;
three loops hit the bound
(`two_copies_of_different_versions_that_each_come_first_for_the_other_end_at_once_and_the_real_tool_runs`,
`two_copies_with_no_real_tool_behind_them_end_at_once_with_the_not_found_message`,
`a_script_that_starts_the_other_shadow_stops_on_arrival_with_one_line_and_a_non_zero_status`);
two failed at once (`a_launcher_record_that_names_another_shadow_version_is_skipped`,
the arrival marker test).
The other three crates have the same tests (`tests/never_start_another_shadow.rs`),
and the `mpm-shadow` launcher loops added two more bounded failures.

## Fix

One rule,
in three parts,
none of which looks at a path or a version
(`src/shadow_identity.rs`,
a byte-identical copy in each of the four crates;
`tests/shadow_identity_copies.rs` fails when they differ,
and since 2026-11-27 that file is itself one of the copies and sits in the `tests/` folder of all four crates,
so each package's own test task runs it and the crate whose copy changed fails first,
issue 6609):

1.  Identity.
    Every shadow program carries `MONOCHROMATIC-SHADOW-IDENTITY/1 <crate> <version>` in the ELF section `.monochromatic_shadow_identity`.
    A lookup skips a candidate that carries it,
    and follows a launcher's `.launch` record (at most eight hops) and judges the program it names.
    A launcher is a copy of `mpm-shadow`,
    which carries the text,
    so a launcher with a record is never judged by its own bytes.
2.  The start.
    The chosen program is opened once,
    checked while open and,
    when compiled and not a launcher,
    started through the open file (the way `cargo-shadow` vets its real cargo).
3.  Arrival.
    Every start of the real tool that a shadow's shim makes sets `MONOCHROMATIC_SHADOW_STARTED_BY` (mode,
    process number,
    birth identity,
    starter),
    and a shadow that finds it left for its own process or its direct parent stops at once with one line and exit status 2.
    This catches what no check of a file sees (a script that runs a shadow).
    A script that the real tool runs is further down and passes.
    Since 2026-11-30 the marker also names the tool that start looked up and counts the starts of its chain,
    so a script that reaches another tool of the family runs
    (section "The marker names the tool a start looked up and counts its chain").

`mpm-shadow`'s launcher additionally refuses a record chain that leads back to the launcher,
in a circle,
or through more than eight launchers
(`src/toolchain/launcher_chain.rs`),
with exit status 126 and a message,
before it replaces itself.

No shared crate was added:
the four crates share no dependency,
the existing `guard.rs` and `notice_marker.rs` are already copies between `cargo-shadow` and `pnpm-shadow`,
and a new published crate changes the release and pin surfaces and the crates.io footprint that the owner wants small.
A shared crate is the broader option and is left to the owner.

## Limits

- A tree whose links point at an older `search-shadow` (or any older shadow) is not protected until `mise run chromapm:install` runs in it:
  the older program has no identity and no arrival check,
  and the lookup of the newer one skips it by identity only when the older one carries the text.
  An older copy still starts a newer one as a real tool,
  and the newer one then stops on arrival with the one line,
  instead of looping.
- A launcher with no record that leads to a shadow is started once and stopped on arrival;
  the toolchain's own launchers always have a record.
- `cargo-shadow`'s install step starts the real cargo inside its contained runner (`src/cargo_run.rs`,
  `src/bounded_run.rs`,
  `src/control_group.rs`) and does not set the arrival marker on that start.
  That start keeps its vetting (`vet` refuses a shadow while the file is open,
  and `refuse_if_ourselves` runs again before the start),
  and the cargo it starts was chosen by a lookup that now skips every shadow by identity.
  Whether `CARGO_SHADOW_GUARD` reaches that start was not checked.
- A candidate that cannot be opened,
  or a record that names a file that does not exist,
  is no verdict:
  the arrival stop is the backstop.
  Noted 2026-12-01T11:06:16-05:00:
  what a lookup chooses is unchanged,
  and the stop now says why it was reached.
  When the account that ran the stopped copy cannot read the program's own file,
  the one line every shadow of the family prints gains one sentence
  (`unreadable_file_sentence` in each crate's `src/shadow_identity/arrival_stops.rs`):
  the program's own file cannot be read by the account that ran it,
  a search meeting a file it cannot read cannot see what that file is,
  and that is one way to reach the stop,
  with the three repairs that fit (make the file readable,
  remove it,
  or put the real tool before it on `PATH`).
  The sentence never says a search chose the copy,
  because a wrapper script that narrows `PATH` and starts the tool by name reaches the same stop with no search having
  chosen anything (issue 6766),
  and a copy whose file can be read prints the line it printed before.
  `cargo-shadow`'s own long message,
  which carries the path its lookup chose,
  says the firmer thing there:
  that it chose that file,
  could not read it,
  and so could not see that it is a shadow.
  The decision behind this is the coordinating session's,
  with the owner's veto open
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  the section "A lookup candidate whose identity cannot be read"),
  and the one way the owner may still choose instead,
  passing such a candidate over only when a readable real tool stands later,
  is in `doc/handover/questions-for-the-owner.md`.
- Only 64-bit little-endian ELF programs are read for the identity.
  A shell script or a byte copy of a shadow made without its section is not recognized by its bytes.
- The cost measured with `hyperfine` (500 runs per arm,
  `rg x` through a link to `true`,
  run under `env`):
  mean 2.2 ms for the installed 0.2.2 against 2.3 ms for the change,
  and 2.1 ms against 2.4 ms in the repeat.

## The marker names the tool a start looked up and counts its chain

Recorded 2026-11-30T12:32:14-05:00 (issue 6769).

GNU installs `/usr/bin/egrep` and `/usr/bin/fgrep` as four-line shell scripts
whose last line is `exec grep -E "$@"` and `exec grep -F "$@"`.
Running one therefore passes through the `grep` on `PATH`,
this shadow's own link,
and reaches the very process the arrival marker named
([the README's rule for these scripts](../../package/search-shadow/cli/README.md#egrep-and-fgrep-are-scripts-that-run-grep)).
The marker named no tool,
so that `grep` shadow could not tell an arrival that reaches another tool from one that reaches the same tool,
and it stopped:
every `egrep` and `fgrep` run through the shadow ended with status 2 and no search,
while `grep` itself was fine.

The red below is from the release this branch starts at.
The fixture had its own `HOME`,
`XDG_RUNTIME_DIR` and `PATH`,
whose first folder held the fixture's shadow links,
and whose second held copies of `/usr/bin/egrep`,
`/usr/bin/fgrep` and `/usr/bin/grep`:

```text
$ egrep needle FILE
egrep: warning: egrep is obsolescent; using grep -E
monochromatic-search-shadow 0.2.3-alpha.2: stopped at once, before doing anything, because it was started by monochromatic-search-shadow 0.2.3-alpha.2 (process 1175832) as the real `grep`; a shadow never starts a shadow. Put the real `grep` before the shadows on PATH, or remove the program on PATH that leads back to a shadow. Exit status 2 means this stop.
[exit status 2]
```

`fgrep` printed the same line with its own name,
and `egrep --version` printed GNU's version on standard output,
the warning and that stop on standard error,
and exited 2.
With `SEARCH_SHADOW_ALLOW_WIDE=1`,
`egrep -r needle` at a repository root stopped the same way,
where `grep -r needle` searched and exited 0.

### What changed

The marker carries two more fields after the four it had:
`hop=<n>`,
how many shadow starts this chain has made (the first counted as one),
and `tool=<name>`,
the name the starting shadow looked up.
A shadow stops on an arrival meant for its own process or its direct parent in three cases.
The first case is that `tool` is the name it runs as,
because looking the real tool up again would reach this very program once more.
The second is that `hop` has reached eight,
because a chain that changes names never repeats one.
The third is that the marker names no tool at all.
A name that differs below the limit is a script that runs another tool of the family,
and that run goes on.
`hop` counts the shadow starts of one chain,
and the start that stops is the ninth.

A shadow that a script of the family reached also leaves the version and help announcement to the shadow of the name a person typed,
so `egrep --version` prints GNU's version and one line,
not one line per shadow the chain started.

### Why the fields go at the end

`splitn(4, ' ')` in every installed release reads the fourth field as the rest of the marker,
so an older program reads `hop=8 tool=grep` as part of the starter's identity,
still matches the process number and birth identity,
and still stops with exit status 2.
Measured on a copy of the release this branch starts at:
the four-field marker stopped it (exit status 2),
and a marker that put the tool name before the identity did not (exit status 0,
the real tool ran),
so a name in an earlier field would have made every installed shadow run the real tool again.
For the same reason a newer shadow stops on a marker with neither field instead of running it,
which is what `ArrivalStop::NoToolName` says.
The other side is free:
the four crates carry the rule as byte-identical copies,
so all four copies of the marker changed in one round and every installed release still reads the new marker.

### Green

`egrep needle FILE` and `fgrep needle FILE` print the real script's warning on standard error and the match on standard output,
byte for byte as a direct run of the same script does,
and exit 0.
`egrep --version` prints GNU's version and then the one line naming `egrep`,
and exits 0.
`SEARCH_SHADOW_ALLOW_WIDE=1 egrep -r needle` at a repository root prints the same matches as
`SEARCH_SHADOW_ALLOW_WIDE=1 grep -r needle` does through the shadow,
with GNU's warning from the real script on standard error,
and exits 0.
The stop still ends a script that starts a shadow under the shadow's own name (one line,
status 2),
a ring of scripts whose names keep changing (one line,
status 2,
at eight starts),
and a copy of an older release reached through such a script.

## A hand-off through a program the shadow started

Recorded 2026-11-30T21:31:30-05:00,
by the round `cargo-shadow-cli-a-cargo-on-path-that-runs-the-shadow-as-a-child-ends-at-the-hop-rule-and-never-at-the-scopes-process-limit`.
This section is unauthorised and non-final:
the owner declares completion,
and what is open is the deep legit chain the count now bounds (see "What it costs").

### Symptom

A program named after the tool on `PATH` that runs the shadow as a child of its own,
rather than replacing itself with it,
made the shadow start itself without end.
Measured with `TasksMax=64` on the scope,
so the scope's own refusal ended the run.
The count is the number of starts of the program on `PATH`,
one line per start in a log the script writes:

- `cargo`:
  62 starts,
  then `fork: Resource temporarily unavailable` (status 254).
- `pnpm`:
  62 starts,
  the same end.
- `grep` (search-shadow):
  31 starts,
  the same end (each level of that ring holds two processes).
- `mpm`:
  4 starts and exit status 126,
  which is mpm-shadow's own nesting count and not this defect.

Every start of the first three rings wrote a marker counting `hop=1`,
so the chain's count began again at every start and the cap of eight was never reached.

### The line that dropped the count

`mark_start` in `src/shadow_identity/arrival_marker.rs` read the count the shadow inherited through
`arrival_at_this_process()`
(the call stood at line 670 of that file before this change,
`if let Some(found) = arrival_at_this_process()`),
and that function answers only a marker written for this very process or for its direct parent.
A shadow started by a program the previous start began is a third process,
so the count was dropped there.

The hand-off this crate makes to `systemd-run` does not drop it.
`ControlGroup::launcher` in `src/control_group.rs` copies every variable the command was given onto the launcher
(`Some(set) => launch.env(name, set)`,
line 426 of that file),
and `systemd-run --user --scope` moves its own process into the scope and becomes the program,
so the program's parent is still the shadow and the parent test holds.
Measured with a scope of the shape the launcher builds
(`systemd-run --user --scope --slice=agent-work.slice --property=... -- /bin/sh -c ...`),
where the program printed the marker it was given and its own and its parent's process numbers:
the marker arrived unchanged,
the program's number was the one the scope named,
and its parent was the calling process.

### What changed

The rule reads the count of the marker it inherited,
whoever that marker was written for,
and a count that has reached `MAX_ARRIVAL_HOPS` ends the start of a marker handed on through a program in between,
with a stop of its own,
`ArrivalStop::TooManyHopsThroughAnotherProcess`.
Its line names how the marker arrived,
because the process it names is not the starter of this one:
"because a program in between handed it the marker written by ...".
The three older reasons still decide a marker written for this process,
and the same name is still the tighter of them.

The change is in the shared folder,
so all four copies carry it,
and the four shims stop on the new reason beside the older ones.
`search-shadow` builds the marker of its own `exec` start without a `Command`,
so the reader it uses is the new `arrival_in_this_environment`.

### Green

The same fixture,
after the change,
with the same `TasksMax=64` on the scope:

- `cargo`,
  `pnpm` and `grep`:
  8 starts of the program on `PATH` each,
  then one line on standard error and status 2,
  for example
  `monochromatic-cargo-shadow 0.1.5-alpha.28: stopped at once, before doing anything, because a program in between handed it the marker written by monochromatic-cargo-shadow 0.1.5-alpha.28 (process ...) for the real `cargo`; a shadow never starts a shadow, and this chain of starts has made as many shadow starts as one chain of starts may, and a program between its shadows handed the marker on.`
- `mpm`:
  4 starts and its own nesting refusal,
  as before,
  and its four markers now read `hop=1` to `hop=4`.

Each crate's suite holds the ring end to end,
with a fixture that stops itself four starts past the cap,
so a run the rule does not end fails the test instead of hanging it or leaving processes behind.

### What it costs

The count now continues for a program the real tool runs and that calls the shadow again,
which is a legitimate chain:
`cargo build` that runs a script that runs `cargo` reads `hop=2`,
and a chain nested eight deep would stop where it used to run.
That depth is what the cap allows,
and the same name and the same process number still decide a marker written for this process,
so a script that reaches the shadow once is unaffected.
The way not taken is a journal keyed by the workspace,
which would tell a legitimate chain from a ring by what is being built,
at the cost of a file written on every start and a key that fails for a read-only tree.

## Upstream filing decision

Not applicable:
all four tools are this repository's own,
so there is no third party to report to.
