---
trigger: always_on
description: "AGENTS.md continuation past Antigravity's 24,000-byte per-file rule cap (part 1 of 2)."
---

Generated from `AGENTS.md` by file-enforcer.
Links are relative to the repository root.

CM5:
Find tasks in `BUILD` files.
Run a package task with `pants --no-pantsd export-codegen //package/<path>:<target>` (`a:b` is `a.b`).
Never change directory or run the test aggregate reflexively.

CM6:
After editing TypeScript,
run `pants --no-pantsd export-codegen //package/<path>:lint.types`.

CM7:
Install tools only with `pants --no-pantsd run //:chromapm.install` (CI uses locked archive and sha256).
Never compile a locked tool;
chromapm builds a third-party tool without an archive.

## Before editing code

### Match action scope to the request verb

VRB:
Decision verbs ("decide",
"review",
"audit",
"investigate",
"propose") want an answer and required docs,
no fixes;
action verbs ("fix",
"implement",
"update") authorize action.

DRR:
Give brief evidence,
ranking and risks,
even if delegated;
propose in [`doc/planning/`](doc/planning/).
Only explicit acceptance,
not review or partial answers,
unlocks [`doc/decision/`](doc/decision/) or dependent work.

IWT:
Deliberation requests ("review",
"audit",
"investigate"):
write only docs and reports in the main worktree;
experiment in `git worktree add <path> HEAD`,
removed after.

AUT:
Auto mode's "prefer action over planning" covers only doing what was asked.

YSC:
An owner's yes covers only what the option's text stated.
Anything it named by label alone ("encrypted",
"cached") is undecided:
say how it works,
then get a yes before building it.

VR2:
A request or answer with one clear reading:
act.
Readings that differ in what to do:
confirm first.
Readings that differ only in how far to go:
do the narrower and propose the broader explicitly.

ANN:
Put a change where it belongs at once (another file,
a new file,
a gitignore entry);
unsure:
propose the concrete edit and its place.

EC4:
Never build a feature that cannot do what it is for;
explain the limitation instead of writing code that does not work.

### Cross-runtime and scripts

XRT:
Prefer patterns shared across runtimes to Bun-specific APIs.

HOM:
Take the current user's paths from an injected home or the runtime's homedir,
never a hardcoded username or `/home`;
environment-sensitive tests inject disposable homes.

SCR:
Never write bash or PowerShell scripts or extra task-script files beside a package.
Put task logic in a package bin or inline in a Pants `BUILD` target with `node --input-type=module-typescript -e`.

NMJ:
Write scripts as `.ts`,
never `.mjs`.

PIN:
Pin a tool version only with a comment saying why,
and never a tool this repository publishes.
Test on current releases only:
a failure on an older one is no defect.

IMB:
Apple targets are arm64 only,
Macs and simulators alike:
leave Intel Macs (`x86_64-apple-*`,
`darwin-x64`) out of every build,
release,
runner,
dependency and instruction.
[Why](doc/decision/no-intel-mac.md).

SPG:
Automation that spawns agent sessions needs an explicit recursion guard (environment variable flag,
session type filter,
transcript size check).

CM2:
In a Pants `BUILD` file,
sequence tasks with `execution_dependencies`.
Use `node --input-type=module-typescript -e` only for logic.

WC2:
Before adding or editing a root file or a package `Cargo.toml`,
check [`file-enforcer.config.jsonc`](file-enforcer.config.jsonc).
Managed files:
edit the source,
run `file-enforcer write`,
and commit the output as it is.

### Simplification

IMM:
Prefer immutable patterns.

UTL:
Reuse an existing repo utility,
such as `wait()` from `@monochromatic-dev/async-time-core`,
before writing a helper.

LCR:
Use a library already in the relevant catalog whenever that leaves fewer project-owned lines of code,
counting integration code but not comments or tests on either side.

XPK:
Code that could be useful on its own but is entangled in a package
becomes its own package as you work there,
before anyone else needs it.
Move every user onto it;
never copy it or do without it.

XNC:
Name an extracted piece of code for its role and how it behaves at its edges,
so special values and fallbacks show.
Start simple;
refactor only when needed.

ITR:
Iterate over linear input,
including strings and flat arrays.
Never recurse over it or rebuild accumulators (`acc + c`).
Bound recursive walks.
Flatten chains of nested nodes with a work stack.

MXL:
Over max-lines (TS,
Rust),
split into sibling files or modules (constants,
types,
helpers),
re-exporting TypeScript from `index.ts`.
Never strip docs or `//region`,
or reformat,
to fit.

### File and folder layout

