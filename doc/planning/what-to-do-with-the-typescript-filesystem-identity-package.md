# What to do with the TypeScript filesystem identity package

Status:
proposal of 2026-12-18,
written by the Claude Code session that ported the package to Rust.
The owner has not answered it.

## The question

[`package/fs-id/core`](../../package/fs-id/core/README.md) (TypeScript) and
[`package/fs-id/core-rust`](../../package/fs-id/core-rust/README.md) (Rust)
now give the same identity text for the same path.
Should the TypeScript one go,
and can every program use the Rust one?

## Recommendation

Delete the TypeScript package,
and let its CI checks run the Rust one.

No program loses anything:
none uses the TypeScript package.
No program uses the Rust one yet either,
so the first real caller still has to come.

## Who uses the TypeScript package

Only its own tests and these CI checks:
`fs-id-linux`,
`fs-id-macos` and `fs-id-windows` in `.github/workflows/push-checks.yml`.

No other `package.json` names `@monochromatic-dev/fs-id-core`,
and no source file imports it
(`git grep -n 'fs-id-core' -- '*package.json' pnpm-lock.yaml` prints only the package's own name).
It was written for the Git wrapper,
which has been Rust since 2026-10-13.
The wrapper had a Rust copy of its own and dropped it in `681791822ce` (2026-11-01),
because nothing called it any more.

## Can every program use the Rust one

A Rust program can:
it adds a `path` dependency.

A TypeScript program cannot import a Rust library.
It would have to start a program that prints the identity.
A native add-on would also work,
but this repository has none to copy from.
WebAssembly would not,
because the library starts programs and asks the kernel.
No TypeScript program needs this today.

Other code answers a question that sounds alike.
None of it can switch as it stands:

- `package/repository-move/cli/src/filesystem-preflight.ts` (TypeScript) names a filesystem by UUID or by mount point,
  for a path that may not exist yet and within a time limit.
  The Rust library needs an existing path and has no time limit.
- `package/repository-link/check` (TypeScript) compares the UUID of one known drive through `/dev/disk/by-uuid`.
- `package/git-policy/cli`,
  `fs_uuid_of_source.rs` (Rust),
  needs the same UUID but may not start `findmnt`,
  which the Rust library does.
  The wrapper's dropped copy read the mount table itself;
  `git show 681791822ce^:package/git-policy/cli/src/native/filesystem_identity_mount.rs` prints it,
  should a caller need that speed.
- `package-paused/desktop-daemon/editord` (TypeScript,
  paused) has its own copy with another text format,
  which keys what the browser has stored.

## The options

### Delete the TypeScript package (recommended)

The CI checks run `cargo test` and the `print_filesystem_identity` example of the Rust package instead.

- For:
  one implementation to keep right.
  The defect under "A defect found in the TypeScript package" had to be handled in both.
- For:
  the Rust package's macOS and Windows code then runs on every change to it.
  No check runs it there today.
- Against:
  a future TypeScript caller has to start a program,
  or bring the package back from Git history.

### Keep both, held together by one shared list of examples

`package/jsonc-edit` does this:
its TypeScript and Rust packages read the same examples
([decision](../decision/jsonc-edit-rust-foundation.md)).

- For:
  the two cannot drift apart in how they read and write text.
- Against:
  both defects of this port were in what the operating system answers,
  which a list of examples does not reach.
- Against:
  `jsonc-edit` keeps its TypeScript package because TypeScript programs import it,
  and so does `package/dependency-catalog`,
  the other pair in this repository.
  Nothing imports this one.

### Keep both as they are

- For:
  a TypeScript caller could start at once.
- Against:
  every fix is made and tested twice,
  for a caller that does not exist.
  Calling the package deprecated would change nothing,
  because it is private and nobody imports it.
- Against:
  its `README.md` still names the Git wrapper as its user and would have to be rewritten.

### Keep the TypeScript functions and have them start the Rust program

- For:
  one implementation,
  and TypeScript callers keep their import.
- Against:
  the program has to be built and shipped for each system before the first TypeScript caller exists.

Ranking:
delete > keep both with shared examples > keep both as they are > start the Rust program.
Deleting beats shared examples because the second copy costs work and serves nobody.
Shared examples beat keeping both as they are because they at least catch one kind of drift.
Keeping both as they are beats starting the Rust program because it needs nothing new built and shipped.

## What a deletion touches

- `package/fs-id/core`.
- The `fs-id-*` checks in `.github/workflows/push-checks.yml` and
  `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`,
  with the tests beside the catalogue that name the old path.
- Generated files:
  `pnpm-lock.yaml`,
  `package/config/pnpr/config.yaml`,
  `sandbox-deps.json` and the `BUILD` files.
- Links in `doc/decision/cli-git-policies-platform.md`,
  `doc/troubleshooting/macos-diskutil-info-subpath.md` and `slopo.ignore.txt`.

## What the port was checked against

- Linux (this computer):
  the built TypeScript and the Rust example print the same text for paths on ZFS,
  vfat,
  FUSE,
  `/proc` and `/dev`.
- macOS 27.2.1 on the M1:
  all tests pass,
  and the built TypeScript and the Rust example print the same text for paths on both disks and for `/dev`.
  The run found one defect in the port:
  `/dev` has a negative device number there,
  which Rust printed as another number than `stat`.
- Windows Server 2025 (a local virtual machine):
  all tests pass,
  and both print the same text for paths on the drive and for a network share.
  The Rust side was built for `x86_64-pc-windows-gnu`;
  it was not built for `x86_64-pc-windows-msvc`,
  the target of this repository's Windows releases.

## A defect found in the TypeScript package

Linux reports `f_fsid` zero for every FUSE mount,
so a cloud drive,
the document portal and gvfs all got the identity `f-fsid_0`
([why](../troubleshooting/linux-statfs-gives-every-fuse-mount-the-filesystem-id-zero.md)).
Both packages now use the device number there.
The TypeScript fix is `fb8eaa89f27`.

## One difference that is meant

The Rust package leaves out `parseVolumeSerial`,
a parser for the output of the Windows `vol` command.
Nothing but its own test called it.
