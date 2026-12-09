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

What is known is the two reds themselves,
and they print no time at all:
`resume9-whole-library.log` and `hand-over-arm-tip-1.log`,
both kept by the round that met them,
on commit `e32fc9f933`,
both panic at `src/worktree/worktree_remove_hand_over_tests.rs:1908:5`,
and the sentence the assertion prints,
over two equal queue names,
is ``assertion `left != right` failed: the two computations are two queue entries``:

```text
    thread 'worktree::worktree_remove_hand_over::tests::a_record_named_by_another_computation_still_removes_its_worktree' (288236) panicked at src/worktree/worktree_remove_hand_over_tests.rs:1908:5:
    assertion `left != right` failed: the two computations are two queue entries
      left: "subvolume-delete-5bf14cc03adeaa8aca4e98632aa7741f9490e797-b17299f80abaacce"
     right: "subvolume-delete-5bf14cc03adeaa8aca4e98632aa7741f9490e797-b17299f80abaacce"
     Summary [ 269.613s] 12614 tests run: 12613 passed (1 slow), 1 failed, 61 skipped
```

```text
    thread 'worktree::worktree_remove_hand_over::tests::a_record_named_by_another_computation_still_removes_its_worktree' (579224) panicked at src/worktree/worktree_remove_hand_over_tests.rs:1908:5:
    assertion `left != right` failed: the two computations are two queue entries
      left: "subvolume-delete-ba0847ab804717a5d19a0a37074c6ff874db7e1a-8300ec30d8d28afb"
     right: "subvolume-delete-ba0847ab804717a5d19a0a37074c6ff874db7e1a-8300ec30d8d28afb"
     Summary [   0.052s] 1 test run: 0 passed, 1 failed, 12674 skipped
```

The two names are equal in all 56 hex digits,
so the sha1 input was equal,
and of the key's five parts the four that name the worktree were the same worktree's;
the stamps are the only part that can differ between two reads of one directory.
That the write landed inside one tick of the clock is therefore a reading of the key's inputs together with the kernel's
documented clock (the sentence quoted in the section on the wait below),
and no kept line of either red shows it.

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
An interface does report that tick:
`clock_getres` of `CLOCK_REALTIME_COARSE` answers it
(`posix_get_coarse_res` hands back `KTIME_LOW_RES`,
`kernel/time/posix-timers.c` lines 187 to 189 of the file at tag `v6.8`,
wired at lines 1471 and 1476),
and this workstation's call answered 0 s and 1,000,000 ns.
What no interface reports is the other step,
the one a filesystem keeps for a stored time:
the kernel truncates the stamp to the granularity that filesystem declared (`timestamp_truncate` reads `sb->s_time_gran`,
`fs/inode.c` line 2463 at the same tag),
and no call answers that number.
That is why this control asks the stamp itself whether it moved and reads no step.

