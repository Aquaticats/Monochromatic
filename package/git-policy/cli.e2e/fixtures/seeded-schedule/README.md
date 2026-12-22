# Seeded schedule reference fixtures

These files are the TypeScript oracle for the seeded random generator,
seed derivation,
seed text parsing,
and schedule planners in
`package/git-policy/cli/e2e/seeded-random-fixture.ts` and
`package/git-policy/cli/e2e/seeded-schedule-fixture.ts`.

## Boundary and revision

The corpus was captured from TypeScript at revision
`4f99689a7756fec443314b6917628f6f9f565143`,
the last TypeScript source commit before the Rust port.
The captured files are:

- `seeded-random-generator.json`:
  `SEED_MODULUS`,
  `SeededRandomError`,
  `createSeededRandom`,
  `deriveSeed`,
  and `parseSeed`.
- `seeded-schedule.json`:
  `planStartOffsets`,
  `interleaveSequences`,
  `planFaultOffset`,
  and real schedule inputs taken from the scenario consumers.

The owner chose the fixed seeds `0`,
`1` and `4294967295`
for replay and comparison.
Those seeds appear in the generator sequences,
the derivation vectors,
the parser vectors,
the schedule vectors,
and every real scheduling sample.
No live concurrent suite,
container workload,
or agent run was part of the capture.

## Encoding and normalization

Every unsigned 32-bit seed or intermediate integer carries a decimal value
and a zero-padded lowercase hexadecimal `hex`.
Every `next()` result records the JavaScript number,
the IEEE 754 binary64 big-endian `bitsHex`,
and the exact `rawUint32` with `rawHex` equal to `value * 2^32`.
JSON decimal integers are exact for the safe-integer results used here.

No output field was normalized.
Inputs are fixed seeds,
labels,
numbers,
strings,
and arrays;
source paths are repository-relative.
No timing,
duration,
temporary path,
runtime version,
user,
host,
or machine identifier appears in either fixture.
The source revision in `source.revision` is the TypeScript revision,
not the commit that adds this corpus.
The fixed Git release input in real scheduling sample labels is `2.56.0`;
it is an input value and not an observation of the host.

## Covered exported behavior

`seeded-random-generator.json` covers:

- `SEED_MODULUS`,
  the `SeededRandomError` name and message,
  and the constructor.
- `createSeededRandom` for valid boundary seeds,
  negative zero,
  invalid seeds,
  sixteen consecutive `next()` draws per seed,
  inclusive integer ranges,
  invalid integer ranges,
  `pick` on non-empty and empty arrays,
  `shuffle` including empty,
  single-element,
  and duplicate inputs,
  and `fork` for labels,
  nested forks,
  and parent state independence.
- `deriveSeed` for ASCII and Unicode labels,
  including the full seed-and-label text,
  per-index UTF-16 code units,
  the actual `codePointAt(index)` values hashed at each index,
  their low bytes,
  the UTF-8 bytes for comparison,
  and the derived unsigned 32-bit seed.
- `parseSeed` for empty and whitespace text,
  decimal boundaries,
  surrounding whitespace,
  non-decimal and out-of-range spellings,
  and the unvalidated pass-through of a fresh seed callback result.

`seeded-schedule.json` covers:

- `planStartOffsets`,
  `interleaveSequences`,
  and `planFaultOffset` on valid,
  empty,
  boundary,
  and rejected inputs,
  with the generator state after each call.
- Real scheduling samples for
  `interleaved-index-writers`,
  `concurrent-disjoint-paths`,
  `sigkill-offset`,
  `sigkill-service-offset`,
  and `hooks-config-concurrent`
  under seeds `0`,
  `1` and `4294967295`.
  Each sample records the exact fork-derivation chain,
  the scenario inputs,
  the selected schedule or offset,
  and the following generator state.

## JavaScript Unicode behavior

`deriveSeed` iterates over `text.length` UTF-16 indices and hashes
`text.codePointAt(index)` at each index.
For an astral label such as `😀`,
the UTF-16 text has two indices,
and the hashed values are `0x1F600` followed by the low surrogate `0xDE00`,
not `0xD83D` followed by `0xDE00`,
not the Unicode code points alone,
and not the UTF-8 bytes.
A lone surrogate is hashed as its single code unit.
`hashedUnitLowBytes` records each hashed value's low byte,
and equal low bytes do not imply equal hashes:
`Ā` (`U+0100`) and NUL (`U+0000`) both have low byte `0`
but derive different seeds.

## Limitations

- The fixtures cover the exported functions of the two named modules and
  representative schedule consumers,
  not the whole scenario catalog or a concurrent suite run.
- JavaScript `NaN` and `Infinity` are not JSON values,
  so non-finite invalid inputs are not separate JSON rows.
  They are rejected by the same `Number.isSafeInteger` check documented in
  `package/git-policy/cli/e2e/seeded-random-fixture.ts`.
- `pick([undefined])` has no literal JSON representation.
  Its row records `items` as `[null]` with `itemsAreUndefined` and notes that
  the real input is `[undefined]`;
  the TypeScript draws once and then raises the empty-array message.
- Out-of-domain negative or fractional lengths and counts are recorded with
  notes where TypeScript coerces or accepts them.
  Those rows document current behavior;
  they are not promised scheduling inputs.
- The fixtures record deterministic decisions,
  not operating-system scheduling,
  timings,
  or machine-dependent state.
  A fresh-seed callback result is recorded as an input fact,
  not as randomness from the host.

## Reading unpaired UTF-16 values at 2026-12-21T21:19:42-05:00

Codex checked the captured labels with Node and jq.
Node accepts a JSON string containing an unpaired surrogate.
jq rejects the input at the high surrogate.
For each affected `label` and `text` field,
the fixture stores an object whose `utf16CodeUnits` array lists the original unsigned units.
Every other string remains a string.
Use those units directly in the Rust comparison.
Decoding them with `String.fromCharCode` in Node restored every original value,
including the distinct high and low surrogates.
No generated seed or hash changed.
This is a storage conversion.
The owner selected the seed inputs and has not reviewed the conversion.
