# `doctor`'s route report on the checkout the page's migration made

Recorded 2026-12-04T22:29:07-05:00 by the round whose branch is
`test/git-policy-cli-doctor-reads-the-checkout-the-runbooks-migration-made-and-prints-the-route-it-serves`.
Unapproved and non-final:
the owner declares completion.

The boot setup's line this page reads as unknown now reads the plan and the machine,
and the arm writes the units before it reads them:
`doc/the-boot-setups-line-reads-the-plan-and-the-machine-2026-12-05.md`.

Plan step 19's guest arm runs the runbook's own migration commands on a layout the guest can throw away,
and the checkout the page's migration made stands in that guest between the page's
"Write the route's root-owned files" step and its "Roll back,
if a check fails" step.
No run had read `doctor`'s route report on that checkout,
so a report that answered there with a finding,
or with no section at all,
would have been met only after a person's first add had gone wrong
(`doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
"What this page has not shown";
`doc/handover/cli-git-rust-implementation.md`,
the guest arms no run has shown).

This page records that reading:
the state it rests on,
the driver's steps that reach it,
`doctor`'s whole answer on the migrated checkout,
the claims the arm requires and the lines it printed,
the three planted faults and what each proved,
and what this round did not run.
Every log named here is in the round's own folder,
which does not outlive the day,
so the lines a reader needs are quoted in this page.

## The state this reading rests on, on `main`

The section's marker is one constant,
`git monochromatic-git-policy-cli doctor: zfs route:`,
at `package/git-policy/cli/src/native/machine_route_facts/the_route_section.rs:72`.
The marker line it starts the section with is built at `:109`:
`{ROUTE_SECTION_MARKER} the checks below were answered from one gather of this machine's facts`.
The one line a gather that could not name the route's own layout prints is built at `:176`:
`{ROUTE_SECTION_MARKER} no check could be answered: <why>`.

The section is printed only where the checkout Git reports for the working directory stands on a ZFS dataset:
the verdict is computed at `package/git-policy/cli/src/native/health/doctor.rs:619` and `:620`,
and the two lines that decide it are `:641`,
the helper `host_route_section_with`,
and `:649`,
`false => String::new()`.
A checkout on another file system prints no route section at all,
which is why the migration's switch has to be in place before the reading means anything
(`SPEC.md:941`,
`SPEC.md:1026` to `:1032`).

One gather answers every line:
`doctor` calls `gather_the_machine_route_facts` once per run and passes its answer to `route_checks`,
which merged at `2a0a2933ec` (2026-12-04T17:14:06-05:00).
Nothing of the release code under those two folders has changed on `origin/main` since that merge.
The two commits the timestamped command answers are test and style commits of the round that added the section's
controls,
`96611cba89` (2026-12-04T19:52:24-05:00) and `4e54e072dc` (2026-12-04T20:45:13-05:00).

The command the brief names verbatim,
`git log --since=2026-12-04 --oneline origin/main -- <those two folders>`,
answers nothing at all.
That is git's own reading of a bare date rather than a fact about the tree:
`--since=2026-12-04` is read as that date at the clock's present time of day,
which was 2026-12-04T22:32:21-05:00 when it was typed,
so it asks for commits since 22:32 and both commits above stand before that.
`--since=2026-12-04T00:00:00` answers the two commits,
and a run of the bare form is stated here so the next reader does not mistake the empty answer for an unchanged folder.

The migration's own steps are `package/git-policy/cli/e2e/step-19-guest-arms/migration.ts:211` to `:225` and `:247`,
the steps `the-route-s-root-owned-files` and `roll-back`.
The first of them writes the route's configuration and records the migrated checkout at `:227`.
In this branch the same two steps stand at `:243` and `:277`,
with the reading between them.

## The driver's steps up to the migrated checkout

The round ran the driver's own steps,
each inside one machine rented for the round and destroyed by it,
and no step of it ran on a local guest.
The machine's name begins with the round's prefix `co-`.

```sh
# package/git-policy/cli, one machine rented for the round
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
node e2e/zfs-step-19-guest.ts create --name co-r1 --log-dir <the round's keep folder>/logs-step19
node e2e/zfs-step-19-guest.ts prepare --name co-r1 --log-dir <the same folder>
node e2e/zfs-step-19-guest.ts layout --name co-r1 --log-dir <the same folder>
node e2e/zfs-step-19-guest.ts build --name co-r1 --log-dir <the same folder>
node e2e/zfs-step-19-guest.ts migration --name co-r1 --log-dir <the same folder>
```

The driver's `all` step was not run:
it performs the boot arms first and stops at them until the round that mends their driver's reboot is merged.

What each step left,
from its own log:

- `create` ended 0 and made the machine from the catalogue's `Ubuntu 24.04`;
- `prepare` ended 0 and left the module this recipe built loaded:
  `zfs 2.4.4-1`,
  `spl 2.4.4-1`,
  kernel release `6.8.0-136-generic`;
- `layout` ended 0:
  the boot arms' own pool,
  checkout dataset,
  clone container and nested dataset;
- `build` ended 0:
  ``Finished `release` profile [optimized] target(s) in 11m 54s``,
  then the library test harness built in 12m 43s,
  and the release program installed at
  `/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets`;
- `migration` ended 0,
  and the driver printed one line,
  `zfs step 19 guest: step 'migration' finished`,
  and named the folder its logs are in.

## `doctor`'s whole answer on the migrated checkout

The reading runs the installed program's own words from inside the migrated checkout,
because the report's filesystem section describes the checkout Git reports for the working directory
(`SPEC.md`,
line 931).
The command is the person's:
the release answers the report for a start whose own name is not the zedlet's
(`worktree_clone_mount_handler/root_mode_names.rs`,
`root_mode_start`),
so the reading makes a folder whose `git` is a link to the installed program and runs
`git monochromatic-git-policy-cli doctor` with that folder first on `PATH`.
Both of the shapes the brief and the first two attempts used are refused,
and their logs are kept:

- `/usr/libexec/... monochromatic-git-policy-cli doctor` answers,
  with status 2,
  ``monochromatic-git-policy-cli zfs-root: `doctor` is an argument this start does not take: under this file's own name
  only no argument, `--help` and `--version` are answered``
  (`reading-attempt-1-the-zedlet-name-refuses-doctor.log`);
- `git monochromatic-git-policy-cli doctor` with the machine's real `git` answers
  `git: 'doctor' is not a git command` (`reading-attempt-2-git-doctor-is-not-a-git-command.log`),
  because a real `git` starts `git-monochromatic-git-policy-cli` with the words after the subcommand.

The two lines above are the round's finding about the brief's step 3 and about the release's own gate,
not about the migration:
what a person reads after the page is `git monochromatic-git-policy-cli doctor`,
and that is what the arm runs.

`doctor` ended with status 0,
and the section is on standard error,
under its marker.
The count of check lines is 31,
taken from the report by this command,
which answers the same number over the kept log:

```sh
# package/git-policy/cli, over the kept answer of the green run
grep --count '^zfs: ' <the round's keep folder>/logs/the-report-on-the-migrated-checkout-green.log
```

The section,
whole,
as the run printed it
(`the-report-on-the-migrated-checkout-green.log`):

```text
git monochromatic-git-policy-cli doctor: zfs route: the checks below were answered from one gather of this machine's facts
zfs: device: pass: /dev/zfs is there and this account opened it
zfs: abi: pass: the loaded module's layout matches this build's request contract (release 2.4.4-1; base type information 6101041 bytes, module type information 580298 bytes)
zfs: pool: pass: pool zfsstep19mig answers with GUID 1316073783892730188
zfs: checkout-dataset: pass: `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout` carries the properties its role requires
zfs: checkout-snapdir: pass: `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout`'s `snapdir` is `disabled`, so the kernel refuses a snapshot directory's name on the checkout dataset, whose `.zfs/snapshot` an account browsing the checkout meets
zfs: container-dataset: pass: `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` carries the properties its role requires
zfs: container-snapdir: pass: `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets`'s `snapdir` is `disabled`, so the kernel refuses a snapshot directory's name on the clone container, whose value every clone below it inherits, so this one setting is what hides each clone's `.zfs/snapshot` as well
zfs: key: pass: every key is loaded (2 encrypted dataset(s) read)
zfs: clone-properties: pass: 0 clone(s) carry `mountpoint=legacy`, `setuid=off` and `devices=off`
zfs: checkout-mount: pass: `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout` is mounted at /home/zfs-step19-migration/Monochromatic (mount id 65) and this caller's table holds it
zfs: checkout-propagation: pass: the checkout's mount (id 65) is private
zfs: nested-reachability: pass: 0 dataset(s) mounted under the checkout path are reachable through its mount
zfs: parent-identity: unknown: `.parent` could not be read (the recorded worktree clone slot identities are missing: the store folder /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities is not there. Nothing is mounted onto a clone slot until the setup run has made that folder and recorded the `.claude/worktrees` parent identity in it. Ways forward: run the repository's setup as root, which makes the folder mode 0755 and publishes `.parent`, and run the command again; or, when the folder was moved, restore the administrator's copy of it.), so the parent's identity is unproved
zfs: store-entries: pass: the store lists 0 entries: 0 record(s) (0 slot(s) and no parent record)
zfs: staging-forms: pass: no known staging form is in the store
zfs: unknown-dot-entry: pass: every dot entry is `.parent` or one of the two known staging forms
zfs: delegation: finding: grant: 9 decided permission(s) are not granted to the account: `snapshot` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -l -u 0 snapshot zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout); `clone` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -d -u 0 clone zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout); `mount` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -d -u 0 mount zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout); `destroy` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout` (zfs allow -d -u 0 destroy zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout); `create` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -l -u 0 create zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `mount` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -l -u 0 mount zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `mount` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -d -u 0 mount zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `userprop` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -d -u 0 userprop zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets); `destroy` on `zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets` (zfs allow -d -u 0 destroy zfsstep19mig/ROOT/cos/home/monochromatic-git-worktree-clone-datasets)
zfs: handler-installation: finding: installation: /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets is not a regular file (a symbolic link)
zfs: root-modes: pass: the one executable answers all 5 root modes this route needs
zfs: handler-configuration: pass: /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc is root's, mode 0644, and parses
zfs: handler-folders: finding: folder: /run/git-worktree-clone-mount-results is not there, so no record or receipt can be read through it
zfs: zed-wiring: finding: enablement: /lib/systemd/system/zfs-zed.service is installed and no wants link enables it, so the route's zedlet never runs; enabling it would also run the other zedlets this report lists: none besides the route's own
zfs: readiness: pass: this boot's record says the pool and checkout are ready (sweep: finished)
zfs: unresolved-requests: pass: 0 clone request(s) are each answered by a receipt of this boot
zfs: staging-folder: pass: no staging folder stands under /root/.cache
zfs: staging-bind-propagation: pass: no staging bind is live
zfs: cancel-command: pass: the cancel command is built: `usage: git monochromatic-git-policy-cli cancel-worktree-removal <slot>`. `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` proves the slot, the clone and the removal's records under the clone's removal claim, settles what the removal's destruction plan already destroyed, and asks the handler for one `mount` request that puts the clone back at its slot; it destroys nothing, forces no unmount, ends no holder, and refuses where the clone's head is gone or a destroy outcome is unknown
zfs: boot-protection: unknown: the checkout's covered entry was not read, so whether its underlay is protected is unproved: the entry of `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service` could not be read (this gather reads the machine's own route facts, and the checkout's covered entry is plan step 19's to read), so whether the checkout's underlay is protected is unknown. Nothing was attached, mounted or changed. Ways forward: read the path by hand as root with `stat --format='%d %i %u %a %A'` and confirm it exists and is reachable; a path that is gone needs the migration or a restore before it is served.
zfs: service-unit: unknown: the boot setup's answer is unproved because /etc/systemd/system/reconcile-git-worktree-clone-mounts.service (this gather reads the machine's own route facts, and the boot setup's files are plan step 19's to install and read) could not be read
zfs: backup-coverage: unknown: step 19's backup coverage arm is not built, so which paths the configured backup job can see, whether it crosses the ZFS boundary at the checkout, and whether the checkout and its configuration restore with origins still pinned are all unread, and no value this build holds answers them
zfs: sanoid: unknown: this gather reads the machine's own route facts, and Sanoid's coverage is plan step 20's to compare
git monochromatic-git-policy-cli doctor: zfs route: this build gathers no managed clone's facts, so no clone's state, registration, managed lock, binding record, removal plan, snapshots, origin, retention, blocked removal or holders is printed here
git monochromatic-git-policy-cli doctor: zfs route: the two known staging forms were not removed: the recorded worktree clone slot identities are missing: the store folder /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities is not there. Nothing is mounted onto a clone slot until the setup run has made that folder and recorded the `.claude/worktrees` parent identity in it. Ways forward: run the repository's setup as root, which makes the folder mode 0755 and publishes `.parent`, and run the command again; or, when the folder was moved, restore the administrator's copy of it.
```

The five lines the driver's marker list requires,
whole:

```text
STEP19-MIGRATION-DOCTOR section=stands-under-the-marker
STEP19-MIGRATION-DOCTOR one-line-per-check=31
STEP19-MIGRATION-DOCTOR boot-setup-line=unknown-with-its-own-words
STEP19-MIGRATION-DOCTOR checkout-dataset=zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout
STEP19-MIGRATION-DOCTOR exit-status=0
```

The four `finding` lines and the five `unknown` lines are the ones in the section above,
each with its check's name and its own words,
and the run prints one `not-a-pass` line for each of them beside these five.

## What the section answers, and what it does not

Four checks voice a finding on this checkout,
and each is the route's own answer about the layout the page's commands made,
not a fault of the arm:

- `delegation` names nine decided permissions the account is not granted on the two datasets the page created,
  with the `zfs allow` command for each,
  because the page creates the migrated datasets without the delegation the boot setup's layout grants;
- `handler-installation` finds `/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets` a symbolic link rather
  than the regular file the route installs,
  which is the link `installTheProgram` makes for ZED;
- `handler-folders` finds `/run/git-worktree-clone-mount-results` absent,
  because nothing ran the handler on this boot;
- `zed-wiring` finds `zfs-zed.service` installed and not enabled.

Five checks answer unknown,
and the boot setup's is the one the page's last step promises a person most:

- `parent-identity`:
  the store folder is not there,
  so `.parent` could not be read;
- `boot-protection`:
  the covered entry is stated to be a later step's fact;
- `service-unit`:
  the boot setup's line answers unknown,
  `this gather reads the machine's own route facts, and the boot setup's files are plan step 19's to install and read`.
  This is the round's finding about the report's content:
  `SPEC.md:1026` to `:1032` says the boot setup's line reads the gate,
  the files beside it and the datasets measured under the checkout,
  and names the provider,
  the two bounds and the installed files' identity.
  The live gather states all of that as not read (`machine_route_facts/the_facts_a_later_step_owns.rs:111` to `:120`,
  `THE_BOOT_SETUP_IS_A_LATER_STEPS_FACT` at `:75`),
  so on a migrated checkout the line a person needs most is unknown and names no provider,
  bound or file;
