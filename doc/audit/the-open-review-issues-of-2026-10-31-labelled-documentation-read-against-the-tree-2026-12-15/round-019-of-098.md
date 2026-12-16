# Round 019 of 098 documentation issues with verdicts and classes

This file records the verdict,
evidence,
real-run status and loss class of the twenty open `documentation` issues that round 019 of 098 read from the
2026-10-31 repository review.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Every issue was read against `origin/main` at `b029a30ef9abf67b598fcc4fefdfbb124b09bcd2`,
and nothing in the repository or on GitHub was changed.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2655

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/bash-output-filter/src/index.ts:20` and `:26`
still teach `"hooks": [{ "type": "command", "command": "ccbof" }]`,
while `package/claude-code-plugin/bash-output-filter/.claude-plugin/plugin.json:15`
and `:26` ship `"command": "${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs"`.
The issue's comment points at the same defect in `package/claude-code-plugin/correction-reminder/src/index.ts:21` and
`package/claude-code-plugin/correction-reminder/README.md:65`,
which still teach `"cccr"` against `plugin.json:14`'s bundle path.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user copying the example command gets a hook that is not on `PATH` and fails with command not found,
while the shipped manifest invokes the bundle.

### Issue 2656

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/bash-output-filter/TROUBLESHOOTING.md:158` still reads
"`set -o pipefail` makes the pipeline return the exit code of the first (leftmost) command that exits non-zero",
and line 159 continues "rather than the rightmost (the filter,".
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
The document states the wrong `pipefail` rule,
so a reader applying that rule to another pipeline predicts the wrong exit code.

### Issue 2657

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/bash-output-filter/README.md:12` still says `(~5% of all Bash output)`,
line 18 says `(~5% of output)`,
line 20 says `(~2%)`,
and line 25 says "these account for ~12% of all Bash tool output tokens across typical sessions.".
A search of the package finds no measurement,
method,
corpus or citation
for those figures.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The unsupported percentages are motivation prose that breaks the measurement rules with no command,
path or instruction that fails.

### Issue 2659

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/README.md:65` still says "The hooks require a build step before first use:".
The committed hook bundle is present at `package/claude-code-plugin/claude-spawn/bundle/node/index.mjs`,
which `package/claude-code-plugin/claude-spawn/.claude-plugin/plugin.json:14` invokes,
and `package/claude-code-plugin/claude-spawn/rolldown.node.config.ts:11`
says the marketplace install copies the package as-is with no build step.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A marketplace user following the instruction believes a build is required
and is directed to a repository mise task their installed copy cannot run.

### Issue 2662

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/README.md:71` still says
"The CLI (`src/cli.ts`) runs from raw TypeScript source via Bun and does not need building.",
while `package/claude-code-plugin/claude-spawn/src/cli.ts:1` and
`package/claude-code-plugin/source/src/cli/spawn-claude.ts:1` both carry `#!/usr/bin/env node`,
and the README prerequisite at line 10 names Node.js.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the README expects Bun to run the CLI even though the
CLI is a Node program and the prerequisite names only Node.js.

### Issue 2663

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/README.md:127` still says "Ensure `dist/` is built:",
while `package/claude-code-plugin/claude-spawn/rolldown.node.config.ts:15` sets `outputDir: 'bundle/node'`,
and line 10 says the output is "in the tracked `bundle/node/` directory,
not gitignored `dist/`".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A publisher following the instructions checks a `dist/` directory the build never writes,
while the bundle lands in `bundle/node/`.

### Issue 2664

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/TODO.md:85` still names the e2e container base as `fedora:latest`,
while `doc/decision/container-base-distro.md:17` gives
`ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest` and line 18 uses `FROM ${CACHYOS_IMAGE}`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A planned e2e image built from the TODO uses a base that contradicts the recorded container-base decision.

### Issue 2665

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/TODO.md:205` still says
"The marketplace install downloads and builds the plugin;",
and line 206 still says `node` is needed "in the built hook handler",
while `package/claude-code-plugin/claude-spawn/rolldown.node.config.ts:11`
says the marketplace install copies the package as-is with no build step
and relies on the committed bundle.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the footgun note plans for a marketplace build and a built hook handler that do not happen,
instead of the committed bundle that runs as-is.

### Issue 2666

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/correction-reminder/.claude-plugin/plugin.json:3` still says
"reminds Claude to call advisor before its next substantive response.",
while `package/claude-code-plugin/source/src/handler/correction-reminder.ts:138`
through `:141` still inject the reminder to re-check primary sources and
"Do not run a same-session self-review or write an `Advisor pass: ...` line".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A marketplace user sees a plugin description that promises the advisor call the delivered reminder explicitly forbids,
so the listing describes the wrong behavior.

### Issue 2667

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/correction-reminder/README.md:28` lists nine
trigger groups at lines 33 through 41 and omits the two groups present in
`package/claude-code-plugin/source/src/handler/correction-reminder.ts:69` through `:85`:
the "you're not feeling well" and "you're not paying attention" family,
and the "are you paying attention" and "aren't you paying attention" family.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A user auditing why the hook fired on one of those phrases finds no
explanation in the README and must search the handler or bundle for the trigger.

### Issue 2670

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/README.md:116` still says
"the standalone filter function used by the `ccbof-filter` pipe target.",
and a search of `origin/main` finds no `ccbof-filter` bin,
script or task,
only that README line and a historical planning record.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README promises a `ccbof-filter` pipe target that does not exist,
so a reader looking for that target finds no such path.

