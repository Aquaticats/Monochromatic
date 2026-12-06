# The second-pass read of `cargo-shadow` `0.1.5-alpha.30`

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

## Second-pass release read of `monochromatic-cargo-shadow` 0.1.5-alpha.30, against 0.1.5-alpha.29

Unapproved and non-final.
Only the owner declares completion.

This is a second pass by a Claude model reading work other models wrote.
It is not an independent review.

Finished at 2026-12-01T12:14:57-05:00 (`date --iso-8601=seconds`).

This read changed no file of the repository and ran nothing:
no build,
no test,
no `cargo`,
no `cargo-shadow`,
no `systemctl`,
no `systemd-run`,
no `mise` task,
no unit,
no guest,
no post to GitHub.
Every statement below about what code does is a reading of the source,
read,
not run.
Its only writes are under the scratch folder
`~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.30-2026-12-01/`.
The side effects of the read are the last section.

Tags read:
`monochromatic-cargo-shadow-v0.1.5-alpha.29` (`78b6b70f47`) and `monochromatic-cargo-shadow-v0.1.5-alpha.30` (`2fd6822187`).
Every line number below is a line of the `new/` tree (the alpha.30 export of `package/cargo-shadow/cli`),
never a line of a diff.
The crate compiles from its own folder only:
`Cargo.toml` has one path dependency outside it (`package/dependency-catalog/core-native`),
whose folder has no change between the two tags (an empty `git diff --stat`),
and no `#[path]` or `include_str!` in shipped code leaves the crate (the `include_str!` of `src/shadow_identity_tests.rs:1314` is a test).

## What was read

Read whole:

- `AGENTS.md` at the repository root.
  It is `CLAUDE.md` with its first 120 lines removed (`diff` shows one hunk,
  `0a1,120`),
  so the rules delivered with this session are its whole text.
- The README diff between the tags (546 lines).
- `doc/second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md` (889 lines).
- `doc/how-an-unreadable-clock-record-tells-a-person-what-to-do-2026-12-01.md`,
  `doc/how-a-pass-tells-its-own-clock.md`,
  `doc/every-age-the-lean-pass-weighs-survives-a-stepped-clock-2026-12-01.md`,
  `doc/the-two-steps-that-decide-one-absence-and-the-switch-between-them.md`.
- The merge messages of all 22 commits listed by `git log --first-parent` for the range (treated as claims to check).
- In the decision record:
  the sections "The cleanup timer's bar",
  "One answer of 2026-12-01T09:11:48-05:00",
  "The mount record's seven-day drop in `cargo-shadow`",
  and the two answers of "Four answers of the morning of 2026-12-01" that bear on this crate.
- Source files,
  code lines whole (the plain `//` comments inside function bodies were filtered out in most reads,
  and the doc comments were read where a claim was checked;
  `tree_qualification.rs` and `bound_and_error.rs` were read through to their last line):
  `src/lean_clock.rs`,
  `src/lean_progress.rs`,
  `src/lean_mounts.rs`,
  `src/lean_mounts/remembered_mount_points.rs`,
  `absence.rs`,
  `a_reading_prepared_for_the_match.rs`,
  `one_folder_in_two_spellings.rs`,
  `declared_and_mounted.rs`,
  `the_nearest_entry_that_is_there.rs`,
  `the_walk_over_the_folders_above_a_path.rs`,
  `src/lean_run.rs`,
  `src/lean_run/mechanism_dispatch.rs`,
  `mechanisms_and_options.rs`,
  `src/lean_age_record.rs`,
  `src/lean_text.rs` (the small-text reader),
  `src/control_group_retire.rs`,
  `src/scope_start_mark.rs`,
  `src/bounded_run_fallback.rs`,
  `src/bounded_run_deadline_refusal.rs`,
  `src/lean_idle_trees/tree_qualification.rs`,
  `src/bounded_run/bound_and_error.rs`.
  The old (alpha.29) `remembered_mount_points.rs` and the withdrawn-shape one (`git show 2aa4235aff:...`).

Read in part:

- The non-test source diff (7,474 lines):
  read for its code lines (added comment lines of the mechanical changes were skimmed,
  not all opened) for `lean_clock`,
  `lean_progress`,
  `lean_mounts*`,
  `lean_run/*`,
  `control_group*`,
  `journal_abandoned_scope`,
  `bounded_run*`,
  `scope_start_mark`,
  `real_binary`,
  `failpoints*`,
  `shim`,
  `update`,
  `install`,
  `git_base*`,
  `commands`,
  `constants`,
  `lib`,
  `shadow_step`,
  `shadow_update/run`;
  `src/git_system_config_lookup.rs` read to its line 170 of 341 and its diff;
  `src/shadow_identity/arrival_stops.rs` and `start_name_directory.rs` only at the lines named (the stop line at `arrival_stops.rs:428`,
  the owner checks at `start_name_directory.rs:469` and `:617`);
  `arrival.rs` and `arrival_marker.rs` by diff only.
- The README outside its diff:
  2410 to 2481,
  3015 to 3040,
  and single lines (765,
  2252,
  3497).
  Not the whole README (3,972 lines).
