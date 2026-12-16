# Open issues outside the 2026-10-31 review, part 08 of 12, read against the tree at 2026-12-15

This file records one reading of 95 open issues,
part 08 of 12 of the issues the whole-repository review of 2026-10-31 did not file,
checked against `origin/main` at `0260386ef8` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
It ran no build and no test suite,
changed nothing in the repository,
and posted nothing to GitHub.
Each entry gives whether the issue still holds,
whether a real run met the state it describes or it is a reader's observation or a plan,
what is lost while it stays,
whether one of the three named later changes overtook it,
and whether another issue in this list says the same thing.
The three later changes are the split of the Git wrapper's crate,
the move of the checkout to ZFS on 2026-12-13,
and `chromapm` replacing `mpm-shadow`.

## Counts

- Holds: 71.
- No longer holds: 22.
- Cannot tell: 2.
- Total: 95.

The issues that no longer hold are 1123,
1125,
1189,
1231,
1262,
1278,
1279,
1286,
1305,
1310,
1319,
1332,
1352,
1353,
1355,
1363,
1367,
1375,
1396,
1400,
1409 and 1472.
The two that cannot tell are 1143 and 1178.

## Entries

### 1109

Status:
holds.
Met:
a real run,
Depot run `vq299blkbw`,
attempt `0nfgv4zjz8`,
timed out waiting for the guest agent.
Lost:
work,
because the Windows VirtIO template prerequisite stays undiagnosed.
Overtaken:
no.
Duplicate:
none.

### 1118

Status:
holds.
Met:
a real run,
the direct source consumer on Node `v26.12.0` and TOML run `p6vm5s00w6`.
Lost:
a wrong result a user meets,
invalid function-valued replacements reaching reports.
Overtaken:
no.
Duplicate:
none.

### 1121

Status:
holds.
Met:
reader's observation plus measurement:
`AGENTS.md` is 49,972 bytes and `CLAUDE.md` 54,281 bytes,
over the 65,536-byte budget.
Lost:
a wrong result a user meets,
rules dropped from the injected context.
Overtaken:
no.
Duplicate:
none.

### 1122

Status:
holds.
Met:
a plan,
drawn from `doc/limitation/aquaticat.md`;
no coverage-matrix schema or guard test exists.
Lost:
nothing a user meets directly;
the gate protecting delegated fidelity claims is missing.
Overtaken:
no.
Duplicate:
none.

### 1123

Status:
no longer holds.
Ended by:
`.github/workflows/push-checks.yml` exists and runs scoped build,
lint and unit checks on `pull_request`.
Met:
reader's observation,
the gap in the workflow list.
Lost:
nothing now;
before it,
regressions were caught only locally.
Overtaken:
no.
Duplicate:
none.

### 1125

Status:
no longer holds.
Ended by:
`package/typeface/aquaticat/README.md` now states the uppercase monogram subset,
`A` to `Q` and `X` to `Z`,
which is the issue's Option B.
Met:
a real run,
a fontTools cmap read.
Lost:
nothing now;
the subset is documented.
Overtaken:
no.
Duplicate:
none.

### 1126

Status:
holds.
Met:
reader's observation,
the `rg` and `tokei` counts.
Lost:
time,
every tool walks the paused and deprecated trees in the default checkout.
Overtaken:
no.
Duplicate:
none.

### 1127

Status:
holds.
Met:
reader's observation,
the open count and the unswept tracker;
the issues read in this part carry no labels.
Lost:
time,
the backlog stays a wall rather than a work queue.
Overtaken:
no.
Duplicate:
none.

### 1128

Status:
holds.
Met:
reader's observation,
the repository stats and registry search.
Lost:
work,
no stranger-facing entry point or release exists;
the package has no changelog and no release tag.
Overtaken:
no.
Duplicate:
none.

### 1129

