# The whole rented gate after every wrapper merge, run once on a rented machine, 2026-12-11

Unapproved and non-final:
a Pi run measured this page's subject and the owner declares completion.
It is one run of the whole gate and no more,
and nothing named here was mended by the run that measured it.

## What was gated

`5172327aec7b2fa5484d2789ab35523fe1009d76`,
whose committer time is `2026-12-11T06:26:25-05:00`,
the tip of `main`,
which `git rev-parse HEAD`,
`git rev-parse main` and `git rev-parse origin/main` all answer,
and which no tag names
 (`git tag --points-at HEAD` prints nothing).

It stands past the commit the previous whole rented gate gated,
`ced9ff389e`,
by 32 commits,
8 of them on the first-parent chain and 5 of them merges
 (measured:
`git rev-list --count ced9ff389e..HEAD`,
`git rev-list --first-parent --count ced9ff389e..HEAD`,
`git rev-list --merges --count ced9ff389e..HEAD`).
The page that run left is `package/git-policy/cli/doc/the-post-split-whole-rented-gate-passes-2026-12-10.md`.

Every wrapper merge the round's brief names stands in this tree,
and each was checked with `git merge-base --is-ancestor <commit> HEAD`,
which answered 0 for all five:

- `70ffa2481c`,
  the round of `#6936`,
  the merge of `fix/git-policy-cli-issue-6936-forced-removal-guest-arm-literals`,
  which updated the six stale forced-removal guest command literals;
- `2f3074d577`,
  the round of `#6793`,
  the merge of `feat/git-policy-cli-root-holder-scan-at-every-removal`,
  where root's holder read runs at every removal,
  and the scan is filed beside the receipt at each removal's unmount turn;
- `0d990ac8b5`,
  the round of `#6380`,
  the merge of `test/git-policy-cli-issue-6380-empty-tree-matrix`,
  which holds the checked-out-branch Git-built controls
  and the 288-cell perturbed empty-tree commit matrix;
- `bad2baff2c` and `b844617e1b`,
  the rounds of `#6474`,
  the merges of `fix/git-policy-cli-owned-children-zfs-holder-sweep-unmount-guests`
  and `fix/git-policy-cli-owned-children-zfs-add-and-grants-guests`,
  which moved the last unowned ZFS guest child starts onto `spawn_owned`.

The ledger those rounds emptied holds one line and no other
 (`package/git-policy/cli/src/source_guard/test_children_not_yet_owned.txt`):

```text
# package/git-policy/cli/src/source_guard/test_children_not_yet_owned.txt, the line the file holds
running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git_tests.rs | the control proves the fixture ends the fake Git a failed test left, so its child must outlive the test thread
```

That line is the permanent exception the round kept,
and the file's own header says the guard fails on a bare start the ledger does not name
and on a line whose site the file no longer holds.
The guard read it in this run and passed,
which is the measured half of what `#6474` set out to reach.
The two lines below are the log's own,
with the epoch second each line begins with dropped and nothing else changed:

```text
PASS [   3.367s] (  834/13704) monochromatic-git-policy-cli checking_the_source_tree_against_the_rules::test_children_owned_tests::no_test_file_starts_a_child_it_does_not_own
PASS [   2.209s] (  821/13704) monochromatic-git-policy-cli checking_the_source_tree_against_the_rules::test_children_owned_tests::no_test_file_signals_the_process_the_run_shares
```

## The command as run, and its status

One call,
on a machine the call made itself,
whose name begins with the round's prefix `fg`:

```sh
# package/git-policy/cli: the whole gate on a rented machine, one call
mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix fg --flavor c3-16-flex fg-gate-1
```

It ran inside the round's own cgroup,
whose 250 percent of a CPU and 4 GiB are what `mvm`'s threads and the call's own children need:

```sh
# the round's cgroup around the call
systemd-run --user --scope --quiet --slice=agent-work.slice --expand-environment=no \
  -p CPUQuota=250% -p MemoryMax=4G -p TasksMax=1024 -p IOWeight=1 \
  mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix fg --flavor c3-16-flex fg-gate-1
```

