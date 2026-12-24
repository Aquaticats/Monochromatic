# monochromatic-fs-id

Names the filesystem or volume that holds a path,
and says whether that name survives a reboot.

Use it when a record about one volume must not match another volume mounted later at the same path.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::path::Path;

let resolution = monochromatic_fs_id::resolve_fs_id(Path::new("/srv/data"))?;
println!("{} {}", resolution.value, resolution.is_stable());
```

The call waits for up to two programs of the operating system,
so an async program makes it from a thread that may block.
Nothing is remembered between calls,
because another volume may be mounted at the same path by then.

`resolve_fs_id_with` takes two choices:

- `emit_diagnostics` logs the outcome through `tracing` with the field `tag = "fsId"`.
  Turn it off when the caller reports the answer itself.
- `preserve_target_path` skips canonicalizing the path.
  A relative path is made absolute without resolving links,
  and the operating system may still follow a link when it is asked.
  It is meant for paths such as `/proc/<pid>/fd/<number>` of a deleted file,
  which cannot be canonicalized.

## Where an identity comes from

A stable identity is stored on the volume:

- Linux:
  the UUID `findmnt` prints,
  or for a ZFS dataset the number ZFS stores on it,
  which the kernel reports as `f_fsid`.
- macOS:
  the Volume UUID `diskutil` prints for the device `df` names.
- Windows:
  the serial number of the volume that holds the path,
  read from the opened path,
  also when that volume is mounted in a folder of another drive.

ZFS keeps that number through a reboot,
an export and an import,
a rename and a rollback.
A byte copy of a pool imported beside the original starts with the same numbers,
as a disk copied with its UUID does,
until OpenZFS gives one of the two a new one
([why](../../../doc/decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md)).

Some volumes have none.
`tmpfs` has no UUID for `findmnt`.
On Windows a network share has no drive:
its server reports a serial,
and Samba makes it from the names of the share and the server
([why](../../../doc/decision/windows-reads-the-volume-serial-of-the-file-itself.md)).
Those get a number from the running system,
which may change at the next reboot:

- Linux:
  `f_fsid`,
  or the device number where `f_fsid` is zero,
  as it is for every FUSE mount.
- macOS and Windows:
  the device number.

Then `is_stable` is false,
`reason` says why,
and a warning is logged.
A device number of zero is refused,
because many volumes share it.

A path that cannot be read,
an operating system other than these three,
and a volume that gives no usable answer are errors.

## The way back

`mount_points_of` takes a stored identity and says where that volume is mounted now:

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::time::Duration;

let answer = monochromatic_fs_id::mount_points_of(&resolution.value, Duration::from_secs(10))?;
for mount_point in &answer.found {
    println!("{}", mount_point.display());
}
```

`found` holds every mount point of a volume with that identity,
in the order of the system's list,
because a volume may be mounted at several places
(a bind mount of a subfolder among them).
A copied disk carries the same identity as its original,
so two mount points may be two volumes.
`unanswered` holds the volumes that stayed silent past the deadline or failed to say which they are:
an empty `found` means "not mounted" only when `unanswered` is empty too.

The list of mounted volumes comes from [`monochromatic-mounted-volumes`](../../mounted-volumes/core-rust/README.md).
Each volume is then asked by the mechanism that named it:

- Linux,
  `fs-uuid`:
  one `findmnt` for all mounts,
  joined by device number.
- Linux,
  `zfs-fsid`:
  the kernel,
  about ZFS mounts only.
- macOS,
  `volume-uuid`:
  one `diskutil` for each device under `/dev`,
  all at once.
- Windows,
  `volume-serial`:
  the serial the volume list already holds,
  for volumes of this computer.

Every question to a volume or a program has the deadline.
A thread that asks a silent drive stays until the system call returns.
`resolve_fs_id` itself has no deadline.

An identity that does not last over a restart (`f-fsid`,
`device-number`) is refused,
and so is an identity of another operating system:
an empty answer would claim the volume is not mounted.

## The text of an identity

```text
fs-uuid_<uuid>
volume-uuid_<uuid>
volume-serial_<serial>
zfs-fsid_<number>
f-fsid_<number>
device-number_<number>
```

Run `fs-id .` from [`package/fs-id/cli`](../cli/README.md) to print a real identity for this checkout.

The part after the underscore holds lowercase ASCII letters,
digits,
dots and hyphens only,
so an identity can stand in a key that uses colons and in a file name.
`"...".parse::<FsId>()` reads stored text back and accepts nothing else.

An identity tells volumes apart.
It proves nothing about who may use them.

## Other languages

[`@monochromatic-dev/fs-id-core`](../core/README.md) is the same thing for TypeScript programs.
It calls this crate through [a C library](../c-library/README.md),
which other languages can open too.

## Checks

```text
pants --no-pantsd export-codegen //package/fs-id/core-rust:lint.types
pants --no-pantsd export-codegen //package/fs-id/core-rust:test
```

The `fs-id` command in [`package/fs-id/cli`](../cli/README.md)
prints what this library answers for paths given on its command line.

The tests play all three operating systems on whichever one runs them,
and compare the real answers of that computer with what `stat` prints there.