- `backup-coverage`:
  the arm is not built,
  by the design;
- `sanoid`:
  the comparison is plan step 20's.

The exit status is 0 with four findings and five unknowns in the section,
which is `SPEC.md`'s own sentence that the section never changes the exit status.

## The claims the arm requires, and where each holds

1. The section stands under its marker,
   and the line `no check could be answered` stands nowhere.
   `section=stands-under-the-marker`.
2. It carries one line per check,
   in `SPEC.md`'s order,
   each spelled `zfs: <check>: pass`,
   `finding` or `unknown`.
   `one-line-per-check=31`,
   against the list of 31 names the arm derives from the design.
3. The boot setup's line names the provider,
   the two bounds and the installed files' identity,
   or it is a finding or an unknown the run reports in the line's own words.
   `boot-setup-line=unknown-with-its-own-words`,
   quoted above.
4. The checkout's own dataset line names the dataset the page's migration made.
   `checkout-dataset=zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout`.

The exit status is the fifth line the driver requires,
and it reads 0.

A run that printed less fails the run:
the driver's `requireMarkers` refuses a log that lacks any of the five lines,
which is why every control below ends with no `finished` line from the driver.

A green run after the three faults printed the same 31 names in the same order and the same five markers,
and its section's lines are identical to the first green run's once the pool's GUID and the mount id are normalised
(`logs/the-report-on-the-migrated-checkout-green-after-the-three-faults.log`).

