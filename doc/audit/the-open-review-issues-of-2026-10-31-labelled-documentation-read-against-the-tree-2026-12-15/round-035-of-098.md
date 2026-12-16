# Review documentation pass, round 035 of 098, with classes

This file records the verdict,
the evidence,
whether a real run met the state,
and what is lost while it stays
for the twenty open documentation issues of round 035 of 098,
read against `origin/main` of 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it
and nobody has checked it;
the coordinating session reads and commits it.

## Counts

- `holds`: 20.
- `no longer holds`: 0.
- `cannot tell`: 0.

## Entries

### Issue 3357

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:1712` still reads:
"bucketed alternation) lives in `~/.claude/plans/dapper-coalescing-horizon.md`."
and line 1713 reads:
"Do not re-derive that analysis on every session:".
The plan path is outside the repository,
is absent on this machine,
and has no copy in the tree.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader follows the instruction
and looks for a path that is not there,
so the deferred analysis cannot be reached.

### Issue 3358

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:1607-1608` still reads:
"For the pre-commit hook use case (scan a handful of staged files,
sub-5 ms budget),"
while line 117 reads "**13.7 ms ± 0.4 ms**" for the accepted cold start,
and line 303 reads:
"The README states a sub-100 ms pre-commit budget for the native-binary startup;".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states a budget
that the accepted startup measurement fails
and that contradicts the README budget,
misjudging the pre-commit case.

### Issue 3359

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:1703-1704` still reads
"- Realistic `--all` exceeds **180 ms** in casual use (~3x current 58.6 ms),"
and "startup-only exceeds **30 ms** (~3x current 8.8 ms),",
while the newest headline block at lines 117 and 118-119 measures 13.7 ms startup and 131.9 ms `--all`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is given current figures
that contradict the file's own headline measurements
when judging the re-bench thresholds.

### Issue 3360

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:1693` still reads:
"Re-run the commands above and append a dated block to **Last benched** / **Results** (do not overwrite:".
The headings hold `## Last benched` at line 246 and no Results heading,
and the only match for Results is line 1693 itself.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A contributor following the instruction searches for a section that does not exist.

### Issue 3361

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:38-44` still reads:
"Acceptance requires separate release-binary measurements for:".
Line 43 lists:
"- A source-content change that selects a new cache slot."
The accepted hybrid block at lines 85-99 records first compilation,
the warm band and a planted match,
so the issue's "none" is too broad,
but no dated block or other tree text records a measurement
for the source-content slot change;
the acceptance list remains unmet for that item.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking acceptance must search the tree for the missing measurement
and then repeat it.

### Issue 3362

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/main.rs:76` still reads:
"`match run_cli_from_env() { Ok(code) => ..., Err(e) => ... }`",
and line 79 reads:
"`ExitCode::from(code as u8)` -- the cast is safe in",
while the function body at lines 93-95 installs a panic hook
and reads "return process_boundary::run(initialized_cli);".
The body has no match,
no cast,
or `Err` arm.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
An auditor of exit-code handling must read the body and `process_boundary`
to find the real handling instead of the removed description.

### Issue 3364

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/tests/integration/file_selection_tests.rs:28` still reads:
"What:"
"`#[test] fn nul_byte_in_file_does_not_skip_scan()`."
BUG 5" through line 44,
immediately above the BUG 6 block at line 45
and `explicit_arg_with_skip_basename_is_still_scanned` at line 65.
The real BUG 5 test now sits at the following path:
`package/forbidden-strings/cli/tests/integration/binary_probe_tests.rs:27`,
under that file's module doc at lines 1-12,
while the misplaced block remains.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the misplaced block must search for the actual BUG 5 test in another file.

### Issue 3366

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/tests/rules_list/entry_syntax_tests.rs:155` still reads:
"/// Every malformed list exits 2 before any file is read."
above `malformed_lists_exit_2` at line 157.
Its body at lines 159-180 only asserts the exit code at line 175
and two stderr substrings at lines 176-177,
so nothing observes that no rules file was read.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The code behaves as documented;
only the test's proof of the ordering half is narrower than its comment,
and no user gets a wrong result today.

### Issue 3368

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/walk_tests.rs:102-103` still reads:
"Post-fix the `git ls-files --ignored --exclude-standard`",
and "union recovers it.",
while `package/forbidden-strings/cli/src/walk.rs:397` opens `.git/index` in-process
and `gix_index::File::at` reads it,
with no such subprocess in the tree.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer auditing the BUG 3 regression looks for a removed subprocess and must trace the gix-index union instead.

### Issue 3370

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.fuzz/src/generators.rs:176-178` still reads:
"What:"
"a complement `~(...)` over a sub-sequence."
and the line also states "`~` must always be parenthesized;",
"the engine rejects a bare `~(Y)`,",
and "which exercises that rejection path.".
`comp` at line 185 only emits `format!("~({})", ...)`,
while `package/forbidden-strings/core/src/parse/grammar.rs:503-511` accepts `~(...)`
and rejects a bare `~` without parenthesis.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the comment is told the opposite of the grammar
and must inspect the generator and parser to see that the rejection path is never exercised.

### Issue 3377

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/src/bin/seedless.rs:14` still reads:
"/// The corpus module is unused here but the bench crate shares one module tree."
above `#[path = "../normalize.rs"] mod normalize;` at lines 15-16,
while `package/forbidden-strings/core.bench/src/port.rs:17` reads:
`use crate::normalize::normalize;`
and `seedless.rs:19-20` includes `port`,
so the module is used.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must trace the `port` module to learn that the module called unused is in fact used.

