# Round 012 of 098 documentation issues with classes

This file classifies the 20 open `documentation` issues of round 012 of 098 against the tree at `origin/main`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each verdict rests on the quoted text read with `git show` and `git grep` at `origin/main`.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 2321

Verdict:
`holds`.
Evidence:
`doc/runbook/translation-repair-roster-change.md:50` reads "4.
In `src/roster-fixture.ts`,"
and line 53 reads
"and add its claim to `src/roster-fixture.unit.test.ts`.";
lines 64,
91,
93,
121 and 139 name the same missing files.
`git ls-tree -r --name-only origin/main | grep -i roster-fixture` returns nothing.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The runbook directs the reader to edit files that do not exist,
so every procedure that names them is unexecutable as written.

### Issue 2322

Verdict:
`holds`.
Evidence:
`doc/runbook/translation-repair-roster-change.md:8` reads
"Run everything from the package directory `package/translation-repair`."
and line 29 reads "2.
In `src/roster-id.ts`,";
lines 101,
126 and 129 also cite relative `src/` paths.
`git ls-tree origin/main -- package/translation-repair` holds no `mise.toml` and no `src/` directory,
and the named files live in subpackages such as `shared-contract/src`,
`stage/src` and `run/src`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated base directory holds neither the cited paths nor the `roster-card` task,
so the instructed steps and commands do not resolve from the directory the runbook names.

### Issue 2325

Verdict:
`holds`.
Evidence:
`package/linter/kotlin/README.md:54` reads "The root `lint:detekt` task (in `mise.toml`",
line 55 reads
"part of the `lint` aggregate) invokes the detekt CLI over `package/` with this module's jar on `--plugins`.",
line 6 reads "a standalone linter run over all of `package/` by the root `lint:detekt` task.",
and line 60 reads "mise run lint:detekt    # scan all of package/".
`mise.toml:1498` reads "# Standalone convenience task (documented in package READMEs),
NOT part of the `lint`",
`mise.toml:1499` says the aggregate reaches every package's `lint:detekt` through step 1,
and `mise.toml:1500` says the task fans out to each package's own `lint:detekt`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README states the opposite of the root configuration about aggregate membership and the single-scan mechanism,
so a reader acting on that description gets a wrong account of what the command and the aggregate do.

### Issue 2326

