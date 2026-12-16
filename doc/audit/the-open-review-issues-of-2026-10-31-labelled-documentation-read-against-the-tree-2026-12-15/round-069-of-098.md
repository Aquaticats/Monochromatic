# Round 069 of 098 documentation review: verdicts and cost classes

This file records the verdict,
the evidence,
whether a real run met the state and what is lost while it stays
for the 20 open `documentation` issues of round 069 of 098,
read against `origin/main` at commit `c66596952b` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each issue was read from the exported issue texts,
whose lines say `Comments: 0` for every issue here,
so GitHub was not asked anything,
and every finding was checked against the file text in `origin/main` only;
no checkout file was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4800

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/application-exemption.ts:68` still reads "Explicit override wins over sudo identity.",
with lines 69-70 continuing "Direct root execution must specify an override rather than accidentally watching root's application slice.",
while `ApplicationUidEnvironment` at `:35-40` carries only `readonly SUDO_UID?: string;`,
line 98 reads `const configured = environment.SUDO_UID;`,
and the refusal at `:105` reads `'Application exemptions require SUDO_UID when wg-quicker runs as root.'`.
`package/wg/cli-quicker/README.md` records that `WG_QUICKER_EXEMPT_UID` was removed,
so no override knob exists.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The TSDoc promises an explicit override that wins over `SUDO_UID` and requires one under root,
while the function reads only `SUDO_UID`,
so a reader designs around a knob the code cannot accept.

### Issue 4802

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/host-rule-limits.data.ts:19` still reads
"Every address beyond it gets no rule and is named in the loud report.",
while `package/wg/cli-quicker/src/host-answer-filter.ts:218-221` appends only "${host} answered ${String(usable.size,)}
usable addresses;
only the first ${String(MAX_ADDRESSES_PER_HOST,)}
get rules" and `:227-231` appends only "the update hosts answered ${String(all.length,)}
distinct addresses;
only the first ${String(MAX_ADDRESSES_TOTAL,)}
get rules and the other ${String(all.length - MAX_ADDRESSES_TOTAL,)}
use the tunnel".
Neither message names a cut address;
the per-host failure names its host,
the total failure names no address and no host.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The constant's doc says every address over the cap is named in the loud report,
while the report gives only counts,
so an operator who trusts it looks for cut addresses that are never printed.

### Issue 4812

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/tunnel-route-add.ts:144` still reads
"Batching keeps startup near-constant even with thousands of expanded prefixes,",
while `addRoutes` at `:206-216` awaits `routeCommand` once per prefix in a sequential loop,
and each `routeCommand` spawns its own `ip route show ... match <prefix>` at `:109-126`.
Only the `route add` writes go into one `ip -batch` run per family at `:224-236`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc promises startup near-constant in prefix count,
while the code spawns one `ip` process per prefix before the batches,
so an operator's startup-cost judgement is built on a false property.

### Issue 4813

Verdict:
`holds`.
Evidence:
`package/wg/cli-quicker/src/tunnel-bypass-hosts.ts:11` still reads
"Refreshes an address may be missing from the answers before its rule is removed.",
and the same doc comment's next sentence at `:13-14` reads
"DNS round-robin and CDN rotation drop addresses for one answer and bring them back for the next,
so a rule stays through one absent refresh."
over `ABSENT_REFRESHES_BEFORE_REMOVAL = 2` at `:16`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The summary sentence is ungrammatical and departs from rule `TD6`,
yet the same comment states what the number counts two lines later,
so no command,
path or value misleads a reader.

### Issue 4814

Verdict:
`holds`.
Evidence:
Five plugin manifests still declare version `0.0.1` while their package manifest declares `0.0.3`:
`package/claude-code-plugin/bash-output-filter/.claude-plugin/plugin.json:4` reads `"version": "0.0.1",`
and its `package.json:9` reads `"version": "0.0.3",`,
and the same split stands for `claude-spawn`,
`correction-reminder`,
`guardrail` and `prompt-time`.
`package/claude-code-plugin/cost-dismissal/.claude-plugin/plugin.json:4` and its `package.json:9` both read `"version": "0.0.1",`.
`.claude-plugin/marketplace.json` lists every plugin at `0.0.1`,
and `package/claude-code-plugin/README.md` documents no separately maintained plugin version.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
With nothing naming which version is authoritative,
a reader checking what a plugin ships must compare the manifest and the marketplace entry
and still cannot tell which field is stale.

### Issue 4816

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts:134-135` reads
`if (isString(item.thinking)) units.push(item.thinking,);`
and `if (isString(item.text)) units.push(item.text,);`.
`package/claude-code-plugin/cost-dismissal/README.md:3` reads
"Claude Code hook that shadow-records cost dismissals found in the session's thinking blocks,"
and line 29 reads "looks at each thinking block's sentences,".
`package/claude-code-plugin/cost-dismissal/package.json:4` still calls it a hook over "the session's thinking blocks",
and `package/pi-plugin/cost-dismissal/README.md:14-16` now says the sibling Pi detector folds
"thinking and visible text alike",
so the Claude Code plugin's own documents still promise thinking blocks only.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the Claude Code plugin's documents takes every logged hit for reasoning evidence,
when the handler also hashes and records visible assistant text.