### Issue 3380

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/src/caseexpand.rs:61` still reads
"/// @example" above the rustdoc code block at lines 62-65.
rustdoc does not render a TSDoc `@example` tag as an example section,
unlike the plain What and Why prose used elsewhere in the Rust docs.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example's code is still present in the doc comment;
only its rendering departs from the house doc style
and misleads nobody.

### Issue 3381

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli.fuzz/README.md:27-32` still points at
"the root [`mise.toml`](../../../mise.toml) `[tools]` entry",
quotes "`rust = { version = "nightly", components = "rust-src,llvm-tools-preview" }`",
and says "`mise install` provisions nightly" and installs `cargo-fuzz`.
`package/forbidden-strings/cli.fuzz/mise.toml:1-4` repeats the root `mise.toml [tools]` claim.
Root `mise.toml` holds no `[tools]` section,
while the tools are locked in `chromapm.lock.json` at lines 149-155 for `cargo:cargo-fuzz`
and 419-424 for `rust` at `nightly-2026-12-15`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A new contributor follows the README's `mise install` instruction
and does not get the promised nightly toolchain or `cargo-fuzz`.

### Issue 3382

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/src/path_scan_prefix_tests.rs:12` still reads:
"Both were read in the installed `nightly-2026-09-22` standard library source.",
while `chromapm.lock.json:419-424` pins `rust` at `nightly-2026-12-15`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying the prefix fixtures must locate the superseded toolchain source
or re-read the current standard library instead of trusting the citation.

### Issue 3385

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/src/runtime.ts:61` still reads:
"@param runtime - Runtime to install".
`package/test-harness/core-matrix/src/matrix.ts:51-57` still reads these parameters:
"@param files - Absolute paths to test files",
"@param os - OS specifications with protocol prefixes",
"@param user - User contexts",
and "@param runtime - JS runtimes",
each restating the parameter name or type instead of explaining its role.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
These comments break rule `TD6`'s why-not-what standard,
teach nothing the signature lacks,
and mislead nobody.

### Issue 3386

Verdict:
`holds`.
Evidence:
`doc/planning/oxlint-plugin-decomposition.md:10-12` still reads:
"The plugin registers 45 rules in `src/index.ts`:",
"26 substantive code rules and 19 directive-governance rules.",
and "`package/config/oxlint/src/rule/restriction.ts` configures 43 of them.".
`package/oxlint-plugin/no-restricted-syntax/src/index.ts:104-158` registers 51 rules,
with 31 syntax and 20 ban-disable rules,
and `restriction.ts` configures 48 distinct rules.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader planning the decomposition gets a stale inventory
and misjudges the split it proposes.

### Issue 3387

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-drex-current-contract.md:53` still reads:
"The documented 55-second upstream timeout does not establish compliance with our five-second assessment budget."
and line 418 reads:
"the production deadline remains five seconds."
`doc/planning/pi-auto-mode-axioms.md:5` records:
"On 2026-10-15 the user raised the preparation-inclusive assessment budget to 15 seconds."
Line 6 records that it "supersedes the five-second deadline".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader infers a five-second operating budget behind the latency conclusions
when the adopted budget is fifteen seconds.

### Issue 3388

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-drex-current-contract.md:267-276` still itemizes these row probes:
"139,236 repetitions returned HTTP 200,",
"`model: drex-v2.0`,",
"one original answer,",
"and 139,264 reported input tokens."
Lines 261-263 mention 262,100 repetitions and larger probes,
and lines 305-308 still read:
"The extended phase completed 23 attempts:",
"12 HTTP 200 responses,",
"10 HTTP 422 responses,",
"and one HTTP 529 response.".
No text in the tree names the successful 131,072-repetition row probe
or its 131,100 reported input tokens.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The stated 20 initial requests and 23 attempts do not match the listed probes.
A reader reconciling them must search the retained records for the unreported probe.

### Issue 3389

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-effect-contract.md:800-803` still reads:
"The target mean model cost is no greater than US$0.001 per combined judgment,",
"including all calls and chargeable retries.",
and "report if measured costs project above it rather than weakening required evidence.",
while `doc/planning/pi-auto-mode-axioms.md:8` records:
"The average USD 0.001 per judgment constraint remains removed.".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader treats a cost constraint the user removed as still binding
and reporting it as a live requirement.

### Issue 3390

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-effect-contract.md:807-812` still reads:
"On 2026-10-01,",
"the user raised the future design ceiling to three decision-model calls per eventual decision,",
and "The counter is assessment-wide;".
`doc/planning/pi-auto-mode-axioms.md:960-962` records:
"On 2026-10-15 the user replaced the three-call ceiling with at most three sequential call bundles."
"Each bundle permits at most three parallel calls."
and "The maximum is therefore nine calls arranged within three sequential bundles,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two canonical planning documents prescribe different call ceilings,
so a reader follows a superseded three-call limit.
