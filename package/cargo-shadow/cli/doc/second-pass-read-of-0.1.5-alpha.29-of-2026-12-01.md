# The second-pass read of `cargo-shadow` `0.1.5-alpha.29`

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

Unapproved and non-final.
A Claude Sonnet reader wrote this,
finishing at 2026-12-01T04:54:49-05:00,
for the coordinating session that released `cargo-shadow` 0.1.5-alpha.29.
The crate has no `SPEC.md` (its folder holds `README.md`,
`doc/`,
`src/` and `tests/`),
so the README and `doc/` are its
whole written contract.
Only the owner declares completion.
This read changed no file of the repository and started nothing:
no build,
no test,
no `cargo`,
`cargo-shadow`,
`systemctl` or `systemd-run`,
no post to GitHub.
Its only writes are under `/home/user/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.29-2026-12-01/`.

## What was read, and how

Both tags exist locally (`monochromatic-cargo-shadow-v0.1.5-alpha.28`,
committed 2026-12-01T00:47:19Z,
and `monochromatic-cargo-shadow-v0.1.5-alpha.29`,
committed 2026-12-01T09:18:26Z).
Nothing was checked out.
`git archive` of `package/cargo-shadow/cli` at each tag went to `new/` and `old/` in the scratch folder,
and every line number below is a line of the file in `new/package/cargo-shadow/cli/` (the alpha.29 tree),
never a line of a diff.

Read whole:
`AGENTS.md`;
the non-test source diff between the tags (4,687 lines,
`src.diff`);
the README diff (552 lines,
`readme.diff`);
`doc/second-pass-read-of-0.1.5-alpha.28-of-2026-11-30.md`;
`doc/how-a-pass-tells-its-own-clock.md`;
`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`;
`doc/the-manager-version-question-measured-2026-11-30.md`;
`src/lean_mounts/absence.rs`,
`src/lean_mounts/one_folder_in_two_spellings.rs` and its tests,
`src/lean_mounts/remembered_mount_points.rs` and `src/lean_mounts/declared_and_mounted.rs`,
`src/lean_clock_tests.rs`,
`src/lean_run/toolchain_step.rs`,
`src/lean_removal/trash_sweep.rs`,
`src/lean_age_plan.rs` from the rule on,
`src/lean_idle_trees/tree_qualification.rs`,
`src/control_group_sweep.rs` from the `sweep` function to the end,
`src/journal_abandoned_scope.rs` from line 130,
the `tests/lean.rs` diff,
the `lean_mounts_tests.rs` diff,
the controls of the sweep's clock,
budget and production settings,
and the controls of the recovery's budget and of the deadline's wire.

Read in part,
as the diff or a finding needed:
the README (the diff whole,
and lines 1030 to 1390,
1722 to 1915,
1948 to 2330,
and 2388 to 2990),
`doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` (all headings,
and the sections of the alpha.27 and
alpha.28 reads),
`src/lean_mounts.rs` (line 96 to the end),
`src/lean_progress.rs` (the staged write),
`src/lean_keyed_folder.rs` (the ledger writer,
lines 425 to 445),
`tests/never_start_another_shadow/the_arrival_marker.rs` (lines 340 to 515),
`src/shadow_identity_tests.rs` (815 to 1015),
the `bounded_run_retire_tests.rs` diff,
`src/control_group_sweep_tests.rs` (700 to 1360),
`src/lean_rustup_toolchains.rs` (the judgement),
`src/lean_rustup_toolchains/pins.rs` and `pin_sources.rs` (the absence and base guards),
`src/journal_recover.rs` and `src/journal_recover_one.rs` (the order of the stop and the recovery),
the shared `shadow_identity` folder (the diff,
plus `arrival_stops.rs` and `start_name_directory.rs` by their diff).

Systemd claims were checked against the project's source with `gh api` (raw files saved in `systemd-source/`),
not with `search-fetch`:
`src/core/scope.c` at `v262.2` has `scope_enter_running` at line 387,
the attach (`unit_attach_pids_to_cgroup`) at 399,
the refusal "No PIDs left to attach to the scope's control group,
refusing."
at 405,
and `scope_set_state(s, SCOPE_RUNNING)` at 412,
as the README says;
`SCOPE_START_CHOWN` maps to `UNIT_ACTIVATING` (line 28),
so a starting scope is not `active`;
`man/systemd.scope.xml` at `v262` line 123 says `RuntimeMaxSec=` on a scope is `version-info` `v244`;
`src/core/dbus-unit.c` at `v243` line 2092 has "Cannot set property %s,
or unknown property.",
and `src/core/dbus-scope.c` at `v243` has no `RuntimeMaxUSec` property.

## Summary

Counts:
High 4,
Medium 4,
Low 12.
No finding is a wrong stop of a unit that a person would not expect,
in any state I could construct from the source.
All four High findings are wrong removals by the lean pass in a fault state,
which is the brief's definition of High and the class the owner's bar counts.
They are ordered by how many mechanisms and how likely a trigger:
each needs a fault state,
and each removes at most a toolchain download or a tree that a build makes again.
H-1 is a mechanism the release's own claim says is closed and is not (the dated nightlies keep the raw wall clock).
H-2 is the symbolic-link state the release says it closed,
closed for half of its shapes.
H-3 is a wrong rule of the clock that a partial back step reaches,
and H-4 is an unreadable clock record read as a first pass that forgets a counted step.
The four Medium findings are one false sentence about the recovery with the wire behind it unread (M-1),
three wires no control holds (M-2),
a stop of a deep nested chain with a repair that does not apply (M-3),
and a spelling match whose cost nobody measured and that grows with a record which never shrinks (M-4).

The earlier read's ten findings:
seven are mended and held,
one is mended in code with a false sentence beside it (L-3,
see M-1 here),
one stands as the limit it named (L-1),
and one (M-3) is mended for four of its five states with the
fifth the owner's question.
The table is in "The earlier read's findings,
one by one".

## Findings

### High

#### H-1: the dated-nightly retirement still weighs its grace against the raw wall clock

- Where:
  `src/lean_run/toolchain_step.rs:48` to `51` (imports `now_seconds`) and `:204` (`now_seconds()` handed to
  `retire_nightlies`);
  the comparison is `src/lean_rustup_toolchains.rs:371` to `380` (`now - modified <= grace_seconds`,
  7 days,
  `src/lean_policy.rs:75`).
  Every other age consumer was moved to `crate::lean_clock::pass_now()`
  (`src/lean_run_steps.rs:123` and `:374`,
  `src/lean_run_records_glue.rs:58`,
  `src/lean_run_trees.rs:324`);
  `rg 'now_seconds\(' src` outside tests finds only `toolchain_step.rs:204` and the clock's own read at `lean_clock.rs:442`.
- What goes wrong:
  the state this release set out to close is a wall clock stepped forward.
  Where `lean-clock` shows a step,
  trees,
  units,
  records and Podman are weighed against `wall - step`,
  and the dated nightlies are weighed against `wall`.
  A nightly that nothing pins,
  that no process names or uses,
  and that was installed or changed inside the grace
  (`rustup install nightly-...` an hour ago,
  not yet pinned) reads as `now - modified` older by the whole step,
  so a step longer than what is left of that nightly's seven days takes it out of its grace
  (one changed two days ago needs a step above five days;
  one installed this hour needs a step above seven)
  and the pass runs `rustup toolchain uninstall` on it.
  A person sees "retired toolchain nightly-..." and the cost is one toolchain download.
