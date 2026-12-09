---
trigger: always_on
description: "AGENTS.md continuation past Antigravity's 24,000-byte per-file rule cap (part 1 of 2)."
---

Generated from `AGENTS.md` by file-enforcer.

NLD:
 Every subagent brief quotes the synthetic-load ban;
 before closing its worktree,
 stop every process and `systemd-run` unit the subagent left (check `ps`,
 `systemctl --user list-units`).

NQH:
 Never wait for a quiet host or clean checkout:
 other sessions load one and dirty the other.
Design and measure for both as found,
 alternating arms with a same-binary control;
 report counts.

NHR:
 Normal here,
 sometimes a cause,
 never an excuse or a reason to wait:
 high CPU load,
 memory pressure and swap,
 slow SSD and I/O,
 nearly full disk or GPU memory,
 process and descriptor limits near exhaustion.

SLW:
 Slower under host pressure is our defect:
 measure,
 under that pressure,
 what we add over the baseline (native tool,
 last release);
 remove it,
 make it cheaper,
 or move it off the waiting path.

SUF:
 A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
 report the measured cause,
 never host load.

NHP:
 Normal here,
 never excuses:
 a process killed at any instruction,
 a closed terminal or broken pipe,
 slow fsync,
 unusual filesystems,
 DNS or mirror trouble.

RBT:
 A reboot can make data on this machine's garbage SSD permanently unreadable:
 commit and push before any reboot,
 and never count on uncommitted files,
 scratch,
 or caches surviving one.

MXA:
 Before starting a Pi run or subagent,
 count every agent going on the machine,
 all sessions;
 start none past the cap in `doc/handover/agents-at-once-on-this-machine.md`.

FHU:
 Real jobs may use almost the whole host:
 size `CPUQuota` near `nproc` minus a few threads,
 `MemoryMax` near available memory;
 run independent jobs in parallel.
Synthetic load stays banned.

BOX:
 Third-party benchmarks run mount-free,
 inputs baked into the image.

DCB:
 Never run or have agents run catastrophic commands (`sudo rm -rf /`,
 `mkfs`,
 `dd of=/dev/sda`,
 fork bombs),
 even as guardrail tests;
 test guardrails with moderately dangerous ones.

FDL:
 `find` deletions:
 list matches with `-print`,
 then delete exactly those paths in a separate command;
 `-delete` implies `-depth`,
 which turns `-prune` into a no-op.

RLW:
 Deletions as issued (`rm`,
 `rmdir`,
 `unlink`,
 `shred`,
 `find -delete`) never contain variables (`$HOME`,
 `${DIR}`):
 write every path literally;
 an empty variable widens what gets deleted.

VKI:
 Synthetic key input:
 nested compositor or caller-independent broker only;
 never `ydotool` from an agent command (key-down can cancel the caller before key-up,
 wedging desktop input).

### Essential commands

CM1:
 Narrow package work:
 run that package's task,
 never reflexive repo-root `mise run test`.

CM3:
 All tasks via `mise run`;
 never `pnpm exec`,
 package scripts,
 or raw tools (`tsc`,
 `tsdown`,
 `bun test`).
No suitable task:
 add one to package `mise.toml`;
 tests may run via `node <file>` meanwhile.

CM5:
 Find tasks in root + package `mise.toml`;
 run as `mise run //package/<path>:<task>`,
 not `mise run --cd`.

CM6:
 After editing TypeScript,
 run `mise run //package/<path>:lint:types`;
 nothing type-checks automatically.