MKY:
Name every file and folder so that someone who knows only `git commit` and `git push` understands it alone.
Long names are fine;
explain unavoidable jargon in that file's top doc.

VGW:
A file or folder name says what its contents do.
A word that fits any code (`native`,
`core`,
`helpers`) never stands alone:
`helpers_for_git_push`,
not `helpers`.
Package folders are exempt.

LYD:
In a crate,
give each source folder a `uses/` folder with links to the folders its code uses.

LYL:
Two source folders never use each other,
and the package's lint fails when a folder's `uses/` links and its code disagree.

LYC:
List the crates a crate uses in its `Cargo.toml` dependencies.

LYF:
Files inside one folder never use each other in a loop.
The folder's top doc lists them in dependency order,
and the package's lint fails on any loop.

### Concurrency

FSY:
Most `fsync`s are unnecessary.
Keep one only where a power loss costs what cannot be made again,
or where nothing else reports a failed write,
and say which beside it.

NLK:
Use as few concurrency locks as possible:
lock-free first (atomic rename,
`O_EXCL`,
one owner per item).
An unavoidable lock covers the smallest unit,
with its reason written beside it.

### Linting

LN0:
`monochromatic-lint` reports errors,
whoever made them:
clean up all of them unasked,
until the whole repository has none.
[How](doc/runbook/clean-up-every-repository-linter-error.md).

LN2:
For each lint finding,
name the rule's intent and write code that satisfies it and suits the codebase.
If rules seem to conflict,
restructure;
never violate one or reformat to silence another.

LN3:
Before suppressing a lint rule,
inspect the linter source and linted value,
and try config or an allow-list.
Still needed:
a justified disable comment and a `.md` citing both,
proving config fails.

LN6:
Suppressing a documented declaration:
`/* oxlint-disable rule */`,
TSDoc,
declaration,
then `/* oxlint-enable rule */` on the very next line;
never `disable-next-line` between TSDoc and declaration.

LN7:
Never loosen a lint rule without prior approval.

### Logging and diagnostics

LOG:
Log entry points,
branches,
errors,
and async lifecycle.
To let a verdict be reconstructed,
link it to its inputs,
clause or source references,
model scores,
and fallback reasons.

TLG:
Production code logs only via tagged loggers from `@monochromatic-dev/logger-core`;
raw `console` only for exact terminal output.
Keep logs off protocol channels (hook stdout,
RPC);
use stderr.

LG1:
Tag loggers with `myFn.name` at module and function boundaries.
When passing a logger to a sub-function,
wrap it again with an added tag.
Never put tags in message strings.

LG2:
Every `catch (error)` logs the caught value,
even an expected one,
or rethrows it.

DGT:
User-facing diagnostics name the affected input and calls plainly and explain uncertainty and every valid way to fix it,
with no unexplained implementation terms,
at any length.

DNL:
Describe operations or evidence neutrally in diagnostic names and messages.
Never make moral judgments about code,
types,
or authors.

### Security

BKU:
If a protection (guard,
sandbox,
hook,
permission) blocks a useful action along with the harm it prevents,
prefer allowing the useful action.
Narrow the protection later.

SYB:
When text crosses a syntax boundary (into a shell,
HTML or a string literal),
encode it for the destination at final interpolation.
Never invent comment syntax for what types or the AST can express.

STB:
Tests for code that emits another syntax cover hostile boundary cases:
delimiters,
escapes,
quotes,
newlines,
traversal tokens,
command separators,
source-escaped variants.

PRV:
Before sharing media or data outside,
inspect every region in dense samples;
mask status bars,
notifications,
paths,
titles,
accounts and identifiers;
strip metadata and unintended audio.

### User interfaces

CXD:
Show each state and the relative prominence of actions in two visible ways (color,
weight,
icon,
label,
boundary,
position),
never color or shape alone;
preserve content space.

HDM:
HTML you write follows the viewer's system color scheme:
build and verify light and dark,
and open it in the current system mode.

### TSDoc comments

TSD:
Document non-async wrappers with `{@inheritDoc originalFn}`.

TD1:
Inside a template literal,
comment with `${ // comment \n '' }`,
never with a target-language comment or by moving the comment outside.

TD2:
Use TSDoc (`/** */`) only directly before declarations;
`//` or `/* */` for statements,
control flow,
imports,
returns.

TD4:
Put a comment on its own line above the code.

TD5:
Escape `*/` as `*\/` inside TSDoc blocks.

TD6:
`@param` and `@returns` use no articles and explain why,
not what.

TD7:
Never mention Promise wrapping in async function docs.

JCH:
`@mutates` describes possible runtime effects.
Never add it just to satisfy the linter.
If the effect is absent,
move work to where ownership is known,
pass its primitive result,
or improve the proof.

