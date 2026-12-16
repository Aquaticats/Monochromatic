# Round 051 of 098 documentation issues with verdicts and classes

This file records a documentation-only reading of the open review issues of round 051 of 098 against today's tree,
one entry per issue with its verdict,
evidence,
whether a real run met the state,
and what is lost while it stays.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4080

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-max-tokens-tool-json.md:40` still cites `hyper-catalog.ts:214-243`,
while the measured bound is at `package/translation-repair/shared-contract/src/hyper-catalog.ts:172`
(`const MEASURED_ANSWER_BOUND = 32_000;`) and `answerCeilingFor` is at `:190`.
The issue's `:214-243` range sits past the 204-line file.
`doc/troubleshooting/charm-hyper-max-tokens-tool-json.md:92` cites `anthropic-completion.ts:280-324`
for the stop reason,
which is read at `package/translation-repair/provider/src/anthropic-completion.ts:629`;
line 93 cites lines 543-580 for the return now at `:673-680`.
Line 113 cites `chat-json-outcome.ts:93-102` for `stoppedNote`,
which is at `package/translation-repair/provider/src/chat-json-outcome.ts:182-193`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the citations lands on unrelated code or past the end of the file instead of the quoted functions.

### Issue 4081

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-model-capability-drift.md:38` still cites
`hyper-catalog.ts:155-202` for the 2026-08-30 excerpt,
while `HYPER_MODELS` is now `servedRecord({` at `hyper-catalog.ts:145`
and lines 155-162 are the `toRow` return object;
the quoted `'minimax-m3'` literal has no live counterpart,
and the note at lines 40-42 covers only the `HYPER_ONLY` rename.
Line 65 still cites `package/translation-repair/provider/src/hyper-client.ts:271-279`,
which holds `const limiterFor` and `const pace = createRequestPace({`;
`function servedIdFor(` is at `:204` and throws `ModelNotServedError` at `:213`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Both cited ranges hold real code with no contradictory fact,
and a reader must search for the derive call and `servedIdFor`.

### Issue 4082

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-openai-response-format-ignored.md:41` cites
`hyper-catalog.ts:21-25` while the quoted module note begins at `hyper-catalog.ts:25`;
line 51 cites `:35-42` while `export const HYPER_MESSAGES_URL` is at `:47`;
line 113 cites `:138-148` while the conformance record is at `:136`.
Lines 87 and 91 name `~/temp/agent/probe-hyper-kimi-candidate-i-json-schema-20260831.mjs`
and its `summary.json`,
both absent when checked,
and line 103 runs the missing script.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The run recipe names a script that is not there,
so a reader cannot run the reproduction or check its recorded digest.

### Issue 4083

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-qwen-forced-tool-json-unparseable.md:71` cites
`anthropic-completion.ts:271-278` for `push(stringField({` with `name: 'partial_json'`,
while lines 326-334 of `package/translation-repair/provider/src/anthropic-completion.ts`
append through `answerFragmentOf({ delta, kind, field: 'partial_json' },)`.
Line 84 cites `:554-580` for a return now at `:673-680`.
Line 100 cites `chat-json-outcome.ts:197-227` for `parseModelJson`,
which has no occurrence there;
the reader calls `parseAnswerJson` at `:335`,
and `parseModelJson` is at `package/translation-repair/provider-stream/src/model-content.ts:127`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the excerpts sees quoted code that is not there,
and the named helper lives in a different file.

### Issue 4084

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-token-count-evidence.md:149` reads
"Private control output is retained at `~/temp/agent/candidate-h-chatjson-max-tokens-control-20260831.log`."
That file was absent when checked on 2026-12-15,
and the section at lines 143-150 names no script or repository path for the `chatJson` control,
only the prototype commit and manifest digest at lines 141-142.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The only record of the three ceilings points at a path that is not there
and names no runnable script,
so the control cannot be opened or reproduced.

### Issue 4085

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-token-count-evidence.md:7` reads
"but its complete documentation bundle lists no tokenizer artifact endpoint and no token-count endpoint."
Line 61 reads "`/docs/llms-full.txt` contains no documented token-count route."
The record gives no saved copy,
byte count or SHA-256 for `https://hyper.charm.land/docs/llms-full.txt` at line 21;
the digests it quotes cover the 404 body at line 67 and tokenizer files at lines 78-93.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants to verify the central absence must refetch the live bundle
and cannot recover the text carried on the access date.

