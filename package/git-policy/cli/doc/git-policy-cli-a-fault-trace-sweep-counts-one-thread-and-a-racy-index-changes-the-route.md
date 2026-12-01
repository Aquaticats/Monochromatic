# A fault-trace sweep counts one thread, and a racy index changes the route

Two facts together made `fault_trace::a_worktree_copy_killed_at_each_ioctl_leaves_a_recoverable_repository`
fail in one whole run of the executable's target,
pass alone,
and pass in the whole run after it,
and neither of them is the machine's load.

Measured 2026-12-01T11:30:07Z to 11:30:20Z on one `c3-16-flex` rented machine,
whose fixture root is a btrfs image
(`CLI_GIT_TEST_ROOT=/home/ubuntu/git-policy-cli-rented/btrfs-fixture`).
The probe that made the runs is `fault_trace::probe_the_copy_flow_ioctls`,
written and removed in this round before the
control was final;
its output is the round's kept file `call-3-probe-count.log`,
and it is no part of the tree this doc lands in.

## The tracer sees the first thread alone

`strace` without `--follow-forks` traces the program's first thread and no other,
so a call a job of the process's blocking pool makes is neither counted nor killed.
Measured here on this workstation at 2026-12-01T04:46:47-05:00 with a `python3` program asking `TCGETS` once on its
main thread and once on a second one:
the trace without the flag held the main thread's call alone,
and the trace with
it held both.

The copy flow's `FICLONE` calls are jobs of that pool when a blocking thread is free
(`foundation/side_by_side_on_the_runtime.rs`),
and they run in turn on the calling thread when none is
(`run_a_job_or_in_turn`).
The same fixture,
run twice in one process,
showed both shapes:

- counting round 0 of the probe,
  whose index was as new as its files:
  `BTRFS_IOC_SUBVOL_CREATE` and `FIONBIO`
  on the traced thread,
  and the three staged `FICLONE`s invisible:
  `[worktreeCopyStage] staged 5 entries (3 cloned under a stamp)` while the trace held no clone at all;
- counting round 1 of the same probe,
  whose index had been rewritten a second later:
  `BTRFS_IOC_SUBVOL_CREATE`,
  three `ioctl(14, BTRFS_IOC_CLONE or FICLONE, 13)`,
  and `FIONBIO`,
  all on the traced thread.

So which calls an `ioctl` ordinal names is a fact of the process's own concurrency,
never of the file system.

## The racy index changes the route as well

A fixture that writes its files,
stages and commits them inside one second leaves every tracked entry as new as the
index,
and Git's rule for that is `stored.mtime_seconds >= index_seconds`
(`worktree_clean_stat_verdicts::stat_finding`,
`CleanRefusalKind::Racy`).
The placement ladder's clone rung refuses such an entry as a source that changed
(`worktree_clone_entry::clone_one_entry`,
`metadata_differs_from_entry`),
and the add falls back to Git's own checkout.
Counting round 0 said so in its own words:

```text
[worktreeLadder] the clone rung ended: Git must write 3 of the 3 tracked files of .../repo: the file times recorded
for 3 of them no longer match their files, and 0 of them changed or were staged; that is more than the 0 the add
clones before Git writes the rest.
```

A whole run of 1,434 controls writes its fixtures at every second of the suite,
so some rounds of the flow take the
rung and some do not,
and the counting run and the killing run of one sweep are two runs,
taken seconds apart.
The fix in the fixture is to write the index a whole second after its files
(`git update-index --force-write-index` after waiting out the second),
which makes every entry provably clean.

## What the kill at a clone leaves, and what the recovery may do with it

With the index written a second later the flow makes five `ioctl` calls,
and a kill at each of them was measured:

- 1,
  the `BTRFS_IOC_SUBVOL_CREATE` before it returned:
  the recovery ends with the ignored state copied;
- 2 and 3,
  the first two `FICLONE`s of the rung's copies:
  the same;
- 4,
  the third `FICLONE`:
  the worktree holds `monochromatic-git-policy-cli.config.jsonc` at no bytes and no index,
  and the next command printed

  ```text
  monochromatic-git-policy-cli: the ignored-state copy an interrupted `git worktree add` owed "<one>" is still owed,
  and this command did not make it: its checkout is not whole, and nothing proves the worktree holds only what the
  interrupted add made of it. Nothing was changed; the next command run in that worktree tries again.
  monochromatic-git-policy-cli: an interrupted `git worktree add` left <one> registered and possibly incomplete;
  it was not changed. `git -C <one> reset --no-enforce-worktree --hard --no-recurse-submodules` completes its
  checkout, ... and `git worktree remove --force <one>` removes it ...
  ```

  and the command that line prints was then refused with exit 2 and

  ```text
  {"type":"engine-failure","code":"config-invalid","message":"<one>/monochromatic-git-policy-cli.config.jsonc:
  JSONC syntax error at byte 0: JSONC document root must be an object or array", ...}
  ```

  because the file the clone never filled is the repository's own configuration,
  and every command of the wrapper reads
  it before it does anything;
- 5,
  the `FIONBIO`:
  the recovery ends with the ignored state copied.

That is the state the earlier round's failing run reported:
`missing [".cache", ".cache/forbidden-strings.rules.txt",
".cache/other.txt", "heavy", "heavy/data"]` against a worktree whose checkout was not whole.

Two answers were taken,
and one was not.

- The recovery finishes such a checkout itself:
  a file of no bytes at a name the source holds a file at is the add's own
  copy,
  because the clone creates the destination file and then fills it,
  so filling it replaces no byte of anyone's.
  A file of one byte of other bytes is still named and never replaced
  (`worktree_copy_interrupted_checkout::is_the_adds_unfilled_copy`).
- The control follows the report for a destination it cannot prove:
  it reads `registered and possibly incomplete` and the reset line,
  runs the reset,
  asks a command in the worktree for
  the copy,
  and only then requires the ignored state.
- Not taken:
  accepting any file the source does not hold byte for byte,
  which would overwrite a person's work,
  and not
  taken:
  making the wrapper read the repository's configuration from somewhere other than the worktree,
  which would apply another checkout's policies to the command.

## What a reader can run again

The probe of this round prints,
for one fixture root:
the `ioctl` lines of two counting runs,
the count,
and for each
ordinal the killed run's trace,
the recovery's verdict and the worktree's listing.
It is thirty lines of test code
beside the control,
and the round removed it once the measurement was written here.
