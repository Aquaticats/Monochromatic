# npm `toml-test` 0.2.0 wraps 1.4.0 and drops its exit status, so the TOML conformance task reports success while every case fails

Status:
unapproved and non-final.
Written 2026-12-17 by the coding agent of this run;
no owner accepted or rejected it and no reviewer checked it.

## Symptom

The toml-edit conformance task ran through `npx --yes toml-test` and printed
`task-run [completed] "//package/toml-edit/core:test:conformance"` with exit status 0.
Inside its log the runner reported:

```text
toml-test [version]: using embedded tests:   0 passed, 415 failed
toml-test conformance: TOML 1.0
toml-test-v1.4.0-linux-amd64: unknown flag: "-decoder=node .../decode.ts 1.0"
toml-test conformance: TOML 1.1
toml-test-v1.4.0-linux-amd64: unknown flag: "-decoder=node .../decode.ts 1.1"
toml-test conformance: all decoder, encoder, and invalid cases passed for 1.0 and 1.1
```

The task's final success line printed after two unknown-flag errors and a
415-case run where the positional word `version` was executed as the parser command.
The whole capture is the run's `before-core-conformance-task.log` in the run's scratch `keep/` folder.

## Root cause

The npm package `toml-test@0.2.0` is `jkeylu/node-toml-test`,
whose manifest pins `tomlTestVersion` to `1.4.0`
([`package.json:1-9`](https://github.com/jkeylu/node-toml-test/blob/27f52b890fdafcd1b0c31154d82a724b6420ef67/package.json#L1-L9),
confirmed in `agent-browser` on 2026-12-17).
That bundled binary is the older `toml-test` 1.4.0 CLI,
which takes a parser command positionally and has no `test` subcommand or `-decoder` and `-encoder` flags.
The repository task passed the newer subcommand and flags,
so `version` became the parser command and `-decoder=...` was rejected as an unknown flag.

The wrapper also hides the child's exit status:

```js
// jkeylu/node-toml-test index.js:77-84
async run() {
  await this.ensureBinaryFileExists();

  const argv = [...process.argv];
  argv.shift();
  argv.shift();
  spawn(this.binaryFilePath, argv, { stdio: 'inherit' })
}
```

Source:
[`index.js:77-84`](https://github.com/jkeylu/node-toml-test/blob/27f52b890fdafcd1b0c31154d82a724b6420ef67/index.js#L77-L84),
confirmed in `agent-browser` on 2026-12-17.
`spawn` is not awaited and its `'close'` status never reaches `process.exitCode`,
so `npx` exits 0 while the child reports failed cases.
The repository's `test:conformance` task trusted that status and printed its success line.

## Verification

Versions under test:

- npm wrapper `toml-test@0.2.0`,
  bundling `toml-test` 1.4.0;
- upstream `toml-lang/toml-test` release `v2.2.0`,
  `go1.26.2 linux/amd64` (release page `https://github.com/toml-lang/toml-test/releases/tag/v2.2.0`).

Failing catalog observed on 2026-12-17:

```sh
npx --yes toml-test version
npx --yes toml-test test -decoder='node .../decode.ts 1.0' -toml=1.0
```

The first spawned `version` as the parser command and failed 415 cases while the wrapper exited 0.
The second printed `unknown flag: "-decoder=..."` and also exited 0.

Working catalog using the current upstream CLI:

```sh
toml-test test \
  -decoder='node package/toml-edit/core.conformance/src/decode.ts 1.0' \
  -encoder='node package/toml-edit/core.conformance/src/encode.ts 1.0' \
  -toml=1.0 -timeout=30s
```

On the moved adapters that reported `205 passed, 0 failed` valid,
`205 passed, 0 failed` encoder and `474 passed, 0 failed` invalid for TOML 1.0,
and `214`,
`214` and `467` passed for TOML 1.1.
The default one-second per-case timeout also timed out Node adapter startups in a parallel run;
`-timeout=30s` cleared those failures.

## Verified workarounds

The sidecar task now resolves the latest `toml-lang/toml-test` GitHub release
itself in `package/toml-edit/core.conformance/src/runner-release.ts`:

- the release API supplies the tag,
  asset URL and published SHA-256 digest;
- the asset is downloaded,
  its digest checked,
  decompressed and cached under `node_modules/.monochromatic/toml-test/<tag>`;
- `run-conformance.ts` waits for each runner `close` event and fails the task on any status other than 0.

Tradeoffs:

- it relies on GitHub over TLS and the release API's published digest,
  not on the SLSA attestation that mise's GitHub backend checked for the earlier mise-based task;
- the first run for a new release downloads once per checkout,
  and later runs use the cache;
- it follows the moving `latest` release as the decision in `doc/decision/toml-edit-fuzzing.md` intended,
  so a new upstream corpus can fail a push without a repository change.

## What does not work

- `npx --yes toml-test`:
  it wraps `toml-test` 1.4.0,
  lacks the current CLI,
  and drops the child's exit status.
- Keeping the old `test` subcommand and `-decoder`/`-encoder` flags against
  that wrapper:
  they are rejected before any case runs.
- Running the moved adapters without `-timeout` above one second:
  parallel Node process startup times out valid cases.

## Upstream filing decision

Nothing was filed,
matching the default of not filing an upstream report.
The wrapper repository's last push is 2023-10-21 and it reports no open issues;
`gh search issues --repo jkeylu/node-toml-test 'exit status'` returned no open or closed issues on 2026-12-17.
Constraint 1 is yes:
the manifest pins an old runner and `spawn` is not awaited.
Constraints 2 and 3 are yes:
awaiting the child and exposing its status is a small fix,
and a CLI wrapper is its stated purpose.
Constraint 4 is unknown:
the repository has no issue or pull policy text to review,
and it is dormant.
Constraint 5 is not indicated:
no recent maintainer activity exists.
Constraint 6 has a working consumer-side workaround in this repository,
so filing would not change the local path and the poster-risk cost of filing a dormant 2023 package was not worth it.
