# Gate verdict and proof fixtures

## What this corpus is

These files hold reference inputs and expected outputs for the pure record readers and checks of the native gate
verdict and proof layer.
They were captured from the TypeScript implementation at commit `4f99689a7756fec443314b6917628f6f9f565143`.
They freeze behavior for the Rust port of issue 6360 without a container build,
a real gate,
a mutation campaign or a systemd unit.
No expected value holds a capture-time clock reading,
scratch path,
process id or random identifier.

Each fixture lists the captured modules in its `sources` field,
with repository-relative paths.

## Boundary

Frozen here:

- gate log verdict extraction and the bounded wait in `package/git-policy/cli/bin/native-gate-verdict-reader.ts`
- check-answer record naming,
  reading,
  writing and status lines in `package/git-policy/cli/bin/native-check-answers.ts`,
  `package/git-policy/cli/bin/native-check-answers-reading.ts` and
  `package/git-policy/cli/bin/native-gate-check-lines.ts`
- the gate verdict command in `package/git-policy/cli/bin/native-gate-verdict.ts`
- the gate proof record reader,
  limit comparison and passed record shape in `package/git-policy/cli/bin/native-gate-proof.ts`
- the manifest record written by `package/git-policy/cli/bin/native-gate-manifest.ts`,
  `package/git-policy/cli/bin/native-gate-manifest-writer.ts`,
  `package/git-policy/cli/bin/native-gate-run-manifest.ts`,
  `package/git-policy/cli/bin/native-gate-run-containers.ts` and
  `package/git-policy/cli/bin/native-gate-container-identity.ts`

Outside this corpus:

- anything that builds an image,
  starts a container,
  starts a unit or moves a worktree
- planted-control records,
  mutation campaign records and end-to-end records
- release guards and host-side command runners

## How a case is read

Every fixture is a JSON object with these fields:

- `about`:
  what the file fixes.
- `captureRevision`:
  the commit of the captured TypeScript.
- `sources`:
  repository-relative source paths the behavior comes from.
- `recordKind`:
  the kind of record or input the cases cover.
- `parsedInto`:
  what a reader produces from that input.
- `acceptedAsEvidence`:
  whether the parsed value is accepted as proof,
  and on what condition.
- `hostRequirements`:
  optional host condition a case depends on.
- `normalizedFields`:
  the exact normalizations applied to captured output.
- `cases`:
  the cases,
  each with `name`,
  `operation`,
  `input`,
  `expected` and optional `requiresHost`.

A case name starts with `accepted-` when the reader returns a value and `rejected-` when it returns no proof,
refuses,
reports a negative check answer or ends nonzero.
A writer case also starts with `accepted-` and holds the bytes the writer produced.
An `input` uses repository-relative file paths or fixed synthetic fixture values;
the probe materializes those paths under a disposable scratch directory at run time.
Values such as `/work/package/git-policy/cli/target/gate-fixtures` and `/work/git-policy-cli` inside a record are
fixed synthetic stand-ins for a gate worktree,
not host paths,
and stay identical on every machine.

## Parsed versus accepted as evidence

- `verdict/verdict-lines.json`,
  `verdict/wait-for-verdict.json` and `verdict/read-gate-log.json`:
  parsed for the gate's own verdict and never accepted as campaign proof.
- `verdict/check-answer-paths.json`:
  naming rules only,
  not a record kind.
- `verdict/check-answers.json` and `verdict/verdict-cli.json`:
  parsed as the answer of the checks beside a gate;
  accepted for the verdict command's exit status only when the start record,
  every answer and the end record parse;
  never accepted as campaign proof.
- `proof/read-gate-record.json`:
  parsed only;
  acceptance is decided by the caller.
- `proof/limits.json`:
  parsed from a recorded container argument list;
  accepted only when every argument is one the runners write and the
  list holds exactly one finite memory bound and one finite process bound.
- `proof/passing-gate-evidence.json`:
  accepted as proof only when the manifest names the asked image,
  `tests` and `clippy` are true,
  any image in the passed record matches,
  and the gate limits are at least the campaign limits.
- `proof/manifest-record.json` and `proof/run-manifest-record.json`:
  written manifest records;
  accepted only together with a matching passed record.
- `verdict/constants.json`:
  exported constants and bounds,
  not a record.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
Four files were edited over their parsed JSON,
not recaptured:

- `verdict/constants.json`:
  `noChecksStartedSentence` says no Rust checks were started,
  and `recordedCheckTasks` lists the two remaining tasks.
- `verdict/check-answer-paths.json`:
  the default named-checks case lists the two remaining tasks.
- `verdict/verdict-cli.json` and `verdict/check-answers.json`:
  every start record and answer map lists the two remaining checks,
  the checks header says the Rust checks started beside the gate,
  the pending wrong lines no longer name `lint.oxlint`,
  the case that reported a missing `lint.oxlint` answer now leaves `lint.types` unanswered and running,
  and the case names say all checks rather than all three.

The remaining TypeScript compiler wording in the failed lint.types answers is recorded answer data,
not a sentence the programs print.

## Normalization

Every fixture is stable across two captures with byte-identical output.
The only transformations applied to captured output are:

- `verdict/read-gate-log.json`:
  the disposable scratch root in a refusal message is replaced by `<root>`,
  and the appended runtime error text after the colon is replaced by `<runtime-error>`.
- `verdict/check-answers.json`:
  the same two replacements,
  and the answers map is written as an array in start-record check order.
- `verdict/verdict-cli.json`:
  the same path and runtime-error replacements.
- `proof/read-gate-record.json`:
  the same path and runtime-error replacements.
