# Round 097 of 098 review issues with verdicts and lost classes

This file records the verdicts,
evidence,
real-run status and lost classes
for the twenty open `documentation` issues of round 097 of 098,
read against `origin/main` at commit `0f342f5639` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer produced it,
and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 6203

Verdict:
`holds`.
Evidence:
`doc/audit/glm-4-7-flash-across-every-stage.md:92` reads "STRUCTURALLY INVALID TRANSLATIONS:",
`:97` reads "FAILING TO REPAIR ITS OWN INVALID TRANSLATION:",
and `:111` reads "A MID-FLIGHT READING OF 50 PERCENT ON THIS STAGE WAS WRONG.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Three ALL CAPS announcement lines still break rule `WR3`,
and nobody is misled.

### Issue 6204

Verdict:
`holds`.
Evidence:
`doc/audit/the-critics-are-shown-the-wrong-paragraph.md:31` reads "SIX OF ELEVEN SLICES PAIR UNRELATED PARAGRAPHS.",
`:46` reads "THE WINDOW IS A WORKAROUND FOR MISPAIRING,",
and `:100` reads "TWO CANDIDATE EXPLANATIONS,";
ALL CAPS emphasis remains on these and many other lines.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS lines still break rule `WR3`,
and nobody is misled.

### Issue 6205

Verdict:
`holds`.
Evidence:
`doc/audit/the-judge-can-see-a-candidate-saying-less.md:62` reads "THE JUDGE READS FOR COVERAGE.",
`:74` reads "THE FIXTURES MOVE WHOLE SENTENCES.",
and `:78` reads "SELF-PREFERENCE IS STILL UNMEASURED,";
ALL CAPS emphasis remains on these and other lines.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS lines still break rule `WR3`,
and nobody is misled.

### Issue 6206

Verdict:
`holds`.
Evidence:
`doc/audit/two-lane-entry-cost.md:18` reads "TWO OF FOUR ENTRIES NEVER FINISHED.",
`:198` reads "A CAP SET AT EXACTLY 420 MINUTES WOULD HAVE NO HEADROOM.",
and `:298` reads "IT SAID 14 TO 16 ENTRIES CANNOT FINISH.";
ALL CAPS emphasis remains in the bullets and numbered items too.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS lines still break rule `WR3`,
and nobody is misled.

### Issue 6207

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/rule/frx.rs:180` to `:182` reads
"A projection over [`compile_rules`] for callers that only need the engine set
(the build-time baseline verifier,
the fuzz targets);",
while `package/forbidden-strings/cli/build.rs:109` reads "let set = RegexSet::new(&patterns)"
and the build script never calls `compile_from_text`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer auditing the embedded baseline is directed to a caller that does not exist,
so the document's instruction is wrong.

### Issue 6209

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/README.md:17` reads
"The benchmark then verifies both engines agree on how many corpus lines match,",
while `package/forbidden-strings/core.bench/src/main.rs:46` sets `PARITY_SAMPLE = 5_000`,
`:142` bounds the sample,
and `:155` to `:157` only warns "engines disagree on the sample;
comparison is not apples to apples" and keeps timing.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusts a parity check described as complete and a comparison whose disagreement only warns,
so the document's account of what the benchmark verifies is wrong.

### Issue 6212

Verdict:
`no longer holds`.
Evidence:
Commit `d61dc1934a` split the resolved Parley versions
so feature unification no longer carries Slint's `complex-scripts` into the IDE's own Parley;
today `package/ide/app/Cargo.lock:3882` lists `parley` 0.12.0 used only by `i-slint-core` (`:2311`),
`:3896` lists `parley` 0.14.0 used only by `ide` (`:2637`),
`package/ide/app/Cargo.toml:61` takes `parley = { workspace = true }` with `:149` `parley = ">=0.14.0"`,
and the installed `parley-0.14.0` defaults enable only `system`,
not `complex-scripts`,
while `package/ide/app/README.md:3017` still reads
"and Myanmar get no dictionary-based breaks (Parley's `complex-scripts` feature is off).".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The code view's own Parley builds without `complex-scripts`,
so the README's stated cause is true for it and nobody is misled.

### Issue 6213

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/tile_build.rs:160` to `:161` reads "/// Joined on shutdown,"
and "/// never detached.",
while `:367` to `:375` documents Drop as "Close the request channel and detach the thread",
and `:373` reads "// Dropping the join handle detaches the thread;
there is no cancellation point inside a build to stop it earlier.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer reading the field doc expects Drop to block on the worker thread when it detaches it,
so the shutdown-ordering instruction is wrong.

### Issue 6214

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/tile.rs:213` reads "// A stopped worker is dropped here,
so its thread is joined;
the next re-center starts a fresh one.",
while `package/ide/app/src/native/tile_build.rs:367` to `:375` says Drop closes the channel and detaches the thread.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of `poll()` expects the drop to join the worker when it detaches it,
so the comment about shutdown is wrong.

### Issue 6215

Verdict:
`holds`.
Evidence:
`package/ide/app/src/language/target.rs:204` reads "Real directories,
links,
and encoded addresses exercise every verdict.",
while `package/ide/app/src/language/target_tests.rs:159` `refusals_explain_themselves`
checks only `UnsupportedScheme` and `Missing`,
and `NotALocalPath` appears only in `target.rs` at `:58`,
`:86`,
`:170` and `:182` with no test producing it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the tests-module doc gets a false coverage claim,
and the `NotALocalPath` branch stays untested.

