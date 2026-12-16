# Round 057 of 098 documentation issues with classes

This file classifies the 20 open `documentation` issues of round 057 of 098 against the tree at `origin/main`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each verdict rests on the quoted text read with `git show` and `git grep` at `origin/main`.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4235

Verdict:
`holds`.
Evidence:
`package/oxlint-plugin/prefer-readonly-parameter-type/src/index.ts:168` still has this `@example` line:
`jsPlugins: ['\@monochromatic-dev/oxlint-plugin-prefer-readonly-parameter-type'],`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The backslash is a no-op escape in a JavaScript string,
so a copied example still resolves the same package name and only the example text is inconsistent.

### Issue 4244

Verdict:
`holds`.
Evidence:
`doc/planning/forbidden-strings-rule-port-review.md:13-16` still reads
"The ported files are staged beside the originals,
not yet loaded by the scanner:"
and lists `package/forbidden-strings/cli/data/builtin-rules.ported.txt`,
while line 88 gives the recipe `sed -n 'Np' data/builtin-rules.txt` and `sed -n 'Np' data/builtin-rules.ported.txt`.
`git ls-tree -r --name-only origin/main -- package/forbidden-strings/cli/data` lists only
`betterleaks-default-config.toml` and `builtin-rules.txt`,
and the root holds no `forbidden-strings.append.ported.txt`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The verification recipe tells a reader to read a file that is not in the tree,
so the stated comparison command fails.

### Issue 4246

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/README.md:13-14` still reads
"Both engines compile the same secret-detection pattern set (chosen from the dialect overlap,
so no intersection or complement)."
`package/forbidden-strings/core.bench/src/main.rs:8-9` reads
"then feeds our scanner the `&`/`~` versions and `regex` the complement-stripped versions",
and `src/port.rs:43` returns `(ours_ops.join("&"), bare)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README says both engines race the same pattern set while the code gives them different algebra predicates,
so a reader gets a wrong account of what the benchmark compares.

### Issue 4249

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-axioms.md:71` still reads
"Task #76 captures a new complete-policy epoch before the actual SDK probe."
The document names no tracker,
and the issue's exported body records that GitHub issue #76 is an unrelated webapp config refactor.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader resolving the reference reaches an unrelated issue instead of the work item the document names.

### Issue 4250

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-effect-contract.md:80` still reads
"The observed current policy hash is `1f5c31c969c5a18aa994465baf7afe25f00a7a9ab11d6190bcab56746732bd4b`."
`AGENTS.md` at `origin/main` hashes to `fc56bfdb2181905249e355549f750d5023a28cc8209324bef89210dc5bea03c9`,
a different value from the hash labeled current.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document labels a stale hash as the current policy,
so any freshness check against it mislabels the present `AGENTS.md`.

### Issue 4251

Verdict:
`holds`.
Evidence:
`doc/planning/pi-auto-mode-jev-1-14-current-contract.md:69-70` still cites
"`apps/gateway/src/decisions/decisions.ts:299`
and `apps/gateway/src/systemone/systemone.ts:236` use that shared handler."
At the document's inspected revision `ebbeaf029e`,
`apps/gateway/src/decisions/decisions.ts:298` reads `return await handleDecisionRequest(c, {`,
`apps/gateway/src/systemone/systemone.ts:237` reads that same call,
and its line 236 is blank.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking a cited call site lands one line off and must search the file for `handleDecisionRequest`.

### Issue 4254

Verdict:
`holds`.
Evidence:
`package/monorepo-task/core-exec/src/depends-strategy.ts:21-22` still reads "Custom strategies use `sh:` prefix:
the command receives all resolved timestamps as space-separated arguments and must output a single timestamp."
`package/monorepo-task/core-exec/src/depends-staleness-aggregate.ts:99` reads
``const fullCommand = `printf '%s\\n' ${formattedValues} | ${command}`;``,
and `package/monorepo-task/core-exec/README.md:774-776` says timestamps arrive on stdin one per line.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user writing a strategy against the type documentation reads arguments the command never receives,
so the strategy gets no timestamps on stdin and fails.

### Issue 4256

Verdict:
`holds`.
Evidence:
`package/xml-edit/core-rust/src/lib.rs:51` still reads `export * from './errors';`
in the TypeScript pseudocode for the module declared at line 53 as `pub mod error;`.
The source file is `package/xml-edit/core-rust/src/error.rs`,
and no `errors` module exists.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented module path `./errors` does not resolve where the real module is `error`.

### Issue 4258

Verdict:
`holds`.
Evidence:
`package/xml-edit/core-rust/src/error.rs:67-73` still carries full `// What:`,
`// Why:` and TypeScript pseudocode comments inside `XmlParseError::at`,
and `:249-256` carries another full block inside `XmlEditError`'s `fmt`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The issue corrects another filed issue's scope about comment style,
and the cited comment blocks change no behavior or reader result.

