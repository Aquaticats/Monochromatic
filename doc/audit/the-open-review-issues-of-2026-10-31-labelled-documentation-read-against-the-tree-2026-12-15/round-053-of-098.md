# Round 053 of 098 documentation review: verdicts and cost classes

This file records the verdict,
the evidence,
whether a real run met the state and what is lost while it stays
for the 20 open `documentation` issues of round 053 of 098,
read against `origin/main` at commit `6c9b1fce7c` on 2026-12-15T00:00:00-05:00.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each issue was read from the exported issue texts in `<a path under the home folder>`,
and every finding was checked against the file text in `origin/main` only;
no checkout was modified and nothing was posted to GitHub.

## Counts

- `holds`:
  17
- `no longer holds`:
  3
- `cannot tell`:
  0

## Entries

### Issue 4127

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/dylint-library-tests-and-shared-build-dir.md` holds eight quirk headings at lines 5,
18,
32,
37,
52,
59,
72 and 93,
and none named for Symptom,
Root cause,
Verification,
Verified workarounds,
What does not work or Upstream filing decision.
Line 5 reads `## Fixture directory name corrupts words in the golden output`,
and line 93 reads `## A Dylint run over the IDE needs two files in the build directory`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Every quirk's workaround stands in the text under its own heading,
the whole file is 100 lines,
and the required-sections rule it breaks misleads nobody who reads it.

### Issue 4128

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-native-nextest-completion.md:200` reads `## Upstream filing decision`,
and the file continues with `## Coherent replay controls` at line 222,
`## Common provenance must gate independent consumers` at line 255 and
`## Nextest archive extraction requires an existing explicit destination` at line 320.
`doc/troubleshooting/depot-snapshot-mise-cache.md` opens with incident headings at lines 3 and 54,
reaches `## Symptom` at line 131,
`## Upstream filing decision` at line 197,
and then opens the Systemd 255.4 incident at line 215
and `## Depot CLI 2.102.22 local patches collide with files retained by snapshot checkout` at line 351.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
In each record one canonical section set covers only the first incident.
A reader of the 394-line or 477-line record must read every later incident in full.
Only that reading shows which root cause,
verification and filing verdict belongs to it.

### Issue 4129

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-service-job-container-prerequisites.md:51` reads
`Its `src/git-source-provider.ts:356` catches initialization errors without preserving their diagnostic`,
while the fenced excerpt comment at line 55 reads `// actions/checkout src/git-source-provider.ts:366.`
and carries no abridged marker,
where the neighbouring excerpts at lines 45 and 68 each carry an abridged marker.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who opens the cited line 356 reads code that is not the catch block,
and the excerpt beside it is presented as verbatim source although two explanatory comments and blank lines were dropped.

### Issue 4131

Verdict:
`holds`.
Evidence:
`git grep -n 'Aquaticat/Monochromatic' origin/main -- doc/troubleshooting` returns 88 occurrences across 46 files,
where the owner spelling used elsewhere in the same directory is `Aquaticats`.
`doc/troubleshooting/github-cli-json-control-escapes.md:115` reads
`The reproducing public issue is [Monochromatic #542](https://github.com/Aquaticat/Monochromatic/issues/542).`,
and `doc/troubleshooting/github-lfs-integrity-rejection.md:801` reads
`gh api repos/Aquaticat/Monochromatic/branches/main/protection`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The issue and pull links under the short owner return 404,
and the recorded `gh ... --repo Aquaticat/Monochromatic` and `gh api repos/Aquaticat/Monochromatic/...` commands
name a repository path that the forge does not serve under that owner.

### Issue 4132

Verdict:
`no longer holds`.
Evidence:
commit `6de0037d96` rewrote the record as one incident with the required sections;
`doc/troubleshooting/git-policy-auto-push-reconciliation.md:21` now reads `## Symptom`,
with `## Root cause` at line 41,
`## Verification` at line 78,
`## Verified workarounds` at line 129,
`## What does not work` at line 155 and `## Upstream filing artifact` at line 175.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record now carries the required sections under their own headings,
so the defect the issue describes is gone from the present text.

### Issue 4133

