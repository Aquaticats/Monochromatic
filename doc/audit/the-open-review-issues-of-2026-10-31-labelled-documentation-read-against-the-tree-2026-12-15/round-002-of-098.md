# Round 002 of 098: open documentation issues of the 2026-10-31 review, read against the tree on 2026-12-15

This file is a reading of the twenty open `documentation` issues of round 002 of 098
from the full-repository review of 2026-10-31,
each checked against the tree at `origin/main` (`b029a30ef9`,
2026-12-15).
Unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Each issue was read from the exported issue text of 2026-12-15,
and the four issues that carry comments (1885,
1892,
1893, 1903) were read with `gh issue view --comments`.
The named paths,
lines and symbols were read at `origin/main` with `git show` and `git grep`;
no build and no test suite ran.
Nothing in the repository was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 1883

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/README.md:38` sets `` keyFn: (a, b) => `${String(a)}:${String(b)}` ``,
and line 41 calls `memoizedAdd({ args: [1, 2], salt: 'v1' })`;
`package/kv-store/memoize/src/cache-key.ts:24` builds the key as `` `${argKey}:${salt}` ``,
so the stored key is `1:2:v1`;
`package/kv-store/memoize/README.md:46` still reads `memoizedAdd.delete('1:v1');  // drop one entry by full cache key`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example deletes a key that matches no entry,
so the intended entry silently survives.

### Issue 1884

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/src/types.ts:90` still reads `` (e.g. `String(time % 3600000)` for hourly expiry) without recreating the memoized function. ``,
and `package/kv-store/memoize/README.md:19` still reads `` changing the salt without recreating the function (for example `String(time % 3600000)` for hourly expiry). ``
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who uses the suggested salt gets a new key on every millisecond,
so the memoized function never hits and each call recomputes.

### Issue 1885

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/package.json:5` still reads `"description": "Memoization for sync and async functions, backed by module-kv-store. Per-call salt cache keys, LRU eviction, and in-flight deduplication. Runtime-neutral."`,
while line 30 declares `"@monochromatic-dev/kv-store-core": "workspace:*"`,
and no package named `module-kv-store` exists in the workspace.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who looks for the named backing package finds none and must search the manifest for the real dependency.

### Issue 1889

Verdict:
`holds`.
Evidence:
`package/wc/app/README.md:174` still reads `` but a blank line that exists before end-of-text still counts (`'a\n\n'` is 2 lines). ``,
while `package/wc/app/src/stat/analyze.ts:73` filters the lines through `isBlankLine`,
`package/wc/app/src/page-stats.ts:96` titles the tile `Line count, excluding blank lines.`,
and `package/wc/app/src/stat/analyze.unit.test.ts:85` is named `excludes blank lines from the line count and treats them as separators only`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the README expects a blank line before end-of-text to count and gets a different number from the tool.

### Issue 1892

Verdict:
`holds`.
Evidence:
`.agents/skills/css/SKILL.md:30` still reads `` see `PHILOSOPHY.browser-support.md` at the repo root. ``,
and no file of that name exists at the root;
the baseline lives at `doc/philosophy/browser-support.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited path is not there,
so a reader following the pointer finds no file.

### Issue 1893

Verdict:
`no longer holds`.
Evidence:
commit `9bd54516b097` (file-enforcer owns repository and homepage in every package.json) regenerated the manifests,
and `package/caught-value/core/package.json:31` now reads `"url": "https://github.com/Aquaticats/Monochromatic.git"`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale owner spelling is already gone from the package manifest.

### Issue 1894

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-16-lookbehind-of-lookahead-superlinear-match.md:35` still reads `The three corpus patterns that first surfaced it,`,
and lines 37 to 40 list four of them,
ending with `(?<=(?= ))`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The four patterns stand on the same lines as the count word,
so a reader sees the actual set and is misled about no command or path.

### Issue 1895

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-19-fullmode-anchor-word-class-construction-cost.md:12` still reads `- Severity.`,
while every sibling file writes `- Severity:`
(for example `doc/audit/resharp-fuzz-2026-06-04/bug-22-fwd-prefix-rescan-quadratic-is-match.md:14`).
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The label and its text stay readable and the bullet punctuation misleads nobody.

### Issue 1896

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/dotnet-adjudication.md:53` still reads `bug-05 -- CRASHES.`,
line 64 reads `bug-09 -- compile-time cost the reference does NOT share.`,
line 80 reads `and PANICS at match time.`,
and line 107 reads `so rust supports a SUPERSET of the dotnet reference`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Rule `WR3` bans ALL CAPS emphasis,
and every sentence says the same thing to a reader.

### Issue 1897

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bench-compile-vs-match.md:7` still reads `This document uses HTML <table> elements for every numeric grid, by explicit precedent (doc/decision/zstd-cli-to-node-zlib.md), overriding the repo's usual MD5 "no markdown tables" convention.`,
and eighteen `<table>` elements stand from line 116 to line 752;
no decision record extends that exception to this file.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Rule `MD5` is broken by an exception nobody approved,
and the tables render for a reader all the same.

