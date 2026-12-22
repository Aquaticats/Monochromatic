# Gate arguments reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its test binding.

## Boundary and revision

`cases.json` freezes the pure behavior and the filesystem/process refusals of these
TypeScript modules at commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`:

- `package/git-policy/cli/bin/native-gate-arguments.ts`.
- `package/git-policy/cli/bin/native-gate-caps.ts`.
- `package/git-policy/cli/bin/native-gate-error.ts`.
- `package/git-policy/cli/bin/native-gate-test-filter.ts`.
- `package/git-policy/cli/bin/native-gate-unit-name.ts`.
- `package/git-policy/cli/bin/native-gate-clippy-toolchain.ts`.

The cases also read `package/git-policy/cli/bin/native-test-containerfile.ts`
for `runArguments`,
`package/mutation-test/cli-cargo-mutants/src/container-limits.ts` for the shared
memory-size grammar,
and the locked-toolchain and lock-file readers of
`package/test-harness/core-matrix/src`.

The corpus covers the terms of these TypeScript test files:

- `package/git-policy/cli/bin/native-gate-arguments.unit.test.ts`.
- `package/git-policy/cli/bin/native-gate-caps.unit.test.ts`.
- `package/git-policy/cli/bin/native-gate-test-filter.unit.test.ts`.
- `package/git-policy/cli/bin/native-gate-unit-name.unit.test.ts`.
- `package/git-policy/cli/bin/native-gate-clippy-toolchain.unit.test.ts`.

`native-gate-error.ts` has no unit test of its own;
its class name,
message,
string form and `instanceof Error` answer are captured directly.

## Fixture shape

`cases.json` holds one document with:

- `schemaVersion` and `about`;
- `captureCommit`;
- `sourceFiles` and `sourceTestFiles`;
- `normalizedFields`;
- `cases`,
  each with `id`,
  `group`,
  `operation`,
  `sourceTest` (when the case comes from a TypeScript test name),
  `input` and `expected`.

Cases group as `error` (2),
`unit-name` (42),
`caps` (50),
`arguments` (115),
`test-filter` (28) and
`clippy-toolchain` (30):
267 cases in all.

Accepted operations record `{"kind":"ok","value":...}`;
refusals record `{"kind":"error","name":"...","message":"..."}`.
Wait-dependent TypeScript cases answer a value directly.
The clippy-toolchain cases also record the argument arrays the stand-in `rustup`
received under `calls`.
The corpus covers duplicate flags,
attached `--flag=value` spellings,
unknown options and flags,
malformed whole numbers and deadlines,
effective option precedence,
empty and shell-bearing test filters,
label and worktree-name refusals,
all caps refusals,
and the locked-toolchain filesystem and `rustup` refusal paths.

No fixture holds a clock reading,
random value,
host path or process identifier.

## Reproduction

The disposable generator was run twice from the repository root with
Node `v26.15.1` on the captured commit,
writing to two separate directories under
`${HOME}/temp/agent/port-gate-arguments-for-git-6360-scratch`:

```sh
# repository root
node --no-warnings <disposable-generator.ts> <first-output-directory>
node --no-warnings <disposable-generator.ts> <second-output-directory>
diff -r <first-output-directory> <second-output-directory>
```

Both runs wrote 267 cases and `diff -r` reported no difference.
The generator is not committed.
It imported the TypeScript modules with Node's built-in type stripping,
materialized its temporary lock files,
sysroot entries and stand-in `rustup` under a disposable folder,
and wrote `JSON.stringify(document, null, 2)` plus one newline.
Rejection paths were captured in the same comparison.

## Normalization and limits

Only these normalizations were applied:

- Filesystem paths under the disposable clippy fixture root are rewritten as `<root>`.
- The no-lock refusal rewrites its start directory as `<start>`.
- A `rustup` spawn failure rewrites the runtime error sentence as `<runtime-error>`.
- An invalid lock JSON parser sentence is rewritten as `<JSON.parse error>`.
- `localStamp` cases run in child Node processes with a named `TZ` time zone;
  each stores the zone, the instant in epoch milliseconds, the stamp and the local parts.

Everything outside this boundary was excluded:
no container,
systemd unit,
gate,
rustup toolchain installation,
network or mutation campaign was started or read.
The clippy-toolchain cases used an inert Node stand-in `rustup` that only logged its
arguments and answered from environment variables.
The `LocalParts` component mapping is captured explicitly because this host's zone
is not part of the reproducible fixture.
