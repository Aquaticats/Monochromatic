# Round 045 of 098 documentation review with verdicts and loss classes

This file records the verdict,
evidence,
real-run status and loss class for the twenty `documentation` issues of round 045 of 098,
read against `origin/main` at commit `6c9b1fce7c`.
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

### Issue 3793

Verdict:
`holds`.
Evidence:
`doc/runbook/publish-crate-first-time.md:122` still reads `1.  Open <https://crates.io/settings/tokens>.`,
and the same URL recurs at lines 223,
346,
522,
693 and 747.
`doc/troubleshooting/aws-cloudfront-mirror.md:221` still holds the bare RFC 8659 URL,
repeated at lines 545 and 1815.
`doc/troubleshooting/resharp.md:66` still inlines the resharp issue link,
repeated at lines 613 and 650,
and the other named files still repeat their URLs inline at
`doc/troubleshooting/pi-ai-unset-reasoning-effort-dispatches-off.md:426`,
`doc/troubleshooting/pnpm-recursive-no-bail-semantics.md:196`,
`doc/troubleshooting/rolldown-plugin-dts-typescript-7-generator.md:207`,
`doc/troubleshooting/sops-tfvars.md:39`
and `doc/troubleshooting/winit-toolkits-no-wayland-drag-and-drop.md:37`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The repeated inline URLs break rule `MD4` and mislead nobody.

### Issue 3794

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/states-session.ts:2` to line 4 still introduces only the small-library states,
ending `where In order stops, and what an empty folder says.`.
The body at line 113 builds `refreshLibrary`,
starts a session at line 125 with `label: 'states-refresh'`,
and calls `checkRefresh` at line 128;
the module doc names neither the refresh watch nor its library.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader mapping sessions from the module doc misses the refresh session and must search the code for it.

### Issue 3797

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/visual-session.ts:224` still reads
`Runs the visual session of every color scheme and accent.`,
while the body also loops over `VISUAL_VARIANTS` into `runRingSession` at line 249.
The module doc at line 2 still says `one session each`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader tracing the ring-session screenshots and checks misses the second loop and must search the code for their launcher.

### Issue 3798

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/windows-x64-lld-link-crt-static-dynamic-imports.md:1` is still a
167-character heading starting `# Rust nightly-2026-10-13`.
`doc/troubleshooting/translation-repair-unread-signals.md:65` is still a 182-character list line
linking `Unread signals: the pass13 findings census`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The overlong lines break rule `MD1` and mislead nobody.

### Issue 3799

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/wide-search.ts:2` still reads
`Checks of the wide session about the Search button tooltip, the Search page keys, and double Shift.`,
while its six checks from line 152 to line 320 cover the tooltip,
Ctrl+F,
bare keys,
result arrows and Enter,
Escape and unicode text;
the double Shift checks live in `package/music-player/desktop-e2e/src/wide-double-shift.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader sent to this file for double Shift behavior must search another file for it.

### Issue 3800

Verdict:
`holds`.
Evidence:
`package/numeric-format/core/README.md:17` and line 140 still open HTML `<table>` blocks.
Line 27 still wraps `formatBytes` in backticks inside an HTML `<td>` cell,
and the other cells do the same,
inside a table block that CommonMark treats as raw HTML.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tables break rule `MD5` and the literal backticks are a rendering defect that misleads nobody.

### Issue 3801

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/wide-interaction.ts:2` still describes only clicks that
must not pass through the Search page or through a toast,
while its first check,
`click-through/row-select-then-toggle`,
stands at line 259 and pins the row-click rule itself.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader enumerating the file's checks from its doc misses the row-click check and must search the code for it.

### Issue 3803

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/wide-settings.ts:2` still lists only opening Settings,
keys that must do nothing there and the Escape ladder,
while `settings/licenses-row` stands at line 187
and `settings/screens-after` stands at line 288.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader enumerating the file's checks from its doc misses two checks and must search the code for them.

### Issue 3805

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/wide-rows.ts:2` still says `the menu keys (Alt+Enter and the access letters)`,
while `row/shift-f10-unbound` stands at line 176
and `row/menu-key` stands at line 217.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the parenthetical as the complete menu-key list misses two checks and must search the code for them.

### Issue 3810

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/.claude-plugin/plugin.json:3` still reads
`Requires the spawn-claude CLI (from @monochromatic-dev/claude-code-plugins-claude-spawn) on PATH.`.
No package has that name:
line 3 of `package/claude-code-plugin/claude-spawn/package.json`
names `@monochromatic-dev/claude-code-plugin-claude-spawn`,
and `package/claude-code-plugin/source/package.json` carries the `spawn-claude` bin.
`package/claude-code-plugin/source/src/handler/claude-spawn/hook-session-start.ts:53` says the hook
auto-symlinks the CLI into `~/.local/bin/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The description names a package that is not there and frames an auto-symlinked CLI as a manual PATH requirement,
so a user following it fails to find the package or sets up an unnecessary prerequisite.

### Issue 3812

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/correction-reminder/README.md:45` still reads `Session evidence (1cbe8d82):`,
and `package/claude-code-plugin/source/src/handler/correction-reminder.ts:27` repeats the same hash.
`git cat-file -t 1cbe8d82` answers `fatal: Not a valid object name 1cbe8d82`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who runs the verification command on the cited hash gets a lookup failure and cannot locate the evidence.

