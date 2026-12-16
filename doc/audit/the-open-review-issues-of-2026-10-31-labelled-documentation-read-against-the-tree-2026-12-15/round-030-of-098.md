# Round 030 of 098: documentation open issues read against the tree

This file is round 030 of 098 of the owner's backlog sort:
a reading of 20 open issues labelled `documentation`,
from the 2026-10-31 repository review,
each checked against `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
Nothing in the repository was changed and nothing was posted to GitHub.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0
- Total read:
  20

## Entries

### Issue 3172

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/README.md:500` still says "The 20 findings rest on the self-consistency oracles (a single engine contradicting itself,
which is unambiguous) plus the two confirmed differential classes `RUST_PANIC` (BUG-2) and `RUST_TIMEOUT` (BUG-11)."
The same file at line 616 says "Twenty-three distinct root causes confirmed (BUG-1 through BUG-27;
BUG-11 folds into BUG-17 and BUG-24 folds into BUG-7,
so there is no BUG-24)",
and lines 141,
147 and 153 mark BUG-12,
BUG-13 and BUG-14 as found only by the Lean ground truth.
Because BUG-11 folds into BUG-17,
20 plus 2 plus 3 does not sum to 23 either.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated decomposition does not sum and gives a reader an incorrect count of which root causes rest on which oracle.

### Issue 3173

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/README.md:9` still reads "This is the "full fuzz re-run" listed" and line 10 reads "as a recommended next step in `doc/troubleshooting/resharp.md`."
`doc/troubleshooting/resharp.md` contains no "full fuzz",
"next step" or "recommended" listing;
its only "re-run" at line 39 is "every known crash and soundness reproducer from the 2026-06-04 and 2026-06-11 campaigns was re-run against",
about reproducers rather than a next step.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cross-reference resolves to nothing,
so a reader following it gets a false claim about the troubleshooting document and cannot locate the step.

### Issue 3174

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-03-ismatch-findall-disagree.md:96` and line 103 still list `\z\A(?:a){0,1}` and `\z\A.*` under "Distinct triggers",
and line 104 records "is_match false and find_all empty".
`doc/audit/resharp-fuzz-2026-06-04/bug-15-stream-dfa-construction-panic.md:166` still says `\z\A.*` "also exposes a separate correctness bug" and line 167 says it is "documented as a BUG-3 trigger."
`doc/audit/resharp-fuzz-2026-06-04/README.md:103` now records "The `\z\A` empty-match cases once filed here are now BUG-26".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A maintainer reading the per-bug files counts phantom BUG-3 triggers and chases a disagreement the record says does not exist.

### Issue 3176

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-21-lazy-dfa-cache-contamination-across-queries.md:137` says the trace "shows the two calls entering this step" and line 138 says "with the identical state (`[rev pos=1] state=2`) and identical first byte,".
The quoted block at lines 141 to 145 contains only `[pre end]` and `[rev end]` lines with states 3 and 12,
and no `[rev pos=1]` line.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The quoted evidence does not support the stated cache-collision claim,
giving a reader a false account of the trace behind the mechanism.

### Issue 3177

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-22-fwd-prefix-rescan-quadratic-is-match.md:14` and line 15 still read "- Severity:"
and "   bug.".
`doc/audit/resharp-fuzz-2026-06-04/bug-23-full-unicode-word-class-bounded-repeat-compile-blowup.md:11` and line 12 still read "- Severity:"
and "   bug.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The value restates the category instead of ranking impact,
a vocabulary defect in the document that misleads nobody about the bug.