Status:
holds.
Met:
reader's observation,
the fork list and the missing policy search.
Lost:
nothing a user meets directly;
upstream fixes and advisories do not arrive.
Overtaken:
no.
Duplicate:
none.

### 1131

Status:
holds.
Met:
a real run,
Depot requests `x0rb16tjzb` and `jps875l9qs` and the list-only fixture.
Lost:
time,
container Playwright runs keep zero retries and reuse the browser server.
Overtaken:
no.
Duplicate:
none.

### 1132

Status:
holds.
Met:
a real run,
the shipped-binary reproduction and the Go harness;
the filing decision still reads "Not filed".
Lost:
work,
the upstream filing waits for a human to complete the disclosure.
Overtaken:
no.
Duplicate:
none.

### 1142

Status:
holds.
Met:
a real run,
Depot control `rsbr0wrdt0`.
Lost:
a wrong result a user meets,
a failed spawn is recorded as a killed mutant.
Overtaken:
no.
Duplicate:
none.

### 1143

Status:
cannot tell.
Met:
a real run,
the 2026-10-17 test run printed the seven typed failures.
Missing:
a run of `test:unit` on the current tree,
which this run may not do;
the typed bridge and tests remain.
Lost:
time,
a red baseline blocks acceptance on the package.
Overtaken:
no.
Duplicate:
none.

### 1148

Status:
holds.
Met:
a real run,
the differential property failed at seed `453503458` on Depot attempt `34h83xjpth`.
Lost:
a wrong result a user meets,
the fork's `isMatch` answers false where upstream answers true.
Overtaken:
no.
Duplicate:
none.

### 1153

Status:
holds.
Met:
a real run,
Depot attempt `r50zb1g1hz` reached the 120000 ms authored timeout.
Lost:
time,
the fuzz property fails at its authored limit.
Overtaken:
no.
Duplicate:
none;
1154 and 1155 name two other properties of the same package as separate incidents.

### 1154

Status:
holds.
Met:
a real run,
Depot attempt `r50zb1g1hz` reached the 120000 ms authored timeout.
Lost:
time,
the fuzz property fails at its authored limit.
Overtaken:
no.
Duplicate:
none;
1153 and 1155 name two other properties of the same package as separate incidents.

### 1155

Status:
holds.
Met:
a real run,
Depot attempt `r50zb1g1hz` reached the 180000 ms authored timeout.
Lost:
time,
the fuzz property fails at its authored limit.
Overtaken:
no.
Duplicate:
none;
1153 and 1154 name two other properties of the same package as separate incidents.

### 1172

Status:
holds.
Met:
a real run,
Depot run `qvsvw0t64q` failed the format command;
`dprint.json` still pins `toml-0.7.0.wasm` and `Cargo.toml` keeps the trailing comma inline table.
Lost:
time,
a valid TOML 1.1 inline table fails the formatter.
Overtaken:
no.
Duplicate:
none.

### 1178

Status:
cannot tell.
Met:
a real run,
native macOS job `117383212664` observed two decodes.
Missing:
a native macOS run of the current test,
which is out of scope here;
the assertion remains in `measure_tests.rs`.
Lost:
time,
a flaky native macOS test failure.
Overtaken:
no.
Duplicate:
none.

### 1180

Status:
holds.
Met:
a real run,
Depot run `8nntjcgx9b` job `nrmthwzvnz` reported `gh: Bad credentials (HTTP 401)` at the final lookup.
Lost:
nothing a user meets;
the final cohort binding is missing from a past audit record.
Overtaken:
no.
Duplicate:
none.

### 1181

Status:
holds.
Met:
a real run,
the static and unit jobs failed their clean-tree guards on rebuilt bundle outputs.
Lost:
nothing a user meets;
the provenance guard conflict is unresolved.
Overtaken:
no.
Duplicate:
none.

### 1182

