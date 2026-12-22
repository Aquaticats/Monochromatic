# Tool lock check reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript lock check at commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
Open:
the Rust port and its bindings.

## Boundary

These fixtures freeze the behavior of:

- `package/git-policy/cli/bin/native-lock-check.ts`
- the option parsing and main exit path of
  `package/git-policy/cli/bin/native-gate-arguments.ts`,
  `package/git-policy/cli/bin/native-gate-main.ts` and
  `package/git-policy/cli/bin/native-gate-run.ts`
- the unit cases of
  `package/git-policy/cli/bin/native-lock-check.unit.test.ts`

The fixtures cover the recorded manifest directories,
the first-error-line reader and its report width,
locked and unlocked cargo metadata arguments,
per-manifest refresh before the locked check,
success and failure lines,
the exit status,
unknown and malformed options,
attached values and repeated refresh flags,
the `--` separator and `-` positional,
relative checkout and `..` path resolution,
the omitted checkout fallback,
start failure for a missing directory and a missing cargo program,
a signal-ended cargo process,
and multibyte text at the report width.

No fixture invokes real cargo or writes a repository lockfile.
Every cargo run is a stand-in that replays recorded outcomes.

## Capture and stability

The capture used Node `v26.15.1` on `en-CA`.
Each capture ran twice in separate disposable trees
and the two outputs were byte-identical.
The capture driver was a temporary TypeScript file outside the repository and
is not committed.
The committed corpus holds only inputs,
expected outputs and fixture source bytes.

## Normalization limits

- `pure-cases.json` is not normalized.
- `cli-cases.json` replaces the disposable fixture root with `<fixture>`
  in argument templates,
  working-directory templates,
  standard output,
  standard error and recorded invocation directories.
- The stand-in program directory is isolated on `PATH`,
  and `CARGO_TARGET_DIR` is absent for every case.
- A signal-ended cargo process reports status `-1` and its captured error line.
- A cargo program that never started reports status `-1` and an empty detail,
  matching the deployed TypeScript command.
- The 600-second metadata deadline branch is not exercised by the capture,
  because no fixture waits for that bound.

## Fixture groups

- `pure-cases.json`:
  typed cases for `firstErrorLine`,
  `metadataArguments` and `recordedManifestDirectories`.
- `cli-cases.json`:
  command-line cases with disposable directories,
  optional fixture files,
  recorded cargo outcomes,
  and the expected status,
  streams and cargo invocations.
- `crates/sample/`:
  committed manifest and library source with `.fixture` suffixes.
  A test copies them to the directory named without `.fixture`.

## Reproduce

Replay the pure values against the live TypeScript module from the repository root:

```sh
# package/git-policy/cli.container-tests/fixtures/tool-lock-check/README.md
node --input-type=module-typescript --no-warnings -e '
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const ts = await import(pathToFileURL("package/git-policy/cli/bin/native-lock-check.ts").href);
const fixture = JSON.parse(await readFile(
  "package/git-policy/cli.container-tests/fixtures/tool-lock-check/pure-cases.json", "utf8"));
for (const testCase of fixture.cases) {
  const actual = testCase.operation === "firstErrorLine"
    ? ts.firstErrorLine(testCase.input)
    : testCase.operation === "metadataArguments"
      ? ts.metadataArguments(testCase.input)
      : [...ts.recordedManifestDirectories];
  if (JSON.stringify(actual) !== JSON.stringify(testCase.expected.value))
    throw new Error(`mismatch in ${testCase.id}`);
}
console.log(`matched ${fixture.cases.length} pure cases`);
'
```

Run the live TypeScript unit suite from the repository root:

```sh
# package/git-policy/cli.container-tests/fixtures/tool-lock-check/README.md
node package/git-policy/cli/bin/native-lock-check.unit.test.ts
```

For a CLI case,
materialize its directories and `.fixture` files in a disposable tree,
put a stand-in `cargo` first on an isolated `PATH`,
replace `<fixture>` in its arguments and working directory,
and run `node package/git-policy/cli/bin/native-lock-check.ts` with them.
The stand-in records each call's directory and argument array and replays
the case's recorded outcomes in order.