### Issue 3178

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-23-full-unicode-word-class-bounded-repeat-compile-blowup.md:17` still says "The same patterns compile in well under a millisecond in the default and ascii configs."
Line 144 still says "Default and ascii compile these in microseconds because their `\w` is the small ASCII word set."
The same file's table at lines 59 to 61 gives default times of 0.006 s for `\w{2,4}`,
0.013 s for `(\w{2,4}){2,4}` and 0.028 s for `\w{16}`,
and line 159 repeats "`\w{16}` is 0.028 s default / 15.6 s full,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The prose understates default-config compile time by about two orders of magnitude against the document's own measured table.

### Issue 3179

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/regression-01-neg-lookahead-zerowidth-duplicate-findall-spans.md:200` still reads "- None of the 23 filed bugs (BUG-1 through BUG-27,"
and line 201 reads "no BUG-24) are fixed by this commit."
Line 240 still describes the differential harness as "(23 reproducers)".
BUG-1 through BUG-27 without BUG-24 is 26 labels,
while `README.md:616` to line 618 explains the folds that reduce the count to 23.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The enumeration contradicts the count it annotates and misdescribes which bugs the verification covered.

### Issue 3180

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/code-quality.md:194` still heads the section "One language,
three internal representations,
300x cost spread".
Line 199 says "Bare `\w` and explicit `[A-Za-z0-9_]` compile in microseconds;"
while line 200 says "`[\w]` (the shorthand inside a class) takes 1.76 s for `[\w]{3,5}` and 15.3 s for `([\w]{3,5}){3,3}` (BUG-17),",
and line 204 claims "A 300x cost difference between two spellings of one regex".
A microsecond fast side against 1.76 s is far more than 300x,
and the campaign's default-config measurements at `bug-23-full-unicode-word-class-bounded-repeat-compile-blowup.md:59` to line 61 are 6 to 28 ms.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The section's cost claim contradicts both its own ratio and the campaign's measured table,
misinforming a reader about the magnitude of the slowdown.

### Issue 3181

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/limits-and-recommendations.md:279` still says "PCRE and the Rust `regex` crate also treat `-` as a literal when an endpoint is a class."
Line 282 still recommends "Either align with the common convention (treat the `-` literally when an endpoint is a class) for portability,".
The installed `regex-syntax` parser rejects a non-literal range endpoint with `ErrorKind::ClassRangeLiteral` in `into_class_literal` (`src/ast/parse.rs:5651` and line 5672 in version 0.8.12).
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document attributes to the Rust regex crate the opposite of its actual parse error,
misinforming a reader about the portability tradeoff.

### Issue 3182

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-17-bracketed-perl-class-repeat-compile-blowup.md:14` and line 15 still read "A 13-character pattern,"
and "`([\w]{3,5}){3,3}`,",
while that pattern has 16 characters.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The numeral is wrong under rule `WR4`,
while the pattern itself and the trivially-small conclusion are unchanged and nobody is misled.

### Issue 3183

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-26-end-then-begin-anchor-reduced-to-empty-language.md:35` still has the comment "// FAILS:
returns false",
and lines 49 and 51 still mark the rows "(WRONG,
expected true)" and "(WRONG,
a* is nullable so = \z\A)".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
This is all-caps emphasis that breaks rule `WR3` without misleading a reader about the behaviour.

### Issue 3184

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/README.md:213` still reads "with NO panic in any build (debug or release),".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The all-caps "NO" breaks rule `WR3`,
a style defect in wording that misleads nobody.

### Issue 3185

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/dotnet-adjudication.md:4` still says "Running every finding's minimal pattern through the dotnet reference",
yet line 23 labels `.n....n.n (bug09 unit)` and line 30 labels `[0-9]{2}~(\z..|^..)+ (bug-08)`.
`doc/audit/resharp-fuzz-2026-06-11/README.md:181` gives bug-08's minimal as `[0-9]{2}~(\z{1,3}|^{2}\W{0})+`,
and line 187 gives bug-09's trigger as `.n.................  n.`,
while `dotnet-adjudication.md:65` names `.n.................  n.  n` as the bug-09 unit.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A re-runner following the table tests patterns other than the filed minimals,
and the file contradicts itself about the bug-09 unit.