Status:
holds.
Met:
a real run,
generated-consistency job `vkv8rwn4l1` ended with `Sandbox terminated before worker reported completion`.
Lost:
nothing a user meets;
the generated-consistency result and phase records are missing.
Overtaken:
no.
Duplicate:
none.

### 1188

Status:
holds.
Met:
reader's observation with a node probe;
`path.ts` still checks only the POSIX `../` prefix.
Lost:
a wrong result a user meets,
Windows titles show climbing paths.
Overtaken:
no.
Duplicate:
none.

### 1189

Status:
no longer holds.
Ended by:
commit `81beabb60e` added `EmptyDelimiterError` and throws it on an empty delimiter.
Met:
a real run,
a node probe threw `RangeError` before the fix.
Lost:
nothing now;
the crash is gone.
Overtaken:
no.
Duplicate:
none.

### 1190

Status:
holds.
Met:
reader's observation;
`truncate.ts` still says each ceiling is applied before the other.
Lost:
nothing a user meets directly;
the exported contract contradicts itself.
Overtaken:
no.
Duplicate:
none.

### 1191

Status:
holds.
Met:
reader's observation,
the classic `for` loops without justification comments remain.
Lost:
nothing a user meets directly;
style debt stays.
Overtaken:
no.
Duplicate:
1421 is the same loop-shape class in other packages.

### 1219

Status:
holds.
Met:
reader's observation;
`checkCompletedChildren` TSDoc still says best-effort hooks pass `consume: false`,
while `index.ts` passes `true`.
Lost:
nothing a user meets directly;
a maintainer trusting the TSDoc would change delivery.
Overtaken:
no.
Duplicate:
none.

### 1229

Status:
holds.
Met:
reader's observation;
`MAX_REPEATED_CHARS` and `collapseRepeatedChars` still carry the wrong threshold text.
Lost:
nothing a user meets directly;
comments misstate the code.
Overtaken:
no.
Duplicate:
none.

### 1231

Status:
no longer holds.
Ended by:
commit `aac41d93b6` throws `SessionNotFoundError` instead of printing through `console.error`.
Met:
reader's observation;
the site no longer exists.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1242

Status:
holds.
Met:
reader's observation;
`vmsync/config.ts` still carries its own `stripJsoncComments` and `JSON.parse`.
Lost:
work,
two JSONC parsers can drift.
Overtaken:
no.
Duplicate:
none.

### 1249

Status:
holds.
Met:
reader's observation;
`vmsync/boot.ts` and `terminal-exec/desktop-entry-types.ts` still use single-letter names.
Lost:
nothing a user meets directly;
naming debt stays.
Overtaken:
no.
Duplicate:
none.

### 1260

Status:
holds.
Met:
reader's observation with a node probe;
`bash-limit/src/main.rs` still names `node:io`.
Lost:
nothing a user meets directly;
a teaching comment maps to a nonexistent module.
Overtaken:
no.
Duplicate:
none.

### 1262

Status:
no longer holds.
Ended by:
commit `ef721a5cd3` added the missing-`.slice` test in `tests/validation.rs`.
Met:
reader's observation,
the uncovered branch.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1265

Status:
holds.
Met:
reader's observation;
`storeObject` still stores the PUT body under the oid without hashing it.
Lost:
a wrong result a user meets,
arbitrary bytes can replace content under an existing oid.
Overtaken:
no.
Duplicate:
none.

### 1266

Status:
holds.
Met:
reader's observation;
`config/oxlint/src/index.ts` still builds jsPlugins paths with `URL.pathname`.
Lost:
a wrong result a user meets,
plugin paths fail on encoded or Windows paths.
Overtaken:
no.
Duplicate:
none.

### 1267

Status:
holds.
Met:
reader's observation;
`miseFileDeclaresBuild` still matches literal `[tasks.build]` header lines.
Lost:
a wrong result a user meets,
an unbuilt tarball can reach the registry.
Overtaken:
no.
Duplicate:
none.

### 1274

