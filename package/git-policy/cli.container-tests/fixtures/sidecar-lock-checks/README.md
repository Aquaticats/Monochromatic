# Sidecar lock check reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript sidecar lock check at commit `3af15d15c180d57222bb899de1a05b70365f0930`.
Open:
the Rust port and its bindings.

## Boundary

These fixtures freeze the behavior of:

- `package/git-policy/cli/bin/native-sidecar-lock-check.ts`
- `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts`
- `package/git-policy/cli/bin/native-sidecar-locks.ts`
- the unit cases of `package/git-policy/cli/bin/native-sidecar-lock-check.unit.test.ts`

The fixtures cover lock package sorting and duplicate handling,
malformed `cargo metadata` documents,
stale dependency comparison,
sibling sidecar traversal and manifest checks,
Cargo refusal line selection,
Pants task command naming,
problem description lines,
the exact `cargo metadata` and `cargo tree` arguments,
exit-status and signal refusal paths,
malformed Cargo lock files,
stale Cargo locks,
workspace dependency aliases,
normal,
build and dev dependency edges across targets,
and the package directory entry point in `native-sidecar-locks.ts`.

Real `cargo` runs in these fixtures never write a lock file.
Every command passes `--locked`,
and the `cargo metadata` and `cargo tree` reads also pass `--offline`.
No policy edit or lock regeneration runs.
When an offline read reports a locked package missing from this computer,
the sidecar reader runs `cargo fetch --locked --manifest-path <sidecar>/Cargo.toml`
to download exactly the packages that lock names,
then reads the sidecar again.
A stale lock is never fetched:
the `--locked` metadata refusal reports it as a stale lock with the `lock.members` advice.
The `describeProblem` cases name a package the offline cache lacks as a missing download
with the `cargo fetch --locked` command,
while a stale lock keeps the `lock.members` advice.

## Capture and stability

The capture used Node `v26.15.1` and Cargo `1.103.0-nightly (27b02cce6 2026-12-18)` on `en-CA` collation.
Each capture ran twice in separate disposable trees and the two outputs were byte-identical.

The capture driver was a temporary TypeScript file outside the repository and is not committed.
The committed corpus holds only inputs,
expected outputs and fixture crate sources.

## Normalization limits

- `pure-cases.json` and `collation-order.json` are not normalized.
- `traversal-cases.json` replaces the disposable fixture root with `<fixture>`.
  A missing parent directory records only the error name;
  its message is not frozen.
- `read-resolution-cases.json` replaces the fixture root with `<fixture>`.
  The JSON parse failure in `metadata-not-json` records the JavaScript error name
  and the message `<JSON.parse error>`;
  Rust records its own parser message for that rejected input.
- `integration-cases.json` replaces the fixture root with `<fixture>` in paths,
  Cargo refusals and diagnostics,
  including the part after a `/package/` segment that a Pants task command prints.
  Cargo refusal text is the text of the recorded Cargo version.
- Committed crate files carry a `.fixture` suffix so Cargo does not discover them.
  A test copies each file to the directory named without `.fixture`.

## Fixture groups

- `pure-cases.json`:
  typed cases for `lockedPackages`,
  `staleDependencies`,
  `refusalLine`,
  `pantsTaskCommandOf` and `describeProblem`.
- `collation-order.json`:
  printable ASCII order produced by `localeCompare` and used to sort packages.
- `traversal-cases.json`:
  materialized sibling trees and expected `sidecarDirectories` results.
- `read-resolution-cases.json`:
  stand-in `cargo` outcomes,
  expected `readResolution` values or rejections,
  and the exact command arguments and working directory.
- `integration-cases.json`:
  real Cargo cases over materialized crates for workspace aliases,
  dependency edges,
  malformed locks and the entry point report.
- `crates/`:
  committed manifests,
  locks and library sources materialized for the integration cases.

## Reproduce

Run the live TypeScript unit suite from the repository root:

```sh
# package/git-policy/cli.container-tests/fixtures/sidecar-lock-checks/README.md
node package/git-policy/cli/bin/native-sidecar-lock-check.unit.test.ts
```

Replay the pure fixture values against the live TypeScript module from the repository root:

```sh
# package/git-policy/cli.container-tests/fixtures/sidecar-lock-checks/README.md
node --input-type=module-typescript --no-warnings -e '
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const ts = await import(pathToFileURL("package/git-policy/cli/bin/native-sidecar-lock-check.ts").href);
const fixturePath = "package/git-policy/cli.container-tests/fixtures/" +
  "sidecar-lock-checks/pure-cases.json";
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
for (const testCase of fixture.cases) {
  let actual;
  try {
    actual = { value: ts[testCase.operation](testCase.input) };
  } catch (error) {
    actual = { error: { name: error.name, message: error.message } };
  }
  if (JSON.stringify(actual) !== JSON.stringify(testCase.expected))
    throw new Error(`mismatch in ${testCase.id}`);
}
console.log(`matched ${fixture.cases.length} pure cases`);
'
```

For the Cargo-backed cases,
materialize `crates/<tree>/` by copying each `*.fixture` to the same name without `.fixture`,
then call `sidecarLockProblems` and `describeProblem` from the TypeScript module on the tree's `cli` directory.
The read-resolution cases use a temporary executable `cargo` on `PATH` that replays the recorded status and output.
