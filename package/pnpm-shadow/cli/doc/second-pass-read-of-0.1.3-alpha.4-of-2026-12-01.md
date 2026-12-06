# The second-pass read of `pnpm-shadow` `0.1.3-alpha.4`

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

## Second pass of `monochromatic-pnpm-shadow` 0.1.3-alpha.4, read on 2026-12-01

Unapproved and non-final.
A Claude Sonnet reader wrote this for the session that released the version.
Only the owner declares a release read,
final or approved.
Everything below was read,
not run:
I compiled nothing,
ran no test and started no binary.
Each finding says whether I read it or reasoned it.

## What I read

- Tags:
  `monochromatic-pnpm-shadow-v0.1.3-alpha.3` is `3741827dfa`,
  `monochromatic-pnpm-shadow-v0.1.3-alpha.4` is `ae6123d6a8` (2026-12-01T09:34:46Z).
  Both existed locally.
  The working tree of `package/pnpm-shadow` is clean and `HEAD` is the newer tag,
  so every `path:line` below is the
  newer tag.
- The diff of `package/pnpm-shadow/cli` between the tags:
  17 files,
  4461 insertions,
  220 deletions.
  I read the diff of the README,
  `Cargo.toml`,
  `Cargo.lock`,
  `src/shim.rs`,
  `src/shadow_identity.rs`,
  `src/shadow_identity/vetted_program.rs`,
  `src/shadow_identity/arrival_marker.rs` (removed lines),
  `src/shadow_identity_tests.rs`,
  `src/refused_start_tests.rs`,
  `tests/never_start_another_shadow.rs` and `tests/never_start_another_shadow/fixtures.rs`.
- Whole at the newer tag:
  the README,
  `src/shim.rs`,
  `src/main.rs`,
  `src/real_binary.rs`,
  `src/constants.rs`,
  `src/refused_start.rs`,
  `src/shadow_identity.rs`,
  `src/shadow_identity/arrival_marker.rs`,
  `src/shadow_identity/arrival_stops.rs` (new),
  `src/shadow_identity/start_name_directory.rs` (new),
  `src/shadow_identity/vetted_program.rs`,
  `src/shadow_identity/launcher_chain.rs`,
  `tests/never_start_another_shadow/the_arrival_marker.rs`
  (new),
  `tests/never_start_another_shadow/the_arrival_stop_line.rs` (new),
  `tests/never_start_another_shadow/bounded_run.rs`,
  `Cargo.toml`,
  and both files under the crate's `doc/`.
- There is no `SPEC.md` in the crate at the newer tag (`git ls-tree` lists none),
  so the README is the only written
  contract.
- Cross-checks:
  the shared files (`src/shadow_identity.rs`,
  `src/shadow_identity/*`,
  `src/shadow_identity_tests.rs`,
  `tests/shadow_identity_copies.rs`) are byte-identical in all four crates at `HEAD` (`cmp`),
  and at each crate's
  newest tag the four object ids agree (folder `45d35ffaa9`,
  module `53b4661436`,
  tests `193c901f42`,
  copies check `4e7570d6cd`;
  newest tags are `cargo-shadow` alpha.29,
  `mpm-shadow` alpha.32,
  `pnpm-shadow` alpha.4,
  `search-shadow` alpha.4).
  I read the cited troubleshooting record `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md`
  (sections on the hand-off and its cost) and the cited bounds record in `mpm-shadow`.

## Verdict

High: 0.
Medium: 3.
Low: 12.

No input I traced makes a normal user's `pnpm` command run a program other than the one the lookup chose,
or fail to end.
The new rules end the ring they were written for (I derived the count by hand against the ring test:
the script starts eight times and the ninth shadow stops).
The earlier read's four findings are all mended in this tag (section "The four findings of the alpha.3 read").
The Medium findings are a root-only owner-check gap in the new start-name folder,
a cap that is unmeasured for the
quantity it now counts and whose stop gives a legitimate nested chain no way forward,
and stop lines that name the wrong
tool for a marker written for another tool.

## Findings

### M1. The start-name folder is trusted without an owner check (Medium, reasoned from the code, not run)

Where:
`src/shadow_identity/start_name_directory.rs:411-433` (`usable_root`),
`:392-397`,
`:336-379`,
`:477-518`,
`:531-538`.

