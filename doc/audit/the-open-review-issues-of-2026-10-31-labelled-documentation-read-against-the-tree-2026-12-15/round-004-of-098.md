# Round 004 of 098, documentation issues, checked against origin/main

This file records the review of 20 open `documentation` issues of round 004 of 098 against the tree
at `origin/main` commit `b029a30ef9abf67b598fcc4fefdfbb124b09bcd2`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
Each entry gives a verdict,
the evidence read at `origin/main`,
whether the issue's own evidence shows a real run met the state,
and what is lost while the issue stays open.
The run changed nothing in the repository and posted nothing to GitHub.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 1949

Verdict:
`holds`.
Evidence:
The hard wraps that split dotted identifiers,
package names and URLs remain at `origin/main`:
`doc/philosophy/tool-choices.md:36` reads "published to both npm and JSR (use npm `dev` tag for 1."
with line 37 "x)";
`doc/philosophy/tool-choices.md:207` reads "Bun."
with line 208 "serve() absorbs framework optimizations over time";
`doc/philosophy/tool-choices.md:291` reads "h3 v2 is in RC (v2.0.1-rc."
with line 292 "16 as of 2026-03-09).";
`doc/philosophy/tool-choices.md:418` reads "- Rolldown 1.0 stable ships (currently rc."
with line 419 "  6 as of 2026-02-26).";
`doc/philosophy/agents.md:459` reads "\"express 4."
with line 460 "x is supported (verified by reading the package's README at the cloned repo)\".";
`doc/philosophy/vm-dev-environment.md:52` reads "Terra (developer.",
line 53 "fyralabs.",
line 54 "com/terra) lagged behind a Fedora release,";
`doc/philosophy/vm-dev-environment.md:163` reads "... llama."
with line 164 "cpp + all cargo-installed tools = 15-20+ GB image before conversion.";
`doc/philosophy/vm-dev-environment.md:356` reads "lazy."
with line 357 "nvim).".
Every cited line moved
(for example `tool-choices.md:38` to line 36,
`agents.md:464` to line 459,
`vm-dev-environment.md:369` to line 356),
but the wrapping defect stays in the text.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rendered Markdown joins each split token with a space,
so a reader who copies the URL `developer. fyralabs. com/terra` or the version `v2.0.1-rc. 16`
gets a path or value that is not there.

### Issue 1950

Verdict:
`holds`.
Evidence:
`doc/philosophy/agents.md:269` still reads "This is the test-tooling instance of the general rule above";
`doc/philosophy/agents.md:302` still reads
"The explanatory \"why/how\" for each rule below was moved here so `AGENTS.md` keeps only the terse enforceable rule,";
`doc/philosophy/secrets.md:104` still reads
"The backup-scope argument above depends on the identity staying at that out-of-scope path;".
The cited `secrets.md:113` moved to line 104,
and `agents.md:269` and `agents.md:302` stayed at the same lines.
`AGENTS.md:1841` still carries rule `WR5`,
which bans pointing by relative position.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointers break rule `WR5` and mislead nobody:
the target of `agents.md:269` is named on the next line,
`agents.md:302` heads the section that follows,
and `secrets.md:104` points at the paragraph immediately before it.

### Issue 1951

Verdict:
`holds`.
Evidence:
`doc/philosophy/documentation.md:16` reads
"The repository root keeps only the files tools and newcomers expect there:",
followed by `README.md`,
`SECURITY.md`,
`AGENTS.md`,
`CLAUDE.md` and `LICENSES/` at line 20.
`LICENSE` exists at the root
(`git ls-tree --name-only origin/main` lists `LICENSE`)
and appears nowhere in that list or elsewhere in `doc/philosophy/documentation.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The paragraph is an incomplete enumeration of root files,
and no command,
path or instruction in it fails or misleads a reader.

### Issue 1952

Verdict:
`holds`.
Evidence:
`doc/philosophy/browser-support.md:3` still reads "## Firefox ESR 140 (June 2025)".
Mozilla's release notes page `https://www.firefox.com/en-US/firefox/140.0/releasenotes/`
dates Firefox 140.0 to the release channel on 2025-06-24,
while its ESR page `https://www.firefox.com/en-US/firefox/140.1.0/releasenotes/`
dates the first offering of 140.1.0 to ESR channel users on 2025-07-22,
so the heading misdates the ESR offering as June 2025 as the issue says.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A heading date about a past ESR browser release is neither an instruction nor a path a reader acts on,
and the feature list under it is unaffected.

### Issue 1953

Verdict:
`holds`.
Evidence:
`doc/philosophy/tool-choices.md:34` still reads "- <!-- TODO: deprecate Optique --> `@optique/core`,"
and line 35 "  <!-- TODO: deprecate Optique --> `@optique/run`:",
while `pnpm-workspace.yaml:90` still pins `'@optique/core': '>=1.4.0'`
and line 92 `'@optique/run': '>=1.4.0'`.
The TODO comments carry no issue link or date.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The TODO markers are HTML comments invisible on the rendered page,
and only maintenance tracking is left undone.

