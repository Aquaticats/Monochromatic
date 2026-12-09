# The hand-over control makes the moved status-change time a fact before it compares two names

Status:
**unapproved and non-final**.
Only the owner declares completion.
A Pi round wrote this page on 2026-12-08,
on the branch
`test/git-policy-cli-the-hand-over-control-makes-the-moved-change-time-a-fact-before-it-compares-two-names`.
It records one control of this package's library tests,
the mend that makes the state that control needs a fact instead of an assumption,
the deterministic control of the decision inside that mend,
one sentence on each of the two sibling controls that lean on the same stamp,
and the six runs the round made.

## What the round met

`worktree::worktree_remove_hand_over::tests::a_record_named_by_another_computation_still_removes_its_worktree`
`src/worktree/worktree_remove_hand_over_tests.rs`,
the function at line 1912 on `main`,
was red in one whole run of the library on 2026-12-08,
and once of twice run alone on the same commit and machine,
at its first assertion:
`assert_ne!(earlier.id(), handed.id(), "the two computations are two queue entries")`.

The two names can differ only in the 40 hex digits `sha1(removal_key(target, registration))`
(`removal_key`,
`src/worktree/worktree_remove_hand_over_records_beside_the_registration.rs` line 90),
which are the target's path bytes followed by the registration's device,
inode,
status-change seconds and status-change nanoseconds.
The control wrote a file inside the registration,
and its own comment and its `expect` text said that the write moves that status-change time.
The write does move it,
unless it lands in the same tick of the filesystem's clock as the hand-over's own last write there:
then the stamp is equal,
the digest is equal,
and the two computations give one name.

The program needs no change:
the doc of `removal_key` says two landings are one record only while nothing moved the registration's change time,
which is why the mend is in the control and in no release file.

## The control before and after

Before,
in one statement and one assumption (the lines of `main` at 1916 to 1946):

```text
// src/worktree/worktree_remove_hand_over_tests.rs, on main at 6a88d78713
    std::fs::write(registration.join("a-note-of-another-moment").as_path(), b"")
        .expect("a file inside the registration moves its status-change time");
    let stamp: std::fs::Metadata =
        std::fs::metadata(registration.as_path()).expect("the registration stands");
    // ... earlier_bytes: the path, the device, the inode and the two status-change stamps
    assert_ne!(earlier.id(), handed.id(), "the two computations are two queue entries");
```

After:
the stamp is read once before the write,
and the control proves that reading is the one the hand-over named the record from;
then it writes,
reads again,
and while a reading is still that one it waits the time the clock has already held the stamp still,
measured from the first write,
so the pause doubles with each pass,
and writes again.
A reading that differs in the nanoseconds alone or in the seconds alone ends the loop.
A named bound of one second ends it instead,
with a sentence that names both readings.

```text
// src/worktree/worktree_remove_hand_over_tests.rs, on this branch
    let named_from: (i64, i64) = registration_change_time(registration.as_path());
    assert_eq!(
        crate::worktree::worktree_remove_hand_over_records_beside_the_registration::removal_named_by(
            linked.worktree.as_path(),
            registration.as_path(),
        ),
        handed.oid,
        "the registration's status-change time read here ({named_from:?}) is the one the hand-over named the record from"
    );
    let mut written: usize = 0;
    let mut moved_to: (i64, i64) = named_from;
    let begin: std::time::Instant = std::time::Instant::now();
    let mut pause: std::time::Duration = std::time::Duration::ZERO;
    while !the_status_change_stamp_moved(named_from, moved_to) {
        assert!(
            begin.elapsed() < THE_STAMP_HAS_THIS_LONG_TO_MOVE,
            "the registration's status-change time reads {moved_to:?} after {written} writes inside it, which is the reading the hand-over named the record from ({named_from:?}), so two computations would give one name; {THE_STAMP_HAS_THIS_LONG_TO_MOVE:?} passed without a reading that differs"
        );
        std::thread::sleep(pause);
        written += 1;
        std::fs::write(
            registration
                .join(format!("a-note-of-another-moment-{written}"))
                .as_path(),
            b"",
        )
        .expect("a file inside the registration moves its status-change time");
        moved_to = registration_change_time(registration.as_path());
        pause = begin.elapsed();
    }
```

