# test-fixture-data-sequence

Reusable numeric test data sequences for benchmarking,
async pattern testing,
and generator behavior validation.

## Exports

The package's `exports` map exposes `.` and `./ts` as `./src/index.ts` (the barrel),
and `./ts/*` and `./*` as `./src/*`.
A consumer can import the barrel by the bare package name or the `/ts` subpath,
and each module by its source file name with the `.ts` extension
(for example `@monochromatic-dev/test-fixture-data-sequence/array.0to999.ts`).
`src/index.ts` re-exports the array,
generator,
and promise modules;
the factories in `src/script.ts` are not re-exported there.

### `array0to999`

Static 1000-element array of consecutive integers (typed readonly).

### `gen0to999`

Sync generator yielding 0 to 999.

### `gen0to999error`

Sync generator yielding 0 to 998,
then throws RangeError.

### `gen0to999Async`

Async generator yielding 0 to 999.

### `gen0to999errorAsync`

Async generator yielding 0 to 998,
then throws RangeError.

### `gen0to999AsyncSlow`

Async generator with progressive delays (i ms per value).

### `gen0to999errorAsyncSlow`

Async generator with progressive delays,
then throws.

### `promises0to999`

1000 promises resolving to their index after index-ms delay.

### `generateConsecutiveArray(count)`

Parameterized array factory exported from `script.ts`.

### `generateProgressivePromises(count)`

Parameterized promise array factory exported from `script.ts`.

## Design notes

The 0-999 range includes a falsy value (0) and 999 truthy values,
making it useful for truthiness predicate testing.
Progressive-delay variants simulate real-world async operations with varying response times.