### Issue 1898

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/README.md:505` still reads `` The Lean formalization in `~/Downloads/extended-regexes` (Zhuchko, ``,
and the same live citation stands at `doc/audit/resharp-fuzz-2026-06-04/limits-and-recommendations.md:16`,
at `doc/audit/resharp-fuzz-2026-06-11/README.md:426`,
and at `doc/audit/resharp-fuzz-2026-06-11/lean-differential.md:12`,
with no in-place note naming the move that `doc/audit/resharp-fuzz-2026-06-19/lean-differential.md:12` records.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited path is not there,
so a reader who goes looking for the Lean formalization finds nothing and is not told where it moved.

### Issue 1899

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-22-fwd-prefix-rescan-quadratic-is-match.md:66` still reads `Hardened does not help (identical times:`,
followed at line 67 by `0.067 / 0.279 / 1.099 / 4.363 s),`,
against the default-config figures at lines 55 to 58 (0.068 / 0.279 / 1.093 / 4.417 s).
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both sets of numbers stand on the same page and the claim that hardened does not mitigate the blowup is right,
so the difference of about one percent misleads nobody.

### Issue 1900

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/regression-01-neg-lookahead-zerowidth-duplicate-findall-spans.md:12` still reads `twice (and three or more times for longer inputs)`,
while the file's own mechanism at line 129 registers the position under `` two distinct null states that both satisfy the `END` mask `` and pushes it twice.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must recheck the root cause on the same page to learn the real bound of two instead of three or more.

### Issue 1901

Verdict:
`holds`.
Evidence:
ALL CAPS emphasis remains across the eight files,
for example `doc/audit/resharp-fuzz-2026-06-11/README.md:46` reads `AND the reference agrees there is no match`,
`doc/audit/resharp-fuzz-2026-06-11/bug-12-findall-silent-leftmost-drop.md:129` reads `` bug-12 is a silent wrong `find_all` in EVERY build, ``,
and `doc/audit/resharp-fuzz-2026-06-11/lean-differential.md:76` reads `the FOCUS flag`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Rule `WR3` bans ALL CAPS emphasis,
and every sentence says the same thing to a reader.

### Issue 1902

Verdict:
`no longer holds`.
Evidence:
commit `6c45ae11e233` (bold instead of italic emphasis in eight prose spans) changed the three spots;
`doc/audit/resharp-fuzz-2026-06-11/verification-0.6.13.md:51` now reads `no **known** reproducer still fires`,
and `doc/audit/resharp-fuzz-2026-06-11/pristine-confirmation.md:71` reads `The shared **theme** is real`,
with line 72 reading `the **count** of separately-reproducible`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The three italic spans were rewritten as bold and no word changed.

### Issue 1903

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/verification-0.6.13.md:141` still ends `The 0.5.`,
line 142 starts `x runtime panic is gone;`,
`doc/audit/resharp-fuzz-2026-06-11/bug-10-findanchored-nonmaximal-span-vs-findall.md:28` still ends `` (`find_anchored` end ! ``,
and line 29 starts `` = `find_all` first-span ``.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The two rendered tokens read `0.5. x` and `! =`,
and a reader still recovers the version and the operator from the rest of the sentence.

### Issue 1904

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bug-12-findall-silent-leftmost-drop.md:121` still reads `((?!b)|ba)&(aa)*   -> panic at ldfa.rs:837          bug-11 (forward refuses proposed 0)`,
while the same file at line 83 gives the assert sites as `ldfa.rs:833/887/906`,
and `doc/audit/resharp-fuzz-2026-06-11/bug-11-ldfa-reverse-forward-null-mismatch.md:101` names 837 as the rejection point.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the claimed panic site must search `ldfa.rs` or line 83 of the same file for the real assert lines.

### Issue 1905

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/README.md:24` still reads `Thirteen findings on v0.6.12,`,
its tier lists at lines 104 to 120 end at `bug-13`,
while `doc/audit/resharp-fuzz-2026-06-11/bug-14-consumed-anchor-context-drop.md:10` records `In-subset soundness finding.` adjudicated 2026-06-11,
and `bug-14` occurs nowhere in the index.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the index must list the directory to find the finding the index omits.

### Issue 1910

Verdict:
`holds`.
Evidence:
`doc/decision/desktop-app-podman-build.md:88` still gives `mise run '//package/desktop-app/...:verify:container'`,
while `package/desktop-app` does not exist,
and the two packages the record names at line 5 (`package/terminal/app` and `package/music-player/desktop-app`) each carry a `verify:container` task,
at `package/terminal/app/mise.toml:325` and `package/music-player/desktop-app/mise.toml:453`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented command matches no package,
so a reader copying it gets an empty task set instead of the two container verifications.

### Issue 1912

Verdict:
`holds`.
Evidence:
`doc/decision/translation-repair-short-bench-share.md:73` still opens a bullet `` - `candidate-select-minimum.ts`: ``,
line 264 reads `` the weight a deciding bench needs (`selectionMinimum` in `candidate-select-minimum.ts`) is a separate rule, ``,
while no file named `candidate-select-minimum.ts` and no symbol `selectionMinimum` exists anywhere in the tree,
and `package/translation-repair/adjudication/README.md:61` to line 63 names `candidate-select-wire.ts`,
`candidate-select-decision.ts` and `candidate-select-count.ts` instead.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record anchors its rule to a file that is not there,
so a reader following the pointer finds nothing.
