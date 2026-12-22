# Workload editors and hooks reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of
`package/git-policy/cli/e2e/scenario-baseline-editor-fixture.ts`
and
`package/git-policy/cli/e2e/scenario-baseline-hook-fixture.ts`.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for the five baseline scenarios:
`baseline-editor-trailer`,
`baseline-sigkill-after-landing`,
`baseline-hooks-config`,
`baseline-ssh-signing`
and
`baseline-checker-positive-control`.

The capture records repository options for every assigned scenario on seeds `0`,
`1`
and
`4294967295`,
and workload behavior on the same seeds plus failure controls.
No live commit service,
wrapper invocation,
Git repository or network was used.
Every disposable root lived under the capture run's own scratch folder with its own `HOME`,
`XDG_CONFIG_HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C`
and `LC_ALL=C`.

## Captured revision

Captured at commit
`63a2f3e1edf08e978d3cb8f015de90bc5863381d`
with the TypeScript sources of `package/git-policy/cli/e2e` at that revision.
The last change to each captured source file is recorded in `fileRevisions` inside each JSON file:

- `scenario-baseline-editor-fixture.ts`:
  `05ebeceef77c305fc473a743cab99ed153af6618`
- `scenario-baseline-hook-fixture.ts`:
  `cb72400c00836a76cfc8d3cf4cce97a66eb006c3`
- `scenario-helper-fixture.ts`:
  `f4c77274de734c29dd1312445c296ce586c7693d`
- `worker-fixture.ts`:
  `cb72400c00836a76cfc8d3cf4cce97a66eb006c3`
- `editor-attempt-fixture.ts`:
  `c42134210cf04260586b70c3507eb05f34393f51`
- `hooks-ignored-fixture.ts`:
  `2c177d224eee1ab5af58168a9ea89a5b1006b706`
- `leftover-fixture.ts`:
  `05ebeceef77c305fc473a743cab99ed153af6618`
- `service-settle-fixture.ts`:
  `e048b1feb51cdd0b1a4d82509da60f96391b3a72`
- `landed-commit-fixture.ts`:
  `cb72400c00836a76cfc8d3cf4cce97a66eb006c3`
- `work-record-fixture.ts`:
  `248356eaaeb017d7402299f82746b7c785e92131`
- `scenario-setup-fixture.ts`:
  `ab3f51a3d008cded5b1ab94725d0af7c22eb5ccc`

The capture ran with Node v26.15.1.
The capture driver stayed in the run's scratch folder and is not committed.

## Files

- `repository_options.json`:
  `repositoryOptions` output of each scenario's `repository` function for
  seeds `0`,
  `1`
  and `4294967295`
  on Git `2.56.1`.
  Each fork is the suite's exact derivation:
  `createSeededRandom(deriveSeed({ seed, label: '<scenario>@2.56.1' })).fork('repository')`.
  Seed file bytes use the Node `Buffer` JSON shape.
- `workload_cases.json`:
  the observed expectations,
  normalized ledger,
  process invocations,
  worktree files,
  work records and final stale lock of each scenario workload.
  Success cases run for all five scenarios on the three chosen seeds.
  Failure controls cover a failed first editor commit,
  missing hook warnings,
  a canary hook log that is not empty,
  a refused wrapper start,
  a failed seed blob read for the checker positive control,
  a victim that settled without a push record,
  and a failed victim commit that never landed.
  Workload digests of the success cases match the twelve-character workload prefixes in
  `../concurrent-commit-suite/current-service/seed-0.json`,
  `seed-1.json`
  and
  `seed-4294967295.json`.

## Reproduction steps

1. Run Node v26.15.1 from the repository root
   and import the two scenario modules,
   `ledger-fixture.ts`
   and
   `seeded-random-fixture.ts`
   from `package/git-policy/cli/e2e`.
2. For each seed and scenario,
   derive the scenario-local source,
   fork `repository`,
   call `scenario.repository(repositoryRandom)`
   and serialize the returned options.
3. For each workload case,
   create a disposable root with `home`,
   `markers`,
   `logs`,
   `tools`,
   `bin`,
   `runtime`,
   `emptybin`
   and `repo/.git/refs/heads`.
   Write two inert Node stand-in programs as `bin/realgit` and `bin/git`.
   They answer `rev-parse`,
   `log`,
   `commit` and `update-index` from a disposable state file,
   record every invocation and optional hook warning in JSON,
   write by-product push records under the work directory,
   and hold the `killed` commit when configured.
4. Build the repository record with isolated complete environments,
   call `scenario.run` with a fresh ledger and the suite's `workload` fork,
   and capture expectations or the thrown error.
5. Normalize as listed below,
   serialize each document with two-space JSON indentation and a final newline,
   run the capture twice into separate output directories and compare with `diff -r`.
   The two captures matched byte for byte for both files.

## Determinism and normalization

- Every occurrence of a case root in paths,
  environments and messages is replaced by `<root>`.
- `startedAt` and every `outcome.durationMs` are zeroed.
- Invocation environment maps sort by variable name.
- The state file's commit object IDs are deterministic forty-character hexadecimal words derived from a counter,
  so no commit ID changes between runs.
- No timestamp,
  process identifier,
  host or machine identifier appears in either fixture.

The workload cases use inert stand-ins and do not run the wrapper or a service.
The push records are written by the stand-in only to exercise the wait and settlement reads.
The capture does not pin a live `SIGKILL` timing race against a real wrapper;
the success case holds the victim open until the scenario kills it.
The checker positive control's final tampered worktree bytes are recorded in `worktreeFiles`,
and the planted stale lock is recorded in `staleLock`.

## Covered TypeScript tests

Neither captured TypeScript file has a dedicated unit test file.
They are catalog scenarios consumed by the concurrent suite runner,
and their live report rows in `../concurrent-commit-suite/current-service` pin the same success cases,
exits and workload digest prefixes.

## Limitations

- The unknown scenario name rejection is a Rust integration requirement and has no TypeScript capture,
  because the TypeScript catalog only reaches known scenario definitions.
- The stand-ins do not create real commits,
  SSH signatures,
  hook execution or service claims;
  they isolate repository options,
  seeded bytes,
  invocations,
  ledger records and expectations.
- The timeout arm of `victim-reached-point` is not captured here;
  the bounded wait itself is pinned by the work-record wait fixtures and is covered in Rust through the expectation helper.
