# Round 081 of 098 documentation review with lost classes

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file records the round 081 of 098 review of open documentation issues against `origin/main`,
giving each issue its verdict,
evidence,
whether a real run met it and what is lost while it stays.
The file is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 5350

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-provider-credential-loading.md:3` reads "## Ciphertext mistaken for an API key",
and the only other H2 headings are line 45 "## Upstream filing decision" and line 55 "## Proposed guidance tightening".
The document has no Symptom,
Root cause,
Verification,
Verified workarounds or What does not work section.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The document keeps its content under other headings,
so only the required section layout is unmet and no reader is misled.

### Issue 5352

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pnpm-12-workspace-overrides.md` has four H2 headings:
line 3 "## Symptom",
line 20 "## Configuration boundary",
line 44 "## Separate earlier Git flag rejection" and line 56 "## Actual consumers and distinct research harness failures".
Root cause,
Verification,
Verified workarounds,
What does not work and an upstream filing section are still absent.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record is missing required section names,
a layout rule the text breaks,
while its statements do not send a reader to a wrong result.

### Issue 5353

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/performance.logging.md:136` cites "`package/logger/core/src/sink/console.ts:143-151,255-286` maps trace to `console.trace`;",
while `LEVEL_TO_CONSOLE_METHOD` starts at `package/logger/core/src/sink/console.ts:188`.
The document at line 179 cites "`package/logger/core/src/sink/console.ts:168-173` formats the prefix as:",
while `formatRecord` with its return template starts at `package/logger/core/src/sink/console.ts:213`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The quoted code is correct but both line anchors point elsewhere,
so a reader must search the file for the cited definitions.

### Issue 5354

Verdict:
`holds`.
Evidence:
`package/pi-plugin/advisor/src/tool.ts` is 234 lines today.
The records still cite ranges past that end:
`doc/troubleshooting/pi-advisor-long-session-provider-failure.md:58` cites "`package/pi-plugin/advisor/src/tool.ts:273-277`",
line 218 cites "`package/pi-plugin/advisor/src/tool.ts:322-358`",
`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md:119` cites "`package/pi-plugin/advisor/src/tool.ts:352-354`" and `doc/troubleshooting/pi-nested-review-project-context-compaction.md:160` cites "`package/pi-plugin/advisor/src/tool.ts:267-282`".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following any of these ranges must search the current sources for the moved excerpts.

### Issue 5356

Verdict:
`holds`.
Evidence:
Each of the seven H1 titles still has no digit:
`doc/troubleshooting/performance.md:1` reads "# Performance Troubleshooting & Optimizations";
`doc/troubleshooting/pgrep-wait-loop-matches-itself.md:1` reads "# A `pgrep --full` wait loop matches its own shell and never exits";
`doc/troubleshooting/pi-advisor-collapsed-heading.md:1` reads "# Pi Advisor collapsed output can show only the Markdown title";
`doc/troubleshooting/pipe-bug.md:1` reads "# Claude Code sandbox pipe breakage investigation";
`doc/troubleshooting/pi-provider-credential-loading.md:1` reads "# Pi provider probe credential loading";
`doc/troubleshooting/pnpmfile.md:1` is the pnpmfile loader title with no digit;
`doc/troubleshooting/pnpm-pack-dedupe-direct-deps.md:1` reads "# pnpm pack cannot resolve deduplicated workspace dependencies".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The titles break the title-shape rule,
and the versions and dates stay in the bodies,
so no reader is misled.

### Issue 5357

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-mjs-extension-reload.md:145` cites "`package/pi-plugin/ask-user-question/src/request-external-answer.ts:203-212`:".
The quoted `await writeHelperRequest({` call is at `package/pi-plugin/ask-user-question/src/request-external-answer.ts:224`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The excerpt is present in the record,
so a reader only has to search the target file for its current line.

### Issue 5358

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-goal-pending-completion-message-omission.md:121` cites "(`package/pi-plugin/goal/src/completion.unit.test.ts:380-479`).",
while `package/pi-plugin/goal/src/completion.unit.test.ts` has 374 lines and ends at line 374 with "},);".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited range cannot be opened,
so a reader must find the described fixture or coverage statement in the test file.

### Issue 5359

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-sdk-staging.md:47` cites "`package/pi-plugin/auto-mode/src/index.ts:163`" and line 62 cites "`package/pi-plugin/auto-mode/mise.toml:567`".
Today `package/pi-plugin/auto-mode/src/index.ts` has 13 lines and `package/pi-plugin/auto-mode/mise.toml` has 39 lines;
a note at `doc/troubleshooting/pi-sdk-staging.md:3` warns that the cited paths no longer exist,
but the citations stay past the file ends.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The top note prevents a false belief that the legacy files are current,
but a reader must still search for where the inventory is produced now.

### Issue 5360

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pipe-bug.md` keeps the headings line 7 "## Summary",
line 232 "## Fix",
line 306 "## Discarded hypotheses" and line 354 "## Evidence appendix",
with the upstream link under "Status:"
at line 3.
It has no Symptom,
Verification,
Verified workarounds,
What does not work or Upstream filing decision heading.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The existing sections carry the same content under other names,
so only the required heading layout is lacking and no reader is misled.

### Issue 5361

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/plasma-shell-stopped.md:19` says "The installed `/usr/lib/systemd/user/plasma-plasmashell.service:10` contains this recovery policy:",
and the fence at line 22 has the comment "# /usr/lib/systemd/user/plasma-plasmashell.service:8".
Both numbers still stand for the same block.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The two conflicting line anchors make a reader check the installed unit to learn which number is right.

### Issue 5362