Verdict:
`holds`.
Evidence:
`package/linter/kotlin/mise.toml:8` reads "# java is inherited from the root mise manifest.
detekt and the detekt CLI resolve".
`git grep --line-number -i 'java\|temurin' origin/main -- mise.toml` finds no tool entry,
and the root `mise.toml` has no `[tools]` section;
`chromapm.lock.json:1399` pins `"version": "temurin-21.0.13.1+2.0.LTS"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment sends a reader debugging JDK setup to a manifest that holds no Java entry,
pointing at the wrong source for the version.

### Issue 2330

Verdict:
`holds`.
Evidence:
`package/linter/kotlin/src/main/kotlin/dev/monochromatic/detekt/RequireKDoc.kt:39` reads
"Test sources and build scripts are skipped by the caller's global excludes (the",
and line 40 reads "root `lint:detekt` task),
the same way `require-tsdoc` skips `.test.ts` files."
The excludes are hardcoded in `package/linter/kotlin/build.gradle.kts:241` and line 242 reads
`"**/build/**,**/.gradle/**,**/node_modules/**,**/*.kts,**/src/test/**,**/src/androidTest/**",`,
and `mise.toml:1500` says the root task fans out to each package's own task.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The substance is correct but the attribution names the wrong owner,
so a reader looking for the excludes checks the root task and must search the package build file for them.

### Issue 2331

Verdict:
`holds`.
Evidence:
`.github/workflows/kotlin-linter-publish.yml:109` reads "# (doc/decision/chromapm-adoption.md):
`tools.java` pins temurin-21.0.12+8.0.LTS and records".
`chromapm.lock.json:1399` reads `"version": "temurin-21.0.13.1+2.0.LTS",`,
and the workflow step at line 113 reads the version from the lock at runtime.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Only the comment is stale;
the step reads the lock at runtime and behaves correctly.

### Issue 2333

Verdict:
`holds`.
Evidence:
`package/linter/kotlin/mise.toml:2` reads "# package/linter/monochromatic-lint.
The whole-tree scan lives in the root `lint:detekt` task (in",
line 3 reads "# mise.toml),
not here,
so the fanout-discovered package `lint` below stays a",
and line 4 reads "# local compile check and does not scan the repo twice."
`mise.toml:1500` reads "# Fans out (via the JS cross-package fanout) to each package's own `lint:detekt`,
which",
so the root task performs no scan of its own and this package's `lint:detekt` is a unit of the monorepo scan.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The header describes the superseded architecture,
so a reader checking where the scan happens must read the root config to learn the current fanout.

### Issue 2334

Verdict:
`no longer holds`.
Evidence:
Commit `ac1f6954a1` ("docs(*):
replace package task catalogs with mise.toml references")
removed the package task code block from `package/linter/kotlin/README.md`;
`package/linter/kotlin/README.md:77` to line 80 now holds only a prose reference to `mise.toml`,
with no aligned inline-comment block left to drift.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The drifted alignment was a style defect in a removed block and misled nobody.

### Issue 2335

Verdict:
`holds`.
Evidence:
`package/logger/core.fuzz/src/sink-boundary-harness.ts:214` reads
"and reparses its lines.
The first line is the sink's own verify probe."
and line 218 reads "@returns Parsed value per line,
probe first."
`package/logger/core/src/sink/file.ts:70` reads "verification).
Verification probes the destination with a temp file it",
and `package/logger/core.fuzz/src/sink-boundary.property.unit.test.ts:129` reads "Reparsed lines.
The sink keeps no verify probe record,
so the whole file".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The TSDoc states a probe line exists first while the sink and its caller guarantee none,
so a consumer trusting the documented contract reads the first record as a probe.

### Issue 2340

Verdict:
`holds`.
Evidence:
`package/logger/core.fuzz/src/model.ts:249` reads "Marker record the logger writes;
the message is asserted separately,
so",
and line 250 reads "only its level matters to the attempt list."
while `package/logger/core.fuzz/src/orchestration.property.unit.test.ts:185` to line 186 compare
`messages(fake.attempts,)` with `messages(expected.attempts,)`;
`model.ts:254` copies the runtime message verbatim from `package/logger/core/src/create-logger.ts:373`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment says the message can drift while the property compares marker messages,
so a reader following the comment and changing the text gets a failing property.

### Issue 2344

Verdict:
`holds`.
Evidence:
`package/logger/core.fuzz/src/coverage-storage-fakes.ts:279` to line 280 reads
"descriptor (the real global is an accessor);
disposing restores the original descriptor",
and line 291 defines `installFakeLocalStorage` through `installGlobalValue`,
while line 311 defines `installFakeSessionStorage` and line 316 reads "globalThis.sessionStorage = fake;"
with only a restore description.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The reason plain assignment is safe for one side and descriptor install is used for the other is unstated,
so a reader assessing the asymmetry must search code and history for its rationale.

### Issue 2357

Verdict:
`holds`.
Evidence:
`package/logger/core/src/default-sinks.neutral.ts:17` reads "platform probe.
Each runtime keeps only the sinks whose `verify` confirms",
and line 18 reads "its backend:
{@link createConsoleSink} everywhere,",
leaving the duplicated half-sentence directly before the full sentence.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The duplicated half-sentence is wording left by a botched edit and misleads nobody.

### Issue 2358

Verdict:
`holds`.
Evidence:
`package/logger/core/src/error-format.ts:120` reads "Available console method for reporting the internal failure.",
line 123 reads "Host console method avoids recursive sink discovery while reporting fallback.",
and lines 125 to 127 hold the same ternary
`const report = (typeof console.warn) === 'function' ? console.warn : ...` as lines 38 to 40 and 75 to 77;
two TSDoc blocks stand stacked on the `report` const inside `reportLoggerInternalError`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stacked blocks and copy-pasted comment are placement and wording defects with no behavior change.

### Issue 2359

Verdict:
`holds`.
Evidence:
`package/logger/core/src/sink/file-retention-policy.ts:25` reads "Two weeks of history,",
line 26 reads "the window the issue 576 investigation itself spanned",
and line 27 reads "(2026-09-26 to 2026-10-20).",
before line 29 reads "export const DEFAULT_LOG_MAX_AGE_DAYS = 14;".
The cited dates span 24 days,
not 14.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The constant still holds its value and only its justification comment contradicts itself.

### Issue 2366

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/radv-spirv-to-nir-null-deref.c:169` reads "/* The module declares RuntimeDescriptorArray,
SampledImageArrayDynamicIndexing",
line 170 reads "* and PhysicalStorageBufferAddresses,
so the device must expose them or",
and line 171 reads "* pipeline creation is rejected before the shader is ever translated.
*/".
Both fixtures declare only `OpCapability Shader` at `doc/troubleshooting/radv-spirv-to-nir-null-deref.spvasm:20` and
`doc/troubleshooting/radv-spirv-to-nir-null-deref-control.spvasm:15`,
and the file header at line 12 says to assemble the modules from those files.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reproducing with the checked-in fixtures is told the module declares capabilities it does not,
so the described device gate and translation path are wrong for those fixtures.

