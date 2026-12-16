# Review of documentation issues of round 038 of 098

This file reads the twenty open `documentation` issues of round 038 of 098
against `origin/main` at commit `1f7097afb2f5ca59a361bfb95dc2de61d7bf0ab7`
(2026-12-15).
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Each entry states the verdict,
the evidence read at `origin/main`,
whether a real run met the state the issue describes,
and what is lost while the issue stays.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 3493

Verdict:
`no longer holds`.
Evidence:
commit `810f3057f8` joined the split hostname,
and `package/ssg/aquati.cat/README.md:98` now reads:
"(requires `gh` auth and an `origin` remote on github.com).".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The break rendered "github. com" but the host was obvious and no instruction changes.

### Issue 3503

Verdict:
`holds`.
Evidence:
`package/caught-value/core/src/index.ts:37` and `:57` still read:
`return String(value,);`,
neither TSDoc block has an `@throws`,
and `package/caught-value/core/README.md:13` still reads:
"Those hooks can execute caller-defined behavior,",
with no mention that a conversion with no hook throws `TypeError`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller passing `Object.create(null)` in an error path gets an unexpected `TypeError`
instead of the documented caught-value text.

### Issue 3519

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/source/src/handler/bash-output-filter/validation.unit.test.ts:38` still carries the comment:
"// hasFileRedirect:
indexOf('>') walk + nested skipWs recursion",
and `:68`,
`:98`,
`:128` still name `hasHeredoc`,
`hasTtyContainerInvoke` and `hasBunBuild` recursions,
while `validation.ts:400` delegates to `analyzeShellCommand`;
`git grep` finds `hasFileRedirect` only in those comments.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the comments searches for removed helpers instead of the shared analyzer.

### Issue 3520

Verdict:
`no longer holds`.
Evidence:
commit `440922ddcd` added the skill mention to rule `DL3`,
and `AGENTS.md:1941` to `:1942` now reads:
"each get their own `doc/troubleshooting/<topic>.md` that turn,
via the `troubleshooting-doc` skill;",
while `AGENTS.md:1958` to `:1959` reads:
"Repo-wide runbooks:
`doc/runbook/<topic>.md`;".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The philosophy note now matches `AGENTS.md` and no reader is misled.

### Issue 3525

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/src/main.rs:139` still reads:
"// The decided policy:
`--proportional [metadata.jsonl]` evaluates it on the corpus and",
which routes at `:142` to `report_proportional`,
while `main.rs:32` reads "/// The superseded stage-two proportional policy replayed on the corpus.",
`report_proportional.rs:1` says "The superseded stage-two proportional policy replayed on a corpus.",
and `proportional.rs:1` says "//!
The decided policy:".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must compare modules and commits to learn which policy is current.

### Issue 3526

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/src/search.rs:38` still reads:
"///  the count is fixed by the policy (14);",
while `search.rs:43` takes `window_count: usize` as a parameter,
and `main.rs:92` reads `const WINDOW_COUNTS: &[usize] = &[14, 20, 28, 40];`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must open `main.rs` to learn the count is swept four ways rather than fixed.

### Issue 3527

Verdict:
`holds`.
Evidence:
at `package/music-player/truepeak-core/Cargo.toml:72` the comment says "Pinned to the 0.8 line",
against the generated floor at `:106`,
which reads `turso = { version = ">=0.8.4", default-features = false }`;
and at `:91` the comment says "is the plain caret `2.1.4` that the owner chose",
against the generated floor at `:107`,
which reads `twox-hash = { version = ">=2.1.5", default-features = false }`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer bumping floors from the comments would write constraints the floor table contradicts.

### Issue 3529

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core/src/probe_tests.rs:158` still carries the comment:
"// measure_window reads exactly one window from the current position.",
the test at `:160` asserts only `assert!(peak >= 0.7);` at `:164`,
while `probe.rs:64` to `:70` feeds whole chunks until `fed >= window_frames`,
so a read can overshoot by up to one chunk,
as `probe_tests.rs:69` sets `CHUNK_FRAMES` to 4.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A future reader trusts the "exactly" claim and must read `measure_window` to learn the overshoot.

### Issue 3536

Verdict:
`holds`.
Evidence:
`package/done/app/src/server/api/tasks.ts:61` and `package/done/app/src/server/api/timer.ts:29`,
both still carry the same `@mutates` line:
"@mutates options - `Fetch commit 586cd2a4 Response.json serializes data and reads response initialization`",
followed at `:62` and `:30` by:
"may invoke serialization hooks reachable from `options.payload`.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot get the contract from the garbled sentence and must read the implementation.

### Issue 3538

Verdict:
`holds`.
Evidence:
`package/done/app/src/lib/ai/client.ts:152` still reads:
"Rejects when {@link isRateLimited},
and otherwise calls {@link recordRequest}",
the next line at `:153` says "Returns an error result rather than throwing",
and `:168` to `:173` returns:
`{ ok: false, error: 'Rate limit exceeded: try again in a moment' }`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The opening contract contradicts the next line and the body,
so a caller must read the code to know it never rejects.

