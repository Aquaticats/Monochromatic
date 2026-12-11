# The post-split gate after the fixes refuses two checks, run once on a rented machine, 2026-12-10

Unapproved and non-final:
a Pi run measured this page's subject and the owner declares completion.
It is one run of the whole gate and no more,
and nothing named here was mended by the run that measured it.

The round's brief asked for a page named
`the-green-gate-after-the-split-2026-12-10.md`.
The call did not end 0,
so this page is named for what the run measured:
two of the gate's parts refused,
and the sections below name each one.

## What was gated

`bc9a0f00bdcddbe42f00526b80e9500dbed92b8e`,
whose committer time is `2026-12-10T22:21:05-05:00`,
the tip of `main`,
which no tag names
 (`git rev-parse HEAD`,
`git log --format='%cI' -1`,
and `git tag --points-at HEAD`,
which prints nothing).

It stands past the commit the previous gate gated,
`99408e4350df1ef3f2f93054d54d75eefa0b2e05`,
by 107 commits,
15 of them on the first-parent chain and 17 of them merges,
and past `monochromatic-git-policy-cli-v0.6.1-alpha.67` by 4,249
 (measured:
`git rev-list --count <commit>..HEAD`,
`git rev-list --first-parent --count`,
`git rev-list --merges --count`).

The fixes the round's brief names stand in this tree:
`d596bb8898`,
the issue 6898 fix,
is an ancestor of `HEAD`,
the 11 `test:unit` files the previous gate's page named are not the failures this run found,
and `lint:oxlint` reads `Found 0 warnings and 0 errors.` on the machine.

## The command as run, and its status

One call,
on a machine the call made itself,
whose name begins with the round's prefix `pg`:

```sh
# package/git-policy/cli: the whole gate on a rented machine, one call
mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix pg --flavor c3-16-flex pg-gate-1
```

Status:
**1**,
the call's own,
which its last line printed as
`[//package/git-policy/cli:native:rented:gate] ERROR task failed`,
2,086 s after this workstation started it.

The machine was made from the catalogue's `Ubuntu 26.04`,
whose kernel it answered as `7.0.0-28-generic`,
sized `c3-16-flex`,
which `mise exec -- mvm --backend ovh list --prefix pg` prints as
`(8 vCPUs, 16 GiB) in BHS5`,
and its containers booted from
`docker.io/cachyos/cachyos-v3:latest (f13681d171c4a484c9acb93c13eedb815ebaa6eefe3158d632d47bb668052e41)`,
whose loader reports `x86-64-v3` and not `x86-64-v4`.

The call's own summary:

```text
stage image build: 24 s
stage compile: 276 s
stage suite: 1080 s
stage clippy: 80 s
gate wall time: 1485 s
gate status: 1
highest memory in use: 8315 MiB, from the machine's own /proc/meminfo
pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite's container started
check test:unit: exit 1, so this gate is not green
check lint:types: exit 0
check lint:oxlint: exit 0
```

The call leaves the machine standing,
and this run destroyed it in a second call,
which answered
`git-policy rented machine: nothing of the prefix 'pg-' is left standing: 1 ended, and the listing read again named none`.
The first destroy of the same call ended
`mvm --backend ovh destroy pg-gate-1 exited null; see mvm-destroy.log`,
and that log held one line,
`Warning: Failed to load CA certificates off thread: resource temporarily unavailable`,
which is the cgroup this round's own command ran inside being too small for `mvm`'s threads;
the same call inside a wider cgroup ended the machine.

## Each stage's status, as the machine stamped it

The stamped log's own lines:

```text
stage pid-namespace controls: 302.36 s, status 0
stage base image: 24.02 s, status 0
stage compile: 284.35 s, status 0
stage suite: 1081.02 s, status 100
stage clippy: 80.86 s, status 0
GATE-END=1
```

Four of the five stages passed,
the four PID-namespace controls ran and passed 4 of 4,
and the suite answered 100,
which is the status nextest gives a run with a failing test.

The summary's stage lengths are whole seconds:
the image build's and the compile's from the log's own step lines,
and the suite's and Clippy's from the once-a-second samples that watched their containers
 (`bin/native-rented-gate-timeline.ts`,
`gateStagesOf`),
while the log's own stage lines carry hundredths,
so this page prints both rather than picking one.
The summary's `gate wall time` is the stamped log's last line minus its first,
which leaves out the 302 s the four controls took before the gate program wrote anything.

