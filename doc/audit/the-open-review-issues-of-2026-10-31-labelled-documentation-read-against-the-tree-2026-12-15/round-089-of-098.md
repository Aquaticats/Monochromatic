# Round 089 of 098 documentation issues, verdicts and loss classes

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file records the verdicts,
evidence,
real-run status and loss classes for the twenty documentation issues of round 089 of 098,
read against `origin/main` at commit `0f342f56396feb6544e6c7a6a8bc93e51a0b0619` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
The run changed nothing in the repository and posted nothing to GitHub.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 5828

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/PERF.md:462` reads
"on 2026-05-15) -- the residual gap is the binary-scan cost on files",
and `package/forbidden-strings/cli/PERF.md:665` reads
`` `sha1` only) -- see the "post-perf-fix" block at the top for the new numbers; ``.
The issue cited lines 491 and 729,
which moved to 462 and 665;
the double hyphen still stands as an em-dash substitute in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The double hyphen departs from rule `WR2` and misleads nobody.

### Issue 5829

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.fuzz/Cargo.toml:30-32` still reads:

```text
# package/forbidden-strings/core.fuzz/Cargo.toml:30-32
# The engine under test, by path (sibling crate). The public API (compile / RegexSet /
# from_bytes / is_match / matches) is the whole fuzz surface, so no internal-access
# feature is needed.
```
The targets also call more of the surface:
`package/forbidden-strings/core.fuzz/fuzz_targets/fuzz_compile.rs:24` reads `let _ = regex.to_bytes();`,
`:34` reads `let (set, _kept) = forbidden_regex::RegexSet::compile_lenient(&lines);`,
and `package/forbidden-strings/core.fuzz/fuzz_targets/fuzz_line_matches.rs:38` reads
`let actual = set.line_matches(&input.buf, &input.starts);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The incomplete list in a dependency comment misleads nobody into a failed command or wrong value.

### Issue 5830

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/src/main.rs:102` reads
`// Diagnostic: probe the "all-rules combined automaton" idea -- can a single DFA over`.
The issue cited line 108,
which moved to 102;
the ASCII em-dash substitute still stands in the comment.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment breaks rule `WR2` and misleads nobody.

### Issue 5831

Verdict:
`holds`.
Evidence:
Commit `59b6c3de03` ended the mise bootstrap description,
and `package/test-harness/core-matrix/README.md:133-138` now describes the lock-driven install
with `jq` reading `chromapm.lock.json`.
The dependency paragraph at `package/test-harness/core-matrix/README.md:144-149` still reads
"Node's official Linux builds require glibc and `libatomic`.
Before installing Node the runner installs the distro's atomic library (`libatomic1` on apt,
`libatomic` on dnf,
`gcc-libs` on pacman,
which covers both Arch and CachyOS)."
and names no `jq`,
while `package/test-harness/core-matrix/src/distro.ts:151-154` installs `apt-get install -y libatomic1 jq`,
`dnf install -y libatomic jq`,
and `pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed gcc-libs jq`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the dependency step must read `distro.ts` to learn that `jq` is installed there with the atomic library.

### Issue 5833

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/src/matrix.ts:113` still reads
`// oxlint-disable-next-line no-unsafe-type-assertion -- typeof guard guarantees matcher is a function; T is always a string literal union, never a function type`,
and `package/test-harness/core-matrix/src/cachyos-image.ts:234` still reads
`/* oxlint-disable no-await-in-loop -- the second path is only tried after the first fails */`.
A search of `origin/main` finds no `.md` document that cites either suppression site
with the rule and the linted value;
`package/test-harness/core-matrix/README.md` mentions neither rule.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppressions carry inline reasons and the code behaves the same;
only the `.md` record rule `LN3` requires is missing.

### Issue 5836

Verdict:
`holds`.
Evidence:
`doc/planning/one-sided-pairing-census.md:180` gives chunk 1 incumbent raw mass as `3875`,
and `:186` reads "and it is the exception by 3664 characters.",
while `:504` reads "chunk 1 carried 41 characters of original against 3886 of standing English."
and `:508` quotes `3672 characters`.
`:189` reads "so 93 percent of what the judges were shown at `Zha_Ke#1` is the two blocks the roster had already declined to pair.",
`:191-192` give the raw ratio as 94.5,
and no note reconciles the differing masses.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The same chunk mass is reported as two values with no reconciliation,
so a reader citing one of them gets a wrong number.

