# Round 067 of 098, documentation issues read against origin/main

This file records the reading of the 20 open `documentation` issues of round 067 of 098
against `origin/main` at commit `c66596952b917ebb2d590c91ae8d40c9dc1524d7` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
The run changed nothing in the repository,
and posted nothing to GitHub.
Every issue line gives `Comments: 0`,
so no GitHub comment was read.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4715

Verdict:
`holds`.
Evidence:
`package/upstream-fork/make-asynchronous/src/worker-lifecycle.ts:25` still reads
"The probe reads through `globalThis` so the `process` binding stays host-optional."
Lines 34 to 38 read the function body:
`return ((typeof process) !== 'undefined')`
and further reads of bare `process.versions` and `process.versions?.node`,
with no `globalThis` reference.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc states a mechanism the code does not use,
and a reader copying that mechanism without `typeof` relies on a `globalThis` access that is not there.

### Issue 4716

Verdict:
`holds`.
Evidence:
`package/upstream-fork/make-asynchronous/src/index.ts:11` to `:14` still reads
"The only API-shape deviations are lint-mandated:
factories and calls take destructured objects" and names the iterable factory,
while `:31` to `:77` exports many upstream-private symbols,
including `createWorker`,
`blobUrl`,
`getMessageData`,
`getResult`,
`makeCallWorkerBody`,
`errorReporterSource` and `nodeWorkerPreambleSource`,
so the export-surface expansion is not in the enumeration.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the doc's enumeration must open the entry point to discover the wider public surface,
including upstream-private helpers exported for the fuzz sidecar.

### Issue 4717

Verdict:
`holds`.
Evidence:
`package/upstream-fork/make-asynchronous.fuzz/src/coverage-report.ts:253` still reads
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`,
while `:260` and `:261` type both parameters as `ReadonlyMap<string, number>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example passes plain object literals where the signature requires maps,
so the documented call does not type-check.

### Issue 4720

Verdict:
`holds`.
Evidence:
`package/upstream-fork/make-asynchronous.fuzz/src/spec-fixtures.ts:126` and `:127` still read
"`undefined` payloads are normalized through `null` exactly like the oracle's comparison below."
No comparison follows in that file;
the only payload normalization there is `payloadJson` at `:129` to `:131`,
and the actual null normalization stands in `package/upstream-fork/make-asynchronous.fuzz/src/fork.property.unit.test.ts:140`,
which reads `JSON.stringify(spec.outcome.payload ?? null,),`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The comment sends a reader searching the file and package for a comparison that is not there,
before the real comparison can be found in the fork property test.

### Issue 4721

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher/src/case-fold.ts:154` to `:156` still reads
"Walked by UTF-16 unit (never pairing surrogates),
so astral characters fold as lone halves exactly as upstream `matcher`'s `replaceAll(/\\P{ASCII}/gu, ...)` callback receives them."
The installed upstream `matcher` 7.0.0 `index.js:120` uses
`.replaceAll(/\\P{ASCII}/gv, character => uppercaseCharacter(character))`,
whose `v` flag hands over whole code points,
not lone surrogate halves.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The fold result is correct and observationally equivalent,
so only the comment's account of upstream's regex flag and unit is wrong,
and no command or result changes.

### Issue 4723

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher.fuzz/src/reference-oracle.ts:5` to `:8` still says
"The oracle compiles one pattern with only string scans (no shared code with the fork):
split on unescaped `*`,
fold case through the fork's own fold ...
and apply the anchored greedy matcher.",
while `:16` and `:17` import `foldCase` and `splitPattern` from the fork package,
and `:23` says the function uses "an independent backtracking matcher (not the fork's greedy scan)."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The oracle's comparison still runs the same,
and only the module doc misstates its shared imports and matching strategy,
so no reader's command or result changes.

### Issue 4724

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher.fuzz/src/coverage-report.ts:105` and `:106` still read
`packageRelative('file:///repo/package/upstream-fork/matcher/src/matcher.ts');`
and `// => 'parse.ts'`.
`SOURCE_MARKER` at `:69` ends with `matcher${sep}src${sep}` and `:122` slices past it,
so the URL yields `matcher.ts`,
not `parse.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example prints a value the function cannot return,
so a reader trusting it expects the wrong path.

### Issue 4725

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher.fuzz/src/coverage-report.ts:253` still reads
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`,
while `:260` and `:261` type both parameters as `ReadonlyMap<string, number>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example passes plain object literals where the signature requires maps,
so the documented call does not type-check.

