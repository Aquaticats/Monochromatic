# The ZFS add, sweep and holder-scan guest arms' waits carry a bound, and their 74 lines leave the ledger

Status:
unapproved and non-final.
Only the owner declares completion.
This page is one Pi run's report of 2026-12-08,
in the worktree
`~/Monochromatic/.claude/worktrees/pi-git-policy-cli-no-wait-in-the-binary-zfs-add-sweep-and-holder-scan-arms-is-given-no-bound`,
on the branch `test/git-policy-cli-no-wait-in-the-binary-zfs-add-sweep-and-holder-scan-arms-is-given-no-bound`.
The round is round 12 of the crate split,
paying debt ledger item 7 for the six ZFS guest files it names.
The round was run twice:
once before the ledger was cut into one file for each round that pays it,
which the sections down to "The machine,
and that nothing of this round is left" report,
and once after the cut merged,
which the section "The resume of 2026-12-08" at the end reports.

The tip this page ends on is `5492d9d2`,
the merge whose second parent is `origin/main`'s `562f4f6c10`,
and `git merge-base --is-ancestor` holds for `b965895670`,
the cut,
and for `c1d16c93bf`,
the re-export removal,
so the tip carries both.
The cut file this round deleted is
`src/source_guard/test_waits_not_yet_bounded/binary_zfs_add_sweep_and_holder_scan_arms.txt`,
which held 74 entries,
and 74 is the number of minus entry lines
`git diff 069fe760d839 19bcb6351a -- src/source_guard/test_waits_not_yet_bounded.txt` names.
No line outside a test source is added or removed by this round:
every file it changes is a test source,
a ledger of test sites,
or this page.

The last run of this round changed this page and nothing else,
so `git diff --name-only 5492d9d2f5 HEAD` names this page's path alone,
and `git merge-tree --write-tree origin/main HEAD` exits `0`:
the six runs of `5492d9d2f5` stand,
and no `main` was merged,
no cargo command ran and no machine was rented in that run.

## The state at the base, and where it differs from the brief

The base is `main` at `92e94dcd93`,
the merge of the round that gave three files one row each,
committed `2026-12-08T05:36:18-05:00`.
That is `origin/main` at the round's start and the first merge this round made.

The guard reads the ledger as one file:
`include_str!("test_waits_not_yet_bounded.txt")` stands at
`package/git-policy/cli/src/source_guard/every_test_wait_is_bounded_tests.rs:115`,
and its `LEDGER` constant at `package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt:100`.
The ledger is not cut into one file for each source folder at this base:
the round that cuts it has not merged,
so this round edits the one file,
as the coordinating session's note of 2026-12-08 directs.

`grep -c -v -E '^(#|$)' package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt` answers `771`,
which is the brief's count,
over `784` lines of file.

Of those entries,
the 74 this round pays are counted by
`grep -c -F '<file> |' package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt`:

- `binary/binary_zfs_add_guest_tests.rs`:
  22
- `binary/binary_zfs_step_22_measurement_guest_tests.rs`:
  15
- `binary/binary_zfs_add_grants_guest_tests.rs`:
  10
- `binary/binary_zfs_holder_scan_guest_tests.rs`:
  10
- `binary/binary_zfs_sweep_guest_tests.rs`:
  10
- `binary/binary_zfs_step9_m_arms_tests.rs`:
  7

The sum is 74,
which is the brief's figure.

The split command's line for round 12,
printed by `mise run //package/git-policy/cli:split:left` in a capped scope
(log `split-left-at-base-8bbe1cb168.log`,
then again at `92e94dcd93`),
reads whole:

```text
round 12 split-test-waits-<folder>: not done (read 4779 files; 771 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt)
```

Where the base differs from the brief:
the brief measured `4758` files and this base reads `4779`.
The count of waits,
`771`,
is the brief's.
The line also names the one ledger file rather than a per-folder one,
which is the split not having landed.

### Where the mover's own placement reader puts these six files

`package/git-policy/cli/bin/native-source-folder-placement.ts` is the reader,
asked through a probe that imports its `placeSourceFiles`,
`readPlacementData`,
`readDecidedRows`,
`readSourceFiles` and `readPathDeclarations` with
`package/git-policy/cli/bin/native-source-layout.ts`'s `readSourceLayout`,
over the folder `native/binary`.
Over the whole folder it placed 71 files and refused 196,
and it refuses all six of this round's files,
each with this sentence:

```text
'native/binary/binary_zfs_holder_scan_guest_tests.rs' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/
```

Five of the six are refused because their subject `native/binary/binary_tests.rs` has no placement,
and `binary_zfs_add_grants_guest_tests.rs` because its subject is `native/binary/binary_zfs_add_guest_tests.rs`,
which is itself refused.
The refusal is the folder's and not these files':
no file of `native/binary` is placed,
because round 7 of the split has not run and no row of the planning data names `binary_tests`.
Nothing places these six in a lifted library,
and the data does place the test target in the program:
`doc/planning/cli-git-source-layout-groups.json`'s `target_test_only_modules.binary_tests` is `cli`.
So the six stand in the program crate,
they are this round's,
and no file of this round is left for a lift.

