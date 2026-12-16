# Round 008 of 098 documentation issues, verdicts and lost classes

This file records the documentation review of round 008 of 098 of the open issues
from the 2026-10-31 repository review,
read against `origin/main` at commit `b029a30ef9abf67b598fcc4fefdfbb124b09bcd2` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 2073

Verdict:
`holds`.
Evidence:
`doc/planning/local-rocm-vllm-lemonade.md:158` still names
`~/.config/monochromatic-dev/toolchain/plan.tools.data.ts` as the global plan owner,
and `doc/planning/local-rocm-vllm-lemonade.md:161` reads
"The plan already declares the ROCm `gfx110X` llama.cpp bundle at `b1358`."
That plan file no longer exists:
the global plan is now `~/.config/monochromatic-dev/toolchain/chromapm.plan.jsonc`,
whose lock `~/.config/monochromatic-dev/toolchain/chromapm.lock.json:799` pins version `b1408`,
and the document carries no in-place note for the moved path or version.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the document looks for a plan path that is not there
and reads a declared bundle version that the installed lock does not hold.

### Issue 2074

Verdict:
`holds`.
Evidence:
`package/linter/monochromatic-lint/README.md:36-39` still reads:
"Files ending in `.rs`,
`.md`,
and `.mdx` are linted;
other files are skipped."
while `package/linter/monochromatic-lint/README.md:13-14` says
"It also lints the shell scripts in the steps of GitHub Actions workflows and composite actions",
`README.md:3371-3372` defines workflow and action YAML hosts,
and `package/linter/monochromatic-lint/src/run_paths.rs:139-142` returns
`Some(Language::Yaml)` for a `.yml` or `.yaml` path that passes `is_actions_yaml`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The overview gives a wrong instruction about the files the tool lints,
so a reader relying on it expects workflow YAML to be skipped when it is linted.

### Issue 2081

Verdict:
`holds`.
Evidence:
`package/dom/core/README.md:1` reads `# module-dom`,
`package/dom/core/test/harness.html:5` reads `<title>module-dom test harness</title>`,
and `package/dom/core/package.json:3` names the package `"@monochromatic-dev/dom-core"`;
the test bridge still assigns `globalThis.moduleDom` in
`package/dom/core/src/test-setup.ts:26` and `package/dom/core/src/test-setup.ts:274`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader landing on the README must check `package.json` or the import examples
to map the title `module-dom` to the installed package name.

### Issue 2082

Verdict:
`holds`.
Evidence:
`package/dom/core/README.md:150` gives the heading `deepCloneNode(node)`
and `README.md:155` gives the signature `deepCloneNode<T extends Node>(node: T): T`,
while `package/dom/core/src/duplicateElement.ts:6` reads `@param element - Node to clone`
and `duplicateElement.ts:19` declares `deepCloneNode<const T extends Node,>(element: T,): T`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The parameter is positional and the README example calls `deepCloneNode(link,)` correctly,
so the wrong identifier misleads no caller's result.

### Issue 2088

Verdict:
`holds`.
Evidence:
`package/dom/core/src/duplicateElement.ts:19` exports `deepCloneNode`,
`duplicateElement.ts:57` exports `replicateElementAsParentContent`,
and `duplicateElement.ts:118` exports `replicateElementAsContentOf`;
the file and `package/dom/core/src/duplicateElement.e2e.test.ts` keep the stale name,
and `package/dom/core/README.md:266` lists `duplicateElement.ts` in the one-file-per-concern list.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader grepping the exported names does not find the defining file
and must search again for the stale `duplicateElement` name.

### Issue 2095

Verdict:
`holds`.
Evidence:
`package/figma/kiwi/README.md:50-51` still reads
"Any `canvas.fig` format version is accepted and reported as `canvasVersion`;
only the 8-byte prelude selects the file type."
while `package/figma/kiwi/src/canvas.ts:237-242` returns `new Uint8Array()` for `documentBytes`
when no zstd frame is found,
`package/figma/kiwi/src/decode.ts:484-485` turns empty document bytes into `FIGMA_DOCUMENT_ABSENT` silently,
and `package/figma/kiwi/RESEARCH.md:76-78` records an older version 52 export whose encoding differs.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader with an older or pre-zstd `canvas.fig` export follows the README's any-version promise
and gets an absent document with no diagnostic.

### Issue 2101

