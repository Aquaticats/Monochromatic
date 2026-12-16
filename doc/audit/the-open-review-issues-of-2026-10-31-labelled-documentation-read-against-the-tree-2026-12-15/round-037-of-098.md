# Documentation review issues, round 037 of 098

This file records a verdict,
evidence,
whether a real run met the state,
and a loss class for twenty open documentation issues from the 2026-10-31 repository review,
read against `origin/main` at `1f7097afb2f5ca59a361bfb95dc2de61d7bf0ab7` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- 19 issues `hold`.
- 1 issue `no longer holds`.
- 0 issues `cannot tell`.

## Entries

### Issue 3427

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/depends.unit.test.ts:969` still names the test
`runs when file sources are newer and sh: output is Infinity`,
while line 984 asserts `expect(existsSync(markerPath,),).toBe(false,)`,
so the command is skipped;
lines 974 to 975 call the outcome fresh.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader scanning suite names believes this scenario runs the command
and must open the body to find the assertion that it skips.

### Issue 3431

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/tsc-filter.expensive.unit.test.ts:101` still says
"Create a tsconfig that references a non-existent file",
then line 109 writes `const x: number = "not a number";` to `nonexistent.ts`,
so the failure exercised is a type error on an existing file.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The comment misstates the fixture,
so a reader must read the body to learn what failure mode the test covers.

### Issue 3438

Verdict:
`holds`.
Evidence:
Body comment blocks are still missing in most of the eight named files:
`package/xml-edit/core-rust/src/chars.rs:61` reads
`return byte == b' ' || byte == b'\t' || byte == b'\n' || byte == b'\r';` with no comment,
`package/xml-edit/core-rust/src/scan.rs:214` reads `let allowed: bool = if index == 0 {`,
and `package/xml-edit/core-rust/src/edit_content.rs:208` reads
`&& let Some(tail_end) = blank_tail_end(&self.source, span.end)`,
with zero body comments in `scan.rs`,
`document.rs`,
`edit_attribute.rs` and `edit_content.rs`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The dum-dum-non-ts comment rule is broken,
and a TypeScript-only reader must look up the uncommented Rust constructs rather than getting a wrong outcome.

### Issue 3440

Verdict:
`holds`.
Evidence:
`package/xml-edit/core-rust.fuzz/src/lib.rs:61` says "Each check is shown to panic on doctored input.",
`src/invariants_tests.rs:6` says each invariant runs on deliberately broken input that must make it panic,
and `README.md:64` says each invariant is shown to panic;
the only `should_panic` tests sit at `invariants_tests.rs:63` through `:95`
and cover only `assert_outside_unchanged` and `assert_usable_rejection`,
while `assert_self_consistent`,
`assert_set_attribute`,
`assert_append_child` and `assert_remove_element` at `invariants.rs:60`,
`:165`,
`:211`,
`:250` have no panic control.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the docs treats a quiet campaign over four unchecked invariants
as negative-controlled evidence,
a wrong conclusion about what the guards proved.

### Issue 3442

Verdict:
`holds`.
Evidence:
`package/xml-edit/core-rust/src/layout.rs:112` still says
"Detect one indentation step from the first indented line that starts with a tag."
and line 114 explains only the document's own width,
while line 136 returns `"  ".to_string();`;
the doc names no two-space fallback.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller reading only the doc cannot predict the two-space indentation on unindented hosts
and may get layout different from what the doc implies.

### Issue 3445

Verdict:
`holds`.
Evidence:
`package/wg/core-allowedips/src/networks.ts:119` shows
`parseNetwork({ entry: '192.0.2.7/24' });` with line 120 `// => '192.0.2.0/24'`,
yet lines 162 to 163 return `parsed.cidr` from `parseCidr`;
running `node` against the installed `cidr-tools` 13.0.4 prints `192.0.2.7/24`,
and its `dist/index.js:157` `parseCidr` keeps the address's host bits in `cidr`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the example expects a normalized return value the function never produces.

### Issue 3452

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-robustness-2026-06-19.md:74` still says "8 merged pull requests (#12,",
and the list at lines 75 to 82 names `#14`,
`#15`,
`#16`,
`#20`,
`#24`,
`#25`,
`#26`,
`#28`,
nine numbers in all.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
An off-by-one count in a historical contribution record is contradicted by the listed numbers
and turns no reader action or decision.

### Issue 3453

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-robustness-2026-06-19.md:99` says "Only two remain open,",
and lines 100 to 103 call both improvement requests,
"not defects",
naming `#22` as the drivers unification;
lines 224 to 225 then attribute
"a `find_all` false negative on intersection-with-anchor that is fail-open and algebra-deep,
issue #22)" to the same issue;
the issue's tracker evidence says `#22` is closed.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record contradicts itself on whether issue 22 is a defect,
so a reader takes a wrong soundness classification.

### Issue 3454

Verdict:
`holds`.
Evidence:
`doc/audit/slint-under-the-hood-libraries.md:259` still cites
`` `api/rs/slint/Cargo.toml:78` `` as accessibility evidence
and lines 311 to 312 cite `:211` and `:212` as Linux KMS evidence;
upstream `slint-ui/slint` `v1.17.1` `api/rs/slint/Cargo.toml` line 78 is
`unsafe-single-threaded = ["i-slint-core/unsafe-single-threaded"]`,
lines 80 and 84 carry the accessibility feature,
line 212 is blank and line 213 begins the libinput comment.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cites tell the reader to look at lines that do not hold the claimed evidence,
so checking them yields the wrong text.