Verdict:
`holds`.
Evidence:
The citations to `mise.lock` remain at `doc/troubleshooting/pnpm-12-4-polyglot-workspace.md:9` and line 222,
`doc/troubleshooting/pnpm-12-jsr-scope-lockfile-verification.md:5`,
line 114 and line 147,
and `doc/troubleshooting/pnpm-allow-builds-workspace-rewrite.md:368`.
`git ls-tree origin/main -- mise.lock` returns nothing and no `mise.lock` exists in the checkout,
while `mise.toml` is tracked.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The records point at a `mise.lock` path that is not there,
so a reader cannot check the quoted pnpm pin or line range;
a citation to a missing path costs more than searching for replacement text.

### Issue 5363

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pnpm-offline-verifier-metadata-mirrors.md:1` reads "# PNPM 12.3.4 offline frozen-lock verification refuses missing metadata mirrors";
line 32 reads "## Source trace" and line 90 reads "## Verification and retained workaround".
The required Root cause,
Verification and Verified workarounds headings are still not present by name.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The content is present and well sourced under other headings,
so only the heading names and the H1 capitalisation break the style rule and no reader is misled.

### Issue 5365

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-sdk-staging.md:209` links `https://github.com/oxc-project/oxc/blob/main/crates/oxc_linter/src/rules/eslint/no_await_in_loop.rs` and line 4818 links `https://github.com/earendil-works/pi/blob/main/LICENSE`.
Both still use `blob/main` with no commit pin and no line anchor.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Without a commit and line range a reader must search the linked files for the quoted passage and re-check them when main moves.

### Issue 5366

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pi-safeguard.md:1` is the 253-character H1 naming three failures,
and the record uses H2 headings line 11 "## Bug 1",
line 185 "## Bug 2" and line 283 "## Bug 3",
with the required section names demoted to "### Symptom" at line 19 (and at lines 193 and 295),
"### Root cause" at line 38,
"### Verification" at line 80,
and the other required sections at H3 under each bug.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Three clearly headed bugs with complete sections break the title and heading-level rules,
while a reader can still find each symptom and repair.

### Issue 5368

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pnpm-minimum-release-age-trust-lockfile.md:382` still has the section "## pnpm 12.3.4:
verification fetches `@jsr/*` metadata from `registry.npmjs.org` and fails with 404",
whose lines 413 to 416 say "Not investigated:
why the verifier ignores the scope registry mapping for `@jsr` packages under pnpm 12.3.4" and "treat the registry attribution as an observation from the error text only".
The dedicated record `doc/troubleshooting/pnpm-12-jsr-scope-lockfile-verification.md:46` has a source-trace Root cause naming `create_npm_resolution_verifier.rs:533` and the scope map at `resolution.rs:716`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The duplicate tail tells a reader the scope-registry cause was not investigated,
contradicting the dedicated record's source trace,
which misleads a reader more than the duplicate costs in search time.

### Issue 5369

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/pnpr-oidc-github-actions-subject-claim.md:204` says "`file-enforcer.config.ts` now composes `PNPR_GITHUB_WORKLOAD_SUBJECT`" and line 72 names the same file,
while the root holds only `file-enforcer.config.jsonc` and the constant lives at `package/config/pnpr/src/generated-config-settings.ts:112`.
Lines 152 and 353 still name "the `[DEBUG-401]` step of `.github/workflows/pnpr-publish.yml`",
and the workflow has no such step.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader cannot edit the named `file-enforcer.config.ts` or run the named workflow step,
so the recorded repair and harness send them to a path and a step that are not there.

### Issue 5371

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/rolldown-import-attributes-test-fixture-path.md:64` says "`package/logger/core/src/sink/file.ts:181` searches from `process.cwd()` for `node_modules`" and line 65 says "Its lines 198 to 205 choose and create the log directory:".
At `package/logger/core/src/sink/file.ts:181` the line is the `@returns Whether file system logging is available.` comment,
and the `process.cwd()` search is at `package/logger/core/src/sink/file-destination.ts:61`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record attributes the search to a file and line that does not do it,
so a reader gets a false source location for the cause.

### Issue 5372

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/rust-std-thread-defaults-for-compute.md:30` cites "(`package/forbidden-strings/cli/src/rule/frx.rs:111`)".
Line 111 is "}" closing `runtime_input_of`,
and the one-element call is at `package/forbidden-strings/cli/src/rule/frx.rs:153`:
"if let Err(reason) = RegexSet::new(std::slice::from_ref(pattern)) {".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited call exists at a later line,
so a reader must search the file for the one-element construction.

### Issue 5373

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/rg.md:9` reads "# Returns 3 files -- all in paths without spaces" and line 12 reads "# Returns 81 files -- including paths with spaces".
At `origin/main` today the same two queries cover 381 matching test files and 3824 test files,
so the fixed counts still do not reproduce,
and lines 29 to 34 still say "The three files" and "The other 78 test files".
Real run:
`met by a run`.
Lost while it stays:
`time`.
The issue's own evidence ran both commands and got far different counts;
because the explanation and workaround stay correct,
a reader only repeats the measurement to reconcile the numbers.

### Issue 5376

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/slint-flickable-flexbox-layout-loop.md:252` says "Patch shape in `package/music-player/desktop-app/ui/app.slint:412-418`:"
and line 271 cites "`app.slint:424`,
`:500`,
`:517`,
and `:522`".
`package/music-player/desktop-app/ui/app.slint` has 20 lines and only exports,
with no `Flickable`,
and the current `flick := Flickable {` is at `package/music-player/desktop-app/ui/tracks.slint:248`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited ranges are past the re-export file's end,
so a reader must search the page modules to find the current Flickable for the workaround.
