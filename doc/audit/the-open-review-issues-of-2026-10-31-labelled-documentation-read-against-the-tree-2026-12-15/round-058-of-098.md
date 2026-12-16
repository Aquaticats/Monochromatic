# Open review issues of round 058 of 098, labelled documentation, with verdicts and loss classes

This file reads the 20 open documentation-labelled review issues of round 058 of 098
against the tree at `origin/main` on 2026-12-15
(commit `5e58e8c072ab02378ba1948aeb19466473659af5`),
and gives each a verdict,
its evidence,
whether a real run met its state,
and what is lost while it stays.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  17
- `no longer holds`:
  3
- `cannot tell`:
  0

## Entries

### Issue 4282

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/bash-output-filter/src/filter.ts:9` reads "This file is the second tsdown entry of the bash-output-filter plugin and",
and `src/index.ts:10`,
`claude-spawn/src/index.ts:9`,
`correction-reminder/src/index.ts:13`,
`cost-dismissal/src/index.ts` (rewritten,
no longer names tsdown),
and `guardrail/src/index.ts:8` still read
"This file exists so the standard tsdown build produces an installable plugin",
while `package/claude-code-plugin/README.md:194` records that tsdown was replaced by rolldown on 2026-07-15.
Five of the six cited comments still name tsdown;
the sixth file's comment now describes the plugin's off state.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking how a shim is built is told tsdown and must search the tree for the rolldown config that actually builds it.

### Issue 4283

Verdict:
`no longer holds`.
Evidence:
commit `06267488ab` turned the hook off on 2026-12-02:
`package/claude-code-plugin/cost-dismissal/src/index.ts:4` now reads "Entry of the cost-dismissal plugin,
turned off on 2026-12-02.",
its Stop-only example is gone,
and `package/claude-code-plugin/cost-dismissal/.claude-plugin/plugin.json:8` reads `"hooks": {}`.
`package.json:4` still says "Claude Code Stop hook",
but the manifest now registers no event to contradict.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The contradiction between the shim doc and the manifest ended with the hook being turned off.

### Issue 4284

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/correction-reminder/README.md:45` still reads "Session evidence (`1cbe8d82`):",
and `git rev-parse --verify 1cbe8d82` answers "fatal:
Needed a single revision",
and no other tree mention resolves it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot follow the citation and must search for session evidence that is not locatable by that identifier.

### Issue 4286

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/source/README.md:11` still reads "`stop-reminders`,",
while the directory is `package/claude-code-plugin/stop-reminder` and no `stop-reminders` package exists;
`:14` still ends the shim list at "`correction-reminder`)" and omits `cost-dismissal`,
which is still a plugin package under `package/claude-code-plugin/cost-dismissal`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The list names a package that is not there and omits a plugin package that is there,
so an audit made from it reaches a wrong set.

### Issue 4289

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/source/src/handler/bash-output-filter/filter-patterns.ts:383` still reads
"maybeSkipBracket(0);
// 8 for '[INFO] mise ...'",
while the function at lines 386 to 394 skips the bracket through index 5 and the space at 6,
returning 7 for that line.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader verifying the bracket scan against the documented expected value gets 7 where the example says 8.

### Issue 4290

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/source/src/handler/bash-output-filter/validation.ts:137` still reads
"Marker emitted by filter to indicate end-of-filter execution.",
and `git grep BOF_MARKER origin/main -- package/claude-code-plugin` finds only the definition at line 139
and the denylist check at line 394,
with no emitter in the filter.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment states a behaviour the code does not have,
so a reader relying on a marker in filter output gets none.

### Issue 4294

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/source/src/handler/claude-spawn/inject.ts:227` still reads
"@param consume - whether to rename matched files to `.reported`.
Use `true`" and lines 228 to 229 "from reliable delivery hooks (UserPromptSubmit,
Stop),
`false` from best-effort hooks (PreToolUse,
PostToolUse,
etc.).",
while both callers at `src/handler/claude-spawn/index.ts:171` and `:208` pass `consume: true`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the parameter doc for PreToolUse or PostToolUse would pass false and reintroduce duplicate injection.

### Issue 4296

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/source/src/handler/correction-reminder.ts:27` still reads
"Drawn from session evidence (`1cbe8d82`) where four consecutive user",
and `1cbe8d82` resolves to no object in the repository.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot follow the citation and must search for evidence the identifier does not locate.

### Issue 4302

Verdict:
`no longer holds`.
Evidence:
commit `a34c2daf2e` removed the sentence "Depth is only computed when forced continuation is enabled,
since the transcript read is pointless otherwise."
from `package/claude-code-plugin/source/src/handler/stop-reminder/index.ts`;
the doc at `:81` now reads "The host reader supplies the task,
question and retry evidence."
and `:83` "Word checks also run inside a chain,
even when automatic continuation is off.",
matching `readStopEvidence` at `:144` called with `needsHistory: enabled || event.stop_hook_active || ...`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The inaccurate sentence is gone,
so nothing is lost today.

### Issue 4306

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/statusline/README.md:46` still reads
"The token counter is always 7 characters wide (`TTT,OOO` format) so the display never shifts.",
while `src/context-window.ts:88` to `:108` pads the thousands group only to width 3,
so at `used` of 1,000,000 line 93 yields "1000" and line 103 returns "1000,000",
eight characters.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user at the 1,000,000-token boundary of the documented window sees an eight-character field and a shifted display.

