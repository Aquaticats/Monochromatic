# Round 011 of 098 documentation issues with verdicts and lost classes

This file reads the 20 documentation issues of round 011 of 098 against `origin/main` at commit `b029a30ef9` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 2274

Verdict:
`no longer holds`.
Evidence:
commit `47ae23a50d` rewrote every `@returns` line in the ensure and empty families,
and `package/fs-path/core/src/empty.ts:35` now reads `@returns Original path string (including any query suffix)`,
while `package/fs-path/core/src/ensure.ts:178` reads `@returns the path as given, query suffix included`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding no longer stands because the TSDoc now states that the original path is returned.

### Issue 2277

Verdict:
`holds`.
Evidence:
`package/fs-path/core/README.md:205` still reads
``inlined into both builds under the tags `rootDiscovery` (one line per walk),``,
while `package/fs-path/core/src/root-discovery.ts:289` calls
``rootDiscoveryLogger.debug(`${marker.name} root of ${startDir} is ${root}`,);`` only after `await walkUp` at line 283,
so a rejecting walk throws before the log line.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Someone diagnosing a failed root walk looks for the promised line,
finds none and must read the source to learn that failed walks log nothing.

### Issue 2278

Verdict:
`holds`.
Evidence:
`doc/audit/deepmerge-ts-recall-2026-09-24.md:199` heads the section `### Result types, 8 of 10 measured rows detected`,
the list beginning at line 201 holds 11 rows including `696a1b2` at line 201 with the text
`so no attribution was possible.`,
and the `Unmeasured:` paragraph at line 253 names only `ee59064`,
`fc85dfa` and `9a881d3`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader tallying the rows gets 11 against the claimed 10 and must reconstruct which classification supports the 8-of-10 and 22-bug figures.

### Issue 2279

Verdict:
`holds`.
Evidence:
`doc/audit/deleting-english-the-chinese-never-said.md:62` still reads
`almost all of them ordinary translated quotations that ARE positionally paired.`,
line 68 reads `Counting blockquote BLOCKS,`,
and line 84 is the standalone line `THE COUNTER-CASE KEEPS THE GUARD NARROW.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The text departs from rules `WR3` and `MD6` in emphasis and layout and misleads nobody.

### Issue 2282

Verdict:
`holds`.
Evidence:
`doc/audit/depot-logger-complete-2026-10-17.md:697` still reads
``Native report incident `#1160` remains open for final common per-ID artifact reconciliation.``,
while the issue body records GitHub showing `#1160` closed at 2026-10-17T15:38:29Z.
The brief forbade another GitHub query,
so the recorded closure is taken from the issue export.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the document believes per-ID reconciliation is still pending and must check the tracker to learn the incident closed.

### Issue 2283

Verdict:
`holds`.
Evidence:
`doc/audit/depot-logger-host-scope-2026-10-17.md:60` still reads
`Incident [#1168](https://github.com/Aquaticats/Monochromatic/issues/1168) remains open.`,
while the issue body records GitHub showing `#1168` closed at 2026-10-17T11:48:38Z.
The brief forbade another GitHub query,
so the recorded closure is taken from the issue export.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the document believes the incident and its parent correction are still pending and must check the tracker to learn they closed.

### Issue 2288

Verdict:
`holds`.
Evidence:
`package/kv-store/core/src/types.ts:395` reads
``Current number of entries (available when all backends support `.size`).``
and line 396 reads ``Returns the size of the first backend that exposes it, or `0`.``,
while `package/kv-store/core/src/create-sync-store.ts:156` takes only `const [first,] = backends;`
and the getter returns `first.size` or `0` without inspecting later backends or checking every backend.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller relying on the documented condition can receive `0` while a later backend holds entries.

