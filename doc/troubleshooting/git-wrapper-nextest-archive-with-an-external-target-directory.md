# Git wrapper test archive fails with an external build directory in nextest `0.9.152`

## Symptom

Codex reproduced this on a fresh OVH worker.
The changes and the verification at 2026-12-13T10:29:29+00:00 await owner review.

With Cargo's build cache outside the checkout,
the tests built but `native:test:archive` exited 103.
The worker reported the following messages.

```text
# package/git-policy/cli/mise.toml
error: error creating archive `target/verification/native-tests.tar.zst`
  error writing to archive
  No such file or directory (os error 2) at path
```

The path was `/work/Monochromatic/package/git-policy/cli/target/verification/.atomicwrited7LiCr`.

## Root cause

The package chose a relative archive name.
At `1ad76c486e`,
`package/git-policy/cli/mise.toml:176` and line 183 launched the archiver directly.
The output option in the task's `run` value was

```text
# package/git-policy/cli/mise.toml
--archive-file target/verification/native-tests.tar.zst
```

The compiler populated `/work/reused-test-builds`.
The temporary archive needed a different parent under the package.
That directory did not exist.
A previous check that happened to create it masked the missing step.

At `8fb04752f1`,
`package/git-policy/cli/mise.toml:176` to line 186 give the archive task a prerequisite.
It creates the parent even when Cargo writes elsewhere.

```toml
# package/git-policy/cli/mise.toml
[tasks."native:test:archive"]
depends = ["native:test:prepare-archive"]
```

```ts
// package/git-policy/cli/mise.toml
mkdirSync('target/verification', { recursive: true })
```

## Verification

Use a disposable checkout with the locked tools and dependencies already available offline.
Start without `package/git-policy/cli/target/verification` and point both Cargo directories outside the checkout.

```sh
# package/git-policy/cli/mise.toml
CARGO_TARGET_DIR="$HOME/temp/agent/git-archive-check/build" \
CARGO_BUILD_BUILD_DIR="$HOME/temp/agent/git-archive-check/build" \
mise run //package/git-policy/cli:native:test:archive
```

- At `1ad76c486e` the absent directory produced the failure.
  Creating the directory let the same task write 91,179,611 bytes.
- At `8fb04752f1` the worker moved its verified archive aside,
  checked that the parent directory was absent and ran the task.
  It wrote 42 files into a 91,188,481-byte archive.
  Both builds produced the same executable by SHA-256.

## Verified workarounds

For the affected revision on Linux,
run `mkdir --parents package/git-policy/cli/target/verification` at the repository root.
That fixes this checkout only.
It leaves the directory in place.

## What does not work

A populated Cargo cache alone left the archive parent missing.
An archive built on the worker still needs a separate check on the receiving machine.

## Upstream filing artifact

No upstream filing.
The missing directory belonged to the package task.