Verdict:
`no longer holds`.
Evidence:
commit `7d9121d810` rewrote the record and trimmed `doc/troubleshooting/git-policy-wrapper-launcher-path.md` to point here;
`doc/troubleshooting/git-policy-shadow-lfs.md:32` now reads `## Symptom`,
with `## Root cause` at line 63,
`## Verification` at line 117,
`## Verified workarounds` at line 164,
`## What does not work` at line 180 and `## Upstream filing artifact` at line 208.
The unresolved sentence still stands at line 185,
but under `### Reading the observation as an unidentified boundary failure` in What does not work,
where lines 185 to 190 call it a superseded reading and name the missing `.git/lfs/tmp` as the cause.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record now holds one incident with the resolved root cause and the required sections,
so the duplicate and the contradiction the issue describes are gone.

### Issue 4137

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-usage-args-inline-node.md:3` reads
`## Additional task names can be forwarded as ordinary arguments`
and line 45 reads `## Undeclared path arguments can become inline JavaScript`;
the canonical sections begin later with `## Symptom` at line 100,
`## Cause` at line 115,
`## Fix` at line 130 and `## Verification` at line 179,
and describe only the variadic-argument failure the title names.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who scans the canonical sections never sees the two incidents that open the file,
and must read those two sections in full to learn their verification and filing outcome.

### Issue 4138

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/gtk4-macos-file-dnd.md` holds only `## Inbound (Finder -> GTK): delivered, but the path needs recovering` at line 13,
`## Outbound (GTK -> Finder): rejected; needs a native drag-source shim` at line 41 and
`## Cross-platform DnD picture` at line 185,
with `### Reference implementation (verified)` at line 73 and none of the seven required headings;
the encoded separator at line 20 reads `uri=file%3A///Volumes/Data/Backup/user/focus.out.txt`
without a source path and line beside it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
An investigator must re-derive the root cause from the quoted URI and re-check the shim's tradeoffs,
because the record names neither a source line for the encoding nor a tradeoff for the reference implementation.

### Issue 4140

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-watch.md` holds five second-level headings,
`## Bug 1` at line 9,
`## Bug 2` at line 268,
`## Bug 3` at line 399,
`## Bug 4` at line 461 and `## Bug 5` at line 537,
and no file-level Symptom,
Root cause,
Verification,
Verified workarounds,
What does not work or filing decision;
its five per-bug verdicts stand at lines 74,
374,
450,
511 and 754.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the 947-line file must walk each Bug section to find the verdict for each behaviour,
because no single section states the filing decision for the file.

### Issue 4141

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/hetzner-firewall.md` holds eight second-level incident headings at lines 16,
104,
146,
208,
264,
309,
404 and 547;
the only `### Upstream filing decision` stands at line 745 inside Bug 8,
and no second-level Symptom,
Root cause,
Verification or Verified workarounds heading exists at file level.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the 791-line file must read each Bug section to find its remedy and its refusal reasoning,
because the file-level section set and one filing decision the filing gate looks for are absent.

### Issue 4142

Verdict:
`holds`.
Evidence:
the three records still stand,
`doc/troubleshooting/mise-detached-worktree-trust.md` with `MISE_TRUSTED_CONFIG_PATHS=/private/disposable/worktree \` at line 125,
`doc/troubleshooting/mise-disposable-worktree-trust.md` with `state="${HOME}/temp/agent/mise-state-cli-git-cac"` at line 97 and
`doc/troubleshooting/mise-untrusted-temporary-worktree-shell.md` with
`MISE_TRUSTED_CONFIG_PATHS=/path/to/temporary-worktree/mise.toml command` at line 64;
grepping each of the three files for the other two file names returns no line.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who lands on one record learns none of the other two remedies or their tradeoffs,
and must find the sibling records separately to compare them.

### Issue 4143

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-cargo-binstall-falls-back-to-compiling.md:252` answers constraint 1
with `1.  Is it upstream's fault?`,
line 261 reads `2.  to 6.`
and line 262 reads `Not reached,`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The decision `Nothing is filed.`
and its reason stand complete in the text,
so collapsing constraints 2 to 6 into one line leaves the outcome correct and misleads nobody.

