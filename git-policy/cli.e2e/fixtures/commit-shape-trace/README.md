# Commit-shape trace reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the commit-shape trace miner.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These fixtures are the durable oracle for the `cli.e2e` commit-shape trace miner,
its log parser and its trace reader.
They capture the current TypeScript answers on fixed inputs and include the tracked trace only by citation and exercise.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
All fixture input paths and paths cited in this file are repository-relative.
The toy repository has no remote and no push is made.
No Git date variable is set anywhere in the capture.

## Captured revision

Captured at the commit checked out before the fixture commit,
`4f99689a7756fec443314b6917628f6f9f565143`.
The TypeScript sources read by the capture were unchanged by the fixture commit.
The captured files are:

- `package/git-policy/cli/e2e/commit-shape-trace-generator.ts`
- `package/git-policy/cli/e2e/commit-shape-log-fixture.ts`
- `package/git-policy/cli/e2e/commit-shape-trace-fixture.ts`

The tracked trace `package/git-policy/cli/e2e/commit-shape-trace.json` is cited and exercised,
never copied into this directory.
The capture ran with Node v26.15.1 and Git 2.56.1.

## Determinism and normalization

The toy repository is a linear history of four commits with explicit file modes,
a binary executable,
a symlink,
a rename,
a deletion,
a type change,
a new path and a mode-only change.
The generator's `--format=%x1ecommit` emits no commit ID,
date,
author or message.
Blob IDs and sizes depend only on file bytes and tree modes,
and `--no-merges --reverse` orders the linear chain.
Two toy repositories built at different times therefore produce the same raw log and trace bytes,
which was checked against both the raw log fixture and the full trace fixture.
The default `--limit` value gives the `--limit 4000` output.
An explicit `--limit` larger than the commit count gives the same bytes.

No timing,
temporary path or machine field is stored in a fixture.
The generator writes timestamped log lines and Node stack traces with the run's paths;
the fixtures store only the thrown error name and message,
plus the CLI exit code where a process exits.
Stack frames and log lines are excluded from every error fixture.
`empty-repository.error.json` contains `/usr/bin/git` because that is the literal `REAL_GIT` constant
in the generator source,
not a path taken from the capture machine.
With a space,
`--limit -1` is rejected by Node's argument parser as an ambiguous option value before miner validation;
the negative-limit fixture exercises the miner's own `RangeError` through `--limit=-1`.

## Toy repository and miner fixtures

- `toy-repository.raw-log.input`:
  exact bytes of the generator's `git log` stream for the toy repository,
  with NUL separators and a record separator byte per commit.
- `toy-repository.parsed.json`:
  expected `parseCommitShapeLog` answer for `toy-repository.raw-log.input`.
- `toy-repository.blob-oids.expected.json`:
  expected `collectBlobOids` answer for the parsed log.
- `toy-repository.blob-sizes.input`:
  exact `git cat-file --batch-check` output for those blob IDs.
- `toy-repository.blob-sizes.expected.json`:
  expected `parseBlobSizes` mapping for that output.
- `toy-repository.trace.json`:
  miner output for `--limit 4000`,
  the default limit,
  and `--limit 5`.
- `toy-repository.trace.limit-1.json`:
  miner output for `--limit 1`,
  the newest commit in oldest-first order.
- `toy-repository.trace.limit-2.json`:
  miner output for `--limit 2`.
- `empty-repository.error.json`:
  rejected absent commit history,
  with exit code 1 and `TraceGitError`.
- `limit-0.error.json`:
  rejected `--limit 0`,
  with exit code 1 and `RangeError`.
- `limit-abc.error.json`:
  rejected `--limit abc`,
  with exit code 1 and `RangeError`.
- `limit-negative.error.json`:
  rejected `--limit=-1`,
  with exit code 1 and `RangeError`.
- `limit-fraction.error.json`:
  rejected `--limit 1.5`,
  with exit code 1 and `RangeError`.
- `limit-unsafe-integer.error.json`:
  rejected `--limit 9007199254740992`,
  with exit code 1 and `RangeError`.

## Log parser fixtures

Accepted inputs:

- `toy-repository.raw-log.input` has expected output `toy-repository.parsed.json`.
- `log-empty.input` has expected output `log-empty.parsed.json`,
  an empty commit array.