- `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` (4,013 lines):
  its diff for the two tags (191 added lines) only,
  not the page.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`:
  its diff only.
  `doc/the-round-that-measured-the-mount-match-and-bounded-the-record-2026-12-01.md`:
  lines 1 to 60 and a search for stale statements.
  `doc/the-capture-that-names-the-run-beside-the-one-that-failed-2026-12-01.md`:
  lines 1 to 140 of 407.
  The diffs of `doc/second-pass-read-of-0.1.5-alpha.28-of-2026-11-30.md` (one dated note) and `doc/the-manager-version-question-measured-2026-11-30.md` (a correction and a "what it measured is gone" note).
- Test files:
  names,
  a few bodies (`lean_no_recursion_tests.rs:300-420`,
  `lean_age_pass_tests.rs:30-80` and its `install` calls),
  and a search for the controls the README and pages cite.
  The 6,235-line test diff was not read.

Not read:
`doc/the-path-list-read-as-operating-system-text.md`,
the rest of `doc/the-capture-that-names-the-run-beside-the-one-that-failed-2026-12-01.md`,
`doc/the-words-a-refused-scope-deadline-is-answered-with-2026-12-01.md`,
`doc/the-cost-of-the-mark-a-scope-start-writes-measured-2026-12-01.md`,
`doc/the-discovery-of-a-route-timed-2026-12-01.md`,
`doc/the-cost-of-the-mount-match-measured-2026-12-01.md`,
and the `.tsv` tables.
The deleted `control_group_route_manager_version.rs` and its tests were not read (they are gone from `new/`).

## The answer to the bar's question

The bar:
a read that "names no wrong removal in any state,
fault states included".

No.
But nothing the alpha.30 diff added is among the reasons.
From the source I can construct states in which this release removes,
or leaves unprotected,
what a person would keep,
and each of them is already in alpha.29:
the `TABLE: OnceLock` is at `old/.../lean_mounts.rs:393` and the mounted arm that answers `Gone` is at `old/.../absence.rs:361-363`;
the bind-mount sentence is in the alpha.29 read (its "The bar's last clause");
the clock parser and the access-record parser are unchanged by this diff.
I found no wrong removal that this diff adds;
what the diff changed in removal logic only keeps more
(the unreadable-record withhold,
the clock fixes,
the link walk,
the stamp of zero,
`Drain`).
I give the states with their inputs in the findings.
The two I rate High are not covered by either owner answer (the mount-point state of 2026-12-01T06:15:07-05:00,
the three clock states of 2026-12-01T09:11:48-05:00):

- H-1,
  a file system unmounted during a pass is read as mounted for the rest of the pass,
  so a workspace on it reads as `Gone`,
  and the idle tree is removed at its seven days.
  Present in alpha.29;
  I found no mention of it in the pages I searched (a keyword search,
  not a read of them).
- H-2,
  a path reached through a bind mount spelled another way,
  which the README names itself (README 2423 to 2425) and which this release does not change.
  The README says every other wrong removal still counts,
  so the README itself counts it.

One more state is conditional and I rate it Medium:
M-1,
a record of an older release that a power loss left cut inside its last number reads as a whole record with a smaller step
(or an earlier access moment),
and the sentences that say "no later pass reads a record cut short" are false for it.

What this release did close,
read in the source,
and what I looked at to find nothing more:

- The four High findings of the alpha.29 read (the nightlies' grace,
  the link below a mount point,
  the partial put-back,
  the unreadable clock record) are mended in code (table below).
- The mount record keeps every line again in the shape alpha.29 reads (section (a)).
- No path I read lets the control-group step report a scope empty or stopped while a member is alive,
  beyond the kernel assumption the crate already made (section (b)).
- No path of the two records the pass writes first (mount record,
  clock record) can leave a cut-short file at the record's name from a kill or from a failed write (section (c)).
- I traced every call of an age-weighing mechanism (`sweep_and_cap`,
  `run_records`,
  `run_podman`,
  `run_toolchains`,
  `collect_idle_trees`) to the two gates (`lean_run/mechanism_dispatch.rs:106`,
  `lean_command.rs:257`);
  none is called from production code outside them (`tree_report` is called by tests only).
- `rg` for `SystemTime`,
  `UNIX_EPOCH`,
  `now_seconds` and `clock_gettime` in `src/lean_*` outside tests (uncapped;
  a first run of mine was capped by `head` and I redid it):
  only `lean_identity.rs:127`,
  `lean_clock.rs:573` and `lean_removal/claim_into_trash.rs:78` (a name stamp) read the wall clock.

The three clock states of the owner's answer are not counted against the bar in anything above.
Does the README state them as the answer requires?
Mostly.
README 3013 to 3030 names the three states (a first pass,
the first pass after a reboot,
a machine with no state directory),
says the owner accepted them on 2026-12-01 as it did the mount-point state,
cites the section "One answer of 2026-12-01T09:11:48-05:00" and the time it was recorded,
says an unreadable record is not among them,
and says nothing about the rule changes.
`doc/how-a-pass-tells-its-own-clock.md` (the paragraph beginning "Three of the states above") adds the cost sentence the owner's text lists
("a clock set forward by days ... can make a pass delete what only the step made old,
and no line says so").
Two gaps against the owner's own text:
the owner's first state reads "the first pass on an account,
or after the file `lean-clock` was removed by hand",
and neither the README nor the clock page says "removed by hand" where it names the state
(the page says the pass after the remedy "finds no record,
which is the first-pass state",
and the printed line says a step the file held "is not recovered"),
and the README gives no cost sentence for the three clock states of its own (README 3030 points to the clock page for "what each of those costs";
for the mount-point state the README says it itself,
"a build tree a build makes again").
The state a person is led into by the printed remedy is the one the README does not label.

## (a) The record of mount points

What the old (alpha.29) tree does:
`record_text` writes the header line and one `mount <path>` line per point in sorted order
(`old/.../remembered_mount_points.rs`,
the same text as `new/.../remembered_mount_points.rs:449-464`,
byte for byte in behaviour,
and the header string is the same text),
`mount_points_named` takes every line that starts with `mount ` and is not empty,
`remember` writes only when a pass added a point.

What the new tree does:

- Writer:
  `record_text` (`new/.../remembered_mount_points.rs:449-464`) is the alpha.29 writer.
  A record this release writes is read by alpha.29's reader.
  A line a withdrawn build wrote (`mount <ten digits> <path>`) is read by alpha.29 as the relative name `<ten digits> <path>`,
  which names no folder.
- Reader,
  a record written by alpha.29 (`mount <path>`):
  `mount_points_named` (`:140-207`) takes `rest` after `mount `,
  `folder_after_a_second` (`:223-259`) answers `None` for it
  (an absolute path never opens with ten digits and a space),
  so `named = rest`,
  `stamped` stays false.
  Every line is kept.
  A pass that saw nothing new writes nothing (`:372`,
  `:407-410`).
- Reader,
  the withdrawn shape (`mount 1796083200 /data/w`):
  `folder_after_a_second` answers `Some("/data/w")`,
  `stamped = true`,
  the folder is kept,
  and `remember` writes the whole file again in the plain shape in that pass (`:372`,
  then `save_staged` at `:411`).
  A copy of alpha.29 on the same state directory then names every point.
  The header line of the withdrawn shape differs and is never checked,
  so it is read the same way.
  A stamped line whose folder is empty (`mount 1796083200 `) is read as the relative name `1796083200 ` and names nothing (`:223-259` returns `None` for an empty folder).
- A record it cannot parse:
  the parser has no "cannot parse" for the mount record.
  A line without the prefix (comment,
  blank,
  `mounts <path>`,
  `mount` alone,
  `mount ` alone) is skipped (`:165-170`).
  The header is not required.
  A file that is not valid UTF-8,
  a directory,
  a permission refusal or any other error from `read_to_string` is `Record.unread`
  (`:312-316`),
  and the pass keeps every absence (`absence.rs:411-416`) and does not rewrite the file (`:359-363`).
  A file that is not there is no record (`:307-311`).
  So an unreadable record is kept as it was,
  and an unrecognised line is skipped without a word.
- Does any path through the new tree drop a line?
  Yes,
  six,
  none of them the withdrawn drop.
  (1) A line of a shape the reader does not know is not carried into the file the pass writes again (`:165-170` then `:449-464`),
  with no line said;
  only a pass that has something to write does this (`:407`).
  (2) A point whose path holds a line feed:
  `mountinfo` writes it `\012`,
  `unescaped` (`declared_and_mounted.rs:130-156`) makes it a line feed,
  `record_text` writes it as two lines (`:458-462`),
  the reader keeps the first part as another folder and skips the second (finding L-2).
  (3) A record cut at a line boundary or inside a path parses as a shorter or different record (finding M-1).
  (4) Two passes that add different points,
  one after the other's read,
  leave the later writer's file (`:358-436`,
  no lock;
  alpha.29 L-11,
  left).
  (5) A dangling link at the record's name reads as "no record" and the rename replaces the link (finding L-2).
  (6) `point.to_str()` drops a non-UTF-8 point (`:459`),
  but the mount table read fails whole on such a name (`lean_mounts.rs:402-406`),
  so that pass keeps everything and writes nothing.
- What a dropped or unread line does to a path below a mount point that is not mounted:
  `named_point` finds no line (`one_folder_in_two_spellings.rs:416-453`),
  so the arms before it do not fire,
  and the path falls to the empty-folder check (`absence.rs:482`):
  `holds_nothing(folder)` keeps it as `TheFolderHoldsNothing` if the nearest existing folder is empty,
  and `Absence::Gone` (`absence.rs:488`) if it holds an entry.
  Then the tree whose ledger names that workspace goes at its seven idle days (`tree_qualification.rs:206-221`,
  `lean_policy.rs:80`).
  A line that is read and names the point keeps it (`absence.rs:434-440`).
- Dry runs write the record too (`lean_run.rs:255` runs for any `lean run`),
  as README 2411 says.
- Whether the merge's statement holds,
  "every file that answers a question is byte-identical to main":
  I could not compare against the withdrawn branch's `main`;
  I read the files as they are and found the lookups consistent with the old scan
  (a hash on the bytes first,
  then the resolved spelling,
  `one_folder_in_two_spellings.rs:416-453`).

## (b) The read of a control group while the manager takes it apart

Shipped (non-test) lines that changed how a missing or vanishing control-group file is read,
all in `src/control_group_retire.rs`:

- `:162-172` a new answer `Emptiness::Drain` ("the kernel has taken the group's own files away").
- `:559-574` `collected_or_unproven` returns `Drain` first when the error is `ENODEV`,
  before the check of this process's cgroup view.
  Before,
  `ENODEV` went to `absence_is_verified()`:
  `Collected` if the view matched,
  `Unproven` (a warning "may be left loaded") if not.
- `:600-613` the `ENOENT` arm only:
  the sentence it prints now names the missing directory alone.
- `:787` `retire` returns no warning and asks the manager nothing for `Collected | Drain | EmptiedAfterAProcess`.

One more change reads a manager's answer and not a cgroup file:
`control_group_sweep.rs:686` makes an `ActiveEnterTimestampMonotonic` of `0` no age,
so the unit is left (before,
`0` read as the machine's whole uptime,
past every grace).
That change is toward keeping.

`src/failpoints_retire_reads.rs` and `src/failpoints.rs` are `#[cfg(test)]` (`lib.rs:543-545`),
and every use of them in `control_group_retire.rs` is gated `#[cfg(test)]` (`:200-204`,
`:209-214`,
`:230-237`,
`:269-272`,
`:297-300`,
`:582-598`),
so no switch ships.