The checks' log ends each of the three with its own mark:

```text
CHECKS-END: lint:types 0
CHECKS-END: lint:oxlint 0
CHECKS-END: test:unit 1
```

The machine's own clock places the run,
from its timeline file:

- `2026-12-11T03:29:42Z`,
  the pushed tree's unpack began,
  and `03:29:46Z`,
  it ended;
- `03:29:53Z`,
  the three checks started;
- `03:30:02Z`,
  `lint:types` ended;
- `03:30:04Z`,
  the gate started;
- `03:31:47Z`,
  `lint:oxlint` ended;
- `03:32:08Z`,
  `test:unit` ended;
- `03:59:52Z`,
  the gate's end mark and the checks' end.

## The suite's counts

The suite's own summary line:

```text
Summary [1079.677s] 13695 tests run: 13694 passed (6 slow), 1 failed, 59 skipped
```

The crate's three test targets,
counted from the log's numbered test lines and deduplicated by that number:

- `monochromatic-git-policy-cli`:
  12,123 tests;
- `monochromatic-git-policy-cli::native_binary`:
  1,571 tests;
- `monochromatic-git-policy-cli::native_candidates`:
  1 test.

The 59 skipped tests are nextest's own skips,
so 13,754 tests stood in the image and 59 of them did not run.
The source guards are 312 tests of the source tree's own module,
`checking_the_source_tree_against_the_rules`,
and one of them is the test this suite refused.

The log holds each test's own line twice,
once as the container wrote it and once in the copy the step dumped at the end;
the counts above are deduplicated by nextest's number and not by reading lines.

## The one Rust test the suite refused

```text
checking_the_source_tree_against_the_rules::every_test_wait_is_bounded_tests::every_test_wait_is_bounded
```

It panicked at
`src/checking_the_source_tree_against_the_rules/every_test_wait_is_bounded_tests.rs:1331:5`
with:

```text
give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing:
converting_the_main_checkout/subvolume_no_data_is_lost_tests.rs:345: `.output(` in `btrfs_subvolume_show` is an unbounded wait the ledger does not name: the ledger names 0 of the 1 waits of that call that function holds; give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing
```

The line it names stands in this commit:
`package/git-policy/cli/src/converting_the_main_checkout/subvolume_no_data_is_lost_tests.rs:345`
is `.output()` on the `btrfs subvolume show` command `btrfs_subvolume_show` builds,
and `git blame -L 340,348` names `618105865f`
 (`2026-12-10T19:50:45-05:00`,
`test(git-policy-cli): the issue 6420 controls run again on a real btrfs subvolume, and the first real run found a rollback that refuses`),
which is inside the range the previous gate did not gate.

This round compiled nothing on this workstation,
so the guard was not repeated here.
It reads the pushed tree's own source text and names a line of this commit,
which is what the message above says and no more.

## The one TypeScript test the checks refused

The checks' log names one failing file,
`package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts`,
and the suite is `the two readers of the placement data`.
The test is
`names one folder for every source file of the crate, the reader handed the tree and the mover alike, and the reader handed no tree and the mover alike, and the two readings alike`,
which refused at line 705:

```text
AssertionError: expected [ '1 files answer differently:', …(1) ] to deeply equal []
  only in actual: "`the_background_commit_helper/landing_commits/owed_index_record_report.rs`: no tree (no placement); tree (no placement); mover the_background_commit_helper/landing_commits"
```

The whole check then ended:

```text
Error: test files failed: /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts
[//package/git-policy/cli:test:unit] ERROR task failed
```

One repeat of that one file on this workstation,
on the same commit,
printed the same message and exited 1,
so the finding is the tree's and not the machine's.

What the three placings are is written in the file's own code:
the two readers place a file from the placement data and the crate's sources,
and the mover's placing is the dry run's,
so all three read files and nothing of the machine.
Two facts of this commit bear on the line the message names:

- the file is new since the previous gate's commit:
  it stands at neither `99408e43`,
  and `git log` names `362f63024e` and `dbfd482c37` for it
   (`2026-12-10T18:46:19-05:00` and `2026-12-10T18:59:14-05:00`);
- no file of `package/git-policy/cli/layout-placement/` names it
   (measured:
  `rg -n owed_index_record_report package/git-policy/cli/layout-placement/` prints nothing).

Which row of the mover's data places the file,
and why neither reader answers that folder,
is not measured by this round.

## `lint:types` and `lint:oxlint`

`lint:types` exited 0.

`lint:oxlint` exited 0 and printed:

```text
Found 0 warnings and 0 errors.
Finished in 100.4s on 715 files with 492 rules using 8 threads.
```

The gate of 2026-12-10 before the fixes read
`Found 2226 warnings and 1070 errors.`
on 610 files,
so this count is the tree's own change and the machine read the same tree.

## Issue 6898, the logger's file sink under `node_modules/.monochromatic`

The line is gone from this run.
`grep -c EACCES` answers 0 for `rented-checks.log`,
0 for `rented-gate.log`,
and 0 for the call's whole streamed output,
and `grep -c "logger file sink"` answers 0 for both logs.

The machine was asked for the two folders' owners and modes before it was destroyed,
and answered:

```text
as=ubuntu
drwxr-xr-x 3 root   root   4096 Dec 11 03:30 /home/ubuntu/git-policy-cli-rented/gate-scratch
drwx------ 4 root   root   4096 Dec 11 03:35 /home/ubuntu/git-policy-cli-rented/gate-scratch/run-LfDEFD
drwxr-xr-x 5 ubuntu ubuntu 4096 Dec 11 03:30 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules
drwx------ 4 ubuntu ubuntu 4096 Dec 11 03:35 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
ubuntu ubuntu 700 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
root root 755 /home/ubuntu/git-policy-cli-rented/gate-scratch
writable /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
not-writable /home/ubuntu/git-policy-cli-rented/gate-scratch
```

So the folder the account was refused is now the account's own at mode 700,
the account's `test -w` on it answers yes,
and the gate program's scratch stands under the machine root instead,
where a `mkdtemp` folder of this run's own is `root root 700` and the base is `root root 755`.

One thing this run did not explain:
inside the account's `.monochromatic` folder stand two folders,
`2026-12-11` at `1000 1000 700`,
which is the checks' own project directory,
and an empty `git-policy` at `root root 755`,
written at `03:35`.
The account can still write the folder that holds them,
so no check was refused and no EACCES line was printed,
but which step makes the root-owned `git-policy` folder was not measured.

## What the gate does not run

- The four controls that mount a procfs of a PID namespace of their own never run in the suite's container.
  They ran on the machine before any container started,
  the step printed `PID NAMESPACE CONTROLS RAN: 4 of 4`,
  and the suite printed four `PID NAMESPACE CONTROL NOT RUN` lines,
  one per control.
- Controls whose fixture the machine's filesystem cannot give them print a `NOT RUN` line and pass.
  This log names 46 distinct btrfs controls it did not run,
  9 for ZFS,
  28 for clones,
  1 for a group,
  1 for a label and 2 for owners,
  and no `STRACE CONTROL NOT RUN` line at all.
  `native:test:host:btrfs` is the task that runs the btrfs controls,
  and no rented call starts it.
- The gate runs the base image,
  the test image with its compile,
  the suite and Clippy,
  and the package's three TypeScript checks beside them,
  and nothing else:
  no mutation campaign,
  no `e2e` task,
  no `native:test:service-manager`,
  no `native:release:host-controls` arm,
  and no fuzz campaign.

## Open items

- `test:unit` is red on `main` at this commit:
  one file fails,
  and it fails on this workstation too.
- The suite is red on `main` at this commit:
  one source guard refuses an unbounded `.output()` in a btrfs control's helper,
  and that line arrived after the commit the previous gate gated.
- `lint:types` and `lint:oxlint` are green,
  the four PID-namespace controls passed,
  and the base image,
  the compile and Clippy passed.
- Issue 6898's line is gone and its folder is the account's own;
  the step that makes the root-owned `git-policy` folder inside it is still unnamed.
- The rented route's own destroy runs longer than a 1 GiB cgroup with 32 tasks holds;
  this round's first destroy died at that bound,
  and the same call inside a wider cgroup ended the machine.

## What this page rests on

Every figure here is copied from the run's own logs,
from a command whose exit status the run recorded,
or from `git` in the run's worktree,
and each is named beside the figure.
The run's own files are kept in the scratch folder of the run that measured this page,
which expires a day after its last change:
the machine's stamped gate log,
its checks log,
its samples and its timeline,
the call's whole streamed output,
the ownership probe,
the destroy calls' output,
and the one repeat of the failing TypeScript file on this workstation.
The rented machine is destroyed,
`mise exec -- mvm --backend ovh list --prefix pg` answers
`no VM begins this round's prefix`,
and no failing test was mended.