### Issue 4308

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/statusline/README.md:149` reads `"spinnerVerbs": { "mode": "replace", "verbs": [] },`
and `:359` reads `"spinnerVerbs": { "mode": "replace", "verbs": [""] },`
for the same setting,
with no text explaining the difference.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A user must work out which of the two contradictory values is intended before copying either snippet.

### Issue 4309

Verdict:
`holds`.
Evidence:
`origin/main:package/claude-code-plugin/statusline/README.md:19` still shows "Opus     51,045/1,000,000    Searching",
while `src/gerund.ts:349` lists `'searching'` in `NOISE_GERUNDS`
and `findGerundInText` filters matches through `:439` `return !NOISE_GERUNDS.has(word,);`,
so the example word can never be rendered.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The lead example shows an output the filter cannot produce,
so a reader expects an activity word that never appears.

### Issue 4311

Verdict:
`holds`.
Evidence:
`origin/main:package/config/dprint/README.md:13` lists "**TypeScript**:"
with semicolons,
single quotes,
trailing commas and hanging parameters among active settings,
while `package/config/dprint/index.json:39` reads "// Disabled:
to be replaced by our oxlint-stylistic",
`:40` comments out the TypeScript plugin,
and lines 105 to 136 comment out the whole `typescript` block.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer configuring dprint from the README expects TypeScript formatting that the shipped config does not run.

### Issue 4312

Verdict:
`holds`.
Evidence:
`origin/main:package/config/dprint/pnp.example.dprint.json:2` still reads
`"extends": ["./packages/config/dprint/index.json"]`,
and `package/packages/` does not exist,
the file being at `package/config/dprint/index.json`;
the README does not mention the pnp example.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer copying the example gets an `extends` path that is not there.

### Issue 4313

Verdict:
`no longer holds`.
Evidence:
commit `c656fdb235` rewrote the Files section:
`package/config/pnpr/README.md:46` now reads "starts from the digest-pinned upstream `ghcr.io/pnpm/pnpr:0.1.0-alpha.17` image,",
matching `package/config/pnpr/Containerfile:8` `FROM ghcr.io/pnpm/pnpr:0.1.0-alpha.17@sha256:...`.
The stale owner spelling on `README.md:49` is a separate finding.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The Files section now names the version the Containerfile pins,
so nothing is lost today.

### Issue 4314

Verdict:
`holds`.
Evidence:
`origin/main:package/config/tofu/README.md:145` "### Inbound" lists only HTTP,
HTTPS,
SSH,
ICMP and Syncthing at lines 147 to 156,
and `git grep -i rustdesk origin/main -- package/config/tofu/README.md` finds nothing,
while `package/config/tofu/hetzner.tf:774` to `:819` opens six inbound rules from `0.0.0.0/0` and `::/0` on tcp 21115,
tcp and udp 21116,
tcp 21117,
tcp 21118 and tcp 21119.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A security reader auditing exposed ports from the README gets an inbound surface missing every RustDesk port.

### Issue 4315

Verdict:
`holds`.
Evidence:
`origin/main:package/config/tofu/README.md:17` to `:18` breaks `ipinfo.io` as "ipinfo."
then "io",
`:164` to `:166` breaks `archive.ubuntu.com` across three lines,
`:167` to `:168` breaks `nginx.org`,
and `:182` to `:186` repeats the last two breaks.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Markdown renders the soft breaks as spaces,
so the documented host names read wrong and cannot be used as written.

### Issue 4316

Verdict:
`holds`.
Evidence:
`origin/main:package/config/typescript/README.md:98` still reads
"emit is handled by `tsdown` via `@monochromatic-dev/config-tsdown`.",
while `package/config/` holds no `tsdown` package,
and `package/config/rolldown/README.md:4` reads "Successor to `@monochromatic-dev/config-tsdown`;".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the README looks for a package that is not in the tree.

### Issue 4319

Verdict:
`holds`.
Evidence:
`origin/main:package/config/tofu/src/fetch_tor_relays.ts:71` carries
"/* oxlint-disable eslint/no-magic-numbers -- Cache TTL unit conversion is clearer as one policy duration expression than as separately named clock ratios.
*/" above `ONE_HOUR_MS` at `:75`,
and `git grep 'Cache TTL unit conversion' origin/main` finds no other file,
so no `.md` doc cites the suppression as rule `LN3` requires.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A repository lint-documentation rule is broken and nobody is misled by the code.

### Issue 4320

Verdict:
`holds`.
Evidence:
`origin/main:package/config/oxlint/README.md:27` says "references three co-located plugin sidecars (`plugin-*.mjs`)",
`:91` says "The first four packages are JS plugins (`jsPlugins`),",
and `:95` says "Those four plugin packages are declared as dependencies of this package:",
while `src/index.node.ts:45` lists `'plugin-test-import.mjs'`,
`rolldown.node.config.ts:11` reads "alongside five plugin sidecars (`plugin-*.mjs`)",
`package.json:14` declares `"@monochromatic-dev/oxlint-plugin-test-import": "workspace:*"`,
and the README Structure block and Related packages list omit `plugin-test-import`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated sidecar and dependency counts and list are wrong,
so a consumer following them misses the test-import plugin.
