# Round 086 of 098 documentation issues with classes

This file records the reading of twenty open documentation issues of the 2026-10-31 repository review against `origin/main` at commit `0f342f5639` on 2026-12-15.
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

### Issue 5704

Verdict:
`holds`.
Evidence:
`doc/audit/fallow-tools.md:412-426` still reads "The `fallow audit` (delta-since-base) workflow does **not** work in this repo as of 2026-04-28 because the repo root contains empty files named `HEAD`,
`config`,
`hooks`,
`objects`,
and `refs`" and "Until then,
the periodic full-snapshot task is the only available shape.",
with no resolution note;
none of those five names exists at the checkout root,
and `git ls-tree --name-only origin/main` lists none of them.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader adopting the tool today is told the delta workflow is blocked and only a full snapshot exists,
when the stated blocker is gone.

### Issue 5706

Verdict:
`holds`.
Evidence:
`doc/audit/file-manager-sticky-flow.md:50` still reads "a parent aligns with its FIRST child,",
line 51 reads "and a later sibling starts below the previous sibling's WHOLE subtree.",
and the other seven caps spots still stand at lines 89,
194,
233,
399,
464,
484,
and 493,
line 464 reading "most of the win was available WITHOUT leaving GTK,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps emphasize the same facts the surrounding prose states and mislead nobody.

### Issue 5707

Verdict:
`holds`.
Evidence:
`doc/audit/flagged-slice-replacement-rate.md:3` still reads "The reading `#107` waited on.",
line 46 reads "which is the quantity `#107` cares about:",
and line 104 still asks whether per-slice judging condemns the archive for a relocation it cannot see,
with no note that repository issue `#107` is an unrelated dependency-audit issue.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the `#107` pointer reaches an unrelated closed issue instead of the subject the document credits.

### Issue 5708

Verdict:
`holds`.
Evidence:
`doc/audit/generalize-ssg-plan.md:53-54` still reads "The migration to `module-i18n-compose` is decided and built;
and Phase 6 (the `ssg-test` migration) is the pending step.",
line 106 reads "It actually imports `i18nObject` and `locales` from the generated `i18n-util.ts` (the file being deleted).",
and line 126 reads "It omits `src/i18n/`;",
with no resolution note;
the migration has landed (`package/ssg/aquati.cat/package.json:12` names `"@monochromatic-dev/i18n-compose-core": "workspace:*"`,
`package/ssg/aquati.cat/src/i18n/index.ts:18` imports it),
and `package/ssg/aquati.cat/src/i18n-util.ts` and `package/ssg/aquati.cat/src/pages/index.ts` do not exist on `origin/main`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The audit sends a contributor to finish a migration that already landed and cites files that are not there.

### Issue 5709

Verdict:
`holds`.
Evidence:
`doc/audit/generalize-ssg-plan.md:139` still reads "`src/lib/git-dates.ts:97,262` call `findMiseMonorepoRootCached()`,",
`git grep findMiseMonorepoRootCached origin/main` finds no source file,
and `package/ssg/aquati.cat/src/lib/git-dates.ts:245` and `:545` now call `findRootCached({ marker: MISE_MONOREPO, },)` since commit `80302aa1f6`,
while line 97 holds `function isDigits(value: string,): boolean {`,
with no note in the audit.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader checking the defect's evidence at the cited lines finds no such call and cannot verify the claim.

### Issue 5711

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-20-findanchored-ignores-leading-begin-assertion.md:33` still reads `assert_eq!(re.find_all(hay).unwrap(), vec![/* 1..2 */]);     // correct: matches at 1:2`,
whose expected vector holds only a comment and so is empty while `find_all(hay)` returns a match.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Running the reproducer as written fails at the assertion the document labels correct,
before the documented `FAILS` line is reached.

### Issue 5712

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-27-word-boundary-nullability-flipped-on-empty-under-composition.md:29` and `:31` still read `// FAILS: true` and `// FAILS: false`,
its table at lines 45 to 50 still marks six rows `(WRONG, expected false)` or `(WRONG, expected true)`,
`doc/audit/resharp-fuzz-2026-06-04/regression-01-neg-lookahead-zerowidth-duplicate-findall-spans.md:41` still reads `WRONG: 1:1 emitted twice`,
and `doc/audit/resharp-fuzz-2026-06-04/code-quality.recommendations.md:7` still reads `Observations worth raising that do NOT clear`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps emphasize the same facts the prose around them states and mislead nobody.

### Issue 5713

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/dotnet-adjudication.md:64` still reads "compile-time cost the reference does NOT share.",
line 80 reads "rust accepts a lookaround-in-union pattern and PANICS at match time.",
and line 107 reads "so rust supports a SUPERSET of the dotnet reference".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps emphasize claims the surrounding prose already states and mislead nobody.

### Issue 5715

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/src/index.ts:7-8` still reads "A stored `undefined` is treated as a miss,
so `undefined`-returning functions recompute on every call.",
and `package/kv-store/memoize/README.md:28-29` still reads "A stored value of `undefined` is indistinguishable from a cache miss,"
and "so functions returning (or resolving to) `undefined` recompute on every call.";
`package/kv-store/memoize/src/memoize.ts:28-29` reads "Cache misses are signalled by the {@link ABSENT} sentinel returned from the store,
so any stored value,
including `undefined` or `null`,
is distinguishable from a miss and is cached.",
and tests at `package/kv-store/memoize/src/memoize.unit.test.ts:248` and `package/kv-store/memoize/src/memoize-async.unit.test.ts:388` are named "undefined return value is cached and recomputes once" and "undefined resolution is cached and recomputes once".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The package documentation states that a memoized `undefined` result is never cached while the code caches it.