### Issue 3813

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/src/classify.rs:6` still calls the rule
`a two-feature decision rule over probe-only features`,
and lines 10 to 13 still describe routing at or below a cutoff or by spread with a one-feature fallback.
The shipped rule at line 81 says `route to a full scan when sampled_max_db >= cutoff_db`
and line 326 filters on `sampled_max_db >= cutoff_db`;
the file holds no spread feature and no fallback.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader auditing the shipped rule from the module doc believes the routing direction is inverted and that a second feature and fallback exist.

### Issue 3816

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/README.md:35` still reads
`It also exports parseHookJson (the trusted-JSON cast used by every plugin parser)`.
`package/claude-code-plugin/source/src/runtime/handler-runtime.ts` exports `runHookPlugin`,
`NO_STDOUT`,
`makeHookInputParser`,
`makeJsonWriter`,
`makeOwnedFileParser` and the hook types,
and no symbol named `parseHookJson` exists anywhere in the package source.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer importing `parseHookJson` as the README describes gets a module-resolution error.

### Issue 3821

Verdict:
`holds`.
Evidence:
`doc/audit/tech-meow-cache-key-hash-vet-2026-09-17-600031ed/screening-crates.md:6` still reads
`One entry per distinct crate returned by the crates.io queries of this vet`,
and lines 8 to 10 claim the prior vet's results reused under Reuse of prior evidence.
The new appendix holds 5,092 crate entries,
and the prior appendix at `doc/audit/tech-meow-cache-key-hash-vet-2026-09-17/screening-crates.md:5` holds 3,322;
only 990 crate names overlap,
leaving 2,332 prior crates missing,
among them `a1-ai`,
`aaron`,
`abao` and `abir_guard`.
`doc/audit/tech-meow-cache-key-hash-vet-2026-09-17-600031ed.md:610` says the prior query results are reused.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the appendix's claim of one entry per prior-vet crate gets an incomplete screening that drops 2,332 crates.

### Issue 3825

Verdict:
`holds`.
Evidence:
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/arm64-bug-01-unicode-property-compile-blowup.md:50`
still opens an HTML `<table>`.
Lines 103 to 107 still give the Sherl row five cells in a four-column table:
line 103 opens a backticked cell holding `Sherl\P{L}ock`,
line 104 holds the closing backtick plus `Holmes`,
and the trailing alternative `|Watson` is absent.
`doc/audit/bad-glm-resharp-fuzz-2026-06-10/reproduce-arm64.sh:37`
still carries the hex artifact whose pattern includes `Sherl\P{L}ock|Holm s|Watson` with the NUL byte.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The table shows a corrupted pattern with a dropped alternative and breaks rule `MD5`,
and the corrupted pattern is the costlier fault because a reader copying it gets the wrong regex.

### Issue 3827

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/method-and-oracles.md:7` still reads `Five lanes against resharp 0.6.13`,
and the document has only Lane 1 at line 51 through Lane 5 at line 166.
`doc/audit/resharp-fuzz-2026-06-19/README.md:111` reads `Six lanes,`
and line 113 names the sixth anchor-extended denotational oracle.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The method document states the wrong lane count and omits the anchor-extended oracle lane the README records,
so a reader gets an incomplete method account.

### Issue 3830

Verdict:
`no longer holds`.
Evidence:
commit `2f65d9c00e75a56022300faba66ec522c0c1b150` replaced four HTML tables with one list entry per row.
`doc/philosophy/vm-dev-environment.md:183` now reads `- Layer:`,
line 216 now reads `- file-enforcer primitive:`,
and no `<table>` remains in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tables broke rule `MD5` and misled nobody,
and the file no longer holds them.

### Issue 3832

Verdict:
`holds`.
Evidence:
`doc/philosophy/agents.md:449` still reads ``package/hyperscript/core/src/index.ts` (76 lines,`,
and line 451 still reads ``package/llm/image-diff/src/index.ts` (75 lines,`.
The present files have 79 lines for `package/hyperscript/core/src/index.ts`
and 90 lines for `package/llm/image-diff/src/index.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale counts in illustrative examples mislead nobody about the split pattern.

### Issue 3848

Verdict:
`no longer holds`.
Evidence:
commit `10d7af547681a0c1a612e6c0de45c5885278bfb8` dropped the em-dash separators from the wg-quicker and i18n plans.
`doc/planning/module-i18n-compose.md:265` now reads
`const t = i18nObject(lang); t.siteName()` across roughly ten files,
and line 291 ends ``mise tasks -C package/ssg/aquati.cat` lists them).`;
no em dash remains in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The em dashes broke rule `WR2` and misled nobody,
and the file no longer holds them.

### Issue 3850

Verdict:
`no longer holds`.
Evidence:
commit `10d7af547681a0c1a612e6c0de45c5885278bfb8` dropped the em-dash separators from the wg-quicker and i18n plans.
`doc/planning/wg-quicker.md:161` now reads ``SaveConfig` (writes conf back):` followed by `not needed,`,
with no em dash in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The em dash broke rule `WR2` and misled nobody,
and the file no longer holds it.