The rest of the control is unchanged:
the earlier name is still built from the reading at that moment,
the hand-over's own record gives way to it,
and the removal of that record still removes the worktree.

### The other way the merge owner named, and why this round did not take it

The other way builds the earlier name from the hand-over's stamp with one second added and writes nothing,
so it waits for nothing.
It was not taken because it stops showing the control's subject.
The state a real second landing reaches is a registration whose status-change time something moved,
which is what the doc of `removal_key` describes;
a stamp with a second added is a name no computation of this program can give.
What that way proves is that the removal ignores the name,
which this control proves anyway,
and what it gives up is the state that doc names.
It needs no wait only because it stops testing that state.

## How the wait of one tick is derived

No tick is typed into the control,
because no interface reports a filesystem's timestamp granularity at run time:
the step is the kernel's own timer tick,
fixed when the kernel is built.
The kernel's documentation states the mechanism in one sentence
(`Documentation/filesystems/multigrain-ts.rst`,
lines 9 to 11 of the file at tag `v6.13`,
<https://github.com/torvalds/linux/blob/v6.13/Documentation/filesystems/multigrain-ts.rst#L9-L11>):

> Historically,
> the kernel has always used coarse time values to stamp inodes.
> This value is updated every jiffy,
> so any change that happens within that jiffy
> will end up with the same timestamp.

The source of the kernel the rented machine runs says the same of its inode stamps:
`current_time()` is `ktime_get_coarse_real_ts64(&now)` and then `timestamp_truncate`
(`fs/inode.c` line 2492 at <https://github.com/torvalds/linux/blob/v6.8/fs/inode.c#L2483-L2499>),
and that coarse value is built from `tk->xtime_sec` and `tk->tkr_mono.xtime_nsec` (`tk_xtime()`,
`kernel/time/timekeeping.c`),
which the timer tick's `update_wall_time()` advances.
`sysconf(_SC_CLK_TCK)` reports `USER_HZ` (100) and is not that step,
so nothing hands it to a program.

The step of the machine the runs were made on is one jiffy:
its kernel is `6.8.0-136-generic`,
and the configuration that kernel was built with says `CONFIG_HZ=1000`,
so the step is one millisecond.
The merge owner's probe of 2026-12-08,
its 200 writes on this workstation's ZFS pool,
left the stamp still in 187 of 200 writes with no pause,
in 73 of 200 with a 0.5 ms pause,
and in none of 200 from 1 ms on.

So the wait is derived from the two readings themselves:
the loop measures how long the clock has already held the stamp still and sleeps that long before the next write,
which doubles the pause with every pass and reaches the tick in a few passes whatever the tick is.
The bound is `THE_STAMP_HAS_THIS_LONG_TO_MOVE`,
one second,
a named constant in the test file with its reason beside it:
it holds between a hundred and a thousand of those jiffies,
and a clock that cannot move the stamp inside it is reported with both readings instead of waited on.

The guard `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`
reads the child waits of a test source
(a `.output()`,
`.status()`,
`.wait()` or `.wait_with_output()` call),
and this loop waits on no child,
so the guard's ledger gains no line,
and the guard passes on the tip with the tree's own ledger.

## The deterministic control, red and then green

What decides "the time has moved" is one function of two readings,
`the_status_change_stamp_moved(before, after)`,
and its control is
`worktree::worktree_remove_hand_over::tests::a_status_change_time_that_reads_the_same_has_not_moved_and_one_that_differs_has`.
The control feeds the function three pairs derived from one made-up reading named once in it:
two equal readings (not moved),
two that differ in the nanoseconds alone (moved),
and two that differ in the seconds alone (moved).

Red first,
commit `96e1c7845f`,
in which the function answered "moved" for every pair,
which is the assumption the hand-over control had been written on.
Its run's whole output is the round's kept log
`red-control-of-the-status-change-comparison-at-96e1c7845f-2026-12-08.log`,
whose first line is that commit and whose last line is `EXIT=100`:

```text
        FAIL [   0.010s] (14/36) monochromatic-git-policy-cli worktree::worktree_remove_hand_over::tests::a_status_change_time_that_reads_the_same_has_not_moved_and_one_that_differs_has
    thread 'worktree::worktree_remove_hand_over::tests::a_status_change_time_that_reads_the_same_has_not_moved_and_one_that_differs_has' (23800) panicked at src/worktree/worktree_remove_hand_over_tests.rs:1937:5:
    one reading twice is one stamp, which is what a write inside one tick of the clock gives: (1700000000, 500000000)
     Summary [   0.510s] 36 tests run: 35 passed, 1 failed, 12679 skipped
```

That is a failed assertion and not a build that did not compile.
In the same log the old hand-over control passes,
because the old assumption happened to hold in that run,
and both sibling controls of the file pass by name.

Green:
commit `eb33cc3eee`,
where the function answers `before != after`,
and its control passes in the module run and in the whole library run named below.

## One sentence on each sibling control

- `a_second_landing_after_a_git_command_in_the_worktree_is_a_second_removal` (line 1121):
  an equal stamp can make it red but can never make it pass without showing what it names,
  since its own `assert_ne!` on the two readings straddles a whole Git process,
  whose spawn costs tens of milliseconds against the machine's one-millisecond jiffy,
  and its later assertions (two records,
  two names) fail on the same state;
  left unmended.
- `two_landings_with_nothing_between_them_are_one_removal` (line 1186):
  an equal stamp cannot make it red,
  and it cannot pass without showing what it names,
  because its two assertions (one record,
  one name) state the one removal directly,
  while the third,
  that the second hand-over wrote nothing,
  could hold across a rewrite inside one tick,
  and nothing rests on it;
  left unmended.

## The six runs

All six were made on the same commit,
`9ccb490e2f`,
which is this branch's last merge of `origin/main` (`ec47f50271`),
and each log's first line names that commit and its last line the run's exit status.
Each is one run:
no whole run and no control was repeated to look for a red that comes once in two hundred,
which this package forbids as load.

- check for every target (`native:rented:check`,
  `cargo check --locked --offline --all-targets` and the fuzz sidecar's own check):
  exit 0,
  `Finished dev profile ... in 18.90s`.
- clippy with warnings denied (`native:rented:clippy`,
  `cargo clippy --locked --offline --all-targets -- -D warnings`):
  exit 0,
  `Finished dev profile ... in 1m 18s`,
  and no line of the log carries `warning`.
- the format check (`mise run //package/git-policy/cli:format:rust -- --check`):
  exit 0 and no file named.
  It runs on this workstation,
  since it compiles nothing.
- the whole library target (`native:rented:test`,
  no filter):
  exit 100 and

  ```text
       Summary [ 299.651s] 12575 tests run: 12573 passed (1 slow), 2 failed, 61 skipped
  ```

  The two failures are
  `repair::package_repair_prewarm_job::tests::the_filling_publishes_a_clean_copy_and_leaves_the_source_alone`
  and `repair::package_repair_prewarm_job::tests::the_filling_puts_the_lock_back_as_checked_out`,
  and both fail inside the fixture's own build with the same words:
  a requirement for `serde` at `^1` resolving to version 1.0.229,
  which the index says is yanked,
  read offline.
  That is the rented machine's own index and not this branch's code:
  another round's kept run shows the same two controls and the same line at commit `987716ce07`,
  and the same file passed in this round's whole library run at `c61f4304ba` on the same machine.
  The control this round mends and its neighbours pass by name,
  and the module this file is holds 36 `PASS` lines:

  ```text
        PASS [   0.181s] ( 9517/12575) monochromatic-git-policy-cli worktree::worktree_remove_hand_over::tests::a_record_named_by_another_computation_still_removes_its_worktree
        PASS [   0.012s] ( 9519/12575) monochromatic-git-policy-cli worktree::worktree_remove_hand_over::tests::a_status_change_time_that_reads_the_same_has_not_moved_and_one_that_differs_has
  ```

  The two sibling controls PASS in the same run by name,
  and the whole `worktree::` filter below gives all four.

- the whole `source_guard` module (`native:rented:test -- source_guard::`):
  exit 0 and

  ```text
       Summary [  30.100s] 315 tests run: 315 passed, 12321 skipped
  ```

  with `source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded` passing by name at 5.962 s
  and no line added to its ledger.
- the executable's whole test target (`native:rented:test:binary`,
  no filter):
  exit 0 and

  ```text
       Summary [ 395.198s] 1568 tests run: 1568 passed (6 slow), 4 skipped
  ```

The module run this file's own module sits in,
which is not one of the six,
is the whole `worktree::` filter:
exit 0 and

```text
     Summary [  33.978s] 1183 tests run: 1183 passed, 11453 skipped
```

with the mended control PASS at 0.139 s,
the deterministic control PASS at 0.011 s,
and both sibling controls PASS at 0.146 s and 0.107 s.

One whole run cannot show a red that comes once in two hundred:
the evidence for this mend is the measured cause (the 200 writes and the kernel's coarse clock) and the deterministic
control,
never a green whole run.

### What `main` took after these runs

The runs above are on `9ccb490e2f`.
`origin/main` moved on while they ran,
to `0ef24abe8e` at 2026-12-08T19:43:20-05:00 (clock read of the commit),
which is 75 commits further and carries files of this crate that these six runs did not build.
This round made no further merge:
`main` takes Rust of this crate faster than one set of six runs takes,
so a set merged into the newest `main` is stale on arrival,
and the honest record is the commit each set was made on.
The coordination that merges this branch decides what a later merge owes.

## The merges of `origin/main`, and what each brought into this round's places

The branch merged `origin/main` six times,
and none of them changed a line of this round's file or of `removal_key`:

- `6a88d78713`,
  before the first edit,
  brought one handover page;
- `ba58a14d1e` brought the dependent-version lift (`50f3eba596`),
  whose moved files all left `src/dependent_version` for the new package;
- `2202847713` brought `644f3ac218`,
  sixteen items moved between files;
- `4538b4fe84` brought `5098a88e07`,
  whose one file of this crate is `src/lfs/lfs_upload_child_run.rs`;
- `81bbbc3997` brought `5cc8c4b5e1`,
  whose two files of this crate are test files of `src/binary` and `src/push`;
- `c61f4304ba` brought the tracing layer (`a04a59f34c`) and `7b5ee81f0b`:
  `Cargo.toml` gains `tracing`,
  `src/main.rs` installs the output layer,
  and the library's own log lines go through `tracing`.
  The check,
  the clippy and the whole library of this merge were built here;
- `9ccb490e2f` brought `ec47f50271`,
  the merge-group round (`src/merge`) and the list of published names,
  which is 14 files of `src/`;
  the six runs named above are on this last merge,
  and every merge of this branch was built by a check and a clippy of this crate,
  so no merge of it stands without a build.

## The files this round touched, and why

- `src/worktree/worktree_remove_hand_over_tests.rs`:
  the control's body,
  the two helpers beside it (`the_status_change_stamp_moved` and `THE_STAMP_HAS_THIS_LONG_TO_MOVE`),
  and the control of the function.
  No other file is touched by the mend.
- this page.

No release file changed:
`removal_key` and every other file the program ships are byte equal to `main`'s.

## What was not verified, and what is open

- The red this mend answers was not reproduced,
  and this round ran no loop to look for it.
- The rented machine's own filesystem was not measured for its tick.
  The tick is read from that kernel's `CONFIG_HZ=1000`,
  and the merge owner's probe was made on this workstation's ZFS pool (kernel 7.3.6).
- The bound of one second was never met by a clock that could not move the stamp,
  so its failure sentence is read from the source and shown by no run.
- Neither sibling control was made red on purpose,
  and none was mended,
  for the sentences above.
- The red control's log was made on the tree of `96e1c7845f`,
  which holds `main` at `6a88d78713`;
  the six runs stand on the final tip named in their first lines,
  and a later merge that changes a file of this package is not covered by them.