Can a path report a scope stopped or empty while a member is alive?
I found none that this release adds.
The stop proves emptiness by a `populated 0` line read from an open `cgroup.events` or by a verified absence (`control_group_stop.rs:409-429`,
`:527-552`);
`populated_through` already read `ENODEV` as unpopulated (`control_group_stop.rs:776-787`,
not changed),
`members()` already answers an empty list for `ENOENT` and `ENODEV` (`control_group.rs:509-516`,
not changed),
and the sweep leaves a unit whose `populated` or `pids.peak` read fails for any reason (`control_group_sweep.rs:502-514` and the last look at `:529`,
not changed).
`Drain` is the last look (`retire`) reading `ENODEV` the way the stop and the sweep already did,
so it makes the look silent where it warned;
it asserts nothing about members.
What I could not check:
that `ENODEV` on a control file means the group holds no task
(the code's doc cites kernel source at v7.3.5,
`control_group_retire.rs:404-409` and `:424-427`;
I have not read it and the kernel here is newer than my knowledge).
That is a question,
below.
Issue 6804's first capture (a control reading a live member after a run returned) is explained by the later page and merge `d3ac9cf219` as the control's own read of a group being removed;
`d3ac9cf219` says no failing run was reproduced and `848139b739` says the issue stays open.
No shipped line was changed for it by `d3ac9cf219`;
I read the explanation (page lines 1 to 140),
did not reproduce or check it.
One difference worth saying:
with a cgroup view that differs from the plan,
the old last look warned and the new one is silent for `ENODEV`;
the stop that ran before it had already read `ENODEV` as empty without a view check,
so the state was not newly unprotected.

