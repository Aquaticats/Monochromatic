# Round 001 of 098, documentation issues read against the tree

This file records the reading of 20 open documentation issues from round 001 of 098,
read against `origin/main` at commit `b029a30ef9` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
The run changed nothing in the repository and posted nothing to GitHub.
Each entry gives the verdict,
the evidence found in the present tree,
whether a real run met the state by the issue's own evidence,
and what is lost while the issue stays open,
with the reason for that class.

## Counts

- Holds: 18.
- No longer holds: 2.
- Cannot tell: 0.

## Entries

### Issue 1822

Verdict:
`holds`.
Evidence:
`AGENTS.md:10-17` still defines `TAG` as a code unique across files,
and no `GRM` rule or rule-block grammar stands there or anywhere in `AGENTS.md`;
`git grep -w GRM origin/main` finds only the unapproved proposal
at `doc/planning/agents-md-machine-contract.md:185-211`,
and `package/linter/monochromatic-lint/src/markdown_prose_context.rs:139-159`
still builds continuation lines from the paragraph's opening-line prefix
(the comment at line 143 reads "Copy only the paragraph's opening-line prefix").
Rule definitions and quoted copies therefore still look alike to a scanner.
Real run:
`met by a run`.
The issue cites the scan run of 2026-10-31 that reported 232 false collisions
(`doc/audit/agents-md-machine-parsability-2026-10-31.md`).
Lost while it stays:
`nothing a user meets`.
`AGENTS.md` remains readable to people and still states the `TAG` intent;
only a future machine checker lacks an unambiguous rule-block grammar.

### Issue 1831

Verdict:
`no longer holds`.
Evidence:
commit `f32d472df36709579d2c2578028b27724b6f8a88` replaced the release-notes template sentence
about "a separate CI workflow";
`.github/workflows/music-player-release.yml:2808` now reads
"Jobs of this release workflow run the unit tests of the Alpine builds
(in Alpine containers on both architectures,
on debug builds,
not on real Alpine hardware)",
`package/music-player/README.md:843` names "the `test-alpine` job of the release workflow",
and `.github/workflows/music-player-release.yml:1419-1420` records the Alpine tests moved there
from the former music-player-alpine.yml.
No "separate CI workflow" text remains in the release workflow.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The present release notes name the job in the same release workflow,
so no reader is told the tests belong to another workflow.

### Issue 1837

Verdict:
`holds`.
Evidence:
`.github/workflows/claude.yml:37` still reads
`uses: anthropics/claude-code-action@7d7d3055f1fdc9a97a040c69ead9ba392fa6326a # 1.0.113`;
the issue's check found the upstream tag is `v1.0.113` and no tag named `1.0.113` exists.
The pinned SHA itself is unchanged and correct.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The trailing comment names a tag that does not exist,
so a reader verifying the pin must resolve the `v` prefix or search by the SHA.

### Issue 1839

Verdict:
`holds`.
Evidence:
Both `.github/workflows/kotlin-linter-publish.yml:109` and
`.github/workflows/music-player-release.yml:1125` still name `temurin-21.0.12+8.0.LTS`
as the version `tools.java` pins;
`chromapm.lock.json:1399` now records `"version": "temurin-21.0.13.1+2.0.LTS"`
(the lock file the issue names as `toolchain.lock.json` is now `chromapm.lock.json`).
Both steps read the lock at runtime
(`.github/workflows/kotlin-linter-publish.yml:115` and `.github/workflows/music-player-release.yml:1131`),
so only the comments drifted.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The comments state a stale JDK release,
so a reader checking what the workflow installs must open `chromapm.lock.json` to find the actual version.

