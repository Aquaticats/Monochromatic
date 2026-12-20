# Round 066 of 098 documentation issues: verdicts and classes

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file records the verdict,
evidence,
whether a real run met the state,
and the loss class for the twenty `documentation` issues of round 066 of 098,
read against `origin/main` at `c66596952b`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`: 17.
- `no longer holds`: 3.
- `cannot tell`: 0.

## Entries

### Issue 4678

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/rolldown.node.config.ts:3` and `package/pi-plugin/auto-mode/src/index.ts:3`
still hold an empty separator line after the summary,
while `package/pi-plugin/advisor/src/index.ts:3` carries the family's single-space separator line.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The separator whitespace is invisible in rendered TSDoc and misleads nobody.

### Issue 4681

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/dependency-footprint.md:10` still reads
"The owned package directory contains 13,349 regular-file paths totaling 106,478,753 bytes.",
`:157` still reads "`native/contract/native-index/native-parser.ts` qualifies manifest identity,",
and `:168` still reads "auto-mode retains the parsed operation projection used in actual provider requests.",
while the package is a placeholder with no `native` tree and no retirement marker in the document.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document names a native path that is not there and states present-tense responsibilities the removed code had,
so a reader relying on it gets a wrong account of the package.

### Issue 4682

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/compact-review-design.md:3` still reads "## Implemented architecture",
`:8` still reads "`prepared-dispatch.mjs` retains the actual prepared records,",
`:49` still names `test:native:producer-retirement`,
and `:149` still reads "The active artifact contains 1,030 regular files totaling 8,211,396 bytes.",
with no retirement header.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The implemented-architecture section directs a reader at a removed module and test task and describes the deleted native pipeline as live.

### Issue 4683

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/architecture.md:3` still reads
"Auto-mode owns review of a complete prepared Pi tool group before any member executes.",
`:100` still reads "The package occupies 7,354,649,993 apparent bytes at the initial measurement.",
and `:217` still reads "2 GiB `test:unit` run passes,",
with no retirement marker over the current-architecture claims.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The architecture document presents a removed pipeline and its measurements and test runs as the placeholder package's present state.

### Issue 4684

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/instruction-collection.md:428` still reads "EVQ:",
followed at `:429` by "Native event tests read retained manager receipts and assert capture succeeds;",
and no file on `origin/main` defines an `EVQ` rule.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stray label is a leftover token and the sentence beneath it keeps its plain meaning,
so nobody is misled.