What the code says it does:
the TSDoc of `prepare_root` (`:381-386`) says a folder "that is not this account's own is
skipped rather than trusted",
the TSDoc of `usable_root` (`:399-405`) says the folder "is checked rather than trusted",
and the comment at `:429` says a folder another account may write in "is not this account's own".
What it does:
`usable_root` accepts any directory whose mode has no group or other bits (`:428`);
it never compares the
owner with the caller.
`MetadataExt` is imported and `uid()` is read once,
only to name the folder (`:364-365`).

State that follows,
for a caller whose permission checks are bypassed (root,
or `CAP_DAC_OVERRIDE`):

- The candidates are `$XDG_RUNTIME_DIR`,
  `$TMPDIR`,
  `$HOME/.cache`,
  then `/tmp` (`:351-361`).
  `create` is not recursive,
  so a missing `$HOME/.cache` falls through to `/tmp`.
- Another local account can pre-create `/tmp/monochromatic-shadow-start-names-0` with mode 0700 (the name carries only
  the uid,
  `:372`).
  Root accepts it,
  makes `start-<pid>-<n>` inside it (`:447-463`) and a link `pnpm` in that (`:167`),
  then executes the
  link (`src/shim.rs:388-391`).
  The other account owns the parent folder,
  so it can rename `start-<pid>-<n>` away and put its own folder and link in
  its place between `mkdir` and `exec`.
  That would run the other account's program as root where the person typed `pnpm`.
- The sweep has a second window of the same kind:
  `sweep_abandoned` checks `symlink_metadata(entry.path())` (`:493`)
  and later `clear_folder` calls `fs::read_dir(folder)` and `fs::remove_file(entry.path())` by path (`:532-534`).
  Swapping the checked folder for a link between the two lets root unlink the regular files of any folder the link
  names.
- For an ordinary account the same pre-created folder only turns the naming off (the account's `create` answers
  permission denied,
  `:455-460`,
  so `make` answers `None` and the start goes through the descriptor path).

Severity:
Medium.
It needs root (or the capability),
no usable runtime folder,
no `~/.cache`,
a second local account and a won race.
It would be High on a shared host where root runs `pnpm`.
No test and no sentence of the README covers it.
How a round shows it red:
a unit test that makes a 0700 folder owned by the test's own account and calls the check
with an expected owner that differs (the check takes no owner today,
so the test has to pass one in),
and expects `None`.
The remedy is a `uid()` comparison in `usable_root`,
and an `openat`-style removal in `clear_folder`.

### M2. The cap of eight now counts nesting depth, is measured for something else, and its stop offers a legitimate chain no way on (Medium, read)

Where:
`src/shadow_identity/arrival_marker.rs:119` (`MAX_ARRIVAL_HOPS`),
`:138`,
`:574-606` (`mark_start`),
`src/shadow_identity/arrival_stops.rs:262-304`,
`src/shim.rs:287-297`.

- Before this release the count restarted at one in every process the marker was not written for.
  Now `mark_start` reads the count "whoever it was written for" (`:599-603`) and a marker not meant for this process
  stops at the cap (`arrival_stops.rs:299`).
  The count is therefore the depth of nested shadow starts along the process tree,
  across all four tools,
  and the ninth
  nested start is refused.
- The figure 8 rests on one run:
  `search-shadow` 0.2.3-alpha.2 run as `egrep`,
  which made two starts
  (`arrival_marker.rs:91-113`,
  `:121-138`;
  the record is the section "The longest honest chain,
  two starts" in
  `package/mpm-shadow/cli/doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`).
  The record itself says "the four is the delegated pick,
  not a second measurement".
  That run measures a rename chain between two tools of one family.
  It does not measure how deep real `pnpm` scripts nest (`pnpm run` calling `pnpm run`,
  a `cargo` build script calling
  `pnpm`,
  and so on),
  which is what the count has measured since this release.
  The repository's rule is that a shipped limit cites a workload measurement or an owner decision beside the value;
  the cost is written down in a record marked unapproved ("what is open is the deep legit chain the count now bounds",
  `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md:351`,
  `:442-447`) and nowhere a person of this
  tool meets it:
  not the README,
  not the line.
- The record the comment cites does not exist in this crate:
  `package/pnpm-shadow/cli/doc/` holds two files,
  neither is it,
  and the comment's own "this package's `doc/`" (`arrival_marker.rs:109-111`) resolves to `pnpm-shadow`.
