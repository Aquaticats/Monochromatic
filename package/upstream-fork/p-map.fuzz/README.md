## module-p-map-fork.fuzz

Property-based fuzz campaign for [`@monochromatic-dev/upstream-fork-p-map`](../p-map/README.md).

Non-runtime sidecar,
mirroring `package/css/core-edit.fuzz`:
the runtime package's `src` stays pure production code
while the workload generators,
properties,
and campaign tasks live here.

### Properties

#### Iteration invariants

On every generated workload
(mixed resolve,
reject,
sync-throw,
and skip mapper calls,
value or promise elements,
sync or async sources,
and a generated release-order permutation) started mapper calls begin in input order,
every start observes at most `concurrency` running calls,
each call settles with its specified outcome,
and collected results follow input order minus skips.

#### Streaming invariants

The streaming variant yields mapper results in input order,
keeps the resolved-but-unconsumed backlog within `backpressure`,
and surfaces exactly one mapper failure through the async iterator.

#### Input totality

Any configuration input yields a run,
a stream,
or exactly one configuration error
(`InvalidInputError`,
`MapperRequiredError`,
`InvalidConcurrencyError`,
`InvalidBackpressureError`,
or a plain `TypeError`),
never another failure mode.

#### Upstream differential oracle

The same workloads drive upstream `p-map` 7.1.1
(the dependency this fork replaces) and the fork:
mapper start order,
per-start overlap,
settlements,
result order,
skip handling,
source pull and close counts,
streaming yields,
backpressure backlog,
and configuration error messages must all match.
The workloads include stop calls (`pMapStop`),
both streaming orders (`preserveOrder`),
and an object or `Map` input shape,
and they drive `pMap`,
`pMapSettled`,
`pMapKeyed`,
`pMapSettledKeyed`,
and `pMapIterable` through both implementations.
Configuration messages are compared for each asynchronous map with arbitrary input,
mapper,
and options values.

The `p-map` catalog entry floats (`>=7.1.1`),
so the oracle moves with the lockfile while the fork's source is ported by hand.
A parity failure after a lockfile refresh means upstream changed behavior:
read the upstream release notes and diff,
then port the change into the fork
(or document the divergence in the fork's README and express it in the parity test).
The fork was last aligned to `p-map` 7.1.1 for every export.

### Running

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/upstream-fork/p-map.fuzz:<task>`.
The unit suite runs each property 200 times by default.

Property files import p-map-fork source through its `/ts` subpath,
so no build step is needed.

### Coverage gate

`fuzz:coverage` runs the deterministic `src/coverage-driver.ts` under `NODE_V8_COVERAGE`
and gates the covered-function count per runtime source file against the frozen `coverage-baseline.json`,
mirroring `package/jsonc-edit/core-ts.fuzz`'s gate.
It measures the runtime package's `src/`,
not this sidecar:
the shared `@monochromatic-dev/fuzz-coverage-gate` is given
`package/upstream-fork/p-map` as its subject package,
so its source marker targets `package/upstream-fork/p-map/src`.
The test-only `test-support.ts` is excluded from the gate
(unreachable from the public API,
covered by its own unit test and the mutation run).
The frozen baseline reaches every function in every gated runtime file,
so any change that makes a function unreachable from the public API fails the check.

### Differential notes

Settle order across calls settling in the same microtask batch is a timing artifact rather than a semantic difference,
so the trace comparison sorts nothing:
workload runs are gate-controlled,
and every ordering the implementations produce is compared exactly.
Source pull and close counts are compared exactly,
because upstream `p-map`'s "never pull again once the
source reported `done`" rule and its detached close are part of the contract this fork reproduces.
