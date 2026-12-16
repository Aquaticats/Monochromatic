# Round 006 of 098: open documentation review issues read against today's tree

This file records the 20 issues of round 006 of 098 labelled `documentation` read against `origin/main` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- Verdict:
  18 `holds`,
  2 `no longer holds`,
  0 `cannot tell`.
- Real run:
  1 `met by a run`,
  19 `a reader's observation`.
- Lost while it stays:
  8 `a wrong result`,
  2 `time`,
  10 `nothing a user meets`,
  0 `work`.

## Entries

### Issue 1994

Verdict:
`no longer holds`.
Evidence:
commit `0c0ddb7259` replaced the relative pointer,
and `doc/planning/depot-expanded-ci-rollout.md:477-478` now reads
"they are recorded in the sections from `Purpose and accepted constraints` to `Verification`,
or remain explicitly open."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wording departs from rule `WR5` and misleads nobody.

### Issue 1997

Verdict:
`holds`.
Evidence:
`doc/planning/ide-gpu-snapshot-harness.md:400` still reads "Those reasons are below.",
`:26` reads "the text below keeps the names as they were when it was written.",
and `:442` reads "they reach a window through the fixtures above and so through an install."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wording still points readers by relative position and misleads nobody about what the text says.

### Issue 1998

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:920` still reads "as above,",
`:933` reads "Merge procedure for all four as above,",
and `:2085` reads "not started (an agent slot frees when one of the above reports;".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wording still points readers by relative position and misleads nobody about the procedure.

### Issue 1999

Verdict:
`holds`.
Evidence:
`doc/planning/oxlint-warm-sweep-attribution.md:268` still heads a section "### Where the time went at 1m50.7s,
before any of the changes above",
and `:1647` now names its heading while this relative pointer remains.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wording still points readers by relative position and misleads nobody.

### Issue 2000

Verdict:
`holds`.
Evidence:
`doc/audit/depot-change-stream-2026-10-15.md:227-228` still links
"the [Windows workflow](../../.github/workflows/music-player-windows.yml),"
and "the [Alpine workflow](../../.github/workflows/music-player-alpine.yml),";
neither file exists at `origin/main`,
and no in-place note names `music-player-release.yml` there.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following either relative link gets a path that is not there.

### Issue 2001

Verdict:
`no longer holds`.
Evidence:
commit `592d78b143` moved the tree and added the note at `doc/audit/tech-pnpm-store-loader-vet-2026-10-18.md:9-13`,
which reads "Moved 2026-10-29 by the generic package category elimination"
and "`package/dev-script/catalog-tighten.matrix` is now `package/dependency-catalog/cli-tighten.matrix`;",
with the sibling rename on the next line;
both current paths exist.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
While the note was missing,
a reader following the links looked for moved paths that were not there.

### Issue 2002

Verdict:
`holds`.
Evidence:
`doc/planning/file-enforcer-rust-rewrite.md:302` still reads
"The decision record draft is [`file-enforcer-rust-rewrite-decision.md`](file-enforcer-rust-rewrite-decision.md);",
the target does not exist at `origin/main`,
and the current record is `doc/decision/file-enforcer-rust-rewrite.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the link gets a path that is not there.

### Issue 2006

Verdict:
`holds`.
Evidence:
`package/fs-id/core/src/resolve-fs-id.ts:2` still reads
"Memoized filesystem identity orchestration and production effect adapters.",
while `:256-257` reads "Each call resolves platform identity afresh after canonicalization."
and "Avoiding cross-call memoization prevents a volume replaced at the same path from inheriting stale identity.",
and `package/fs-id/core/README.md:79` says "It intentionally does not memoize across calls:".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The module doc tells a reader the resolver is memoized,
the opposite of the package's fresh-observation guarantee.

### Issue 2007

Verdict:
`holds`.
Evidence:
`package/fs-id/core/src/resolve-fs-id.unit.test.ts:415` still reads "//region Dispatch and memoization",
and `:454` and `:512` still read "Memoized resolver."
on tests that verify independent and retried fresh resolution.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer reading the tests looks for memoization the resolver does not have and must check the implementation to learn fresh observation is what they verify.

### Issue 2020

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/cost-dismissal/.claude-plugin/plugin.json:2` and `:4` still name
"cost-dismissal" and version "0.0.1",
and `.claude-plugin/marketplace.json:11-84` still lists nine plugins without cost-dismissal;
`:3` now reads "Turned off on 2026-12-02 and registers no hook event;
when on,
it shadow-records cost dismissals found in the session's thinking blocks,
locally and as metadata only."
and `:8` reads `"hooks": {}`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The plugin is deliberately turned off and registers no hook event,
so the missing catalog entry costs nobody a working plugin.

### Issue 2021

Verdict:
`holds`.
Evidence:
`.agents/skills/css/SKILL.md:29-30` still reads "Single source of truth for the browser baseline:"
and "see `PHILOSOPHY.browser-support.md` at the repo root.";
no such root file exists,
and the document stands at `doc/philosophy/browser-support.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the skill's pointer gets a path that is not there.

