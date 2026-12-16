This file records the round 092 of 098 review of open documentation issues against
`origin/main` at commit `0f342f5639`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  18
- `no longer holds`:
  2
- `cannot tell`:
  0

## Entries

### Issue 5942

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-first-cli-run-and-refusal-containment.md:37`
reads `THE TWO CORROBORATED ROWS WERE NOT READINGS.`,
and line 181 reads `WHAT TO CHECK IF ANOTHER STAGE IS ADDED:`.
The issue cited line 185,
which now stands at line 181 after later line joins.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL CAPS emphasis breaks `WR3` and misleads nobody.

### Issue 5945

Verdict:
`no longer holds`.
Evidence:
commit `d884885f39` replaced the em dash with a semicolon,
and `doc/audit/tech-pi-dynamic-workflows-replacement-for-narumi-vet-2026-07-10.md:889`
now reads "no host-`Function` escape.
Note:
vm is not a security sandbox;
an injected".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A punctuation rule `WR2` violation misleads nobody.

### Issue 5946

Verdict:
`holds`.
Evidence:
Ten lines still exceed 120 characters in the three files:
`doc/audit/reading-a-picture-at-the-user-boundary.md`:
line 17 has 161 characters and line 42 has 174;
`doc/audit/reading-a-picture-at-the-user-boundary-ocr-census-store-proof-and-ocr-gate.md`:
line 9 has 131 characters and line 169 has 167;
`doc/audit/reading-a-picture-at-the-user-boundary-settle-path-run-and-corpus-wide-census.md`:
line 281 has 222 characters and line 300 has 144.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The long lines break the `MD1` wrap rule and mislead nobody.

### Issue 5947

Verdict:
`holds`.
Evidence:
`doc/audit/standards-review-gate-shadow.md` still has 232 lines over 120 characters,
with no exempting note in the file.
Line 1483 has 246 characters and begins a pasted commit subject,
`test(upstream-fork-p-map): pull a done source once and fail on a nullish answer`,
and line 1755 has 312 characters with another pasted commit subject.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Pasted output over the `MD1` limit is a wrap style defect that misleads nobody.

### Issue 5948

Verdict:
`holds`.
Evidence:
`doc/audit/tech-depot-complete-ci-trial-vet-2026-10-17.md:29` reads `-->`
and line 30 directly reads `# Depot complete CI trial evaluation`;
`doc/audit/tech-depot-complete-ci-trial-vet-2026-10-18.md:31` reads `-->`
and line 32 directly reads `# Depot complete CI trial and native runner evaluation`;
`doc/audit/tech-pnpm-store-loader-vet-2026-10-18.md:59` reads `-->`
and line 60 directly reads `# pnpm store-loader migration vet`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The missing blank line before each heading breaks `MD6` and misleads nobody.

### Issue 5949

Verdict:
`holds`.
Evidence:
`doc/audit/tech-fearless-simd-adoption-vet-2026-09-22.md:554` reads `- **Full Ice Lake proof versus narrow gate:**`,
and lines 566,
586,
600,
612,
and 620 carry the other five bold-label bullets,
including `- **Proc macro cost:**`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Bold-label bullets break `MD6` and `WR3` and mislead nobody.

### Issue 5950

Verdict:
`holds`.
Evidence:
Inline code spans still cross hard wraps in all four files.
`doc/audit/translation-repair-package-audit-findings-document-slices-artifact-and-rendering-slices.md:636`
ends with an open span at `PRINTS`,
and line 637 closes it after `FEWER SLICE PAIRS THAN CLAIM PAIRS`.
`doc/audit/two-lane-entry-cost.md:38` opens a span containing
`mise run //package/module/translation-repair:corpus-pass -- --only`,
and line 39 closes it after `Aniloviraw,zheermao101,aiyysk,XingZ60`.
`doc/audit/translation-repair-package-audit-findings-calibrate-and-probes-slices.md:199`
also opens a span that line 200 closes.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Copying a command or assertion string from the split span carries a newline inside it.

### Issue 5951

Verdict:
`holds`.
Evidence:
Six prose lines still exceed 120 characters in `doc/audit/translation-repair-redesign-failure-2026-09-01.md`:
lines 476,
511,
516,
537,
563,
and 573.
Line 476 has 123 characters and begins
"Strict two-family nonself evidence with three families makes each nonself family".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The long lines break the `MD1` wrap rule and mislead nobody.

### Issue 5952

Verdict:
`holds`.
Evidence:
`doc/audit/tech-prefer-readonly-native-effect-analysis-vet-2026-07-22.md:152`
reads `- crates.` and line 153 begins `  io Node-API query:`;
line 302 reads `Node.`,
line 303 begins `js documentation classifies Node-API as stable and ABI-stable across Node.`,
and line 304 reads `js versions.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The mid-token wraps break `MD1` and `MD8` layout rules and mislead nobody.

### Issue 5957

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli/Cargo.toml:85` still reads "the scan findings stay on stdout,
and the",
while `package/forbidden-strings/cli/src/lib.rs:1034` binds `let stderr = std::io::stderr();`
and lines 1035 to 1037 write every hit to that stderr handle.
`package/forbidden-strings/cli/README.md:650` reads "Hits go to **stderr**,".
Real run:
`a reader's observation`.
Lost while it stays:
`work`.
An integrator following the comment captures stdout and discards stderr,
losing every scan finding,
which is a run's output lost.

