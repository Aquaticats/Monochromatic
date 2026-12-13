# systemd `Upholds=` starts the Git wrapper `0.6.1-alpha.97` propagation service again after a stop, so the reconciler's stop is canceled

Codex measured this at 2026-12-13T17:04:51+00:00 in an isolated local CachyOS guest
running kernel 7.3.5 with OpenZFS 2.4.4,
on the published handler `0.6.1-alpha.97`
(`toolchain.lock.json:615-649`,
whose `cargo:monochromatic-git-policy-cli` row reads `0.6.1-alpha.97`).
The evidence is incomplete and the record is unapproved.
It is a teardown sequencing problem on a mounted checkout,
so it changes no unit text and reopens no trigger choice.
No cutover was made on the workstation and no workstation state is described here.
The guest's own systemd version was not recorded.

## Symptom

A person stopped three units in sequence in the guest,
`zfs-zed.service` first,
then `checkout-propagation.service`,
then `reconcile-git-worktree-clone-mounts.service`.
The checkout was mounted and its plan was installed.

The last command printed one line.

```text
Job for reconcile-git-worktree-clone-mounts.service canceled.
```

After the sequence `systemctl list-jobs` printed nothing,
`zfs-zed.service` was inactive,
and both oneshot services were `active (exited)`.
The reconciler was up after a stop that the person had asked for.

## Root cause

The installed plan ties the checkout's mount unit to the propagation service in the direction
that keeps the service up.
The generator lives in
`package/git-policy/cli/src/the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/`,
and this record cites those files by their short names.

The mount unit's drop-in carries one line.
`propagation_unit_text.rs:111` builds that file and `propagation_unit_text.rs:118` writes
`Upholds=checkout-propagation.service` into it.
`boot_unit_names.rs:96` names the file `10-upholds-propagation.conf`
and `boot_unit_names.rs:155-162` puts it in `<the checkout's mount unit>.d/`.
The project chose this trigger as "Unit on the checkout's mount (Recommended)"
(`doc/decision/cli-git-zfs-checkout-propagation-repair.md:45-49`).

`Upholds=` runs from the mount unit toward the propagation service.
The [systemd 262 manual for `systemd.unit`][systemd-unit] describes the effect in these words.

```text
Configures dependencies similar to Wants=, but as long as this unit is up, all units listed in
Upholds= are started whenever found to be inactive or failed, and no job is queued for them. While
a Wants= dependency on another unit has a one-time effect when this units started, a Upholds=
dependency on it has a continuous effect, constantly restarting the unit if necessary. This is an
alternative to the Restart= setting of service units, to ensure they are kept running whatever
happens. The restart happens without delay, and usual per-unit rate-limit applies.
```

So a stop of `checkout-propagation.service` asks for a state the mount unit contradicts,
and the manager starts the service again with no command from the person.
`RemainAfterExit=yes` (`propagation_unit_text.rs:90`) makes `active (exited)` the service's normal up state,
so the mount unit decides when that state ends.
The direction is visible from the other side too,
`UpheldBy=` on the propagation service names the mount unit that upholds it.

The generator's own comment at `propagation_unit_text.rs:99-101` is narrower than that page.
It says `Upholds=` starts the service whenever the mount unit comes up and the service is not already active.
The manager also starts the service while the mount unit stays up,
which is what this run met,
and that wider behavior is what a teardown has to plan for.
The comment changes no byte of the file it describes.

A start of that service is itself a request aimed at the reconciler.
Its `ExecStart` is the following line (`propagation_unit_text.rs:75`,
written at `propagation_unit_text.rs:91`).

```text
ExecStart=/usr/bin/systemctl --no-block --no-ask-password reload-or-restart reconcile-git-worktree-clone-mounts.service
```

`--no-block` lets the service return as soon as the request is queued,
so the request outlives the start that made it.
A replacement mount produced one start of the propagation service and one reload of the gate in the guest measurement
(`doc/planning/cli-git-zfs-private-propagation-guest-measurements.md:142`).

In the measured run the two effects met.
The stop of the propagation service released the unit,
the mount unit's `Upholds=` started it again,
and that start asked for a reload or restart of the reconciler.
The reconciler's journal shows its stop beginning and a start following it,
and the client that had asked for the stop reported its job canceled.
The manager's own job merge was not read from source,
so this record states the order the guest recorded
and makes no claim about how the two jobs were combined.