Rejected inputs,
each paired with its expected `CommitShapeLogError` fixture:

- `log-malformed-header.input` with `log-malformed-header.error.json`.
- `log-unknown-status.input` with `log-unknown-status.error.json`,
  the unknown change kind `X`.
- `log-markerless.input` with `log-markerless.error.json`.
- `log-truncated-raw.input` with `log-truncated-raw.error.json`.
- `log-truncated-rename.input` with `log-truncated-rename.error.json`.
- `log-malformed-numstat.input` with `log-malformed-numstat.error.json`.
- `log-noncount-numstat.input` with `log-noncount-numstat.error.json`.
- `log-truncated-numstat-rename.input` with `log-truncated-numstat-rename.error.json`.
- `log-unpaired-numstat.input` with `log-unpaired-numstat.error.json`.
- `log-raw-count-mismatch.input` with `log-raw-count-mismatch.error.json`.

## Trace reader and round trip fixtures

Accepted round trips:

- `toy-repository.trace.json` serializes byte-identically after `assertCommitShapeTrace(JSON.parse(text))`.
- `toy-repository.trace.limit-1.json` and `toy-repository.trace.limit-2.json` do the same.
- `package/git-policy/cli/e2e/commit-shape-trace.json` serializes byte-identically in place,
  without a copy in this directory;
  `tracked-trace.round-trip.expected.json` records the expected summary and input path.

Rejected trace documents,
each paired with its expected `CommitShapeTraceError` fixture:

- `trace-schema-mismatch.input.json` with `trace-schema-mismatch.error.json`.
- `trace-not-object.input.json` with `trace-not-object.error.json`.
- `trace-header-malformed.input.json` with `trace-header-malformed.error.json`.
- `trace-count-mismatch.input.json` with `trace-count-mismatch.error.json`.
- `trace-path-out-of-range.input.json` with `trace-path-out-of-range.error.json`.
- `trace-unknown-kind.input.json` with `trace-unknown-kind.error.json`,
  the unknown change kind `copy`.
- `trace-unknown-mode.input.json` with `trace-unknown-mode.error.json`.

## Blob size helper fixtures

- `toy-repository.blob-sizes.input` has expected output `toy-repository.blob-sizes.expected.json`.
- `blob-sizes-missing.input` has expected error `blob-sizes-missing.error.json`.

## Checks recorded at capture

Each case was executed through the actual TypeScript code twice in separate Node processes,
and the two outputs were byte-compared with each other and with the expected fixture.
Every accepted case was paired with a rejected or different input:

- accepted log parsing differs from the rejected unknown-status answer;
- the accepted trace round trip differs from the rejected trace count mismatch;
- the full miner capture differs from the rejected empty repository answer;
- `--limit 1` differs from `--limit 2`,
  and both differ from the rejected `--limit 0` answer;
- `--limit 5` and the omitted limit equal the `--limit 4000` capture byte for byte;
- the tracked trace round trip is byte-identical and differs from the rejected unknown-kind answer.

## Limitations

- The generator always writes the literal source text `Monochromatic repository`,
  even when run on the toy repository;
  the trace fixtures preserve that literal.
- The real capture uses `git log -M` only,
  so the raw log has no copy (`C`) or gitlink (`160000`) records.
  Type changes (`T`) and renames (`R`) are present.
  The existing unit tests cover the other parser and model branches,
  but no real-capture fixture here has them.
- The rejected miner fixtures pin the TypeScript error name and message.
  Matching that wording is a port decision,
  not an interface obligation invented by this directory.
- The tracked trace summary records the counts seen at capture;
  the tracked trace itself remains the input that the round trip exercises.

## Reproduction commands

Run the three blocks in order in one shell so `$REPRO` and its environment stay set.
The first block rebuilds the toy repository,
compares the raw log and positive miner fixtures,
and stops the toy repository's commit service.
It writes only under a new folder in `~/temp/agent`.