### Issue 5963

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core/counting-automaton.md:922` names the lint gate
`mise run //package/forbidden-strings/core:lint:rust` and `mise run //package/forbidden-strings/core:lint:clippy`,
and line 1029 names `lint:rust` as a required lint check.
`package/forbidden-strings/core/mise.toml` defines `[tasks.lint]` and no `lint:rust`,
and root `mise.toml:1122` says the unified linter replaces the per-package `lint:rust` tasks.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Running the documented `lint:rust` gate fails with an unknown-task error.

### Issue 5964

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core/README.md:141` reads `- **Speed.**`,
and lines 145,
148,
and 152 read `- **Memory.**`,
`- **Stack.**`,
and `- **Small sets.**`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bold-label bullets break `MD6` and mislead nobody.

### Issue 5966

Verdict:
`no longer holds`.
Evidence:
The comment at `package/forbidden-strings/core.bench/Cargo.toml:5` still names "the mise `bench` task",
and `package/forbidden-strings/core/mise.toml:35` defines `[tasks.bench]`,
whose line 40 runs `cargo run --release --manifest-path ../core.bench/Cargo.toml`.
That task exists in the repository;
the comment also says "also carries" the seedless bin,
which remains true.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment leaves one extra bin unnamed and misleads nobody.

### Issue 5967

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli.fuzz/mise.toml:82` reads
`arg "target" help="Fuzz target name (e.g. fuzz_extract_gate_soundness)"`.
`package/forbidden-strings/cli.fuzz/Cargo.toml:64` to line 104 declares six targets,
beginning with `fuzz_literal_roundtrip`,
and none has that example name.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A contributor copying the example gets a cargo-fuzz target-not-found failure.

### Issue 5968

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli.fuzz/src/lib.rs:3` reads "target in `fuzz/fuzz_targets/*.rs` imports from here so".
The package tree has no `fuzz` directory;
its targets live under `fuzz_targets/`,
as `package/forbidden-strings/cli.fuzz/Cargo.toml:66` gives `path = "fuzz_targets/fuzz_literal_roundtrip.rs"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The crate doc names a path that is not in the tree.

### Issue 6008

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:5247` reads "Every script of `bin/` and `design/` is a TypeScript file".
`package/ide/app/bin/language-confinement-probe.cjs:3` reads
"Runs as `node language-confinement-probe.cjs <who>` or via require(...).runProbe(who).",
and `package/ide/app/bin/inspect-language-confinement.ts:18` contains:
`resolve('bin/language-confinement-probe.cjs')`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Applying the section's conversion rule to the deliberate CommonJS probe breaks the confinement measurement.

### Issue 6010

Verdict:
`holds`.
Evidence:
`package/intellij-plugin/islands-black/README.md:10` reads
"Warnings retain their yellow underline but lose the olive background fill.",
and line 52 reads "- Removes warning background fill (keeps underline)".
`package/intellij-plugin/islands-black/scheme/Islands_Black.xml` has no warning option;
its attributes end with `INJECTED_LANGUAGE_FRAGMENT` at line 153,
and no `warning` name occurs in the scheme file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user installing the theme gets warning background behavior different from the documented override.

### Issue 6013

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-proper-lockfile/README.md:10` now names `@earendil-works/pi-coding-agent@1.5.2`,
and lines 10 to 12 name only two import sites:
`dist/core/auth-storage.js` and `dist/core/settings-manager.js`.
while `pnpm-workspace.yaml:60` requires `>=1.10.0`
and `pnpm-lock.yaml:9851` resolves `1.10.0`.
The README's version pin and consumer inventory remain older than the installed package.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the version,
line anchors,
or callsites must search the installed package for current values.

### Issue 6014

Verdict:
`holds`.
Evidence:
`package/test-fixture/data-sequence/package.json:8` to line 10 exports only
`"./*": "./src/*"` with no root `"."` entry,
while `package/test-fixture/data-sequence/src/array.0to999.ts:29` contains an import from the bare package name:
`import { array0to999 } from '@monochromatic-dev/test-fixture-data-sequence';`.
`package/test-fixture/data-sequence/src/index.ts:1` to line 3 re-exports only the array,
generator,
and promises modules;
line 124 defines `generateConsecutiveArray`,
and line 220 defines `generateProgressivePromises`;
neither is re-exported.
`package/test-fixture/data-sequence/README.md:28` and line 30 list both as exports.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented bare import and the listed factory exports do not resolve.

### Issue 6015

Verdict:
`holds`.
Evidence:
`package/mvm/cli/README.md:1` reads `# cli-mvm`,
while `package/mvm/cli/package.json:3` reads `"name": "@monochromatic-dev/mvm-cli"`,
and lines 1 to 10 carry no historical note explaining the title.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale title breaks `WR6` naming guidance and misleads nobody.