- What a legitimate chain meets:
  exit status 2 and one line (the `TooManyHopsThroughAnotherProcess` line when a
  program stands in between,
  as a script the real `pnpm` runs does;
  the `SameTool` or `TooManyHops` line when the
  marker is meant for the process) that ends with "Put the real `pnpm` before the shadows on PATH,
  or remove the
  program on PATH that leads back to a shadow."
  Neither remedy applies to a deep honest chain.
  The line does not say that a count rides in `MONOCHROMATIC_SHADOW_STARTED_BY`,
  does not give the count or the cap,
  and
  does not say that starting the inner call with that variable unset,
  or the real `pnpm` by its path,
  starts a fresh count.
  Unsetting the variable does work:
  `arrival_in_this_environment` answers `None` for an absent variable
  (`arrival_marker.rs:550`).

How a round shows it red:
a test that nests ordinary `pnpm run` calls to `MAX_ARRIVAL_HOPS + 1` and asserts that the
line names the variable and how to continue;
and a measured depth of real nestings (this repository's `mise` tasks and
`package.json` scripts are a ready workload) beside the figure.

### M3. The cap stops name `pnpm` as what the starter looked up, whatever the marker says (Medium, read)

Where:
`src/shadow_identity/arrival_stops.rs:334-345` and `:397-402`;
call sites `src/shim.rs:282`,
`:288-295`.

`arrival_line` is given the tool this shadow runs as (`SHADOWED_NAME`,
"pnpm"),
and uses it in "as the real `pnpm`"
and "for the real `pnpm`" and in the PATH list.
It never reads `arrival.tool`.
For the same-name stop that is right.
For the two stops this release leans on it is not:

- `TooManyHops` (marker meant for this process,
  another tool's name,
  count at the cap):
  the line says it was started
  "as the real `pnpm`",
  while the marker says the starter looked up another tool.
- `TooManyHopsThroughAnotherProcess` (new in this release):
  the line says "the marker written by <starter> (process N)
  for the real `pnpm`",
  while a marker written by `cargo-shadow` or `search-shadow` was written for `cargo` or `grep`.
  The list of programs is also only of `pnpm`,
  so for a ring through programs of another name (or through an in-between
  program that is not named `pnpm`) the line names files that are not the cause and never names the in-between program.

Nothing tests it:
the unit test of the new stop (`src/shadow_identity_tests.rs:773`) passes `"grep"` as both the
shadow's tool and the marker's tool,
and the end-to-end ring is `pnpm` in a script named `pnpm`.
How a round shows it red:
call `arrival_line("pnpm", &arrival_with_tool("cargo"), TooManyHopsThroughAnotherProcess)`
and assert the line does not say "for the real `pnpm`".

### L1. A control that holds with the behaviour removed: the PATH list in the wrapper test (Low, read)

`tests/never_start_another_shadow/the_arrival_stop_line.rs:158-161` asserts the line contains
`<link folder>/pnpm`.
The own-program sentence on the same line holds `<link folder>/pnpm-shadow`,
whose first bytes are that text,
so the assertion passes with `programs_on_path` removed.
The negative assertion at `:163-166` also passes then.
The list is held by the second end-to-end test (`:211-220`:
the `first` and `real` entries are not prefixes of anything
else on the line) and by the unit test `src/shadow_identity_tests.rs:1211`,
so nothing is unheld.
Red:
delete the `programs_on_path` call and run the first test alone;
it stays green.

### L2. Names and comments that claim more than the assertion (Low, read)

- `src/shadow_identity_tests.rs:735` is named "a count at its cap is read whoever the marker was written for".
  It asserts `chain_at_its_cap` on a bare `Arrival`,
  which has no notion of whom it was written for.
  With the "whoever" behaviour removed (`mark_start` back to the meant-only read,
  or `arrival_handed_on_at_its_cap`
  returning `None`) it stays green;
  the ring test (`the_arrival_marker.rs:440-500`) is what holds that.
- `src/shadow_identity_tests.rs:546` ends the no-folder test with `assert!(program.is_file())` under a comment that
  says "the checked file is what ran".
  `is_file` on a path the test made cannot fail.
- No test runs the built shadow's exec route against a compiled real program and reads the process name,
  so the claim
  of README lines 140-154 is held only by the unit test that calls `vet(...).command()` itself (`:447`).
  The ring and marker tests all use a shell script as the real `pnpm`,
  which keeps its path.
- No test covers the sweep bound (`ABANDONED_REMOVED_PER_START`) or the attempt bound (`START_FOLDER_ATTEMPTS`).

### L3. README "Cost" is older than the start-name folder (Low, read)