### Issue 4685

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/planning/ground-up-rebuild-review.html:148` still carries
`<h3>A. Startup and operation review (Recommended)</h3>`
and,
in the same question's select,
`<option value="A">A. Startup and operational judgments (Recommended)</option>`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both labels name option A and the recorded answer stays `A`,
so the difference is wording only.

### Issue 4686

Verdict:
`holds`.
Evidence:
the 27 named PNGs still exist under `package/pi-plugin/auto-mode/doc/planning/ground-up-rebuild-review/`,
including `adaptive-dark.png`,
`complete-review-dependencies-dark.png`,
`individual-chart-autonomy-dark.png`
and `scenario-exception-dark.png`,
and `git grep` over `origin/main` finds no reference to any of them,
while `package/pi-plugin/auto-mode/doc/planning/ground-up-rebuild.md:950` says
"Historical documents and archived evidence are reported separately rather than counted as replacement implementation."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader seeking these archived captures must list the directory and guess from filenames which image shows what.

### Issue 4687

Verdict:
`holds`.
Evidence:
`package/pi-plugin/openai-fast/README.md:6` still reads
"and the complete offline suite pass against pi `1.0.0`.",
while `:17` records a re-verification against pi `1.5.1` on 2026-11-10,
and `pnpm-workspace.yaml:60` sets `'@earendil-works/pi-coding-agent': '>=1.10.0'`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The present-tense claim tells a reader the current verification runs against pi 1.0.0 when the catalog requires at least 1.10.0.

### Issue 4689

Verdict:
`holds`.
Evidence:
`package/pi-plugin/advisor/src/index.ts:72` still shows `{ "packages": ["./packages/pi-plugin/advisor"] }`,
while `package/pi-plugin/advisor/README.md:35` gives the tracked singular path
`"packages": ["./package/pi-plugin/advisor"]`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user who copies the TSDoc example configures a path that does not exist and the extension never loads.

### Issue 4699

Verdict:
`holds`.
Evidence:
`package/terminal-exec/cli/README.md:177` opens the Configuration (Linux) section,
which at `:199` and `:201` documents only the `-` exclusion prefix
("Prefix an entry ID with `-` to prevent it from appearing in the fallback scan:")
and mentions neither `+` nor `/execarg_default:`,
while `package/terminal-exec/cli/src/config.ts:177` parses `+` lines,
`:228` defines `EXECARG_PREFIX = '/execarg_default:'`,
and `:75` of the `parseConfigFiles` TSDoc still reads "All other lines are explicit entry ID preferences."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who needs the `+` inclusion marker or a default execarg must search the parser source to discover both features.

### Issue 4701

Verdict:
`holds`.
Evidence:
`package/terminal-exec/cli/src/exec.ts:2` still reads "Replaces the current process with the resolved terminal command.",
`package/terminal-exec/cli/rolldown.node.config.ts:11` still reads
"is `src/index.ts` (replaces the process via execvp).",
and `package/terminal-exec/cli/src/launch.ts:4` still reads
"Unlike the CLI entry which replaces the current process via {@link execvp},",
while `src/exec.ts:73` calls `spawn(` and `:79` to `:83` wait for the child's exit to set `process.exitCode`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented contract promises process replacement while the code keeps a parent alive,
so a maintainer relying on PID and signal behavior is wrong.

### Issue 4702

Verdict:
`no longer holds`.
Evidence:
commit `785860d6d7` rewrote the parameter doc,
and `package/terminal-exec/cli/src/cli.ts:35` now reads
"@param argv - Raw process arguments (excluding Node and script path)."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale Bun name was a wording mistake in one parameter comment and changed no behavior.

### Issue 4703

Verdict:
`holds`.
Evidence:
`package/terminal-exec/cli/src/exec.ts:93` still reads
"@mutates err - `caughtValueText` may invoke string-conversion hooks.";
commit `785860d6d7` removed `@mutates argv` from `src/cli.ts`,
but the annotation on `err` remains for a read with no mutation.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The remaining annotation breaks rule `JCH` in a code comment and has no runtime or user-visible effect.

### Issue 4704

Verdict:
`no longer holds`.
Evidence:
commit `d8ad664a0c` replaced the example,
and `package/terminal-exec/cli/src/index.ts:13` now reads `terminal-exec --title="My Shell" --dir=. -- bash`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
While the semicolon form stood,
a user following the example ran bash in the current shell instead of inside the new terminal.

### Issue 4705

Verdict:
`holds`.
Evidence:
`package/terminal-exec/cli/src/windows.ts:37` still reads "Resolution order,
each checked with the shared {@link which}:",
while `:71` returns the `cmd.exe` entry unconditionally after the `wt.exe` probe fails,
without calling `which` for `cmd.exe`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The contract tells a caller both candidates are checked even though the `cmd.exe` fallback is returned unverified.

### Issue 4706

Verdict:
`no longer holds`.
Evidence:
commit `71fa32c7d4` replaced the two platform `which` implementations,
moving both to `package/terminal-exec/cli/src/which.ts`
and removing the "Empty PATH" comments;
`which.ts:103` to `:105` default `pathEnv` to `process.env.PATH ?? ''`
and `:115` reads `const dirs = pathEnv.split(delimiter,);` with no claim that an empty path yields no candidates.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
While the comments stood,
a reader was told an empty `PATH` produced no candidates although the loop could probe the working directory.

### Issue 4707

Verdict:
`holds`.
Evidence:
`package/terminal-exec/cli/rolldown.node.config.ts:7` still reads "Node-side rolldown build for `cli-terminal-exec`.",
while `package/terminal-exec/cli/package.json:3` names `"@monochromatic-dev/terminal-exec-cli"`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old package name survives in a build-config comment and misleads nobody about the build's behavior.

### Issue 4710

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-limit.fuzz/src/coverage-report.ts:109` still calls
`packageRelative('file:///repo/package/upstream-fork/p-limit/src/p-limit.ts');`
and `:110` still reads `// => 'parse.ts'`,
while `:69` defines `SOURCE_MARKER` ending in `/p-limit/src/` so the shown input yields `p-limit.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example names a result the shown input cannot produce,
so a reader checking the projection gets a wrong expected value.

### Issue 4711

Verdict:
`holds`.
Evidence:
`package/upstream-fork/pify.fuzz/src/coverage-report.ts:109` and `:110` still show the `pify.ts` input
with `// => 'parse.ts'`,
`:75` still says "`test-support.ts` is excluded explicitly" although the pify fork has no `test-support.ts`,
and `:257` still passes object literals to `checkBaseline`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example claims a result the shown input cannot produce and a helper the package does not have,
so a reader gets wrong expectations.

### Issue 4714

Verdict:
`holds`.
Evidence:
`package/upstream-fork/p-limit.fuzz/src/coverage-report.ts:257` still passes
`checkBaseline({ baseline: { 'a.ts': 1 }, current: { 'a.ts': 1 } });`
while `:264` and `:265` declare both parameters as `ReadonlyMap<string, number>`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example gets code that does not type-check against the declared signature.