### Issue 2369

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/android-17-fold-emulator-ime-probe.md:273` reads
"whose `package/music-player/android-app/app/build.gradle.kts:25-26` sets `minSdk=26` and `targetSdk=36`."
Line 25 of `package/music-player/android-app/app/build.gradle.kts` is version-manifest code,
while `minSdk = 26` stands at line 87 and `targetSdk = 37` at line 88.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The line anchor points at unrelated code and the stated `targetSdk` value is stale,
so a reader checking the app's SDK levels lands on the wrong lines and sees the wrong target.

### Issue 2370

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/android-emulator-console-token-container-home.md:210` reads
"Otherwise check for a confirmation dialog on your device.'"
inside a fenced block introduced as exact adb output at line 205,
whose third line ends with the unmatched apostrophe.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stray apostrophe is a transcription typo in a journal quote and misleads nobody.

### Issue 2371

Verdict:
`holds`.
Evidence:
`package/logger/core/package.json:4` reads
`"description": "Zero-config multi-sink logger with tagged composition. Auto-discovers console, sessionStorage, and localStorage backends at import time, ..."`.
`package/logger/core/README.md:7` reads "Importing the package runs no discovery,",
and `package/logger/core/CHANGELOG.md:104` reads
"- The default logger is built by the first log or flush call instead of at import,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The registry-visible description promises import-time discovery that the package deliberately does not run,
so a consumer relying on it gets the opposite behavior from the documented contract.

### Issue 2372

Verdict:
`holds`.
Evidence:
`package/logger/core/src/sink/console.ts:107` reads "Setting `MONOCHROMATIC_WARN=false` drops `warn`-level records,
for machine-protocol".
`git grep --line-number 'MONOCHROMATIC_WARN' origin/main -- package/logger/core/README.md package/logger/core/DECISIONS.md package/logger/core/CHANGELOG.md package/logger/core/doc`
finds no hits;
`package/logger/core/README.md:120` documents only
"Set `MONOCHROMATIC_VERBOSE=true` or pass `--verbose` to enable them."
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A consumer who needs warn suppression cannot discover the toggle from the package documentation and must search the source for it.

### Issue 2373

Verdict:
`holds`.
Evidence:
`package/logger/core/package.json:31` opens the `files` list,
which at lines 34 to 36 ships only `doc/file-destinations.md`,
`LICENSES` and `CHANGELOG.md`.
`package/logger/core/README.md:56` links
"The [write completion and file ownership explanation](doc/write-completion.md) documents completion tracking,",
and line 445 reads "See [DECISIONS.md](DECISIONS.md) for rationale on:".
Both targets exist in the repository but are absent from the published `files` list,
while npm includes `README.md` itself.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both links point at files missing from an installed tarball,
so a consumer following the published README reaches paths that are not there.