`README.md:329-344` is measured 2026-11-01,
before this release made `vet` build a folder and a link for each compiled
real program (`vetted_program.rs:222-225`) and run the sweep (`start_name_directory.rs:161`).
The only measurement of that cost is `package/search-shadow/cli/doc/start-names/start-cost-arms.txt`:
a copy of
`/usr/bin/true` named `rg`,
twenty starts per arm,
five rounds,
no run-to-run control,
"inside the noise";
none of it
is `pnpm`,
and the sweep with a backlog is not measured.
The sweep reads a directory until it has removed four folders,
so with `n` young leftovers it stats up to `n` entries
per start;
a `pnpm -r exec` over a large workspace leaves one folder per start (the exec route never returns) and
scans a growing list.
The comment at `start_name_directory.rs:94-95` says the cost of the sweep "is bounded and measured (see `README.md`)";
this crate's README has no such measurement.
Red:
a measurement of 500 consecutive exec starts against a real compiled `pnpm` copy,
with a same-binary control arm.

### L4. README says every start goes through the link; the code does it for one kind of program (Low, read)

`README.md:140-164` says the program is started "the way every shadow of this family starts one:
through a symbolic
link ... pointing at the open descriptor".
The code does that only when `through_descriptor` holds:
a readable ELF file,
no launcher record beside it,
and a `/proc/self/fd` folder (`vetted_program.rs:215-225`),
and a folder was made.
A script,
an execute-only program and a launcher keep their path (`vetted_program.rs:333-335`),
and many `pnpm`
installs are scripts.
`argv[0]` is also not "the name the caller used" (README line 153):
it is the constant `pnpm` (`shim.rs:186`,
`:379`),
so a caller that typed `./node_modules/.bin/pnpm` gives the real program `pnpm`.
It is a change for every start,
scripts included (`vetted_program.rs:333-335`:
`arg0` is set on the
non-descriptor start too).
I read `mpm-shadow`'s launcher entry (`src/main.rs:74-76`) and it finds its record through `current_exe`,
so a launcher is not broken by it;
I did not read what other real `pnpm` wrappers do with `argv[0]`.

### L5. README does not say each exec leaves a folder (Low, read)

The exec route never returns,
so every `pnpm` command that reaches a compiled real program leaves
`start-<pid>-<n>` and its link in the first usable of `$XDG_RUNTIME_DIR`,
`$TMPDIR`,
`$HOME/.cache`,
`/tmp` (`start_name_directory.rs:98-107`,
`:351-361`) until a later compiled start sweeps it,
at least a minute later.
`README.md:156-164` says only that a machine with no usable folder falls back.
In `$HOME/.cache` or a disk-backed `/tmp` an idle machine keeps the last leftovers for good.

### L6. Exit-code list and some words do not match the code (Low, read)

- `README.md:188-193` lists exit 2 for three reasons.
  There are four;
  the fourth (a marker handed on through a program in between,
  at the cap) is only in the "Never
  starts a shadow" prose (`:235-240`).
- `arrival_stops.rs:358-360` says the chain "has changed names as many times as one chain of starts may".
  The count is of shadow starts;
  since this release it also counts starts that changed no name.
- `arrival_stops.rs:364-366` and `:380` call the starter "an older release" for every `NoToolName` stop,
  and
  `arrival_marker.rs:409-440` returns "no tool name" also for a marker with a duplicated or non-numeric `hop` or `tool`
  field,
  which a newer release could write.
  Updating that shadow,
  which the line advises,
  would not help then.
- The text quoted at `README.md:247-253` is the pre-change line (version alpha.3,
  without the two PATH sentences) and is
  read as the whole line unless the reader gets to `:262-263`.

### L7. Notes in the shared module are stale at this tag (Low, read)

- `arrival_marker.rs:31-51` says the by-name reader is "this release (`cargo-shadow` `0.1.5-alpha.28`) and
  `mpm-shadow` `0.2.7-alpha.31`",
  names `pnpm-shadow` 0.1.3-alpha.3 and `search-shadow` 0.2.3-alpha.3 as tail-cutting
  readers,
  and promises "when `pnpm-shadow` and `search-shadow` release a by-name reader,
  this passage names their first
  such release too".
  This tag is `pnpm-shadow`'s first by-name release and `search-shadow` alpha.4 is its;
  the passage names neither.
- `doc/the-arrival-stop-line-names-the-program-and-the-programs-on-path.md:92` says `path_text` is in
  `src/shadow_identity/arrival_marker.rs`;
  commit `8b55d6861c` moved it to `arrival_stops.rs`.
  The alpha.3 read (`doc/second-pass-read-of-0.1.3-alpha.3-of-2026-11-30.md`,
  around lines 946-1000) names
  `arrival_marker.rs` for `arrival_line` without an in-place note of the move.