Nothing else started the propagation service.
It has no `[Install]` section (`propagation_unit_text.rs:82-92`),
so no enabled copy exists,
and the design keeps it that way
(`doc/runbook/zfs-checkout-migration-and-boot-setup.md:1055-1057`).
`zfs-zed.service` was already stopped.
The provider's own reload drop-in (`boot_gate_unit_text.rs:172`) runs only when the provider starts,
and the provider did not start in this run.

## The order the guest journal recorded

The guest's PID 1 journal recorded these entries at 17:04:51 UTC,
in this order.
Each time is the seconds field of its entry.

- At `.540367` the manager finished stopping `zfs-zed.service`.
- At `.543575` it finished stopping `checkout-propagation.service`.
- At `.544612` it began starting `checkout-propagation.service`,
  with no command typed for it.
- At `.555492` it began stopping `reconcile-git-worktree-clone-mounts.service`.
- At `.560835` it finished starting `checkout-propagation.service`.
- At `.648310` it began starting `reconcile-git-worktree-clone-mounts.service`.
- At `.821875` it finished starting the reconciler.

Two readings of that order matter.
The propagation service came back 1 ms after its stop finished,
which is the mount unit's continuous dependency and nothing a person typed.
The reconciler's start arrived after its own stop began,
which is the request that the propagation service's start had queued.

## Diagnostics that show the dependency

The guest driver reads the loaded dependency back from the real manager,
including `Upholds` and `UpheldBy`
(`package/git-policy/cli/SPEC.md:11380-11388`).
Read the same properties before any stop.

```sh
# Run on the guest that holds the checkout's mount.
checkout=/home/zfs-step19-fixture/home/monochromatic-git-checkout
mount_unit=$(systemd-escape --path --suffix=mount "$checkout")
systemctl show --property=Upholds "$mount_unit"
systemctl show --property=UpheldBy checkout-propagation.service
systemctl show --property=DropInPaths,ExecStart,CanReload reconcile-git-worktree-clone-mounts.service
systemctl list-jobs
journalctl --boot --unit=checkout-propagation.service --unit=reconcile-git-worktree-clone-mounts.service --no-pager
```

A non-empty `Upholds` on the mount unit,
and an `UpheldBy` on the propagation service naming that mount unit,
mean a stop of the propagation service holds only until the mount unit notices the service is down.
An `ExecStart` containing `reload-or-restart` means every start of that service also speaks for the reconciler.
`systemctl list-jobs` taken during a stop shows which of the two units still has a job of its own.
The journal lines carry the millisecond order that terminal output hides,
because each `systemctl` call returns before the next one is typed.

## Rolling back while the installed plan stays in place

Codex measured this order at 2026-12-13T17:05:29+00:00 in the same guest.
One file left the manager's search path and every other file of the plan stayed.

1.  Read the drop-in first.
    It was a plain file,
    its text named `checkout-propagation.service`,
    and the mount unit's live `Upholds` named the same unit.
    A symlink or a file another owner wrote is a reason to stop and ask.
2.  Move only that generated drop-in
    (`/etc/systemd/system/<the checkout's mount unit>.d/10-upholds-propagation.conf`)
    to a private folder of your own on the guest's root disk,
    outside both pools.
    Write both paths in full before running the move.
    The guest driver keeps the same kind of copy under `/home/zfs-step19-fixture/before-checkout-migration`
    (`package/git-policy/cli/e2e/step-19-guest-arms/migration-boot-plan.ts:30`
    and `:58-66`),
    and its restore moves the temporary drop-in to that folder before it reloads (`:75-94`).
3.  Run `systemctl daemon-reload`.
4.  Read `Upholds` on the mount unit again.
    It was empty.
    The `UpheldBy` read is the same fact from the other side and was not recorded separately.
5.  Run `systemctl stop checkout-propagation.service`.
    It stayed stopped,
    because nothing upheld it any more.
6.  Run `systemctl stop reconcile-git-worktree-clone-mounts.service`.
7.  Read the result before doing anything else.

```sh
# Run after the drop-in has left the manager's search path and the reload has finished.
mount_unit=$(systemd-escape --path --suffix=mount /home/zfs-step19-fixture/home/monochromatic-git-checkout)
systemctl show --property=Upholds "$mount_unit"
systemctl show --property=UpheldBy checkout-propagation.service
systemctl stop checkout-propagation.service
systemctl stop reconcile-git-worktree-clone-mounts.service
systemctl show --property=ActiveState,Result checkout-propagation.service reconcile-git-worktree-clone-mounts.service
systemctl list-jobs
```

The measured read after those stops was the checkout still mounted,
both services `inactive (dead)` with `Result=success`,
`systemctl list-jobs` empty,
and no start of `zfs-zed.service`.

