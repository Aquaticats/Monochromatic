# What to do with the TypeScript filesystem identity package

Status:
proposal of 2026-12-18,
written by the Claude Code session that ported the package to Rust.

The owner's words so far:

- Asked what should happen to the TypeScript package,
  the owner chose "Keep both,
  shared examples" in the question tool on 2026-12-18.
- The owner then asked "And what about letting js consumers embed in the rust one?"
  Nothing had been built yet.
  This page now compares that,
  and the choice between the two is open.

## The question

[`package/fs-id/core`](../../package/fs-id/core/README.md) (TypeScript) and
[`package/fs-id/core-rust`](../../package/fs-id/core-rust/README.md) (Rust)
now give the same identity text for the same path.
Should the TypeScript one go,
and can every program use the Rust one?

## Recommendation

Keep the package `@monochromatic-dev/fs-id-core` and its functions,
and have them run the Rust code through a native add-on.

TypeScript programs keep their import,
and every rule and every call to the operating system exists once.
No program uses either package yet.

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

A TypeScript program can too,
when the Rust code is embedded in a package for it.
Two ways were built and run on 2026-12-18,
and both gave the same answers as the TypeScript package for the same paths on Linux.
They are described under "The options".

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

### A native add-on (recommended)

The Rust crate is compiled into a file Node loads like a module (`.node`).
The TypeScript package shrinks to its types and one function that calls it.
The work runs on Node's own background threads,
so the caller gets a promise and nothing waits.

- For:
  one implementation.
  Both defects of this port,
  the FUSE zero and the macOS device number,
  would have had one place to be.
- For:
  a call took about 3 ms where the TypeScript package took about 8 ms,
  in three rounds that alternated the two
  (40 calls each,
  medians 2.8 to 3.3 ms against 7.8 to 8.6 ms),
  because it starts fewer programs.
- Against:
  each system needs its own file,
  half a megabyte each.
  They have to be built for Linux,
  macOS and Windows before a program on that system can use the package,
  and a bundler cannot fold them into one JavaScript file.
- Against:
  the package's tests need a Rust build first.
- Open:
  only the Linux file was built and run.

### WebAssembly

The rules are compiled into one file that runs on every system.
WebAssembly cannot start a program or ask the kernel,
so JavaScript answers those questions for it.
The crate already asks them all through one trait.

- For:
  one file of 59 kB for all systems,
  which a bundler can fold in.
- Against:
  the answers about the operating system stay in JavaScript,
  some forty lines,
  beside the Rust ones.
  The macOS defect of this port was in that part.
- Against:
  it is no faster than the TypeScript package,
  because it starts the same programs.
- Against:
  it needs a Node that can pause WebAssembly while JavaScript works.
  Node 26.15.1 can without a flag;
  no other version was tried.
  Calls that overlap each need a fresh copy of the module.

### Two implementations and one shared list of examples

Both packages read the same inputs and expected outputs,
as `package/jsonc-edit` does
([decision](../decision/jsonc-edit-rust-foundation.md)).

- For:
  nothing to build or ship.
- For:
  the two cannot drift apart in how they read and write text.
- Against:
  both defects of this port were in what the operating system answers,
  which a list of examples does not reach.
- Against:
  every other fix is still made twice.

### Delete the TypeScript package

This was the first recommendation,
because nothing imports the package.
The owner chose to keep it.

Ranking:
native add-on > WebAssembly > shared examples.
The add-on beats WebAssembly because it leaves nothing written twice and is faster.
WebAssembly beats shared examples because the rules then exist once.

## What the add-on touches

- A new crate,
  `package/fs-id/core-node-addon`,
  which only translates between Node and `package/fs-id/core-rust`.
  It adds the crates `napi`,
  `napi-derive` and `napi-build`.
- `package/fs-id/core`:
  its parsers and resolvers go,
  its types and its function stay,
  and `@monochromatic-dev/fs-id-core/testing` goes with the code it opens up.
- The `fs-id-*` CI checks build and run the Rust code on Linux,
  macOS and Windows.
  Nothing runs it on the last two today.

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