```bash
# package/git-policy/cli.e2e/fixtures/commit-shape-trace/README.md
# Run from the repository root.
set -eu
mkdir -p "${HOME}/temp/agent"
REPRO="$(mktemp -d "${HOME}/temp/agent/commit-shape-trace-repro-XXXXXX")"
mkdir -p "${REPRO}/home" "${REPRO}/runtime" "${REPRO}/ws/e2e"
chmod 700 "${REPRO}/runtime"
export HOME="${REPRO}/home"
export XDG_RUNTIME_DIR="${REPRO}/runtime"
unset DBUS_SESSION_BUS_ADDRESS
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
FIXTURES=package/git-policy/cli.e2e/fixtures/commit-shape-trace

(
  cd "${REPRO}"
  git -c init.defaultBranch=main init --quiet toy-repository
  cd toy-repository
  mkdir -p src bin docs nested/deep
  printf 'export const one = 1;\nexport const two = 2;\nexport const three = 3;\n' > src/one.ts
  printf '#!/bin/sh\000binary payload\n' > bin/tool
  chmod 755 bin/tool
  ln -s src/one.ts link
  printf '# Guide\nalpha\nbeta\n' > docs/guide.md
  printf 'remove me\n' > old.txt
  git add -- src/one.ts bin/tool link docs/guide.md old.txt
  git -c user.name=toy -c user.email=toy@example.invalid commit --quiet \
    -m 'add text, binary, executable, symlink' -- src/one.ts bin/tool link docs/guide.md old.txt
  printf 'export const one = 1;\nexport const two = 2;\nexport const three = 3;\nexport const four = 4;\nexport const five = 5;\n' > src/one.ts
  printf '#!/bin/sh\000binary payload changed\n' > bin/tool
  mv docs/guide.md docs/handbook.md
  rm old.txt
  git add -- src/one.ts bin/tool docs/guide.md docs/handbook.md old.txt
  git -c user.name=toy -c user.email=toy@example.invalid commit --quiet \
    -m 'modify, rename, delete, binary' -- src/one.ts bin/tool docs/guide.md docs/handbook.md old.txt
  rm link
  printf 'now a regular file\n' > link
  printf 'deep file\nsecond line\n' > nested/deep/file.txt
  git add -- link nested/deep/file.txt
  git -c user.name=toy -c user.email=toy@example.invalid commit --quiet \
    -m 'type change and new path' -- link nested/deep/file.txt
  chmod 755 src/one.ts
  git add -- src/one.ts
  git -c user.name=toy -c user.email=toy@example.invalid commit --quiet \
    -m 'mode change' -- src/one.ts
)

git -C "${REPRO}/toy-repository" -c log.showSignature=false -c core.quotePath=false log \
  --no-merges --max-count=4000 --reverse -z --format=%x1ecommit --raw --numstat \
  --no-abbrev -M --no-color --no-ext-diff --no-textconv HEAD -- \
  > "${REPRO}/raw-log"
cmp "${REPRO}/raw-log" "${FIXTURES}/toy-repository.raw-log.input"

cp package/git-policy/cli/e2e/commit-shape-trace-generator.ts \
  package/git-policy/cli/e2e/commit-shape-log-fixture.ts \
  package/git-policy/cli/e2e/commit-shape-trace-fixture.ts "${REPRO}/ws/e2e/"
ln -s "${PWD}/node_modules" "${REPRO}/ws/node_modules"

node "${REPRO}/ws/e2e/commit-shape-trace-generator.ts" \
  --repository "${REPRO}/toy-repository" --revision HEAD --limit 4000 >/dev/null 2>&1
cmp "${REPRO}/ws/e2e/commit-shape-trace.json" "${FIXTURES}/toy-repository.trace.json"

for pair in "1:toy-repository.trace.limit-1.json" "2:toy-repository.trace.limit-2.json" "5:toy-repository.trace.json"; do
  limit="${pair%%:*}"
  expected="${pair##*:}"
  node "${REPRO}/ws/e2e/commit-shape-trace-generator.ts" \
    --repository "${REPRO}/toy-repository" --revision HEAD --limit "${limit}" >/dev/null 2>&1
  cmp "${REPRO}/ws/e2e/commit-shape-trace.json" "${FIXTURES}/${expected}"
done

git -C "${REPRO}/toy-repository" monochromatic-git-policy-cli service stop
```

The second block captures the parser,
round-trip and rejected parser fixtures from the actual TypeScript.