## The control: the ledger loses its 74 lines before any site is paid

Commit `74f29e0b07` deletes the 74 lines and nothing else:
one file,
74 deletions,
the ledger keeping its header and its other 697 entries.
Nothing is restored from it later,
because the sites stood unbounded under it,
so the guard had to name each one until the last was paid.

The guard's red for exactly that commit,
with the working tree at the commit and nothing else changed
(`git diff HEAD` empty before the run),
is kept as `guard-red-control-nothing-else-changed-at-74f29e0b07.log`:

```text
Summary [   4.895s] 17 tests run: 16 passed, 1 failed, 12629 skipped
FAIL [   4.866s] (17/17) monochromatic-git-policy-cli source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded
```

The run exits `100`.
Its first finding,
quoted whole:

```text
binary/binary_zfs_add_grants_guest_tests.rs:950: `.output(` in `doctor_as_the_account` is an unbounded wait the ledger does not name: the ledger names 0 of the 1 waits of that call that function holds; give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing
```

The count of findings is 58,
and together they name 74 sites.
The guard prints one finding for each place it counts
(the file,
the function and the call),
and a function that waits several times with the same call is one place:
summing the `names 0 of the N waits` figures of the 58 findings gives 74,
which is the number of deleted lines.
By file the findings are `binary_zfs_add_grants_guest_tests.rs` 9,
`binary_zfs_add_guest_tests.rs` 17,
`binary_zfs_holder_scan_guest_tests.rs` 10,
`binary_zfs_step_22_measurement_guest_tests.rs` 8,
`binary_zfs_step9_m_arms_tests.rs` 6
and `binary_zfs_sweep_guest_tests.rs` 8.

A first attempt at this log,
`guard-red-with-the-sweep-and-holder-scan-edits-in-the-tree-at-74f29e0b07.log`,
was taken while three of the six files already carried this round's edits.
It reads 53 findings naming 69 sites,
and it is kept because a failed run keeps its whole output under a name of its own.
It is not the control;
the run above is.

## What each site took, and where its bound comes from

Every one of the six files declares the ceiling once,
as `COMMAND_CEILING`,
and every site in that file is given it by name,
so no site types a number of its own:

```text
const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;
```

The value's source is `package/git-policy/cli/src/binary/binary_supervisor_limits.rs:28`,
where `SHARED_BACKSTOP_SECONDS` is `"600"`,
its own doc reading "ten minutes,
which only a command that is both not idle and not burning the processor ever reaches",
and `:60`,
where `SHARED: Limits` carries that figure as its `backstop`.
It is the same figure `TIME_BOUND_SECONDS` and `NATIVE_GIT_BOUND_SECONDS` carry
(`binary_support_program_names_and_time_bound.rs:69` and `:93`),
and the clock the supervisor's own `timeout` line gives a wrapped command.
What the ceiling gives up is stated in each constant's comment:
the supervisor's progress window,
so a command that is alive and making no progress spends the whole clock before the arm fails,
which is a failure at a named ceiling and never a hang.

A child one of these arms starts itself and reads after doing other work goes to
`wait_under_bound` (`package/git-policy/cli/src/binary/binary_support_observation_bound.rs:158`)
with `LineBound { kept: COMMAND_CEILING, stated: None }` and `None` for the group.
That is the crate's own bounded wait for a child a caller started:
it drains both pipes on threads of its own and answers the status and both streams.
Its answer is read with `Answer::refuse_a_second_ending`,
so an arm that reached the ceiling,
or one whose pipe a program outlived,
fails by name rather than passing a short answer off as a status.
Each file that needs it has one `output_of_the_started_child` helper doing that reading once.

### `binary_zfs_add_guest_tests.rs`: 22 sites

- `openzfs`,
  `.output(`:
  `output_of_within_bound`
- `Fixture::git`,
  `.output(`:
  `output_of_within_bound`
- `run_add`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `mount_when_the_clone_appears`,
  `.output(`:
  `output_of_within_bound`
- `clear_the_slot`,
  `.status(` twice:
  `output_of_within_bound`
- `clear_one_slot`,
  `.status(`:
  `output_of_within_bound`
- `unmount`,
  `.output(`:
  `output_of_within_bound`
- `load_the_module`,
  `.output(` twice:
  `output_of_within_bound`
- `make_the_checkout_private`,
  `.output(`:
  `output_of_within_bound`
  (renamed to `make_the_checkout_shared` on 2026-12-20)
- `unmount_below_the_checkout`,
  `.output(`:
  `output_of_within_bound`
- `the_add_makes_a_verified_clone_and_a_second_add_refuses`,
  `.output(` four times:
  `output_of_within_bound`
- `a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration`,
  `.output(`:
  `output_of_within_bound`
- `a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `run_add_at`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `head_commit`,
  `.output(`:
  `output_of_within_bound`
- `porcelain`,
  `.output(`:
  `output_of_within_bound`

The three `.wait_with_output(` sites keep the pipes they read,
and the arm mounts a clone while the add runs,
so none of them can be the command rebuilt and handed to `output_of_within_bound`:
each takes the crate's bounded wait for an already-started child,
and each site's own comment says so.
`mount_when_the_clone_appears` has to look at the add on every turn,
and `Child::try_wait` reaps it,
so its poll reads `/proc/<pid>/stat` and treats the `Z` or `X` state as an ending,
which keeps the child unreaped for the wait beside it,
whose start-time read of `/proc` would otherwise have nothing left.

### `binary_zfs_add_grants_guest_tests.rs`: 10 sites

- `zfs_as_the_account`,
  `.output(`:
  `output_of_within_bound`
- `mount_a_snapshot_as_the_account`,
  `.output(` twice:
  `output_of_within_bound`
- `the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld`,
  `.output(`:
  `output_of_within_bound`
- `hand_to_the_account`,
  `.output(`:
  `output_of_within_bound`
- `run_add_as_the_account`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `start_the_arm_from_nothing`,
  `.output(`:
  `output_of_within_bound`
- `doctor_as_the_account`,
  `.output(`:
  `output_of_within_bound`
- `run_add_as_the_account_without_the_companion`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `hand_to_the_account_from_root`,
  `.output(`:
  `output_of_within_bound`

Both `.wait_with_output(` sites are the whole add as the delegated account,
mounted at its slot while it runs,
so they take the started-child wait for the same reason as the add arms above.

### `binary_zfs_sweep_guest_tests.rs`: 10 sites

- `zfs`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `command_ok`,
  `.status(`:
  `output_of_within_bound`
- `unmount_if_it_stands`,
  `.status(`:
  `output_of_within_bound`
- `unmount_at`,
  `.status(`:
  `output_of_within_bound`
- `sweep`,
  `.output(`:
  `output_of_within_bound`
- `start_probe`,
  `.output(`:
  `output_of_within_bound`
- `the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch`,
  `.wait(`:
  `wait_within`
- `the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch`,
  `.wait_with_output(` three times:
  `output_of_the_started_child`

`zfs` here is fed a passphrase on its standard input by two arms,
so it keeps that write and takes the started-child wait for its read,
and its own comment says why.
The three stale arms change the guest's mounts under a running handler,
so each is the same started-child wait.
`UNMOUNT_WAIT`,
ten seconds at `binary_zfs_sweep_guest_tests.rs:337` after this round,
stays the smaller bound of the arm's own cleanup loop,
which the ceiling does not replace:
the loop tries again at once while the mount is busy.

### `binary_zfs_holder_scan_guest_tests.rs`: 10 sites

- `zfs`,
  `.wait_with_output(`:
  `output_of_within_bound`
- `command_ok`,
  `.status(`:
  `output_of_within_bound`
- `unmount_at`,
  `.status(`:
  `output_of_within_bound`
- `handler`,
  `.output(`:
  `output_of_within_bound`
- `end`,
  `.status(`:
  `output_of_within_bound`
- `end`,
  `.wait(`:
  `wait_within`
- `stop`,
  `.wait(`:
  `wait_within`
- `the_holder_scan_finds_each_holder_the_guest_can_make`,
  `.status(`:
  `output_of_within_bound`
- `reduced_capability_scan`,
  `.status(`:
  `output_of_within_bound`
- `reduced_capability_scan`,
  `.output(`:
  `output_of_within_bound`

Its `zfs` helper loses an argument this file never used:
every one of its five callers passed `None` for the standard input the helper could write,
so the parameter is gone and the helper is the `output_of_within_bound` shape.
`Task::launcher` becomes `Option<Child>`,
so `end` can hand the child to `wait_within` by value;
`start_task` puts it back as `Some(launcher)` and the poll reads `task.launcher.as_mut()`.
`stop` takes its child by value for the same reason,
and its three callers hand one over.

### `binary_zfs_step9_m_arms_tests.rs`: 7 sites

- `sh`,
  `.output(`:
  `output_of_within_bound`
- `sh_raw`,
  `.output(`:
  `output_of_within_bound`
- `zfs`,
  `.output(`:
  `output_of_within_bound`
- `sweep`,
  `.output(`:
  `output_of_within_bound`
- `m4_unbind_and_rmdir`,
  `.wait(`:
  `wait_within`
- `m7_two_removals`,
  `.output(` twice:
  `output_of_within_bound`

### `binary_zfs_step_22_measurement_guest_tests.rs`: 15 sites

- `wrapper_add`,
  `.output(`:
  `output_of_within_bound`
- `wrapper_add`,
  `.wait_with_output(`:
  `output_of_the_started_child`
- `make_the_designs_layout`,
  `.output(`:
  `output_of_within_bound`
- `unmount_quiet`,
  `.output(`:
  `output_of_within_bound`
- `command`,
  `.output(`:
  `output_of_within_bound`
- `unmount_arm`,
  `.output(` four times:
  `output_of_within_bound`
- `unmount_arm`,
  `.wait(` twice:
  `wait_within`
- `stop_wait_arm`,
  `.output(` three times:
  `output_of_within_bound`

`wrapper_add` is the timed add,
watched while it runs,
so it takes the started-child wait and its poll reads `/proc/<pid>/stat` for the same reason as the add arms.
`ADD_WAIT` and `STOP_WAIT_BOUND` stay:
both are what the arm measures or watches,
and neither is the ceiling of one command.

## What the guard and the modules said once the last site was paid

Every run below stands at `f7ca2c6890`,
the tip this round's last merge of `origin/main` produced,
in its own `systemd-run --user --scope` with the limits this machine's rules fix.
Each log names the commit as its first line and its exit status as its last,
and each lives in the run's `keep/` folder under the name this page gives.

The check,
`native:rented:check`,
log `check-at-f7ca2c6890504d3e53d99958742c62590d34c34c.log`:
`EXIT=0`,
its two cargo lines reading ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 18.14s``
and the same line in `0.13s`.

The clippy,
`native:rented:clippy`,
log `clippy-at-f7ca2c6890504d3e53d99958742c62590d34c34c.log`:
`EXIT=0`,
``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 57.05s``,
with no warning and no error of its own in between.

The whole `source_guard` module,
filter `source_guard::`,
log `source-guard-module-at-f7ca2c6890504d3e53d99958742c62590d34c34c.log`:

```text
Summary [  23.628s] 290 tests run: 290 passed, 12356 skipped
EXIT=0
```

The guard itself is green there by name:

```text
PASS [   4.964s] ( 81/290) monochromatic-git-policy-cli source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded
```

Its own 17 tests all passed,
and `test_children_owned_tests`' six are green again after the
one child-start ledger line this round's holder-scan change owed.

The executable's target,
one filter per module this round changed,
each log named `binary-module-<module>-at-f7ca2c6890504d3e53d99958742c62590d34c34c.log`:

- `zfs_add_guest::`:
  `Summary [   0.014s] 10 tests run: 10 passed, 1551 skipped`,
  `EXIT=0`;
  the ten are the six arms of the file and the four of its `grants` child.
- `zfs_sweep_guest::`:
  `Summary [   0.007s] 2 tests run: 2 passed, 1559 skipped`,
  `EXIT=0`.
- `zfs_holder_scan_guest::`:
  `Summary [   0.007s] 1 test run: 1 passed, 1560 skipped`,
  `EXIT=0`.
- `zfs_step9_m_arms::`:
  `Summary [   0.011s] 7 tests run: 7 passed, 1554 skipped`,
  `EXIT=0`.
- `zfs_step_22_measurement::`:
  `Summary [   0.008s] 1 test run: 1 passed, 1560 skipped`,
  `EXIT=0`.

A filter here is a module path and never a file's stem,
which is why these five read `zfs_add_guest::` and not `binary_zfs_add_guest_tests`.
The brief's `binary::` is not a module path of this target:
the target's crate root is `binary_tests.rs`,
so the arms stand at `zfs_add_guest::…` and its siblings,
and a filter of `binary::` would match nothing and end green while proving nothing.
Each of these five runs passed the number of arms its file declares
(six and four,
two,
one,
seven,
one),
and each arm printed its `SKIP` line and returned,
because no guest variable is set on a rented machine.

The format check,
`mise run //package/git-policy/cli:format:rust -- --check`,
log `format-check-at-f7ca2c6890504d3e53d99958742c62590d34c34c.log`:
`EXIT=0`,
`cargo fmt --check` printing nothing.

The split's own line for round 12 at this tip,
printed by `mise run //package/git-policy/cli:split:left`
(log `split-left-at-f7ca2c6890504d3e53d99958742c62590d34c34c.log`),
reads whole:

```text
round 12 split-test-waits-<folder>: not done (read 4780 files; 697 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt)
```

Against the base's line it falls from `771` waits to `697`,
which is the 74 this round pays,
and the files read rise from `4779` to `4780`.
The round still reads not done,
because the other folder's waits are other rounds' and the ledger's split has not landed.

## The merges of `origin/main`, and what each brought into these files

The first merge is the base itself,
`92e94dcd93`,
the round that gave three files one row each.
It brought nothing into this round's six files or the ledger:
it changed the planning data,
one decided row,
a page and a unit test.

The second merge is `4847075ddb`,
which takes the level `native/` out of the crate's sources.
Every file of this round's six moved from `package/git-policy/cli/src/native/binary/…`
to `package/git-policy/cli/src/binary/…`,
and the two ledgers moved from `src/native/source_guard/` to `src/source_guard/`.
Git followed the rename and merged this round's lines at the new path with no conflict,
so the content of each of the six files is byte identical across that rename
(`git diff 4847075ddb~1:…src/native/binary/binary_zfs_add_guest_tests.rs 4847075ddb:…src/binary/binary_zfs_add_guest_tests.rs`
prints nothing),
and the ledger's path field now reads a path relative to `src`,
as its header says,
which for these six files is the same `binary/…` it read before.
`git ls-files package/git-policy/cli/src/native` prints nothing after it.
Nothing else of the merge touched a path this round writes.

The third merge is `f7ca2c6890`,
which brings `doc/handover/questions-for-the-owner.md`,
two files of the cargo-shadow crate
and fifteen lines of `package/git-policy/cli/SPEC.md`.
`git diff --stat` between this round's tip before it and after it,
over `src/binary` and `src/source_guard`,
prints nothing:
it brought no line into any file this round changes.
The runs this page quotes stand on it,
and the round's own last check of `origin/main` is in "The tip,
and the last look at `origin/main`".

## A second ledger this round had to touch, and why

The child-start ledger `package/git-policy/cli/src/source_guard/test_children_not_yet_owned.txt` is a different item's,
and this round removed one of its lines,
because the holder scan's `zfs` helper no longer starts the child it used to:
it hands a `Command` to `output_of_within_bound`,
so the four sites that ledger named for `binary/binary_zfs_holder_scan_guest_tests.rs` are three.
That ledger's own header says moving a site means deleting its line,
and the guard `source_guard::test_children_owned_tests::no_test_file_starts_a_child_it_does_not_own`
fails on a line whose site the file no longer holds,
which is exactly what it did before the line went:
"binary/binary_zfs_holder_scan_guest_tests.rs:
the ledger still names 4 site(s) and the file holds 3,
so remove 1 ledger line(s)".
No other line of that ledger changed,
and no other site of this round's lost a child start:
the four other spawns of the add arms,
the five of the sweep,
the three of the step-22 arms
and the two of the grant split all stand,
each now waited for under a bound.

## The `uses/` links

No `uses/` link is owed.
`package/git-policy/cli/src/binary/` holds no `uses/` folder at this base:
`ls -d package/git-policy/cli/src/binary/uses` answers `No such file or directory`,
where 33 of the crate's source folders hold one.
The folder rule reads a `uses/` folder against its code only where the folder has one,
so this round's new imports inside `binary/` add no link.
What the round does import from elsewhere is `git_policy_cli::process::…`
and `crate::support_observation_bound`:
the first is a module of the program crate rather than a folder of `binary/`,
and the second is a sibling file of the same test target.

## Lines added and removed outside test files

Zero and zero.
Every file this round changes is a test source:
the six `binary/binary_zfs_*` files and the ledger `source_guard/test_waits_not_yet_bounded.txt`,
which is a data file the guard includes and not Rust.
The page this section stands in is documentation and is counted as no code.

## Sites this round did not pay

None of the 74.
Each of the six files now holds no `.output(`,
`.status(`,
`.wait(` or `.wait_with_output(` call at all,
which this search answers with no line:

```sh
grep -n '\.output()\|\.status()\|\.wait()\|\.wait_with_output()' \
  package/git-policy/cli/src/binary/binary_zfs_add_guest_tests.rs \
  package/git-policy/cli/src/binary/binary_zfs_add_grants_guest_tests.rs \
  package/git-policy/cli/src/binary/binary_zfs_sweep_guest_tests.rs \
  package/git-policy/cli/src/binary/binary_zfs_holder_scan_guest_tests.rs \
  package/git-policy/cli/src/binary/binary_zfs_step9_m_arms_tests.rs \
  package/git-policy/cli/src/binary/binary_zfs_step_22_measurement_guest_tests.rs
```

No `BOUNDED_BY_THE_HARNESS` entry is added,
and neither the guard nor its scan is edited:
`git diff --stat origin/main...HEAD` names neither.

## What this round chose that the brief did not decide

The ceiling is the supervisor's backstop,
ten minutes,
in all six files.
The brief allows a constant the crate on your base carries for that command.
The way not taken is a measurement of each arm's own command on the rented machine,
which the brief allows only where the crate carries no constant for it:
the crate carries this one,
its reason is written beside it,
and a second figure would be a number a control picked.

The started-child sites take `wait_under_bound` rather than a `try_wait` loop followed by `wait_with_output`.
The brief names the loop as one of three shapes,
and `binary_runtime_build_under_limits_tests.rs`'s own `probe_under` is still in the ledger
because a loop alone is not a bound the guard can see:
the wait's own argument list carries none.
`wait_under_bound` is the crate's bounded wait for a child a caller started,
it costs one call,
and it hands a child the signal could not end to the crate's own reaper.

Three arms read `/proc/<pid>/stat` where they used `Child::try_wait`.
`try_wait` reaps the child,
and `wait_under_bound` reads the child's own start time from `/proc` to count its bound from the command's start.
The way not taken is to let the poll reap and read the output afterwards,
which is the loop shape above and leaves that wait unbounded from the guard's reading.

The holder scan's `zfs` loses its unused `stdin` parameter.
The way not taken is to keep the parameter and take the started-child wait there as the sweep's `zfs` does,
which would hide which shapes the file really uses.

`Task::launcher` becomes an `Option<Child>` and `stop` takes its child by value.
The way not taken is `std::mem::replace` on the field,
which needs a second `Child` that does not exist.

## What was not run, and why

No guest arm ran.
Every one of the 74 sites lives in a file that prints `SKIP` or `UNRUN` where its own guest variable
(`CLI_GIT_ZFS_ADD_GUEST`,
`CLI_GIT_ZFS_SWEEP_GUEST`,
`CLI_GIT_ZFS_SCAN_GUEST`,
`CLI_GIT_ZFS_M_GUEST`,
`CLI_GIT_ZFS_STEP22_GUEST`) is unset,
so the rented machine's run of these modules shows that each module compiles
and that each arm skips as it skipped before.
Whether the moved sites behave inside a real guest is not shown by this round:
that needs the ZFS guest recipe,
`package/git-policy/cli/e2e/run-fixture.ts`,
and the arms' own driver steps are what run them.

No ZFS command ran on this host,
nothing on this host was changed,
and no provider API was called by anything but the rented tasks.

The ledger's split into one file for each source folder is the other round's.
This round edits the one file its base holds,
as the session's note directs,
and the merge that brings the cut resolves by taking the cut
and deleting the same entries from this round's own file.

## The machines, the processes and the units this round left

None.
`mise exec -- mvm --backend ovh list --prefix he-` is quoted in the run's log with its count,
and `native:rented:destroy` answered done for the one machine this round rented,
`he-r1`,
before the last merge.
No process,
unit,
container or guest of this round's is left standing.

## The tip, and the last look at `origin/main`

This round's last merge is `f7ca2c6890`,
of `origin/main` at `069fe760d8`.
Every run this page quotes stands at that merge,
which is the tree the runs read:
the commit that carries this page changes no Rust,
so the tree a reader checks out at this page's own commit holds the same crate sources.
The merge brought no line into any file this round changed:
`git diff --stat` over `src/binary` and `src/source_guard`,
between the tip before it and the tip after it,
prints nothing.

## The machine, and that nothing of this round is left

Two machines were rented,
one at a time,
each name beginning the round's prefix `he-`.
The first ran the checks of this round's Rust,
and the second ran them again after the last merge of `origin/main`,
because that merge moved fifteen lines of `package/git-policy/cli/SPEC.md`,
which controls of the `source_guard` module read.
The listing taken before each machine was destroyed named that one machine of this round's prefix `he-`,
gave its size and the place it stood in,
and said in its own line that the machines of other rounds are not shown because their names do not begin that prefix.
Neither listing is quoted here:
this project keeps no line of a listing of rented machines in a committed file,
whatever became of the machine,
and the two listings stand in the run's `keep/` folder alone,
as `listing-before-he-r1-destroy.txt`,
`listing-after-he-r1-destroy.txt` and `listing-final.txt`.

`native:rented:destroy` answered done for each,
in logs `rented-destroy-he-r1.log` and `rented-destroy-he-r2.log`:

```text
git-policy rented machine: 'he-r1' is destroyed and nothing of it is left
git-policy rented machine: 'he-r2' is destroyed and nothing of it is left
```

and the listing after the last one answers,
whole:

```text
no VM begins this round's prefix
```

No label,
address,
identifier,
project,
account or key of a machine stands in any file this round commits:
the listings are kept in the run's own `keep/` folder and never committed,
and the two lines quoted here name a machine that no longer exists.

No process,
unit,
container or guest of this round's is left:
the runs were each one `systemd-run --user --scope` that ended,
and no command of this round's left a unit behind.

## The resume of 2026-12-08: the ledger's cut, the merge, and the runs after it

This section reports the second run,
which the coordinating session asked for once `main` held the cut of the ledger
(`b965895670`,
2026-12-08T08:51:15-05:00).
The section below is the report of that run,
and the tip it quotes at its own end is the one the page's status block names,
because `main` moved four times while it ran and the last merge was made
before the last runs.

### The one conflict the cut makes, and how it is resolved

`git merge origin/main` met exactly one conflict,
`CONFLICT (modify/delete): package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt`,
deleted in `main` and modified in this branch.
It is resolved as the folder's `README.md` and the session's note say:
that file is removed (`git rm`),
and this round's own entry lines are deleted from the cut file that holds them.

Which lines were this round's is a measurement,
not a reading:
`git diff 069fe760d839 19bcb6351a -- package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt`
names 74 minus entry lines,
all 74 naming the six test files this round paid:
`binary/binary_zfs_add_guest_tests.rs` 22,
`binary/binary_zfs_step_22_measurement_guest_tests.rs` 15,
`binary/binary_zfs_add_grants_guest_tests.rs` 10,
`binary/binary_zfs_holder_scan_guest_tests.rs` 10,
`binary/binary_zfs_sweep_guest_tests.rs` 10
and `binary/binary_zfs_step9_m_arms_tests.rs` 7.

`src/source_guard/test_waits_not_yet_bounded/binary_zfs_add_sweep_and_holder_scan_arms.txt`
on `main` held exactly those 74 entries:
sorting that file's 74 entry lines and the 74 minus lines and diffing the two sorted files prints nothing,
so the two multisets are equal and the file is emptied by this round's deletions.
The folder's `README.md` says a round deletes the file it empties,
so that file is deleted,
and no other file of the folder is touched:
`grep -l` over the folder for this round's six test files names that one file and no other.
At the merge that resolved this conflict the folder held 43 ledger files and `README.md`,
and its entries were 697,
which is `main`'s 771 less these 74.
The other rounds of the folder have since paid their own,
so the folder is smaller now and this round's file is still absent.

### The one path the re-export removal broke, and the mend

`main`'s removal of the re-exports outside index files (`c1d16c93bf`) turned
`src/binary/binary_support_observation_bound.rs`'s `pub use` of `Answer`,
`LineBound`,
`Ending`,
`PIPE_GRACE` and `UNSTATED_BOUND` into a private `use`,
so the four files this round moved onto `wait_under_bound` no longer resolved,
and the first `cargo check` after the merge was the run that said so:

```text
error[E0603]: struct import `Answer` is private
   --> src/binary/binary_zfs_add_guest_tests.rs:48:5
```

That error is in a file this round changed and through a path this round wrote,
so it is this round's to mend,
and the mend names the defining module and puts no re-export back:
`Answer` and `LineBound` come from `crate::support_observation_bound_what_the_wait_answers_with`,
and `wait_under_bound` stays at `crate::support_observation_bound`,
which is the file that holds it.
`main` also rewrote two `super::support::spawn_owned` calls of
`src/binary/binary_zfs_step9_m_arms_tests.rs` to `crate::test_process_owner::spawn_owned`,
which merged with this round's bounds and needed no hand edit.
Nothing else of `main`'s day reached a file this round changes:
`git diff --stat` of the merge,
over `src/`,
prints nothing.

### The six runs, each at `5492d9d2`

The tip these runs read is `5492d9d2`,
the merge whose second parent is `origin/main`'s `562f4f6c10`,
which carries `b965895670` (the cut),
`c1d16c93bf` (the re-export removal) and `7d359cdad2` (the mend of the kill-sweep tests),
each an ancestor of it.
Runs were made at four tips before this one as the tree moved under them,
and only these count:
a run made before the last merge of `main` does not.

Each log names the commit as its first line and its exit status as its last,
and each stands in the run's `keep/` folder under the name this page gives.

- `cargo check` for every target,
  log `resume-check-at-5492d9d2….log`:
  `EXIT=0`.
- clippy for every target with warnings denied,
  log `resume-clippy-at-5492d9d2….log`:
  `EXIT=0`.
- `cargo fmt --check`,
  log `resume-format-check-at-5492d9d2….log`:
  `EXIT=0`,
  printing nothing.
- the whole library target,
  log `resume-whole-library-at-5492d9d2….log`:
  `Summary [ 287.523s] 12614 tests run: 12614 passed (1 slow), 61 skipped`,
  `EXIT=0`.
  None of the three library controls the session named as `main`'s own was red.
- the whole `source_guard` module,
  filter `source_guard::`,
  log `resume-source-guard-at-5492d9d2….log`:
  `Summary [  24.037s] 298 tests run: 298 passed, 12377 skipped`,
  `EXIT=0`,
  and the guard is green there by name:

  ```text
  PASS [   5.053s] ( 85/298) monochromatic-git-policy-cli source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded
  ```

- the executable's test target,
  log `resume-whole-executable-at-5492d9d2….log`:
  `Summary [ 334.974s] 1567 tests run: 1564 passed (5 slow), 3 failed, 4 skipped`,
  `EXIT=100`.
  Its three failures are the three controls the session names as `main`'s own on every commit,
  each with ``assertion `left == right` failed: left: Some(0), right: Some(1)``
  at `src/binary/binary_service_pruned_tests.rs:277`:
  `service_pruned::content_removed_before_landing_fails_plainly_beside_a_replace_ref`,
  `service_pruned::content_removed_before_landing_fails_plainly_without_reading_the_worktree_again`
  and `service_pruned::content_removed_while_staged_fails_plainly_without_reading_the_worktree_again`.
  No `fault_trace`,
  `fault_limits` or `budget` control was red in this run,
  which is the mend of `7d359cdad2` doing its work;
  the earlier runs at `2d0bd90f81` and `19bcb6351a`,
  which lack that merge,
  met reds of `fault_trace` and of `budget` whose verdicts were `garbage` counts over the pack folder,
  and those two runs read as the session's earlier note says.
  This round changes no file of `service_pruned`,
  of `fault_trace` or of `budget`.
  This round's own arms all passed:
  `zfs_add_guest::` 10,
  `zfs_sweep_guest::` 2,
  `zfs_holder_scan_guest::` 1,
  `zfs_step9_m_arms::` 7 and `zfs_step_22_measurement::` 1.

### The split's line for round 12 at this tip

`mise run //package/git-policy/cli:split:left`
(log `resume-split-left-at-5492d9d2….log`,
`EXIT=1`) reads,
whole:

```text
round 12 split-test-waits-<folder>: not done (read 4811 files; 494 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded: …)
```

`main` at the cut read `771` over one file.
At this tip the folder holds the ledger files the other rounds have not emptied yet,
494 entries between them,
the other rounds of the folder having paid theirs as well,
and this round's own file is not among the files the line names,
because this round deleted it.
The count `494` is the folder's,
not this round's:
what this round paid is still the 74 it measured,
and the base's 771 less those 74 is 697,
which is what this same line read before the other rounds' merges landed.

### What this resume did not verify

No guest arm ran,
as in the first run:
each prints `SKIP` without its guest's variable,
so the moved sites' behaviour inside a real guest is still unproven.
The three `fault_trace` reds and the three `service_pruned` reds are read as `main`'s own
from the classes the session named and the verdicts quoted above,
not from a probing edit of `main`'s code.

## The third run of 2026-12-08: the two listing lines leave, and four sentences are corrected

This run changes this page and nothing else.
`git diff --name-only 5492d9d2f5 HEAD` prints this page's path alone,
so no `.rs` file,
no `Cargo.toml` and no `Cargo.lock` differs from the commit the six runs read,
and the six runs of `5492d9d2f5` stand for this tip.
`git merge-tree --write-tree origin/main HEAD` exits `0` at `origin/main` `1f537b3cc8`,
so the branch merges without a conflict.
No `main` was merged into the branch in this run,
and no cargo command and no rented machine was used:
a merge would bring another round's changed helpers,
and all six runs would be owed again.

### The two listing lines, and what the listings showed

The branch scan (`node package/mvm/cli/src/scan-a-branch.ts`,
through `guest-adjacent-checks`) refused two lines of this page:
the two `mvm list` lines that quoted the listings taken before this round's two machines were destroyed,
at `kept-listing`.
The class is refused by shape whatever became of the machine,
and the project keeps no line of such a listing in a committed file,
so both code blocks are gone and the prose that stood around them says in words what they showed:
the listing taken before each machine was destroyed named that one machine of this round's prefix `he-`,
gave its size and the place it stood in,
and said that the machines of other rounds are not shown.
The listings themselves stand in the run's `keep/` folder and are not quoted here.
The scan after this edit exits `0` on the pushed tip,
and its last line reads `branch-scan: nothing of a refusing class`.

### The four sentences the logs contradicted

- The merge the six runs hold is `5492d9d2f5`,
  whose second parent is `origin/main`'s `562f4f6c10` and whose first parent is this round's `ca48b81f66`;
  `ec27eabcef`,
  which this page gave before,
  is the second parent of the earlier merge `2d0bd90f81`.
- The three test summaries are the logs' at `5492d9d2f5`:
  the whole library reads `Summary [ 287.523s] 12614 tests run: 12614 passed (1 slow), 61 skipped`,
  the `source_guard` module `Summary [  24.037s] 298 tests run: 298 passed, 12377 skipped`,
  and the executable's target `Summary [ 334.974s] 1567 tests run: 1564 passed (5 slow), 3 failed, 4 skipped`.
  The figures this page gave for them were those of the logs at `5eeceabb58`,
  which the runs at `5492d9d2f5` replaced.
- The ledger folder at this tip holds 494 waits over the files round 12's line names,
  read in 4811 files;
  the page gave `522` in one place and `494` in another,
  and both now read `494`.
- The red guard's FAIL line reads `FAIL [   4.866s] (17/17) …`,
  and `4.895s` is its `Summary` line;
  the page gave the summary's figure for the FAIL's.

### What this run did not do, and what it did not verify

It did not merge `main`,
ran no cargo command and rented no machine,
because the six runs of `5492d9d2f5` stand as long as no Rust,
`Cargo.toml` or `Cargo.lock` file differs between that commit and this tip,
which the file list above shows.
It left the 42 `markdown/semantic-line-breaks` findings the repository linter reports in doc
comments this round added to four Rust test files:
mending them would change Rust and owe all six runs,
so a later round takes them.
The guest arms still ran nowhere,
as every earlier section says:
each prints `SKIP` without its guest's variable.