- Words it contradicts:
  README line 2764 ("A step forward is subtracted from every age the pass judges"),
  `src/lean_clock.rs` module doc (lines 1 to 22:
  "every bar of this tool",
  and `pass_now`'s doc at 501 to 509:
  "Every mechanism that removes by age reads the clock here,
  so one step ... cannot reach one mechanism and miss another"),
  `doc/how-a-pass-tells-its-own-clock.md` lines 73 to 80 (its list of mechanisms that read `pass_now()` leaves the nightlies out,
  while its first section names "seven for a dated nightly" among the bars),
  and the printed line (`lean_clock.rs:254`,
  "weighs every age against the clock its files were written on").
- Held by no control:
  no test reads the clock for the toolchains step;
  the only end-to-end clock control is `tests/lean.rs:1127` (`--only trees`).
- How a round shows it red:
  a fixture with `lean-clock` recording a step of 8 days (or the `lean_clock::install` seam,
  which nothing calls),
  an unpinned nightly changed two days ago,
  `lean run --dry-run --only toolchains`:
  it must say "would retire 0",
  and today it says "would retire 1".
  A cheaper second control:
  a source scan that fails when any `src/lean_*` file outside `lean_clock.rs` and
  `lean_identity.rs` calls `now_seconds`.
- Read or reasoned:
  the call and the comparison were read;
  the effect was reasoned (nothing was run).

#### H-2: a path reached through a link to a folder below a recorded mount point is still `Gone`

- Where:
  `src/lean_mounts/absence.rs:303` to `314` (nearest folder),
  `:415` to `433` (the folders above it),
  `:441` to `447` (the final `Gone`),
  with the matcher at `:584` to `597` (`named_point`) and
  `src/lean_mounts/one_folder_in_two_spellings.rs:139` to `148` (`same_folder`).
- What goes wrong:
  `same_folder(point, folder)` resolves both sides and asks whether they are one folder.
  So a link whose target is the recorded mount point itself is matched (the shape every new control that must match a line
  builds:
  `lean_mounts_tests.rs`,
  region "A path reached under another spelling than the mount table's",
  where each of the matching arms links to `mount_point`,
  and `tests/lean.rs:1071`,
  a link to `mnt`).
  The walk upward in `not_mounted_at_or_above` takes the ancestors of the path as it is spelled,
  never the ancestors of the
  folder it resolves to.
  Take `/data` recorded as a mount point whose file system is away,
  a stray `/data/x/y` that holds an entry,
  a link `~/b` to `/data/x/y`,
  and a path `~/b/ws/src/lib.rs` that something spells through the link.
  The path is missing,
  the nearest folder is `~/b` (a link to a directory,
  so a directory,
  `absence.rs:633` to `661`),
  no line names `~/b` after resolving (its target is below `/data`),
  the spelled ancestors `~`,
  `/home` and `/` are named by nothing,
  and the folder holds an entry,
  so the rule falls to `Absence::Gone` at `:447`.
  The same path spelled `/data/x/y/ws/src/lib.rs` reaches `/data` at `:419` and is kept.
- Which inputs carry a link spelling (read,
  not run):
  a ledger does not.
  `leave_ledger` is handed `fs::canonicalize(found)` (`src/lean_keyed_folder.rs:440` to `444`),
  so a ledger written by this release names a real path,
  and the example of a link in a ledger root is a fixture shape (the release's own test builds one,
  `tests/lean.rs:1071`) and not what a run writes.
  The carriers are the others:
  the build base as the configuration spells it (`configured_base`,
  from `$CARGO_HOME/config.toml`),
  a prerequisite a dependency-information file lists (as the compiler wrote it;
  whether cargo canonicalises those paths
  was not checked here),
  and a registered checkout or worktree (`lean_checkouts.rs`).
  What a person sees is a tree whose lead is `~/b/...` going at the seven-day bar
  (`its prerequisite ... is gone`),
  or,
  for a base `~/build` linked to a folder below the mount point whose recreated
  `toolchain` folder holds an entry,
  every ledger read as absent and the nightlies they pin retired
  (`pin_sources.rs:296` to `362`:
  `absent_file_system_at(base)` and `absence_of(base/toolchain)` both compare spelled
  ancestors only).
  On this account the measured base holds no link
  (`second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
  "What the round left,
  and why":
  `readlink -f` of the home
  folder,
  `~/.cargo`,
  `~/.cargo/build` and `~/.cargo/build/toolchain` returned each of them),
  so the base shape does not apply here today.
- Words it contradicts:
  README 2248 to 2251 ("a path reached through a symbolic link is matched with the record by the folder rather than by the
  bytes of its spelling"),
  the alpha.28 section of `second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` (the
  first state,
  "Closed ... following the links of the part of the path that is there"),
  and `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md` ("What this does not cover",
  the link paragraph).
  The README names only the bind mount as unmatched.
- How a round shows it red:
  `install(MountTable::from_parts(nothing(), nothing(), names(&[&mount_point])))`,
  a stray folder with one file at
  `mount_point/sub`,
  a link to `mount_point/sub`,
  `absence_of(&link.join("ws"))` must be
  `MaybeNotMounted { folder: mount_point, why: APassSawItMounted }`,
  and today it is `Gone`.
  The mend is to walk the ancestors of `resolved(folder)` as well.
- Read or reasoned:
  the code was read in full;
  no run.
  This is the state the alpha.28 read called "a path reached under another spelling",
  in its second shape.

#### H-3: a clock put back by less than the step forgets the whole step

- Where:
  `src/lean_clock.rs:260` to `276` (the `moved < -CLOCK_STEP_TOLERANCE_SECONDS` arm returns `now: wall_now, skew: 0`).
- What goes wrong:
  the arm treats any back move past 60 s as "the clock was put right".
  It subtracts nothing from the step it was counting.
  A step of 3 days counted,
  then the clock put back one hour (a person setting the time by hand,
  a second manual step),
  and the pass weighs every age against a wall clock that is still 2 days 23 hours ahead.
  The shortest bar is 2 days,
  so the units pass removes what the step made old.
  The right update is `skew := max(0, skew + moved)` with `moved` negative.
- Words:
  the doc says "a clock put back ... forgets the step rather than keeping every age too young forever"
  (`how-a-pass-tells-its-own-clock.md:88` to `90`);
  true only when the move back equals the step.
- Held by:
  `a_wall_clock_put_back_forgets_the_step` (`lean_clock_tests.rs:119`) puts the clock back by exactly the step,
  the one case where zero is right;
  no control puts it back by less.
- How a round shows it red:
  `judge(Some(&ClockRecord { wall: W + 3 * DAY, uptime: 1000, skew: 3 * DAY }), W + 3 * DAY - 3600 + 60, Some(1060))`
  must give `skew == 3 * DAY - 3600`;
  today it gives 0.
- Read or reasoned:
  read;
  the arithmetic is the function's own.

#### H-4: a clock record that cannot be read drops a counted step, says nothing, and the pass removes on it

- Where:
  `src/lean_clock.rs:383` to `389` (`read_record`,
  any error is `None`),
  `:200` to `206` (`None` is a first pass:
  `now: wall_now`,
  `skew: 0`,
  no line),
  `:459` to `498` (the pass then writes `skew: 0`).
- What goes wrong:
  the mount record's rule is that a record that cannot be read keeps every absence open (`absence.rs:386`).
  The clock record's rule is the opposite:
  a record that cannot be read (a mode that denies it,
  `read_unlinked_small_text`
  refusing a link or a pipe at the name,
  an I/O error,
  a record cut short by a power loss,
  `lean_progress.rs:432` to `442`
  has no `fsync`) reads as a first pass,
  trusts the wall clock,
  prints nothing,
  and rewrites the record with no step.
  A step counted by the pass before is forgotten on the strength of one unreadable file,
  and the direction is removal.
  The doc's own sentence for the other unreadable file,
  `/proc/uptime`,
  is the opposite and correct
  ("forgetting a step because one file could not be read is the direction that removes",
  `lean_clock.rs:175` to `180`).
- Words:
  README 2874 to 2878 says a record that "is not there,
  is of another kind,
  or is older than a boot,
  trusts the clock ...
  and says nothing:
  that is the ordinary pass";
  an unreadable record is not on that list and is not the ordinary pass.
  The doc's `read_record` sentence ("a record missing or unreadable is a first pass rather than a machine whose clock is
  trusted",
  `lean_clock.rs:374` to `382`) says the opposite of what `judge` does with `None`.
- How a round shows it red:
  a control with a step of 3 days in `lean-clock` and then the file made unreadable (a directory at the name),
  `lean run --dry-run --only trees` against a tree 3 days idle past its bar:
  it must keep the tree and say the record could not
  be read;
  today it removes.
- Read or reasoned:
  read.

### Medium

#### M-1: the recovery's budget line and the README say the journal is left open; the code removes it right after

- Where:
  `src/journal_abandoned_scope.rs:452` to `461` (the line,
  which says "the journals holding them are left open for a later
  run"),
  the constant's doc at `:84` to `97` ("leaves the journal open ... the next run in the workspace asks about
  them again"),
  README 1162 to 1166 ("leaves the journal open and prints one line ... which a later run asks about again"),
  against `src/journal_recover.rs:370` to `371` and `src/journal_recover_one.rs:119` to `216`.
- What goes wrong:
  `stop_abandoned_scopes` returns early and writes nothing to the journal;
  `recover_one` then runs for that same journal and,
  for a settled one (the ordinary case),
  makes it durable and removes it (`finish_journal`,
  `journal_recover_one.rs:206`).
  So the scopes the step did not ask about lose the only record that names them,
  and no later recovery asks about them.
  The sweep (peak greater than 0:
  at once;
  peak 0:
  after the 10 s grace) or the unit's own deadline is what ends them.
  Nothing is stopped wrongly,
  but a person told "a later run asks again" will wait for a stop the code cannot make.
- Held by:
  `the_recovery_stops_asking_when_the_whole_step_s_budget_is_gone` (`journal_abandoned_scope_tests.rs:868`) calls the step
  with a deadline of its own and asserts the messages and the call count;
  it never runs `recover`,
  so it cannot see the journal go.
  The line that makes the deadline,
  `journal_recover.rs:358` (one deadline for every journal),
  is read by no control either:
  a deadline made inside the loop would pass every control.
- How a round shows it red:
  a control through `recover` with an exhausted budget and a settled journal that asserts the journal directory
  still exists (red today),
  or the sentence changed to say what happens.
- Read or reasoned:
  read (both functions and the order of the two calls).

#### M-2: three wires the release added are held by no control

- Settings of the sweep:
  `the_settings_the_binary_sweeps_with_are_the_route_s_and_the_shipped_constants`
  (`control_group_sweep_tests.rs:1318` to `1354`) asserts the systemctl,
  the slice,
  the clock window,
  `grace` and `bound`,
  and the last look.
  It does not assert `total`.
  `settings_of` (`control_group_sweep.rs:905` to `915`) sets `total: SWEEP_TOTAL_BOUND`;
  `Duration::MAX` or `Duration::ZERO` there leaves that control green,
  and every other control builds its own settings
  (`control_group_sweep_tests.rs:349`).
  It is the same hole the alpha.28 read called M-2,
  for the new constant.
- `pass_now` in the units pass,
  the run records and Podman:
  the only control that makes a step reach a removal is `tests/lean.rs:1127`,
  for trees.
  Putting `now_seconds()` back at `lean_run_steps.rs:123`,
  `:374` or `lean_run_records_glue.rs:58` leaves the whole suite
  green (nothing sets a step for those mechanisms;
  `lean_clock::install` has no caller).
  H-1 is what that hole let through for the toolchains.
- The recovery's one budget:
  see M-1.
- Mend:
  one assertion for `total`,
  and one control per consumer with `lean-clock` showing a step.
- Read or reasoned:
  read;
  the mutations were not run.

#### M-3: a ninth nested shadow start is stopped, with a repair that does not apply

- Where:
  `src/shadow_identity/arrival_stops.rs:127` to `145` (`chain_at_its_cap`),
  `:253` to `296`
  (`arrival_handed_on_at_its_cap`),
  `:307` to `400` (`arrival_line`),
  `src/shim.rs:275`,
  `src/shadow_identity/arrival_marker.rs:83` to `138` (`MAX_ARRIVAL_HOPS` 8,
  `THE_LONGEST_HONEST_CHAIN_MEASURED` 2).
- What a legitimate deep chain meets:
  the count now survives a hand-off through any process (`arrival_in_this_environment`,
  no longer `arrival_at_this_process`).
  Every shadow start under a running cargo (a build script,
  `cargo xtask`,
  a test that runs `cargo`) adds one to the count
  its environment inherited,
  so a process tree of nested cargo runs nine deep gets exit status 2.
  Before this release the count restarted at one for a process the marker was not meant for,
  so nesting was unbounded.
  The line it prints (`:398`) says the program "was started by ... as the real `cargo`" or that "a program in between handed
  it the marker",
  says "a shadow never starts a shadow",
  and tells the person to put the real `cargo` before the shadows on
  `PATH` or remove the program that leads back to a shadow.
  None of that applies to a legitimate nested build:
  there is no shadow in a loop,
  the number 8 is not printed,
  and there is no way to raise it.
- The measurement beside 8:
  `THE_LONGEST_HONEST_CHAIN_MEASURED` is 2,
  taken from `search-shadow` running its `egrep` name into `grep`
  (an exec hand-over between names).
  It is not a nested invocation,
  and `cargo` was not measured.
  The control for it (`shadow_identity_tests.rs:832`) is `const _: () = assert!(MAX_ARRIVAL_HOPS >= THE_LONGEST... * 4)`,
  a relation between two typed constants that no behaviour can break.
  `LQM` asks for a measurement or an owner decision beside the value;
  the sentence cites a run that is not this tool's shape and says plainly it is "not a measurement of a longer chain".
- Held by:
  `tests/never_start_another_shadow/the_arrival_marker.rs` runs a ring fixture and the two edges of the cap (lines 352 to
  372),
  so the rule itself is held;
  what is not held is that an honest nested chain below the cap runs.
- Read or reasoned:
  read;
  no nested build was run.

#### M-4: the spelling match scans a record that never shrinks, and its cost was not measured

- Where:
  `src/lean_mounts/absence.rs:475` to `504` (`not_mounted_at_or_above`,
  three `named_point` calls for every ancestor of every
  path asked about,
  a path that is there included,
  `:283` to `290`),
  `:584` to `597` (`named_point`,
  a scan of every name of the reading),
  `src/lean_mounts/one_folder_in_two_spellings.rs:76` to `148` (two lookups of a thread-local map,
  each cloning an
  `Option<PathBuf>`,
  for every pair whose bytes differ),
  and `src/lean_mounts/remembered_mount_points.rs:161` to `195` (a pass adds every directory the mount table shows and drops
  none).
- What goes wrong:
  before this release the matches were `names.contains(&folder)` and an `iter().any(==)`.
  Now every non-matching pair is a resolved-spelling lookup,
  and the record holds every mount point any pass ever saw,
  which on a machine that runs containers includes each overlay `merged` folder and each per-run tmpfs a pass met.
  The cost per question is ancestors times names times two allocating lookups,
  and a pass asks the question for every tree,
  every lead of every dependency-information file and every pin folder.
  The module doc says the file system "is asked only when they differ" and "asks nothing new"
  (`one_folder_in_two_spellings.rs:1` to `17`),
  which is true of system calls after the first and says nothing of the work.
  No measurement is cited anywhere:
  the README,
  the commit messages named in `git log` and the doc say none.
  `SLW` asks what a change adds over the baseline to be measured under pressure.
  A slower rule does not remove anything;
  it lets the pass judge fewer trees before its own deadline (5 h).
- How a round shows it red:
  a fixture with several thousand recorded mount points and a few thousand trees,
  timed against the alpha.28 binary with a
  same-binary control (`TVC`,
  `QNB`);
  a one-line mend is to look the resolved ancestors up in a set instead of resolving
  every name against every ancestor.
- Read or reasoned:
  read the code;
  the size of this account's record and the cost were not measured.

### Low

#### L-1: a reboot is told only by a smaller uptime, so a reboot followed by a longer uptime reads as a forward step

`src/lean_clock.rs:215` (`boot_now < before.uptime`).
If the last pass of the earlier boot began at uptime U1 and the first pass of the next boot begins at an uptime above U1
(a long pass that began early and was cut by the reboot,
a service that starts late),
the move is
`(time left in the old boot) + (time off) + U1`,
which reads as a step forward of that size.
The direction is keep,
so nothing is removed wrongly,
but one false line names a step that never happened and the step stays counted for the rest of that boot
(the later passes see the clocks agree).
Red:
`judge(Some(&record at uptime 100), wall + 2 * DAY, Some(5_000))` must not read a step when the record's boot is not the
current one,
and the record should carry the boot's own identity (`/proc/sys/kernel/random/boot_id`) so a reboot is told
by it,
not by a smaller number.
Reasoned,
not run.

#### L-2: the sweep's budget line names a cause it does not know, and a stop asked with almost nothing left prints its own warning

`src/control_group_sweep.rs:462` to `479` and `:518` to `523`.
The line says "because a stop it asked was not answered in time";
the budget is also spent by a slow listing (bounded at 5 s by `SWEEP_BOUND`) and by many answered stops (the slowest removal
measured was 307 ms),
so the cause can be neither.
A stop asked with `left` of a few milliseconds (`RETIRE_BOUND.min(left)`) is killed at that bound and prints
"may still be loaded" for a unit it gave no time.
The count it prints (`listed.len() - judged`) also counts units the sweep would have left anyway.
The recovery line has the same counting (`abandoned.len() - asked`,
`journal_abandoned_scope.rs:455` to `458`).
Harmless;
words only.
Red:
a control with a stand-in manager that answers each stop in 600 ms and twenty leftovers,
asserting the line does not say a
stop "was not answered in time";
and one with a first scope left that the step skips,
asserting the count names only scopes it
would have asked about.
Read (the code at the lines named);
not run.

#### L-3: the version gate types the manager's limit, asks once, and reads one spelling

- `OLR` says a limit someone else owns is read from its owner or learned from its refusal,
  never typed as a number.
  `FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE: u64 = 244`
  (`control_group_route_manager_version.rs:62`) is typed;
  the number is the manager's manual's own (verified:
  `systemd.scope.xml` line 123,
  `v244`),
  and the module's reason against learning it from the refusal is that the refusal would fail every command of the run
  (the module doc,
  lines 8 to 20).
  That is a reason,
  but it is not recorded as an exception to `OLR`.
- `a_manager_too_old_for_the_deadline` maps one failed ask to a refused route (`control_group_route_discovery.rs:690` to
  `695`,
  `:842`).
  The slice question next to it is asked again after a failed ask (issue 6619,
  `ask_where_the_slice_is`);
  the version question is not.
  A transient failure takes the weaker path (no scope,
  no deadline,
  no sweep) for that run.
  Nothing is removed or stopped;
  the run loses its limits for one call.
- `version_from_listing` (`:171`) takes the leading digits of `Version=`;
  a spelling that starts with a letter (a `v` before the number,
  as a build from a git tag may write) reads as no number and the
  route is refused with the manager's own answer quoted.
  Not shown here:
  this host's answer is `262.2-1-arch`.
  Reasoned.
- Held:
  the parse by `a_version_is_read_from_the_leading_whole_number`,
  the manager's own question by a stand-in `systemctl`,
  the refusal by a thread-local armed version through the whole discovery
  (`control_group_route_manager_version_tests.rs:165`,
  `:212`,
  `:245`,
  `:287`).
  The three halves are held separately;
  there is no control that runs a stand-in answering 243 through `detect_route`.
- Red:
  a stand-in `systemctl` answering `Version=v255.1` (or one failing once,
  then answering 262) driven through
  `detect_route`:
  today the first refuses the route with the answer quoted and the second takes the weaker path.
- Read the code and the controls;
  the `v` spelling and a distribution's `Version=` were not checked,
  and nothing was run.

#### L-4: the cited measurement of the clock tolerance does not reconcile

`src/lean_policy.rs:52` to `64` says seven readings twenty seconds apart between 20:41:21 and 21:14:11,
and "over the whole 1570 s";
20:41:21 to 21:14:11 is 1,970 s,
and seven readings twenty seconds apart span 120 s.
`doc/how-a-pass-tells-its-own-clock.md:68` to `71` says six readings between 20:41:21 and 20:43:01 (100 s).
No table is committed for either.
The value (60 s,
three thousand times the measured drift) is plausible;
the sentence beside it is not a record `LQM` can lean on.
Red:
a control that reads the committed table and recomputes the two drifts the sentence quotes (there is none to read).
Read (the two sentences and the arithmetic);
the measurement itself is not re-takeable here.

#### L-5: the README says an unreadable register keeps everything; the rule keeps nothing for it

README 2265 to 2266 ("a pass whose record,
register or table cannot be read keeps everything";
not changed by this release).
`absence_of_the_path` has an arm for the table (`absence.rs:346`) and for the record (`:386`) and none for the register:
`named_point(declared, ..)` is `None` for `NotRead` and the rule goes on.
The pass prints a note (`lean_mounts.rs:299` to `303`,
"so no line names a file system a register declares").
A machine without `/etc/fstab` therefore relies on the record alone.
Red:
`install(MountTable::from_parts(mounted_names, DeclaredMounts::NotRead(..), remembered_names))` with a stray folder under a
declared-only mount point must be `MaybeNotMounted` if the sentence is true,
and it is `Gone`.
Read;
not run.

#### L-6: the start-name root is checked by mode bits, not by owner

`src/shadow_identity/start_name_directory.rs:400` to `433` (`usable_root`) and the doc at `:382` to `391`
("a folder of this account that nothing else may write",
"a folder that is not this account's own is skipped").
It checks `is_dir` and `mode & 0o077 == 0` and never the owner.
A folder of that name made by another account with mode 0700 is accepted,
cannot be written by this account,
`make_start_folder` fails,
and the start goes unnamed (the older behaviour).
`root_folder` returns the first candidate that passes and does not try the next one when the folder it returned cannot hold a
start folder (`:336` to `380`).
No harm;
the sentence is stronger than the check.
Red:
a control that makes the root as another user cannot be done in a test;
a `statx`-owner check against
`/proc/self` would make the sentence true and is testable by a folder owned by root with mode 0700.
Read;
not run.

#### L-7: a citation that points outside the crate

`arrival_marker.rs:104` and `:130` cite `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`
as this package's record (`:112` and `:114` say "this package's `doc/`");
it is in `package/mpm-shadow/cli/doc/` only (checked with `git cat-file` at the tag).
The shared test `shadow_identity_tests.rs:936` reaches it with `include_str!("../../../mpm-shadow/cli/doc/...")`,
so this crate's control reads a sibling crate's file,
and the file the copies of the rule cite is not in three of the four
crates that carry them.
Red:
`tests/shadow_identity_copies.rs` could check that every doc path a shared file cites exists in each crate that carries
the file;
today it checks the bytes of the copies only.
Read (`git cat-file` at the tag and the two sentences);
not run.

#### L-8: tests that reach `pass_now` write the account's real `lean-clock`

`src/lean_age_pass_tests.rs:48`,
`:185` and `:262` call `sweep_and_cap(.., state, ..)` in the test process;
`sweep_and_cap` reads `crate::lean_clock::pass_now()` (`lean_run_steps.rs:123`),
which reads and writes
`state_directory()` from `XDG_STATE_HOME` or `HOME` (`lean_clock.rs:438` to `447`),
not the `state` handed in.
No test sets either variable.
`THR` says state-mutating verification uses disposable fixtures.
The content written is a true reading,
so nothing is corrupted,
but a test run updates the real record.
Nothing isolates it:
the crate's `mise.toml` tasks,
the repository's `.config/mise/conf.d/20-env.toml` and the `[env]` of
`.cargo/config.toml` set neither `HOME` nor `XDG_STATE_HOME` (read at the tag).
Red:
a control that runs the three tests with the real record made unreadable (a directory at the name) and asserts the pass
still passes,
or that `pass_now` takes the `state` its caller was given.
Read;
not run.

#### L-9: what a kill leaves of the clock record, and of a start's name folder

See the section "What a killed process leaves".
The one persistent leftover is `lean-clock.<pid>-<n>.new`,
which nothing removes,
plus the start-name folders that an exec
start always leaves until another shadow starts.
Red:
a control that kills a pass between the staging create and the rename (a failpoint,
as the crate uses elsewhere) and
asserts a later pass either removes the staging name or says it is there.
Read;
not run.

#### L-10: two README sentences that say a little more than the code

- "a chain of programs that keep handing the call on ... reaches no ninth shadow" (README 744):
  the count travels in the
  environment,
  so a program in between that clears it (`env --ignore-environment`,
  which this crate's own launcher uses
  at README 1191 to 1192,
  or a `sudo`) starts the count again.
  The same-name stop still ends a ring of one name.
- README 2874 to 2878 says a record "older than a boot" trusts the clock "and says nothing";
  `lean_clock.rs:215` to `233` prints a line when a step was being counted.
- Red:
  for the first,
  the ring fixture with `env --ignore-environment` between two shadows must end at the cap if the sentence
  is true;
  for the second,
  `a_machine_that_booted_since_the_last_pass_compares_nothing_and_forgets_the_step` already asserts
  the line,
  so the README is what is wrong.
- Read;
  not run.

#### L-11: the record of mount points is read, extended and written with no lock, so concurrent passes can drop a line

`src/lean_mounts/remembered_mount_points.rs:161` to `195`:
`read_apart`,
add,
`save_staged`.
Each write is an atomic rename (`NLK` is met for the file),
but two passes that read the same record,
each add a different
mount point and write,
leave the later writer's file,
which lacks the earlier one's line.
The doc says "nothing is ever dropped" (`:153` to `155`) and the README says a pass "drops none" (README 2861).
`run_lean` is the only caller,
and the service runs one pass at a time,
so the race needs a person's `lean run` beside a
service pass;
the window is milliseconds.
If the line lost is a file system seen once and then unmounted before another pass saw it,
the next pass reads its absence
as a deletion (`absence.rs:447`).
Red:
two threads of the test binary each calling `remember` with a different point against one record,
1,000 rounds,
asserting both points are in the file (red on a lost update).
Read;
not run.

#### L-12: README 2091 to 2096 still says nothing sees a clock step and that the answer is the owner's

`README.md:2091` to `2096` ("Idleness is read from the file times and the pass's own clock,
so a clock stepped weeks forward
puts every tree past its bar at once.
Nothing in the pass sees that,
and a persisted reference that a step is measured against
is the owner's decision and not this reader's,
which is why it is stated here and not fixed").
This release adds that persisted reference (`lean-clock`) and says so at README 2754 to 2766 and 2866 to 2880;
the older paragraph was not changed and now contradicts them,
and it attributes a decision to the owner that this read could
not find recorded (I did not read `doc/decision/` for it).
Red:
a control that greps the README for the phrase "Nothing in the pass sees that" next to a `lean_clock` module (a words
control the crate does have the pattern for,
`shadow_identity_tests.rs:923`).
Read;
not run.

## The earlier read's findings, one by one

The earlier read is `doc/second-pass-read-of-0.1.5-alpha.28-of-2026-11-30.md`.

- M-1,
  the sweep read a unit's age on `/proc/uptime`:
  mended.
  Commit `e71022bbaa` (reads `CLOCK_MONOTONIC` with `rustix::time::clock_gettime`,
  `control_group_sweep.rs:767` to `785`),
  control `cd56ef3f65` (`control_group_sweep_tests.rs:1039`:
  the test binary is started again inside a user and time
  namespace whose boot clock stands 30 s ahead of its monotonic clock,
  the production reading leaves a unit one second old,
  and the `/proc/uptime` arm stops it,
  which proves the fixture).
  It can go red:
  with `/proc/uptime` back in `monotonic_now`,
  the production arm reads 31 s and stops the unit.
  Held at the reading;
  the wire from `settings_of` to `monotonic_now` is held by the window assertion at `:1340`.
- M-2,
  nothing held the line from a call's bound to the scope's deadline:
  mended.
  Commit `c039c933d0`:
  `a_call_whose_bound_is_a_whole_number_of_seconds_carries_it_to_its_scope`
  (`bound_and_error_tests.rs`,
  new region) runs `output_within` against a recording `systemd-run` and reads
  `--property=RuntimeMaxSec=` off the arguments.
  It would go red with `Duration::MAX` at `bounded_run.rs:474`.
- M-3,
  the lean pass removes in fault states its README names as not closed:
  four of the five states are mended (the spelling for a link to the mount point itself,
  `4eca1528f3`;
  the dangling link,
  same commit;
  the base whose own folder is absent,
  `bad51ba6dd`;
  the wall clock stepped forward,
  `63af7df64c`,
  with H-1,
  H-3 and H-4 here as the holes left in it).
  The fifth is the owner's question and is what it was (see "The one state left with the owner").
  A link to a folder below a mount point is H-2 here.
- L-1,
  the sweep stops any `cargo-shadow-*.scope`:
  stands as the limit the earlier round recorded (README 1685 to 1700,
  `control_group_sweep.rs` module doc);
  two controls hold the sentences (`a_unit_of_this_shape_is_stopped_whatever_made_it`,
  `a_unit_of_this_shape_in_another_slice_is_listed_and_left`).
  The suite's own plants still carry the glob's shape,
  so a concurrent real run can stop one of them first;
  the README states it.
- L-2,
  the held-a-process arm's wording:
  mended,
  `63975638dc` (`HELD_A_PROCESS`,
  `control_group_sweep.rs:319`,
  "does not claim whose run left the unit").
- L-3,
  no total bound on the sweep or the recovery:
  mended in code (`148f52fb56`,
  `b419578934`:
  `SWEEP_TOTAL_BOUND` and `ABANDONED_SCOPE_TOTAL_BOUND`,
  10 s each,
  with a measurement beside each);
  the recovery's sentence about the journal is false (M-1 here),
  and the sweep's wire has no assertion (M-2 here).
- L-4,
  branches no control reached:
  mended (`63975638dc`,
  `a52d58c514`,
  `a859907a63`).
  I read the new recovery controls (launcher alive,
  launcher that cannot be told,
  unreadable `groups` file,
  the order of the
  gate) and the sweep's (refusal line,
  no peak,
  stamp the clock cannot place,
  last look,
  production settings,
  parse order);
  each is a real call of the step.
  The "any launcher counts as gone" mutant now fails `a_scope_whose_launcher_is_recorded_alive_is_not_stopped` and its
  sibling.
- L-5,
  words that said more than the code:
  mended (`d0c380001f`):
  I checked `five seconds ... a scope` (README 1161),
  the ratio containment (1876 to 1880),
  the
  residual-risk paragraph against `scope.c` (verified above),
  the launcher line in `control_group.rs`,
  the stall ceiling in
  `bound_and_error.rs`,
  the 20.56 ms median in `SWEEP_GRACE`'s doc,
  and the peak-less unit (README 1780 to 1787).
  The citation of a non-existent test file is gone.
- L-6,
  the marker rule's text:
  mended (`5d01fd64c9`);
  the module doc of `arrival_marker.rs` now names the two kinds of reader,
  and all three
  tail-cutting releases it names (mpm-shadow alpha.30,
  pnpm-shadow alpha.3,
  search-shadow alpha.3) are older than the by-name
  releases that exist at the time of this read
  (`monochromatic-mpm-shadow-v0.2.7-alpha.32` 09:24:02Z,
  `search-shadow-v0.2.3-alpha.4` 09:29:35Z,
  `pnpm-shadow-v0.1.3-alpha.4` 09:34:46Z,
  each carrying `arrival_in_this_environment`);
  they were cut after this tag (09:18:26Z),
  so the "installed set" sentence in the doc was true at the cut and is stale now.
- L-7,
  no manager-version gate:
  mended in code (`6f2096f8a3`,
  `control_group_route_manager_version.rs`);
  see L-3 here for what is left.

## The lean pass: every state, what the code does

"Removes wrongly" below means:
removes what a person would keep.
The mechanisms are the six of README "Keeping the build folders lean":
run records,
toolchains,
Podman,
idle trees,
the older-compiler sweep and the size caps with the age rule (units),
and the trash.
I read the age and absence logic of every one of them for this release's change;
I did not read the whole removal path of the trees,
units,
records and Podman passes (see "Not verified").

### The mount rule for a path (`src/lean_mounts/absence.rs:265` to `448`)

- The entry is there:
  `Present`,
  unless a folder at or above it is a recorded or declared mount point nothing is mounted at (`:283` to `290`):
  `MaybeNotMounted`.
  Keeps.
- The nearest existing entry is a link to nothing,
  an unlistable target,
  or not a directory (`:303` to `314`):
  `ALinkLeadsNowhere`,
  keeps.
  Reached only when the lstat of the full path answers `NotFound` (`lean_identity.rs:92`):
  a regular file in the way answers `ENOTDIR`,
  a loop `ELOOP`,
  a denied target `EACCES`,
  none of which is `NotFound`,
  so those read as `Present` and keep.
  (The sentence "is a symbolic link that leads nowhere" is therefore accurate where it is printed.)
  No existing entry at all,
  which happens only for a relative path:
  `Gone` (`:312`).
- A mount point named by a register or the record lies between the path and the nearest folder,
  and nothing is mounted
  there (`:325` to `337`):
  keeps.
- The mount table cannot be read (`:346`):
  keeps.
- The nearest folder is a mount point of the table (`:361`):
  `Gone`,
  which is right:
  the file system is there.
- A register names the nearest folder (`:372`):
  keeps.
- The record cannot be read (`:386`):
  keeps.
- The record names the nearest folder (`:402`):
  keeps.
- A recorded or declared,
  unmounted mount point stands above the nearest folder (`:419` to `433`):
  keeps.
- The nearest folder is empty (`:441`):
  keeps.
- Otherwise (`:447`):
  `Gone`.
  That is the owner's open state (below),
  and it is also what H-2 and the bind mount reach.

A recorded line is matched by folder,
through the links of the spelled ancestors (`absence.rs:584` to `597`).
A link to the mount point itself:
keeps.
A link to a folder below it:
`Gone` (H-2).
A bind mount spelled another way:
not matched (README 2243 to 2245);
`Gone` when the folder holds entries.
A register that cannot be read:
no arm (L-5).

### The base and the pins (`absence.rs:526` to `567`, `pin_sources.rs:296` to `362`)

- The mount table cannot be read:
  every dated nightly kept.
- The base,
  or a folder above it,
  is a recorded or declared mount point nothing is mounted at:
  kept,
  one line names it.
- The base's own folder is not there (`missing`,
  `NotFound` only):
  kept,
  one line names the base
  (`TheFolderIsNotThere`,
  `absence.rs:554` to `559`).
  A base on a path that answers `EACCES` or `EIO` is not "missing" and falls to the pin reading,
  whose unreadable files keep.
- The record cannot be read:
  kept.
- Nothing names it,
  and the base is there:
  judged by its ledgers.
  A base reached through a link to a folder below a recorded mount point:
  judged by its ledgers although its file system may be
  away (H-2).

### The clock (`src/lean_clock.rs:166` to `296`)

- A first pass,
  a missing record,
  a record of another kind or unreadable (H-4):
  trusts the wall clock.
- A boot clock smaller than the record's:
  trusts the wall clock,
  forgets any step,
  says so when there was one.
- Wall moved forward by more than 60 s beyond the boot clock:
  the step is added and subtracted from every age that reads
  `pass_now()`:
  trees,
  units (age rule,
  older-compiler sweep,
  size caps),
  run records,
  Podman.
  Not the dated nightlies (H-1).
- Wall moved back by more than 60 s:
  the whole step is forgotten (H-3).
- The clocks agree:
  the step stays counted.
- The boot clock cannot be read:
  the step is kept,
  no new step is found.
- No state directory:
  trusts the wall clock and says so.
- A step across a reboot,
  or a step before the first record:
  not told apart (README 2767 to 2772 states it).

A consumer given a `now` earlier than a file's own time keeps it:
`idle <= needed` (`tree_qualification.rs:256`),
`now.saturating_sub(later) > bar` (`lean_age_plan.rs:239`),
`now - modified <= grace` (`lean_rustup_toolchains.rs:375`).

### The mechanisms

- Idle trees:
  absence rule above,
  idle bars against `pass_now()`.
  Wrong removals left:
  H-2,
  the owner's state,
  the unrecorded mount point that is gone with its dataset,
  a record older than the mount point,
  and a clock step the record cannot tell (reboot,
  first pass,
  H-4,
  H-3).
- Units (age rule,
  older-compiler sweep,
  caps):
  bars against `pass_now()`;
  the two-day bar is the one a step reaches first.
  Wrong removals left:
  H-3 and H-4 states,
  and a step across a reboot or before the first record.
- Run records (`lean_run_records.rs:326`,
  `now - record.modified`):
  `pass_now()`;
  same clock states.
- Podman (`lean_run_steps.rs:374`):
  `pass_now()`;
  same clock states.
- Toolchains:
  raw wall clock for the grace (H-1);
  pins by the absence rule (H-2 for a link base).
- Trash (`lean_removal/trash_sweep.rs:223`):
  no age;
  deletes entries whose names are a claim's three-number shape and leaves
  the rest.
  No wrong removal found;
  unchanged by this release.

### The one state left with the owner

An absence under a folder that holds entries and that no reading names:
`absence.rs:447` returns `Absence::Gone`,
and the tree whose workspace lies under it goes at the seven-day bar.
The record closes it for any mount point a pass saw mounted.
`lean_mounts_tests.rs` has a control that a plain folder holding entries,
reached through a link,
is `Gone`
(`a_folder_that_is_no_mount_point_and_holds_entries_is_still_gone_through_a_link`),
so the code and the question agree.
Today,
on this account,
the answer to the question depends on whether `lean-mount-points` names the dataset;
I did not read it.

## The sweep and the recovery: every state, what the code does

The sweep (`control_group_sweep.rs:442` to `530`;
one listing,
then each unit):

- The manager cannot be asked or answers a failure (`:449` to `458`):
  nothing stopped,
  one warning.
- A unit not of the glob:
  never listed (`SCOPE_GLOB`,
  `:309`).
- A listed unit whose directory is not in this run's slice,
  or whose `populated` line cannot be read (`:487` to `490`):
  left,
  silent.
- A unit whose group holds a member (`:491`):
  left.
- `pids.peak` cannot be read (`:496` to `499`):
  left,
  silent.
- `peak` above 0 and the group empty (`:502` to `504`):
  stopped at once,
  after one more `populated` read (`:514` to `517`).
  This includes a run that has just ended (the line does not claim whose it was,
  `:319`),
  and a unit of this name another tool
  made;
  both are named limits.
- `peak` 0,
  the unit not `active` (starting,
  activating,
  deactivating,
  failed):
  left (`:700` to `702`).
  The premise is verified:
  a scope enters `active` only after the processes are attached (`scope.c:399`,
  `:412`).
- `peak` 0,
  `active`,
  the stamp missing or later than the reading:
  left (`:705`).
- `peak` 0,
  `active`,
  younger than 10 s on `CLOCK_MONOTONIC`:
  left;
  older:
  stopped (`:706` to `713`).
  The clock is the one the manager stamps on;
  the suspend arm is held (M-1 of the earlier read,
  mended).
- The budget (`:462` to `479`):
  after 10 s of the whole step the rest are left,
  one line (L-2).
- A stop answered `5`:
  nothing printed;
  a refusal or a timeout:
  one warning naming the command.

No state of the sweep stops a unit with a member,
a unit of another account (the manager is `--user`),
or a unit of another
slice.
The states where a person may not expect a stop are the two named limits above.

The recovery (`journal_abandoned_scope.rs:421` to `505`):

- Open journal with a launcher recorded gone,
  a scope directory present,
  `populated 0`,
  a name of the shape
  `cargo-shadow-<token>.scope`:
  one stop,
  bounded at 5 s or what the 10 s budget leaves (`:438` to `472`).
- Launcher alive,
  unknown or missing,
  directory gone,
  another view,
  another kind of unit,
  a member,
  an unreadable `groups`
  file:
  nothing asked (held by controls).
- The budget gone:
  the rest are not asked and the journal goes anyway (M-1).
- The stop waits behind every open journal of the workspace being cleared (`journal_recover.rs:345` to `349`,
  held by `no_scope_is_stopped_while_any_open_journal_of_the_workspace_holds_a_writer`).

## Controls that cannot fail

- M-2 here:
  `total` in the production settings,
  `pass_now` for the units pass,
  records and Podman,
  and the recovery's one
  deadline.
- `const _: () = assert!(MAX_ARRIVAL_HOPS >= THE_LONGEST_HONEST_CHAIN_MEASURED * 4)` (`shadow_identity_tests.rs:832`):
  two typed constants;
  no behaviour can turn it red.
- The retire-warning control now imports the printer's own constants (`bounded_run_retire_tests.rs`,
  the new `use`):
  it holds which of the four answers the step printed and that the line starts where the printer starts it,
  and it cannot hold a change in the words,
  because both sides are one constant.
  That is a choice (the commit says so),
  recorded here as what the control can and cannot show.
- `the_age_of_a_unit_is_read_on_the_clock_this_machine_reports` (`control_group_sweep_tests.rs:723`) alone would pass with
  `/proc/uptime` on a host that never suspended;
  the time-namespace control beside it is what makes the clock held,
  and it needs `unshare --user --time`
  (it panics with a not-run line where the host refuses,
  so it cannot pass silently).
- The link controls of `lean_mounts_tests.rs` all link to the mount point (H-2).
- Not found to be a control that cannot fail:
  `a_call_whose_bound_is_a_whole_number_of_seconds_carries_it_to_its_scope`,
  the clock control of the sweep,
  the lean-clock `judge` controls at their own boundary
  (`the_move_the_two_clocks_may_differ_by_is_no_step` states both sides of the 60 s edge),
  and `tests/lean.rs:1127` (red if the step is not subtracted,
  because the tree is 8 days idle against a 7-day bar).

## Limits and waits

- `SWEEP_TOTAL_BOUND` (10 s) and `ABANDONED_SCOPE_TOTAL_BOUND` (10 s):
  each cites a measurement (the question 4.4 to 18.8
  ms,
  a removal 0.7 to 307 ms;
  a stop's 3.8 ms median) and the owner's 5 s;
  `LQM` is met.
  Neither wait is unbounded.
  A killed stop request is reaped within `KILL_REAP_GRACE` (100 ms),
  so a step can exceed its budget by that.
- `CLOCK_STEP_TOLERANCE_SECONDS` (60 s):
  a measurement is cited,
  and it does not reconcile (L-4).
  The drift it protects against is between two passes,
  hours apart,
  and the measurement spans 100 s and one 1,570 s reading.
- The spelling match (`one_folder_in_two_spellings.rs`):
  no limit,
  no measurement,
  an unbounded per-process cache and a
  per-question scan of a record that only grows (M-4).
- `MAX_ARRIVAL_HOPS` (8):
  the figure rests on a run that is not this tool's shape (M-3).
- `FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE` (244):
  verified against the manual,
  typed (L-3,
  `OLR`).
- `START_FOLDER_ATTEMPTS` (100),
  `ABANDONED_AFTER` (60 s,
  a live folder's life measured at 24 µs),
  `ABANDONED_REMOVED_PER_START` (4):
  each has a sentence;
  none a table.
  The sweep lists the whole root every start (`start_name_directory.rs:477`),
  so its cost grows with the folders left by exec
  starts in the last minute;
  the README says "measured (see README)" and the measurement is in the search-shadow crate's doc,
  which I did not read.
- No unbounded wait was added:
  the version question runs under `settings.discovery_bound`
  (`control_group_route_manager_version.rs:80`),
  the sweep and the recovery under their budgets.

## The hop rule

What the release does:
the count of starts is read from the environment whoever the marker names (`arrival_in_this_environment`),
so a program the starter ran that runs this shadow as a child of its own is stopped at the eighth start.
The ring it was made for (62 starts until the scope refused a process,
README 727 to 735) is held end to end by the ring
fixture in `tests/never_start_another_shadow/the_arrival_marker.rs`.
Other three shadows' latest tags (mpm alpha.32,
pnpm alpha.4,
search alpha.4) carry the same reader;
the earlier releases of those three (and `cargo-shadow` alpha.28) reset the count at a process the marker is not meant for,
so a ring through one of them has no cap beyond the same-name stop.

What a legitimate deep chain meets:
M-3.
Whether the line tells a person what to do:
it tells them to repair `PATH`,
which fixes a ring and no nesting.
It does not say the count,
the cap,
or that the chain is legitimate if nested.

## What a killed process leaves

- `lean-clock` (`lean_progress.rs:362` to `387`,
  `:432` to `442`):
  the record is created under `lean-clock.<pid>-<n>.new` (`O_CREAT | O_EXCL`) and renamed over the record.
  A kill before the create leaves the old record;
  between the create and the rename leaves the old record and a
  `lean-clock.<pid>-<n>.new` file that nothing ever removes (the README says so for the progress record's name:
  "neither opened nor removed");
  after the rename leaves the new one.
  The next pass reads the old record and compares against a moment further back,
  which only makes `moved` larger when the
  clocks agree (they do) and so is the same answer.
  There is no `fsync` before the rename:
  after a power loss the record may be empty,
  which reads as a first pass (H-4 direction).
- The start-name folders (`start_name_directory.rs`):
  a start makes `monochromatic-shadow-start-names-<uid>/start-<pid>-<n>/<tool>`,
  a link to `/proc/self/fd/<n>`.
  A kill between the folder and the link leaves an empty folder;
  after the link and before the exec,
  a folder and a dangling
  link;
  an `exec` start leaves its folder always (the process is replaced and cannot remove it).
  The next start's `sweep_abandoned` removes up to four folders whose own time is a minute older than the wall clock,
  so they stay until another shadow starts.
  The age is the wall clock's (`SystemTime::now`):
  a clock stepped forward makes every folder look abandoned,
  including the
  folder of a start between its link and its exec (a window of tens of microseconds),
  whose exec would then fail.
  Reasoned;
  the window is narrow.
- The sweep and the recovery write no file.
  A kill during a stop leaves the manager to finish it (the request has been sent) or not (before the spawn);
  the unit remains for the next sweep or the deadline.

## Words against code: the sentences this release changed

Checked and true at the tag:
README 51 to 80 (the name a started program shows,
against `vet` and `command` in `real_binary.rs` and
`vetted_program.rs` and `start_name_directory.rs`;
the kernel's `comm` behaviour it cites was not re-checked),
the four-state description of the arrival stop and the count that travels (against `arrival_stops.rs`),
the version gate paragraph (against the sources fetched),
the sweep bullet's arms,
bounds,
lines and the `pids.peak` sentence,
the `CLOCK_MONOTONIC` and `/proc/uptime` sentences (against the man pages as quoted),
the base-is-kept sentence and its cost (README 2285 to 2292),
the removal of the bind-mount-or-link wording (README 2243).

Not true or not as stated:
H-1 (README 2764),
H-2 (README 2248 to 2251),
M-1 (README 1164 to 1166),
H-4 (README 2874 to 2878),
L-5,
L-10,
L-12 (README 2091 to 2096).
The "journals ... are left open" sentence is in a printed line too (`journal_abandoned_scope.rs:455`),
and so is the "every age" sentence of the clock (`lean_clock.rs:254`).

## The bar's last clause

The clause:
"its read names no wrong removal in any state,
fault states included."
I judge this clause only;
I did not install anything,
run a dry run,
or read the installed binary.

This release still makes a wrong removal in these states,
state by state:

- Wall clock stepped forward by more than what is left of a dated nightly's seven days,
  nightly unpinned and unused:
  removes (H-1).
- Wall clock stepped forward with a record from the same boot:
  trees,
  units,
  run records and Podman are kept for the step
  (held for trees,
  `tests/lean.rs:1127`;
  the other three held by no control,
  M-2).
- Wall clock put back by less than the step counted:
  removes on the remaining step (H-3).
- Wall clock stepped forward across a reboot,
  before the first record,
  with no state directory,
  or with an unreadable record:
  removes (README 2767 to 2772 for the first three;
  H-4 for the fourth).
- A path reached through a link to a folder below a recorded mount point,
  file system away,
  stray folder with entries at the
  target:
  removes trees and retires nightlies (H-2).
- A path reached through a bind mount spelled another way:
  removes when the folder holds entries (README 2243 to 2245).
- A mount point no pass saw mounted,
  whose folder holds entries or went with its dataset:
  removes (README 2239 to 2247;
  `absence.rs:447`).
  A record written before the mount point existed:
  removes.
- A folder that holds entries and that no reading names (the owner's open question):
  removes,
  `absence.rs:447`.
- A file system seen mounted by one pass,
  whose line a concurrent pass's write dropped,
  then unmounted before another pass saw
  it:
  removes (L-11;
  narrow).

It keeps,
in these states:
a mounted file system that is mounted (removes rightly),
a bare or stray-holding recorded mount point,
a recorded mount point
below an unlisted folder,
a link to the recorded mount point itself,
a link that leads nowhere,
a build base whose own folder
is absent,
an unreadable table or record or `/proc/uptime`,
and an empty unnamed folder.

The sweep and the recovery stop no unit I could show was not abandoned by the kernel's own files and the manager's own state,
in any state I constructed.

The last clause is not met.
The bar's other two parts (installed,
a dry run that lists neither tree) are not in this read.

## Not verified

Not judged (a mechanism or a file I did not read,
so no word of mine about it is "met"):

- The removal paths of the idle trees,
  the units pass,
  the run records and Podman beyond their age and absence logic
  (`lean_idle_trees.rs` and its folder except `tree_qualification.rs`,
  `lean_build_trees*`,
  `lean_unit_removal.rs`,
  `lean_size_caps.rs`,
  `lean_sweep_plan.rs`,
  `lean_run_records.rs` except its age line,
  `lean_podman_cleanup*`),
  and the pin readers beyond their absence guards.
- Source of the shared start-name rule beyond its diff,
  and every test file other than those named in "What was read":
  `shadow_identity_tests.rs` (read from line 815 only),
  `the_arrival_marker.rs` (read from line 340 only),
  `bounded_run_retire_tests.rs` beyond its diff,
  `real_binary_tests.rs`,
  `round_sixteen_tests.rs`,
  `containment_record_tests.rs`,
  `tests/shim.rs`,
  `control_group_route_discovery_asking_again_tests.rs`,
  and `control_group_sweep_tests.rs` outside the controls named.
- The README outside the diff and these ranges:
  1030 to 1390,
  1722 to 1915,
  1948 to 2330,
  2388 to 2990.
  The `doc/` files other than the four named whole in "What was read" (the pin-reading,
  journal,
  route-question,
  scope-deadline,
  listing-order and cleanup-by-age documents,
  and the sweep's and release's older findings file),
  the `.tsv` tables (heads only),
  and
  `second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` outside its headings and its alpha.27 and alpha.28 sections.
  The brief asked for the README and `doc/` whole;
  this read is not that.

Not run,
so every effect below is reasoned from code I read:

- Nothing was run:
  no build,
  test,
  dry run,
  installed binary,
  `systemctl`,
  `systemd-run`.
  H-1 to H-4 and M-1 to M-4 are reasoned from code,
  with no fixture built or red run seen.
- Whether `lean-mount-points` on this account names the build dataset,
  how large it is,
  and so what the owner's open state and
  M-4 do on this machine.
- What a manager of 244 or later does with a property it refuses for another reason than its version (the gate does not cover
  it),
  and the format of `systemctl show --property=Version` on other distributions (L-3).
- Whether cargo canonicalises the paths a dependency-information file lists (the carrier of H-2 besides the base).
- That `systemd-run --scope` with the arg0 now set to `cargo` by `command_by_path` (`real_binary.rs`) behaves as before under
  the scope launcher;
  I read the change and did not read how the runner turns a `Command` into the launcher's arguments.
  Since 2026-12-10 `command_by_path` is gone (issue 6761):
  `src/cargo_run.rs` builds the command from `Vetted::spelled` and sets `arg0` with the same trait.
- `doc/decision/` and the handover files (the bar's words are quoted from the earlier read,
  not re-read),
  and whether the owner
  decided the persisted clock reference that README 2091 to 2096 says is the owner's.
- The kernel's naming of a process by the last segment of its start path (README 51 to 80),
  taken from the cited source.

## Side effects of the read

- `/home/user/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.29-2026-12-01/` (mode 700) holds `keep/review.md`,
  `new/` and `old/` (exports of the crate at the two tags),
  `src.diff` and `readme.diff`,
  and `systemd-source/` (four files of systemd's source and manual fetched with `gh api`,
  nothing posted).
- Read-only `git` verbs and `gh api` reads of the public `systemd/systemd` repository only.
  No environment was printed;
  `~/.bashrc`,
  `~/.pi/agent/`,
  `~/.cargo` and `.env.local.json` were not read.