### Issue 3455

Verdict:
`holds`.
Evidence:
`doc/audit/straggler-grace-remeasure.md:8` still says `` `STRAGGLER_GRACE_MS` from 60000 to 180000. ``
and line 243 still says "-   THE WINDOW STAYS.",
while `package/translation-repair/stage/src/stage-round.ts:95` reads `export const STRAGGLER_GRACE_MS = 120_000;`
and the doc carries no in-place note giving the current value.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the historical record believes the shipped window is still 180 s
when the code uses 120 s.

### Issue 3456

Verdict:
`holds`.
Evidence:
`doc/audit/straggler-grace-remeasure.md:99` still reads `both            7312938      6039249     +21.1%`,
while the two entries above it at lines 97 to 98 are `2273456` and `5039467`,
which sum to `7312923`,
off by 15 ms.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A 15 ms arithmetic slip in a historical total leaves the conclusion and every reader decision unchanged.

### Issue 3457

Verdict:
`holds`.
Evidence:
`doc/audit/stream-guards-first-production-traffic.md:35` and lines 59 to 62 quote cuts
at 2915229 characters (panel and select) and at 123534 characters,
and `:96` quotes a schema-mismatch voice with `raw=""`;
lines 344 to 345 still say "Voice loss in this window is two calls,
one cut after quorum and one that answered with an empty string,"
and `:353` says the window "could count two lost voices".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record gives incompatible voice-loss censuses for one window,
so a reader cannot take a correct count from it.

### Issue 3458

Verdict:
`holds`.
Evidence:
`doc/audit/stream-guards-first-production-traffic.md:45`,
`:213` and `:246` still say both idle constants and windows sit at 600000 ms so they never fire,
and lines 216 to 220 still quote the old 95.6 s first-byte comment,
while `package/translation-repair/provider-stream/src/stream-idle-guard.ts:89` reads
`export const STREAM_FIRST_CONTENT_MS = 180_000;`
and line 106 reads `export const STREAM_IDLE_MS = 120_000;`;
the doc carries no in-place note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader believes the idle guard is still disabled at 600000 ms
when it now fires at 180 s and 120 s.

### Issue 3459

Verdict:
`holds`.
Evidence:
`doc/audit/stream-guards-first-production-traffic.md:183` still says
`` `isRetryableAttempt` in `attempt-retry.ts` would call these truncated replies retryable, ``,
but no `attempt-retry.ts` file and no `isRetryableAttempt` definition exist at `origin/main`;
the only mentions are this doc and `package/translation-repair/doc/audit-ledger-unreferenced-code.md:123`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The reference names a file and identifier that are not in the tree,
so a reader following it finds nothing.

### Issue 3465

Verdict:
`holds`.
Evidence:
`package/search-fetch/pi-plugin/HANDOVER.search-fetch-migration.md:43` still lists
`` - `grill-me`, `` under required skills,
while no `grill-me` skill exists in the repository's `.agents/skills`
or the harness skill list,
which exposes `grilling`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The handover gives an instruction naming a skill that resolves to nothing,
so the next agent cannot follow it as written.

### Issue 3479

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/component/shuffle-children.ts:74` still claims
"about 0.1% chance of any two among five siblings drawing the same integer" for `SHUFFLE_ORDER_MAX = 1_000` at line 79;
ten pairs each colliding at 1/1000 give about 1%.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment states a collision probability an order of magnitude smaller than the real one,
a wrong figure for a reader relying on it.

### Issue 3481

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/client/shuffle-children.ts:16` through line 19 still claims the bundle entry
"is loaded with `type="module"`,
which is render-blocking but executed before first paint,
so the reorder applies before the user sees any of the wrapped content".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the promised before-first-paint guarantee expects no unshuffled flash,
which module scripts' deferred execution does not give.

### Issue 3488

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/lib/content.ts:9` through line 12 still says `gray-matter`
"uses `eval` internally (via `js-yaml`'s unsafe loading),
which is both a security concern",
while `gray-matter`'s default YAML engine in its upstream `lib/engines.js` binds `yaml.safeLoad` and `yaml.safeDump`,
not unsafe loading;
the dependency-weight reason remains valid.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rationale asserts a non-existent code-evaluation risk,
leading a reader to a wrong security conclusion about the dependency.

### Issue 3491

Verdict:
`holds`.
Evidence:
`package/ssg/aquati.cat/src/build.ts:11` still lists `7. Post-process: zstd compression`
in the orchestrated pipeline and line 13 says "Run via `mise run build:site` or `node src/build.ts`.",

while `package/ssg/aquati.cat/mise.toml` defines `build:site` as `run = "node src/build.ts"`,
`build:postprocess` and `build:compress` as separate tasks,
and `build.ts` ends at `writeCache(buildManifest(`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the documented command expects the compressed pipeline the header describes
but gets output that stops at cache writing.

### Issue 3492

Verdict:
`no longer holds`.
Evidence:
commit `d06cee1c9b7eb53e988b0f137c8552f634de9f8d` on 2026-11-09 changed the example glob
from `components` to `component`,
and `package/ssg/aquati.cat/src/lib/cache-hash.ts:44` now reads
`const fingerprint = await computePipelineFingerprint('src/{lib,component,client}/**\/*.ts');`,
matching the existing `src/component/` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example now names the directory that exists,
so no reader meets the broken glob.
