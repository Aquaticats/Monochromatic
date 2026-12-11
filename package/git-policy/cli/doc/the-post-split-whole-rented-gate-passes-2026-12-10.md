# The post-split whole rented gate passes, run once on a rented machine, 2026-12-10

Unapproved and non-final:
a Pi run measured this page's subject and the owner declares completion.
It is one run of the whole gate and no more,
and nothing named here was mended by the run that measured it.

## What was gated

`ce58775a3e168acef79e6e01301d586179c19a3f`,
whose committer time is `2026-12-11T00:11:32-05:00`,
the tip of `main`,
which `git rev-parse HEAD`,
`git rev-parse main` and `git rev-parse origin/main` all answer,
and which no tag names
 (`git tag --points-at HEAD` prints nothing).

It stands past the commit the previous gate gated,
`bc9a0f00bdcddbe42f00526b80e9500dbed92b8e`,
by 19 commits,
11 of them on the first-parent chain and 4 of them merges,
and past `monochromatic-git-policy-cli-v0.6.1-alpha.67` by 4,268
 (measured:
`git rev-list --count <commit>..HEAD`,
`git rev-list --first-parent --count`,
`git rev-list --merges --count`).

Every fix the round's brief names stands in this tree,
and each was checked with `git merge-base --is-ancestor <commit> HEAD`,
which answered 0 for all nine:

- `d193cf690c`,
  the decided placement row for this file:
  `the_background_commit_helper/landing_commits/owed_index_record_report.rs`,
  which stands at
  `package/git-policy/cli/layout-placement/decided/native__the_background_commit_helper__landing_commits.json:2`;
- `5056818af8`,
  the bound of the `btrfs subvolume show` wait in
  `package/git-policy/cli/src/converting_the_main_checkout/subvolume_no_data_is_lost_tests.rs`;
- `c94a5373f9`,
  the `markdown/semantic-line-breaks` errors of one doc comment,
  in this file:
  `service_timing_log_entry.rs`;
- `6167d61d63`,
  `0d9f9ab214`,
  `df78440ac5` and `4728132592`,
  the lifted crates' Clippy warnings,
  feature forwarding and rustfmt drift;
- `d596bb8898`,
  the issue 6898 fix that moved the gate's own scratch out of this folder:
  `node_modules/.monochromatic`;
- `bc9a0f00bd`,
  the `lint:oxlint` run that cleared 2,226 warnings and 1,070 errors.

`main` moved after the run:
five commits stand past the gated commit
 (`git rev-list --count ce58775a3e..main` answers 5),
the last of them `70ffa2481c`,
whose committer time is `2026-12-11T00:57:29-05:00`,
and one of them changes this crate's tests:
`39bd4bd00e`,
which asserts the commands the forced removal's guest arms print.
So this page's green covers the gated commit's tree and no other,
and it says nothing about the crate as `main` stands now.

## The two refusals of the previous run, mended

The gate of 2026-12-10 before these fixes refused two checks
(`doc/the-post-split-gate-after-the-fixes-refuses-two-checks-2026-12-10.md`).
Both answered here:

- `test:unit` exited 0 on the machine.
  The suite the previous run's log named as its one failing file,
  `the two readers of the placement data`,
  printed `[PASS]` at `2026-12-11T05:21:16Z` in the machine's checks log,
  and the same file answered exit 0 on this workstation,
  run on this commit and no other:

  ```sh
  # package/git-policy/cli: the one unit file the 2026-12-10 gate refused, rerun on this commit
  mise run //package/git-policy/cli:test:unit -- package/git-policy/cli/bin/the-two-readers-of-the-placement-data-place-every-file-alike.unit.test.ts
  ```

  It prints the seven tests of that file and exits 0 in 7.9 s.
- The source guard refused one unbounded `.output()`,
  inside this helper:
  `btrfs_subvolume_show`.
  The guard itself passed:
  `checking_the_source_tree_against_the_rules::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`
  stands in the suite's log as `... ok`,
  and the helper now waits within `CHILD_TEST_DEADLINE`.

The checks log holds 390 `[PASS]` suites and no `[FAIL]` line
 (measured:
 `grep -c '\[PASS\]'` and `grep -c '\[FAIL\]'`).

## The command as run, and its status

One call,
on a machine the call made itself,
whose name begins with the round's prefix `gg`:

```sh
# package/git-policy/cli: the whole gate on a rented machine, one call
mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix gg --flavor c3-16-flex gg-gate-1
```

It ran in the round's own cgroup,
wide enough for `mvm`'s threads,
which a 1 GiB scope with 32 tasks was not on 2026-12-10
(`doc/the-post-split-gate-after-the-fixes-refuses-two-checks-2026-12-10.md`):

```sh
# the round's cgroup around the call
systemd-run --user --scope --quiet --slice=agent-work.slice --expand-environment=no \
  -p CPUQuota=250% -p MemoryMax=4G -p TasksMax=1024 -p IOWeight=1 \
  mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix gg --flavor c3-16-flex gg-gate-1
```

