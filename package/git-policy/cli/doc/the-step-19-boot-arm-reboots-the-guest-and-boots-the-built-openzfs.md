# The step 19 boot arm reboots the guest and boots the OpenZFS the crate built, 2026-12-05T01:22:32-05:00

Unapproved and non-final:
an agent wrote this page,
and the owner declares completion.
It reports one run of the plan's boot arm,
`checkout_boot_units::guest_tests::reboot_tests::the_plan_the_setup_writes_orders_a_real_boot_in_a_guest`,
on a machine rented for it:
what the arm was red for,
and what the run now reads.

## What the arm was red for

Two faults of the driver were still on `main` before this round,
and three more only a real boot could show.

The first fault:
the reboot was asked for without root.
`package/git-policy/cli/e2e/step-19-guest-arms/boot.ts:193` sent
`test "$(hostname)" = <guest> && (systemctl reboot || true)` through `mvm exec`,
which on a rented machine runs as the image's own account,
and the `|| true` made the step report a success it never had.
A guest of a `b3-16-flex` answered `Call to Reboot failed: Interactive authentication required.` on 2026-11-30,
and the reading after it read the boot before it
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-zfs-step-19/README.md`,
"What stops the driver's own steps on a rented machine",
item 1).
The request now carries the backend's own root words
(`package/git-policy/cli/bin/mvm-guest-backend.ts:131`,
taken through `guestCommandLine` as `package/git-policy/cli/bin/mvm-guest-command-line.ts:125` does),
and the step proves the reboot by reading `/proc/sys/kernel/random/boot_id` before the request,
and answering only from a different boot id afterwards:
a guest that answers again on the same boot is the step's refusal,
naming both ids by their first eight characters.

The second fault:
the boot loaded the image's own `spl`.
`package/git-policy/cli/e2e/step-19-guest-arms/layout.ts:139` copied `extra/zfs.ko` into
`/lib/modules/<release>/updates/`,
and `:145` named `extra/spl.ko` without copying it,
so a boot's `modprobe zfs` resolved the image's `spl`,
the built module refused it (`zfs: disagrees about version of symbol __cv_destroy`),
`/dev/zfs` never appeared,
and the gate refused that boot with `opening the OpenZFS device at '/dev/zfs': No such device (os error 19)`.
Both built modules are now copied under `updates/`,
one `depmod --all` runs after both are there,
and the layout asserts before the reboot that the kernel's own index resolves `zfs` and `spl` to the built files,
and that the loaded `zfs` is that module's version.

Three more,
each met by a real boot:

- the pool was never imported,
  for two reasons at once:
  the cache file was written into the build tree,
  `/root/zfs-2.4.4/etc/zfs/zpool.cache`,
  where the installed provider unit reads `/opt/openzfs-2.4.4/etc/zfs/zpool.cache`,
  and `zfs-import.target` was never enabled,
  so the service `WantedBy` that target was not pulled in at boot;
- the store folder the clone's records are published in was made by nothing,
  `/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities`,
  and the clone phase stopped at `Missing { path: … }`;
- the import arm's restore mounted nothing after it imported the pool again,
  because the checkout's encryption key is loaded by the key provider at boot,
  and that boot imported no pool:
  `zfs mount -a` answered `mount failed: Unknown error 5005`.

## What the run reads

One `boot` step on one machine of this round's own,
a `c3-16-flex` rented for the round and destroyed by it,
with the layout,
the build and the plan's own install in front of it.
Five reboots,
each proved by a changed boot id,
and the arm's own lines:

```text
STEP19-BOOT enabled=reconcile-git-worktree-clone-mounts.service
STEP19-BOOT enabled=git-worktree-nested-output-mount.service
STEP19-BOOT installed files=6
STEP19-BOOT read expect=healthy gate=active Result=success nested-unit=ActiveState=active nested-mounted=true underlay-folder=false
STEP19-BOOT clone-made slot=one clone=zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets/one origin=zfsstep19/ROOT/home/monochromatic-git-checkout@git-worktree-clone-origin-one
STEP19-BOOT read expect=healthy gate=active Result=success nested-unit=ActiveState=active nested-mounted=true underlay-folder=false
STEP19-BOOT clone-attached=/home/zfs-step19-fixture/home/monochromatic-git-checkout/.claude/worktrees/one
STEP19-BOOT healthy-boot read
STEP19-BOOT read expect=failed gate=failed Result=exit-code nested-unit=ActiveState=inactive nested-mounted=false underlay-folder=false
STEP19-BOOT no-readiness-record=true
STEP19-BOOT failed-boot read
```

The healthy reading is the arm's four assertions:
the gate is `active` and stayed up,
the readiness record this boot published names that boot and says `sweep finished`,
the nested dataset is mounted under the verified checkout,
and the gate attached the idle clone at the slot the driver named.
`STEP19-BOOT clone-attached=` had been printed by no run before this one,
since `rg --line-number 'clone-attached=' .` found the arm and the driver's marker and no log.

The three failing providers were each broken,
rebooted and read:
`guest-step19-break-import.log`,
`guest-step19-break-key.log`,
and `guest-step19-break-checkout-mount.log`,
with the matching `restore` logs,
and each of the three readings was judged by the `failed-boot read` marker before the next arm ran.
No log of the run holds `SKIPPED`:
an arm that printed it would have proved nothing,
and the driver refuses a log that lacks the line it expects.

The modules the boot loaded,
from the layout's own reading and the reboot step's:

```text
STEP19-LAYOUT modules zfs-version=2.4.4-1 zfs-file=/lib/modules/6.8.0-136-generic/updates/zfs.ko spl-file=/lib/modules/6.8.0-136-generic/updates/spl.ko
STEP19-REBOOT step19-modules zfs-version=2.4.4-1 zfs-file=/lib/modules/6.8.0-136-generic/updates/zfs.ko spl-file=/lib/modules/6.8.0-136-generic/updates/spl.ko
```

## The control

`package/git-policy/cli/bin/mvm-guest-reboot-request.unit.test.ts` holds the two judgements a run cannot make without a
machine:
the words a reboot is asked with carry the backend's root words on `ovh` and none on `libvirt`,
and an answer from the boot before the request is a refusal naming both boots.
The words themselves are `bin/mvm-guest-reboot-request.ts`,
and `e2e/step-19-guest-arms/boot-answer.ts` and `boot.ts` are the only callers.
The test sits beside the other `mvm-guest-*` helpers rather than under `e2e/`,
because the repository's `test-import/require-eventual-artifact` rule refuses a test that imports sibling source from
`e2e/`,
while the package's `bin` entries make every import under `bin/` an artifact import.

## The nested dataset's depth

The arm's own fixture had put the nested dataset at `<checkout>/nested-output`,
a direct child of the checkout,
and the unit the plan writes for it refused:

```text
monochromatic-git-policy-cli zfs-root: mountpoint-unusable: the walk to /home/zfs-step19-fixture/home/monochromatic-git-checkout/nested-output refused for `zfsstep19/ROOT/home/vm-builder-output`: the walk held no descriptor. Nothing was mounted.
```

That refusal is release code and this round changed none of it:
`src/native/worktree_clone_mount_handler/mount_path_descendant_mount_placement.rs:74` places the mount on
`held.last()`,
and a mountpoint whose whole relative path is one name leaves the walk with nothing held,
although the file's own doc says the mode creates a missing last component.
The fixture now takes the path the design names for this machine's nested dataset,
`<checkout>/package/vm-builder/cli/output`
(`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`,
V4 and V9),
and the layout makes the tree above its last component.
A probe in the same guest showed the mode places the mount at the deeper path,
then and there,
`mounted: zfsstep19/ROOT/home/vm-builder-output at …/package/vm-builder/cli/output`,
and refuses the one-component one,
so the depth is the whole of the difference.

That depth is mended since this page was written.
[`a-nested-dataset-one-name-under-the-checkout-mounts-at-boot.md`](a-nested-dataset-one-name-under-the-checkout-mounts-at-boot.md)
holds what the mode answers now,
the two depths a boot arm holds,
and what each reading named.

## What this page does not claim

It claims no run of the executable's own target,
`native:rented:test:binary`,
because no Rust line of the crate changed.
No review by another model vendor read it.
The run's own logs are kept with the round's report and not in this repository,
and every boot id this page prints is the first eight characters of one.
