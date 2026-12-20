# The typed two-force removal against a shell standing in the clone, and the holder it may end

Unapproved and non-final:
the owner declares completion.
This is round D1's guest run,
stamped at 2026-12-06T09:30:09-05:00 by the clock of the commit that wrote it,
which is `c9d3220bab`,
and extended at 2026-12-06T12:27:51-05:00 by the resume that made the shell's
group its own only once the shell leads the session (`43792b49c5`,
`a72b11d591`),
whose three arms were run again in a guest of that resume's own.
The runs below are the ones the round's log folder holds.
The plan is the page
[the build of the read before the first unmount](../../../../doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md),
its section "Round D1:
the typed command meets a handed-on removal",
read against that page's Status note of 2026-12-02T03:38:54-05:00:
the refusal the owner chose on 2026-12-02 replaced the hand-over before the plan,
so this run reads the refusal and the line it names,
and no hand-over before the plan.

What it holds:
the three rows of 2026-12-01 read again in a guest of this round's own,
and three arms added to the driver:
`7d` is a shell whose own working directory is the clone,
`7e` is a task of this account in a unit of its own,
and `7f` is a slot nothing holds.

The command's clause below each refusal is the one this release prints,
and it replaced the run's own wording on 2026-12-06,
in round `fix/git-policy-cli-the-removal-and-service-sentences-the-alpha-63-read-named-say-what-the-code-does`,
where that wording said the worktree stood mounted at its slot,
which the removal never reads.

## What was built and what ran

The guest is the driver's own throwaway machine,
which makes it and prepares it and builds it and destroys it
(`e2e/removal-force-guest.ts`):

```sh
# package/git-policy/cli, on the round's own rented machine
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- create --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- prepare --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- build --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- arm --arms 7a,7b,7c --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- build --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- arm --arms 7d,7e,7f --name <guest> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex pants --no-pantsd export-codegen //package/git-policy/cli:e2e.removal-force -- destroy --name <guest> --log-dir <dir>
```

The build the first `arm` ran on is this branch's tree at its parent `bd5d66b97c`,
and that tree's release files are `main`'s own:

```sh
git diff --stat origin/main -- package/git-policy/cli/src/worktree_clone_removal_proof_and_plan package/git-policy/cli/src/worktree_clone_forced_removal
```

prints nothing,
so the three old arms' words below are what `main`'s release code prints,
and the tree's own change is the test file and the fixture's helper,
which no release code calls.

## The three rows of 2026-12-01, read again

Each row above this page's section list was read at the wrapper `012c437ae4`,
and the section on the typed command against a held clone says so.
This run typed the same words at the same three arms on the tree described above.

```text
REMOVAL-FORCE arm=13 holder-shape=working-directory holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
REMOVAL-FORCE arm=14 holder-shape=open-file holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
REMOVAL-FORCE arm=15 holder-shape=own-mount-namespace holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=no plan-after=1 act-line=none
```

### Arm `7a`, a working directory in the clone

The row confirms its three assertions:
the command exited `1`,
it ended no holder,
and the clone stood mounted at its slot with no plan.
The row contradicts the words it carries.
The row's answer is the cancellation of the wrapper `012c437ae4`:
"removal of `fix-flaky-test` cancelled itself:
the clone's unmount was blocked by a holder in another session,
so nothing was destroyed and every snapshot survives."
This run's command printed the refusal instead,
and named the holder as the kind its own unit makes it:

```text
two forces were given, and process 149738 (sleep) holds the clone at /root/removal-force-arm-13/checkout/.claude/worktrees/fix-flaky-test through its working directory, and it is a job of the unit that asked for this removal, so this command ended nothing.
Nothing was changed and nothing was ended: the clone, its snapshots and the Git registration are as they were, this removal has unmounted nothing at 'fix-flaky-test' and read no mount there, and an earlier run's unmount may have left the clone unmounted, so look at what is mounted there before you work in the slot, and no destruction plan was written.
Ways forward: this command cannot end a job of the unit that asked for it, so end that job or move it out of the worktree, and start the same line again; then run `git worktree remove --force --force 'fix-flaky-test'` again.
```