## The three planted faults

Each was an uncommitted change inside the rented machine,
never a commit on any branch,
and each was put back there before the step ended.
The fault is named by `STEP19_MIGRATION_DOCTOR_FAULT` in the driver's own environment.

### `the-configuration-names-the-boot-checkout`

The route's configuration was pointed at the boot layout's own checkout,
which is a real dataset on this machine,
and put back from the copy the step saved before it rewrote anything.

It went red on the dataset line,
and on nothing else:

```text
STEP19-MIGRATION-DOCTOR section=stands-under-the-marker
STEP19-MIGRATION-DOCTOR one-line-per-check=31
STEP19-MIGRATION-DOCTOR checkout-dataset=RED-no-line-names-zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout
```

and the line it refused reads
``zfs: checkout-dataset: pass: `zfsstep19/ROOT/home/monochromatic-git-checkout` carries the properties its role requires``
(`control-a-configuration-names-the-boot-checkout-red.log`).
The put-back line is in the log:
`+ cp /root/step19-configuration-as-the-page-wrote-it.jsonc /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc`.

### `the-record-is-taken-away`

The checkout record `/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json` was removed before
`doctor` ran,
and put back from the copy the step saved.

The arm stayed green,
and the section did not change by a byte.
Its 31 lines are identical to the green run's once the pool's GUID and the mount id are normalised
(`logs/control-b-the-record-taken-away-green-no-line-changed.log.section-normalised`,
and the `diff` of it against the green run's normalised section exits 0).

That is the round's finding about the record:
no check of the report reads it.
The record is what the boot gate's own modes read
(`worktree_clone_mount_handler/record_checkout_mode.rs`,
`mount_path_descendant_mode.rs`),
and the report's gather never opens it,
so a person who loses the record learns nothing of it from the report.
The brief expected this fault to be red and to name the check that lost its proof;
no check holds that proof today.

### `one-check-line-is-dropped`

The crate's own builder of the section was patched to print one check's line fewer,
the release program was built again and installed,
and after the red line the build's own bytes went back and the program was built and installed once more:

```text
STEP19-MIGRATION-DOCTOR one-line-per-check=RED check-lines=30 expected=31
```

The section printed 30 lines and the count failed first,
which is what the brief asks for
(`control-c-one-check-line-dropped-red-on-the-count.log`).
Each rebuild is in the log:
``Finished `release` profile [optimized] target(s) in 4m 12s`` before the red line and
``Finished `release` profile [optimized] target(s) in 4m 14s`` after it.

The first attempt at this fault stopped before the patch's guard was satisfied,
because the crate's own builder already holds the word the guard counted,
and its log is kept as `control-c-attempt-1-the-guard-counted-the-word.log`.
That stop left the guest's source patched,
so the fault now records the build's own bytes once and rewrites the source from that copy on every run.
The guest's file was put back by hand to the build's bytes,
and `sha256sum` of it and of this worktree's copy both read
`57cf13873e9dc342816d8b45850ed75665b6e9198256f94def234f9b6c40132e`.

## What this round touched

- `package/git-policy/cli/e2e/step-19-guest-arms/migration.ts`:
  the step table takes the reading between the page's root-owned-files step and its rollback,
  the two configuration texts are written once,
  and a step's log carries the lines the driver requires and a bound of its own.
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-doctor-report.ts` (new):
  the reading,
  its four claims,
  its five markers and the three faults.
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-layout-names.ts` (new):
  the names the page's steps and the reading share,
  moved out so the step table's file stays under its line bound.
- this page.

No release code,
no page command of the runbook,
no `steps.ts`,
no `run-every-arm.ts`,
no `boot.ts`,
`layout.ts`,
`fixture.ts`,
no `mise.toml` and no `doc/handover/` or `doc/decision/` file is changed.
Nothing is registered in `steps.ts` or `run-every-arm.ts`:
the reading runs inside the `migration` step,
which one `all` run already performs.

## The crate's own checks on the round's machine

The round's first machine,
whose name began with `co-`,
held two things at once:
the driver's step 19 layout,
whose pool `zfsstep19` is imported and whose checkout dataset
`zfsstep19/ROOT/home/monochromatic-git-checkout` stands mounted for the boot arms,
and the crate's own tests,
run on that same machine.

That is one machine too few for one crate control.
`machine_route_facts::the_machines_route_facts::tests::a_layout_the_gather_cannot_name_answers_the_refusal`
removes the configuration file and expects the gather to refuse,
because the release falls back to the process's own mount table when no file names a layout.
On that machine the fallback found the driver's layout dataset,
mounted at `/home/zfs-step19-fixture/home/monochromatic-git-checkout`,
so the gather answered a layout and the control's `expect` failed at
`package/git-policy/cli/src/native/machine_route_facts/the_machines_route_facts_tests.rs:182`:
`a layout nobody named is a refusal`
(`logs-machine/machine-1-co-r1-test-machine_route_facts-1-failed-22-not-run.log`).
The measurement that names the cause,
on that machine:

```text
zfsstep19/ROOT/home/monochromatic-git-checkout	/home/zfs-step19-fixture/home/monochromatic-git-checkout	yes
/home/zfs-step19-fixture/home/monochromatic-git-checkout zfsstep19/ROOT/home/monochromatic-git-checkout zfs
```

It is not a fault of this branch's Rust:
this branch changes no file under `package/git-policy/cli/src`
(`git diff --stat origin/main -- package/git-policy/cli/src` is empty after the merge of `origin/main`),
and the control and the gather are byte-identical to `main`'s.
It is what running the crate's tests on the machine that also holds the driver's layout does.

That first run stopped at the failure and left 22 of its 57 tests unrun,
which is why the round then destroyed that machine and ran the crate's checks on a second,
rented for the round and destroyed by it,
whose name began with the same `co-` prefix and whose mount table held no such dataset.
The second machine's runs,
and their summary lines,
are below.

## What was run, and what was not

On the second machine,
from this worktree:

- `native:rented:check`,
  which ended 0 with ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 57s``;
- `native:rented:clippy`,
  which ended 0 with ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 38s``
  (`logs-machine/machine-2-co-r2-clippy-green.log`);
- `native:rented:test` over `machine_route_facts::`,
  which ended 0 with `Summary [   0.180s] 57 tests run: 57 passed, 12543 skipped`
  (`logs-machine/machine-2-co-r2-test-machine_route_facts-green.log`),
  and the control this section's predecessor failed stands green in it:
  `PASS [   0.048s] (28/57) monochromatic-git-policy-cli machine_route_facts::the_machines_route_facts::tests::a_layout_the_gather_cannot_name_answers_the_refusal`;
- `native:rented:test:binary` over `doctor`,
  which ended 0 with `Summary [   1.345s] 8 tests run: 8 passed, 1535 skipped`
  (`logs-machine/machine-2-co-r2-test-binary-doctor-green.log`),
  eight `PASS` lines including `zfs_doctor_route_guest::zfs_doctor_route_guest_three_groups_and_each_finding`
  and `subvolume::the_doctor_ends_with_the_filesystem_section_and_keeps_its_status`;
- `native:rented:destroy`,
  which printed `'co-r2' is destroyed and nothing of it is left`.

Both runs of the test task carry `--no-fail-fast` in their own cargo line
(`bin/native-rented-machine-command.ts`,
`NO_FAIL_FAST_WORD`),
so a failure cancels nothing and the summary counts every test the filter reaches.

Two more runs of this package's own TypeScript tests are red on `main`'s tree as this branch holds it,
and neither is this branch's:

- `bin/native-planted-controls.unit.test.ts` fails its `plantedControls` group,
  `every control replaces text that occurs exactly once and names a test that exists`,
  with `only in actual: "the candidate pathspec of a name that is not UTF-8 keeps its exact bytes: its text occurs 0 times
  in src/native/commit/commit_transaction.rs"`
  (`logs/planted-controls-list-stale-on-main-red.log`).
  The control still names the line `25d09397fd` (2026-12-04T16:39:52-05:00) took out of that file,
  `refactor(candidate): a commit lists its candidates with one listing of the index it staged`,
  and that line stands in the file's parent commit and nowhere after it.
  This branch changes no file under `package/git-policy/cli/src`,
  so it is `main`'s list that is stale;
- the whole `native:test:unit` task stops at that one file,
  ending 1 with its last line naming it,
  `test files failed: .../package/git-policy/cli/bin/native-planted-controls.unit.test.ts`
  (`logs/whole-unit-suite-planted-controls-list-stale-on-main-red.log`).
  Its log holds 271 `[PASS]` lines and no other failure.
  It is not fixed here,
  because the fix belongs to the round that owns that control's list.

Not run:

- the driver's `all`,
  which stops at the boot arms until the round that mends their driver's reboot is merged;
- no whole container gate and no release;
- the reading has not been run inside an `all` run,
  where the boot arms run before it.
  Its expected 31 names hold while the store lists no slot,
  which is the state the migration's own layout writes;
  a boot arm that recorded a slot in the store first would add one `slot-identity` line and the count would fail the
  run.
  That is a state to read on the run that first performs `all` after the reboot mend,
  and it is open here.
