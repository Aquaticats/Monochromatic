# Trace replay and content reference fixtures

## Status

Unapproved reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of trace window planning,
trace operation planning,
content synthesis,
and the pure path claims of trace execution.
What was done,
checked and what stays open is stated in this file.

## Boundary and revision

This corpus is the durable oracle for the pure functions of:

- `package/git-policy/cli/e2e/content-fixture.ts`
- `package/git-policy/cli/e2e/trace-replay-fixture.ts`
- `package/git-policy/cli/e2e/trace-execution-fixture.ts`
- the `SeededRandom` draws they consume from
  `package/git-policy/cli/e2e/seeded-random-fixture.ts`

It does not define Rust names,
crate layout,
task bindings,
or shared interfaces.
The commit-shape trace miner,
its document parser and its serializer are a separate path.
The small traces embedded in this corpus are inputs of this path only,
and the tracked trace is not copied here.

The capture ran at checked-out revision
`ce365d5d720bc7de3d96568c809fa2a108bbd734`.
The three TypeScript sources named above were last changed in
`b8d1fdaa3e4d387fa4e8c89dfafc94073a57bd2b`
and were unchanged after `4f99689a7756fec443314b6917628f6f9f565143`.
The capture ran with Node v26.15.1.
No live worker,
service,
container workload,
or agent run was part of the capture.

## Encoding and normalization

No output field is normalized.
Inputs are fixed seeds,
labels,
numbers,
strings,
byte arrays,
and trace change shapes.
Source paths are repository-relative.
No timing,
duration,
temporary path,
runtime version,
user,
host,
or machine identifier appears in the corpus.

Every seeded case records its root seed,
fork labels,
effective seed,
first draw,
and the draw that follows the call.
A draw records the JavaScript number,
its IEEE 754 binary64 big-endian `bitsHex`,
the exact `rawUint32`,
and `rawHex` equal to `value * 2^32`.
Every unsigned 32-bit value also carries a zero-padded lowercase `hex`.
Bytes are lowercase hexadecimal in `resultHex` with `resultByteLength`.
Rejected cases record the error `name` and exact `message`
and no result field.

## Covered exported behavior

`content` covers:

- `MAX_TEXT_BYTES`,
  `MAX_BINARY_BYTES`,
  the word pool,
  and the numeric constants used by the generators.
- `synthesizeLine` across seeds,
  labels,
  a nested fork,
  and the full random state after each call.
- `joinLines` for empty,
  single,
  multiple,
  blank,
  embedded newline,
  carriage return,
  Unicode,
  and literal `empty` inputs.
- `splitLines` for empty bytes,
  one and two lines with and without a final LF,
  a blank final line,
  CRLF,
  Unicode,
  NUL text,
  and invalid UTF-8 decoded with replacement characters.
- `synthesizeText` for zero,
  one,
  below,
  at,
  and above the average line length,
  the unit size,
  the text cap,
  ten times the cap,
  negative and fractional sizes,
  and boundary seeds and forks.
- `editText` over several current buffers and added or deleted counts,
  including zero,
  huge,
  negative,
  fractional counts,
  boundary seeds,
  and the fractional deleted count whose integer range is rejected.
- `synthesizeBinary` for zero,
  one,
  two,
  three,
  a small size,
  the binary cap,
  above the cap,
  a huge size,
  negative and fractional sizes,
  and boundary seeds and forks.

`traceReplay` covers:

- `tracePath` for integer,
  boundary,
  fractional,
  negative,
  and JavaScript exponential number spelling.
- `selectTraceWindow` for empty,
  oversized,
  gitlink,
  and symlink commits,
  windows shorter,
  equal,
  longer,
  and zero,
  zero and negative and fractional `maxChanges`,
  all three selected seeds,
  fork labels,
  negative and fractional lengths,
  the rejected integer ranges of fractional lengths,
  and a huge length.
- `planTraceOperations` for the unit window,
  a window with removals,
  first references through rename sources,
  duplicate changes in one commit,
  an empty window,
  and all four modes with binary flags.
  Seeds,
  labels,
  adds,
  selected paths,
  and repository paths are recorded.

`execution` covers:

- `createdPaths` and `removedPaths` for add,
  modify,
  rename,
  delete,
  duplicate entries,
  and changes that carry both a path and a source.
- `blockerOf` for every combination of claim creation and removal,
  recording which promise it returns.

## Recorded rejection paths

`editText` records the seeded integer range error when `deleted` is fractional.
`selectTraceWindow` records the seeded integer range error when `length` is fractional.
Each error records the exact `SeededRandomError` name and message.
JavaScript `NaN` and infinity are not JSON values and are not separate rows;
the same safe-integer validation rejects them in the TypeScript source.

## Reproduction steps

Every input and expected output is stored in `trace-schedule.json`.
Run a Node process from the repository root that imports the four TypeScript
modules by relative path,
reads the corpus,
and replays every row:

- build the source from `rootSeed` and `forkLabels`,
  and check `effectiveSeed` and `firstDraw`;
- call the exported function with the row inputs,
  compare the bytes,
  text,
  path,
  window,
  plan,
  sets,
  or awaited name,
  or compare the thrown error name and message;
- draw one more value and compare `nextAfter`.

Write `JSON.stringify(corpus, null, 2) + "\n"` from a second Node process,
run both processes with isolated `HOME` and `XDG_RUNTIME_DIR`,
unset `DBUS_SESSION_BUS_ADDRESS`,
and compare the two files with `cmp` and against this fixture.
The two runs produced byte-identical files,
and every row matched the committed corpus against the TypeScript source.

## Limitations

- The report tests of `package/git-policy/cli/e2e/trace-replay.unit.test.ts`
  read `report-fixture.ts` and belong to the report port,
  not to this corpus.
- `runTraceOperations`,
  `runOperation`,
  `runClaimedOperation`,
  `applyChanges`,
  and `changeBytes` of `trace-execution-fixture.ts` start workers,
  read and write a worktree,
  and wait on wrapper connections.
  No live worker is part of this capture.
  The pure `createdPaths`,
  `removedPaths`,
  and `blockerOf` decisions they use are covered.
- `planTraceOperations` and `blockerOf` have no rejected input in the
  TypeScript source for the typed shapes recorded here.
- The corpus records deterministic planning and generation,
  not file system or process scheduling.
- The embedded traces are small synthetic inputs for this path,
  not the tracked repository trace.