## (c) The write of the crate's small records

What `save_staged` does (`src/lean_progress.rs:366-391`,
with `staging_name` `:409-418` and `write_staging` `:440-463`):

1. `create_dir_all(directory)` (`:371`).
2. A staging name `<record>.<pid>-<count>.new` (`:413-417`;
   the count is a per-process atomic).
3. `open(O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600)` (`:444-446`).
4. `write_all` (`:448`).
5. `sync_all` (`:461`;
   new in alpha.30,
   a write error or sync error returns before the rename).
6. `rename(staging, record)` (`:382`).
No fsync of the directory (`:449-460` says so).

What a kill leaves:

- Before step 3:
  nothing (the old record).
- Between 3 and 5:
  an empty or partial `<record>.<pid>-<count>.new`,
  the old record intact.
- After 5,
  before 6:
  a complete `.new`,
  the old record intact.
- After 6:
  the new record.
- A power loss after 6 before the directory entry is durable:
  the old record or the new,
  each whole (the bytes were synced first).
  For the mount record that can lose a line first seen within the last commit interval;
  the code comment says the rename itself is not made durable,
  and no sentence claims it is.

What the next pass does with a leftover:
nothing.
`rg` for the staging name parts finds no reader and no remover
(`STAGING_SUFFIX` is used at `lean_progress.rs:415` only;
`RETIRED_STAGING_FILE_NAME` at `:72` and in tests only).
Each pass picks its own pid and counter,
and a name that exists (`AlreadyExists`) is skipped to the next count,
eight tries (`:375-381`,
`STAGING_TRIES` `:88`).
So a leftover stays for ever.
A failed write also leaves its staging file:
`write_all` or `sync_all` fails,
`save_staged` returns `Err` at `:380` with no `remove_file` (finding L-1).
The kill states and the failure states leave the same thing.

The line for an unreadable clock record (`src/lean_clock.rs:609-627`) and its remedy:

> the clock:
> `<state>/lean-clock` could not be read (<why>),
> so whether the wall clock is ahead of the clock these ages were written on cannot be told,
> and this pass weighs no age and removes nothing;
> every pass after it keeps the same until the file is gone,
> because nothing repairs a record cut short:
> check the machine's date against a clock you trust,
> put the clock right if it is wrong,
> then remove that file;
> the pass after that finds no record,
> and a pass with no record trusts the clock the machine reports,
> so a step the file held is not recovered