Verdict:
`holds`.
Evidence:
`package/figma/kiwi/src/index.unit.test.ts:28` still reads
"Reserved byte count after the null-terminated fig magic in the header."
and `index.unit.test.ts:36` builds `'fig-kiwie\0'`,
while `package/figma/kiwi/src/canvas.ts:64` sets `PRELUDE_LENGTH = 8`
and `canvas.ts:152-153` documents an 8-byte prelude followed by a little-endian uint32 version.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale comment describes only a test fixture's bytes incorrectly;
the fixture passes and no reader-facing instruction changes.

### Issue 2102

Verdict:
`holds`.
Evidence:
`package/figma/kiwi/src/zip.ts:6` reads `await extractZipEntries(new Uint8Array());`,
`package/figma/kiwi/src/parse.ts:6` reads `await parseFigmaFile(new Uint8Array());`,
and `package/figma/kiwi/src/canvas.ts:208` still runs
`await parseCanvasFig(new Uint8Array([102, 105, 103, 45, 107, 105, 119, 105, 101, 0, 0, 0, 0, 0, 0, 0]));`;
`zip.ts:221` throws `Cannot find ZIP end of central directory` on empty input,
and `canvas.ts:374` inflates the remaining schema bytes with `inflateRawAsync`,
which cannot decode that header-only payload.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying any of the three examples runs an invocation that throws instead of parsing.

### Issue 2127

Verdict:
`holds`.
Evidence:
`package/figma/to-penpot/TROUBLESHOOTING.import.md:22-23` still publishes:
`https://penpot.c.aquati.cat`
and `TROUBLESHOOTING.import.md:27-30` still publishes the team ID `<an identifier of the 8-4-4-4-12 shape>`
and the default project ID `<an identifier of the 8-4-4-4-12 shape>`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The entry is a publication-hygiene exposure of a private host and stable internal identifiers;
it gives no reader a failing instruction or lost work.

### Issue 2136

Verdict:
`holds`.
Evidence:
`package/observable/core/src/create-observable-async.ts:40` still carries the suppression
`/* oxlint-disable eslint/require-await, typescript/require-await -- async wrapper enables top-level await of construction even though construction itself is synchronous */`,
`create-observable-async.ts:48` repeats:
"Construction is synchronous;
the async wrapper lets callers `await` it in top-level module code.",
and `package/observable/core/README.md:69-70` repeats:
"Construction itself is synchronous,
but the promise lets callers `await` the container in top-level module code.";
no file under `doc/` cites this suppression,
and `doc/troubleshooting/async-function-return-await-settle-tick.md` covers only `p-map`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The false rationale is an internal justification and a missing rule `LN3` record;
callers who await the promise still get the container and no result changes.

### Issue 2137

Verdict:
`no longer holds`.
Evidence:
`package/observable/core/README.md:26` gives the heading `## State updates before the handler runs`
and `README.md:28-30` states:
"`setValue` writes the new value into the container before it calls `onChange`.
A handler that calls `getValue()` therefore observes the new value,
not the previous one."
`package/observable/core/src/create-observable.ts:33` states the same ordering,
so the claimed absence of the pre-handler write statement is not in today's tree;
the validation example at `README.md:117-135` still does not print the value after the catch,
but the ordering is documented.
Real run:
`met by a run`.
Lost while it stays:
`nothing a user meets`.
The cited documentation omission is gone,
so nothing stands for a reader to lose;
the remaining test gap does not change a user-visible result.

### Issue 2138

Verdict:
`holds`.
Evidence:
`package/observable/core/src/create-observable-core.ts:72-82` writes `state.current = newValue`
and then calls `notify` without any queue,
and `package/observable/core/src/create-observable-async.ts:84-92` awaits each `onChange` call;
`create-observable-async.ts:41-69` and `package/observable/core/README.md` nowhere state
that overlapping `setValue` calls are not serialized.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
The issue's runtime probe showed the handler for value 1 reading `getValue() === 2`,
so a caller following the docs under overlapping calls gets a wrong observed value and races persistence.

### Issue 2140

Verdict:
`holds`.
Evidence:
`package/observable/core/src/create-observable-async.ts:40` still uses the prefix `eslint/require-await`,
while `doc/troubleshooting/oxlint.md:192-197` lists eslint core rules as bare names with no prefix,
and `oxlint.md:215` says to normalise non-canonical prefixes during the next touch of the file.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The directive still suppresses the same rules,
so the non-canonical prefix costs no user a result or a step.

### Issue 2141

