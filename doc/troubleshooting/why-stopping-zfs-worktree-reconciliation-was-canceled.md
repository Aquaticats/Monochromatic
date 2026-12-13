# Why a stop of ZFS worktree reconciliation was canceled

Codex reproduced this in a disposable CachyOS guest at 2026-12-13T17:04:51+00:00
and tested the rollback order at 2026-12-13T17:05:29+00:00.
Pi on DeepSeek traced the unit definitions.
This is a working record pending owner review.
The guest ran systemd `262.2-1-arch`,
kernel `7.3.5`,
OpenZFS `2.4.4` and the published Git handler `0.6.1-alpha.97`.
The workstation stayed on its original layout.

## Symptom

With the checkout mounted and its generated units installed,
Codex stopped `zfs-zed.service`,
then `checkout-propagation.service`,
then `reconcile-git-worktree-clone-mounts.service`.
The last `systemctl stop` reported the following.

```text
Job for reconcile-git-worktree-clone-mounts.service canceled.
```

After the refusal `systemctl list-jobs` reported an empty list with `No jobs running.`.
The event daemon was inactive.
Both worktree services were `active (exited)`.
An empty job list does not prove either service is down.

## What started the service again

While the checkout mount is active,
its `10-upholds-propagation.conf` tells systemd to keep `checkout-propagation.service` up.
See `Upholds=` in the installed `systemd.unit(5)` manual.
The manager can start the service again after a stop without another mount event.
The service also has `BindsTo=` on the mount and `RemainAfterExit=yes`.
It needs no separate enablement.

The generated start command asks the manager to reload or restart reconciliation without waiting.

```text
ExecStart=/usr/bin/systemctl --no-block --no-ask-password reload-or-restart reconcile-git-worktree-clone-mounts.service
```

See `propagation_unit_text.rs` and `boot_unit_names.rs` in the Git wrapper's boot unit generator.
The [mount replacement measurements][replacement] also saw a propagation start and a reconciliation reload.

The guest system journal showed this sequence during the second beginning at 2026-12-13T17:04:51+00:00.
The fractions identify entries in the journal.

- At `.540367` the event daemon had stopped.
- At `.543575` the propagation service stopped and at `.544612` it began starting again.
- At `.555492` the reconciler started stopping.
- At `.560835` the propagation service finished starting.
- At `.648310` reconciliation began starting and at `.821875` it finished.

The journal establishes the order.
It does not show how the manager combined the overlapping jobs.

## Check the dependencies

Use the absolute checkout path from the installed plan.
Capture the current state before any switch,
including the drop-in's contents and whether it already existed.

```sh
# doc/troubleshooting/why-stopping-zfs-worktree-reconciliation-was-canceled.md
mount_unit=$(systemd-escape --path --suffix=mount "$checkout")
systemctl show --property=Upholds,DropInPaths "$mount_unit"
systemctl show --property=UpheldBy,BindsTo,ExecStart checkout-propagation.service
systemctl show --property=ActiveState,SubState,Result reconcile-git-worktree-clone-mounts.service
systemctl list-jobs
```

## Roll back while the checkout stays mounted

Keep sessions closed and follow the [checkout rollback procedure][rollback].
Do not interrupt an event daemon that other datasets rely on.
Stop if its previous state or the ownership of any changed file is unknown.

1.  Compare the installed file in `/etc/systemd/system/` under the checkout mount's `.mount.d/` directory
    against the generated plan and the pre-switch inventory.
    Move only this switch's verified `10-upholds-propagation.conf` out of the manager's search path.
    Preserve its bytes and ownership for recovery.
2.  Run `sudo --non-interactive systemctl daemon-reload`.
    Repeat the dependency checks.
    Confirm the mount no longer upholds the propagation service and check the inverse `UpheldBy=` too.
    Investigate any remaining source of activation before stopping services.
3.  Stop the propagation service and then reconciliation if the switch started them.
    Check the state and result of each before detaching the checkout.
    Restore all pre-existing files and service states from the inventory.
    Reload the manager after changing unit files.
    A fresh installation must restore the generated dependency before relying on automatic reconciliation.

The guest's verified withdrawal left the checkout mounted and `Upholds=` empty.
Both services reached `inactive`,
`dead`,
`success`.
The first attempt alone included a job listing.
A stop on its own leaves the continuous dependency intact.
Disabling the propagation service does not withdraw that dependency.

## Upstream filing decision

No upstream issue was filed.
The documented semantics explain the observed restart.
The correction is to the local rollback sequence.
There is no evidence requiring a systemd change or a different boot trigger.

[replacement]: ../planning/cli-git-zfs-private-propagation-guest-measurements.md
[rollback]: ../runbook/zfs-checkout-migration-and-boot-setup.md#roll-back-if-a-check-fails