Status:
holds.
Met:
reader's observation;
`package.json` still lists `pnp.example.tsconfig.json`,
which is absent.
Lost:
nothing a user meets directly;
the published manifest promises a missing file.
Overtaken:
no.
Duplicate:
none.

### 1278

Status:
no longer holds.
Ended by:
commit `f3793e44f9` records the divergence in `strip.ts` and adds a closed-parent test.
Met:
reader's observation;
the parity claim now names the rules both models implement.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1279

Status:
no longer holds.
Ended by:
commit `b527e9c18a` makes both app main processes call `writeJsonFileAtomically`.
Met:
reader's observation;
no hand-rolled temp-write-rename remains.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1286

Status:
no longer holds.
Ended by:
commits `48eacd74a8`,
`e385bce28e` and `9b6f8ed1e0` add `//region` markers and guards.
Met:
reader's observation;
the three packages now carry markers.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1299

Status:
holds.
Met:
reader's observation;
`hall-monitor/daemon/README.md` still names `Bun.spawn` and `INTERVAL_MS`.
Lost:
a wrong result a user meets,
a reader cannot find what to edit.
Overtaken:
no.
Duplicate:
none.

### 1300

Status:
holds.
Met:
reader's observation;
the README still breaks `llama.cpp` across a hard wrap.
Lost:
nothing a user meets directly;
the rendered name reads as two words.
Overtaken:
no.
Duplicate:
none.

### 1301

Status:
holds.
Met:
reader's observation;
`blackdetect.ts` still carries `@mutates jpegBuf`.
Lost:
nothing a user meets directly;
the contract claims a mutation that does not occur.
Overtaken:
no.
Duplicate:
none.

### 1302

Status:
holds.
Met:
reader's observation;
`index.ts` still calls the wrapper an async IIFE and misstates the `--bytecode` restriction.
Lost:
nothing a user meets directly;
the comment misleads the next reader.
Overtaken:
no.
Duplicate:
none.

### 1305

Status:
no longer holds.
Ended by:
commit `b2d9898ae9` adds `force: false` and test `94d47e9ec0` pins the rejection.
Met:
a real run,
a node `fs.cp` probe observed the overwrite.
Lost:
nothing now;
the backup rejects an existing destination.
Overtaken:
no.
Duplicate:
none.

### 1310

Status:
no longer holds.
Ended by:
commit `019e793882` adds vm-builder tests,
and both packages now have `test:unit` tasks and test files.
Met:
reader's observation,
the zero test file count.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1313

Status:
holds.
Met:
reader's observation;
the `assertOutcome` example still passes `stdout` where `ToolResult` declares `output`.
Lost:
a wrong result a user meets,
the documented call does not type-check.
Overtaken:
no.
Duplicate:
none.

### 1319

Status:
no longer holds.
Ended by:
commit `6456cf24ba` drops the `main()` wrapper;
`verify.ts` has no `main` function.
Met:
reader's observation;
the wrapper is gone.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1323

Status:
holds.
Met:
reader's observation;
`node.ts` still sets a frame's `frameId` to itself while the README states the opposite.
Lost:
a wrong result a user meets,
frame linkage is wrong or the README is wrong.
Overtaken:
no.
Duplicate:
none.

### 1327

Status:
holds.
Met:
reader's observation;
the Figma README examples still pass positional arguments and await the synchronous `serializePenpotZip`.
Lost:
a wrong result a user meets,
pasted examples do not compile.
Overtaken:
no.
Duplicate:
none.

### 1328

Status:
holds.
Met:
reader's observation;
`package/figma/to-penpot/README.md` still contains an HTML `<table>`.
Lost:
nothing a user meets directly;
Markdown rule MD5 is violated.
Overtaken:
no.
Duplicate:
none.

### 1329

Status:
holds.
Met:
reader's observation;
the Figma docs still break tokens and URLs across lines.
Lost:
nothing a user meets directly;
rendered text changes meaning.
Overtaken:
no.
Duplicate:
none.