### Issue 1846

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/src/index.ts:7-8` still reads:
"A stored `undefined` is treated as a miss,
so `undefined`-returning functions recompute on every call.";
`package/kv-store/memoize/README.md:28-29` still reads:
"A stored value of `undefined` is indistinguishable from a cache miss,
so functions returning (or resolving to) `undefined` recompute on every call.";
meanwhile `package/kv-store/memoize/src/memoize.ts:28-29` says misses use the `ABSENT` sentinel
and a stored `undefined` is cached,
and `package/kv-store/memoize/src/memoize.unit.test.ts:248` asserts undefined is cached.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer trusting the package docs expects recomputation on every call
but the code serves the cached `undefined`,
so an expectation or side-effect reliance based on the documented behavior gets a wrong result.

### Issue 1849

Verdict:
`holds`.
Evidence:
`package/kv-store/memoize/src/index.ts:5-6` lists `.store`,
`.clear()`,
and `.delete()` for cache management and never mentions the sync `.size` property;
the property exists at `package/kv-store/memoize/src/memoize.ts:155-158`,
is typed at `package/kv-store/memoize/src/types.ts:133`,
and appears in `package/kv-store/memoize/README.md:44`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The package-level API summary omits `.size`,
so a reader of that summary must search the README or type declarations to find it.

### Issue 1850

Verdict:
`holds`.
Evidence:
`package/const/core/src/byte.ts:8-9` still reads:
"The two are not interchangeable;
mixing them produces approximately 7% error per binary order of magnitude.";
the factor 1024/1000 is about 2.4% per order,
4.9% at MiB,
7.4% at GiB and 10.0% at TiB,
so the stated figure is wrong for three of the four orders.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader estimating the IEC and SI discrepancy from the module doc gets a wrong error figure at KiB,
MiB and TiB.

### Issue 1851

Verdict:
`holds`.
Evidence:
`package/numeric-format/core/README.md:121-124` still reads:
"Narrow suffixes are locale data,
not constants:
`週` and `日` in Japanese,
`세` and `일` in Korean.";
a probe on Node v26.15.0 rendered:
`new Intl.DurationFormat("ja", {style:"narrow"})` for `{days:2,hours:3}` as `"2d3h"`
and for `{weeks:1,days:2}` as `"1w2d"`,
both ASCII,
while Korean `{days:2,hours:3}` rendered `"2일 3시간"`.
Real run:
`met by a run`.
The issue's own evidence is the Node 26.13 probe with those outputs;
the probe reproduced on Node v26.15.0.
Lost while it stays:
`nothing a user meets`.
The wrong Japanese example sits in the justification for the hand-rolled ladder,
while the output rule and the Korean example that supports the locale-data argument
stay accurate and no instruction changes.

### Issue 1852

Verdict:
`holds`.
Evidence:
`doc/philosophy/tool-choices.md:300-304` still reads:
"Accepted risk:
API surface changes between RC and stable.
Mitigation:
Elysia usage in this repo is minimal
(two experimental packages with basic routing).
Migration surface is small enough that any h3 v2 API changes are trivial to absorb.";
Elysia usage cannot mitigate h3 API churn,
and the next sentence states the real mitigation.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wrong framework is named in one rationale sentence and the next sentence gives the real mitigation,
leaving no instruction or decision input wrong.

### Issue 1853

Verdict:
`holds`.
Evidence:
`doc/philosophy/tool-choices.md:167` still reads
"Production apps that only need routing use raw `Bun.serve()` directly.";
`git grep -E "Bun\.serve" origin/main -- "*.ts" "*.tsx" "*.js" "*.mjs" "*.cjs"` finds no match,
and the repo's server app uses h3
(`package/done/app/package.json:14` and `package/done/app/src/server.ts:28`).
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the stated practice must search the tree for a `Bun.serve` example,
finds none,
and must find the actual h3 server instead.

### Issue 1856

Verdict:
`holds`.
Evidence:
`.agents/skills/testing-practices/SKILL.md:90` still reads
"Test discovery uses `rg --files --glob '**/*.unit.test.*'` -- no configuration file needed.";
`mise.toml:582` actually discovers with
`glob('**/*.unit.test.ts', { exclude: (name) => name.includes('node_modules') })`,
and `mise.toml:583` adds the inactive-tree and package-owned-suite filters.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An agent following the skill models a different discovery tool and glob than the runner,
so the file list it reasons about or gets from the quoted command differs from what `test:unit` runs.

### Issue 1857

Verdict:
`holds`.
Evidence:
`.agents/skills/testing-practices/SKILL.md:265`,
`:293` and `:309` close examples with `})` without the repo trailing comma,
while `:114`,
`:281`,
`:339` and `:354` close with `},);` or `,);`.
Both styles still appear in the fenced examples.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The examples still work when copied;
only the formatter rewrites the missing trailing commas,
a style defect that misleads nobody.

### Issue 1858

Verdict:
`holds`.
Evidence:
`package/dom/core/src/duplicateElement.ts:29` still reads:
`@param templateElement - Reference to element`,
which restates the name and gives no why;
the sibling function's description at lines 24-27 explains cloning and sibling removal instead.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A tautological `@param` line states nothing false and hides no instruction;
only documentation quality under `TD6` suffers.

### Issue 1863

Verdict:
`holds`.
Evidence:
`package/numeric-format/core/README.md:1` still reads `# module-numeric-format`,
while `package/numeric-format/core/package.json:3` has:
`"name": "@monochromatic-dev/numeric-format-core"`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The title uses an internal module handle while the manifest and README body name the package;
it is a naming and wording defect that gives no wrong instruction or path.