CM7:
 Install tools only via `mise run toolchain:install`
 (containers,
CI:
the lock row's archive and sha256);
 never compile a locked tool this repo publishes;
 mpm-shadow can still compile a third-party one
 when no archive fits.

## Before editing code

### Match action scope to the request verb

VRB:
 Decision verbs ("decide",
 "review",
 "audit",
 "investigate",
 "propose"...) want an answer + required docs,
 no fixes;
 action verbs ("fix",
 "implement",
 "update"...) authorize action.

DRR:
 Recommendations,
 even delegated:
 brief evidence,
 ranking,
 risks;
 proposals in `doc/planning/`;
 only explicit acceptance (not review or sub-question answers) unlocks `doc/decision/` or dependent work.

IWT:
 Deliberation requests ("review",
 "audit",
 "investigate"...):
 main worktree gets doc/report writes only;
 experiment in `git worktree add <path> HEAD`,
 removed after.

AUT:
 Auto mode's "prefer action over planning" covers executing the requested action,
 never expanding scope or acting on adjacent undecided choices.

YSC:
 An owner's yes covers only what the option's text stated.
 Whatever the option named by a label alone ("encrypted",
 "cached") is undecided:
 say how it works,
 then get a yes before building it.

VR2:
 Request or answer with one clear reading:
 act.
Readings differing in what to do:
 confirm first.
Readings differing only in how far to go:
 do the narrower,
 propose the broader explicitly.

ANN:
 Put changes where they belong immediately (other file,
 new file,
 gitignore entry);
 unsure:
 propose the concrete edit + location.

EC4:
 Never implement features that can't achieve their intended effect;
 explain the limitation instead of writing non-functional code.

### Cross-runtime and scripts

XRT:
 Prefer cross-runtime patterns over Bun-specific APIs.

HOM:
 Derive current-user paths from injected home or runtime homedir,
 never a hardcoded username or `/home`;
 environment-sensitive tests inject disposable homes.

SCR:
 Never write bash/powershell scripts or `mise.<action>.ts` files;
 put task logic inline via `shell = "node --input-type=module-typescript -e"` or in a package bin.

NMJ:
 Write scripts as `.ts`,
 never `.mjs`:
 node runs TypeScript directly by stripping types,
 so `.mjs` has no advantage,
 and autofix runs have corrupted it.

PIN:
 Pin tool versions only with a comment explaining why,
 never tools this repository publishes;
 test on current releases only:
 an older one's failures are no defect.

SPG:
 Automation that spawns agent sessions needs explicit recursion guards (env var flag,
 session type filter,
 transcript size check).

CM2:
 `mise.toml` tasks:
 sequence with `run = ["a", "b"]`,
 never `;` or `:::` chaining;
 `shell = "node --input-type=module-typescript -e"` only for logic.

WC2:
 file-enforcer manages root files (`CLAUDE.md`,
 ...) and package `Cargo.toml`:
 check `file-enforcer.config.jsonc` before editing or adding one;
 if managed,
 edit its source,
 run `file-enforcer write`,
 commit output as-is.

### Simplification

IMM:
 Prefer immutable patterns.

UTL:
 Reuse existing repo utilities (e.g. `wait()` from `@monochromatic-dev/async-time-core`) before writing helpers.

XNC:
 Name extracted concepts by role and boundary behavior,
 revealing sentinel and fallback semantics;
 start simple,
 refactor only when needed.

ITR:
 Linear input (strings,
 flat arrays):
 iterate;
 never recurse or rebuild accumulators (`acc + c`).
Recurse only bounded structural walks;
 flatten spines with a work stack.

MXL:
 Over max-lines (TS,
 Rust):
 split into sibling files/modules (constants,
 types,
 helpers),
 re-exporting from `index.ts`;
 never strip docs/`//region` or reformat to fit.

### File and folder layout

MKY:
 Name every file and folder so someone who knows only `git commit` and `git push` understands it alone;
 long names are fine;
 jargon nothing can replace is explained in that file's top doc.

VGW:
 Each file and folder name says what its contents do;
 a word that fits any code (`native`,
`core`,
`helpers`) never stands alone:
 `helpers_for_git_push`,
not `helpers`.
Package folders are exempt.

LYD:
 Show who depends on whom in the tree:
 every source folder inside a crate holds a `uses/` folder of links to the folders its code uses.

LYL:
 Two source folders never use each other,
 and the package's lint fails when a folder's `uses/` folder of links and its code disagree.

LYC:
 A crate lists the crates it uses in its `Cargo.toml` dependencies,
never in a `uses/` folder;
 cargo refuses loops between crates.

LYF:
 Files inside one folder never use each other in a loop;
 the folder's top doc lists them in dependency order,
 and the package's lint fails any loop.

### Concurrency

NLK:
 Concurrency is lock-free first (atomic rename,
 `O_EXCL`,
 one owner per item);
 an unavoidable lock covers the smallest unit,
 never a whole repository,
 with its reason written beside it.

### Linting

LN1:
 Lint rules in apparent conflict:
 restructure (split,
 extract,
 rename);
 never violate one or reformat to silence another.

LN2:
 Each lint finding is a design signal:
 name the rule's intent,
 then write the best code shape satisfying it and the codebase.

LN3:
 Before suppressing a lint rule:
 inspect linter source + linted value;
 try config/allow-list.
Remaining suppression:
 justified disable comment plus `.md` doc citing both,
 proving config fails.

LN6:
 Suppressing a documented declaration:
 `/* oxlint-disable rule */`,
 TSDoc,
 declaration,
 `/* oxlint-enable rule */` on the very next line;
 never `disable-next-line` between TSDoc and declaration.

LN7:
 Never loosen lint rules without prior approval.

### Logging and diagnostics

LOG:
 Log entry points,
 branches,
 errors,
 and async lifecycle.
Decision logs retain correlated inputs,
 clause/source references,
 model scores,
 and fallback reasons sufficient to reconstruct a verdict.

TLG:
 Production code logs only via tagged loggers from `@monochromatic-dev/logger-core`;
 raw `console` only for exact terminal output.
 Logs stay off protocol channels (hook stdout,
 RPC);
 use stderr.

LG1:
 Tag loggers at every module + function boundary with `myFn.name`,
 re-wrapping with an added tag when passing to a sub-function;
 never embed tags in message strings.

LG2:
 Every `catch (error)` uses its binding:
 log the caught value (even expected) or rethrow.

DGT:
 User-facing diagnostics:
 name the affected input and calls plainly;
 explain uncertainty and every valid remediation path;
 no unexplained implementation terms;
 length is unconstrained.

DNL:
 Diagnostic names and messages use neutral operation or evidence terms,
 never moral judgments of code,
 types,
 or authors.

### Security

SYB:
 Text crossing syntax boundaries obeys destination grammar:
 encode at final interpolation.
Never invent comment-string DSLs for relations the type system or AST can express or infer.

STB:
 Tests for code emitting another syntax include adversarial boundary cases:
 delimiters,
 escapes,
 quotes,
 newlines,
 traversal tokens,
 command separators,
 source-escaped variants.

PRV:
 Before sharing media or data externally:
 inspect every region in dense samples;
 mask status bars,
 notifications,
 paths,
 titles,
 accounts,
 identifiers;
 strip metadata + unintended audio.

### User interfaces

CXD:
 Any UI or state output:
 mark states and action prominence with two visible channels (color,
 weight,
 icon,
 label,
 boundary,
 position),
 never color or shape alone;
 preserve content space.

HDM:
 Agent-authored HTML follows the viewer's system color scheme:
 build + verify light and dark;
 open it in current system mode.

### TSDoc comments

TSD:
 Non-async wrappers document via `{@inheritDoc originalFn}`.

TD1:
 Comments inside template literals:
 `${ // comment \n '' }`,
 never target-language comments or moving the comment outside.

TD2:
 TSDoc (`/** */`) only directly before declarations;
 `//` or `/* */` for statements,
 control flow,
 imports,
 returns.

TD4:
 Comments go on their own line above code,
 never trailing it.

TD5:
 Escape `*/` as `*\/` inside TSDoc blocks.

TD6:
 `@param`/`@returns`:
 no articles;
 explain why,
 not what.

TD7:
 Async function docs never mention Promise wrapping.

JCH:
 Never write `@mutates` for absent effects:
 move work to an ownership-known boundary,
 pass its primitive result,
 or improve the proof;
 contracts describe possible runtime effects,
 not analyzer gaps.

### TypeScript

#### Standards

ST2:
 Mark logical sections with `//region`/`//endregion`,
 stating purpose + explanation.

ST3:
 Cross-package workspace imports use the package's `/ts` subpath (TypeScript source),
 never built output;
 rationale:
 `doc/decision/workspace-ts-source-imports.md`.

ST5:
 Prefer named imports;
 import workspace packages by absolute package name.

ST6:
 Static assets (SVG,
 HTML,
 CSS,
 SQL):
 `import ... with { type: 'text' }`,
 not `readFile`;
 build tooling resolves them.

ST8:
 Declare functions before calling them in source order,
 despite hoisting.

ST9:
 Functions with 2+ parameters take one destructured object,
 except callbacks with externally dictated signatures.

TQ2:
 Export at declaration,
 not in a trailing `export { }`;
 never extend typed objects via `Object.assign`.

TQ3:
 Throw + return early.

XPT:
 Exporting small helpers through the package API so built-artifact tests reach them is allowed.

#### Type system

TY2:
 Write `Generator<T>`/`AsyncGenerator<T>` without unused or optional type arguments.

TY3:
 `as const` for literals;
 branded types for domain primitives.

TY5:
 `const` generic parameters with meaningful constraint names.

TY6:
 Avoid deeply nested conditional types.

TY7:
 Runtime narrowing:
 type guards or assertion functions (`asserts value is T`).

TY8:
 `const` narrowing doesn't reach function declarations:
 use a helper returning non-null,
 or a new explicitly typed `const` after the null check.

TY9:
 Generator overload signatures omit `*`/`async *`;
 only the implementation has them.

#### Variables and values

VA5:
 `satisfies` checks types without widening;
 destructure dependent values in separate statements.

#### Programming patterns

PP1:
 `async`/`await` only:
 no promise chains or `new Promise` except a callback-API boundary bridge that resolves or rejects once.

PP2:
 Concurrent async work:
 `Promise.all`,
 or `Promise.allSettled` when failures must not discard other results;
 cancel via `AbortController`.

PP4:
 Signal failure by throwing custom error classes,
 never error codes,
 null,
 or result types;
 document with `@throws`.

PP5:
 Replace `!` with `nonNullishOrThrow` (`@monochromatic-dev/or-throw-core`);
 build multi-line error messages with `dedent` (`string-dedent`).

PP6:
 Put error text in the thrown error,
 not a preceding `console.log`/`console.error`;
 set `process.exitCode` only for non-standard exit codes.

PP8:
 Throw on unreachable branches;
 never silently discard unexpected states.

PPX:
 Class members default to `#private`.

#### Unbounded input

RG2:
 Code consuming unbounded input
 (regex replacement included)
 makes one linear pass (O(n) time,
 O(1) stack),
 proven O(n) for unbounded input.

### Third-party libraries

TP1:
 Third-party APIs and CLIs:
 read the installed type definitions before calling;
 on an undefined-method error,
 fetch current docs immediately;
 test the simplest invocation first.

TPF:
 Facade packages:
 probe every exports-map subpath and confirm the runtime binding with `typeof`;
 the root export and type definitions alone never prove a binding exists.

### Dependency management

DM1:
 Internal dependencies use `workspace:*`;
 external ones use `catalog:`,
 with versions in the `pnpm-workspace.yaml` catalog.

LFW:
 Never hand-edit lockfiles:
 regenerate via the owning package manager or repo task,
 inspect the generated diff,
 report unrelated drift separately.

RCI:
 Before proposing a new owner for a responsibility,
 inspect existing repo-owned generators and managers;
 extend one that already owns it.
 A stopgap for a misbehaving tool is not an owner.

FOT:
 Fix defects in their owning tool:
 failing test,
 source fix,
 rerun.
Never hand-correct output.
Label workarounds and record their limits and removal condition.

BXD:
 Containers use the newest CachyOS `latest` image the host CPU runs,
 via `ARG CACHYOS_IMAGE`;
 Alpine on non-x86-64.
Resolver,
 release-floor split:
 `doc/decision/container-base-distro.md`.

### Adding new packages

AP1:
 New packages go under `package/<category>/<name>`.

AP2:
 New packages get a `mise.toml` with tasks mirroring sibling packages.

AP4:
 CLI packages with `bin`:
 `#!/usr/bin/env node` as the first line,
 or Unix falls back to `/bin/sh` and hangs;
 `#!/usr/bin/env bun` only in documented Bun islands.

SGD:
 Dir segments singular;
 package name = `@monochromatic-dev/` + path under `package/`,
 `/` -> `-`.
Rename dir + name + consumers together.
Exemptions:
 `doc/planning/singular-dir-name-invariant.md`.

SBS:
 Sidecars (`.fuzz`,
 `.bench`,
 `.conformance`) sit beside their subject package as `<pkg>.<kind>`,
 never under a per-kind top-level dir;
 move dir,
 name,
 and consumers together.

## Before declaring work complete

### Who declares completion

SGO:
 Only the owner declares work complete,
 final or approved.
An agent must mark its docs and reports incomplete,
 unapproved or non-final,
 stating what was done and checked,
 by whom,
 and what is open.

### Package completeness

RNQ:
 Rust packages use Rust tests through nextest,
 never TypeScript tests.
Use nextest's default build and test concurrency unless the user specifies otherwise.

PKG:
 A package is complete only with `README.md`,
 zero lint errors,
 and passing tests covering every exported code path.

TCV:
 Tests cover every implementation branch (sync/async,
 string/object,
 direct/delegated),
 not just the happy path;
 passing tests show completeness only after comparing test names against branches.

TRV:
 A green test run counts only when its output contains the expected suite and test names;
 an unawaited lazy suite exits 0 while running nothing.

MGN:
 Tests,
 code and docs never use magic numbers,
 magic lists or ordinal labels;
 derive values from the named constant,
 the input,
 or the relation under test,
 so a legitimate change breaks nothing.

LQM:
 Shipped resource limits (unit caps,
 timeouts,
 size bounds) cite a workload measurement or owner decision beside the value;
 agent-command cgroup rules never size shipped code.

OLR:
 A limit someone else owns (a model's context window,
 a provider's quota,
 a tool's maximum) is read from its owner at build or run time
 or learned from its refusal;
 never typed as a number.

GFP:
 A guard test proves nothing until shown to fail:
 commit it,
 remove the guard,
 rebuild,
 run,
 restore;
 restoring discards uncommitted work on that file.

CXL:
 Plugin and process cleanup must not emit bare shutdown errors (e.g. `context canceled`):
 capture stderr in lifecycle tests and fix hook ordering;
 never filter the noise.

### Verify at the user boundary

VUB:
 After build,
 deployment,
 or install,
 verify the consumer with configured extensions,
 skills,
 tool catalogs,
 and the reported interaction's preceding turns;
 compilation alone is insufficient.

VB1:
 Servers:
 check responses,
 not startup.
CLIs:
 run the real command,
 check output.
Hooks/plugins:
 trigger via the host app.
Libraries:
 import and call from a consumer.

VB5:
 Web pages/HTML artifacts:
 load in `agent-browser`,
 confirm no console errors,
 exercise every interactive element,
 read rendered state via `agent-browser eval`;
 drive each rewritten JS path.

VB7:
 Markdown ships only after a rendered check (live page or renderer output);
 lint misses CommonMark emphasis edge cases.

SCF:
 Before accepting a screenshot,
 verify the target application/window and intended rendered state;
 recapture mismatches or transitional frames.

ABR:
 End browser verification with `agent-browser close`:
 open pages keep animating,
 and WebAudio unlocked by scripted clicks plays on system speakers.

URF:
 A user-provided resource (keys,
 a provider,
 a machine) is used first:
 verify it,
 then move the work it can carry onto it,
 before other work;
 scope growth or a design question never defers this.

### Verify on a throwaway, not against real state

THR:
 State-mutating verification uses disposable fixtures,
 including temporary `HOME` and browser profiles,
 never real/shared state,
 even when idempotent;
 guard tests need allowed and rejected fixtures.

TAE:
 Before prescribing tool/API behavior in prompts,
 docs,
 configs,
 CI scripts
 or test fixtures,
 take it from a real invocation
 or the producer's source,
 never from how it should work.

## When committing or documenting

### Documentation standards

#### Prose style

WR2:
 Prose never uses em-dashes,
 en-dashes,
 or ASCII substitutes for them:
 use paired commas/parentheses,
 colon,
 semicolon,
 or period;
 "to" for ranges.
Hyphenated compounds and CLI `--flags` are fine.

WR3:
 Emphasis:
 **bold** inline only;
 never italics or ALL CAPS.

WR4:
 Numerals only where the exact value is the claim
 or the reader acts on it
 (versions,
 IDs,
 a measured result being compared);
 otherwise count-neutral words;
 never list lengths.

WHN:
 Label an iteration,
 section or record by what it covers plus a second-precise ISO 8601 timestamp with offset
 (`git log --format=%cI` for a commit),
 never a round number or a bare date.

WR5:
 Never point by relative position ("above",
 "below",
 "earlier");
 name the tag,
 heading,
 path,
 or symbol,
 in prose,
 TSDoc,
 and comments.

WR6:
 A moved identifier (URL,
 host,
 path,
 name) in a historical record keeps its original text
 plus an in-place note giving the current value and the move date;
 never leave it pointing nowhere.

#### Markdown syntax

MD1:
 Break lines at semantic boundaries,
 under 120 chars,
 so text reads without editor wrapping.

GLB:
 GitHub issue,
 pull-request and comment text turns each newline into a line break:
 post every paragraph on one line;
 semantic line breaks stay in repository files.

MD2:
 `-` for unordered lists;
 pad numbered markers so digits,
 dot and spaces fill four columns,
 as `1.` then two spaces and `10.` then one.

MD3:
 Fenced code blocks with language tags and file-path comments.

MD4:
 Reference-style links for repeated URLs;
 relative links for internal docs.

MD5:
 No tables (pipe or HTML);
 use headings or lists.

MD6:
 Headings:
 ATX,
 sentence case,
 max 4 levels,
 blank line before.
Standalone titles and labeled points become headings plus prose,
 never bold lines or bold-label bullets.

MD8:
 Hard wraps fall only between whole inline spans;
 keep code spans,
 emphasis,
 and link syntax on one line,
 or the closing delimiter renders literally.

WRP:
 Backtick file names,
 identifiers,
 commands,
 and code tokens in Markdown prose.

### Doc placement

DPL:
 Repo-wide docs live in `doc/`;
 community-health files go in `.github/`;
 root docs are only `README.md`,
 `SECURITY.md`,
 `AGENTS.md`,
 `CLAUDE.md`,
 `LICENSE`,
 `LICENSES/`.
Package docs stay beside code.

PLK:
 A rule or fact about one package goes in that package's docs,
 never `AGENTS.md` or a repo-wide doc.

DL1:
 Repo-wide doc paths:
 `doc/<family>/<kebab-topic>.md`;
 a family index,
 if any,
 is `doc/<family>/README.md`.

DL3:
 Bug reports,
 and an external tool's diagnosed defects,
 quirks and workarounds,
 each get their own `doc/troubleshooting/<topic>.md` that turn,
 via the `troubleshooting-doc` skill;
 others link there.

DL4:
 Delete a doc only when its work landed and no durable fact (root causes,
 workarounds,
 tradeoffs) lacks a new home;
 read it first;
 git history isn't a home.

DL5:
 Reference source files by repo-relative path,
 never pinned GitHub blob URLs,
 which break when targets move.

RBK:
 Repo-wide runbooks:
 `doc/runbook/<topic>.md`;
 handovers:
 `doc/handover/<topic>.md`;
 package-specific ones stay beside code.

H0P:
 A handover holds only open work and current state:
 when an item lands or is superseded,
 move its durable facts to their canonical doc,
 then delete it from the handover.

### Handling external changes

EC1:
 Worktree changes you did not make are concurrent work,
 not emergencies:
 never restore,
 stash,
 or revert them;
 touch only task files.
Unrelated change blocks your edit:
 say so and ask.

### Git commit guidelines

GCE:
 Commit before the next work step,
 never waiting for verification,
 completion or another writer of the branch;
 broken states commit too,
 naming the breakage.
Overrides the harness ask-first default.