### 1332

Status:
no longer holds.
Ended by:
commit `512bd213b7` computes the Windows package path from the one POSIX name,
and commit `642b6d72cb` deleted the bundled-entry marker with the TypeScript wrapper.
Met:
reader's observation;
no hand-written Windows marker pair remains.
Lost:
nothing now.
Overtaken:
the wrapper's TypeScript entry and its `git` bin deletion came with that change;
the crate split also moved the wrapper's source files.
Duplicate:
none.

### 1333

Status:
holds.
Met:
reader's observation;
no test calls the Windows,
macOS and default branches of `commonGitPathsForPlatform`.
Lost:
nothing a user meets directly;
a regression can pass the suite.
Overtaken:
no.
Duplicate:
none.

### 1336

Status:
holds.
Met:
reader's observation;
the environment lookups still read exact key spellings.
Lost:
a wrong result a user meets,
a copied Windows environment can select no Git or the wrong one.
Overtaken:
no.
Duplicate:
none.

### 1350

Status:
holds.
Met:
reader's observation with an IHDR probe;
`package/ide/app/design/README.md` still says scale 1 frames are 1400 by 1000 without qualifying the narrow frames.
Lost:
nothing a user meets directly;
the record contradicts its narrow frames.
Overtaken:
no.
Duplicate:
none.

### 1351

Status:
holds.
Met:
reader's observation;
the design README still uses `above` and `below` pointers.
Lost:
nothing a user meets directly;
pointers break on reorder.
Overtaken:
no.
Duplicate:
1449 and 1377 are the same WR5 class in other documents.

### 1352

Status:
no longer holds.
Ended by:
commit `12d9b45800` extracts `package/ide/app/design/capture-shared.ts`,
imported by both scripts.
Met:
reader's observation;
the duplication is gone.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1353

Status:
no longer holds.
Ended by:
commit `450f8d08be` awaits the readiness probe and reports the socket failure;
no `.then` remains in the design scripts.
Met:
reader's observation;
the promise chain is gone.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1355

Status:
no longer holds.
Ended by:
commit `cd1ea5b732` awaits the timeouts and shares one session end;
no `.then` or `.catch` remains under `package/ide/app/bin`.
Met:
reader's observation;
the chains are gone.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1362

Status:
holds.
Met:
reader's observation;
the README still claims a warning background override that `Islands_Black.xml` does not define.
Lost:
nothing a user meets directly;
the README describes a mechanism the scheme lacks.
Overtaken:
no.
Duplicate:
none.

### 1363

Status:
no longer holds.
Ended by:
commit `13e537602a` writes `000000` as six hex digits and the README states the deliberate invisibility.
Met:
reader's observation;
the literal format is uniform and documented.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1367

Status:
no longer holds.
Ended by:
commit `137d93bb78` gives the evdev watcher a rescan and closes a device whose read failed.
Met:
reader's observation;
the monitor now recovers.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1374

Status:
holds.
Met:
reader's observation;
the KWin script's `BROWSERS` and `launch.ts`'s `NEW_WINDOW_OVERRIDES` remain separate hand-maintained lists.
Lost:
a wrong result a user meets,
some browser classes get the remap without the launch override.
Overtaken:
no.
Duplicate:
none.

### 1375

Status:
no longer holds.
Ended by:
commit `8ffe166f9a` quotes the binary path for the desktop entry and the shell;
the install code lives in `src/install.ts` with tests.
Met:
reader's observation;
the raw interpolation is gone.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1377

Status:
holds.
Met:
reader's observation;
`aquascope-decoder.html` still has two `below` pointers.
Lost:
nothing a user meets directly;
forward references stay fragile.
Overtaken:
no.
Duplicate:
1351 and 1449 are the same WR5 class in other documents.

### 1378