- `proof/passing-gate-evidence.json`:
  the same replacements,
  and captured stdout and stderr lines are sorted because the reader checks directories
  concurrently without a promise of order.
- `proof/limits.json`:
  captured diagnostics are sorted only.
- `proof/manifest-record.json`:
  the evidence directory is supplied by the probe as `<root>/evidence`;
  the writer omits it from the record itself.
- `proof/run-manifest-record.json`:
  the disposable scratch root in container `cidFile` paths and in the written manifest text is replaced by `<root>`.

No timing,
temporary path or machine-dependent metadata appears in any expected value.
Text that looks like a timestamp,
`20261130T101500-0500`,
is a fixed fixture label naming a gate unit and not a time of capture.

## Limitations and gaps

- The wait is driven by an injected clock,
  sleep and log read,
  so no timer or wall time affects a case.
- The verdict command runs through Node with a stand-in `systemctl` first on `PATH`;
  no host unit is asked or started.
- Cases marked `requiresHost: "disk-weight-arguments"` depend on the captured host returning
  `--blkio-weight=10` and `--cgroup-conf=io.weight=10` from `diskWeightArguments`.
  On a host whose cgroup does not expose `io.weight` those two arguments are not among the written arguments and the
  full-weight positive case would be rejected;
  the non-weight positive case holds on either host.
- Check-answer records support only a running or ended state and a whole-number end status.
  There is no separate deferred status;
  a missing end record means still running,
  and a missing answer with a running unit is reported as still running.
  No other status shape is supported.
- Gate proof has no deferred status:
  an absent `passed.json` is no proof,
  an absent `manifest.json` is no proof,
  and a malformed record is no proof.
  A passed record without its `image` field is accepted only from the matching manifest.
- The actual TypeScript accepts `--pids-limit= 512` because the process bound is read through `Number`,
  and returns no record with no diagnostic for `--pids-limit=many`.
  Both are frozen as current behavior.
- The verdict command with a custom marker over a log holding no interesting line prints a leading empty line,
  because an empty verdict line list is joined into one empty string.
  This is frozen as current behavior.
- The manifest writer operations have no rejection branch;
  only written outputs are frozen.
- The detail of a JSON parse error after the colon is normalized,
  so a Node message wording change does not fail a fixture while the reader message before the colon stays exact.
- The generator is not committed because the task forbids committing TypeScript generators.
  A disposable Node probe replayed every case twice into separate directories,
  and `diff -r` reported both runs byte-identical.

## Recheck command

Run from the repository root.
This checks every case in `verdict/verdict-lines.json` and the constants marker against the TypeScript,
with no TypeScript compiler and no build:

```bash
# recheck verdict lines and constants from repository root
node --input-type=module-typescript --no-warnings -e '
import { readFile } from "node:fs/promises";
import {
  verdictLinesOf, tailLinesOf, isInterestingLine,
} from "./package/git-policy/cli/bin/native-gate-verdict-reader.ts";
import { gateExitStatusMarker } from "./package/git-policy/cli/bin/native-gate-unit.ts";
const base = "package/git-policy/cli.container-tests/fixtures/gate-verdicts";
const verdict = JSON.parse(
  await readFile(`${base}/verdict/verdict-lines.json`, "utf8")
);
const dispatch = {
  "verdict-lines-of": (i) => ({ lines: [...verdictLinesOf({ text: i.text })] }),
  "is-interesting-line": (i) => ({ interesting: isInterestingLine({ line: i.line }) }),
  "tail-lines-of": (i) => ({ lines: [...tailLinesOf({ text: i.text, count: i.count })] }),
};
for (const c of verdict.cases) {
  const got = dispatch[c.operation](c.input);
  if (JSON.stringify(got) !== JSON.stringify(c.expected))
    throw new Error(`drift ${c.name}`);
}
const constants = JSON.parse(
  await readFile(`${base}/verdict/constants.json`, "utf8")
);
if (constants.cases[0].expected.gateExitStatusMarker !== gateExitStatusMarker)
  throw new Error("drift constants");
console.log("verdict fixtures match");
'
```

This checks representative proof cases,
including the limit reader,
the comparison and the passed record shape:

```bash
# recheck proof limits and passed record from repository root
node --input-type=module-typescript --no-warnings -e '
import { readFile } from "node:fs/promises";
import {
  containerLimitsOf, limitsAtLeast, gatePassedRecord,
} from "./package/git-policy/cli/bin/native-gate-proof.ts";
const limits = JSON.parse(await readFile(
  "package/git-policy/cli.container-tests/fixtures/gate-verdicts/proof/limits.json",
  "utf8",
));
const accepted = limits.cases.find(
  (x) => x.name === "accepted-full-gate-run-arguments",
);
const got = {
  accepted: [...containerLimitsOf(accepted.input.limits)], stdout: [], stderr: [],
};
if (JSON.stringify(got) !== JSON.stringify(accepted.expected))
  throw new Error("drift limits");
const lower = limits.cases.find(
  (x) => x.name === "rejected-lower-process-limit",
);
if (limitsAtLeast(lower.input) !== lower.expected.result)
  throw new Error("drift comparison");
const passed = limits.cases.find(
  (x) => x.name === "accepted-written-passed-record-shape",
);
if (JSON.stringify(gatePassedRecord(passed.input.image))
  !== JSON.stringify(passed.expected.record))
  throw new Error("drift passed record");
console.log("proof fixtures match");
'
```

## The checks as one Pants command each

On 2026-12-25 the check list of `verdict/constants.json` and the not-started lines of `verdict/check-answers.json` and `verdict/verdict-cli.json` were edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``verdict/constants.json`, `verdict/check-answers.json` and `verdict/verdict-cli.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.