### Issue 5837

Verdict:
`holds`.
Evidence:
`doc/planning/oxlint-test-import-eventual-artifact.md:199-202` still reads
"`await import('./toml-set.ts')` remains a legal bypass,
and 3 such sites exist today in `package/toml-edit/core/src/toml-get-raw.unit.test.ts`,
`package/toml-edit/core/src/toml-get-node.unit.test.ts`,
and `package/pi-plugin/thinking-default/src/index.unit.test.ts`."
Neither toml-edit test file contains `await import`,
while `package/pi-plugin/thinking-default/src/index.unit.test.ts:171` still has `} = await import('./index.ts');`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document counts two toml-edit bypass sites that no longer exist,
so a reader tracking the migration sees completed work as remaining.

### Issue 5839

Verdict:
`holds`.
Evidence:
`doc/planning/pi-advisor-dsh-variant.md:6-7` still reads "This is a design-only document;
implementation follows in a later series.",
while `:1022` heads "## Completion status (2026-10-20)",
`:1024-1026` read "Implemented,
fixture-verified,
and installed in the live `web` profile.",
and `package/dsh-plugin/advisor/package.json` exists.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header tells a reader the variant is unimplemented while the same document and tree record it shipped,
so the reader gets a false status.

### Issue 5841

Verdict:
`holds`.
Evidence:
`doc/planning/pi-advisor-prior-review-context.md:35-36` still cites
`doc/handover/pi-advisor-413-grilling.md:273` for the initial review and line 282 for the second,
while line 273 is blank,
the initial review starts at `:276`,
line 282 reads "Use the verified mapping in the Evidence section,",
and the second review starts at `:285`.
`:50-51` cites `doc/handover/pi-advisor-answer-substitution.md:854` for the ranking,
while line 854 reads "- Pros:"
and the ranking stands at `:893-894`
("full context > dual context > blind review").
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following either citation lands on blank or unrelated text in the right file
and must search for the intended lines.

### Issue 5842

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-effect-contract.md:805-806` still reads "The total model-assessment wait is five seconds,
including preparation and finalization.",
while `doc/planning/pi-auto-mode-axioms.md:5-6` reads
"On 2026-10-15 the user raised the preparation-inclusive assessment budget to 15 seconds.
This supersedes the five-second deadline recorded in the historical decisions and measurements."
The contract carries no superseded note beside the five-second value.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the contract alone plans against the superseded five-second wait instead of the 15-second budget.

### Issue 5843

Verdict:
`holds`.
Evidence:
`package/async-time/core/src/index.ts:41` reads `export { settleWithin, } from './settle-within.ts';`,
and its module doc at `:7-13` describes `settleWithin`.
`package/async-time/core/README.md:18-23` lists only `wait` and `withTimeout` in its Helpers table,
`:52-55` names only `wait.ts` and `with-timeout.ts` under one file per helper,
and the README contains no mention of `settleWithin`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A consumer reading the README must inspect `src/index.ts` to learn that `settleWithin` exists.

### Issue 5848

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/append.unit.test.ts:108` still names the test
`'appends multiline text with newline characters'`,
while `:114` runs `` `node ${cliPath} "line 1\\nline 2" --to ${testFile}` ``
and `:120` asserts `expect(content,).toBe('Initial content\nline 1\\nline 2\n',);`,
so the assertion checks literal backslash-n passthrough rather than newline interpretation.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the test name expects newline interpretation the CLI does not perform
and must read the assertion to learn the literal passthrough.

### Issue 5854

Verdict:
`holds`.
Evidence:
`package/typeface/aquaticat/README.md:14-15` still reads
"and assembles an OpenType font via opentype."
followed on the next line by "   js",
so rendered Markdown reads "opentype. js".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rendered build step names the package as `opentype. js`,
so a reader copying or searching that product name gets a string that is not there.

