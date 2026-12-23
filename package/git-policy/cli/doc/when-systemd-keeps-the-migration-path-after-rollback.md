# A stale boot service after a Git wrapper `0.6.1-alpha.67` migration rehearsal

Codex observed this on Ubuntu `24.04.4` at 2026-12-11T20:17:15-05:00 in a disposable guest.
This record is unapproved.
It covers the guest driver and the checks in the [migration runbook][migration].
It does not authorize changes to the workstation.

## Symptom

The migration log ended with `STEP19-MIGRATION rolled-back=yes`.
Git could read the old checkout.
After the migration pool was exported and its paths moved aside,
the guest recreated the directory for the other checkout.
The next migration stopped with this message.

```text
# e2e/step-19-guest-arms/migration.ts
Keeping existing path ~ Inspect the fixture and use a fresh guest.
```

The recreated directory was empty.
The journal for its mount unit reported `Start request repeated too quickly.`
Check both the loaded manager and the files on disk before touching the path.

```sh
# Read-only inspection on a guest that ran e2e/zfs-step-19-guest.ts
systemctl show --property=RequiresMountsFor reconcile-git-worktree-clone-mounts.service
systemctl show --property=BindsTo checkout-propagation.service
mount_unit=$(systemd-escape --path --suffix=mount ~/Monochromatic)
journalctl --boot --unit="$mount_unit" --no-pager
systemctl cat reconcile-git-worktree-clone-mounts.service checkout-propagation.service
```

`RequiresMountsFor` still named `~/Monochromatic`.
`BindsTo` named that path's mount unit.
The mount unit's `10-upholds-propagation.conf` also remained.
The guest's own checkout is `~/home/monochromatic-git-checkout`.

## Why the success line was insufficient

At `5ea080a621`,
lines 301 to 302 of `e2e/step-19-guest-arms/migration.ts`
replaced the guest's service definitions and reloaded the manager.

```ts
// e2e/step-19-guest-arms/migration.ts
writeTheUnitsForTheMigratedCheckout,
'systemctl daemon-reload',
```

Lines 332 to 337 of that version rewrote the configuration,
ignored failure to record the checkout and announced success.
They neither restored the services nor verified their loaded dependencies.

```ts
// e2e/step-19-guest-arms/migration.ts
'echo "STEP19-MIGRATION rolled-back=yes"'
```

## Recovery and verification

Leave the occupied layout and any exported images in place.
On this dedicated guest Codex retained the original services and the migration drop-in,
checked the drop-in's contents against the generated file,
and restored the existing boot plan before starting another rehearsal.
Deleting an empty directory alone leaves the manager pointing at it.
Use a fresh disposable guest for a new layout.
The `rebuild` step reuses an existing boot layout when only the program needs replacing.

The check at `c5934be6cf` failed on the stale live dependency.
At `7e7462a827` the driver began preserving the original files and restoring them before unmount.
See `e2e/step-19-guest-arms/migration-boot-plan.ts` at lines 58 to 66 and 75 to 94.
The migration drop-in moves to the guest's private backup.
The driver compares the saved and restored files and checks the live propagation dependency.

```ts
// e2e/step-19-guest-arms/migration-boot-plan.ts
'systemctl daemon-reload',
`${readPropagation} > ${backup}/restored-mount`,
`cmp ${backup}/boot-mount ${backup}/restored-mount`,
```

Run the `migration` step once on a dedicated guest after `layout` and `build`,
using its actual name and a private log directory,
with the guest check's task, `//package/git-policy/cli:e2e.zfs-checkout-boot`.
That target is an `adhoc_tool`, so `export-codegen` runs it:

```sh
# package/git-policy/cli
MVM_BACKEND=ovh pants --no-pantsd export-codegen //package/git-policy/cli:e2e.zfs-checkout-boot
```

The step word and the `--name` and `--log-dir` flags are those of `e2e/zfs-step-19-guest.ts`,
which the task runs.

The fresh run checked the boot checkout,
then the migrated checkout,
then the boot checkout before and after unmount.
An extra manager reload after the run retained the boot checkout and its propagation dependency.
The route configuration,
checkout record and both service files matched their saved SHA-256 digests.
The migration drop-in was gone.
The original home snapshot was still listed.
The [guest evidence][guest] includes Git and filesystem checks.

This repair belongs to the driver.
The manager followed the dependencies it had been given.
No upstream systemd issue is indicated.
If a command aborts partway through a switch,
the saved files remain evidence for recovery.
The rehearsal verifies a deliberate rollback and makes no crash recovery guarantee.

[migration]: ../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md
[guest]: zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
