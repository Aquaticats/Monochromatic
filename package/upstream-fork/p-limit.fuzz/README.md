## module-p-limit-fork.fuzz

Property-based fuzz campaign for [`@monochromatic-dev/upstream-fork-p-limit`](../p-limit/README.md).

Non-runtime sidecar,
mirroring `package/css/core-edit.fuzz`:
the runtime package's `src` stays pure production code
while the workload generators,
properties,
and campaign tasks live here.

### Properties

#### Scheduling invariants

On every generated workload
(mixed resolve,
reject,
and sync-throw calls,
a release-order permutation,
interleaved bound changes and `clearQueue` runs) started calls begin in FIFO order,
every start observes `activeCount <= concurrency`,
each call settles with its specified outcome,
and both counters reach zero.

#### map order

Mapper results equal the sequential reference in input order under any bound.

#### limitFunction fidelity

Every forwarded call resolves with its function's result under any bound.

#### Input totality

Any constructor input yields a limiter or exactly one configuration error
(`InvalidConcurrencyError`,
`InvalidRejectOnClearError`,
or a plain `TypeError`),
never another failure mode.

#### Upstream differential oracle

The same workloads drive upstream `p-limit` 7.3.3
(the dependency this fork replaces) and the fork:
start order,
per-start counters,
settlements,
`map` results and failures,
constructor validation messages,
and the attached member property descriptors must all match.

### Running

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/upstream-fork/p-limit.fuzz:<task>`.
The unit suite runs each property 200 times by default.

Property files import p-limit-fork source through its `/ts` subpath,
so no build step is needed.

### Coverage gate

`fuzz:coverage` runs the deterministic `src/coverage-driver.ts` under `NODE_V8_COVERAGE`
and gates the covered-function count per runtime source file against the frozen `coverage-baseline.json`,
mirroring `package/jsonc-edit/core-ts.fuzz`'s gate.
It measures the runtime package's `src/` reachability,
not this sidecar:
the shared `@monochromatic-dev/fuzz-coverage-gate` is given
`package/upstream-fork/p-limit` as its subject package,
so its source marker targets `package/upstream-fork/p-limit/src`.
The test-only `test-support.ts` is excluded from the gate
(unreachable from the public API,
covered by its own unit test and the mutation run).
The frozen baseline reaches every function in every gated runtime file,
so any change
that makes a function unreachable from the public API fails the check.

### Differential notes

Settle order across calls settling in the same microtask batch is a timing artifact rather than a semantic difference,
so the trace comparison sorts per-call settlements by id and compares everything else exactly.
Member descriptors are compared by shape and flags,
since bound functions are never reference-equal across implementations.
