# Foreign and hooked workload reference fixtures

Reference capture for issue 6360 of the concurrent commit workload definitions in
`package/git-policy/cli/e2e/scenario-hooked-fixture.ts` and
`package/git-policy/cli/e2e/scenario-foreign-unproven-fixture.ts`,
before their Rust port.

## Status

Unapproved and non-final reference capture for the owner's "Port all in 6360" decision
recorded in `doc/decision/git-wrapper-typescript-port-and-current-scope.md`.
The owner has not accepted the Rust port or these fixtures.

## Boundary

The captured TypeScript scenarios are:

- `hooks-config-concurrent`
- `ssh-signing-concurrent`
- `lint-staged-stash-concurrent`
- `foreign-index-lock-unproven`

The captured files are the two scenario definition files and the TypeScript helpers they call:
`scenario-helper-fixture.ts`,
`content-fixture.ts`,
`scenario-concurrent-paths-fixture.ts`,
`scenario-setup-fixture.ts`,
`seeded-random-fixture.ts`,
`worker-fixture.ts`,
`foreign-commit-fixture.ts`,
`hooks-ignored-fixture.ts`,
`ledger-fixture.ts`,
`barrier-fixture.ts`,
`process-fixture.ts`,
`scenario-expectation-fixture.ts`,
`jsonl-event-fixture.ts`
and
`repository-fixture.ts`.

No live commit service,
host repository,
network or user state was used.
Every disposable root lived under the capture run's own scratch folder with isolated
`HOME`,
`XDG_CONFIG_HOME` and
`XDG_RUNTIME_DIR`,
and unset
`DBUS_SESSION_BUS_ADDRESS`.

## Captured revision

Captured at commit
`63a2f3e1edf08e978d3cb8f015de90bc5863381d`
with the TypeScript sources of `package/git-policy/cli/e2e` at that revision.
The capture ran with Node v26.15.1.
The capture driver stayed in the run's scratch folder and is not committed.
The Git version input is `2.56.1`,
read from the existing
[`current-service` reports](../concurrent-commit-suite/current-service/README.md).

## Files

- `repository_options.json`:
  the exported constants
  `HOOKED_WORKERS` and `MAX_JITTER_MS`,
  the four scenario metadata entries,
  and the actual `repositoryOptions` value for each scenario at seeds `0`,
  `1` and
  `4294967295`.
  Each case records
  `scenarioSeed` from `deriveSeed({ seed, label: `${name}@2.56.1` })`,
  `repositorySeed` from `root.fork('repository')`,
  `workloadSeed` from `root.fork('workload')`,
  and the complete options record.
  Seed file bytes use the Node `Buffer` JSON shape.
- `workload_cases.json`:
  the actual `run` result of each of the four scenarios at the same three seeds,
  plus seven control variations:
  - `foreign-bystander-rejected`:
    every bystander reports a wrong engine-failure code and the foreign commit exits 7.
  - `foreign-accepted-bystander`:
    one bystander reports `index-lock-unproven-owner` with exit 2 and the foreign commit lands.
  - `foreign-settles-before-editor`:
    the foreign commit exits before writing its editor marker,
    so the barrier wait ends `settled`.
  - `foreign-write-fails`:
    `repo/foreign.txt` is a directory,
    so the workload rejects while writing the file.
  - `real-git-missing`:
    the real Git program path does not exist,
    so the workload rejects with a start refusal.
  - `hooks-missing-warning`:
    the canary log holds a line and one attempt gives no warning.
  - `hooks-canary-directory`:
    the canary log path is a directory,
    so the hooks expectation read rejects.

  Each case records
  the returned expectations,
  the normalized ledger snapshot,
  the final worktree file bytes,
  the complete recorded process invocations,
  the normalized workload digest,
  and any rejection record.

## Determinism and normalization

Each file was produced twice in two separate Node processes with separate output folders,
and the two output folders matched byte for byte.

Normalization applied before writing:

- Every occurrence of the case's temporary root in paths,
  environments,
  digest inputs and error messages is replaced by `<root>`.
- `ledger.attempts[].startedAt` and every `outcome.durationMs` are replaced by `0`.
- Worktree ledger entries,
  staged paths,
  attempts,
  auxiliaries,
  files and invocations are sorted,
  because concurrent writes,
  process completion and process spawn order vary with the operating system scheduler.
- Environment maps in invocations are sorted by variable name.
- Complete captured path bytes,
  stdout,
  stderr,
  exit codes,
  head readings and ledger content digests are kept exact.
- Rejection records keep the Node error class name,
  error code,
  errno and normalized message.
- The stand-in programs are inert executables written per case.
  The wrapper `git` stand-in records arguments,
  environment and working directory,
  copies the staged file bytes for `add`,
  emits the configured policy event line for `commit`,
  and exits as configured.
  The real Git stand-in records invocations,
  answers `rev-parse HEAD` with a fixed object id,
  answers `ls-files --stage` and `cat-file blob` from the copied staged bytes,
  and runs the holding editor stand-in during the foreign commit before exiting as configured.
  The holding editor writes `<token>.editor` and waits for `<token>.editor.release`.
- The stand-in environment and initial repository are disposable and contain no live service.
- No timestamp,
  duration,
  process identifier,
  runtime version,
  user,
  host or machine identifier appears in a fixture,
  except the fixed Git version input and the fixed stand-in head text.

## Reproduction steps

1. Import `scenario-hooked-fixture.ts`,
   `scenario-foreign-unproven-fixture.ts`,
   `seeded-random-fixture.ts` and `ledger-fixture.ts`
   from `package/git-policy/cli/e2e` with Node's type stripping.
2. For each scenario and each of the three seeds,
   derive the scenario source with `createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` }))`,
   fork `repository`,
   call the scenario's `repository` function,
   and record its returned options.
3. For each workload case,
   create a fresh disposable root with
   `home`,
   `markers`,
   `logs`,
   `tools`,
   `standin`,
   `wrapbin`,
   `repo` and
   `runtime` folders,
   and write the configured stand-in executables.
4. Build the repository record and context with a fresh ledger,
   the scenario's `workload` fork and the same options,
   then call the scenario's `run` function.
5. Record the expectations or rejection,
   the ledger snapshot,
   the worktree files and the invocation log,
   normalize as listed above,
   and serialize each fixture as `JSON.stringify(value, null, 2)` plus one newline.
6. Run the whole capture twice into separate folders and compare with `cmp`.

## Live comparison

The first 12 hexadecimal characters of `workloadDigest` in each normal case equal the
`workload` field of the matching scenario row in the existing TypeScript suite reports
under `package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service`,
whose [README](../concurrent-commit-suite/current-service/README.md) describes them,
for the same seed and Git version `2.56.1`.
The fixture stores the full digest and the reports store its prefix.

## Limitations

- The stand-in wrapper never commits to a real repository,
  never starts the commit service and never performs pushes.
  The existing `current-service` reports remain the live service reference for service claims,
  workspaces and invariants.
- The stand-in real Git answers `rev-parse HEAD`,
  `ls-files` and `cat-file` from fixed data and never creates commits.
  Commit object identity,
  pack layout,
  hook execution and Git diagnostics are therefore not captured here.
- The foreign barrier wait uses the real 1.5 second hold in each normal foreign case.
  No marker timeout case is captured,
  because its 60 second bound is already pinned by the barrier fixture and would lengthen capture.
- Concurrent finish order and spawn order are normalized away,
  so attempt and invocation order are not assertions of these fixtures.
- Filesystem rejection messages are Node's own text;
  the Rust workload returns its own error strings,
  so its controls compare the rejection kind and operating system error number where
  the error comes from the filesystem and the normalized message where it comes from a start refusal.
- These fixtures cover the four named scenarios only.
  They add nothing about the live service,
  other scenario groups or the removal of TypeScript.