### Issue 5717

Verdict:
`holds`.
Evidence:
`doc/planning/choosing-technology-skill.md:1438` still reads "Add a `verify:skill-mirrors` task with inline `node -e` logic.",
lines 1479 to 1482 still prescribe "mise run lint:markdown" four times,
lines 1462,
1468,
1483 and 1569 still rely on `verify:skill-mirrors`,
`git grep` over `origin/main` finds neither task in any `mise.toml`,
and the document carries no note of their removal.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader running the Phase 7 and Phase 8 commands gets a task that does not exist.

### Issue 5720

Verdict:
`no longer holds`.
Evidence:
commit `4ee0920d8b` added the note;
`doc/planning/cli-git-merge-with-staged-index.md:14-16` now reads "Status:
implemented on 2026-10-29,
on the branch `worktree-agent-afb65bb9babbe8ffa`.",
and lines 18 to 24 record that merge commit `81b7fd690f` brought it to `main` and that the deviation ships "with the user's veto still open,
not with a decision it waits for."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale status and the pending-decision reading are both resolved in the present text.

### Issue 5724

Verdict:
`holds`.
Evidence:
`doc/planning/coverage-wire-rerun-trade.md:12` still reads "`#106` records a measured weakness in the coverage prototype.",
lines 45,
66,
71,
143 and 182 still cite `#106`,
line 198 reads "The task tracker carries the cost run as `#114`.",
and the document holds no note that both numbers resolve to unrelated tracker issues.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following `#106` or `#114` reaches unrelated issues instead of the recorded evidence.

### Issue 5727

Verdict:
`holds`.
Evidence:
`doc/runbook/standards-review-gate.md:37` still reads "Every term below is operational;".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The terms follow under the `Definitions` heading and a reader is not misled.

### Issue 5728

Verdict:
`holds`.
Evidence:
`doc/runbook/release-the-music-player.md:576` still reads "Back up the new keystore and passwords as described above.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the key-rotation steps must search the runbook for the backup procedure this step does not name.

### Issue 5730

Verdict:
`holds`.
Evidence:
`doc/runbook/forbidden-strings-out-of-band-rules.md:143` still reads "unbounded quantifiers) do not load under the strict `0.2.0` loader and must be ported once.";
`package/forbidden-strings/cli/Cargo.toml:3` reads `version = "0.6.2"`,
`package/forbidden-strings/core/Cargo.toml:3` reads `version = "0.1.2"`,
and no file under the forbidden-strings packages names `0.2.0`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must search the history to learn that `0.2.0` names an earlier release of the CLI.

### Issue 5731

Verdict:
`holds`.
Evidence:
`doc/runbook/helium-white-video-vulkan-wayland.md:55-58` still lists four bare bold labels as bullets,
"- **Vulkan**",
"- **Skia Graphite**",
"- **Hardware-accelerated video decode**",
and "- **Force enable WebGPU interop**",
and lines 167 to 174 still pair each flag with a bold value as "- **Vulkan**:"
followed by "**Enabled**".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The flags and their values remain legible and a reader is not misled.

### Issue 5737

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/source-url.ts:74` still reads "@returns true when {@link value} is a plain object (non-null,
non-array)",
while lines 76 to 78 read `function isRecord(value: unknown,): value is Record<string, unknown> {` and `return ((typeof value) === 'object') && (value !== null);`,
which accepts arrays.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The contract promises that arrays are rejected,
so a caller relying on the narrowing treats an array as a record.

### Issue 5738

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/build.ts:44` still reads `console.error('[doodle-widget] building...',);`,
line 119 reads ``console.error(`[doodle-widget] wrote ${``,
and `package/doodle-widget/app/src/source-url.ts:64` reads ``console.error(`[doodle-widget] git remote unavailable; using fallback repository URL: ${String(error,)}`,);``.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The diagnostics still reach stderr and only depart from the tagged-logger rule.

### Issue 5739

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/client/require-context.ts:20` still reads `const ctx = requireCanvasContext(document.querySelector('canvas')!);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example runs correctly and only models the non-null assertion that rule `PP5` replaces.

### Issue 5741

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/style-tokens.ts:146` still reads `/* oxlint-disable typescript-eslint/no-unsafe-type-assertion -- branded CssValue requires assertion from template string */`,
closed at line 153,
and `git grep` finds no `.md` record citing this site;
`doc/audit/oxlint-unused-disable-directives.md` only counts directives repo-wide.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression's one-line reason stands beside it and only the required rule `LN3` document is missing.
