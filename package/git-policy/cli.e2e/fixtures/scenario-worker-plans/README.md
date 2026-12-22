# Scenario worker plans reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of `package/git-policy/cli/e2e/scenario-helper-fixture.ts`.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for the exported functions of:
- `seedTexts` and its `SEED_TEXT_BYTES` size,
- `workerPaths`,
- `disjointPlans`,
- `repositoryOptions`,
- `rewritePaths`,
- `startWorkers`,
- `finishAll`,
- `runDisjointWorkers`,
- `runSequentialWorkers`.

They define no Rust names,
crate layout,
task bindings or production rollout.
No live commit service,
host repository,
network or user state was used.
Every temporary root lived under the capture run's own scratch folder with its own `HOME`,
`XDG_CONFIG_HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C` and `LC_ALL=C`.

## Captured revision

Captured at commit `19c8ea515295aff8a610a5db84657ed54e8e2b7f`
with the TypeScript sources of `package/git-policy/cli/e2e` at that revision.
The capture ran with Node v26.15.1.
The capture driver stayed in the run's scratch folder and is not committed.

## Files

- `seed_texts.json`:
  `seedTexts` for seeds `0`,
  `7`,
  `42` and `4294967295` over one path,
  multiple paths including a unicode name,
  an empty path list and a duplicated path.
  Each expected seed file records its exact path and bytes in the Node `Buffer` JSON shape.
- `worker_paths.json`:
  `workerPaths` for zero,
  one,
  three,
  an empty prefix,
  a unicode prefix,
  a negative count and a fractional count.
- `disjoint_plans.json`:
  `disjointPlans` for zero,
  one,
  two,
  a negative and a fractional count.
- `repository_options.json`:
  `repositoryOptions` for defaults with and without seed files,
  linked worktree with config hooks and all four hook events,
  `lint-staged` hook mode,
  signing with a present editor trailer,
  false editor trailer and after-commit records,
  and every override together.
  Seed file bytes use the Node `Buffer` JSON shape.
- `worker_state_cases.json`:
  state transitions with action inputs,
  normalized ledger snapshots,
  normalized wrapper stand-in invocations,
  inspected worktree files and rejection records.
  Cases cover `rewritePaths` overwrite and nested directories,
  multiple paths under a label with colons,
  a directory write rejection,
  `startWorkers` followed by `finishAll`,
  repeated `finishAll` on one started attempt list,
  negative jitter rejection,
  a directory read rejection before start,
  `runSequentialWorkers` with three plans and a refused start,
  and `runDisjointWorkers` with three plans and a refused start.

## Determinism and normalization

Each file was produced twice in two separate Node processes with separate temporary roots,
and the two output folders matched byte for byte.

Normalization applied before writing:

- Every occurrence of the case's temporary root in paths,
  environments and error messages is replaced by `<root>`.
- Content states keep the SHA-256 digest computed by the TypeScript ledger's `contentOf`,
  and file bytes in expected seed files and attempt captures use the Node `Buffer` JSON shape.
- `startedAt` and every `outcome.durationMs` are replaced by `0`.
- Worktree entries in ledger snapshots are sorted by path,
  because `rewritePaths` starts concurrent filesystem writes.
- Ledger attempts,
  wrapper invocations and environments in concurrent worker cases are sorted,
  because process completion and spawn order vary with the operating system scheduler.
  Sequential worker attempts and invocations keep plan order.
- Complete invocation environments are sorted by variable name.
- Wrapper git is an inert stand-in that records its exact arguments,
  working directory and complete environment and exits zero.
  Real Git is an inert stand-in that answers `rev-parse HEAD` with one fixed object id.
- The refused start case makes the wrapper stand-in non-executable and restricts `PATH` to its directory,
  so no host `git` is found.
- No timestamp,
  duration,
  process identifier,
  runtime version,
  user,
  host or machine identifier appears in a fixture.

## Reproduction steps

1. Import the named TypeScript module from `package/git-policy/cli/e2e` with Node's type stripping.
2. Run the pure cases with fresh `createSeededRandom(seed)` instances and compare the returned values.
3. For each state case,
   create a fresh disposable root under the run's scratch tree with `home`,
   `markers`,
   `logs`,
   `runtime`,
   `tools`,
   `standin`,
   `wrapbin`,
   `repo` and `emptybin` folders.
4. Write the setup files or directories under `repo`,
   install the stand-in `realgit` and `git` executable programs,
   and build the repository record and typed context with a fresh ledger and seeded random source.
5. Run the named helper function,
   capture its returned values or rejection,
   read declared worktree paths and the wrapper invocation log,
   then normalize as listed above.
6. Serialize each fixture as `JSON.stringify(value, null, 2)` plus one newline,
   run the whole capture twice in separate output folders and compare with `diff -r`.

## Limitations

- The worker stand-in does not run Git or the wrapper and creates no commits.
  It isolates start arguments,
  environments,
  captures and ledger state from wrapper and service behavior,
  which the worker and service fixture families cover separately.
- All state cases use `maxJitterMs: 0` or a seeded rejection.
  Seeded start offset planning is pinned by the seeded schedule fixtures.
- Rejection records keep the Node error name,
  code and errno for the capture.
  The Rust worker boundary returns a string error,
  so tests compare the rejection kind and operating-system error number for filesystem failures
  and the message for a refused process start.