Status:
**0**,
the call's own,
2,092 s after this workstation started it at `2026-12-11T00:15:32-05:00`,
and its last line reads `CALL-EXIT=0`.

The machine was made from the catalogue's `Ubuntu 26.04`,
whose kernel it answered as `7.0.0-28-generic`,
sized `c3-16-flex`,
which `mise exec -- mvm --backend ovh list --prefix gg` prints as
`gg-gate-1                active  (8 vCPUs, 16 GiB)  in BHS5`,
and its containers booted from
`docker.io/cachyos/cachyos-v3:latest (f13681d171c4a484c9acb93c13eedb815ebaa6eefe3158d632d47bb668052e41)`,
whose loader reports `x86-64-v3` and not `x86-64-v4`.

## Each stage's status, as the machine stamped it

The stamped log's own lines,
in the order the machine wrote them:

```text
1796966729 stage pid-namespace controls: 301.01 s, status 0
1796966769 stage base image: 24.56 s, status 0
1796967050 stage compile: 280.95 s, status 0
1796968132 stage suite: 1081.65 s, status 0
1796968210 stage clippy: 77.76 s, status 0
1796968210 GATE-END=0
```

All five stages answered 0,
the four PID-namespace controls ran on the machine and passed 4 of 4,
and the end mark the call's own status is read from reads `GATE-END=0`.

The call's own summary:

```text
stage image build: 24 s
stage compile: 268 s
stage suite: 1081 s
stage clippy: 76 s
gate wall time: 1481 s
gate status: 0
highest memory in use: 7932 MiB, from the machine's own /proc/meminfo
pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite's container started
check test:unit: exit 0
check lint:types: exit 0
check lint:oxlint: exit 0
```

The summary's stage lengths are whole seconds taken once a second while each container ran,
and the stamped log's carry hundredths,
so the compile reads 268 s in one and 280.95 s in the other.
The summary's `gate wall time` is the stamped log's last line minus its first,
which leaves out the 301 s the four controls took before the gate program wrote anything.

The machine's own timeline,
in its order:

```text
1796966406 unpack-start
1796966410 unpack-end
1796966410 install-start
1796966416 install-end
1796966416 checks-start
1796966428 gate-start
1796968210 gate-status
1796968210 checks-end
```

Read on the machine's clock,
the same marks name these seconds:

```text
2026-12-11T05:20:06Z  unpack-start
2026-12-11T05:20:10Z  unpack-end
2026-12-11T05:20:10Z  install-start
2026-12-11T05:20:16Z  install-end
2026-12-11T05:20:16Z  checks-start
2026-12-11T05:20:28Z  gate-start
2026-12-11T05:50:10Z  gate-status
2026-12-11T05:50:10Z  checks-end
```

So the three checks started at `05:20:16Z`,
the gate started at `05:20:28Z`,
and the gate's end mark and the checks' end stand together at `05:50:10Z`.

## The checks' own end marks

The machine stamped one mark per check,
in this order:

```text
1796966426 CHECKS-END: lint:types 0
1796966536 CHECKS-END: lint:oxlint 0
1796966550 CHECKS-END: test:unit 0
```

`lint:oxlint` printed its own counts:

```text
Found 0 warnings and 0 errors.
Finished in 106.0s on 715 files with 492 rules using 8 threads.
```

## The suite's counts

nextest's own lines:

```text
    Starting 13695 tests across 4 binaries (59 tests skipped)
     Summary [1080.207s] 13695 tests run: 13695 passed (6 slow), 59 skipped
```

The log holds each test's own line once as the container wrote it and once in the copy the step dumped,
so the count above was read twice over and both readings agree:
13,695 distinct test names stand on lines ending `... ok`,
which is the number the summary line names as run.

Two measures of the same log agree that nothing failed:
`grep -c '^\s*FAIL \['` answers 0,
and `grep -c 'error: test failed'` answers 0.
79 lines in the log name a panic,
every one of them inside a test the summary counts as passed
 (measured:
`grep -cE 'panicked at|thread .* panicked'` answers 79,
and no `FAIL` status line stands anywhere in the log);
they are what fixtures that exercise a panic print,
not failures of this run.

The log's numbered lines carry a nextest number for only 3,696 of the 13,695 tests,
so this page counts names and not numbers,
and it does not read a per-binary count from them.

The four controls that mount a procfs of a PID namespace of their own never run in the suite's container:
they ran on the machine before any container started,
the step printed `PID NAMESPACE CONTROLS RAN: 4 of 4`,
and the suite printed four `PID NAMESPACE CONTROL NOT RUN` lines,
one per control,
each naming this run's own step on the machine as the place it ran.

## Issue 6898's line, and the folder it was refused

