# Round 096 of 098 documentation issues against `origin/main`

This file reads the twenty open `documentation` review issues
`6164, 6168, 6172, 6173, 6174, 6175, 6176, 6177, 6178, 6179, 6180, 6181, 6182, 6193, 6195, 6196, 6198, 6199, 6200 and 6202`
against the tree at `origin/main` (`0f342f5639`) on 2026-12-15,
and gives each a verdict,
its evidence,
whether a real run met the state,
and what is lost while it stays.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Each issue was read from `issue-texts/round-096-of-098.md`,
which lists no comments for any of them,
so GitHub was asked nothing.
Every `holds` verdict was read from the named path at `origin/main` at the line quoted here.

## Counts

- `holds`: 20.
- `no longer holds`: 0.
- `cannot tell`: 0.

## Entries

### Issue 6164

Verdict:
`holds`.
Evidence:
`doc/audit/glm-4-7-flash-across-every-stage.md:39` reads `READ,`,
line 40 reads `NOT ONLY COUNTED.`,
line 82 reads `## Where it IS worst`,
line 84 reads `TRANSLATE SHIP RATE,`,
line 92 reads `STRUCTURALLY INVALID TRANSLATIONS:`,
line 97 reads `FAILING TO REPAIR ITS OWN INVALID TRANSLATION:`,
line 102 reads `LANE CONTEST:`,
and line 111 reads `A MID-FLIGHT READING OF 50 PERCENT ON THIS STAGE WAS WRONG.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding is ALL-CAPS emphasis under rule `WR3` in an audit record,
and no reader is misled by it.

### Issue 6168

Verdict:
`holds`.
Evidence:
`package/i18n-compose/core/src/locale/en/types.ts:62` reads:
`unions; missing entries fail at compile time via satisfies.`,
line 73 reads `readonly labels: Readonly<Record<Label, string>>;`,
and `git grep satisfies origin/main -- package/i18n-compose/core/src` matches only that sentence,
never an expression.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The enforcement the sentence promises is real through the `Record` field types,
so nobody gets a wrong result,
but a reader who wants to see the named `satisfies` mechanism must search the package and find none.

### Issue 6172

Verdict:
`holds`.
Evidence:
`doc/decision/accumulation-generation-restart.md:13` reads `RESTATED BY THE OWNER ON 2026-08-19,`,
and line 89 reads `Only a change that alters what a pass WRITES.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding is ALL-CAPS emphasis under rule `WR3` in a decision record,
and the meaning of both sentences survives intact.

### Issue 6173

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-build-override-opt-level.md:13` cites `package/forbidden-strings/cli/build.rs:89`,
while `package/forbidden-strings/cli/build.rs:33` is `use forbidden_regex::RegexSet;`,
line 109 is `let set = RegexSet::new(&patterns)`,
and line 89 is a `println!` rerun line inside `main`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The path exists and the dependency is used in the file,
so the reader must search `build.rs` for the import and the `RegexSet::new` call instead of landing on them.

### Issue 6174

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/clippy-toml-unstable-note.md:770` reads `The filing artifact below is fileable,`,
and the whole 839-line file holds no occurrence of poster,
vouch,
blocklist or trust,
so no dated trust-system search stands beside the fileable mark,
while `.agents/skills/troubleshooting-doc/SKILL.md:464-470` still requires that search and line 460 still requires the poster-risk sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Whoever takes the fileable draft upstream must still run and record the trust or blocklist search the skill requires before filing,
so a required step waits to be repeated.

### Issue 6175

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cloudflare-mirror-evaluation.md:28` ends the Outcome paragraph with:
`No combination of free Cloudflare plan`,
a blank line follows,
and line 30 reads:
`- DNS-at-Njalla + diversification-only goal works without significant off-label use of the Cloudflare-for-SaaS product.`,
so the bullet still asserts that the combination works.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The bullet asserts the opposite of the record's finding that the path is unavailable without off-label use,
so a reader who follows the document takes away a wrong conclusion.

### Issue 6176

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/coolify-librechat-meilisearch-database-version-mismatch.md:176` reads:
`and OpenSearch downtime in proportion to the stored conversation and message data.`,
the sole occurrence of OpenSearch in the file,
in a tradeoff whose stack is Meilisearch,
MongoDB,
the RAG API and pgvector.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader weighing the reindex path is told that a component absent from the stack will suffer downtime,
a false cost that can change the choice.

### Issue 6177

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-servers-for-the-confined-ide.md:21-22` reads:
`The mise source was not read, so the explanation of each probe below is the observed behavior only.`,
lines 78-80 still say the appearance of the trust records was not determined,
and line 85 still says `whether config ls or bin-paths do the same was not determined.`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cause of the trust records and the two command-behaviour questions stay open,
so a reader who needs the answer must read and search the mise source themselves.

### Issue 6178

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-inline-task-import-collision.md:50` opens `## Verification`,
line 58 states `The task must pass argument parsing,` with no recorded run,
exit status or output,
line 61 ends `A GUI fixture should then confirm its control socket and hosted client start normally.`,
and the file names no mise,
Node or catalog version and holds no filing decision.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
No run is recorded and the working and failing catalogs are absent,
so a reader checking the fix must run and record the verification themselves.