Status:
**0**,
the call's own status,
after 2,079 s:
the workstation started it at `2026-12-11T06:29:57-05:00`
and its last streamed line stands at `2026-12-11T07:04:36-05:00`.

The call made `fg-gate-1` at `c3-16-flex`,
which `mise exec -- mvm --backend ovh list --prefix fg` printed before the destroy as

```text
fg-gate-1                active  (8 vCPUs, 16 GiB)  in BHS5
```

and whose first lines read:

```text
git-policy rented gate: 'fg-gate-1' is made from the catalogue's Ubuntu 26.04, the image whose kernel answers NS_GET_ID and statmount(2)'s source; its procfs rule still refuses a procfs of a namespace's own (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)
git-policy rented gate: 'fg-gate-1' is made at c3-16-flex
git-policy rented gate: the machine boots kernel 7.0.0-28-generic, which is the kernel its containers run on and the one the gate's controls ask
```

The machine answered `7.0.0-28-generic` again when its account was asked for it.
Its containers booted from
`docker.io/cachyos/cachyos-v3:latest (f13681d171c4a484c9acb93c13eedb815ebaa6eefe3158d632d47bb668052e41)`,
whose loader reports `x86-64-v3` and not `x86-64-v4`.

## Each stage's status, as the machine stamped it

The stamped log's own lines,
in the order the machine wrote them:

```text
1796989175 stage pid-namespace controls: 306.45 s, status 0
1796989214 stage base image: 23.87 s, status 0
1796989496 stage compile: 282.79 s, status 0
1796990584 stage suite: 1087.35 s, status 0
1796990663 stage clippy: 79.03 s, status 0
1796990663 GATE-END=0
```

All five stages answered 0,
the four PID-namespace controls ran on the machine and passed 4 of 4,
Clippy ran with warnings denied and answered 0,
and the end mark the call's own status is read from reads `GATE-END=0`.

The call's own summary:

```text
stage image build: 23 s
stage compile: 274 s
stage suite: 1086 s
stage clippy: 78 s
gate wall time: 1488 s
gate status: 0
highest memory in use: 8049 MiB, from the machine's own /proc/meminfo
pid-namespace controls: 4 of 4 passed outside the containers on the machine, before the suite's container started
check test:unit: exit 0
check lint:types: exit 0
check lint:oxlint: exit 0
```

The summary's stage lengths are whole seconds taken once a second while each container ran,
and the stamped log's carry hundredths,
so the compile reads 274 s in one and 282.79 s in the other.
The summary's `gate wall time` is the stamped log's last line minus its first,
which leaves out the 306 s the four controls took before the gate program wrote anything.

The memory figure was read a second way and agrees:
the highest second column of `rented-samples.txt` is 8,049 MiB over 1,732 once-a-second samples
 (measured:
`awk '{if ($2+0 > m) m=$2+0} END {print m}'`).

The machine's own timeline holds one `<epoch second> <mark>` line per step.
The second column here is each epoch read as UTC with `date -u -d @<epoch>`:

```text
1796988845 2026-12-11T11:34:05Z  unpack-start
1796988849 2026-12-11T11:34:09Z  unpack-end
1796988849 2026-12-11T11:34:09Z  install-start
1796988856 2026-12-11T11:34:16Z  install-end
1796988856 2026-12-11T11:34:16Z  checks-start
1796988868 2026-12-11T11:34:28Z  gate-start
1796990663 2026-12-11T12:04:23Z  gate-status
1796990663 2026-12-11T12:04:23Z  checks-end
```

So the three checks started at `11:34:16Z`,
the gate started at `11:34:28Z`,
and the gate's end mark and the checks' end stand together at `12:04:23Z`.

## The checks' own end marks

The machine stamped one mark per check,
in this order:

```text
1796988864 CHECKS-END: lint:types 0
1796988976 CHECKS-END: lint:oxlint 0
1796988992 CHECKS-END: test:unit 0
```

All three answered 0,
and `lint:oxlint` printed its own counts:

```text
Found 0 warnings and 0 errors.
Finished in 107.5s on 715 files with 492 rules using 8 threads.
```

