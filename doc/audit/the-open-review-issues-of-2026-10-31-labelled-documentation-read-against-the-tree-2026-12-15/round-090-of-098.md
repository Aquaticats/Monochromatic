# Round 090 of 098 documentation issues, read against the tree

This file reads the 20 unread `documentation` issues of round 090 of 098 against `origin/main` at commit `0f342f5639`,
and gives each a verdict,
its evidence,
whether a real run met its state,
and what is lost while it stays open.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
nobody has checked it,
and the coordinating session decides what to do with it.
All verdicts rest on `git show origin/main:` reads of the named files;
checks ran with `git grep`,
`git show`,
`git log`,
and an inline Python rescan of the height and pointer classes.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 5868

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/terminal-title/src/title-resolution.ts:68` still reads
"@returns string field value or undefined",
while line 84 declares `): string | typeof TOOL_TITLE_FIELD_MISSING {` and line 91 returns `TOOL_TITLE_FIELD_MISSING`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer who follows the TSDoc writes an undefined check that never matches the returned sentinel.

### Issue 5869

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/bench/min2syncloader.qml:1` still reads "the inner ListView is wrapped in an async Loader",
and line 25 sets `asynchronous: false`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who runs the bench from its header believes the async arm ran and inverts the pair's conclusion.

### Issue 5870

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/Cargo.toml:26` still reads
"# same 1.0.176 the cxx-qt workspace uses so the generated bridge stays compatible.",
while line 52 sets `cxx = ">=1.0.206"` and `Cargo.lock:196` resolves `version = "1.0.206"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer who trusts the pinning rationale during an upgrade reintroduces a pin the catalog removed.

### Issue 5871

Verdict:
`holds`.
Evidence:
`package/search-fetch/pi-plugin/package.json:3` still reads
"Exa-first search and Linkup-first fetch extension for pi with global host blocklist enforcement",
and lines 30 and 31 still list the keywords `"exa"` and `"linkup"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader discovering the package must open its README to find which provider actually runs first.

### Issue 5877

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/hook-type/src/tool-inputs-union.ts:35` still carries the
`/* oxlint-disable no-restricted-syntax/no-optional-escape -- ... */` directive,
and `git grep` of `doc/` for `NoToolInput` and `tool-inputs-union` returns no match.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The inline comment already states the rationale and the rule asks only for a missing documentation record.

### Issue 5878

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/prompt-time/src/index.ts:9`,
`session-start-housekeeping/src/index.ts:8`,
and `terminal-title/src/index.ts:10` still read
"This file exists so the standard tsdown build produces an installable plugin",
and `package/claude-code-plugin/README.md:301` still reads
"- Each plugin's standard tsdown build produces a self-contained bundle with";
`stop-reminder/src/index.ts` now says "Rolldown packages it" instead.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A contributor named at tsdown must search the tree for the rolldown config that now builds the bundle.

### Issue 5879

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/research-agent/README.md:15` still lists
"- Inheriting the parent session's model instead of defaulting to Haiku",
while `agents/research.md:39` pins `model: sonnet` and `TROUBLESHOOTING.md:68` reads "** Sonnet (not Haiku)."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user who chooses the agent for its documented inheritance gets a pinned Sonnet run instead.

### Issue 5881

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/README.md:71` still reads
"The CLI (`src/cli.ts`) runs from raw TypeScript source via Bun and does not need building.",
while `package/claude-code-plugin/claude-spawn/src/cli.ts:1` reads `#!/usr/bin/env node`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A user debugging invocation searches for a Bun runtime dependency that the CLI does not have.

### Issue 5882

Verdict:
`holds`.
Evidence:
`.claude-plugin/marketplace.json:39` still reads
"Blocks general-purpose Agent calls (redirecting to spawn-claude) and Agent resume calls (preventing polling loops).",
and `package/claude-code-plugin/guardrail/package.json:4` repeats that text,
while `guardrail/README.md:21` reads "General-purpose Agent calls are no longer blocked here."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An installer who trusts the catalog description expects a ban that the installed plugin no longer applies.

### Issue 5884

Verdict:
`holds`.
Evidence:
15 of the 17 cited sites are gone;
two remain at `package/claude-code-plugin/source/src/runtime/handler-runtime.ts:78` and `:101`,
each carrying an inline justification (`trusted JSON contract from Claude Code hook system` and
`trusted JSON written by this package's own hooks and CLI`) with no `.md` doc that cites the rule and site.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rule asks for a documentation record while the inline comments already state why each suppression exists.

### Issue 5889

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/cost-dismissal/log-lock.ts:294` still reads
"Takes wait out a live holder and reclaim a lock abandoned past its staleness",
followed by the continuation of that broken sentence on line 295.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The sentence is garbled wording that the function's code and remaining doc still make readable.

### Issue 5894

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/stop-reminder/decision.ts:99`,
`:101`,
and `:103` document only `event`,
`forcedContinuationAllowed`,
and `questionAlreadyAsked`,
while lines 125 to 128 declare `situation`,
`notice`,
`transcriptLines`,
and `previousReminders` with no `@param` entry.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must inspect the implementation to learn what those four parameters control.

### Issue 5896

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/statusline/README.md:194` still reads "Haiku) is shown after the activity word.",
while `src/render.ts:177` composes
`[modelSegment, contextSegment, rateSegment, activityWord]` and the README examples show the model first.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must check the examples or the render code to learn the real segment order.

### Issue 5900

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/statusline/README.md:16` reads `**Normal usage** (rate limits comfortable):`,
line 103 reads `- **Phase-implying**:`,
and line 216 reads `- **low**:`,
all bold labels where rule `MD6` asks for headings plus prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The labels stay readable as written and mislead nobody about the statusline.

### Issue 5902

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/statusline/src/statusline.ts:27` still reads
"// oxlint-disable-next-line typescript/no-unsafe-type-assertion -- trusted JSON from Claude Code statusline dispatch.",
and `git grep` of Markdown files for `parseStatuslineInput` returns no match.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rule asks for a documentation record while the inline comment already gives the rationale.

### Issue 5904

Verdict:
`holds`.
Evidence:
`package/config/cosign/README.md:13` and `:14` still list a `.gitignore` file with
"prevents private key from being committed",
while `git ls-tree origin/main -- package/config/cosign/` holds no
`.gitignore` and the only ignore rule is `.gitignore:12`,
which reads `cosign.key`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README names a file that is not there,
and a reader copying the package loses the documented protection.

### Issue 5909

Verdict:
`no longer holds`.
Evidence:
commit `cd379437d89a440a73afc6c494056361aa2fdc33` ("fix(config-rolldown):
name rolldown,
not the retired tsdown,
in the target runtime type and errors") renamed the type,
and `package/config/rolldown/src/browserslist-targets.ts:55` now reads
`export type TargetRuntime = 'browser' | 'node';` with no `tsdown` match left in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stale type name and error text pointed a failing build at a retired bundler instead of rolldown.

### Issue 5912

Verdict:
`holds`.
Evidence:
the same ten vet reports still hold 64 spaced ` -- ` prose lines with the same per-file counts,
for example `doc/decision/ios-iphone-x-vet-report/vet-framework7.md:61` reads
"and the symphonia+cpal audio core -- rests on the Capacitor substrate via its CAPPlugin bridge,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old-style punctuation is a formatting rule breach that leaves the prose's meaning intact.

### Issue 5913

Verdict:
`holds`.
Evidence:
the cited files still carry prose lines at or over 120 characters outside fences,
for example `doc/decision/ci-caching.md:149` and `doc/decision/logger-fuzzing.md:24`
(`The June contracts that the shipped code reversed are listed under "Superseded decisions" so the history stays readable.`);
earlier commits `e4bb94b238` and `8d49befd87` shifted lines,
not the state.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Long lines are a formatting rule breach that wraps in the reader's editor and misleads nobody.

### Issue 5914

Verdict:
`holds`.
Evidence:
the cited docs still point by relative position,
for example `doc/decision/depot-ci-adoption.md:9` reads "the body below is kept unchanged as the historical record."
and `doc/decision/vector-design.md:186` reads "Excluded categorically by user preference (above).";
the example lines still stand in the 43 files.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must scan the document to find which block or heading the pointer means.
