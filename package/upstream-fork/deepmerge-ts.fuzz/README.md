# @monochromatic-dev/upstream-fork-deepmerge-ts.fuzz

Consumer-side verification of the third-party [`deepmerge-ts`](https://github.com/RebeccaStevens/deepmerge-ts) package:
a fast-check property campaign,
a reference model of its documented semantics,
a known-defect registry,
type-level tests,
and a V8 coverage-reachability gate.

Non-runtime sidecar:
nothing here ships,
and deepmerge-ts is a dev dependency only.
Decisions,
evidence,
and open items:
`doc/handover/deepmerge-ts-hardening.md`.

## What is checked

- `src/merge-model.property.unit.test.ts`:
   `deepmerge`,
   `deepmergeCustom({ maxDepth })`,
   `deepmergeInto`,
   and both `FastUnsafe` variants agree with `src/model.ts` on generated trees
   (accessors,
   hidden keys,
   null prototypes,
   frozen records,
   prototype-named keys,
   symbols,
   Sets,
   Maps).
- `src/merge-invariant.property.unit.test.ts`:
   inputs are never mutated,
   `Object.prototype` is never polluted,
   `undefined` arguments are neutral,
   and same-chain cycles merge into a result with that cycle.
- `src/model.unit.test.ts` and `src/json-case.ts`:
   the model against documented examples,
   independent of deepmerge-ts,
   plus a JSON-serializable corpus intended for the Rust unified-linter merge.
- `src/realm.ts`:
   realm-independent record,
   Set,
   and Map checks shared by the model and `src/shape.ts`,
   pinned by `src/realm.unit.test.ts`.
- `src/exotic-*.ts`:
   subclasses,
   typed arrays,
   boxed primitives,
   Proxies,
   and other-realm objects against the model,
   plus characterization of `isRecord` branches and non-writable `deepmergeInto` targets.
- `src/options-*.ts`:
   the four `*Custom` entry points against an options-aware model over generated option plans
   (custom and disabled merge functions,
   `actions.skip` and `actions.defaultMerge`,
   filters,
   `enableImplicitDefaultMerging`,
   `maxDepth`).
- `src/alias-*.ts`:
   shared references,
   cycles through records,
   arrays,
   Sets,
   and Maps,
   and `deepmergeInto` aliasing,
   checked by a graph bisimulation oracle under upstream's cycle rule.
- `src/scale-width.unit.test.ts`:
   linear scaling of wide two-input merges.
- `src/known-defect*.unit.test.ts`:
   each known runtime divergence asserted to still reproduce,
   so an upstream fix turns it red.
   The comment on each test names the generator region it excludes.
- `src/accepted-behaviour.unit.test.ts`,
  `src/exotic-behaviour.unit.test.ts`,
  and `src/alias-accepted.unit.test.ts`:
   accepted but otherwise untested behaviour
   (the default `maxDepth` throw and `onMaxDepth` handler,
   getter flattening,
   frozen targets,
   single-input reference sharing).
- `src/type-*.unit.test.ts`:
   `expectTypeOf` pins of result types beside runtime values;
   `src/type-known-defect.unit.test.ts` pins result types the runtime contradicts.
- `src/type-soundness.generated.ts`:
   1000 generated calls (600 on widened literals,
  400 on `as const` literals checked for exact literal and tuple types)
   whose runtime results must type-check against their static result types;
   `src/type-soundness.unit.test.ts` replays them at runtime.
- `src/declared-type-*.ts`:
   the same soundness check over generated declared types
   (unions,
   optional keys,
   index signatures,
   tuples,
   `deepmergeInto` targets);
   `src/declared-type-soundness.generated.ts` keeps the fixed-seed draws outside pinned classes,
   and `src/type-known-defect-declared.unit.test.ts` pins the classes it found.
- `src/mutation-*.unit.test.ts`:
   example tests that detect the upstream mutants the rest of the suite missed
   (custom merge functions,
  cycle resolution,
  record paths,
  custom metadata),
   each naming the mutant ids it kills;
   method and results in `doc/audit/deepmerge-ts-mutation-2026-09-24.md`.
- `src/recall-*.ts`:
   historical recall,
   the positive control for the whole method:
   a ledger of every bug upstream shipped and fixed,
   rebuilt buggy and fixed,
   with the sidecar run against both
   (runtime bundles,
  result types against each npm release,
  and six ways of loading each release);
   `src/recall-known-defect-union-depth.unit.test.ts` pins the result-type defect found on the way;
   method and results in `doc/audit/deepmerge-ts-recall-2026-09-24.md`.
- `src/surface-*.ts`:
   surfaces no other layer loads:
   every documented example and claim run literally
   (`surface-docs-example`,
  `surface-docs-claim`,
  `surface-docs-type`),
   export,
  collection-view,
  spread,
  and interface result types (`surface-known-defect`),
   and container scripts for the TypeScript 4.7 to 7.0 flag matrix,
   type-checker cost sweeps,
   and Bun and Deno runs;
   method and results in `doc/audit/deepmerge-ts-surface-2026-09-24.md`.

Machine-local files matching `*.local.*` (gitignored)
hold embargoed security findings until upstream publishes an advisory.

## Running

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/upstream-fork/deepmerge-ts.fuzz:<task>`.
The unit suite runs each property 400 times from one fixed seed,
and the coverage gate measures that bounded layer.
When the installed deepmerge-ts version differs from the committed baseline,
the baseline still sets the coverage floor:
same or better coverage passes,
and lower coverage fails for review and `fuzz:coverage -- --write`.
Regenerate the type-level soundness corpus with `generate:type-cases` after a generator or version change.

The `fuzz` task starts the unbounded property campaign in a 2 GiB,
2 CPU podman container.
Each round draws one seed and runs every property file at 10,000 runs,
and the task runs until a counterexample or an interruption.
The `smoke` task runs the same campaign for 10 rounds of 10,000 runs and then exits 0;
it takes about two minutes
(one 10,000-run round took 12 s on GitHub in run 51808412880).
A failing round ends either task at once with a failing status,
logs the file,
the seed and the smallest failing input,
and writes a replay record under `dist/fuzz-failure`.

Mutation testing of a deepmerge-ts checkout
(StrykerJS,
Vitest,
and esbuild live only in the image from `container/mutation.Containerfile`;
every run is capped at 2 GiB / 2 CPUs with the checkout and this repo read-only and `dist/mutation/` writable):

```bash
# Stryker over the checkout with upstream's own Vitest suite; writes dist/mutation/mutation.json
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:mutation -- --checkout /absolute/path/to/deepmerge-ts

# Control: every sidecar file passes against the unmutated esbuild bundle
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:mutation.sweep -- --checkout /absolute/path/to/deepmerge-ts --baseline

# Run each Survived and NoCoverage mutant (or the listed ids) through every sidecar file;
# one line per mutant in dist/mutation/sweep.jsonl
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:mutation.sweep -- --checkout /absolute/path/to/deepmerge-ts

# Compare swept bundles with the baseline on fixed-seed generated cases;
# fails unless the baseline matches itself and the control mutant differs
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:mutation.differential -- --control 34 283 449
```

Historical recall
(inputs live under `~/temp/agent`,
outside this repo;
the runtime and packaging runs use the mutation image,
and every run except setup and report is capped at 2 GiB / 2 CPUs
with this repo read-only and only its `dist/recall/<area>/` writable):

```bash
# Every npm release and the upstream trees the ledger names (host; downloads and git archive only)
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.setup -- --clone /absolute/path/to/full-history/deepmerge-ts

# Runtime rows: control per row, then every sidecar file on the buggy and fixed bundles;
# one line per row in dist/recall/runtime/runtime.jsonl
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.runtime -- undefined-middle

# Result-type rows: a fresh declared-type draw, the sidecar against releases, or one row's control
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.types -- corpus 20260930 1500
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.types -- check 6.0.1 6.0.2
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.types -- control empty-record

# Six ways of loading each release; dist/recall/packaging/results.json
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.packaging -- 7.1.5 8.0.2

# Summaries over files present when the audit started (--baseline-commit, default e4237dc8f)
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:recall.report
```

Unsearched surfaces
(the toolchain installs into `dist/surface/scratch`,
never this workspace;
every run is capped at 2 GiB / 2 CPUs with this repo read-only and only `dist/surface/` writable):

```bash
# TypeScript 4.7 to 7.0 and probe tools
pants --no-pantsd export-codegen //package/upstream-fork/deepmerge-ts.fuzz:surface.install

# Type tests per release and flag set
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:surface.types -- --configs base,isolated,no-strict-null ts60 ts70

# Instantiations and check time per case family; measure the band with --repeat first
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:surface.cost -- --alias ts60 --prefix wide --repeat 7

# Every sidecar unit file under Bun or Deno (DEEPMERGE_FUZZ_TARGET passes through)
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:surface.runtime -- --runtime bun
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:surface.runtime -- --runtime deno
```

The declared-type campaign,
the recall type jobs and the TypeScript 7 packaging probes run the workspace `tsrs` compiler.
The surface matrix and cost tasks
and the TypeScript 6 `node10` packaging probe keep the pinned TypeScript releases they compare.

Replay a campaign record on the host:

```bash
# package/upstream-fork/deepmerge-ts.fuzz
env DEEPMERGE_FUZZ_SEED='<seed>' DEEPMERGE_FUZZ_NUM_RUNS='<runs>' node '<file>'
```

## Testing another build

Set `DEEPMERGE_FUZZ_TARGET` to a module path
to run every runtime test and the campaign against it instead of the npm release.
Relative paths resolve against this package directory.
The type-level tests always use the installed npm release's types.

For a deepmerge-ts checkout (the fork lives at <https://github.com/Aquaticat/deepmerge-ts>),
`fork:build` builds a read-only copy with source maps inside a capped container,
and `fuzz:coverage` then reports coverage per `src/*.ts` file with uncovered line ranges
instead of gating the npm baseline:

```bash
pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:fork.build -- --checkout /absolute/path/to/deepmerge-ts
env DEEPMERGE_FUZZ_TARGET=dist/fork-build/index.mjs pants --no-pantsd export-codegen //package/upstream-fork/deepmerge-ts.fuzz:test.unit
env DEEPMERGE_FUZZ_TARGET=dist/fork-build/index.mjs pants --no-pantsd run //package/upstream-fork/deepmerge-ts.fuzz:fuzz.coverage
```
