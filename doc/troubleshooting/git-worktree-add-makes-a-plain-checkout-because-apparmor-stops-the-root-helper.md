# `git worktree add` makes a plain checkout without `node_modules`: AppArmor stops the root helper of git-policy-cli 0.6.1-alpha.148

## Symptom

Seen on 2026-12-26 between 19:01 and 19:44,
from the install of `0.6.1-alpha.148` on.
Every `git worktree add` waited about 20 seconds and then checked out all 58,000 files one by one:

```text
the root half did not answer the origin snapshot mount request for `<slot>`, so the add takes longer:
it leaves the attempted clone and snapshot to the commit service
and finishes the worktree with Git's own checkout
```

The worktree stood on the main checkout's dataset and had no `node_modules`,
at the root and in every package,
also half an hour later.
No work was lost,
and commits and merges were not affected.

## Root cause

- Since `0.6.1-alpha.148` an add reads the files of a frozen copy of the main checkout,
  the origin snapshot,
  which the root half mounts read-only.
- The root half makes its folder at `/run/git-worktree-clone-mount-sweeps/origin-snapshots`
  and files its answers in `/run/git-worktree-origin-snapshot-mount-results`
  (`origin_snapshot_mount_places.rs` in `package/git-policy/cli` names both).
- ZFS's event program starts it,
  so it runs under the AppArmor profile `zed`.
  The local rules in `/etc/apparmor.d/local/zed` allowed one level below the first folder and nothing in the second.
- The audit log held 36 refusals of one kind:
  `mkdir /run/git-worktree-clone-mount-sweeps/origin-snapshots/`.
- The root half reached the request within a second,
  could not make its folder and said so nowhere an account can read:
  its journal lines only name the results folder that "does not exist yet".
- The ZFS suite did not find it,
  because the rented guests it runs on have no `zed` profile.

## Verification

- The rules were loaded at 19:44 with one touch of the owner's key.
- The next add was a ZFS clone again,
  with `node_modules` at the root and in 256 packages,
  in 41 seconds;
  the one after it took 16 seconds.
- The audit log held no refusal of the `zed` profile after the rules were loaded.

## What helps

- The rules are in [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md),
  under the heading that names origin snapshots.
- A worktree made in between gets its packages with `pnpm --dir <worktree> install --offline --frozen-lockfile`,
  run from the main checkout,
  where `pnpm` is on `PATH`.

## What does not help

- Waiting:
  the root half never answers while the rules are missing.
- Making the results folder by hand:
  the first folder is refused all the same.

## Upstream filing decision

Nothing to file:
both the root half and the local rules are this repository's own.
What the wrapper does about it is in the [handover](../handover/cli-git-rust-implementation.md):
the plain way brings the ignored files too,
the root half says why it does not answer,
and the ZFS suite runs under these rules.