### Issue 3186

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/dotnet-adjudication.md:65` still reads "dotnet compiles `\w{24}` in 6ms and the bug-09 unit `.n.................  n.  n` in 21ms;"
and line 66 says "rust takes ~3.3s and ~40-71s respectively (1000x+)."
The first ratio is 3.3 s against 6 ms,
about 550x,
so only the second comparison clears 1000x.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The summary ratio overstates the first comparison against the numbers it summarizes,
misinforming a reader about relative compile cost.

### Issue 3189

Verdict:
`no longer holds`.
Evidence:
Commit `03744ffcd721c9e48e2e754bae5c281cc141c629` rewrote the pinned-revision paragraph.
`doc/planning/cli-git-rust-behavior-ledger.md:35` now reads "The last commit that contains both the wrapper and the four packages is",
line 36 names `3584fdbc679339aad5dfbe15063db9ac0ac8eb1d`,
and lines 37 to 39 name `a2b56c548c2f414709bfc8d80e61718abbc037cc` as one commit longer for the wrapper alone and `642b6d72cb954bc8ea284dc1d0175f4d897d0fdd` as its deletion.
Line 43 adds "It is not the last commit holding that text,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
While it stood,
the wrong last-commit label gave a reader an incorrect answer about which commit held the deleted sources.

### Issue 3190

Verdict:
`holds`.
Evidence:
`doc/handover/cli-git-concurrent-commits.md:392` still heads "## Next actions",
whose lines 399 to 406 say "Implement the remaining slices in the plan's order:"
including "starvation reservation" and "single-flight auto-push",
and line 414 says "then merge `feat/cli-git-concurrent-commits` into `main`."
The same file's line 59 says "The feature branch `feat/cli-git-concurrent-commits` fast-forwarded `main` to `cf2bf70d2` on 2026-09-26",
lines 208 to 216 record slice 8 single-flight auto-push finished,
lines 281 to 284 record slices 6 and 8 merged,
and lines 304 to 318 record reservation finished and capture order landed.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Next-actions list instructs work its own Landed record says is finished,
leading a reader to repeat or plan already-landed slices.

### Issue 3192

Verdict:
`holds`.
Evidence:
`doc/planning/cli-git-rust-rewrite.md:146` still reads "`package/jsonc-edit/core-rust/Cargo.toml` declares `monochromatic-jsonc-edit` 0.1.0 with no dependencies."
`package/jsonc-edit/core-rust/Cargo.toml:3` reads `version = "0.1.3"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document cites the live manifest with a stale version,
giving a reader a wrong version for the package it tells them to reuse.

### Issue 3193

Verdict:
`holds`.
Evidence:
`doc/planning/cli-git-scratch-locations.md:319` still says "The root `clippy.toml` ban belongs to another change;"
and line 320 says "the crate was checked against a local copy of it that was not committed."
`clippy.toml:9` to line 13 commit the ban on `std::env::temp_dir`,
`tempfile::tempdir`,
`tempfile::tempfile`,
`tempfile::TempDir::new` and `tempfile::NamedTempFile::new`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stale status tells a reader the crate-wide ban is still uncommitted and unenforced when the tree enforces it.

### Issue 3195

Verdict:
`holds`.
Evidence:
`doc/planning/coverage-wire-rerun-trade.md:7` still says "question 28 in `doc/planning/translation-repair-open-decisions.md` is still the user's,".
`doc/planning/translation-repair-open-decisions.md` numbers Questions 1 to 12 and a Question 13 at line 204,
with no question 28;
a search for "question 28" under `doc/planning` finds only this file and one absence-controls reference,
while the question's history sits in the re-filed handover files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Following the citation to the named file cannot locate question 28,
so the reader is sent to a reference that is not there.

### Issue 3196

Verdict:
`holds`.
Evidence:
`doc/planning/critic-attribution.md:222` still heads "## Landed in full" and line 228 says "`SLICE_CACHE_VERSION` moved to 10."
The same file at line 276 heads "## What has landed,
and two defects the building found" and lines 284 to 285 say "so `SLICE_CACHE_VERSION` is still 9 and a resumed run cannot be perturbed."
and "The artifact carry and its bump remain open."
Neither section carries a date,
and today `SLICE_CACHE_VERSION` is 49 at `package/translation-repair/repair/src/repair-slice-key.ts:751`,
so neither 9 nor 10 is current.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two opposite undated status records give a reader a false current status and force git archaeology to decide which one to trust.
