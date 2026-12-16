# Review of the documentation issues of round 087 of 098

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file records the verdicts,
evidence,
real-run status and loss classes for the twenty open `documentation` issues of round 087 of 098,
read against `origin/main` at commit `0f342f5639` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 5742

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/client/export-pdf.ts:159-163` places the TSDoc "Composited raster image for this page"
before `// oxlint-disable-next-line no-await-in-loop -- pages render sequentially; each mutates the shared overlay element`
and `const pageCanvas = await renderPageCanvas({`;
lines 170-174 repeat the shape with TSDoc "PNG image data as byte array for jsPDF embedding",
the disable-next-line comment,
and `const blob = await pageCanvas.convertToBlob({ type: 'image/png', },);`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppression placement departs from rule `LN6` and misleads nobody.

### Issue 5746

Verdict:
`holds`.
Evidence:
`package/hall-monitor/daemon/src/infra/blackdetect.ts:12` still says
`@mutates jpegBuf through the child process's writable stdin stream`,
and line 38 passes `stdin: jpegBuf,` to `runFfmpeg`,
whose `package/hall-monitor/daemon/src/infra/ffmpeg-runner.ts:113-114` only calls `proc.stdin.end(stdin,);`,
which reads the buffer and changes none of its bytes.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The TSDoc asserts a mutation that never happens and contradicts rule `JCH`.

### Issue 5747

Verdict:
`holds`.
Evidence:
`doc/audit/an-archive-rebuilt-from-the-ledger-is-not-the-archive.md:14` reads "Two settled runs predate `#128`,",
line 148 reads "`#107` describes a positional defect:",
and the file holds no tracker,
repository or URL qualifier that says which tracker those bare numbers name.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following those references lands on unrelated issues in this repository's tracker.

### Issue 5749

Verdict:
`holds`.
Evidence:
`doc/audit/consistency.md:82-83` reads "**Full scoped package name:"
followed by "**",
lines 87-88 have the same split for "**Bare package slug (no scope):",
lines 93-94 for "**Human-readable title:",
lines 100-101 for "**Mixed / unique:",
and lines 327-328 for "**Fixed:".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The split emphasis renders literal asterisks and departs from rules `MD8` and `MD6` without misleading anyone.

### Issue 5750

Verdict:
`holds`.
Evidence:
`doc/audit/corpus-text-reached-a-public-repository.md:6` reads "THIS DOCUMENT QUOTES NOTHING.",
line 56 "THAT COUNT IS A FLOOR,",
line 80 "NONE OF THESE FILES ARE ON `origin/main`.",
line 99 "exactly 8 appear anywhere in the 7981 TRACKED files,",
line 106 "The other five are TRACKED SOURCE FILES,",
lines 125-126 "OWED,\nNOT DONE.",
and line 187 "Reach for the passage when the point IS the wording,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps emphasis and caps pseudo-heading depart from rules `WR3` and `MD6` and mislead nobody.

### Issue 5753

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/README.md:189` now reads "`tsc` DOES catch it,"
inside the barrel-export entry,
where `DOES` is ALL-CAPS emphasis.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The caps emphasis departs from rule `WR3` and misleads nobody.

### Issue 5755

Verdict:
`holds`.
Evidence:
`doc/agent/triage-labels.md:6` opens a raw HTML table element,
line 16 holds a cell with the backticked label `needs-triage`,
and line 41 closes the table;
CommonMark does not process the backticks inside that HTML block.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The raw HTML table departs from rule `MD5` and renders literal backticks without misleading a reader.

### Issue 5756

Verdict:
`holds`.
Evidence:
`doc/decision/artifact-stores-the-block-pairing.md:17` reads "OPEN TO VETO.",
line 77 "`ABSENT:`",
line 84 "`PRESENT AND EMPTY:`",
line 86 "`A SECTION MISSING FROM A PRESENT LIST:`",
and line 116 "AN OLDER READER MEETING A NEWER ARTIFACT refuses it,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The authored ALL-CAPS emphasis departs from rule `WR3` and misleads nobody.

### Issue 5760

Verdict:
`holds`.
Evidence:
`doc/decision/cargo-build-dir-host-cache.md:44-46` says
`package/music-player/desktop-app/.cargo/config.toml` sets only a `[target.<triple>]` `linker`
"(until 2026-10-14 it also set `rustflags` ...)",
while `package/music-player/desktop-app/.cargo/config.toml:8` says "No `linker` key on purpose" and lines 20-21,
24-25 and 35-36 set `rustflags` on the three Windows targets.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The inventory states both particulars inverted from the shipped config file.

### Issue 5761

Verdict:
`holds`.
Evidence:
`doc/decision/cargo-build-dir-host-cache.md:70` reads
"The setting above moves only the second category out of the repository tree.",
and line 112 reads "the repository-side checks below are read-only.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The relative-position references make a reader search the file for the setting and the named checks instead of naming them,
departing from rule `WR5`.

### Issue 5762

Verdict:
`holds`.
Evidence:
`doc/decision/ci-caching.md:8` reads "Every mention of that workflow below is a record of what was decided and measured;",
line 253 reads "Their mise cache is inert (see above) and stays as it is in this change;",
line 449 reads "each workflow stays inside its share of the budget above.",
and line 642 reads "use it since 2026-10-15 (see above),",
among thirteen positional references still present in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The positional references make a reader search the file for each named section or budget instead of naming it,
departing from rule `WR5`.

### Issue 5763

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:43` still reads "`Aquaticat/Monochromatic` is public."
with no in-place note giving the current owner spelling and the move date,
and other documents in the tree use `Aquaticats/Monochromatic`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The old owner spelling keeps resolving through GitHub's rename redirect,
so the missing note departs from rule `WR6` without misleading a reader.