### Issue 2293

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/src/types.ts:90` still reads
``(e.g. `String(time % 3600000)` for hourly expiry) without recreating the memoized function.``,
`package/kv-store/memoize/README.md:19` still gives `String(time % 3600000)` for hourly expiry,
and `package/kv-store/core/DECISION.fs-backend.md:619` still calls it
``the README's `String(time % 3600000)` hourly-expiry pattern``.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Someone copying the example gets a salt that changes every millisecond,
so the cache never hits.

### Issue 2295

Verdict:
`holds`.
Evidence:
`package/kv-store/core/src/backends-sync.ts:44` reads
`Per-backend query results assembled in priority-respecting order.`,
while line 46 runs `const results = backends.map(function queryBackend(backend,) {`
in backends array order and only copies each `priority` into the result.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must inspect the implementation to learn that result order follows the backends array and not priority.

### Issue 2297

Verdict:
`holds`.
Evidence:
`package/kv-store/core/README.md:115` reads ``Stores created without an explicit `backends` list then use it.``,
while `package/kv-store/core/src/create-sync-store.ts:113` to line 114 falls back to
`[new Map<string, string>(),]` and never imports `configureDefaultBackendsBuilder`;
`package/kv-store/core/src/index.ts:60` exports the builder from `./backends-async.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who registers a platform builder expects sync stores to use it,
but `createSyncStore` ignores the configuration silently.

### Issue 2298

Verdict:
`holds`.
Evidence:
`doc/planning/agent-search-io-throttle.md:485` to line 487 reads
``crate `monochromatic-search-shadow` (0.1.1 published; the source on `main` is the many-tool version, not yet released)``,
while line 757 records `released as 0.2.0 on 2026-10-29` and
`package/search-shadow/cli/Cargo.toml:3` reads `version = "0.2.3-alpha.15"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader skimming the introduction gets the wrong release state and must read the body or the crates.io listing to learn the many-tool release shipped.

### Issue 2300

Verdict:
`holds`.
Evidence:
`doc/planning/agentic-context-management-pi-extension.md:42` still cites
`node_modules/.pnpm/@earendil-works+pi-coding-agent@0.79.4_zod@4.4.3/` with no move note,
while `pnpm-lock.yaml:9851` names `@earendil-works/pi-coding-agent@1.10.0`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document points a reader at a directory the current install does not contain,
and no move note gives the current path.

### Issue 2303

Verdict:
`holds`.
Evidence:
`doc/planning/agents-md-optimization.md:512` is `## Open questions`,
followed by blank lines only before `## Approved text` at line 515.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
An empty heading is leftover layout and misleads no reader about content.

### Issue 2304

Verdict:
`holds`.
Evidence:
`doc/planning/artifact-archive-text.md:6` to line 8 says
`This is a recommendation rather than a decision: the task records it as the user's call, so the measurement is here and the choice is not made.`,
line 122 heads a section `## Implementable now, and still undecided`,
while `doc/decision/artifact-stores-the-archive-text.md:10` records
`Decided 2026-08-19 by the agent under the owner's standing instruction of 2026-08-18`
and `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-rebuild.ts:383` reads
`const targetText = (storedArchive.kind === 'stored') ? storedArchive.text : corpusTarget;`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the planning document believes the choice is open and must find the decision record to learn it was settled and implemented.

### Issue 2305

Verdict:
`holds`.
Evidence:
`doc/planning/artifact-archive-text.md:23` reads `over all four archived version 2 artifacts:`,
while the table at lines 26 to 28 carries only the `Aniloviraw` and `zheermao101` rows.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must find or recompute the costs of the other two artifacts to check the under-one-percent result.

### Issue 2306

Verdict:
`holds`.
Evidence:
`doc/planning/artifact-archive-text.md:3` reads ``Task `#96`,``,
line 12 reads `` `#96` says, ``,
and line 89 reads `` `#115` verified all four artifacts against a preparation recomputed at HEAD, ``;
the document names no tracker,
and a tree search finds the quoted sentence `measured and not stored` only at
`doc/planning/artifact-archive-text.md:15`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The citations lead a reader to issues whose bodies the issue export records as unrelated,
where the quoted premise cannot be found.

### Issue 2310

Verdict:
`holds`.
Evidence:
`doc/planning/ci-incident-source-boundary-evidence.md:7` reads
``while `package/logger/core.fuzz/mise.toml:288` reads `DEPOT_LOGGER_EXTERNAL`.``,
but `package/logger/core.fuzz/mise.toml` has 82 lines and no `DEPOT_LOGGER_EXTERNAL`;
line 11 reads `` `AGENTS.md:403` already requires fresh backing for source claims through its `NVS` rule. ``,
but `AGENTS.md:403` lies inside rule `QAB` and `NVS` starts at `AGENTS.md:643`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following either citation finds unrelated text and no definition of the named variable or rule.

### Issue 2313

Verdict:
`holds`.
Evidence:
`package/i18n-compose/core/src/render-helpers.ts:237` comments `First Unicode code point of the rendered text.`,
while line 239 reads `const firstChar = text.charAt(0,);`;
the module's `firstCodePointOf` at line 108 and `lastCodePointOf` at line 135 use `codePointAt`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
For an astral first character `charAt(0)` returns a lone high surrogate whose `toUpperCase()` changes nothing,
so first-letter capitalization silently fails.

### Issue 2318

Verdict:
`no longer holds`.
Evidence:
commit `8ce72385e8` removed the `shadow-review` task and the hook trigger,
and `doc/runbook/standards-review-gate.md:75` to line 78 now reads
``The former trigger, the local Git config hook `hook.standards-review-shadow` running `mise run shadow-review`, and that task are removed: cli-git runs no program that any configuration names.``,
while the file no longer mentions `MemoryMax` or `CPUQuota`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The sentence claiming resource limits for the removed hook trigger is gone.

### Issue 2319

Verdict:
`holds`.
Evidence:
`doc/runbook/deploy-pnpr-registry.md:207` to line 211 still gives steps 2 and 3 against the root surface URLs and promises
`Not Found 404` before the first publish run or a JSON document after it,
and a 401 for the PUT,
while `package/config/pnpr/Containerfile:8` pins `0.1.0-alpha.17`;
lines 202 to 204 note that the URLs are the `0.1.0-alpha.11` root surface and that newer bases live under `/npm`,
leaving the primary verification steps on the old surface with expectations that do not hold on the pinned base.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A person running the primary verification steps on the pinned base gets 404 where steps 2 and 3 promise a JSON document or a 401.
