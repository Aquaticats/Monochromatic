# The TypeScript filesystem identity package calls the Rust one through `node:ffi`

Status:
accepted by the owner on 2026-12-18.

## The decision

`@monochromatic-dev/fs-id-core` keeps its name and its functions,
and holds no rules of its own.
It opens the Rust code with `node:ffi`.
The Rust code works on its own thread,
and the package asks for the answer between short pauses.

- `package/fs-id/core-rust`:
  the rules and every question to the operating system.
- `package/fs-id/c-library`:
  the same for programs in other languages,
  as a shared library.
- `package/fs-id/core`:
  the TypeScript functions.

## In the owner's words

- "Port our fs-id to rust.
  And consider if to deprecate the js ver and if everything can just use the rust ver."
- Asked what should happen to the TypeScript package,
  the owner first chose to keep both with shared examples.
- "And what about letting js consumers embed in the rust one?"
- Shown a native add-on and WebAssembly:
  "I thought there are for sure more ways?"
- "I would prefer node:ffi just because it's the newest and we don't mind experimental stuff,
  but feel free to contradict me with evidence."

The evidence spoke against one way of using `node:ffi`,
the plain call,
and not against `node:ffi`.

## What was compared

Every way was built and run on 2026-12-18 on Linux with Node 26.15.1.
All gave the same answers for the same paths,
also when calls overlapped.
The first number is the median of 60 calls,
taken in turns with the other ways.
The second is the longest time nothing else in Node could run during 80 calls.

- The TypeScript code of that day:
  8.7 ms,
  24.5 ms.
- `node:ffi`,
  plain call:
  3.6 ms,
  235 ms.
- `node:ffi`,
  a Rust thread and questions between pauses (chosen):
  4.3 ms,
  2.1 ms.
- `node:ffi` in a worker:
  3.5 ms,
  1.9 ms.
- A native add-on with `napi`:
  3.3 ms,
  2.0 ms.
- WebAssembly that pauses while JavaScript works:
  9.1 ms,
  25.1 ms.
- WebAssembly that is run again with each new answer,
  and so never pauses:
  9.0 ms,
  23.3 ms.
- A small Rust program started for each call:
  6.3 ms,
  19.9 ms.
- The same program kept running:
  3.2 ms,
  1.9 ms.

## Why this one

- Against the plain call:
  the call waits for `findmnt`,
  `diskutil` or PowerShell,
  and Node waits with it.
- Against the worker:
  as good in the numbers,
  but a second JavaScript thread to start and to end where a Rust thread does the same.
- Against the native add-on:
  as good in the numbers,
  and it works in Bun too.
  It needs three more crates,
  and its file is useful to JavaScript only.
  It is the one to go back to if `node:ffi` is withdrawn.
- Against WebAssembly:
  it cannot start programs or ask the kernel,
  so about forty lines about the operating system would stay in JavaScript,
  and it is no faster than the code it replaces.
  Its one file for every system is its advantage.
- Against a program:
  one more process to look after,
  or a start for every call.

## What it costs

- `node:ffi` is experimental:
  Node says it "might change at any time",
  and prints a warning once in every program that uses it.
- Nothing compares the names and types on the two sides.
  A mismatch can end the process.
- Each operating system and processor needs its own file,
  about 0.4 MB,
  built there with Cargo before the package works.
- Node has `node:ffi` without a flag since 26.9.0
  ([change](https://github.com/nodejs/node/pull/65475)),
  and Bun and Deno do not have it.

No program in this repository used the package on the day of this decision.

## Programs that cannot switch as they stand

- `package/repository-move/cli/src/filesystem-preflight.ts` names a filesystem by UUID or by mount point,
  for a path that may not exist yet and within a time limit.
- `package/repository-link/check` compares the UUID of one known drive through `/dev/disk/by-uuid`.
- `fs_uuid_of_source.rs` in `package/git-policy/cli` needs the same UUID but may not start `findmnt`,
  which `core-rust` does.
  The wrapper once had code that reads the mount table instead,
  which `git show 681791822ce^:package/git-policy/cli/src/native/filesystem_identity_mount.rs` prints.
- `package-paused/desktop-daemon/editord` has its own copy with another text format,
  which keys what the browser has stored.

## What the Rust code was checked against

The TypeScript code it replaces and the Rust code printed the same text on Linux,
macOS 27.2.1 and Windows Server 2025,
for paths on disks and,
where the system has them,
on FUSE mounts,
`/proc`,
`/dev` and a network share.
Two defects came up:
the TypeScript code gave every FUSE mount the same identity
([why](../troubleshooting/linux-statfs-gives-every-fuse-mount-the-filesystem-id-zero.md)),
and the Rust code spelled the negative device number of `/dev` on macOS differently.
Both are fixed and have tests.

On macOS the finished package gave the same identities through `node:ffi` with Node 26.15.1.

The push checks built the package and passed its host evidence through `node:ffi` on Linux
at commits `00818c82fe9` and `c3b61feecf3` (2026-12-19).
Windows has not yet run the finished package:
the push checks start their macOS and Windows jobs only in the daily run,
and no daily run has started since the change.

Since 2026-12-19 the text differs from that of the replaced TypeScript code in two places:
a ZFS dataset is `zfs-fsid_<number>` and stable
([why](the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md)),
and a Windows volume mounted in a folder gets its own serial instead of that of the drive
([why](windows-reads-the-volume-serial-of-the-file-itself.md)).

## Checked on macOS and Windows in CI

A push runs `package/fs-id` only on Linux;
the daily run and a manual dispatch of `push-checks` also run it on macOS and Windows.
Those runs never run a check's record step
(`recordInstructionOf` in `package/monorepo-task/core-exec/src/ci-push-checks-decision.ts`),
so the evidence below is each job's log,
read through the jobs API as `doc/troubleshooting/gh-completed-job-logs.md` describes.

- The daily run of 2026-12-19,
  run `50473600576` on `01857bb8251`:
  macOS passed;
  Windows failed `a_preserved_path_is_not_canonicalized`,
  a test of the `fs-id` command's work that expected a Linux path on a Windows host.
  `bcec33d43fc` fixed the test;
  the library was not at fault.
- A manual dispatch on `bcec33d43fc`,
  run `50474799855` of 2026-12-19,
  passed on both systems:
  every Rust test result line of the library and the command read `ok`,
  and the `node:ffi` call printed
  `{"platform":"darwin","architecture":"arm64","source":"volume-uuid","stable":true}` on macOS and
  `{"platform":"win32","architecture":"x64","source":"volume-serial","stable":true}` on Windows.
