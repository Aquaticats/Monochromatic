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
- `preserve_target_path` asks about the path as it is,
  without following links.
  It is meant for paths such as `/proc/<pid>/fd/<number>`,
  which name an open file.

## Where an identity comes from

A stable identity is stored on the volume:

- Linux:
  the UUID `findmnt` prints.
- macOS:
  the Volume UUID `diskutil` prints for the device `df` names.
- Windows:
  the volume serial number PowerShell prints for the drive.

Some volumes have none.
ZFS and `tmpfs` have no UUID for `findmnt`,
and a network share has no drive.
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

## The text of an identity

```text
fs-uuid_1bb3d23e-...
volume-uuid_1234abcd-...
volume-serial_1a2b3c4d
f-fsid_a281dfd5d0534daf
device-number_2049
```

The part after the underscore holds lowercase ASCII letters,
digits,
dots and hyphens only,
so an identity can stand in a key that uses colons and in a file name.
`"...".parse::<FsId>()` reads stored text back and accepts nothing else.

An identity tells volumes apart.
It proves nothing about who may use them.

## The TypeScript package

[`@monochromatic-dev/fs-id-core`](../core/README.md) gives the same text for the same path.
Whether it stays is an open question:
[what to do with the TypeScript filesystem identity package](../../../doc/planning/what-to-do-with-the-typescript-filesystem-identity-package.md).

## Checks

```text
task-run //package/fs-id/core-rust:lint:types
task-run //package/fs-id/core-rust:test
task-run //package/fs-id/core-rust:print:identity -- <path>...
```

The tests play all three operating systems on whichever one runs them,
and compare the real answers of that computer with what `stat` prints there.
