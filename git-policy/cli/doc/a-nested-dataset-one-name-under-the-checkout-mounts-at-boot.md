# A nested dataset whose mountpoint is a direct child of the checkout mounts at boot

Unapproved and non-final:
an agent wrote this page,
and the owner declares completion.
It corrects one statement of
`package/git-policy/cli/doc/the-step-19-boot-arm-reboots-the-guest-and-boots-the-built-openzfs.md`,
section "The nested dataset's depth",
which says the `mount-path-descendant` mode refuses a mountpoint that is a direct child of the checkout,
and that the release was left as it stood.
That state is mended.
The boot arm now holds both depths on a real boot.

## What the mode answered, and why

`src/native/worktree_clone_mount_handler/mount_path_descendant_mount_placement.rs` opened the components that stand
between the checkout's opened mount and the mountpoint's last name
(`crate::subvolume::fs_beneath_walk_chain::open_chain_beneath`),
and then took the parent the mount is placed on from the end of what that walk held:
`held.last()`,
or the refusal `the walk held no descriptor`.
A mountpoint whose whole relative path is one name has nothing between,
so the walk is handed an empty chain,
`open_chain_beneath` answers `Ok(vec![])` after reading the checkout's device,
and the placement refused,
although the file's own doc says a missing last component is created.

## What the mode answers now

The parent is the last descriptor the walk held,
or the checkout's own descriptor when nothing stood between,
so a mountpoint that is a direct child of the checkout is created under the checkout and receives the mount on the
checkout's own descriptor.
Nothing else moved:
a missing intermediate component still refuses `mountpoint-unusable` and names the component,
the checkout itself as the mountpoint still refuses with `the mountpoint is the checkout itself`,
and a component that is a symbolic link still refuses with the sentence that names it.
Each of those three is a control beside the change,
`src/native/worktree_clone_mount_handler/mount_path_descendant_mount_placement_tests.rs`.

## The boot arm holds both depths

`e2e/step-19-guest-arms/layout.ts` creates a second nested dataset,
`zfsstep19/ROOT/home/nested-output`,
whose mountpoint is `<checkout>/nested-output`,
beside the design's own at `<checkout>/package/vm-builder/cli/output`,
with `canmount=noauto` and no folder made for it:
the mode creates the missing last component,
and that creation is part of what the arm proves.
`e2e/step-19-guest-arms/boot.ts` names it to the arm in `CLI_GIT_ZFS_STEP19_NESTED_DIRECT` and its two neighbours,
and `src/native/checkout_boot_units/boot_unit_reboot_guest_tests.rs`
enables one unit per nested dataset and reads it back:
a healthy boot requires every one of them `active` and mounted,
and a boot without its checkout requires every one of them inactive and unmounted,
with no mountpoint folder standing in the home underlay.
Against `main`'s release,
on one `c3-16-flex` of the round's own,
the same boot's reading was:

```text
STEP19-BOOT nested mountpoint=…/package/vm-builder/cli/output unit=ActiveState=active mounted=true
STEP19-BOOT nested mountpoint=…/nested-output unit=ActiveState=failed mounted=false
```

and the failed unit's journal named the refusal above:

```text
monochromatic-git-policy-cli zfs-root: mountpoint-unusable: the walk to …/nested-output refused for `zfsstep19/ROOT/home/nested-output`: the walk held no descriptor. Nothing was mounted.
```

After the change,
one reboot later,
the same reading was:

```text
STEP19-BOOT nested mountpoint=…/package/vm-builder/cli/output unit=ActiveState=active mounted=true
STEP19-BOOT nested mountpoint=…/nested-output unit=ActiveState=active mounted=true
STEP19-BOOT healthy-boot read
```

and the unit's own journal:
`mounted: zfsstep19/ROOT/home/nested-output at …/nested-output`.

A boot whose checkout mount was broken read both units `inactive` and both mountpoints unmounted,
which is the arm's failed half held with two nested datasets.

## What this page does not claim

It claims no run of the executable's own target,
`native:rented:test:binary`,
because no file of that target changed.
Two of the three failing-boot arms,
the import break and the key break,
ran in no round of this one:
only the checkout-mount break was broken,
rebooted,
read and restored,
and the other two differ from it in nothing this change touches.
No review by another model vendor read the change.
The run's own logs are kept with the round's report and not in this repository,
and every boot id printed anywhere in this round is the first eight characters of one,
or is not printed at all.