### Issue 5861

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-first-probes-and-attachment.md:150` still reads
"Checking that premise against the nine known transcripts shows it is already false.",
while the list it introduces at `:154-164` holds eleven rows,
from `wangzihao980/4` through `shihai4h/53`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The prose states nine transcripts where its own list has eleven,
so a reader citing the count gets a wrong number.

### Issue 5862

Verdict:
`holds`.
Evidence:
`doc/audit/regex-replacement-perf.md` still cites moved or vanished evidence with no in-place note.
`:134` names `claude-code-plugin/source/src/lib/text-scan.ts`,
which is nowhere under `package/claude-code-plugin`.
`:144-145` names `desktop-daemon/editord/src/server/lsp/json-rpc.ts` and the functions
`skipInlineWs` and `collectDigits`,
which occur nowhere in `package/`.
`:185-187` still names `desktop-daemon/editord/src/server/operations/resolve-fs-id.ts`,
now `package/fs-id/core/src/resolve-fs-id.ts`.
`:123` and `:191-192` name `dev-script/watch-restart/src/filters/hidden.ts`,
now `package/watch-restart/cli/src/filter/hidden.ts`.
The three moved notes at `:3-25` do not mention `editord` or the `claude-code-plugin/source` layout.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The paths and functions the document names are not there,
so a reader following them finds nothing and is not told where they moved.

### Issue 5863

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-robustness-2026-06-19.md:24` still reads "found THREE new live soundness residuals",
`:28` reads "a `find_all` FALSE NEGATIVE on `.&a(?:$|b)`",
`:34` reads "`find_all` is therefore NOT sound on the intersection-with-anchor zone,",
`:221` reads "the known-bug list at v0.6.13 standing at THREE",
and `:227` reads "but NOT on intersection-with-anchor."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The five ALL CAPS words depart from rule `WR3` and mislead nobody.

### Issue 5864

Verdict:
`holds`.
Evidence:
`doc/audit/straggler-grace-remeasure.md:82` still reads "named from `#75`'s sub-kind diagnostics in the same log",
`:164` reads "WHAT THIS DOES NOT SETTLE is `#92`'s question,",
`:173` reads "`#105`'s retry landed after this run,",
`:222` reads "`#105`'s retry landed afterwards.",
and `:249` reads "-   `#92` NEEDS SLICES THAT DIFFER IN SIZE,".
The cited tracker issues `#75`,
`#92` and `#105` are unrelated entries as the issue records,
and the text carries no correcting note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following any cited issue number lands on an unrelated tracker issue instead of the described finding.

### Issue 5865

Verdict:
`holds`.
Evidence:
`doc/audit/stream-guards-first-production-traffic.md:5-6` still attributes cut reporting to `#118`
and the degeneration guard to `#119`,
with further mentions at `:39`,
`:56`,
`:253`,
`:316`,
`:336`,
`:363`,
`:379`,
`:436` and `:454`.
The cited numbers `#118`,
`#119`,
`#120`,
`#199`,
`#221` and `#230` belong to unrelated tracker issues as the issue records,
and the text carries no correcting note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following any of the six issue numbers reaches an unrelated tracker issue
instead of the instrument or reading it names.

### Issue 5866

Verdict:
`holds`.
Evidence:
`doc/audit/stream-guards-first-production-traffic.md:137` reads "Read at 1148 completed-or-cut streams,",
while the six model rows at `:143-148` give `186`,
`183`,
`183`,
`199`,
`199` and `199` streams,
which sum to 1149.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The headline and its own model table disagree by one stream,
so a reader citing the population gets a wrong total.

### Issue 5867

Verdict:
`holds`.
Evidence:
The 28 ALL-CAPS emphasis spans still stand.
For example `doc/audit/stream-guards-first-production-traffic.md:22` reads "RAW CHARACTERS ARE WIRE BYTES,",
`:32` reads "the log says WHY:",
`:47` reads "WHAT ENDED IT WAS THE STRAGGLER GRACE,",
`:55` reads "A second voice was lost the same way and it is a DIFFERENT SHAPE,",
and `:84` reads "THE OBVIOUS SEARCH LIES,".
They remain at `:22`,
`:32`,
`:47`,
`:55`,
`:73`,
`:84`,
`:99`,
`:121`,
`:139`,
`:151`,
`:157`,
`:160`,
`:164`,
`:170`,
`:181`,
`:186`,
`:199`,
`:201`,
`:204`,
`:224`,
`:241`,
`:249`,
`:257`,
`:287`,
`:291`,
`:308`,
`:315` and `:323`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The prose breaks rule `WR3` on capitals for emphasis and misleads nobody.