### Issue 1956

Verdict:
`holds`.
Evidence:
`doc/audit/line-structure-loss-when-a-replacement-ships.md:266` still reads
"- `wrapReplacementText` is NEVER applied to a line-structured slice,".
The cited line number is unchanged.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS word departs from rule `WR3` and misleads nobody.

### Issue 1957

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-settle-path-run-and-corpus-wide-census.md:396`
still reads "ONLY TWO OF THE FOUR `no-reader-available` VERDICTS ARE STUBBORN REFUSALS.".
The cited line moved from 405 to 396.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS sentence departs from rule `WR3` and misleads nobody.

### Issue 1958

Verdict:
`holds`.
Evidence:
`doc/audit/relocation-signature-at-flagged-slices.md:233` still reads "EVERY RELOCATION PAIR IN THE POOL IS ADJACENT.".
The cited line moved from 236 to 233.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS sentence departs from rule `WR3` and misleads nobody.

### Issue 1959

Verdict:
`holds`.
Evidence:
`doc/audit/rendering-audit-settled-population.md:101` still reads
"EVERY delivery row in the translate lane is `decided`.",
and line 281 still reads "EVERY corroborated archive defect is in `zheermao101`.".
The cited lines moved from 98 and 261.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 1960

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/README.md:338` still reads
"EVERY trust0 disagreement reduces to a known root cause:",
and line 383 still reads "arm-bug-01 remains the ONLY arch-specific finding (a SIMD-prefilter bug,".
The cited lines moved from 453 and 513.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 1961

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bug-12-findall-silent-leftmost-drop.md:129` still reads
"bug-12 is a silent wrong `find_all` in EVERY build,".
The cited line moved from 152 to 129.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS word departs from rule `WR3` and misleads nobody.

### Issue 1962

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/bug-find-all-false-negative-inter-end-anchor-alternation.md:124`
still reads "Earlier reading (in the first commit of this doc) was WRONG:".
The cited line moved from 146 to 124.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS word departs from rule `WR3` and misleads nobody.

### Issue 1963

Verdict:
`holds`.
Evidence:
`doc/audit/straggler-grace-remeasure.md:185` still reads "EVERY DECLINE IN BOTH RUNS WAS `declined-indecision`,".
The cited line moved from 220 to 185,
and the issue's comment of 2026-10-31 repeated the body
and added that 30 other ALL CAPS lines and several labeled-point bullets stand in the same file;
today the file still holds those ALL CAPS lines,
for example line 12 "VOICE LOSS FELL BY ABOUT THREE AND A HALF TIMES,"
and line 185 quoted in this entry.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 1964

Verdict:
`holds`.
Evidence:
`doc/audit/the-damage-no-instrument-was-catching.md:19` still reads "EVERY INSTRUMENT IN THIS PACKAGE MISSED IT.",
and line 192 still reads "On the slice alone the deletion looks CORRECT.".
The cited lines moved from 20 and 198.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 1965

Verdict:
`holds`.
Evidence:
`doc/audit/translation-repair-lane-budget.md:329` still reads "    EVERY entry fits at every width.".
The cited line moved from 367 to 329.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS word departs from rule `WR3` and misleads nobody.

### Issue 1966

Verdict:
`holds`.
Evidence:
`doc/audit/translation-repair-output-reading-20260826.md:39` still reads
"-   EVERY DEFECT IS TRACED INTO THE ARTIFACT before it is filed.".
The cited line moved from 40 to 39.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 1967

Verdict:
`holds`.
Evidence:
`doc/audit/translation-repair-package-audit-findings-provider-slice.md:37` still reads
"`:389` releases one slot (`using slot = heldSlot(...)`) on EVERY Synthetic call in `callOn`;".
The cited line moved from 39 to 37.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS word departs from rule `WR3` and misleads nobody.

### Issue 1968

Verdict:
`holds`.
Evidence:
`doc/planning/one-sided-pairing-census.md:285` still reads
"whether to close the run at EVERY unpaired target block",
line 387 still reads "ONLY A SUPPLIED PAIRING DECLINES.",
and line 393 still reads "ONLY A PAIRING THAT PLACED EVERY ORIGINAL DECLINES.".
The cited lines moved from 292,
394,
and 400.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 1969

Verdict:
`holds`.
Evidence:
`doc/planning/the-lane-contest.md:176` still reads "EVERY OTHER MODEL-FACING STAGE WAS ALREADY GIVEN THIS.".
The cited line moved from 203 to 176.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS sentence departs from rule `WR3` and misleads nobody.

### Issue 1970

Verdict:
`holds`.
Evidence:
`doc/planning/the-third-rendering-artifact-terminals-and-renamed-keys.md:388` still reads
"dropped them on EVERY run rather than only on a resume.".
The cited line moved from 409 to 388.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS word departs from rule `WR3` and misleads nobody.
