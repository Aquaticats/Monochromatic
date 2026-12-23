# Buildah 1.46.0 context mounts kept a ZFS worktree busy after its builds ended

## Symptom

On 2026-12-20,
`git worktree remove` unmounted the merged `tsrs` worktree,
deleted its clone snapshots and failed to destroy the clone.
The Git wrapper reported `dataset is busy` and mounted the clone again at its slot.
The branch and files survived.
The deleted clone snapshots did not.

## Root cause

The rootless Podman pause process still held overlay mounts.
Their `lowerdir` options named build contexts inside the worktree.
One was under `package/linter/monochromatic-lint.fuzz`,
the other under `node_modules/.monochromatic/zfs-binding-fuzz`.
A search for processes working **in** the checkout missed these references.
The overlay targets were outside the checkout.

Buildah v1.46.0 creates the temporary folder and mounts the context as the lower layer
in [`imagebuildah/build_linux.go:62-85`][context].
The relevant calls at lines 62 and 78 are

```go
// imagebuildah/build_linux.go
tmpDir, err = os.MkdirTemp(tmpdir.GetTempDir(), "buildah-context-")
contextDirMountSpec, err := overlay.MountWithOptions(contentDir, contextDirectoryAbsolute, targetDir, &overlayOptions)
```

The function returns a cleanup callback.
The evidence does not establish why the mounts survived in this namespace.
The [private mount copy seen with Steam](steam-pressure-vessel-keeps-copies-of-zfs-worktree-mounts.md)
is a separate case.

## Verification

Codex investigated and checked the cleanup with Podman 6.2.1,
Buildah 1.46.0 from `podman info` and OpenZFS 2.4.5.
No owner review of this record is cited.

For a failed removal,
identify the rootless pause process and the absolute worktree path from the removal diagnostic.
Use the pause process whose `/proc/<pid>/mountinfo` mentions the worktree in an overlay's `lowerdir`.
Set `pause` to that process ID and `slot` to the absolute worktree path.

```bash
# doc/troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md
ps --pid "$pause" --format=pid,etime,comm,args
readlink "/proc/$pause/ns/mnt"
nsenter --target "$pause" --user --mount -- findmnt --types overlay --noheadings --output TARGET,OPTIONS |
  rg --fixed-strings "lowerdir=$slot/"
```

- Before cleanup this found two `/var/tmp/buildah-context-*/overlay/*/merge` targets.
  Both writable `upperdir` folders were empty.
  The normal removal had failed twice.
- After the targeted unmounts the same listing contained neither target.
  At 2026-12-20T19:11:09-05:00 the wrapper confirmed destruction of the clone and its origin snapshot,
  cleared the registration and released the claim.
  `git worktree list` no longer named the worktree.

## Verified workarounds

Use this only for a finished build owned by the session.
Check the process identity again,
confirm no build is using the overlay and examine its writable layer.
Set `target` to one exact overlay mount point from the matching listing.
An unmount makes that merged view unavailable to the namespace.
Leave a live or unidentified mount in place.

```bash
# doc/troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md
nsenter --target "$pause" --user --mount -- findmnt --mountpoint "$target" --types overlay --output OPTIONS |
  rg --fixed-strings "lowerdir=$slot/" &&
  nsenter --target "$pause" --user --mount -- umount -- "$target"
```

Check the listing again.
Once the stale overlays are gone and the worktree's work is accounted for,
retry `git worktree remove -- "$slot"` without force.

## What does not work

`podman unshare` showed a different mount namespace on this host.
Its empty overlay search missed both targets visible through the pause process.
Repeating the removal while the mounts stood cost the disposable clone its snapshots.

## Upstream filing decision

Nothing to file.
No relevant exemption was found in `.out-of-scope/`.

- **Attribution.**
  A retained overlay was observed.
  The build's exit and cleanup path were not captured.
- **Fixability.**
  The missing evidence prevents choosing a change to Buildah's cleanup.
- **Support.**
  The source explicitly mounts a context overlay on Linux.
- **Contribution rules.**
  The [organization's policy][policy] bars verbatim model-generated communications.
- **Maintainer position.**
  Searches for context overlays and unmounts found work on mount creation
  including issues `6890` and `6892` and pull request `7180`.
  Those results do not establish a position on retained mounts.
- **Prototype.**
  The local recovery was verified.
  No upstream patch or clean reproduction of the original build exit exists here.

[context]: https://github.com/podman-container-tools/buildah/blob/973a5d405cbd87ee7a40fba7f3237f2ddfa2176e/imagebuildah/build_linux.go#L62-L85
[policy]: https://github.com/podman-container-tools/community/blob/42820f1a0f665fbf0ad877b84f24cff5b4283392/LLM_POLICY.md#L7-L20