What a person who follows it gets:
the pass never writes over an unreadable record (`:609-627` returns before `save_record`),
so the record stays until removed.
After the file is removed,
`read_record` answers `NotThere` (`:483-488`),
`judge(None, ..)` returns `now = wall`,
`skew = 0`,
no line (`:216-222`),
and `judge_this_pass` writes a fresh record (`:649-661`).
So the pass after the remedy is the ordinary first pass,
silent,
and it removes by age on the wall clock.
That is the owner's accepted state "after the file `lean-clock` was removed by hand".
Does following the remedy remove something a pass would otherwise have kept?
Only in the one way the line itself states:
the step the file held is not recovered,
so a clock still ahead is trusted.
If the person checks the date and puts the clock right first,
a file written during the step has a modification time ahead of the corrected clock and a consumer given an earlier `now` keeps it
(`tree_qualification.rs` `idle <= needed`,
`lean_rustup_toolchains.rs:375`,
the alpha.29 read's list),
so nothing is removed that a right clock would keep.
The state in which following it removes what a pass would keep is a person who removes the file without the first two steps,
or whose "trusted clock" is the same wrong clock;
both are the accepted state.
Two cases where the line's words are wrong,
not its remedy:
findings M-1 (a cut that parses) and L-4 (a transient error).

The `lean-clock` record written by alpha.29 is read by alpha.30 (same header,
same three tags;
`parse_record` `:377-401` is the old parser),
and alpha.30's by alpha.29's.
alpha.29 reads an unreadable file as a first pass (its own H-4);
that is the old tool's defect,
not this release's.

## The findings of the alpha.29 read, one by one

- H-1 nightlies' grace on the raw wall clock
  This release:
  fixed
  Where in `new/`:
  `src/lean_run/toolchain_step.rs:207` reads `pass_now()`;
  compare `src/lean_rustup_toolchains.rs:375`;
  guard `src/lean_no_recursion_tests.rs:369`

- H-2 link to a folder below a mount point read `Gone`
  This release:
  fixed for links;
  a bind mount spelled another way still open (finding H-2 here)
  Where in `new/`:
  `src/lean_mounts/absence.rs:299-309`,
  `:344-354`,
  `:456-474`,
  `:539-547`;
  `one_folder_in_two_spellings.rs:479-511`

- H-3 clock put back by less than the step forgets the step
  This release:
  fixed
  Where in `new/`:
  `src/lean_clock.rs:279-318` (`max(0, skew + moved)` at `:292`)

- H-4 unreadable clock record read as a first pass
  This release:
  fixed for an unreadable file;
  a record cut inside its last number still parses (M-1 here)
  Where in `new/`:
  `src/lean_clock.rs:472-503`,
  `:609-627`;
  gates `lean_run/mechanism_dispatch.rs:106`,
  `lean_command.rs:257`

- M-1 the recovery's sentence says the journal stays open
  This release:
  fixed in words,
  code unchanged on purpose
  Where in `new/`:
  `src/journal_abandoned_scope.rs:85-107`,
  `:463-470`;
  code `journal_recover.rs:358-370`,
  `journal_recover_one.rs:206`;
  control `journal_abandoned_scope_tests.rs:952`

- M-2 three wires held by no control
  This release:
  fixed;
  the recovery's one deadline read in the control's body,
  the others by name
  Where in `new/`:
  `journal_abandoned_scope_tests.rs:952` (two journals,
  one budget,
  `took >= ABANDONED_SCOPE_TOTAL_BOUND` and two stops asked:
  a deadline made inside the loop would pay two budgets);
  sweep `total` `control_group_sweep_tests.rs:1377`;
  `lean_age_pass_tests.rs:305`;
  `lean_run_records_tests.rs:551`;
  `tests/lean.rs:1712` (names only for these four)

- M-3 ninth nested start stopped with a repair that does not apply
  This release:
  part fixed:
  the line now names the count,
  the variable and two ways out;
  the cap and the shape of its measurement stay
  Where in `new/`:
  `src/shadow_identity/arrival_stops.rs:428`;
  `arrival_marker.rs:128-150`

- M-4 spelling match cost,
  record never shrinks
  This release:
  cost fixed (hashed lookups);
  growth left as a stated limit
  Where in `new/`:
  `lean_mounts/a_reading_prepared_for_the_match.rs`,
  `one_folder_in_two_spellings.rs:330-454`;
  growth `remembered_mount_points.rs:20-33`,
  README 2394 to 2404

- L-1 reboot read by a smaller uptime only
  This release:
  left
  Where in `new/`:
  `src/lean_clock.rs:232`

- L-2 sweep budget line names a cause it does not know
  This release:
  left
  Where in `new/`:
  `src/control_group_sweep.rs:488` (text unchanged but for the lead)

- L-3 version gate typed,
  asked once,
  one spelling This release:
  moot:
  the gate and its module are gone,
  the refusal is read from the launcher's words
  Where in `new/`:
  `src/bounded_run_deadline_refusal.rs:151-225` (the number `244` is now only in a sentence,
  `:222-224`)

- L-4 clock tolerance measurement does not reconcile
  This release:
  left
  Where in `new/`:
  `src/lean_policy.rs:52-64` (unchanged);
  `doc/how-a-pass-tells-its-own-clock.md` still cites a different span

- L-5 README says an unreadable register keeps everything
  This release:
  left
  Where in `new/`:
  `absence.rs:363-367` and `:411-416` have arms for the table and the record only;
  README 2479 to 2480

- L-6 start-name root checked by mode,
  not owner This release:
  fixed
  Where in `new/`:
  `src/shadow_identity/start_name_directory.rs:469`,
  `:617` (`metadata.uid() != account`)

- L-7 citation that points outside the crate
  This release:
  fixed in words (the path now names the sibling crate)
  Where in `new/`:
  `src/shadow_identity/arrival_marker.rs:104`,
  `:140`,
  `:160`

- L-8 tests that reach `pass_now` write the real `lean-clock`
  This release:
  left for the old tests;
  the new ones install a judgement
  Where in `new/`:
  `src/lean_age_pass_tests.rs:43-57` (`pass_lines` and the callers at `:90`,
  `:133`,
  `:167`,
  `:185`,
  `:262`,
  `:279`);
  installed at `:350`,
  `:372`

- L-9 a killed pass leaves `lean-clock.<pid>-<n>.new` for ever
  This release:
  left (and now with a sync)
  Where in `new/`:
  `src/lean_progress.rs:366-391`

- L-10 two README sentences say more than the code
  This release:
  left,
  both Where in `new/`:
  README 765 ("reaches no ninth shadow"),
  README 3146 ("older than a boot ... says nothing") against `lean_clock.rs:232-240`

- L-11 the mount record read,
  extended,
  written with no lock
  This release:
  left
  Where in `new/`:
  `src/lean_mounts/remembered_mount_points.rs:358-436`

- L-12 README says nothing sees a clock step
  This release:
  fixed
  Where in `new/`:
  README 2252 to 2264

## Words against code

Sentences of the README and of the pages the diff touched that the `new/` code does not do,
or does differently:

1. README 3003 and 3155,
   and `doc/how-a-pass-tells-its-own-clock.md` ("No later pass reads a record cut short"):
   a record cut inside the number of its last line is read as a record (finding M-1).
2. README 3146 ("A pass whose record ... is older than a boot,
   trusts the clock the machine reports and says nothing"):
   when a step was being counted the pass prints a line (`lean_clock.rs:232-240`).
   Left from alpha.29 L-10;
   the diff removed the neighbouring "of another kind" and left this clause.
3. `doc/how-a-pass-tells-its-own-clock.md`,
   "No lean source but `src/lean_clock.rs` and `src/lean_identity.rs` may name the wall clock's reader":
   the control it cites allows a third,
   `lean_removal/claim_into_trash.rs` (a name stamp;
   `lean_removal/claim_into_trash.rs:78`,
   and the allowance list in `src/lean_no_recursion_tests.rs`).
   The round's own record says four allowances exist.
4. README 2479 to 2480 ("a pass whose record,
   register or table cannot be read keeps everything"):
   the register has no arm (alpha.29 L-5,
   left).
5. README 2394 to 2404 and 3119 ("no pass drops a line",
   "drops none"):
   see the six paths in (a),
   the line feed and the race.
6. `src/lean_mounts.rs:49-51` ("The table cannot change under a process"):
   a pass lasts up to `RUN_DEADLINE_SECONDS`,
   five hours (`lean_policy.rs:184`),
   and a mount can go in that time (finding H-1).
7. README 765 ("reaches no ninth shadow"):
   a program between the shadows that clears the environment restarts the count (alpha.29 L-10,
   left).
8. `doc/how-a-pass-tells-its-own-clock.md` and `src/lean_policy.rs:52-64` cite two spans for one measurement and neither reconciles (alpha.29 L-4,
   left).
9. `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
   the section on H-2:
   "one scan of each reading for every folder of both spellings" and "the record is scanned by the same per-ancestor question as before" describe the code before the hashed lookups (`one_folder_in_two_spellings.rs:416-453`).
   The mount-match round page flags its own sections that describe withdrawn work (lines 22 to 27,
   360 to 366);
   this one is not flagged.
10. `src/bounded_run/bound_and_error.rs:165-176` and `:246-250` (the `RunError::TheDeadlineWasRefused` doc and its message "none of the command ran in it"):
    nothing constructs it (finding L-3).
11. `doc/the-two-steps-that-decide-one-absence-and-the-switch-between-them.md` lines 175 to 216 ("A third reading") say the issue 6804 capture shows a live member and point at the control's loop;
    the later page (`the-capture-that-names-the-run-beside-the-one-that-failed-2026-12-01.md`,
    lines 1 to 140) and merge `d3ac9cf219` say the panic line is the arm without a fault reading `ENODEV` or `ENOENT` as a writer.
    The earlier page was not updated;
    I did not read the rest of the later page.
12. `doc/the-manager-version-question-measured-2026-11-30.md`:
    its new note says the question was removed,
    and it describes a gate that is gone from `new/`;
    the page says so itself,
    so the words are true (it is a record of what the question cost).
    The note on the alpha.28 read page and the "Corrected 2026-12-01" figures on that page I did not check against the `.tsv`.
13. README 3497 ("Four guards read this crate's own sources"):
    the four guards exist (`lean_no_recursion_tests.rs`,
    `bounded_run_trace_guard_tests.rs`,
    `one_warning_lead_tests.rs`,
    `path_read_as_text_guard_tests.rs`).
    That sentence is true.

Sentences checked and true at the tag (read against code,
not run):
README 3013 to 3030 on the three accepted states,
the five-mechanism withhold and the line that names the file (`lean_clock.rs:609-627`,
`mechanism_dispatch.rs:106`);
the staged write forced to disk (`lean_progress.rs:461`);
the PATH sections (`real_binary.rs`:
`path_variable`,
`no_real_cargo_line`,
`find_in_path`) and the tests they cite exist (`tests/shim.rs`);
the stamp-of-zero sentence (`control_group_sweep.rs:686`);
the recovery's new sentences (`journal_recover.rs:358-370`,
`journal_recover_one.rs:206`);
the mark script text (`scope_start_mark.rs:340`) and the descriptor handling (`bounded_run_start.rs`,
`pre_exec` clears close-on-exec in the child only);
the cited documents exist at the tag (`search-shadow` start-folder arms,
`pnpm-shadow` cap page,
`mpm-shadow` bounds page and its section on nesting,
the broadcast-stamp troubleshooting record).

## Shipped limits

Added or changed by the diff,
against the rule (a measurement or an owner decision beside the value,
or learned from the owner of the limit):

- `THE_MARKERS_FIRST_DESCRIPTOR_NUMBER = 200` (`src/scope_start_mark.rs:149`) cites neither a measurement nor an owner decision.
  The doc gives a reason (above what a program reaches in its first moments).
  When the process's descriptor limit is below 201 the `fcntl` refuses and the start has no mark,
  `Unknown`,
  and the command still runs once (`:300-304`),
  so the limit someone else owns (`RLIMIT_NOFILE`) is learned from its refusal.
  I name it because it is the one added number with no cited basis.
- `THE_DEEPEST_NESTING_MEASURED = 1` (`src/shadow_identity/arrival_marker.rs:149`,
  beside the unchanged `MAX_ARRIVAL_HOPS = 8` at `:129`) cites a measurement
  (three of this repository's tasks,
  in the sibling crate's page,
  which exists).
  It is a measurement of this repository's tasks,
  not of nested builds elsewhere;
  the cap's limit is still a delegated pick.
- `STAMP_DIGITS = 10` (`remembered_mount_points.rs:94`) is a shape,
  not a limit.
- Unchanged by the diff,
  not judged by me for their basis:
  `CLOCK_RECORD_BYTES` 4 KiB (`lean_clock.rs:96`),
  `RECORD_READ_LIMIT` 64 KiB (`lean_progress.rs:249`),
  `STAGING_TRIES` 8 (`:88`),
  `ABANDONED_SCOPE_TOTAL_BOUND` and `RETIRE_BOUND` (their docs changed in words only).
- Removed:
  `MOUNT_RECORD_STALE_SECONDS` and `MOUNT_RECORD_STAMP_REFRESH_SECONDS` (the withdrawn drop's figures).
- The mount read has no size bound:
  `read_apart` uses `std::fs::read_to_string` (`remembered_mount_points.rs:291`),
  where the three other records use a bounded read.
  That is not a new limit and it is not a finding of its own.

## Findings

Counts:
High 2,
Medium 1,
Low 4.

### High

#### H-1: the mount table is read once per process, and a file system unmounted during a pass reads as mounted

- Where:
  `src/lean_mounts.rs:49-51` (doc:
  "The table cannot change under a process"),
  `:455-478` (`TABLE: OnceLock`,
  `table()`),
  read at the first question of the pass (`src/lean_run.rs:187`,
  `list_checkouts`,
  reaches `src/lean_checkouts.rs:79`;
  at the latest `src/lean_run.rs:257`);
  the arm that answers:
  `src/lean_mounts/absence.rs:378-380` (the nearest existing folder is named by the mounted reading,
  so `Absence::Gone`);
  the consumer:
  `src/lean_idle_trees/tree_qualification.rs:206-221` (a workspace `Gone` qualifies the tree at `policy.idle_seconds`),
  `src/lean_policy.rs:80` (7 days).
- Inputs:
  a pass starts and reads the mount table,
  which lists `/data/w` as mounted (a file system holding workspaces).
  A tree in the build base has a ledger naming `/data/w/proj` and has been idle eight days.
  Two hours into the pass `/data/w` is cleanly unmounted (a drive ejected,
  a dataset unmounted for a copy;
  a pass may last up to five hours,
  `lean_policy.rs:184`).
  A dead network mount is not this state:
  it stays in the table and `lstat` blocks or answers an error that is not `NotFound`,
  so `missing()` is false.
  The pass reaches the tree:
  the workspace is missing,
  the nearest existing folder is `/data/w` (the bare mount point),
  no folder below it is named,
  the mount table of the pass still names `/data/w`,
  so `Gone`;
  the tree is removed with the line "its workspace /data/w/proj is gone".
  With a table read at that moment the same folder is `APassSawItMounted` (the record names it) or `TheFolderHoldsNothing`,
  and the tree is kept.
- Wrong outcome:
  a removal of a tree whose workspace is only away.
  The record and the register are not consulted on this path,
  because the mounted arm returns first.
  It is not the owner's accepted mount-point state (that is a folder no pass saw mounted;
  here the record names it).
  The cost is a rebuild,
  as for the other states;
  the bar counts it.
- Nothing re-reads the table between the decision and the removal:
  `rg` for `mountinfo` and `lean_mounts` over the removal and idle-tree sources finds the readers named above only
  (`lean_age_record.rs:175` reads the table for a different question,
  `noatime`).
  Present in alpha.29 (the lines named above exist in `old/`).
- Not run.
  The same table serves the pins and the base question (`pin_sources.rs:322`,
  `:355`).

#### H-2: a path reached through a bind mount spelled another way is not matched, and the folder the table names as mounted answers `Gone`

- Where:
  README 2423 to 2425 (the statement),
  `src/lean_mounts/absence.rs:378-380`.
- Inputs (my construction of the state the README names;
  the README's own words are only "a path reached under another spelling through a bind mount"):
  a register row `/data/x/y /mnt/b none bind` (a folder of the root file system when the dataset `/data` is not mounted at boot);
  the record names `/data`;
  a ledger names `/mnt/b/ws`.
  `/mnt/b` is in the mount table (the bind),
  so the nearest existing folder `/mnt/b` is "a mount point of the table" and the answer is `Gone` before the record is asked.
  The tree goes at its seven idle days.
- Wrong outcome:
  a removal.
  Known to the README and unchanged by this release (present in alpha.29);
  the README says every other wrong removal still counts.
  The alpha.29 read listed it in its own list of states (its "The bar's last clause").
- Not run;
  the README says no fixture can build it.

### Medium

#### M-1: no record of this crate can tell a prefix of itself from the whole, and the pages say no later pass reads a record cut short

- Where:
  `src/lean_clock.rs:377-401` (`parse_record`:
  three numbers,
  the last line is `skew`),
  `src/lean_age_record.rs:190-234` (last line `recorded <seconds>`),
  `src/lean_mounts/remembered_mount_points.rs:140-207` (any prefix;
  the header is not required);
  README 3003 and 3155,
  `doc/how-a-pass-tells-its-own-clock.md` ("No later pass reads a record cut short").
- Inputs,
  clock:
  `cargo-shadow lean clock 1`,
  `wall 1796083200`,
  `uptime 5000`,
  `skew 2` (a record that held `skew 259200`,
  a three-day step,
  cut after the digit `2`).
  `parse_record` gives `skew = 2` and the whole record is accepted.
  The next pass counts a step of two seconds plus what it finds,
  the three days are forgotten,
  and every age is weighed against nearly the raw wall clock (the units' two-day bar).
  Cut before the digit (`skew `) or earlier it is unreadable and withholds,
  as the pages say.
- Inputs,
  access record:
  `recorded 17` cut from `recorded 1796000000`:
  `since` is 17,
  the wait before an access moment proves anything (`lean_age_record.rs:409-418`) is skipped.
- Inputs,
  mount record:
  a file cut after `mount /data/w` and before `mount /srv/long-name` names fewer folders,
  with no sign.
- When a file is cut:
  only a file an older writer left (no `sync_all` before the rename;
  alpha.29 and earlier) after a power loss that gave a prefix.
  A write by this release cannot be cut by a kill or a failed write (section (c)).
  I could not show that a file system of this account gives such a prefix;
  so it is a one-time state at an upgrade over an older record,
  and the wrong outcome is a removal on a step or a wait that was forgotten.
- Rating:
  Medium because the trigger is narrow and I cannot show it;
  High by the brief's own definition if the owner counts upgrade-time states of a record an older release wrote.
  The two sentences that deny it are false either way.
- Mend (not mine to make):
  a last line the reader requires,
  or a count in the header.

### Low

#### L-1: a failed staged write leaves its staging file, and nothing removes any

- `src/lean_progress.rs:377-381` returns `Err` from a failed `write_all` or `sync_all` with no `remove_file`;
  `rg` finds no remover.
- Input:
  a full disk at the clock record's `write_all`;
  each later pass that fails the same way leaves another `lean-clock.<pid>-<n>.new` of partial size,
  on the disk that is full.
  The record is intact.
  Small files,
  one per failed write.

#### L-2: the mount record's reader follows links and reads a dangling link as "no record"; its writer splits a path holding a line feed

- `remembered_mount_points.rs:291` (`read_to_string` follows a link),
  `:307-311` (`NotFound` is no record),
  `lean_progress.rs:382` (the rename replaces the link),
  `:458-462` (a point is written on one line whatever it holds).
- Input one:
  the record's name is a link to a file on a file system that is not mounted:
  the pass reads `NotFound`,
  no point is known,
  and the next write replaces the link with a fresh file.
  The clock,
  progress and access records refuse a link (`lean_text.rs:134-139`);
  this one does not.
- Input two:
  a mount point `/mnt/a` + line feed + `b`:
  the file holds `mount /mnt/a` and a line `b`;
  the reader keeps `/mnt/a` and drops `b`.
  Neither state is plausible on its own account;
  both are in the source.

#### L-3: `RunError::TheDeadlineWasRefused` is never constructed

- `src/bounded_run/bound_and_error.rs:165-176` and `:246-250`:
  a variant and a message that says "none of the command ran in it",
  a fact only the start's mark can show (`scope_start_mark.rs`).
  `rg` over `src` and `tests` finds four lines,
  all in `bound_and_error.rs` (the definition,
  two comment lines and the `match` arm of the message);
  no constructor.

#### L-4: the unreadable-record line says no later pass reads the file, for every error that is not "not found"

- `src/lean_clock.rs:484-488` makes any other error unreadable (`EMFILE`,
  `EIO`,
  `ENOMEM` included);
  the line (`:609-627`) says "every pass after it keeps the same until the file is gone,
  because nothing repairs a record cut short".
- Input:
  the open of `lean-clock` fails once with `EMFILE`:
  the pass withholds and tells a person to remove a good record,
  which is the accepted "removed by hand" state and forgets a counted step.
  The next pass would have read it.
  The line is true for a cut file and a refused one,
  not for a transient one.

## Questions (no concrete inputs, or the answer is not in the source)

1. Does `ENODEV` on a control file mean the group holds no task,
   on this account's kernel?
   The code relies on it (`control_group_retire.rs:404-409`,
   `:424-427`;
   `control_group_stop.rs:776-787`) and cites kernel source I did not read.
2. Does `systemd-run --scope` of every manager from 244 on leave descriptor 200 open into the marker?
   Read from the crate:
   `bounded_run_start.rs` clears close-on-exec in the child and the README cites a measurement on systemd 262.2 only.
   If a manager closes inherited descriptors,
   the marker's `printf x 1>&200 || exit 1` would end every scoped command with status 1 and no command run;
   I did not find a control for a manager other than this host's.
3. Is the state directory on the file system a pass can find away?
   The three records live in one directory;
   a pass whose directory cannot be reached reads "not found" for the clock and the mount record and `create_dir_all` makes a fresh directory (`lean_progress.rs:371`).
   I did not read how the installed unit places the state directory on this account.
4. Did a build of the withdrawn shape ever write the account's real `lean-mount-points`?
   The new reader handles it either way;
   I did not look at the account's files.
5. Does the owner count H-2 (the bind mount) and M-1 against the bar?
   The README says H-2 counts;
   neither owner answer decides M-1.

## Everything I did not check, and why

- No live state:
  the account's `lean-clock`,
  `lean-mount-points`,
  `lean-access-times`,
  `lean-progress`,
  the installed binary,
  a dry run.
  The brief said read only.
- No kernel or systemd source:
  I did not read the kernel or the manager for the claims in (b),
  question 1 and 2.
  The alpha.29 read fetched systemd source with `gh api`;
  I did not repeat that.
- Test bodies:
  I read names,
  the clock guard (`lean_no_recursion_tests.rs:300-420`) and the `install` callers,
  not the controls the merge messages say were red first.
  I did not check any "red before,
  green after" claim.
- The 6,235-line test diff,
  the whole README,
  the reads page,
  and the pages listed under "Not read" above.
- `src/shadow_identity/*` beyond the lines named,
  `arrival.rs`,
  `update*`,
  `install*`:
  skimmed in the diff for numbers and behaviour (mostly the one warning lead and the PATH read);
  I found no change of behaviour I could place in the bar.
- Measurements (the cost pages,
  the `.tsv` tables):
  not recomputed.
- The other parts of the bar (a release installed,
  a dry run that lists neither tree):
  not in this read.
- The mark's behaviour under a real `systemd-run`:
  not run (question 2).

## Side effects of the read

- `git fetch origin --tags` (the brief's step 1) updated tags in the repository's git directory;
  it changed no tracked file.
- `git archive` of `package/cargo-shadow/cli` at the two tags went to `old/` and `new/` in the scratch folder;
  read-only `git show`,
  `git log`,
  `git diff`,
  `git ls-tree` for the rest.
- The scratch folder holds `old/`,
  `new/`,
  `src-nontest.diff`,
  `tests.diff`,
  `readme.diff`,
  the name-status lists and one file per merge message.
- A hook printed a notice during my first `git archive` call:
  "The backup push of branch main for commit 76208dcbbb was made ... GitHub found 1 vulnerability ...".
  I started no push;
  the notice came from the harness (an automatic backup push of the repository's `main`),
  not from a command of mine.
- No environment was printed;
  no tool-configuration folder,
  agent-configuration folder or credentials file of the home directory was read;
  no `/proc/<pid>/environ` was read.
- One of my searches was capped by `head` and gave a short list;
  I redid it uncapped (the clock readers in `src/lean_*`).