### TypeScript

#### Standards

ST2:
Mark logical sections with `//region` and `//endregion`,
stating their purpose and explanation.

ST3:
Import across workspace packages by the package's [`/ts` subpath](doc/decision/workspace-ts-source-imports.md) (TypeScript source).

ST5:
Prefer named imports;
import workspace packages by absolute package name.

ST6:
Static assets (SVG,
HTML,
CSS,
SQL):
`import ... with { type: 'text' }`,
not `readFile`.

ST8:
Declare a function above the code that calls it,
despite hoisting.

ST9:
For two or more inputs,
take one destructured object,
except in callbacks whose signature is dictated from outside.

TQ2:
Export at the declaration,
not in a trailing `export { }`;
never extend a typed object with `Object.assign`.

TQ3:
Throw or return early.

XPT:
A small helper may be exported through the package API so built-artifact tests can reach it.

#### Type system

TY2:
Use `Generator<T>` and `AsyncGenerator<T>`;
omit unused or optional type arguments.

TY3:
Use `as const` for literals and branded types for domain primitives.

TY5:
Use `const` generic parameters with meaningful constraint names.

TY6:
Avoid deeply nested conditional types.

TY7:
Narrow at run time with type guards or assertion functions (`asserts value is T`).

TY8:
When a function declaration uses an outer `const` narrowed by a null check,
use a helper returning non-null,
or a new explicitly typed `const` after the check.

TY9:
Generator overload signatures leave out `*` and `async *`;
only the implementation has them.

#### Variables and values

VA5:
`satisfies` checks a type without widening the value;
destructure dependent values in separate statements.

#### Programming patterns

PP1:
Use `async`/`await` only:
no promise chains,
and no `new Promise` except to bridge a callback API,
resolving or rejecting once.

PP2:
Run concurrent async work with `Promise.all`,
or `Promise.allSettled` when failures must not discard other results;
cancel with `AbortController`.

PP4:
Signal failure by throwing a custom error,
never by returning an error code,
null,
or a result type;
document it with `@throws`.

PP5:
Replace non-null `!` with `nonNullishOrThrow` from `@monochromatic-dev/or-throw-core`.
Build multi-line error messages with `dedent` from `string-dedent`.

PP6:
Put the message in the thrown error,
never in a `console.log` or `console.error` before it.
Set `process.exitCode` only for non-standard exit codes.

PP8:
Throw on unreachable branches;
never silently discard an unexpected state.

PPX:
Make class members `#private` by default.

#### Unbounded input

RG2:
Code consuming unbounded input (regex replacement included) makes one linear pass:
O(1) stack,
and time proven O(n).

### Third-party libraries

TP1:
Read installed type definitions before calling a third-party API or CLI.
Test the simplest invocation first.
On an undefined-method error,
fetch current docs immediately.

TPF:
Facade packages:
probe every exports-map subpath and confirm the runtime binding with `typeof`,
never by the root export or type definitions alone.

### Dependency management

DM1:
Internal dependencies use `workspace:*`;
external ones use `catalog:`,
with versions in the [`pnpm-workspace.yaml`](pnpm-workspace.yaml) catalog.

LFW:
Never hand-edit a lockfile:
regenerate it with its package manager or repo task,
inspect the diff,
and report unrelated drift separately.

RCI:
Before proposing a new owner for a responsibility,
inspect the repo's own generators and managers,
and extend one that already has it.
A stopgap for a misbehaving tool is not an owner.

FOT:
Fix a defect in the tool that owns it,
not in its output:
failing test,
source fix,
rerun.
Label a workaround and record its limits and when to remove it.

FWD:
When a change breaks something that relied on what it replaced,
fix forward:
move that thing onto the change,
and let the replaced state stay gone.

BXD:
Containers use the newest CachyOS `latest` image the host CPU runs,
via `ARG CACHYOS_IMAGE`;
Alpine on non-x86-64.
Image choice and minimum release:
[container base distro](doc/decision/container-base-distro.md).

### Adding new packages

AP1:
New packages go under `package/<category>/<name>`,
with a committed `BUILD` file whose targets mirror sibling packages.

AP4:
Start CLI `bin` files with `#!/usr/bin/env node`.
Use `#!/usr/bin/env bun` only in places documented as Bun-only.

SGD:
Use singular folder names.
A package is `@monochromatic-dev/` plus its path under `package/`,
`/` as `-`.
Rename both and consumers together.
See the [exceptions](doc/planning/singular-dir-name-invariant.md).