Status:
holds.
Met:
reader's observation;
the `Use` list markers still use one space.
Lost:
nothing a user meets directly;
items misalign against MD2.
Overtaken:
no.
Duplicate:
none.

### 1386

Status:
holds.
Met:
reader's observation;
the stdio README and TSDoc examples still teach `v.strictObject`.
Lost:
a wrong result a user meets,
copied schemas let undeclared keys pass.
Overtaken:
no.
Duplicate:
none.

### 1389

Status:
holds.
Met:
reader's observation;
`server-types.ts` still says both cache hints where three exist.
Lost:
nothing a user meets directly;
the TSDoc omits one field.
Overtaken:
no.
Duplicate:
none.

### 1396

Status:
no longer holds.
Ended by:
commit `5d5e1ecf20` special-cases negative zero in float and number encoding.
Met:
a real run,
a node probe emitted `0.0` before the fix.
Lost:
nothing now;
the sign is kept.
Overtaken:
no.
Duplicate:
none.

### 1400

Status:
no longer holds.
Ended by:
commit `f58ba3a6cf` holds the page lifecycle hooks only while records wait and removes them through `removeEventListener`.
Met:
reader's observation;
the leak is gone.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1408

Status:
holds.
Met:
a real run,
a node round-trip probe showed `get('')` returning `ABSENT` and `delete('')` leaving the entry.
Lost:
a wrong result a user meets,
empty-key values are unreachable and undeletable.
Overtaken:
no.
Duplicate:
1412 cites this empty-key divergence as its evidence.

### 1409

Status:
no longer holds.
Ended by:
commit `7553dd97e2` validates array segments with `isArrayIndex` in `edit-navigate.ts`.
Met:
a real run,
a node probe showed negative and fractional reads resolving.
Lost:
nothing now;
read and write address the same paths.
Overtaken:
no.
Duplicate:
none.

### 1412

Status:
holds.
Met:
reader's observation;
the arrangement is now stated at the declarations,
but the sync and async stores still hash empty keys differently.
Lost:
work,
the twins still diverge on empty keys.
Overtaken:
no.
Duplicate:
1408 records the empty-key divergence.

### 1419

Status:
holds.
Met:
reader's observation,
the ten normalised copies of `fuzz-budget.ts` remain.
Lost:
nothing a user meets directly;
the run-budget policy is decided in ten places.
Overtaken:
no.
Duplicate:
none.

### 1420

Status:
holds.
Met:
reader's observation;
most listed callbacks and nested functions still omit return types,
though the matrix package was fixed.
Lost:
nothing a user meets directly;
annotation debt stays.
Overtaken:
no.
Duplicate:
none.

### 1421

Status:
holds.
Met:
reader's observation;
the fs-id loops were rewritten,
but the matcher-fork and crc32 loops still have no justification comment.
Lost:
nothing a user meets directly;
style debt stays.
Overtaken:
no.
Duplicate:
1191 is the same loop-shape class in other packages.

### 1428

Status:
holds.
Met:
reader's observation;
the TSDoc examples in `cache-workload.ts` and `coverage-driver.ts` still call object-parameter functions positionally.
Lost:
a wrong result a user meets,
the examples do not compile.
Overtaken:
no.
Duplicate:
none.

### 1429

Status:
holds.
Met:
reader's observation;
`parse.ts` still ends the TSDoc with the orphan fragment `on catalog maps`.
Lost:
nothing a user meets directly;
generated docs carry a broken sentence.
Overtaken:
no.
Duplicate:
none.

### 1430

Status:
holds.
Met:
reader's observation;
the `declarationArb` TSDoc still promises an optional semicolon the generator never omits.
Lost:
nothing a user meets directly;
the fuzz corpus claim is wrong.
Overtaken:
no.
Duplicate:
none.

### 1433