The machine every run of the mended control was made on is one rented guest:
its kernel is `6.8.0-136-generic`,
the configuration that kernel was built with says `CONFIG_HZ=1000` (so its tick is one millisecond),
its root is ext4,
and the controls' fixture root is the btrfs image the rented machine's preparation mounts on that same kernel.
That guest's answers were read once,
at 15:09 and 15:35 of 2026-12-08,
and they are kept in the round's report folder by their own name,
not only in the run's feed:
`guest-tick-setting-of-the-rented-machine-2026-12-08.log`.
No run of the mended control was made on this workstation's filesystem,
whose clock is the ZFS pool the 200-write probe below measured,
and no run was made on a filesystem whose step is coarser than one second.
A probe of 200 writes,
made on 2026-12-08 by the merge owner that read the reds,
on **this workstation's** ZFS pool (kernel 7.3.6) and not on the rented guest the reds ran on,
left the stamp still in 187 of 200 writes with no pause,
in 73 of 200 with a 0.5 ms pause,
and in none of 200 from 1 ms on.
That measurement is of another machine's filesystem,
and it is copied here whole,
with the script that made it,
so this page does not rest on a file that expires.
The script is the merge owner's own file,
`scripts/ctime-probe-with-delay.py` of its folder,
copied word for word,
and its three numbers are the three lines that file printed for pauses of 0,
0.5 and 1 ms with 200 writes each
(the probe's folder kept no raw output file,
so these are the probe's own lines as its owner reported them):

- `pause   0.00 ms: equal ctime in 187 of 200`
- `pause   0.50 ms: equal ctime in 73 of 200`
- `pause   1.00 ms: equal ctime in 0 of 200`


```python
import os, sys, tempfile, shutil, time
# Positive control for ctime-probe.py: the same sequence with a pause between the two writes.
# A pause of one jiffy or more must make (ctime sec, nsec) differ; a pause of 0 is the test's own case.
root = sys.argv[1]; n = int(sys.argv[2]); pauses_ms = [float(x) for x in sys.argv[3:]]
base = tempfile.mkdtemp(prefix="ctime-probe-delay-", dir=root)
for pause in pauses_ms:
    equal = 0
    for i in range(n):
        d = os.path.join(base, "reg-%s-%d" % (pause, i)); os.mkdir(d)
        with open(os.path.join(d, "identity"), "wb") as f: f.write(b"x")
        a = os.stat(d)
        time.sleep(pause / 1000.0)
        with open(os.path.join(d, "a-note-of-another-moment"), "wb") as f: pass
        b = os.stat(d)
        if a.st_ctime_ns == b.st_ctime_ns: equal += 1
    print("pause %6.2f ms: equal ctime in %d of %d" % (pause, equal, n))
shutil.rmtree(base)
```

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

One whole run cannot show a red that comes once in two hundred.
The evidence for this mend is two things and no green run:
the two reds' own panic lines,
which print two equal queue names and no time,
and the deterministic control of the comparison.
What no kept line shows is the two readings of the stamp in either red:
that the test's write landed inside one tick is a reading of `removal_key`'s parts with the kernel's documented clock,
and the 200-write probe that shows the mechanism was made on another machine's filesystem,
this workstation's ZFS,
and not on the guest where the reds happened.

### The runs after the words of the resume of 2026-12-08, and what `main` brought

The six runs above stand on `9ccb490e2f`,
and the session's ruling of 2026-12-08T16:50:58-05:00 lets them stand for a tip
that differs in words only,
once the check,
the clippy and the module run are made on that tip after merging `main`.
This round's second run made them twice:
on `3a0b8b4282` (the branch merged with `origin/main` `af773e3ef9`) and again on `23ce40299b` (the branch merged with
`origin/main` `eb62f91ab1`,
which is 98 files of this crate further),
and each of the two,
by name:

- check for every target:
  exit 0.
- clippy with warnings denied:
  exit 0,
  with no line carrying `warning`.
- `worktree::worktree_remove_hand_over::tests`:
  `Summary [   0.482s] 36 tests run: 36 passed, 12602 skipped`,
  exit 0,
  with this file's control PASS at 0.179 s and the deterministic control PASS at 0.011 s.
- the format check:
  exit 0 and no file named.

Of those three merges,
one changed a code line of the file this round mends,
and it was `main`'s own:
`491edec570` re-pathed `work_directory` and `Verdict` in four use lines and two call sites of it,
which is why the check,
the clippy and the module run are what compile and run that re-path.
Everything this round itself changed in that file is a comment line:
`git diff -U0` of its word commit names 34 changed lines and every one starts with `//` or `///`.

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

## Can a person's real second landing of one worktree be taken for the first?

Yes,
and not only inside one tick.
Read from the source,
with line numbers of this tree:

- What moves that time between two landings is a write inside the registration,
  and there are two sources of one.
  The hand-over writes its own two records there before it names the record (`record_what_the_service_compares`,
  `src/worktree/worktree_remove_hand_over_records_beside_the_registration.rs` line 182),
  and it writes them only when the bytes standing there differ.
  That write is `write_beside_the_registration` (line 213),
  and it reads the standing file first and answers `Ok(())` when it already holds those bytes (line 221).
  A Git command run in the worktree writes the worktree's own admin `index`,
  which lives inside the registration;
  that is the write `a_second_landing_after_a_git_command_in_the_worktree_is_a_second_removal` names with
  `git status --short`,
  and `git add`,
  `git commit` and `git reset` write it too.
  So a Git spawn is **not** always there:
  two landings one after the other,
  with no Git command in the worktree between them and the records already written,
  write nothing inside the registration.
- The key is the stamp as stored,
  not the clock read at the second landing:
  with no write in between,
  the registration's status-change time keeps the value the first landing's write gave it,
  however long the wait,
  and the second landing's `removal_key` is the first one's.
  The clock's tick decides only whether a write that does happen stores a new value.
- What the program does with that second landing:
  `hand_over_worktree_removal` (`src/worktree/worktree_remove_hand_over_queue_and_wake.rs` line 395) writes the records
  (line 416),
  names the record (line 417) and enqueues it (line 418).
  `enqueue` (`src/landing/work_item_enqueue.rs` line 91) reaches `write_the_round` (line 191),
  which finds the id in `pending`,
  `claimed`,
  `done` or `failed` (lines 197 to 206) and answers `Enqueued::Known`
  (line 213),
  writing nothing;
  the answer is not read,
  and the wake to the service still runs (lines 419 to 422).
- What follows from that:
  if the first record is pending or claimed,
  that one record removes the worktree once,
  as both landings asked,
  and the person reads the same record's name and its `done` or `failed` on their next command
  (`worktree_landed_sweep_notice.rs` lines 218 to 226).
  `done` means the worktree and its registration are gone,
  so a second landing cannot see them.
  `failed` means the second landing queues nothing again and says nothing of its own:
  the failure was said when that record settled,
  and `requeue_removals_an_earlier_release_refused` leaves a record of this
  release's shape alone because its failure is that release's own decision.
- What a person loses:
  nothing of their files.
  The key holds the registration's device and inode,
  so a worktree added again at the same path is a different key,
  and the service's `why_this_is_another_worktree` (records file line 296) leaves a worktree whose identity is not the
  record's.
  What a second landing can lose is itself:
  folded into a record that is pending,
  claimed or failed,
  it changes nothing and asks for nothing new,
  and the person reads the earlier record's outcome rather than a line about this landing.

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