### Issue 4259

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-settle-path-run-and-corpus-wide-census.md:421`
still reads "is refuted and has been removed from the source comment and the README."
`package/translation-repair/slice-reading/src/image-reading-past-refusal.ts:52-54` still quotes
"four asks retain four readings in five" and says it "must not be quoted",
and line 106 still quotes "four readings in five".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The audit record says the source comment was cleaned while that comment still quotes the phrase twice,
so a reader gets a false account of the source text.

### Issue 4260

Verdict:
`holds`.
Evidence:
`doc/audit/regex-necessity.md:297` still cites
`node_modules/rolldown/dist/shared/define-config-CGhm2DU-.d.mts:3415-3417`.
The installed `node_modules/rolldown/package.json:3` reads version `1.5.0`,
its `dist/shared/` holds `define-config-D_cszeRj.d.mts` and no `define-config-CGhm2DU-.d.mts`,
and the no-in-place note names no current file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited file is not there,
so a reader following the type citation reaches a dead path instead of the installed declaration.

### Issue 4261

Verdict:
`holds`.
Evidence:
`doc/audit/tech-candidate-e-hyper-roster-expansion-vet-2026-08-30.md:731` still reads
"Task #50 therefore closes with no selection;".
The document names no tracker,
and the issue's exported body records that GitHub issue #50 is an unrelated numeric-constants refactor.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the reference lands on an unrelated issue and cannot verify the claimed closure.

### Issue 4262

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/text-scan/src/splitting.ts:14-15` still reads
"Matches `s.split(/\\s+/).filter(Boolean)` behavior without invoking the regular expression engine."
`package/agent-harness-shared/text-scan/src/characters.ts:113-119` defines `isWhitespace` only for space,
tab,
newline,
carriage return,
form feed and vertical tab,
while JavaScript `\s` also matches Unicode whitespace such as U+00A0 and U+FEFF.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer relying on the stated equivalence gets different tokens when input contains Unicode whitespace,
because those characters stay glued to adjacent tokens.

### Issue 4263

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/text-scan/src/word-boundary.ts:26-28` still reads
"A phrase that starts or ends with punctuation passes the boundary check on that side automatically,
mirroring JavaScript regex `\b` behavior."
The implementation at lines 83-91 returns true on a side whenever the phrase's edge character is not a word character.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller trusting the stated `\b` equivalence for a punctuation-edged phrase gets matches that regex `\b` would reject.

### Issue 4265

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/mise.toml:7-9` still says cxx-qt-build locates Qt by running `qmake` on PATH,
but Fedora/Bazzite ship only `qmake6`.
Line 9 reads "Without this,
the build fails to find Qt even though it is installed."
`package/file-manager/variant-qt/README.md:36-38` repeats the claim.
`package/file-manager/variant-qt/Cargo.lock:786-790` pins `qt-build-utils` 0.10.0,
whose installed `src/installation/qmake.rs:72` searches `["qmake6", "qmake-qt5", "qmake"]`,
using `QMAKE` only first when it is set.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment says QMAKE rescue discovery and that removing it breaks the build,
while the crate finds `qmake6` on PATH without it.

### Issue 4268

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/README.md:49-61` still lists only `src/main.rs`,
`src/cxxqt_object.rs`,
`qml/main.qml` and `build.rs` under Layout,
while the tracked package holds `src/qt_log.rs`,
`src/qt_log.cpp`,
`src/cxxqt_object_tests.rs` and `bench/` with seven QML files and its `.gitignore`.
The Tasks section at lines 41-47 now only refers to `mise.toml` after commit `ac1f6954a1`,
so the task-catalog omission is superseded while the Layout omission stands.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing the package from the README misses the logging bridge,
tests and bench repros and must search the tree.

### Issue 4272

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/bench/.gitignore:1` still reads
"# Generated thumbnail pool for the benchmark (see the doc's ffmpeg command);
not committed."
No document path is named,
while `doc/troubleshooting/qt-qml-listview-fast-scroll-recycling.md:163-169` holds the ffmpeg command
and `doc/troubleshooting/qt-qml-reuseitems-teardown-segfault.md:234` also tells the reader to have `imgs/` present.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the ignore comment must search the two Qt troubleshooting documents to learn which one holds the command.

### Issue 4278

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/truncate/src/index.ts:1-3` is still a three-line header block with no `@module` tag,
while `package/agent-harness-shared/truncate/src/truncate.ts:7` and
`package/agent-harness-shared/usage-projection/src/index.ts:4` carry `@module`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Only the file-header documentation tag is missing and no behavior or reader result depends on it.

### Issue 4280

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/README.md:62` still lists `hook-types/` as "Canonical hook-protocol type definitions",
while `git ls-tree --name-only origin/main:package/claude-code-plugin` holds `hook-type` singular,
and `package/claude-code-plugin/hook-type/package.json:3` names `@monochromatic-dev/claude-code-plugin-hook-type`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the layout path reaches a directory that is not there.

### Issue 4281

Verdict:
`holds`.
Evidence:
`package/claude-code-plugin/claude-spawn/.claude-plugin/plugin.json:3` still reads
"Requires the spawn-claude CLI (from @monochromatic-dev/claude-code-plugins-claude-spawn) on PATH."
`package/claude-code-plugin/claude-spawn/package.json:3` names `@monochromatic-dev/claude-code-plugin-claude-spawn`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user following the manifest tries a package name that does not exist.