### Issue 1866

Verdict:
`no longer holds`.
Evidence:
commit `ff2ff8b1c87e3b1b0dc8f19c73e139f2da4b4bf7` rewrote `doc/agent/issue-tracker.md` on 2026-11-27;
lines 11-20 now read:
"`gh issue view <number> --json number,title,state,labels,body,comments`,
filtering by `jq`.",
followed by a note that a non-terminal `--comments` prints comments alone,
and lines 46-47 also use the `--json` form.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The documented convention now uses the JSON form,
so no reader is led to pipe `--comments` output into `jq`.

### Issue 1867

Verdict:
`holds`.
Evidence:
`package/pipe/core/src/piped.unit.test.ts:181` still reads
`// footgun 3: a validation failure logs under its own label, not step failed.`;
`git grep -i footgun origin/main -- doc package/pipe` finds no pipe footgun list,
so the numbered reference still dangles.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment states the behavior the surrounding assertions already check;
only its dangling ordinal breaks `WR5` and misleads nobody about behavior.

### Issue 1869

Verdict:
`holds`.
Evidence:
`package/kv-store/core/src/types.ts:51` and `:94` still promise:
"Multiple policies can be active simultaneously";
`package/kv-store/core/src/types.ts:59` defines `EvictionPolicy = LruEvictionPolicy`,
and `package/kv-store/core/src/create-store.ts:119` and
`package/kv-store/core/src/create-sync-store.ts:124` still use `policies.find(isLru)`,
honoring only the first LRU policy and ignoring any later one.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller following the doc and passing more than one policy gets only the first enforced
while the others are silently ignored.

### Issue 1871

Verdict:
`holds`.
Evidence:
`package/i18n-compose/core/src/ast.ts:298-299` still reads:
"`fragment.sequence` composes labels,
noun phrases,
and external text with a single trailing space between parts.";
`package/i18n-compose/core/src/locale/en/render-fragment.ts:265` joins with `' '`,
while `package/i18n-compose/core/src/locale/zh/render-fragment.ts:194` joins with `''`
(the comment at line 187 says "no space separator in Chinese").
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A locale renderer following the documented sequence contract inserts a separator
that Chinese output does not use.

### Issue 1872

Verdict:
`holds`.
Evidence:
`package/i18n-compose/core/src/grammar-primitives.ts:107-110` still says `firstLetter` leaves
"except for tokens with a casing invariant (English `I`,
external proper names)" untouched;
`package/i18n-compose/core/src/render-helpers.ts:234` checks only `caseInvariants.has(firstToken)`,
and `package/i18n-compose/core/src/locale/en/types.ts:91` holds only `'I'`
(Catalan and Chinese invariant sets are empty),
with no external proper-name mechanism in the package.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer relying on the promised proper-name preservation gets `IOS app` from `firstLetter` applied to `iOS app`.

### Issue 1875

Verdict:
`holds`.
Evidence:
`package/test-harness/core-matrix/README.md:34-36` still says
"Each combination is fully isolated (separate container or separate process),
so concurrency is safe without additional coordination.",
and `:89-91` says executions are capped at `concurrency` "via `p-limit`";
`package/test-harness/core-matrix/src/container.ts:399` bind-mounts `${monorepoRoot}:/workspace` read-write,
`package/test-harness/core-matrix/src/host.ts:76-77` says host cells run as the current user,
`package/test-harness/core-matrix/src/matrix.ts:471-475` passes `concurrency` to each per-file `describe`
while the root `describe` at `:505-509` uses the default of 16
(`package/test-harness/core/src/describe.ts:478`),
and the limiter lives in `test-harness-core`
(`package/test-harness/core/src/describe.ts:304`),
not in `core-matrix`.
Cells therefore share files and the cap is per file,
not matrix-wide.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Trusting the isolation and single-cap claims lets concurrent cells on the host or the
bind-mounted checkout race on shared files and exceed the stated cap,
yielding wrong test outcomes.