### Issue 4818

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/guardrail/README.md:553` still registers
`"hooks": [{ "type": "command", "command": "ccgr" }],`,
`package/claude-code-plugin/prompt-time/README.md:28` registers `"command": "ccpt",`,
and `package/claude-code-plugin/session-start-housekeeping/README.md:90` registers `"command": "ccssh",`,
while each shipped manifest runs `"${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs"` at
`guardrail/.claude-plugin/plugin.json:14`,
`prompt-time/.claude-plugin/plugin.json:14` and `session-start-housekeeping/.claude-plugin/plugin.json:15`.
`package/claude-code-plugin/guardrail/README.md:569` says a marketplace install runs the tracked bundle with no build step,
and none of the three Setup blocks says the bin name works only after a workspace install.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer who copies a Setup block on a marketplace install registers a bare bin name that no install links,
so the hook command does not resolve.

### Issue 4820

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/hook-type/README.md:14` still reads `const event = JSON.parse(raw,) as HookInput;`,
and `package/claude-code-plugin/hook-type/src/index.ts:13` still reads `const event = JSON.parse(raw) as HookInput;`.
A probe running the repository's own `oxlint.config.ts` on a standalone file with
`const event = JSON.parse(raw) as { a: number };` reported
`warning typescript(no-unsafe-type-assertion): Unsafe assertion from any detected`,
and the config sets `denyWarnings: true`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The package teaches the one cast its own lint gate rejects,
so a reader in this repository who pastes the example gets a lint failure or adds a suppression of their own.

### Issue 4821

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/README.md:67` still reads "mise.toml                          Slim;
lint tasks only",
while `package/claude-code-plugin/bash-output-filter/mise.toml` declares `[tasks.build]`,
`[tasks."build:js"]`,
`[tasks."build:js:node"]`,
`[tasks."watch:build"]`,
`[tasks."watch:build:js"]` and `[tasks."watch:build:js:node"]` at lines 27-43,
`claude-spawn`,
`correction-reminder`,
`cost-dismissal`,
`guardrail`,
`prompt-time`,
`session-start-housekeeping`,
`stop-reminder` and `terminal-title` declare the same six,
and only `hook-type/mise.toml` holds lint and format tasks alone.
The same tree at `:65` and `:70` lists one `src/index.ts` and one `bundle/node/index.mjs` per plugin,
while `bash-output-filter` ships `src/filter.ts` and `bundle/node/filter.mjs`
and `claude-spawn` ships `src/cli.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The layout tree describes a plugin's `mise.toml` as lint tasks only and omits the extra entry files,
so a reader of the map must open the manifests and folders to find the build,
watch and entry files it leaves out.