### Issue 4144

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-cargo-binstall-falls-back-to-compiling.md:248` reads `## Upstream filing decision`,
then `## Repository status` follows at line 268 and
`## Forbidden-strings 0.5.0 has the same unresolved metadata gap` at line 281,
with the workflow citation at line 292 and no filing decision of its own.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who stops at the filing decision misses a second crate's failure recorded 30 lines later,
and must read to the end to learn whether that second incident was filed.

### Issue 4145

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-detached-worktree-trust.md` places
`## Enforcing the shared-dependency write boundary on 2026-09-11` at line 197
between `## Verified workarounds` at line 159 and `## What does not work` at line 276;
line 204 reads `Current `mise exec --help` and `mise run --help` expose `--allow-write`,`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the canonical section order meets an unrelated sandbox experiment inside it,
and must search the file for the trust incident's rejected approaches and filing verdict that follow.

### Issue 4146

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mise-lock-pins-repo-tool-version.md:252` reads `## Upstream filing decision`,
then `## Explicit requests can miss a configured lock binding` at line 288,
the stale `monochromatic-lint` 0.2.0 heading at line 330
and `## Related` at line 456.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Two further incidents with separate remedies follow the filing decision and carry no verdict of their own,
so a reader must read the whole file to find whether either was filed.

### Issue 4147

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/ip-kit-trailing-prefix-text.md:242` reads `All filing constraints pass.`,
`doc/troubleshooting/helix-lsp-transport-error-level-records.md:437` reads `Decision:`
with `fileable after a human has read the trace and rerun the command.` at line 438,
`doc/troubleshooting/kwin-drag-only-first-data-device.md:365` reads `### Draft merge request (fileable)`,
and `doc/troubleshooting/jsonc-parser-json5-defaults.md:966` calls the draft fileable;
none of the four files mentions poster,
vouch,
denounce or risk to,
and 87 of the 105 `doc/troubleshooting` files that declare a draft fileable lack those words.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows a fileable decision is invited to post an external report with no mention that posting
puts a person's account in front of trust and blocklist systems and that filing is that person's decision.

### Issue 4149

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/ide-language-sandbox-scratch-directory-race.md` holds second-level headings at lines 9,
20,
60,
99,
115,
125 and 146 and only an `### What stays` at line 295,
with no Verified workarounds,
What does not work or Upstream filing decision heading;
line 278 reads `These zeros do not separate the binaries:`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot learn from the record whether the defect is owned and unfiled,
nor which shared-directory designs were rejected,
so the question must be answered by searching elsewhere or re-deriving it.

### Issue 4150

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/module-test-unhandled-rejection.md:161` cites
`package/test-harness/core/src/it.ts:111` for the promise block,
while that line is the TSDoc terminator `*/` and the block stands at
`package/test-harness/core/src/it-attempt.ts:82` as `const promise = fn(ctx,);`;
line 421 cites `package/test-harness/core/src/describe.ts:365` for three lines;
those lines stand at 364,
374 and 378;
line 458 names checkpoint `e63cd0859`,
and `git cat-file -t e63cd0859` reports `Not a valid object name`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the citations lands on a TSDoc terminator and on non-contiguous lines presented as one quote,
and cannot replay the recorded proof because the checkpoint is not a Git object in this repository.

### Issue 4151

Verdict:
`no longer holds`.
Evidence:
commit `bb1ed22690` replaced the pipe table;
The text at line 597 now reads:
`Each program is listed with its recorded behavior,` with the six entries as bullets from line 600,
and `git grep -n '^|' origin/main -- doc/troubleshooting/module-test-unhandled-rejection.md` returns no line.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The table is gone and the six programs with their behavior and exit status now stand as a list,
so the rule break the issue describes is gone.

### Issue 4152

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/module-test-unhandled-rejection.md:440` reads
`The first built-artifact regression run on Node 26.7.0 passed six tests:`,
then line 447 reads `Expanded verification passed all 27 new subprocess checks,`
and line 448 reads `then all 13 unit-test files in the package.`;
neither of those two lines names a runtime,
while line 361 reads `All ran on Node 26.8.1:`
and line 251 reads `Runtime:`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot tell from the record whether the accepted design ever ran on Node 26.8.1,
so the runtime must be found by repeating the verification or searching elsewhere.