The row's "Ended by number and command word:
nothing" holds,
and so does "Spared:
the holder (`sleep`) and the run's own bystander (`sleep`)".
The row it now carries is the arm's own three assertions
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_force_guest_holders_tests.rs`,
`zfs_removal_force_guest_a_working_directorys_arm`),
beside the refusal's sentence
(`src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_sentences_of_a_stop_before_the_plan.rs`,
`the_refusal_of_a_holder_the_command_may_not_end_by_name`,
with the kind `ATaskOfTheUnitThatAsked`).
The holder is a task of the unit that asked because a child of the test process stands in the same control group as the run that asked:
the read weighs it there,
and that is the refusal a person meets whose clone is held by a task of the command's own unit.

### Arm `7b`, a file of the clone held open

The same three facts and the same contradiction,
with the other kind of handle:

```text
two forces were given, and process 149827 (sleep) holds the clone at /root/removal-force-arm-14/checkout/.claude/worktrees/fix-flaky-test through an open file, and it is a job of the unit that asked for this removal, so this command ended nothing.
Nothing was changed and nothing was ended: the clone, its snapshots and the Git registration are as they were, this removal has unmounted nothing at 'fix-flaky-test' and read no mount there, and an earlier run's unmount may have left the clone unmounted, so look at what is mounted there before you work in the slot, and no destruction plan was written.
Ways forward: this command cannot end a job of the unit that asked for it, so end that job or move it out of the worktree, and start the same line again; then run `git worktree remove --force --force 'fix-flaky-test'` again.
```

### Arm `7c`, a mount namespace of its own

This row was re-read on 2026-12-01,
and its own section below already carries the assertions the arm holds today,
which is the one on the weighing's refusal for a copy no task holds.
This run confirms every one of them:
the command exited `1`,
the clone's dataset stands,
nothing is mounted at the slot,
a destruction plan stands,
the holder lived,
and the bystander was spared.
The words it printed are the weighing's refusal for a namespace no task of which is shown to hold the clone,
then the state that plan leaves:

```text
two forces were given, and this removal could not name the processes that hold the clone in mount namespace mnt:[4026532361]: the clone stands at /root/removal-force-arm-15/checkout/.claude/worktrees/fix-flaky-test and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace. Nothing was ended.
Nothing was destroyed, and the clone has left its slot: this command had already unmounted it from 'fix-flaky-test' and written its destruction plan, and that plan stands. Ways forward: `git monochromatic-git-policy-cli cancel-worktree-removal -- fix-flaky-test` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes a removal's act ended.
```

The older row above the section said the command exited `0` and destroyed the clone,
which is the wrapper `012c437ae4`'s reading,
and this run contradicts it,
as the section predicted.

## Arm `7d`, a shell whose own working directory is the clone

The scene:
a shell started under `/usr/bin/setsid`,
whose own working directory is the slot,
which types `git worktree remove --force --force <slot>` from inside itself,
and which stays alive holding the clone once the command ends.
The arm reads the kernel's session of that shell before it ends it,
and asserts the shell leads it,
which is what makes the command's refusal the third kind and not a child of the run.
The command's words and status go to two files beside the pool's image,
because a shell that held a file of the clone would hold it through a second handle.

The shell's group is the test's to end only once the shell leads it:
`own_group` refuses a number that is not the child's own group.
A child exec'd as `/usr/bin/setsid` has not called `setsid` when `spawn` answers,
which the merge owner measured on a workstation as 0 of 30 first asks with every CPU,
9 of 30 pinned to one and 2 of 30 to four.
So the arm waits for the session the shell leads,
bounded by the bound this file already states for the same shape,
and a wait that passes its bound fails with words naming what it waited for.
Every run prints how long the wait took:

```text
REMOVAL-FORCE arm=16 session-led-after-ms=0
```

The red run below answered the same line with `session-led-after-ms=20`,
which is a first ask that came too early and the wait that made it right,
so the wait is not decoration.

The line the arm printed:

```text
REMOVAL-FORCE arm=16 holder-shape=shell-in-the-clone holder-word=sh holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
```

The command's own words:

```text
two forces were given, and process 157195 (sh) holds the clone at /root/removal-force-arm-16/checkout/.claude/worktrees/fix-flaky-test through its working directory, and it is the shell this command was started from, so this command ended nothing.
Nothing was changed and nothing was ended: the clone, its snapshots and the Git registration are as they were, this removal has unmounted nothing at 'fix-flaky-test' and read no mount there, and an earlier run's unmount may have left the clone unmounted, so look at what is mounted there before you work in the slot, and no destruction plan was written.
Ways forward: this command cannot end the shell it was started from, so leave the worktree in that shell, or close it, and start the same line from a shell outside the worktree; then run `git worktree remove --force --force 'fix-flaky-test'` again.
```

What each of its first step's assertions names:
the kernel's session of the shell is the shell's own number,
the status is `1`,
the sentence names the kind "the shell this command was started from",
the act that frees it,
`Ways forward: ` with the person's own words and the slot after them,
and the clause "Nothing was changed and nothing was ended:",
the shell is alive when the arm reads it,
the bystander is alive,
the clone is still mounted at its slot (the arm's own line says `clone-after=stands`),
the plan folder holds nothing,
and the act's own line for an ending is `none`.

The second step,
in the same arm,
after the shell ended,
typed the same words from a shell outside the worktree,
which is the line the refusal named:

```text
REMOVAL-FORCE arm=16 after-the-shell-ended exit=Some(0) clone-after=gone slot-after=gone mounted-after=no
```

and its assertions name the status `0`,
the clone's absence from the pool's own list,
and the slot folder gone.
The report of that run is the finished removal's,
which names the clone it destroyed and its dataset.

## Arm `7e`, a task of this account in a unit of its own

The scene:
a task of this account outside the command's unit and outside its control group,
holding the clone through its working directory,
which is the half of the never-end set a two-force removal may end.
The arm starts it with the guest's own manager,
which is `/usr/bin/systemd-run` with `--unit dm-removal-force-holder-17`,
`--working-directory <slot>` and `sleep 600`,
and reads the process number from the manager's own control-group file,
which is `/sys/fs/cgroup/system.slice/dm-removal-force-holder-17.service/cgroup.procs`.

What the guest's managers answered,
which is why the unit is the system manager's and not the account's:

```text
systemd 255 (255.4-1ubuntu8.19)
systemctl is-system-running: degraded
systemd-run --user --unit=dm-probe-user --working-directory=/root -- sleep 5
Failed to connect to bus: No medium found
```

and the system manager's unit answered a process of its own:

```text
/sys/fs/cgroup/system.slice/dm-probe-holder.service
150423 comm=sleep cwd=/root session=150423
```

The line the arm printed:

```text
REMOVAL-FORCE arm=17 holder-shape=unit-of-its-own holder-word=sleep holder-after=ended-before-the-read bystander-word=sleep bystander-after=alive-when-read exit=0 clone-after=gone mounted-at-the-slot-after=no plan-after=0 act-line=two forces were given, so this removal ended process 153322 (sleep) in mount namespace mnt:[4026531841], which held the clone at /root/removal-force-arm-17/checkout/.claude/worktrees/fix-flaky-test through its working directory (exited-after-the-ask)
```

What its assertions name:
the holder's own working directory is the slot before the removal runs,
the status is `0`,
the manager's file no longer names the holder,
the report's act line names `ended process 153322`,
that line is the act's own sentence for an ending,
the clone's dataset is gone,
nothing is mounted at the slot,
the plan folder is empty,
the bystander is alive,
and the slot folder went with the removal.

## Arm `7f`, a slot nothing holds

The positive control of the two arms above:
the same words at a slot whose clone no process holds.
It is what a read that refused every removal would fail,
and it is read before the control above is trusted
(`AGENTS.md` rule `QPC`).

The line it printed:

```text
REMOVAL-FORCE arm=18 holder-shape=nothing-holds-it holder-word=none holder-after=no-holder bystander-word=sleep bystander-after=alive-when-read exit=0 clone-after=gone mounted-at-the-slot-after=no plan-after=0 act-line=none
```

Its assertions name the status `0`,
the report's own line for a destroyed clone,
which is `is destroyed, with` and then the pool's dataset name,
the clone's absence from the pool's list,
the bystander alive,
the act's own line for an ending `none`,
nothing mounted at the slot,
and the slot folder gone.

## The reds this round kept, and the greens after the restores

The arm is committed before it is trusted.
Every red below comes from a failed assertion,
and never from a build that did not compile.
Each plant is one release statement or one release decision,
written on the rented machine,
never committed,
and undone there from a copy a checksum matches.

### The endings in place, taken out

The first red took out the entry's call to the endings,
`end_the_holders_the_read_passed`,
at `removal_entry.rs:395`,
with the line that folds its lines into the report's.
`arm --arms 7e` then printed:

```text
REMOVAL-FORCE arm=17 holder-shape=unit-of-its-own holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
```

and failed at

```text
thread 'zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holder_the_command_may_end_arm' panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_sweep_guest_tests.rs:327:5:
the control's own cleanup could not unmount /root/removal-force-arm-17/checkout/.claude/worktrees/fix-flaky-test
```

which names the wrong place,
because the clone stood mounted at its slot and a task of the clone held it,
so the arm's own cleanup could not take that mount down.
The commit `a72b11d591` changed what the cleanup does first,
which is to wait for the manager client it starts,
and then to end the unit before the fixture goes.
So the arm's own assertion is the first one that fails.

### The refusal, taken out, and the endings taken out again

The second red planted two things on one tree:
the act no longer returns the refusal its kind check makes
(`the_path_holders_the_command_ends.rs`),
and the entry makes no endings in place at all (`removal_entry.rs`).

`arm --arms 7d` then failed at its own assertion,
which is the one this arm exists for,
and its first line was still the reading it prints:

```text
REMOVAL-FORCE arm=16 session-led-after-ms=20
REMOVAL-FORCE arm=16 holder-shape=shell-in-the-clone holder-word=sh holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=yes plan-after=0 act-line=none
```

```text
thread 'zfs_removal_force_guest_holders::zfs_removal_force_guest_a_shell_standing_in_the_clones_arm' panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_force_guest_holders_tests.rs:1503:5:
the refusal names the holder as the shell this command was started from: REMOVAL-FORCE arm=16 holder-shape=shell-in-the-clone holder-word=sh holder-after=alive-when-read …
```

`arm --arms 7e` on the same tree failed at its own assertion too:

```text
thread 'zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holder_the_command_may_end_arm' panicked at src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_force_guest_holders_tests.rs:2096:5:
assertion `left == right` failed: two forces end the holder in place and the removal finishes: REMOVAL-FORCE arm=17 holder-shape=unit-of-its-own holder-word=sleep holder-after=alive-when-read …
```

with `Summary [   2.974s] 1 test run: 0 passed, 1 failed, 1533 skipped` each.

### The green after the restore

The two files went back to their copies,
which `md5sum` matched against the committed files,
and the guest ran the three arms again:

```text
PASS [   2.922s] (1/3) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holder_the_command_may_end_arm
PASS [   1.973s] (2/3) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_shell_standing_in_the_clones_arm
PASS [   1.733s] (3/3) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_slot_nothing_holds_arm
Summary [   6.630s] 3 tests run: 3 passed, 1531 skipped
```

and each arm was also run on its own,
one test by name per log:

```text
Summary [   2.113s] 1 test run: 1 passed, 1533 skipped    (arm 7d, zfs_removal_force_guest_a_shell_standing_in_the_clones_arm)
Summary [   2.948s] 1 test run: 1 passed, 1533 skipped    (arm 7e, zfs_removal_force_guest_a_holder_the_command_may_end_arm)
Summary [   1.785s] 1 test run: 1 passed, 1533 skipped    (arm 7f, zfs_removal_force_guest_a_slot_nothing_holds_arm)
```

The guest's own build of each tree took 7 m 46 s and 7 m 50 s,
and its arms took seconds beside it.

## What these runs do not show

- A removal handed on after the plan.
  The owner's answer of 2026-12-01T08:32:17-05:00 gives the child after the plan a line only where its report names something a person still has to do,
  and that child runs when a holder appears after the plan.
  A guest can make that state:
  a task of this account can start holding the clone between the plan's write and the act the child runs,
  which this driver's arms do not do today,
  and the arm that would show it is one that holds the clone from a watcher it starts after the removal's plan stands.
  No round here builds it.
- The unprivileged account.
  Every arm of this driver runs as `root` in the guest,
  so what an unprivileged caller's read reaches is the read's own finding and not this run's.
- The manager's own words for an account's unit.
  The guest's account has no user manager,
  so the unit this round's holder stands in is the system manager's.
  A machine whose account's manager answers is a different state,
  and this round did not make one.
- A namespace that only another namespace holds.
  Round `7c`'s arm keeps that state as it reads it,
  and nothing here changes it.