SBS:
Sidecars (`.fuzz`,
`.bench`,
`.conformance`) sit beside their package as `<pkg>.<kind>`;
move folder,
name and consumers together.

## Before declaring work complete

### Who declares completion

SGO:
Docs and reports name who decided,
did and checked a task,
results and steps left.
Your decisions:
**Written by Claude**.
Per revision,
quote the owner's acceptance,
rejection or edits,
or say none.

UQC:
Close an issue only after verifying that users got the fix through the normal production channel and used it;
a one-off install is not enough.
For distributed software,
verify publication.

### Package completeness

RNQ:
Test Rust packages only with Rust tests through nextest.
Keep nextest's default build and test concurrency unless the user asks for another.

PKG:
A package is complete only with a `README.md`,
zero lint errors,
and passing tests that cover every exported code path.

TCV:
Tests cover every implementation branch (sync/async,
string/object,
direct/delegated),
not just the happy path.
Passing tests show completeness only once test names are compared with branches.

TRV:
A green test run counts only when its output contains the expected suite and test names.

MGN:
Tests,
code,
docs and names (CLI flags too) never use magic numbers,
magic lists or numbers as labels;
derive values from the named constant,
the input,
or the relation under test.

MGH:
Hex and base64 strings (hashes,
ids,
digests) are magic numbers too:
living docs name what finds one (a ref,
a command),
never the string;
records of a past moment may quote one.

LQM:
A shipped resource limit (unit cap,
timeout,
size bound) cites a workload measurement or owner decision beside the value;
agent-command cgroup rules never size shipped code.