### Issue 4822

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/README.md:35` still reads
"It also exports `parseHookJson` (the trusted-JSON cast used by every plugin parser) and the `HookHandler`,
`Parser`,
`Writer` types."
The runtime's export block at `package/claude-code-plugin/source/src/runtime/handler-runtime.ts:200-206` exports
`makeHookInputParser`,
`makeJsonWriter`,
`makeOwnedFileParser`,
`NO_STDOUT` and `runHookPlugin`,
and `git grep --line-number parseHookJson origin/main` finds the name only in that README line
and in earlier review records.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer importing `parseHookJson` as the README describes gets a module-resolution error.

### Issue 4823

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/README.md:86` still reads
"The standard tsdown build inlines the source-package contents into the shim",
`package/claude-code-plugin/session-start-housekeeping/src/index.ts:8` still reads
"This file exists so the standard tsdown build produces an installable plugin",
and the bash-output-filter filter entry that carried the third passage now stands at
`package/claude-code-plugin/bash-output-filter/src/filter.ts:9`,
reading "This file is the second tsdown entry of the bash-output-filter plugin and builds to `bundle/node/filter.mjs`".
The plugins build through `rolldown.node.config.ts`,
and `package/claude-code-plugin/README.md:194-195` records tsdown was replaced on 2026-07-15.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The three passages name a tsdown toolchain that no longer runs,
so a reader looking for the build configuration must search for the rolldown config and the cluster README's toolchain note.

### Issue 4824

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/README.md:6-14` still lists the per-plugin packages as `guardrail`,
`bash-output-filter`,
`terminal-title`,
`claude-spawn`,
`stop-reminders`,
`session-start-housekeeping`,
`prompt-time` and `correction-reminder`.
No directory or package named `stop-reminders` exists;
the directory and package are `stop-reminder` and `@monochromatic-dev/claude-code-plugin-stop-reminder`,
while `stop-reminders` is the plugin manifest id.
The list omits the cluster's `cost-dismissal`,
`research-agent` and `verbose-tool-output` directories.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The roster names a package spelling that has no directory and omits three plugin directories,
so a reader looking for one of them must list the tree and search for the present name.

### Issue 4825

Verdict:
`no longer holds`.
Evidence:
commit `034fde506e60f2c26decece9ae5f011b6100faa1` rewrote the example from a two-line run to a three-line run,
and `package/claude-code-plugin/source/src/handler/bash-output-filter/filter.ts:158` now reads
`filterOutput('hello\nhello\nhello\nworld'); // 'hello (x3 repeated lines)\nworld'`.
`flushRepeated` at `package/claude-code-plugin/source/src/handler/bash-output-filter/filter-transforms.ts` emits the marker only from `DEDUP_THRESHOLD = 3` upward,
which the three-line example now meets.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example now shows output the package's own threshold produces,
so the wrong sample the issue describes is gone from the present text.

### Issue 4826

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/bash-output-filter/filter-transforms.ts:105-106` still reads
`collapseRepeatedChars('====================');`
and `// '==== (x20 repeated characters)'`,
while line 141 emits `${c.repeat(MAX_REPEATED_CHARS,)} (x${runLength} repeated characters)`
and `MAX_REPEATED_CHARS` is `3` at `package/claude-code-plugin/source/src/handler/bash-output-filter/filter-patterns.ts:38`,
so the call prints three equals signs and not four.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader checking the function's output against its example gets a different prefix of equals signs.

### Issue 4828

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/claude-spawn/inject.ts:227-229` still reads
"Use `true` from reliable delivery hooks (UserPromptSubmit,
Stop),
`false` from best-effort hooks (PreToolUse,
PostToolUse,
etc.).",
while the module header at `:6-8` says consuming `consume: true` is "Used by all delivery hooks;
first one to fire wins.",
and both call sites pass `consume: true` for every event they serve:
`stopResponse` at `package/claude-code-plugin/source/src/handler/claude-spawn/index.ts:171`
and `additionalContextResponse` for "non-Stop,
non-Session* delivery hooks (PreToolUse,
PostToolUse,
PostToolUseFailure,
etc.)" at `:208`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The parameter doc says best-effort hooks do not consume,
while the handler consumes for every non-Session event,
so a reader who follows the documented contract expects a retry that the renamed file never gets.

### Issue 4835

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/terminal-title/.claude-plugin/plugin.json:8-86` declares seven hook keys:
`PreToolUse`,
`PostToolUse`,
`SessionStart`,
`SessionEnd`,
`Stop`,
`UserPromptSubmit` and `Notification`.
`package/claude-code-plugin/terminal-title/README.md:115-131` registers seventeen events in its Setup block,
and its `## What it shows` sections at `:52-81` promise titles for the ten events beyond the manifest's seven.
`package/claude-code-plugin/source/src/handler/terminal-title/index.ts:126-168` branches on eighteen event names,
the extra one being `WorktreeCreate` at `:159`,
which the README at `:136-139` tells the reader to leave unregistered on purpose.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A marketplace install wires seven events while the README promises and its copy-paste block registers seventeen,
so a user gets no title on the ten documented events the manifest omits.