### Issue 6216

Verdict:
`holds`.
Evidence:
`package/ide/app/src/minimap/chunks.rs:20` reads "/// The highest and lowest physical y the ink can reach.",
while `:37` stores `Some((baseline - margin, baseline + margin))` with the low end first,
`:63` widens with `(from.min(low), to.max(high))`,
and `:129` tests `unit.reach.1 >= *low && unit.reach.0 <= *high`,
reading the second element as the high end.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader matching the doc to the code must swap the two ends,
so the doc's order is wrong.

### Issue 6222

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-limit/src/index.ts:9` to `:11` reads "The only API-shape deviations are lint-mandated:
calls pass an `args` tuple instead of a rest parameter,
and `map` takes a destructured options object.",
while `package/upstream-fork/p-limit/README.md:81` lists `limitFunction({ fn, options })`
as one more destructured object.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the enumeration misses the third deviation
and can call `limitFunction` with the wrong shape.

### Issue 6223

Verdict:
`holds`.
Evidence:
`package/upstream-fork/quick-lru/src/quick-lru.ts:8` to `:12` and `src/index.ts:10` to `:13` read
"The only API-shape deviations are lint-mandated:"
and name three shapes,
while `package/upstream-fork/quick-lru/README.md:117` to `:119` documents a fourth,
"Error types":
"Invalid configuration throws `InvalidMaxSizeError` or `InvalidMaxAgeError` instead of a bare `TypeError`.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the enumeration misses the non-lint error-type deviation
and can expect bare `TypeError`.

### Issue 6224

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-memoize/src/index.ts:10` to `:12` reads "The only API-shape deviation is lint-mandated:
a memoized call passes an `args` tuple instead of a rest parameter.",
while `package/upstream-fork/p-memoize/README.md:130` to `:136` documents error types:
"Failures throw `NotMemoizedError`,
`CacheDisabledError`,
`UnclearableCacheError`,
`NonMethodDecorationError`,
or `PrivateMethodDecorationError` instead of bare `TypeError` values.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the module doc misses the non-lint error-type deviation
and can expect bare `TypeError`.

### Issue 6225

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-map.fuzz/src/map-adapters.ts:254` reads
"@returns Adapter driving the fork's `pMap` and `pMapIterable`."
and `:275` reads "@returns Adapter driving upstream `pMap` and `pMapIterable`.",
while the returned adapters at `:266` to `:267` and `:287` to `:288` also wire `runSettled` and `runKeyed`,
which drive `pMapSettled`,
`pMapKeyed` and `pMapSettledKeyed`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the `@returns` text is told the adapter drives two exports
when it drives five.

### Issue 6226

Verdict:
`no longer holds`.
Evidence:
Commit `c8f5348a13` changed the entry doc from `mise run ...:sign` to `mise run ...:push`;
today `package/vm-builder/cli/src/build-and-import.ts:16` reads
"Cosign signing is a separate step (`mise run ...:push`) because `cosign sign`",
and `package/vm-builder/cli/mise.toml:29` to `:31` defines `[tasks.push]` as
"Push image to GHCR and sign with cosign" with `run = "node src/sign-and-push.ts"`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The documented command now names the existing `:push` task,
and nobody is sent to a missing task.

### Issue 6228

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-roster-calibration-2026-09-01-calibration-standings-and-reliability.md:61` reads
"Ran 18:15:54Z to 20:57:58Z (9734 s),",
though those stamps span 9724 s,
and `:124` reads "Ran 20:59:21Z to 21:35:36Z (2185 s),",
though those stamps span 2175 s.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader deriving a rate from the printed seconds inherits the wrong duration.

### Issue 6229

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-roster-calibration-2026-09-01-six-seat-bench-and-judge-seating-by-provider-2026-09-03.md:191` to `:205`
says the seat sat in 21 judge rounds and "answered 16;
the 5 it was cut from",
then `:205` reads "The rounds heard 7 of 7 thirteen times and 8 of 8 six times.",
which is 19 full rounds plus 5 cut against 21 total and 16 answered.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader taking the census from the paragraph gets round counts that contradict its own totals.

### Issue 6230

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-roster-calibration-2026-09-01.md:192` still reads
"not a policy (the source uses 她 sixteen times;",
while
`doc/planning/translation-repair-roster-calibration-2026-09-01-toka-ls-relaunch-and-advisor-review-2026-09-02.md:399` to `:403`
says that figure was a line count and "the occurrence count is 20,
on the whole page and on the body alike",
and `:474` records "the pronoun record says twenty on sixteen lines".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the roster index gets the retired count of sixteen
where the reconciled count is twenty occurrences on sixteen lines.

### Issue 6231

Verdict:
`holds`.
Evidence:
`doc/planning/translation-repair-roster-calibration-2026-09-01-seating-rules-drops-and-wall-clock-levers.md:96` prints
"14 cut and 4 completed past 180 s of 77" and `:100` prints "2 cut and 4 past 180 s of 55" for `glm-5.3`.
The standings record,
`doc/planning/translation-repair-roster-calibration-2026-09-01-calibration-standings-and-reliability.md:217`,
says "every model was asked 54 times",
`:239` to `:242` says "15 of 78 asks",
and `:250` says "1 of 54".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader comparing the two records gets two different ask denominators
and loss counts for the same two runs.