The checks log holds 390 `[PASS]` suites and no `[FAIL]` line
 (measured:
`grep -c '\[PASS\]'` and `grep -c '\[FAIL\]'`).

## The suite's counts

nextest's own lines:

```text
    Starting 13704 tests across 4 binaries (65 tests skipped)
     Summary [1085.930s] 13704 tests run: 13704 passed (6 slow), 65 skipped
```

The log holds each test's own line once as the container wrote it and once in the copy the step dumped,
so the count above was read twice over:
27,402 lines carry a `PASS` mark,
over 13,704 distinct test names,
13,698 of which stand twice and 6 once.
The number of distinct names is the number the summary line names as run.

Two measures of the same log agree that nothing failed:
`grep -cE '^[0-9]+ +FAIL \['` answers 0,
and `grep -c 'error: test failed'` answers 0.
79 lines in the log name a panic,
and no `FAIL` status line stands anywhere in the log,
so every one of them printed from inside a test the summary counts as passed.

The four controls that mount a procfs of a PID namespace of their own never run in the suite's container:
they ran on the machine before any container started,
the step printed `PID NAMESPACE CONTROLS RAN: 4 of 4`,
and the suite printed four `PID NAMESPACE CONTROL NOT RUN` lines,
one per control,
each naming this run's own step on the machine as the place it ran.

### The three rounds' own tests, as the log names them

Every line quoted in this subsection is the log's own,
with the epoch second it begins with dropped and nothing else changed.

`#6936`'s forced-removal guest arms stand as 19 distinct passing test names,
every one of them beginning `zfs_removal_force_guest`:

```text
PASS [   0.007s] (13667/13704) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holders_namespaces_arm
PASS [   0.006s] (13666/13704) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holder_the_command_may_end_arm
PASS [   0.006s] (13672/13704) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_lock_and_changes::zfs_removal_force_guest_a_modified_file_arm
PASS [   0.008s] (13661/13704) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_arms::zfs_removal_force_guest_a_clone_the_wrapper_cannot_prove_arm
```

`#6793`'s three holder-scan controls pass,
and their names say what the round changed:

```text
PASS [   0.014s] ( 5742/13704) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_before_the_first_mount_call::tests::a_forced_removal_files_the_scan_file_its_wrappers_reader_accepts
PASS [   0.013s] ( 5747/13704) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_before_the_first_mount_call::tests::an_ordinary_removal_files_the_scan_and_goes_on
PASS [   0.014s] ( 5748/13704) monochromatic-git-policy-cli removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_before_the_first_mount_call::tests::an_ordinary_removal_refuses_a_holder_the_scan_named
```

`#6380`'s named road controls pass,
among them the Git-built checked-out-branch cases the issue asked for:

```text
PASS [   0.712s] (13023/13704) monochromatic-git-policy-cli::native_binary private_index_lost::a_commit_on_a_checked_out_branch_that_git_builds_left_alone_lands_the_edit
PASS [   0.576s] (13024/13704) monochromatic-git-policy-cli::native_binary private_index_lost::a_commit_on_a_checked_out_branch_whose_private_index_went_before_git_starts_refuses_and_lands_nothing
```

Its 288-cell matrix is a measurement and not a control:
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_empty_tree_commit_matrix_tests.rs`
marks each of its six test functions `#[ignore]`,
so none of the six ran here,
and no line of the log names one of them
 (measured:
`grep -c 'the_empty_tree_matrix_of_the_'` answers 0).
Its exact counts and the cells it ran elsewhere are in
`package/git-policy/cli/doc/empty-tree-commit-matrix-of-issue-6380-2026-12-11.md`.

## Issue 6898's line, and the folder it was refused

The line is gone from this run.
`grep -c EACCES` answers 0 for the machine's gate log,
0 for its checks log,
and 0 for the call's whole streamed output,
and `grep -c "logger file sink"` answers 0 for all three.
No line of the three names `node_modules/.monochromatic` at all
 (measured:
`grep -c 'node_modules/.monochromatic'` answers 0 for each).