### Issue 4086

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/charm-hyper-token-count-evidence.md:1` still reads
`# Charm Hyper does not document model token-count endpoint`.
`.agents/skills/troubleshooting-doc/SKILL.md:100-104` asks a title to name the tool,
version,
surface trigger and failure mode,
while the body gives the access date at line 57 and the bundle route at line 21.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The heading departs from the title convention,
while the body states the surface and access date,
so no reader is misled.

### Issue 4087

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/chromium-tab-raster-scale.md:159` says `package/music-player/desktop-app/ui/app.slint` "expresses the dimensions directly in Slint logical pixels",
but that file is a 20-line re-export list with no pixel value.
Line 160 names `MainActivity.kt`,
whose only tab-related line is the comment at
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt:229`
about a thin Box underline.
The tab-shaped control is `package/music-player/desktop-app/ui/folders.slint:266`,
a plain 48px row with `spacing-horizontal: 8px` at line 246,
and no claimed corner or shoulder ratio appears.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader sent to the named files for the documented geometry finds neither it
nor the tab control it describes.

### Issue 4088

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/chromium-tab-raster-scale.md:113` still runs
`gh repo clone chromium/chromium /tmp/chromium-tabs -- --depth 1 --filter=blob:none --sparse`,
and lines 114-120 pass `/tmp/chromium-tabs/...` to `sparse-checkout` and `rg`.
`AGENTS.md:836` is rule `XTD`,
which reads at lines 837-839 "Never use `/tmp` for scratch,
fixtures,
or caches".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the command writes scratch to `/tmp` against rule `XTD`,
and the fixed path gives a second run an existing stale checkout instead of a fresh one.

### Issue 4089

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/chromium-tab-raster-scale.md:26` cites
`chrome/browser/ui/layout_constants.cc:102-117` above an excerpt at lines 29-39
printing five cases with no elision marker,
so the range excludes quoted cases and silently drops intervening ones.
`doc/troubleshooting/clack-note-nested-styletext-node-floor.md:83` cites
`packages/prompts/package.json:49-52` for an `"engines"` block quoted at lines 86-88,
while the citation range starts one line above that block.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows either range sees different lines or neighbours than the record prints,
so the citation cannot bound the excerpt.

### Issue 4090

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-background-shell-memory-pressure-reap.md` holds headings `## Symptom` at line 3,
`## Cause` at line 11,
`## Fix` at line 26,
`## Resizing a live zram device` at line 44 and `## Not reviewed` at line 63.
It has no `Verification`,
`What does not work` or `Upstream filing decision` section,
which `.agents/skills/troubleshooting-doc/SKILL.md:130`,
`:146` and `:160` require,
and its headings depart from `Root cause` and `Verified workarounds`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader seeking the verification harness,
rejected approaches or upstream six-constraint walk finds none
and must search or repeat the work.

### Issue 4091

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-foreground-sleep-block.md:5` reads "The block ships in Anthropic's signed binary,",
while the provenance check at lines 50-57 records only `sha256sum` output
and the release manifest's `"checksum"` and `"size"`,
with no signature,
signer identity or verification command.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told the binary is signed,
while the record establishes only that its bytes match the published manifest checksum.

### Issue 4092

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-mcp-protocol-negotiation.md:88-89` says an earlier reading
"concluded that" "Claude Code 2.1.233 probes `server/discover` first".
`doc/planning/mcp-stdio-2026-07-28-upgrade.md:86` now reads
"The scope was first chosen while Claude Code appeared to probe `server/discover` first.",
and line 87 adds "It does so only while a remote feature gate is on",
with line 88 pointing at this troubleshooting record.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document quotes as the planning record's words a flat sentence that record hedged
and has already superseded,
so a reader checking the citation gets a different statement.

