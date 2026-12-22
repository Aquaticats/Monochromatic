# Mutation record reference fixtures

## Status

Unapproved and non-final reference corpus for issue 6360.
Captured behavior is checked against the TypeScript modules at the source revision below,
and the Rust port is checked against this corpus in its own tests.
No campaign,
container,
service or host change was run to capture it.

## Source revision and boundary

The corpus was captured from the TypeScript sources at commit
`f87292823fbc2cbcbb2b0bcd235f6ab8b445d324` under Node `v26.15.1`.

Each JSON file names the TypeScript module it freezes,
the captured revision and one case list:

- `campaign-protocol.json`:
  `package/mutation-test/cli-cargo-mutants/src/campaign-protocol.ts`,
  covering `recordStartedMarkerProtocol` with new,
  stale and absent attempt directories.
- `campaign-ledger.json`:
  `package/mutation-test/cli-cargo-mutants/src/campaign-ledger.ts`,
  covering exported constants,
  `campaignKey`,
  `readScoredList`,
  `attemptDirectories`,
  `createAttemptDirectory`,
  `readScoredNames`,
  `scoredCount`,
  `seedScoredNames`,
  `mergeScoredNames` and `recordCampaignIdentity`.
- `campaign-report-attempts.json`:
  `package/mutation-test/cli-cargo-mutants/src/campaign-report-attempts.ts`,
  covering `readAttemptOutcomes`,
  `outcomeEntries`,
  `succeededCount`,
  `mutantNameOf`,
  `copySubdirectory` and `copyMutantList`.
- `campaign-report.json`:
  `package/mutation-test/cli-cargo-mutants/src/campaign-report.ts`,
  covering `overlayScoredNames`,
  `plannedMutantCount`,
  `cumulativeStatus` and `composeReport`.
- `campaign-resume.json`:
  the resume record behavior of exported `openAttempt` in
  `package/mutation-test/cli-cargo-mutants/src/campaign-attempt.ts`,
  together with the ledger and protocol records it writes.
  The assignment names a `campaign-resume.ts`,
  which does not exist in the captured TypeScript;
  its exported resume records live in `campaign-attempt.ts`.

## Case shape

Every case has an `id`,
an `operation`,
an optional `setup`,
its `input` and its `expected` outcome.

`setup` creates directories under a disposable root and writes its files verbatim as UTF-8.
The token `<root>` in a case input stands for that disposable root.
`input` keeps `<root>` so a reader can replay the case anywhere.

`expected` holds one of:

- `value`:
  the returned JavaScript value,
  with `undefined` recorded as `null`.
- `error`:
  the thrown error `name`,
  its Node `code` when the error carries one,
  and its `message`.

It also holds the post-operation filesystem state under the root:
`files` maps normalized paths to complete text,
`dirs` lists normalized directories in sorted order,
and `modes` records permission bits only for the paths a case marks with `observeModes`.

All cases include absent,
stale and torn records where the source module reads them:
absent lists,
outcomes and identity files,
torn list lines,
torn JSON documents,
stale attempt entries named like attempt directories,
stale composed report files,
non-record JSON values,
and conflicting campaign identities.

## Normalizations

Only these fields were normalized:

- Each disposable capture root path is replaced by `<root>` in paths,
  returned paths and `CargoMutantsToolingError` messages.
- A non-application error message is recorded as `<system error message>`,
  while its JavaScript `name` and Node `code` are kept.
- A `JSON.parse` error message is recorded as `<JSON.parse error>`,
  while its JavaScript `name` (`SyntaxError`) is kept.
- `CargoMutantsToolingError` messages stay exact apart from the root token.

No input value,
file content,
list order,
count,
returned JSON field or application error sentence was rewritten.
No case holds a clock reading,
random identifier,
process id,
host name or machine identifier.

The TypeScript readers write diagnostic lines to stderr and `openAttempt` writes a resume line to stdout.
Those console side effects are not part of the corpus;
only returned values,
thrown errors and filesystem state are recorded.

## Floors and limitations

- The assignment's `campaign-resume.ts` does not exist in the captured TypeScript.
  `openAttempt` is captured as the resume record writer and seeder.
  Campaign lock acquisition,
  claim files,
  container cleanup,
  pass runners and the fake Podman resume suite in
  `campaign-resume.unit.test.ts` are outside this pure corpus.
- `readScoredList`,
  `readScoredNames` and the report readers are exercised on UTF-8 text only.
  Invalid UTF-8 replacement behavior,
  symlinks and other special files are not captured.
- Permission bits are observed only for directories created by `createAttemptDirectory`
  and `seedScoredNames`.
  Default file modes and umask are not recorded.
- `composeReport` captures key order,
  undefined time omission and fractional `success` arithmetic for the cases shown.
  JavaScript number formatting outside these values is not exhausted here.
- Error message text of operating-system errors and `JSON.parse` errors is normalized,
  while the error class and Node error code are captured.

## Reproduction

The capture ran twice with separate disposable base roots under `$HOME/temp/agent`.
Each run imported the TypeScript modules named above with Node `v26.15.1`,
created one fixture directory per case,
substituted `<root>` only in inputs,
called the operation and collected returned values,
errors,
files,
directories and observed modes.
The two output folders were compared with `diff -r` and had no byte difference.
The capture script is disposable and is not committed.

To replay one case against the TypeScript at the recorded revision:

1. Create a disposable root and materialize `setup.dirs` and `setup.files` under it.
2. Replace `<root>` in every input string with that root.
3. Import the module named by the fixture and call the case `operation` with `input`.
4. Compare the returned value or thrown error against `expected` after the normalizations above.
5. Walk the root recursively and compare every file,
   directory and observed permission mode with `expected.files`,
   `expected.dirs` and `expected.modes`.

The Rust port replays every case from these files in its nextest suite.