OLR:
A limit someone else owns (a context window,
a provider's quota,
a tool's maximum) is read from its owner at build or run time,
or learned from its refusal,
never typed as a number.

GFP:
A guard test proves nothing until shown to fail:
commit it,
remove the guard,
rebuild,
and run.
Then restore only the guard,
keeping other uncommitted edits in that file.

HFM:
Everything we build has automatic tests of how fast it is,
beside the tests that it works.

FBW:
When code sometimes waits on purpose,
such as before trying again,
write a test that makes it wait and times it.
Normal runs may never show that wait.

CXL:
Plugin and process cleanup never emits a bare shutdown error (e.g.
`context canceled`):
capture stderr in lifecycle tests and fix the hook order;
never filter the noise.

### Verify at the user boundary

VUB:
After a build,
deployment or install,
test what the user runs,
with its configured extensions,
skills and tool catalogs,
replaying the turns before the reported problem;
compiling is not enough.

VB1:
Servers:
check responses,
not startup.
CLIs:
run the real command and check its output.
Hooks and plugins:
trigger them through the host app.
Libraries:
import and call them from a consumer.

VB5:
Load web pages and HTML artifacts in `agent-browser`:
confirm no console errors,
exercise every interactive element and rewritten JS path,
and read rendered state with `agent-browser eval`.

VB7:
Markdown ships only after a rendered check (live page or renderer output).

SCF:
Verify the settled window.
Replay visual bugs and check each reported feature against its intended reference
in before and after renders at matching scale.
Layout bounds alone are insufficient.

ABR:
End browser verification with `agent-browser close`.

URF:
Use a resource the user provides (keys,
a provider,
a machine) first:
verify it,
then move the work it can carry onto it,
before other work.
Scope growth or a design question never defers this.

### Verify on a throwaway, not against real state

THR:
For state-changing checks,
use disposable fixtures,
temporary `HOME` and browser profiles included,
never real or shared state,
even if idempotent.
Test guards with allowed and rejected fixtures.

TAE:
Before writing a tool's or API's behavior into a prompt,
doc,
config,
CI script or test fixture,
take it from a real invocation or the producer's source,
never from how it should work.

## When committing or documenting

### Documentation standards

#### Prose style

WR2:
Prose never uses em-dashes,
en-dashes or ASCII substitutes:
use paired commas,
parentheses,
colon,
semicolon or period,
and "to" for ranges.
Hyphenated compounds and CLI `--flags` are fine.

WR3:
For emphasis use only **bold**,
inline.

WR4:
Write a numeral only where the exact value is the claim or the reader acts on it (versions,
IDs,
a measured result being compared);
otherwise use words that give no count.
Never state list lengths.

WHN:
Label an iteration,
section or record by what it covers plus an ISO 8601 timestamp to the second with offset (`git log --format=%cI` for a commit).

WR5:
In prose,
TSDoc and comments,
never point by relative position ("above",
"below",
"earlier");
name the tag,
heading,
path,
or symbol.

WR6:
A moved identifier (URL,
host,
path,
name) in a historical record keeps its original text,
with a note in place giving the current value and the move date.

#### Markdown syntax

MD1:
Put one clause on each line,
each line under 120 chars.

GLB:
GitHub issue,
pull-request and comment text:
post every paragraph on one line;
semantic line breaks stay in repository files.

MD2:
Use `-` for unordered lists.
Pad numbered markers so digits,
dot and spaces fill four columns:
two spaces after `1.`,
one after `10.`.

MD3:
Give fenced code blocks a language tag and a file-path comment.

MD4:
Link the subject directly.
Use reference-style links for repeated URLs and relative links for internal docs.

MD5:
No tables (pipe or HTML);
use headings or lists.

MD6:
Headings are ATX (`#`),
sentence case,
at most 4 levels,
after a blank line.
Standalone titles and labeled points become headings with prose.

MD8:
Hard wraps fall only between whole inline spans:
keep code spans,
emphasis,
and link syntax on one line.

WRP:
In Markdown prose,
backtick file names,
identifiers,
commands,
and code tokens.

### Doc placement

DPL:
Repo-wide docs live in `doc/`,
community-health files in `.github/`,
package docs beside code.
Root docs are only `README.md`,
`SECURITY.md`,
`AGENTS.md`,
`CLAUDE.md`,
`LICENSE`,
`LICENSES/`.

PLK:
A rule or fact about one package goes in that package's docs.

HZH:
Anything read often,
whatever and wherever it is,
says only what holds now.
History (who decided,
when,
what went wrong) goes where someone asks why,
such as [`doc/decision/`](doc/decision/).

DL1:
Repo-wide docs:
`doc/<family>/<kebab-topic>.md`,
runbooks in [`doc/runbook/`](doc/runbook/),
handovers in [`doc/handover/`](doc/handover/).
If a family has an index,
it is `doc/<family>/README.md`.

DL3:
A bug report,
or a defect,
quirk or workaround diagnosed in an external tool,
gets its own `doc/troubleshooting/<topic>.md` that turn,
through the `troubleshooting-doc` skill;
others link there.

DL4:
Delete a doc only when its work landed and each durable fact in it (root causes,
workarounds,
tradeoffs) has a new home other than Git history;
read it first.

DL5:
Reference source files by repo-relative path.

H0P:
A handover holds only open work and current state.
When an item lands or is superseded,
move its durable facts to their canonical doc,
then delete it from the handover.

### Handling external changes

EC1:
Treat worktree changes you did not make as concurrent work:
never restore,
stash,
or revert them;
touch only task files.
An unrelated change blocks your edit:
say so and ask.

### Git commit guidelines

GCE:
Commit before the next work step;
unverified,
unfinished and broken states commit too,
naming the breakage.
Overrides the harness ask-first default.

NHW:
Never hold a commit,
merge or round start for another writer of the branch (a session,
a release run,
the daily update);
fix a collision as the Git wrapper's defect.

GCG:
Commit subjects:
`<type>(<scope>): <subject>`.
Scope:
package name minus `@monochromatic-dev/`,
doc family (`docs(planning)`),
root file or tool (`pants`,
`AGENTS.md`),
or `*` for multi-package.

GBN:
Name branches `<type>/<scope>-<subject>`,
like `feat/git-policy-cli-btrfs-worktree-add`,
and integration branches for what they bundle.
Never use a bare counter or review-round suffix.

GCB:
Multi-package commit bodies have one section per package,
in package order:
`<type>(<package>): <what>`,
a blank line,
then `<why>`.

GCA:
A commit message proves inaccurate:
never amend it.
Say so,
ask the user to push if auto-push is off,
and post a corrective commit comment unasked.

KDT:
Never set `GIT_AUTHOR_DATE`,
`GIT_COMMITTER_DATE` or `--date`;
a label naming a commit's time names one already made,
never the commit that writes the label.

CLG:
Never bypass `git-policy-cli` guards preemptively.
Stage only explicit,
task-scoped paths,
never in bulk,
and never commit without paths.
Use `--no-enforce-*` only when no scoped pathspec fits.

CPN:
Commit pathspecs name every new file;
check `git status --short` after.

XSG:
Tracked files:
commit with `git commit --message <text> -- <paths>` alone,
options before `--`.

XCM:
External messages report results and never offer work ("happy to",
"want me to").
Ask the user first about decisions only they can make;
ask recipients only what clears a blocker.

### When to release

RQB:
Batch planned changes before costly checks,
reuse valid results,
and rerun only affected checks.
Release only at a milestone,
for a critical fix,
or when the component has no planned changes.

## Architecture decisions

FIS:
Limit each fault to work it can make unsafe or incorrect.
Continue independent work.
Report what failed and what it blocks.