### Issue 6179

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/napi-loader-bundled-out-of-package.md:173` names:
`package/config/rolldown/src/index.node.ts` with no line number,
line 182 names `package/config/rolldown/src/package-externals.ts` with none either,
line 201 prints `return !alwaysBundle.some(/* ... */);`,
while `package/config/rolldown/src/index.node.ts:53` holds `NODE_ALWAYS_BUNDLE`.
`package/config/rolldown/src/package-externals.ts:220` holds the named `matchesName` callback.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The two source claims carry no line number beside the rest of the record's citations,
so a reader must search both files for the quoted arrays and filter.

### Issue 6180

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nested-wayland-headless-gpu-choice.md:99` opens `Versions:`,
lines 100-102 list `Mesa 26.2.4`,
`Smithay 0.7.0` and `slint-viewer` 1.18.1,
and line 103 names `monochromatic-nested-wayland-session` on branch `feat/nws-headless-gpu` with no commit anywhere in the file,
while `package/nested-wayland-session/cli/Cargo.toml:3` declares `version = "0.6.3"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot rebuild the measured binary from a branch name alone,
so they must search the repository history for the commit the measurements came from.

### Issue 6181

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/netavark-masquerade-mask-exempt-mark.md:66` reads:
`// package/wg/cli-quicker-exempt/src/bpf.rs:110-116 (instruction builder)`,
but `package/wg/cli-quicker-exempt/src/bpf.rs` now holds 41 lines and no `mark_program`,
whose instruction block sits at `package/wg/cli-quicker-exempt/src/bpf_mark_program.rs:95-101`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited path exists yet has no line 110 and the builder moved to a sibling module,
so a reader must search the tree for the quoted instruction sequence.

### Issue 6182

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/node-fs-writefile-readonly-effects.md:13-14` names the v26.5.0 `internal/fs/promises` module and gives only its digest,
lines 16-32 make the six claims about the VFS branch,
`writeFileHandle`,
iterables,
the `Uint8Array` views and the `fsCall` delegation with no line number or excerpt,
and a grep for line references in the 136-line file finds none.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The claims carry a file-wide digest instead of locations,
so a reader who wants to check any of the six must locate them in the module themselves.

### Issue 6193

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-avif-refusal-and-the-size-cap-that-was-ours.md:38` reads `WORTH KEEPING AS A METHOD NOTE.`,
line 65 reads `WHAT STILL READS THEM.`,
line 94 reads `FOUR TIMES`,
line 97 reads `OUR GUARD REFUSING`,
line 122 reads `DOUBLE`,
line 152 reads `THAT ORDERING MATTERS.`,
and line 175 reads `FOR REASONS OF SIZE`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding is ALL-CAPS emphasis under rule `WR3` in an audit record,
and the facts on those lines read the same without it.

### Issue 6195

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/statusline/README.md:87` reads:
`10. Falls back to "Thinking" when the session has never produced a gerund or the transcript is unavailable`,
and line 188 reads `the fallback "Thinking" is shown.`,
while `package/claude-code-plugin/statusline/src/render.ts:101` returns the remembered word,
line 116 `joinStatuslineSegments` drops empty segments,
and no source file in `src` holds a `Thinking` literal.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user who reads the README expects the word `Thinking` on an empty session,
and the statusline renders with no activity word at all.

### Issue 6196

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/statusline/README.md:357` reads:
`"command": "node /path/to/packages/claude-code-plugin/statusline/dist/final/node/statusline.mjs"`,
while the checkout's directory is `package/claude-code-plugin/statusline`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user who copies the snippet and substitutes the prefix runs a path that is not there.

### Issue 6198

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/core-rust/README.md:39-48` lists nine supply-chain settings and ends at:
`and trustPolicyIgnoreAfter.` with no `catalogPrune`,
while `package/dependency-catalog/core-rust/src/parse-settings.ts:254` reads `catalogPrune`,
`src/parse.ts:39` accepts it in `TOP_LEVEL_KEYS`,
and `src/parse.unit.test.ts:144` exercises `catalogPrune = true`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A contributor who reads only the README is not told the file may set `catalogPrune`,
so they must search the parser for the full list.

### Issue 6199

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-android-runtime.md:61-64` reads:
`OkHttp 5. x is still alpha (5.0.0-alpha. 16)`,
and reasons that Retrofit 3 defaults to the 4.12.0 stable line,
while the sibling `vet-okhttp.md:11` of the same date names `5.3.2 (2025-11-18)` as the latest stable release,
and the audit names no source for the alpha claim.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record states a version fact its sibling report contradicts and reasons the Retrofit pin from it,
so a reader deciding on the library gets the wrong version picture.

### Issue 6200

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-ktor.md:71` reads `3.5.0 (2026-05-14).`,
line 338 of the same file reads `3.5.0 (2026-05-18),`,
and `vet-jetpack-compose.md:259` repeats `Ktor 3.5.0 (2026-05-18).`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record carries two contradictory dates for one release,
so one statement is factually wrong and a reader quoting the record states a wrong date.

### Issue 6202

Verdict:
`holds`.
Evidence:
`doc/audit/every-volume-guard-is-blind-to-one-model.md:200` reads `A SECOND GAP WAS FOUND WHILE FIXING THIS ONE,`,
and line 290 reads `THE BASELINE IS EXACTLY ZERO,`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The finding is ALL-CAPS emphasis under rule `WR3` in an audit record,
and the two lines carry the same claim in sentence case.