### Issue 2022

Verdict:
`holds`.
Evidence:
`.agents/skills/project-code-review/PHILOSOPHY.md:86-90` still reads "The description is intentionally terse:",
"\"Review code.\"",
"The skill name `code-review` is the primary trigger signal,",
and "Users invoke it via `/code-review` or by asking to \"review code.\"";
`.agents/skills/project-code-review/SKILL.md:2-3` names it `project-code-review`
with description "Review code according to project standards".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document gives a stale skill name and slash command,
so a reader follows a wrong instruction.

### Issue 2024

Verdict:
`holds`.
Evidence:
`.agents/skills/runbook/copilot-review-draft-pr.md:33` still reads
"`gh pr view <n> --json isDraft` shows `\"isDraft\": true`.",
while the issue's live probe showed gh printing compact JSON
and `.agents/skills/runbook/SKILL.md:265` records the compact form `{\"isDraft\":true}`.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
A reader checking the documented expected string against real gh output sees a mismatch that is an instruction error.

### Issue 2025

Verdict:
`holds`.
Evidence:
`.agents/skills/runbook/copilot-review-draft-pr.md:12` still reads "The review *request*,",
`.agents/skills/dum-dum-non-ts/SKILL.md:242` reads "What this trades away is repetition of the *explanation*,",
`:310-312` reads "- **Gotcha** *(optional,"
and "* one line warning the reader",
and `.agents/skills/project-code-review/PHILOSOPHY.md:37` reads "The skill *is* the reference material".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The italics depart from rule `WR3` and mislead nobody.

### Issue 2026

Verdict:
`holds`.
Evidence:
`.agents/skills/troubleshooting-doc/SKILL.md:96`,
`:243`,
`:245`,
`:298` and `:836` still write the range as "1-5",
for example "### Auto-prototype when constraints 1-5 hold or sorta-hold".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The hyphenated range departs from rule `WR2` and misleads nobody.

### Issue 2027

Verdict:
`holds`.
Evidence:
`.agents/skills/troubleshooting-doc/SKILL.md:31-32` still reads
"until doc/troubleshooting/<topic>."
then "md exists."
on the next line,
splitting the path token and leaving it unbackticked.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The line break departs from rules `MD1` and `WRP` and misleads nobody.

### Issue 2028

Verdict:
`holds`.
Evidence:
`.agents/skills/css/SKILL.md:125-131` still forbids shorthands through
"No shorthand properties that combine unrelated axes or sub-properties:"
listing `margin`,
`padding`,
`border`,
`background` and not `outline`,
while `:203-205` still shows `outline: 2px solid var(--color-focus);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example and the stated shorthand rule disagree,
and the CSS it shows still works.

### Issue 2029

Verdict:
`holds`.
Evidence:
`.agents/skills/troubleshooting-doc/SKILL.md:672` still says "2 after 20 consecutive `gh` failures."
and `:693` says "// 2 = too many consecutive gh failures.",
while `:752-755` increments `failures` in a catch around reads,
parsing and checks
and exits 2 when `failures >= 20`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The skill says exit 2 means 20 `gh` failures while the code exits 2 after any 20 exceptions,
giving a reader the wrong cause.

### Issue 2038

Verdict:
`holds`.
Evidence:
`doc/planning/which-lane-ships.md:37` still reads "RECORDED SO IT IS NOT RE-DERIVED AS A FINDING:",
`:58` "FIRST,",
`:97` "WHAT WOULD HAVE TO BE CHECKED FIRST,",
`:115` "THE IDEA:",
`:135` "READING WHAT IT COUNTED KILLED IT.",
and `:238` "THE RECOMMENDATION IN `## The option that fits what already exists` therefore stands,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS emphasis departs from rule `WR3` and misleads nobody.

### Issue 2039

Verdict:
`holds`.
Evidence:
`doc/planning/tsdown-removal.md:219` still reads under "Open items":
"- Bump rolldown catalog floor to `>=1.2.0` once the age gate clears.",
while `pnpm-workspace.yaml:187` already pins `'rolldown': '>=1.5.0'`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the Open items list must check the catalog to learn the floor bump already landed,
repeating a step the record still calls pending.