- `start_name_directory.rs:77-78`,
  `:82`,
  `:202`,
  `:213` carry a literal `///` inside a doc sentence.
  The doc at `arrival_stops.rs:62-69` lists "the question of who a marker was written for" among the imports;
  that function (`is_meant_for`) is defined in the same file (`:165-175`).

### L8. `include_str!` of a sibling crate's record breaks `cargo test` of the published crate (Low, read)

`src/shadow_identity_tests.rs:935-938` reads `../../../mpm-shadow/cli/doc/the-bounds-...md`.
`Cargo.toml:8-14` includes `src/**/*.rs`,
so the file ships and a `cargo test` of the unpacked crate has no such path.
It also means an edit to the `mpm-shadow` record fails the unit tests of all four crates.
The alpha.3 tag has no `include_str!` in that file (I did not run it;
I read the diff).

### L9. The path in the stop line (Low, read; the escaping question asked for in item 1)

What the code does at this tag:
`path_text` is `format!("{path:?}")` (`arrival_stops.rs:426-428`),
used for the own
program and for every `PATH` entry.
For a `Path` that is the standard library's `OsStr` debug text.
I read the current library source (`library/core/src/str/lossy.rs`,
`library/core/src/char/methods.rs:479-503`,
fetched
with `gh api`):
it escapes `"`,
`\`,
newline,
tab,
carriage return and NUL;
escapes every other control character,
private-use,
whitespace other than the ASCII space,
grapheme extender,
`Default_Ignorable_Code_Point`,
format control and unassigned character as `\u{...}`;
and writes each byte that is no text as `\xNN`.
So a newline,
an escape sequence,
a bidirectional override or isolate,
a zero-width character,
a combining mark or a
Hangul filler cannot hide,
reorder or end the line,
in a build with that library.
What can still differ between the line and the disk,
or between two builds:

- The escape set is the compiler's.
  The release workflow installs the floating `nightly` (`.github/workflows/crate-release.yml:105-108`);
  the library's
  Default_Ignorable change landed 2026-06-09 and the grapheme-extender change 2026-08-18 (commit dates from `gh api` on
  `library/core/src/char/methods.rs`).
  A person building from the crates.io source on an older compiler gets the older table,
  in which U+3164 and its kin
  (category Lo) come out raw.
  The tests (`src/shadow_identity_tests.rs:1161-1182`,
  `the_arrival_stop_line.rs:268-303`) pin only ASCII controls,
  the quote,
  the escape character and the byte 0xFF,
  so a compiler that changed the set would not fail them.
- Printable look-alikes pass by design (a Cyrillic letter for a Latin one,
  U+2800 BRAILLE PATTERN BLANK).
  The line carries the real characters,
  so it is not a different path,
  but it can read as one.
- The own path is `current_exe()`,
  the link `/proc/self/exe` names.
  For a file replaced or deleted while the shadow runs the kernel appends " (deleted)",
  and the line then shows a path
  that is not on disk.
  It is also after every link,
  while the list shows `PATH` entries unresolved,
  so the two do not match by eye
  (documented in the README and in the record).
- The starter's text is printed raw (`arrival_stops.rs:336-343`:
  `starter = arrival.starter`,
  from the environment
  variable).
  Anything that can set the variable for a process it names can put a control sequence in it.
  Every other line of this crate that names a path (`refused_start.rs:44-47`,
  `shim.rs:258-264`,
  `vetted_program.rs:208-211`) uses `display()` and is unescaped;
  none of those is new in this release.

### L10. The stop prints with `eprintln!` and a broken pipe ends the stop differently (Low, reasoned)

`src/shim.rs:282`,
`:288-295`.
`eprintln!` panics when the write fails with anything but a bad descriptor,
and `Cargo.toml:71-76` sets
`panic = "abort"`.
With standard error a closed pipe the stop ends by abort (status 134 under a shell) instead of status 2,
though it still
ends.
The manifest warning avoids the same fault (`shim.rs:251-252`).
This tag's README says "Exit status 2 means this stop".

### L11. Stop-path `stat` calls have no bound (Low, reasoned)

`programs_on_path` calls `fs::metadata` on every `PATH` entry (`arrival_stops.rs:440-451`,
`:480-495`).
The ordinary lookup stops at the first real `pnpm`;
the stop path touches the entries after it as well,
so a hung mount
late in `PATH` can hold a stop that the lookup never reached.
Nothing else this release adds waits without end (`Command::status` waiting for pnpm is the tool's job).

### L12. `START_FOLDER_ATTEMPTS` cites a rule, not a figure (Low, read)

`start_name_directory.rs:75-80` says "a hundred tries is far more than the collision needs and still ends (owner rule:
nothing waits without end)".
The rule justifies having a bound,
not the value;
no measurement is beside it.
`ABANDONED_AFTER` (`:89`,
a minute) cites a single 24 microsecond measurement and is the best-cited limit of the file.
`ABANDONED_REMOVED_PER_START` (`:96`) cites a README that holds nothing on it (L3).

## The four findings of the alpha.3 read

All four were Low;
this tag mends each.

- Finding 1,
  the README said the stop was unconditional:
  mended by `7fa7b71d79` ("the README says which arrival markers
  stop this shadow") and later README commits (`c18c0793f0`,
  `e72fbdc641`).
  The README at this tag states the same-name,
  cap,
  older-release and handed-on stops,
  and I checked each sentence
  against `arrival_stops.rs` and `shim.rs`;
  the leftovers are L6.
- Finding 2,
  a field appended after `tool=` made a newer marker fail open:
  mended by `31457ce0ef` (by-name reader,
  `arrival_marker.rs:317-451`),
  with the control committed red first in `f9475228d9` and one more field case in
  `2cdb04a5d0`.
  End to end:
  `tests/never_start_another_shadow.rs:306-358` (a `tool=pnpm epoch=2` marker stops,
  a `tool=mpm epoch=2`
  marker runs and writes `hop=2`).
  That control can fail:
  with the old tail-cutting reader the same-name arm would not fire and the shadow would run.
- Finding 3,
  the tests did not reach the call sites:
  mended by `5f692b3f3c` (`the_arrival_marker.rs`,
  written with
  four planted mutations recorded in the alpha.3 read's section for finding 3) and extended by `be76d85275` with the
  ring (`the_arrival_marker.rs:440-500`).
  I checked each end-to-end test's assertion against the behaviour it names;
  the ring test fails without the count
  (the fixture's own bound of twelve starts trips,
  and `starts == MAX_ARRIVAL_HOPS` fails).
  The ring test was committed together with its fix (`be76d85275`),
  not red first;
  its red is the measurement of 62 starts
  in the troubleshooting record (`:358-376`).
- Finding 4,
  the older-release line's advice fitted only part of its cases:
  mended by `629b665a30` (the sentence is
  added for `NoToolName` only,
  `arrival_stops.rs:379-384`),
  with the unit test
  `the_older_release_reason_adds_the_repair...` (`src/shadow_identity_tests.rs`) and the end-to-end one
  (`the_arrival_marker.rs:387-409`).

## The six things asked for

### 1. The rule against a shadow starting a shadow

The reads are `src/shim.rs:279-284` (the marker meant for this process,
decided by `arrival_stop`) and `:287-297` (a marker
not meant for it,
decided by the count alone).
Both stop before the guard,
the warning scan and the lookup,
print one line to standard error through `eprintln!`,
and return status 2 (`ARRIVAL_EXIT_CODE`,
`arrival_marker.rs:80`).
The line is built in `arrival_stops.rs:318-403`:
own identity,
"stopped at once,
before doing anything",
the opening,
"a
shadow never starts a shadow",
the reason,
the sentence naming the own program file,
the sentence listing the programs
of the tool's name on the `PATH` it was given,
"Put the real `pnpm` before the shadows on PATH,
or remove the program
on PATH that leads back to a shadow.",
the older-release sentence for one state only,
and "Exit status 2 means this stop."

- No marker,
  or one that does not parse (absent variable,
  a value that is not UTF-8,
  a mode word other than `exec` or
  `spawn`,
  a non-numeric process number,
  fewer than four space-separated pieces:
  `arrival_marker.rs:499-528`,
  `:539-560`).
  No stop.
  The run goes on,
  and the start writes `hop=1 tool=pnpm` (`:587-605`):
  a marker that cannot be read restarts the count.
- A marker for this tool,
  meant for this process (exec:
  this process's number and birth;
  spawn:
  its parent's;
  `arrival_stops.rs:165-175`,
  `:221-250`).
  `SameTool` (`:198-200`).
  Status 2.
  Line:
  "... because it was started by <starter> (process N) as the real `pnpm`;
  ... the program on PATH that runs it leads
  back to this shadow under the same name."
  It wins over the cap and over everything but `NoToolName`.
  Names the own file and lists every `pnpm` on the `PATH` it was given;
  it does not say which entry leads back,
  so the person compares the own path (links resolved) with entries (links not resolved).
- A marker for another tool,
  meant for this process,
  count under eight.
  No stop;
  the real `pnpm` runs and the next marker is `hop=<n+1> tool=pnpm`.
- The same,
  count eight or more:
  `TooManyHops` (`:209-211`).
  Status 2.
  Opening as for the same name (see M3),
  reason "changed names as many times as one chain of starts may".
- A marker that names no tool,
  meant for this process:
  `NoToolName` (`:194-196`),
  checked first.
  Status 2.
  Reason "older release",
  plus the sentence at `:379-380`.
  This is also what a marker with a duplicated or non-numeric `hop` or `tool` gives (L6).
  Not meant for this process:
  no stop,
  and the count restarts at one.
- A marker a newer release wrote with one more field:
  read by name (`:317-451`);
  the unknown field is ignored and the
  plain words after a keyed field continue that field;
  the tool and the count are read wherever they sit,
  so the state is
  one of the above by its tool and count.
- A count at its cap and the marker meant for this process:
  as above (same name,
  other name,
  or no name).
  Not meant:
  `arrival_handed_on_at_its_cap` (`:262-304`),
  `TooManyHopsThroughAnotherProcess`.
  Status 2.
  Line:
  "... because a program in between handed it the marker written by <starter> (process N) for the real `pnpm`;
  ...
  this chain of starts has made as many shadow starts as one chain of starts may,
  and a program between its shadows
  handed the marker on."
  This is the stop this release adds.
  It gives the own file and the `pnpm` list;
  it does not name the in-between program (M3).
- Not meant,
  count under eight (any tool name,
  `pnpm` included):
  no stop,
  the count continues.
  That is what lets `pnpm run` scripts call `pnpm`.

What a legitimate chain meets at the cap:
it is the ninth nested shadow start along the process tree;
see M2.

Whether the line names which file on `PATH` to act on:
it names the stopped program's own file and every program of the
tool's name on the shadow's `PATH`,
which is what the issue asked.
It does not pick the entry (the remedy text says "the program on PATH that leads back to a shadow").
For the ring through an in-between program of another name it names none of the cause.
For a stop the shadow prints with an empty `PATH` or one with no `pnpm`,
it says "No program called `pnpm` is on the PATH
it was given."
(`:534`).

What a path with hidden or reordering characters does:
L9.

### 2. Wrong verdicts of the tool's own policy

No `pnpm` call a person needs is refused in a case I traced,
other than the deep honest chain of M2.
Nothing the rule exists to stop is let through that was stopped before:
every stop of alpha.3 is a stop here,
and the
handed-on ring that ran without end now ends at the ninth shadow start (derived by hand from `mark_start` and the ring
test;
the doc records 62 starts before and 8 after).
The tool's manifest-warning policy (`verb.rs`,
`scan.rs`) is untouched by this release.
Gaps that remain by design and are said in the README or the record:
a program in the ring that clears or mangles
`MONOCHROMATIC_SHADOW_STARTED_BY` ends no count (an unreadable marker restarts it at one,
`arrival_marker.rs:587-605`),
and a ring through an older shadow ends at that shadow.
No overflow:
`hops_in + 1` (`:605`) cannot see a count of eight or more,
because both reads stop first.

### 3. Words against code

The README sentences of this release were each checked against the code at the tag.
Matching:
the four reasons and their counts (`:222-240` against `arrival_stops.rs`),
"eighth start" and "no ninth
shadow" (the ninth shadow stops),
the two sentences of the line,
the older-release sentence and its place,
the loop-guard passage,
"nine files" (module plus eight parts),
the cross references (all resolve).
Not matching:
L4,
L5,
L6,
L3 and M3;
and the module-level doc passages of L7.

### 4. Controls that cannot fail

In this release's tests:
L1 (the wrapper test's list assertion) and the two items of L2 (`is_file`,
the "whoever" name).
The rest can fail,
by my reading:
the stop-line tests (the own path,
the escaping,
the one-line assertions),
the marker
tests (each asserts the written marker's count and tool,
or the status and a reason's own words),
the ring test,
the start-name tests (the process name,
`argv[0]`,
the folder left or removed,
the sweep leaving a young folder),
the by-name control,
and the compile-time assertion that the cap stays at least four times the measured chain
(`src/shadow_identity_tests.rs:832-835`;
it ties two constants typed by the same author,
so it holds the relation and
not the figure).
`the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed`
(`src/shadow_identity_tests.rs:923`) is a text scan of two files and can fail,
but it is a test of a comment (and L8).

### 5. Limits and waits

- No unbounded wait is added.
  `START_FOLDER_ATTEMPTS` (100) bounds the folder search,
  the sweep removes at most four per start,
  `MAX_ARRIVAL_HOPS` bounds the chain,
  `MAX_LAUNCHER_HOPS` (8,
  unchanged) bounds the record follow,
  the test harness bounds a run at five seconds (`bounded_run.rs:38`) and kills only the direct child.
  L11 is the one stat with no bound.
- `MAX_ARRIVAL_HOPS`:
  M2.
- `THE_LONGEST_HONEST_CHAIN_MEASURED` (2):
  one run of another tool.
- `START_FOLDER_ATTEMPTS`,
  `ABANDONED_AFTER`,
  `ABANDONED_REMOVED_PER_START`:
  L12 and L3.
- Limits someone else owns typed as a number:
  none new.
  (`OPEN_BY_PATH_ONLY`,
  `vetted_program.rs:60`,
  is an architecture-dependent kernel constant typed as a number;
  not new in this release,
  and its comment says it is the same on every architecture built.)

### 6. What a kill leaves

The release writes no file besides the start-name folders.
The marker lives in the environment of the child only.

- The root folder `monochromatic-shadow-start-names-<uid>` (0700) is created once and never removed.
  A kill after `mkdir` leaves it;
  the next start takes the already-exists branch (`:413-415`) and checks its mode.
- `start-<pid>-<n>`:
  a kill between its `mkdir` (`:451`) and the link (`:167`) leaves an empty folder;
  a kill between
  the link and the exec leaves a folder holding a link to an `fd` that is gone.
  The next compiled start sweeps any folder older than a minute:
  unlink each entry,
  then `rmdir` (`:477-518`,
  `:531-538`),
  with errors ignored.
  A kill during the sweep leaves a folder with fewer entries,
  finished by the next sweep;
  two sweeps at once race
  harmlessly.
- The exec route leaves its folder every time (L5).
  The spawn route's `Drop` (`:208-224`) is skipped on a kill and on a panic (`panic = "abort"`);
  the child is not
  affected because the link is read only at `exec`.
- A leftover `start-<pid>-0` younger than a minute makes a start with a reused process number use `-1`,
  up to a hundred,
  then go unnamed through the descriptor path (older behaviour).
- A script `pnpm` never makes or sweeps a folder,
  so the leftovers of an earlier compiled one stay.
- Tests:
  the ring fixture writes `starts.txt` and `starts.number` in a `scratch()` folder under the build output;
  a
  kill leaves that folder,
  and the harness kills only the direct child at its bound,
  so grandchildren of a ring that did not
  end live until the fixture's own bound (twelve starts) stops them.

## What I did not verify

- I ran nothing:
  no build,
  no test,
  no built shadow,
  so every behaviour above is from reading.
  In particular the ring count,
  the exec through the link and its process name,
  and the red of each control.
- M1 is reasoned:
  I did not try the race,
  did not check which `XDG_RUNTIME_DIR` and `HOME` a root shell has on a
  host,
  and did not read how `sudo` rewrites them.
- I did not check what version of the nightly library built the release binary,
  so L9's statement that bidi and
  zero-width characters are escaped is for the library I fetched,
  not proven for the shipped binary.
- I did not read `guard.rs`,
  `scan.rs`,
  `verb.rs`,
  `shadow_notice.rs`,
  `notice_marker.rs`,
  `report.rs`,
  `cli.rs`,
  the crate's other unit tests,
  `tests/shim*`,
  or the rest of `tests/shadow_identity_copies.rs` (unchanged in this
  release,
  and identical in all four crates).
- I did not read the other three crates' shims beyond confirming each calls `arrival_handed_on_at_its_cap`.
- I did not verify the measurements the docs quote (`wc --bytes` lengths,
  the 62 and the 8 starts,
  the 24 microseconds),
  or the claim of each commit message that its test was red first,
  except where the commit order shows it
  (`1f85b7c481` before `629b665a30`).
- I did not run a `PATH` with a non-text entry,
  an NFS entry or a deleted executable.
- I did not look for what real `pnpm` installs do with `argv[0]` beyond the launcher's `current_exe` use.
- I did not check that the crates.io package equals the tag,
  that the release workflow ran as its commit says,
  or any platform other than Linux.