The order is the whole point.
Steps 2 and 3 remove the dependency before any stop,
so no stop can be undone and no unit can queue a request while it is coming back.
A stop that runs before the reload leaves the dependency in force,
which is the failure recorded in "Symptom".

This leaves the rest of the plan as installed,
including `reconcile-git-worktree-clone-mounts.service`,
its `zz-checkout-stop-failure-mode.conf`,
the provider drop-in on `zfs-mount.service`,
`checkout-propagation.service`,
and each nested dataset's unit
(`doc/runbook/zfs-checkout-migration-and-boot-setup.md:963-970`).
No unit text is edited and no other drop-in is touched.

The tradeoff is that the plan now re-arms nothing.
A replacement mount leaves the checkout shared until someone runs the gate or the drop-in returns,
and step 4's empty `Upholds` is the reading that says so.
Putting the plan back means copying the saved file to its own path,
running `systemctl daemon-reload`,
and reading `Upholds` and `UpheldBy` again.
Do not start the propagation service by hand for that.
The mount unit starts it at the next activation
(`doc/runbook/zfs-checkout-migration-and-boot-setup.md:1055-1057`).

## What does not work

- Stopping `checkout-propagation.service` while the checkout is mounted.
  The mount unit starts it again,
  1 ms after the stop finished in the measured run.
- Stopping the reconciler and leaving the trigger installed.
  That stop holds until the propagation service next starts,
  and every such start asks the reconciler for a reload or a restart.
  A replacement mount is one such start,
  and a stop of the propagation service is another.
- `systemctl disable checkout-propagation.service`.
  The unit carries no `[Install]` section (`propagation_unit_text.rs:82-92`),
  so `disable` has no symlink to remove and leaves `Upholds` as it was.
- Stopping the checkout's mount unit to end the dependency.
  Not measured here.
  It takes the checkout and every attached clone down,
  and the drop-in is read again at the next mount.
- Editing the drop-in in place.
  It leaves no copy of the original file,
  so the plan cannot be put back unchanged.
- Pushing through with repeated stop cycles.
  The manual gives those restarts a per-unit rate limit,
  and a unit that reaches it is refused with `start request repeated too quickly` until the window passes.

`package/git-policy/cli/doc/when-systemd-keeps-the-migration-path-after-rollback.md`
records that message from a mount unit's journal at line 22,
and describes a different incident at lines 70 to 80.
There a live dependency named a migrated path after a rollback,
and no unit was restarted against a typed stop.
Nothing in that record explains this run.

## Verification

- The version under test is the handler `0.6.1-alpha.97` from `toolchain.lock.json:615-649`,
  with kernel 7.3.5 and OpenZFS 2.4.4 in the guest.
  The guest's systemd version was not recorded,
  so the manual reading comes from systemd 262.2's installed `systemd.unit` page on this machine
  and from the published 262 page.
- The harness for a repeat is the read-back block in "Diagnostics that show the dependency"
  and the sequence in "Rolling back while the installed plan stays in place",
  run on a disposable guest whose checkout is mounted with the plan installed.
- The working catalog is the rollback after the drop-in left the search path and the manager reloaded.
  It was observed once,
  at 2026-12-13T17:05:29+00:00.
- The failing catalog is a stop of the propagation service with the drop-in installed.
  It was observed once,
  at 2026-12-13T17:04:51+00:00,
  with the message quoted in "Symptom".
- Nothing in this section was run in this session.
  No guest was started,
  no service was controlled,
  no `sudo` command ran,
  and no host was cut over.
  Each catalog holds one observation,
  so this record claims no rate,
  no spread and no repetition.
  The per-unit rate limit comes from the manual and was not measured here.

## Upstream filing decision

Nothing to add upstream,
and no tracker search ran because no filing was considered.

1.  Is it upstream's fault?
    No.
    The dependency did what its page says,
    and the cancellation is the manager following the dependency the plan gave it.
2.  Can upstream fix it?
    The behavior is the documented purpose of the setting.
3.  Are they supporting this use case?
    The page names the restart without delay as the reason the setting exists.
4.  Would the repo welcome our contribution?
    No change is proposed,
    so there is nothing to contribute.
5.  Will they likely fix it?
    No defect is reported.
6.  Have we prototyped a fix?
    None,
    because items 1 to 3 place the defect in our teardown order.

`.out-of-scope/` holds no entry for systemd,
so no exemption covers this topic,
and the decision rests on the six items in this section.

[systemd-unit]: https://www.freedesktop.org/software/systemd/man/262/systemd.unit.html#:~:text=are%20started%20whenever%20found%20to%20be%20inactive%20or%20failed
