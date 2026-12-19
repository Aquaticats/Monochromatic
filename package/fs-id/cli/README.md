# fs-id

Prints the filesystem identity of each path,
and says whether that identity survives a reboot.

`fs-id` is the command-line front end of [`monochromatic-fs-id`](../core-rust/README.md).
It starts at once and needs no Node.

## Use

Install the command from the repository root.

```bash
# Monochromatic/
cargo install --path package/fs-id/cli
fs-id / /home
```

Each path prints one line on standard output:
the identity,
a tab,
`stable` or `runtime`,
a tab,
and the reason when there is no stable identity.

```text
# fs-id / /home
zfs-fsid_9979e8b900c1ddb3	stable	
device-number_2049	runtime	no fs-uuid: ...
```

`--no-follow` asks about each path as it is,
without following links.
It is meant for paths such as `/proc/<pid>/fd/<number>`,
which name an open file.

A path that cannot be resolved prints its error on standard error naming the path,
the other paths still print,
and the command ends with a failing status.

The library's README says where an identity comes from on each system,
what its text looks like,
and why some volumes have none.

## Build and install

Build from the repository root.

```bash
# Monochromatic/
mise run //package/fs-id/cli:build
```

The built binary is this package's `target/release/fs-id`.

`cargo install --path package/fs-id/cli` puts `fs-id` on `PATH`.

## Checks

```text
task-run //package/fs-id/cli:lint:types
task-run //package/fs-id/cli:test
```

The tests start the built binary on real paths and compare each line with what the library answers for the same path.

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-18T22:56:05-05:00;
no reviewer from another vendor has read it.
Built,
linted and tested on Linux;
the macOS and Windows builds were not run here.