### Issue 4836

Verdict:
`holds`.
Evidence:
The sentence "This file exists so the standard tsdown build produces an installable plugin" still stands in seven plugin entry shims on `origin/main`:
`package/claude-code-plugin/bash-output-filter/src/index.ts:10`,
`claude-spawn/src/index.ts:9`,
`correction-reminder/src/index.ts:13`,
`guardrail/src/index.ts:8`,
`prompt-time/src/index.ts:9`,
`session-start-housekeeping/src/index.ts:8` and `terminal-title/src/index.ts:10`.
The same build claim stands at `package/claude-code-plugin/source/README.md:86`,
and the cluster README's Consequences list at `package/claude-code-plugin/README.md:301` still reads
"Each plugin's standard tsdown build produces a self-contained bundle with",
while its own `:194-200` records tsdown was replaced and calls its later tsdown mentions historical.
Two further sources still name tsdown:
`package/claude-code-plugin/bash-output-filter/src/filter.ts:9` and
`package/claude-code-plugin/source/src/handler/claude-spawn/index.ts:51`.
The plugin packages ship `rolldown.node.config.ts` instead.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The repeated sentence describes a tsdown build that the rolldown configuration replaced,
so a reader who changes the build must find the current toolchain in the cluster README or the rolldown config.

### Issue 4838

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/stop-reminder/.claude-plugin/plugin.json:2` still reads `"name": "stop-reminders",`,
`.claude-plugin/marketplace.json:21` still lists `"name": "stop-reminders",` with
`"source": "./packages/claude-code-plugin/stop-reminder"` at `:22`,
while `package/claude-code-plugin/stop-reminder/package.json:3` reads
`"name": "@monochromatic-dev/claude-code-plugin-stop-reminder",`
and the directory is `stop-reminder`.
`package/claude-code-plugin/source/README.md:11` uses the plural id,
and `package/claude-code-plugin/stop-reminder/README.md` states no separate marketplace id.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The id a reader reads and the directory and package name differ by one letter with no note,
so finding the directory from the id means searching the tree.

### Issue 4839

Verdict:
`holds`.
Evidence:
`doc/agent/issue-tracker.md:8`,
`:11`,
`:21`,
`:24`,
`:26`,
`:28` and `:30` each still open with a bold label and colon:
`- **Create an issue**:`,
`- **Read an issue**:`,
`- **List issues**:`,
`- **Comment on an issue**:`,
`- **Apply / remove labels**:`,
`- **Close**:` and `- **Mark blocked work**:`.
Rule `MD6` says a labeled point becomes a heading plus prose,
never a bold-label bullet.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The conventions keep their commands and examples under clear bold leads,
so the shape departs from `MD6` and misleads nobody.

### Issue 4840

Verdict:
`holds`.
Evidence:
`doc/agent/regression-suite.md:29` still measures 120 characters:
"- Uses `terminal-exec -- codex exec --cd <checkout> ...` or another `terminal-exec -- <command>` form."
`doc/agent/self-review.md:21` still measures 120 characters:
"- Launch an actually separate reviewer in a visible terminal or separate tool when the user asks for independent review."
The third line the issue named,
`doc/agent/regression-suite.md:4`,
now measures 119 characters after commit `fa79f58556` removed its leading list marker,
and its text reads "Run it in a fresh agent session when evaluating whether Codex is ready for higher-blast-radius work in this repository."
Rule `MD1` asks for lines under 120 characters,
so the two remaining lines are not on the right side of that bound.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Two shallow prose lines break only the `MD1` length rule,
with no inline span split and no meaning changed,
so no reader is misled.