Verdict:
`holds`.
Evidence:
`package/observable/core/src/create-observable.ts:38` reads
"@param onChange - Synchronous callback invoked after each value change with new then previous value",
and `package/observable/core/src/create-observable-async.ts:54` reads
"@param onChange - Callback invoked after each value change with new then previous value;
may be async",
while `package/observable/core/src/create-observable-core.ts:72-82` has no equality check before writing and calling `notify`;
neither `create-observable.unit.test.ts` nor `create-observable-async.unit.test.ts` tests a same-value `setValue`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller relying on the documented change-only contract expects no handler call for an equal value,
but the handler fires,
so the observed callback sequence differs from the documented one.

### Issue 2143

Verdict:
`no longer holds`.
Evidence:
commit `20ee878b73` on 2026-12-15 joined the three noun-phrase wraps the issue cited,
and `package/observable/core/README.md:23-24` now reads
"then invokes the change handler with the new value followed by the previous value.",
`README.md:69-70` reads:
"Construction itself is synchronous,
but the promise lets callers `await` the container in top-level module code.",
and `README.md:77` reads:
"callers can `await setValue(...)` and catch the rejection."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The broken noun-phrase wraps are gone,
and the remaining layout costs no user a result or a step.

### Issue 2150

Verdict:
`holds`.
Evidence:
`doc/audit/tech-monorepo-manager-vet-2026-09-16/rescreen-list.md:39` heads `## RESCREEN`,
`rescreen-list.md:100` heads `## STAYS OUT, flags worth a second look`,
and `rescreen-list.md:124` heads `## STAYS OUT`;
`doc/audit/tech-monorepo-manager-vet-2026-09-16/discovery-expansion.md:89` still reads
"Webiny) and rows already SEEN;".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS headings and word break rules `WR3` and `MD6` only;
no reader gets a wrong instruction or a wrong result.

### Issue 2152

Verdict:
`holds`.
Evidence:
`doc/audit/tech-monorepo-manager-vet-2026-09-16/discovery-expansion.md:28-32` still cites
`discovery-github.md` lines 169 to 1940,
`discovery-registry.md` 181 to 624,
`discovery-web-repo.md` 134 to 373,
and `discovery-web-paged.md` 175 to 219;
today `discovery-github.md:511` is `## Candidates` and `:6362` is `## New taxonomy terms`,
`discovery-registry.md:508` is `## Candidates` and `:3704` is `## New taxonomy terms`,
`discovery-web-repo.md:368` is `## Candidates` and `:968` is `## Repository findings`,
and `discovery-web-paged.md:386` is `## New candidates` and `:508` is `## New taxonomy terms`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Anyone rebuilding the de-duplication set from the cited ranges pulls in ledger rows
and drops candidate tails,
so the derived known set is wrong.

### Issue 2155

Verdict:
`holds`.
Evidence:
`package/shell-argument/core/README.md:24` still claims
"the other `shellQuote` functions in the repository are private to one file with a different grammar."
Two private copies still use the same single-quote and `'\''` grammar:
`package/monorepo-task/cli/src/task-arguments.ts:63-74` (the file that replaced the cited `run.ts`)
and `package/search-fetch/core/src/migrate-bashrc.ts:123-132`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The false claim is about other internal copies and shields no user-facing instruction;
using this package's `shellQuote` still works as documented.

### Issue 2156

Verdict:
`holds`.
Evidence:
`package/shell-argument/core/src/error.ts:6` reads "Names the failing input in the message."
and `error.ts:8` reads `@param message - affected input and the valid remediation`,
while the only throw site `package/shell-argument/core/src/shell-quote.ts:31-32` throws
`new ShellArgumentError('A shell argument cannot contain a NUL character.')`,
naming neither the affected input nor a remediation.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A CLI user whose value contains NUL receives no indication which argument failed or how to fix it,
so they must search for the cause.

### Issue 2158

Verdict:
`holds`.
Evidence:
`package/shell-argument/core/README.md:49-60` lists the fixture values and ends at
"`printf` directives and non-ASCII text.",
omitting classes that `package/shell-argument/core/src/adversarial-fixture.ts` holds:
carriage return at line 32,
path separators at line 35,
comment-looking text at line 39,
tilde at line 42,
history at line 43,
and brace expansion at line 44;
the fixture TSDoc at `adversarial-fixture.ts:2-4` likewise omits path separators,
tilde and comment-looking text.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both enumerations are prose about a test fixture and change neither the fixture's behavior nor a user-facing instruction.