### Issue 2671

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/claude-spawn/paths.ts:99` still says the directory is
"Created by SessionStart hook,
updated by Stop and SessionEnd hooks,",
while `package/claude-code-plugin/source/src/handler/claude-spawn/index.ts:275`
still says "SessionEnd is a no-op for this plugin;
return the empty pass-through.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale TSDoc sentence breaks the comment-accuracy rule but no command,
path or runtime result depends on SessionEnd.

### Issue 2676

Verdict:
`holds`.
Evidence:
`doc/philosophy/agents.md:305` still says "Headings match the `AGENTS.md` section each rule came from;",
while `doc/philosophy/agents.md:581` heads a section "Choosing technology and vendors:
the encoded checklist" and line 757 heads "Simplification and Regular expressions:
why no recursion or accumulator over linear input".
`AGENTS.md` has no such headings;
it has "Simplification" at line 1206 and "Unbounded input" at line 1562,
where `ITR` and `RG2` live.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader grepping `AGENTS.md` for the rationale headings finds no matching
section and must search further for the rule's source section.

### Issue 2681

Verdict:
`holds`.
Evidence:
`package/rss/app/src/feed.ts:1` still reads "// 105 lines:
fetch,
parse,
and sort are a single pipeline;
splitting obscures the data flow",
while `feed.ts` has 232 lines;
`package/rss/app/src/client.ts:1` still reads "// 104 lines:
scroll observer + feed binding are tightly coupled;
splitting loses the shared closure context",
while `client.ts` has 277 lines.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale line counts in first-line comments break the exemption's accuracy
but change no runtime result or instruction.

### Issue 2686

Verdict:
`holds`.
Evidence:
`package/claude-cpu-cap/daemon/README.md:74` through `:76` still says `src/analyze-episode.ts` reports "medians,
minima and maxima of every sample column between two UTC times.",
while `package/claude-cpu-cap/daemon/src/analyze-episode.ts:11` through `:36` hardcodes 24 names in `COLUMNS`,
and the CLI reads only the from,
to and day arguments at lines 46 through 47.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user running `analyze-episode.ts` expecting every sample column gets only the fixed list of columns,
with the other sample columns absent from output.

### Issue 2691

Verdict:
`holds`.
Evidence:
`package/claude-cpu-cap/daemon/src/test-fixture.ts:54` through `:56` still
says `makeHost` creates a disposable host including "a sample directory",
while the function creates no such directory and only returns
`sampleDir: join(root, 'samples')` at lines 229 through 232.
`package/claude-cpu-cap/daemon/src/samples.ts:350` through `:353` creates the directory later inside `writeSample`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A test author relying on the documented fixture shape passes a sample
directory path that does not exist until a sample is written,
so a test using it as an existing directory fails.

### Issue 2694

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/README.md:63` still calls proportional coverage "The decided policy",
line 73 still calls it "the shipped policy",
and the Run section at lines 47 through 55 still shows only `--proportional`,
omitting `--zoom` and `--buckets`.
`package/music-player/truepeak-core.bench/src/main.rs:145` through `:155` parses both omitted flags,
and `package/music-player/truepeak-core.bench/src/report_proportional.rs:1`
through `:5` calls the proportional policy superseded and says the engine ships the bucket-zoom policy.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the README Run section runs the superseded
`--proportional` policy as the shipped one and is never told about the shipped `--zoom` and `--buckets` modes.

### Issue 2696

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/src/main.rs:7` still gives the
usage as `truepeak-core-bench <tracks.jsonl> [window_count]`,
while the runtime usage error at line 129 says only `usage: truepeak-core-bench <tracks.jsonl>`,
no `window_count` argument is read,
line 263 treats the second positional as the provenance metadata path,
and lines 141,
147 and 153 select modes through `--proportional`,
`--zoom` and `--buckets`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader passing a `window_count` as the header usage says supplies a
second positional that the program treats as a metadata file path and fails to load.

### Issue 2699

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core/src/service.rs:106` through `:108` still quotes `cached_or_resolve` as taking
`cache: &DecisionCache, policy: &Policy, fingerprint: u64, decoder_stack_id: u64, open: Open`,
while the declaration at lines 130 through 138 also takes
`provenance: TrackProvenance` and `bones_hot_bins: Option<&[usize]>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the quoted signature calls the entry point without the
two parameters the declaration requires and gets a compile error.

### Issue 2705

Verdict:
`holds`.
Evidence:
`package/file-enforcer/core-rust/src/server_connection.rs:31` still reads "/// Imports  from `crate::rpc_protocol`."
with the empty name list,
while lines 32 through 41 import `ERROR_FAILED`,
`ERROR_METHOD`,
`ERROR_MISMATCH`,
`ERROR_PARSE`,
`PROTOCOL_VERSION`,
`error_line`,
`notification_line` and `result_line`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The missing name list breaks the file's per-import comment convention,
but the import on the next lines names every symbol and no runtime result or instruction changes.