The machine was asked for the folder's owner and mode before it was destroyed,
and answered:

```text
ubuntu ubuntu 700 /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli/node_modules/.monochromatic
writable
```

so the folder the account was refused at `2026-12-10` is the account's own at mode 700,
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
  This log names 249 distinct btrfs controls it did not run,
  11 real-btrfs controls whose `CLI_GIT_REAL_BTRFS_ROOT` was not set,
  35 clone controls whose fixture root could not reflink a file,
  9 ZFS controls,
  2 owner controls,
  1 group control,
  1 label control,
  and no `STRACE CONTROL NOT RUN` line at all
   (measured:
  distinct control names after `CONTROL NOT RUN:` in lines of each family).
- `native:test:host:btrfs` is the task that runs the btrfs controls,
  and no rented call starts it.

## The machine's removal

One destroy call,
and the listing read each side of it:

```sh
# package/git-policy/cli: the round's own destroy, which ends every machine of the prefix
mise exec -- mise run //package/git-policy/cli:native:rented:gate \
  -- --backend ovh --prefix fg destroy fg-gate-1
# and the whole account's listing, which counts no round's machines apart
mise exec -- mvm list --backend ovh
```

The destroy call exited 0 and ended its output:

```text
git-policy rented machine: ending 'fg-gate-1', which the prefix 'fg-' holds
git-policy rented machine: nothing of the prefix 'fg-' is left standing: 1 ended, and the listing read again named none
```

The listing before it answered one machine of the prefix,
which the section on the command quotes,
and the listing after it answered

```text
no VMs found
```

for the whole account,
and

```text
no VM begins this round's prefix
```

for `--prefix fg`.
So no machine of this round stands,
and no other machine stands on the account either.

## What this page rests on

Every figure here is copied from the run's own logs,
from a command whose exit status the run recorded,
or from `git` in the run's worktree,
and each is named beside the figure.
The run kept these files in the `keep/` folder of its scratch folder,
which expires a day after its last change:

- `rented-gate.log`,
  20,880,711 bytes,
  every line the gate printed with the machine's epoch second in front of it;
- `rented-checks.log`,
  222,912 bytes,
  the three checks' own lines,
  stamped the same way;
- `rented-timeline.log`,
  185 bytes,
  and `rented-samples.txt`,
  63,962 bytes;
- `gate-call-stream.log`,
  21,319,516 bytes,
  the call's whole streamed output;
- `pre-run-state.txt` and `mvm-list-before.txt`,
  the gated commit,
  its committer time,
  its ancestors and the account's listing before the call;
- `machine-listing-and-probe.txt` and `destroy-and-listing-after.txt`,
  the listing,
  the folder probe,
  the destroy call and the listing after it;
- `lint-positive-control.log`,
  the run of the repository linter on `package/git-policy/cli/SPEC.md`,
  which exited 1 on 1,547 findings of one rule,
  so a clean exit on this page is a measurement and not a silent pass
   (measured:
  `wc --lines` and a count of the `severity` each line names).

The rented machine is destroyed,
and no failing check was mended by the run that measured this page.

## This page's own lint and render

This file answers the repository linter with no finding and renders with no warning:

```sh
# the page alone, under the repository's own configuration and a zero warning threshold
monochromatic-lint --max-warnings 0 \
  package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md
# and its render
pandoc --from=gfm --to=html5 \
  package/git-policy/cli/doc/the-post-split-whole-rented-gate-after-all-merges-2026-12-11.md
```

The lint exits 0 and prints nothing.
`pandoc` exits 0,
writes nothing to standard error,
and answers a page whose title renders,
with its 11 second-level sections,
its 1 third-level section,
21 code blocks and 17 list items
 (measured:
`pandoc`'s output read for its `h2` and `h3` headings and its `pre` and `li` elements).

## Open items

- This page is unapproved and non-final:
  the owner declares a gate's result final.
- The gate of this commit is green in one run.
  A second run was not made,
  so no reading here says that a repeat answers the same.
- The package-wide `lint:monochromatic-lint` task is not one of the gate's checks,
  so this page says nothing about it.
