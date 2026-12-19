# `@monochromatic-dev/fs-id-core`

Names the filesystem or volume that holds a path,
and says whether that name survives a reboot.

Use it when a record about one volume must not match another volume mounted later at the same path.

The work is done by the Rust library [`package/fs-id/core-rust`](../core-rust/README.md),
which this package opens with [`node:ffi`](https://nodejs.org/api/ffi.html).
That README says where an identity comes from on each system and what its text looks like.

## Use

The package is private to this repository.

```ts
// any workspace package
import { resolveFsId, } from '@monochromatic-dev/fs-id-core/ts';

const resolution = await resolveFsId({ path: process.cwd(), },);
console.log(resolution.value, resolution.stable, resolution.source,);
```

`stable` is false for a volume that has no identity of its own.
Then `reason` says why,
the identity may change after a reboot,
and a warning is logged.

- `emitDiagnostics: false` leaves all logging to the caller.
- `preserveTargetPath: true` skips canonicalizing the path.
  A relative path is made absolute without resolving links,
  and the operating system may still follow a link when it is asked.
  It is meant for paths such as `/proc/<pid>/fd/<number>` of a deleted file,
  which cannot be canonicalized.

A path that cannot be read and a volume without any usable identity throw `FsIdResolutionError`.
An operating system other than Linux,
macOS and Windows throws `UnsupportedFsIdPlatformError`.

`isFsId` and `assertFsId` check stored text.

Nothing is remembered between calls,
because another volume may be mounted at the same path by then.

## Building

`pants --no-pantsd export-codegen //package/fs-id/core:build` compiles the Rust library for this computer into `dist/native`,
so it needs Cargo.
Importing the package without that file fails and names the file that is missing.
The file works only on the operating system and processor it was built for,
so each system builds its own.
A bundler leaves it out of a bundle:
a program that bundles this package still needs it in `node_modules`.

## What `node:ffi` asks for

- Node 26.9 or newer.
  From 26.1 on it needs the flag `--experimental-ffi`.
  Bun and Deno have no `node:ffi`.
- Node prints one `ExperimentalWarning` in each program that uses it.
- The names and types in `src/rust-library.ts` must match [`package/fs-id/c-library`](../c-library/README.md).
  Nothing checks that,
  and a mismatch can end the process,
  so change both together.

A call through `node:ffi` holds up everything else in Node until it returns.
The Rust side therefore works on a thread of its own,
and this package asks for the answer between pauses of a millisecond.
[Why it was built this way](../../../doc/decision/the-typescript-filesystem-identity-package-calls-the-rust-one.md).

## Checks

```text
pants --no-pantsd export-codegen //package/fs-id/core:buildAndTest
pants --no-pantsd export-codegen //package/fs-id/core:lint
```

CI builds the library and names a real volume on Linux,
macOS and Windows.
