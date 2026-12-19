# fs-id

Prints the filesystem identity of each path,
and says whether that identity survives a reboot.

`fs-id` is the command-line front end of [`monochromatic-fs-id`](../core-rust/README.md).
It starts at once and needs no Node.

## Use

Install the command from the repository root.

```bash
# Monochromatic/
cargo install --locked --path package/fs-id/cli
fs-id / /proc
```

Each path that resolves prints one line on standard output with four tab-separated fields:
the path as the user gave it,
the identity,
`stable` or `runtime`,
and the reason when there is no stable identity.
A stable line ends with an empty fourth field,
so it ends in a tab after `stable`.

```text
# four fields, shown with \t for a tab; a stable line ends in a tab
<path>\t<identity>\tstable\t
<path>\t<identity>\truntime\t<reason>
```

Those identities are placeholders.
Run `fs-id .` on this checkout to print real identities.

`--no-canonicalize` skips canonicalizing each path.
A relative path is made absolute without resolving links,
and the operating system may still follow a link when it is asked for the filesystem identity.
The flag is meant for paths such as `/proc/<pid>/fd/<number>` of a deleted file,
which cannot be canonicalized.

Paths and reasons are escaped so one record is always one line and two different paths never print the same text.
Backslash prints as `\\`,
tab as `\t`,
line feed as `\n`,
carriage return as `\r`,
Unicode line separators as `\u{2028}` and `\u{2029}`,
other ASCII control characters as `\xNN`,
other Unicode control characters as `\u{...}`,
and bytes that are not UTF-8 as `\xNN`.
On Windows paths are UTF-16;
paired code units print as their characters,
and the bytes of an unpaired surrogate that form no valid UTF-8 print as `\xNN` each.

A path that cannot be resolved prints one escaped error line on standard error naming the path,
the other paths still print,
and the command ends with status 1.
The path is named once in that line.

Exit statuses:

- `0`:
  every path resolved,
  or standard output was closed as a pipe.
- `1`:
  at least one path failed,
  or standard output could not be written for another reason.
- `2`:
  the command line was not valid.

The library's README says where an identity comes from on each system,
what its text looks like,
and why some volumes have none.

## Build and install

Build from the repository root.

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/fs-id/cli:build
```

The built binary is this package's `target/release/fs-id`.

`cargo install --locked --path package/fs-id/cli` puts `fs-id` on `PATH`.

## Checks

```text
pants --no-pantsd export-codegen //package/fs-id/cli:lint.types
pants --no-pantsd export-codegen //package/fs-id/cli:test
```

The tests start the built binary on real paths and compare each line with what the library answers for the same path.

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-18T23:03:16-05:00;
updated by Pi on 2026-12-18T23:31:34-05:00 after the gate review;
no reviewer from another vendor has read it.
Built,
linted and tested on Linux;
the macOS and Windows builds were not run here.