### Issue 3540

Verdict:
`holds`.
Evidence:
`package/done/app/src/client/styles-panel.ts:111` and `:112` set top corner radii on `.new-task-panel`,
and `:115` sets `'box-shadow'`,
while `package/done/app/PLAN.md:1105` to `:1108` still reads:
"No shadows,
no gradients,
no border-radius on cards;
deliberately bare-bones".
`package/done/app/TODO.figma-audit.md:295` "Color and theming" still omits any elevation exception.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A designer must check the styles to learn whether the bare-bones rule still stands.

### Issue 3541

Verdict:
`holds`.
Evidence:
`package/music-player/design/decisions.md:2692` to `:2693` still renders "or open a folder i",
then a separate list item "- nstead.",
and the same artifact remains at lines 2942,
3161,
3179,
3234,
3287,
3297,
3363 and 3398,
which read `- asks`,
`- lock`,
`- rules`,
`- file`,
`- tooltip`,
`- Latin,`,
`- element,` and `- is a true gray.` as the last one.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The phantom bullets break rule `MD8` in layout only and the sentence stays reconstructable.

### Issue 3543

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:2991` still reads:
"- [ ] Auto-play on select defaults to on (D133,",
despite released text at `:3013`,
and `:3022` still reads:
"- [ ] Android notification sounds pause the player instead of ducking (2026-10-22,",
despite:
"Done as D134 (commit `5c57f658aa`,
released in 0.1.13)",
at `:3030` to `:3031`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A next session reading the queue must re-verify release state and may redo or re-report released work.

### Issue 3544

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:2328` still reads:
"but the rail-seam divider is white (D34).",
while `package/music-player/design/decisions.md:1103` reads:
"Keep the 1dp letter-rail boundary in dynamic `outlineVariant`;",
and `:1115` lists "a white rail line,"
as rejected.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the summary paints the rail seam white,
the treatment final D34 rejects.

### Issue 3545

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:3052` still reads:
"Add `MXQ` to `AGENTS.md` and generated `CLAUDE.md`:",
with no in-place note of the move,
`AGENTS.md` and `CLAUDE.md` contain no `MXQ`,
and the rule lives at `.agents/skills/visual-design-review/SKILL.md:28`,
after `doc/planning/agents-md-optimization.md:187` lists it as skill-bound.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the record greps `AGENTS.md` and `CLAUDE.md` and must search elsewhere for the rule.

### Issue 3546

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:2577` to `:2581` still opens section 5 with:
"0.
**Get the two open picks** (light separation,
secondary text)",
and "do not start light-theme work on the other surfaces until 11a is answered,",
while `HANDOFF.md:2293` reads "The two theme picks are closed;",
and `decisions.md:1093` and `:1119` settle them as D34 and D35.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A next session follows section 5,
re-asks an answered question and re-blocks light-theme work.

### Issue 3547

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:3482` still reads:
"`AGENTS.md` rule `PFG` now prevents minimum padding from being reinterpreted as a reducible fallback",
with no in-place note of the move,
`AGENTS.md` and `CLAUDE.md` contain no `PFG`,
and the rule lives at `.agents/skills/visual-design-review/SKILL.md:55`,
after `doc/planning/agents-md-optimization.md:185` lists it as skill-bound.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for `PFG` in `AGENTS.md` concludes the rule is gone and must search for it.

### Issue 3548

Verdict:
`holds`.
Evidence:
`package/music-player/design/HANDOFF.md:6125` to `:6128` still holds the failure:
a script put ImageMagick's `identify` subcommand after processing options,
ImageMagick reported `no decode delegate for this image format 'identify'`,
and the verified workaround uses `magick <image> -format ... info:`;
`git grep -i "decode delegate" origin/main -- doc/` finds nothing,
and the one ImageMagick entry covers a font warning instead.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A future session repeating the invocation searches `doc/troubleshooting/` and must rediscover the workaround.

### Issue 3549

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:27` still reads "66 files in **candidates/**.",
while `candidates/` at `origin/main` holds 96 `.dc.html` files,
plus `artists.js`,
`buckets.js`,
`support.js` and the `_ds/` token sheets.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader gauging archive coverage from the count must enumerate the directory to learn the true figure.

### Issue 3551

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:368` still lists only "<td>**dbtp-a/b/c**</td>",
with no `dbtp-abc` row,
while `package/music-player/design/candidates/dbtp-abc.dc.html` exists,
with its three-treatment caption at `:96`;
and the sibling comparisons `light-abc` at `candidates.md:347` and `dark-ab` at `:363`,
are both cataloged.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader working from the catalog must search the directory to learn the comparison file exists.