### Issue 4727

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher.fuzz/README.md:22` to `:24` still reads
"`matcher` keeps exactly the inputs `isMatch` accepts one at a time,"
with no `allPatterns` qualifier.
`package/upstream-fork/matcher.fuzz/src/limits.property.unit.test.ts:97` still guards the exact-agreement assertion with `if (!matchCase.options.allPatterns)`,
and `package/upstream-fork/matcher/src/matcher.ts:159` and `:160` set `requiresAllInputs` for `allPatterns` with multiple negations and no positive pattern.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the unconditional documented invariant gets a false expectation for `allPatterns` with multiple negations,
where `isMatch` over the list can be false while `matcher` keeps an input avoiding every negation.

### Issue 4729

Verdict:
`holds`.
Evidence:
`package/upstream-fork/matcher.fuzz/src/coverage-driver.ts:67` to `:76` still documents `swallow` as running a thunk expected to throw and shows
`matcher(1, 'a',);` inside the example.
`package/upstream-fork/matcher/src/index.ts:58` to `:68` makes `matcher` take one destructured object,
and `inputs.ts:79` and `:80` normalize `undefined` to an empty list,
so the positional call returns an empty list without throwing.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example cannot reach the `swallow` path it exists to demonstrate and fails the object call shape,
so a reader copying it gets a wrong result.

### Issue 4730

Verdict:
`holds`.
Evidence:
`package/upstream-fork/quick-lru.fuzz/src/cache-adapters.ts:28` to `:31` still reads
"Both implementations expose these members with identical shapes;
only `set`,
`delete`,
and `forEach` call shapes differ,
and the snapshot never calls those."
The fork's `package/upstream-fork/quick-lru/src/quick-lru.ts:170` declares `function deleteEntry(key: Key,)` and `:707` exposes `delete: deleteEntry`,
the same one-positional-key shape as upstream's `delete(key)`;
the fork module doc at `:9` to `:12` lists only `set` and `forEach` as shape deviations.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The internal adapter doc lists `delete` among differing call shapes when both shapes match,
and the snapshot never calls it,
so no command or result changes.

### Issue 4732

Verdict:
`holds`.
Evidence:
`package/upstream-fork/quick-lru.fuzz/src/coverage-report.ts:109` and `:110` still read
`packageRelative('file:///repo/package/upstream-fork/quick-lru/src/quick-lru.ts');`
and `// => 'parse.ts'`.
`SOURCE_MARKER` at `:69` ends with `quick-lru${sep}src${sep}` and `:126` slices past it,
so the URL yields `quick-lru.ts`,
not `parse.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example prints a value the function cannot return,
so a reader trusting it expects the wrong path.

### Issue 4733

Verdict:
`holds`.
Evidence:
`package/upstream-fork/quick-lru.fuzz/src/coverage-report.ts:257` still reads
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`,
while `:264` and `:265` type both parameters as `ReadonlyMap<string, number>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example passes plain object literals where the signature requires maps,
so the documented call does not type-check.

### Issue 4734

Verdict:
`no longer holds`.
Evidence:
The claimed parity text still stands at `package/upstream-fork/p-memoize/src/mimic-function.ts:9` to `:11` and `:230` to `:232`,
and the fork still installs the bound wrapper's own name descriptor at `:281` to `:297`.
The present code gives the wrapper name descriptor `writable: false`,
`enumerable: false`,
`configurable: true`,
`value: 'toString'`;
a Node `v26.15.0` probe printed those flags for both the bound wrapper and `Function.prototype.toString.name`.
Upstream `mimic-function` `5.0.1` installs `toStringName`,
the descriptor of `Function.prototype.toString.name`,
which carries the same flags and value,
so the two descriptors are observably identical,
and the module doc's claim is true.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The alleged writable-true divergence does not exist in the present code,
so the doc's parity statement misleads nobody and nothing is lost.

### Issue 4735

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-memoize/src/p-memoize.ts:10` to `:12` still reads
"The only call-shape deviation is lint-mandated:
a memoized call passes an `args` tuple instead of a rest parameter."
`package/upstream-fork/p-memoize/src/index.ts:10` to `:12` repeats the same single-item claim.
`p-memoize.ts:240` to `:258` declares `pMemoize` taking one destructured `{ fn, options }` object,
while upstream `p-memoize` `9.0.0` takes positional `pMemoize(function_, options)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the "only" claim calls the factory with upstream's positional arguments instead of the object parameter and gets a wrong result.

### Issue 4736

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-memoize.fuzz/package.json:4` still reads
"and a differential oracle against upstream p-memoize 8.0.0."
`package/upstream-fork/p-memoize.fuzz/README.md:29` to `:31` says the catalog entry floats at `>=9.0.0`,
and `pnpm-workspace.yaml:160` reads `'p-memoize': '>=9.0.0'`;
the lock records `p-memoize@9.0.0`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the manifest description gets a false target version for the differential oracle,
which compares against the floating `9.0.0` or newer release.

### Issue 4738

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-memoize.fuzz/src/coverage-report.ts:109` and `:110` still read
`packageRelative('file:///repo/package/upstream-fork/p-memoize/src/p-memoize.ts');`
and `// => 'parse.ts'`.
`SOURCE_MARKER` at `:69` ends with `p-memoize${sep}src${sep}` and `:126` slices past it,
so the URL yields `p-memoize.ts`,
not `parse.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example prints a value the function cannot return,
so a reader trusting it expects the wrong path.

### Issue 4739

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-memoize.fuzz/src/coverage-report.ts:266` still reads
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`,
while `:273` and `:274` type both parameters as `ReadonlyMap<string, number>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example passes plain object literals where the signature requires maps,
so the documented call does not type-check.

### Issue 4741

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map/README.md:197` still reads
"Four suppressions keep upstream's types and runner link as they are."
and `:198` to `:210` lists those four,
while a grep over the package's non-test `src` finds 18 `oxlint-disable` directives,
including `map-options.ts:51`,
`errors.ts:38`,
`p-map-keyed.ts:544`,
`:679` and `:731`,
and `p-map.ts:172`,
`:241`,
`:357`,
`:458`,
`:565` and `:722`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader auditing the fork's lint hygiene from the README reports four suppressions when 18 stand in the source,
so the audit result is wrong for three quarters of them.

### Issue 4743

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map/src/index.unit.test.ts:27` still names the test
`exports both mapper factories, the skip sentinel, and all four error classes`,
and `:32` to `:35` assert four error classes.
`package/upstream-fork/p-map/src/index.ts:42` exports `InvalidKeyedInputError`,
a fifth error class,
and the test file neither imports nor asserts it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing the export surface from the test's name must open the entry point and test body to discover that the fifth error class exists and its export is unasserted.
