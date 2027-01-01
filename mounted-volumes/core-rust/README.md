# monochromatic-mounted-volumes

Says which volumes are mounted on Linux,
macOS and Windows:
mount point,
source,
file system,
options and whether writing is refused.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::time::Duration;

for volume in monochromatic_mounted_volumes::mounted_volumes(Duration::from_secs(2))? {
    println!("{} on {}", volume.source.display(), volume.mount_point.display());
}
```

Each call reads again and remembers nothing.
A volume mounted at two places is listed twice,
in the order the system lists mounts.
On Linux a later mount at the same path hides an earlier one.

The deadline bounds what asks a volume,
which only Windows does.
A volume that does not answer in time is still listed,
with `silence` set and `file_system` and `read_only` empty.
The thread that asked it stays until the system call returns,
so a program that asks again and again gathers one thread for each silent volume each time.

`volume_holding(&volumes, path)` picks the one that holds a path:

```rust monochromatic-lint-skip-rustdoc
// any caller, with a path that is absolute and free of links
let volumes = monochromatic_mounted_volumes::mounted_volumes(Duration::from_secs(2))?;
let holder = monochromatic_mounted_volumes::volume_holding(&volumes, &path);
```

Paths are compared folder name by folder name,
and the answer names the mount on top.
On Linux that follows which mount stands in which,
so a mount over a folder hides what was mounted deeper under it before.
macOS and Windows do not say that:
the longest mount point wins,
and of two at the same path the later one.

## Where the answer comes from

No program is started on any system.

- Linux:
  the bytes of `/proc/self/mountinfo`.
  The kernel answers from memory,
  and the escapes it writes for spaces,
  tabs,
  line breaks and backslashes are undone,
  so a path keeps every byte.
  `volumes_in_the_mount_table` reads a table a caller already has.
- macOS:
  `getfsstat` with `MNT_NOWAIT`,
  which answers from what the kernel remembers.
- Windows:
  `FindFirstVolumeW` and `GetVolumePathNamesForVolumeNameW` for volumes,
  `GetLogicalDrives` for network and `subst` letters,
  and `GetVolumeInformationW` for each mount path,
  each on its own thread.
  A volume without a drive letter or folder is not mounted and not listed,
  nor is a path Windows still lists for a disk that was just taken away.
  Mount points are plain paths such as `C:\`:
  `std::fs::canonicalize` puts `\\?\` in front of a path,
  which has to be removed before comparing.

`MountedVolume::details` holds what only one system says:
on Linux the mount and parent numbers,
the device number,
the root inside the file system and the file system's own options;
on macOS the flag bits;
on Windows the kind of the mount and the volume serial.

## Whether anything changed

`what_is_mounted` gives bytes that differ once something is mounted or taken away,
and asks no volume:
Linux's mount table,
macOS's records,
and on Windows the letters in use,
the volumes' names and their mount paths.
A program that waits for a drive compares these often
and lists the volumes only when they changed.

## Asking other things with a deadline

`answering_within_a_deadline` is public for callers that ask volumes further questions:
`answers_within` puts closures side by side and gives up on the silent ones,
and `output_within` runs a program and stops it at the deadline.

## Readers that can move onto this crate

Each reads the mount table by itself today.
None has been moved.

- [`cargo-shadow`'s `lean_mounts`](../../cargo-shadow/cli/src/lean_mounts.rs):
  mount point,
  root,
  device number,
  file system and source are here.
  Reading `/etc/fstab`,
  systemd units and ZFS datasets for what should be mounted,
  and asking the kernel with `statx` whether a mount begins at one folder,
  stay with it.
- [`search-shadow`'s `mount_list`](../../search-shadow/cli/src/du_total/mount_list.rs):
  a mount point is of a whole file system when its `root` is `/`.
- [`chromapm`'s `the_mounts_this_process_sees`](../../chromapm/cli/src/toolchain/worktrees/the_mounts_this_process_sees.rs):
  the mount points.
- The music player's `folder_write_failure_facts`
  (`package/music-player/desktop-app/src`,
  on the branch `feat/music-player-cache-in-the-music-folder`):
  file system,
  the mount's and the file system's read-only options and the device number.
  Choosing the mount that holds a folder stays with it.

[`monochromatic-fs-id`](../../fs-id/core-rust/README.md) uses this crate to find where a volume is mounted now.

[`monochromatic-drive-unmount-notice`](../../drive-unmount-notice/core-rust/README.md) uses this crate on Linux
to find the drive that holds the watched folder.

## Checks

```text
pants --no-pantsd export-codegen //package/mounted-volumes/core-rust:lint.types
pants --no-pantsd export-codegen //package/mounted-volumes/core-rust:test
```

The tests play all three systems on whichever one runs them,
with lines a Linux kernel wrote and with output of `mount`,
`mountvol` and `Get-Volume` from real computers,
names and volume numbers replaced.
The calls to macOS and Windows themselves are compiled but not run by these tests on Linux.