### Issue 5765

Verdict:
`holds`.
Evidence:
`doc/decision/cli-git-concurrent-commits.md:141-153` still presents
"`PolicyDefinition` gains `inputs?: 'unrestricted' | { readonly external: readonly PolicyInput[] }`"
and "cli-git fingerprints them" as current,
while the canonical `package/git-policy/cli/SPEC.md:380-384` says "No recorded policy run is reused:
the executable keeps no per-policy read sets or input fingerprints."
and pins that design to the retired TypeScript wrapper.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader implementing a policy against the decision expects an input-declaration surface the shipped implementation deliberately dropped.

### Issue 5766

Verdict:
`holds`.
Evidence:
`doc/decision/cli-git-concurrent-commits.md:253-255` reads "The suite follows the `test:built:trust` precedent:
a mise task packs the npm tarball and runs a consumer script inside `podman` with stated memory and CPU bounds.",
`package/git-policy/cli/mise.toml` has no `test:built:trust` task and starts with `[tasks."native:test:container"]`,
and `git grep test:built:trust origin/main -- package/git-policy/cli` finds nothing.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The named precedent task does not exist in the tree,
so a reader following the decision cannot find or run the task it cites.

### Issue 5777

Verdict:
`holds`.
Evidence:
`package/logger/core/package.json:4` still says "Auto-discovers console,
sessionStorage,
and localStorage backends at import time,",
while `package/logger/core/src/logger.ts:19-21` says the memo is "Empty until the first log or flush call,
so importing this module (or `tagged`,
which reaches it) runs no sink discovery:
no timers,
no I/O,
no storage probes."
and `package/logger/core/README.md:7-9` says "Importing the package runs no discovery,
no timers,
and no I/O."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The package description states the opposite import-time behaviour from the shipped code and its README.

### Issue 5778

Verdict:
`holds`.
Evidence:
the four tracked files are still present at `origin/main`:
`doc/troubleshooting/mise-rust-preview-component-reinstall.fixture.mjs:1` `#!/usr/bin/env node`,
`doc/troubleshooting/performance.logging.bench.mjs:1` "// Reproduction fixture for performance.logging.md.
Run only in a bounded container.",
`doc/troubleshooting/rolldown-external-regex-native-rust-matching.mjs:1` "// Probe for doc/troubleshooting/rolldown-external-regex-native-rust-matching.md.",
and `doc/troubleshooting/typescript-7-lsp-exit-context-canceled-probe.mjs:3` "// Usage,
from the repository root:
node doc/troubleshooting/typescript-7-lsp-exit-context-canceled-probe.mjs".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tracked `.mjs` probe scripts depart from the repository's TypeScript-only script rule and mislead nobody.

### Issue 5781

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/barrel-star-export-drops-ambiguous-names.md:42` says "supply the SAME name from DIFFERENT modules,",
line 53 "THAT RULE IS WRONG,",
line 76 "The same reduction stays SILENT,",
and line 89 "RUN THE TYPE-CHECK after touching a barrel,".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The ALL-CAPS emphasis departs from rule `WR3` and misleads nobody.

### Issue 5782

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-test.md:33-34` reads "`bun:test` shipped with Bun 1.3."
followed by "x.";
lines 186-187 repeat the same split for the second "Version under test" statement.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The hard wrap splits one version token into two rendered tokens and departs from rules `MD1` and `MD8` without misleading a reader about the version.

### Issue 5784

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-about-licenseref-text-is-dropped.md:22` still heads the renamed "## Cause",
line 40 "## What did not work",
and line 50 "## Workaround in this repository";
the file has no "## Verification" heading,
no version-under-test and working/failing catalogs,
and ends at line 66 with "No upstream report has been filed."
with no 6-constraint walk.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The missing verification catalogs and 6-constraint walk make a reader repeat the verification or upstream-filing check to confirm the conclusion.

### Issue 5785

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cargo-nightly-1-101-cannot-reach-crates-io.md:417` heads "## Upstream filing decision",
and lines 423-429 answer only "Constraint 1 (really upstream's fault) fails for cargo,
rustup,
and the Linux kernel:
they behave correctly."
before "No upstream issue is drafted.",
with constraints 2 to 6 unstated.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must repeat or search for the other five constraint answers to tell whether they were considered and dismissed or never examined.