The line is gone from this run.
`grep -c EACCES` answers 0 for the machine's gate log,
0 for its checks log,
and 0 for the call's whole streamed output,
and `grep -c "logger file sink"` answers 0 for all three.
No line of the three names `node_modules/.monochromatic` at all
 (measured:
`grep -c` answers 0 for each).

The machine was asked for the folder's owner and mode before it was destroyed,
and answered:

```text
ubuntu ubuntu 700 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
writable ubuntu
```

So the folder the account was refused at `2026-12-10` is the account's own at mode 700,
and its `test -w` answers yes.

## What the gate does not run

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
- Controls whose fixture the machine's filesystem cannot give them print a `NOT RUN` line and pass.
  This log names 46 distinct btrfs controls it did not run,
  9 for ZFS,
  28 for clones,
  1 for a group,
  1 for a label and 2 for owners,
  and no `STRACE CONTROL NOT RUN` line at all.
  `native:test:host:btrfs` is the task that runs the btrfs controls,
  and no rented call starts it.

## The machine's removal

One destroy call,
and the listing read before and after it:

```sh
# package/git-policy/cli: the round's own destroy, which ends every machine of the prefix
mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix gg destroy gg-gate-1
# and the listing each side of it
mise exec -- mvm --backend ovh list --prefix gg
```

The destroy call exited 0 and ended its output:

```text
git-policy rented machine: ending 'gg-gate-1', which the prefix 'gg-' holds
git-policy rented machine: nothing of the prefix 'gg-' is left standing: 1 ended, and the listing read again named none
```

The listing before it answered

```text
gg-gate-1                active  (8 vCPUs, 16 GiB)  in BHS5
other rounds' machines are not shown: their names do not begin this round's prefix (2 left out)
```

and the listing after it answered

```text
no VM begins this round's prefix
```

so no machine of this round's prefix stands.

## What this page rests on

Every figure here is copied from the run's own logs,
from a command whose exit status the run recorded,
or from `git` in the run's worktree,
and each is named beside the figure.
The run kept these files in the `keep/` folder of its scratch folder,
which expires a day after its last change:

- the machine's stamped gate log,
  its checks log,
  its timeline and its once-a-second samples,
  read off the machine before it was destroyed;
- the call's whole streamed output;
- `suite-counts.txt`,
  the per-log counting of names,
  `... ok` lines and failure marks above;
- the listing before the destroy,
  the destroy call's output,
  and the listing after it;
- the folder probe,
  and the workstation's own run of the one `test:unit` file.

The rented machine is destroyed,
and no failing check was mended by the run that measured this page.

## This page's own lint and render

This file answers the repository linter with no finding and renders with no warning:

```sh
# the page alone, under the repository's own configuration and a zero warning threshold
monochromatic-lint --max-warnings 0 \
  package/git-policy/cli/doc/the-post-split-whole-rented-gate-passes-2026-12-10.md
# and its render
pandoc --from=gfm --to=html5 \
  package/git-policy/cli/doc/the-post-split-whole-rented-gate-passes-2026-12-10.md
```

The lint exits 0 and prints nothing.
`pandoc` exits 0,
writes nothing to standard error,
and answers a page whose title renders,
with its 13 sections,
17 code blocks and 21 list items.

## The package's own linter is red, apart from this page

The package-wide task this page's rule is read from is red on this commit,
for reasons that stand outside the gate's four steps:

```sh
# the package's own linter, which the rented gate never runs
mise run //package/git-policy/cli:lint:monochromatic-lint
```

It exits 1 and prints one error and 21,429 warnings:

- the rule that refuses it is `rust/file-order-in-folder`,
  and it names this file:
  `package/git-policy/cli/src/lib.rs:31`,
  which holds `extern crate self as git_policy_cli;`;
  `git blame` names `668e2ee936` for that line,
  and it stood in `src/native/lib.rs` before the split moved it;
- 21,425 of the warnings are `markdown/semantic-line-breaks-at-no-boundary`,
  a class the configuration reports at `warn` by the owner's decision of 2026-11-28,
  and the task's `--max-warnings 0` turns each one into a failure;
  1,547 of them stand in `SPEC.md`,
  495 in `README.md`,
  and the rest over 3,067 other files of this package;
- 3 are `rust/require-rustdoc`,
  and 1 says the `rust/avoidable-closure` rule ran nothing,
  because the Dylint driver for the pinned nightly is absent on this workstation.

None of those is a finding of this page,
none is one of the gate's steps,
and no run measured here mended one.

## Open items

- This page is unapproved and non-final:
  the owner declares a gate's result final.
- The gate of this commit is green in one run.
  A second run on this machine's host pressure was not made,
  so no reading here says that a repeat answers the same.
- The package's `lint:monochromatic-lint` task is red on this commit,
  for the `src/lib.rs` `extern crate` line and the warning class named in its own section above.
  The gate's green says nothing about it,
  because the gate runs Clippy,
  the suite,
  `lint:types` and `lint:oxlint`,
  and no monochromatic-lint step.