Status:
holds.
Met:
reader's observation;
only the css-edit fuzz copy validates the mode,
while nine copies still treat any mode as `check`.
Lost:
a wrong result a user meets,
a mistyped mode runs the check path.
Overtaken:
no.
Duplicate:
none.

### 1434

Status:
holds.
Met:
a real run,
the retained archive relist of Depot run `8nntjcgx9b` found no physical shard files.
Lost:
nothing a user meets;
the physical shard evidence is missing from the audit archive.
Overtaken:
no.
Duplicate:
none.

### 1441

Status:
holds.
Met:
reader's observation;
`support.js` still fetches React,
react-dom and Babel from unpkg,
and 85 candidate pages load Google Fonts.
Lost:
a wrong result a user meets,
candidate pages do not render offline.
Overtaken:
no.
Duplicate:
none.

### 1443

Status:
holds.
Met:
reader's observation;
`candidates.md`,
`review-notes.md` and `device-metrics.md` still contain HTML tables.
Lost:
nothing a user meets directly;
Markdown rule MD5 is violated.
Overtaken:
no.
Duplicate:
none.

### 1444

Status:
holds.
Met:
reader's observation;
standalone bold titles and bold-label bullets remain across the design docs.
Lost:
nothing a user meets directly;
the rendered heading outline is wrong.
Overtaken:
no.
Duplicate:
none.

### 1445

Status:
holds.
Met:
reader's observation;
the D123,
D124 and D125 headings still follow list items with no blank line.
Lost:
nothing a user meets directly;
the headings render inside list items.
Overtaken:
no.
Duplicate:
none.

### 1447

Status:
holds.
Met:
reader's observation;
the italics are gone,
but ALL CAPS status words such as `CHOSEN` and `SCANNING` remain in candidate captions.
Lost:
nothing a user meets directly;
emphasis still uses a banned channel.
Overtaken:
no.
Duplicate:
none.

### 1448

Status:
holds.
Met:
reader's observation;
`review-notes.md` still uses asterisk bullets.
Lost:
nothing a user meets directly;
the bullet style is mixed.
Overtaken:
no.
Duplicate:
none.

### 1449

Status:
holds.
Met:
reader's observation;
the design docs still contain `above` and `below` pointers.
Lost:
nothing a user meets directly;
pointers break on reorder.
Overtaken:
no.
Duplicate:
1351 and 1377 are the same WR5 class in other documents.

### 1461

Status:
holds.
Met:
reader's observation;
`probe.rs`,
`zoom.rs` and `buckets.rs` still each implement the frontier-zoom selection.
Lost:
nothing a user meets directly;
bench results can diverge from playback.
Overtaken:
no.
Duplicate:
none.

### 1464

Status:
holds.
Met:
reader's observation;
`flac-bones.mjs` and `bones.rs` still both implement the FLAC bones walk with no stated arrangement.
Note added 2026-12-16:
`flac-bones.mjs` was retired on 2026-12-16 (last commit `fb8ed52a047`),
and the bench's `--bones` mode now runs the shared `truepeak_core::flac_bones_profile` walk.
Lost:
nothing a user meets directly;
offline and runtime profiles can diverge.
Overtaken:
no.
Duplicate:
none.

### 1470

Status:
holds.
Met:
reader's observation;
the `foreign-borrowed` README and TSDoc examples still reference undeclared names and an unused import.
Lost:
a wrong result a user meets,
pasted examples do not compile.
Overtaken:
no.
Duplicate:
none.

### 1472

Status:
no longer holds.
Ended by:
the present `package/ownership-marker/foreign-borrowed/README.md` has no line over 120 characters.
Met:
reader's observation with an `awk` probe.
Lost:
nothing now.
Overtaken:
no.
Duplicate:
none.

### 1473

Status:
holds.
Met:
reader's observation;
`foreign-borrowed` still has no test file and no test task.
Lost:
nothing a user meets directly;
the type contracts are unasserted.
Overtaken:
no.
Duplicate:
none.