```bash
# package/git-policy/cli.e2e/fixtures/commit-shape-trace/README.md
# Run from the repository root after the first block.
node --input-type=module-typescript -e '
import { readFile } from "node:fs/promises";
import { parseCommitShapeLog } from "./package/git-policy/cli/e2e/commit-shape-log-fixture.ts";
import { assertCommitShapeTrace, collectBlobOids, parseBlobSizes, serializeCommitShapeTrace } from "./package/git-policy/cli/e2e/commit-shape-trace-fixture.ts";
const fixtures = "package/git-policy/cli.e2e/fixtures/commit-shape-trace";
const pretty = (value) => JSON.stringify(value, null, 2) + "\n";
const raw = await readFile(`${fixtures}/toy-repository.raw-log.input`, "utf8");
const parsed = parseCommitShapeLog(raw);
if (pretty(parsed) !== await readFile(`${fixtures}/toy-repository.parsed.json`, "utf8")) throw new Error("parsed fixture differs");
if (pretty(collectBlobOids(parsed)) !== await readFile(`${fixtures}/toy-repository.blob-oids.expected.json`, "utf8")) throw new Error("blob oids fixture differs");
if (pretty(Object.fromEntries(parseBlobSizes(await readFile(`${fixtures}/toy-repository.blob-sizes.input`, "utf8")))) !== await readFile(`${fixtures}/toy-repository.blob-sizes.expected.json`, "utf8")) throw new Error("blob sizes fixture differs");
for (const name of ["log-malformed-header", "log-unknown-status", "log-markerless", "log-truncated-raw", "log-truncated-rename", "log-malformed-numstat", "log-noncount-numstat", "log-truncated-numstat-rename", "log-unpaired-numstat", "log-raw-count-mismatch"]) {
  const text = await readFile(`${fixtures}/${name}.input`, "utf8");
  let output;
  try { parseCommitShapeLog(text); } catch (error) { output = pretty({ name: error.name, message: error.message }); }
  if (output !== await readFile(`${fixtures}/${name}.error.json`, "utf8")) throw new Error(`log error fixture differs for ${name}`);
}
const roundTrip = async (path) => {
  const text = await readFile(path, "utf8");
  const output = serializeCommitShapeTrace(assertCommitShapeTrace(JSON.parse(text)));
  if (output !== text) throw new Error(`round trip differs for ${path}`);
};
await roundTrip(`${fixtures}/toy-repository.trace.json`);
await roundTrip(`${fixtures}/toy-repository.trace.limit-1.json`);
await roundTrip(`${fixtures}/toy-repository.trace.limit-2.json`);
await roundTrip("package/git-policy/cli/e2e/commit-shape-trace.json");
for (const name of ["trace-schema-mismatch", "trace-not-object", "trace-header-malformed", "trace-count-mismatch", "trace-path-out-of-range", "trace-unknown-kind", "trace-unknown-mode"]) {
  const text = await readFile(`${fixtures}/${name}.input.json`, "utf8");
  let output;
  try { assertCommitShapeTrace(JSON.parse(text)); } catch (error) { output = pretty({ name: error.name, message: error.message }); }
  if (output !== await readFile(`${fixtures}/${name}.error.json`, "utf8")) throw new Error(`trace error fixture differs for ${name}`);
}
console.log("round trip, parser, trace and blob fixtures ok");
'
```

The third block shows the rejected miner outcomes.
Each command is expected to exit 1 and print the error name and message recorded in the matching fixture;
its logger lines and stack frames carry variable timestamps and temporary paths and are not part of the fixture.

```bash
# package/git-policy/cli.e2e/fixtures/commit-shape-trace/README.md
# Run from the repository root after the first block, which names $REPRO.
git -c init.defaultBranch=main init --quiet "${REPRO}/empty-repository"
set +e
node "${REPRO}/ws/e2e/commit-shape-trace-generator.ts" \
  --repository "${REPRO}/empty-repository" --revision HEAD --limit 4000
echo "empty repository exit=$?"
node "${REPRO}/ws/e2e/commit-shape-trace-generator.ts" \
  --repository "${REPRO}/toy-repository" --revision HEAD --limit 0
echo "limit 0 exit=$?"
node "${REPRO}/ws/e2e/commit-shape-trace-generator.ts" \
  --repository "${REPRO}/toy-repository" --revision HEAD --limit=-1
echo "limit -1 exit=$?"
```