### Issue 4093

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-mcp-protocol-negotiation.md:114-115` still shows
`--env TAP_LOG=/tmp/tap.log --env TAP_BIN=/abs/path/to/server.mjs -- node /abs/path/to/tap.mjs`
and line 116 runs `claude mcp get mvmtap`.
Line 8 already names the server path as `node <checkout>/package/mcp/mvm/dist/final/node/index.mjs`,
and no text says where to save `tap.mjs`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the block verbatim gets a missing-file error for both placeholder paths
and writes the log to `/tmp` against rule `XTD`.

### Issue 4094

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-opus-5-premature-turn-end.md:113-115` says "Both long Opus 5 sessions,
43 and 14 turns,
ran at 35% and 29% independently".
Lines 141-142 list a `15-turn session:`,
and line 159 says "which is 15 turns model-attributed and 82 whole-session".
Line 985 says "Measured on the 44 logged stops plus the 63-stop unbiased sample (108 messages)",
while 44 plus 63 is 107.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record's tallies disagree on the session length and the sample total cannot be right,
so a reader cannot tell which rate or total holds.

### Issue 4095

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-opus-5-premature-turn-end.md:361-362` reads
"The published reference also lists `effort` among the common fields,
which was absent from every payload observed here."
Lines 363-364 read "The published hook reference lists `effort` among the common fields;
no `effort` key was present on any of the 18 logged dispatches."
Both sentences state the same absence.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The second sentence restates the first with the dispatch count,
so the duplicate is wording and misleads nobody.

### Issue 4096

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/claude-code-terminal-title-hook-timeout.md:89-90` cites
`package/logger/core/src/sink/file.ts:190-233`,
and lines 94-103 quote `await mkdir(LOG_DIR` and `await appendFile(filePath, testData`.
In today's tree `package/logger/core/src/sink/file.ts:183` is `async function runVerify(): Promise<boolean> {`,
and lines 190-233 call `resolveDestination()` and `sweepLogDirectory`.
The probe is in `package/logger/core/src/sink/file-open.ts:87-95`,
where `const testData` is appended to `probePath` with `flag: 'ax'`,
not to the log file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited range holds no probe,
and the excerpt describes a write to the log file where current source writes a temporary file.

### Issue 4098

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cli-bin.md:22-24` reads "the kernel cannot determine which interpreter to invoke.
POSIX (`execve(2)`) falls back to `/bin/sh` in that case",
and line 33 reads "`/bin/sh` reads the file as a shell script and walks line by line."
The text still attributes the fallback to `execve` and the kernel.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader writing a wrapper around the syscall is told the kernel performs a fallback Linux does not implement,
when the invoking shell performs it.

### Issue 4100

Verdict:
`no longer holds`.
Evidence:
commit `c5389824052c0c933af287b1cea46262de809c7a`
(2026-11-10,
"Refs #4100") replaced the HEAD-anchored command.
`doc/troubleshooting/cli-git-logger-sink-verify-timeout.md:302` now reads
"`git diff d322d083e ed69a5ed50 -- package/logger/core package/async-time/core` is empty.",
and lines 303-311 record that the investigation ran it as `HEAD` at `ed69a5ed50`,
that the 2026-11-10 comparison against current `HEAD` reports 109 changed files,
and that the pin keeps the result reproducible.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The document now pins the comparison and states its present result,
so the misleading HEAD-anchored claim is gone and nothing is lost.

### Issue 4105

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/codex-background-compaction.md:30-33` still cites
`codex-rs/features/src/lib.rs:2031` and labels the fence
`//! Feature registry excerpt from codex-rs/features/src/lib.rs:2031.` above the `AsyncCompaction` lines.
Line 41 and its fence header at line 44 still cite `:688` above the `None =>` unknown-key arm,
while line 53 cites the schema at `:7118`.
The issue's tag evidence places the quoted entries at 2066 and 710,
and the tag and document text are unchanged since the style commit `9f565b1cad`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following either line reference on the fixed tag reads unrelated code,
so the excerpt is not the code at the cited place.
