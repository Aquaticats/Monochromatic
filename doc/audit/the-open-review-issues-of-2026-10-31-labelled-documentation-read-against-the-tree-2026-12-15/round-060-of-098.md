# Documentation review of round 060 of 098

This file records the verdict,
evidence,
real-run status and lost class for the 20 open documentation issues of round 060 of 098,
read against `origin/main` at commit `0a151b042bd3a6546ad7fdbf2e93e8dd6d9f333f` (`2026-12-15T15:29:03-05:00`).
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
The main checkout and GitHub were left unchanged.

## Counts

`holds`: 20.
`no longer holds`: 0.
`cannot tell`: 0.

## Entries

### Issue 4364

Verdict:
`holds`.
Evidence:
`doc/decision/deps-cube.md:453` still reads "and `src/deck-scatter.ts`'s `partitionProbes`."
while `doc/decision/deps-cube.md:411` says "`partitionProbes` now lives in `package/dependency-catalog/cli-cube/src/deck-scatter-helpers.ts`",
the definition is at `package/dependency-catalog/cli-cube/src/deck-scatter-helpers.ts:61`,
and `package/dependency-catalog/cli-cube/src/deck-scatter.ts:48` only imports it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document sends a reader checking the claim to a module that only imports the function,
so the stated location is wrong.

### Issue 4365

Verdict:
`holds`.
Evidence:
`doc/decision/general-purpose-subagent-ban.md:21` still reads "A line in the generated `CLAUDE.md` preamble (source `file-enforcer.config.ts`):"
with no in-place note,
`file-enforcer.config.ts` is absent from the tracked tree,
and `file-enforcer.config.jsonc:1` reads "`// file-enforcer.config.jsonc`".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the record to change the preamble source finds a path that is not there,
and must search to find the real config file.

### Issue 4366

Verdict:
`holds`.
Evidence:
`doc/decision/fast-check.md:38` still reads "(`pnpm-workspace.yaml`) at `>=4.8.0`."
while `pnpm-workspace.yaml:135` reads "'fast-check':
'>=4.11.0'".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader checking the floor the property tests run under gets a stale range that no longer matches the catalog.

### Issue 4368

Verdict:
`holds`.
Evidence:
`doc/decision/gitignore-negations.md:17` still reads "The only remaining `.gitignore` negations are the two KWin ones discussed in the closing section."
while `origin/main:.gitignore` has fifteen lines beginning with `!`,
including the KWin pair at lines 310 to 311 and the four Design Component runtime negations at lines 315 to 318.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The live count at the top of the Status section is false,
and a reader trusting it gets a wrong picture of the repository's negations.

### Issue 4369

Verdict:
`holds`.
Evidence:
`doc/decision/gitignore-negations.md:48` and lines 53 to 54 still name `seeds/<target>/`,
and line 64 still reads "The seeder (`src/bin/seed-from-tests.rs`) writes to `seeds/<target>/`."
The tracked package uses `seed/<target>/` (`package/forbidden-strings/cli.fuzz/README.md:46`),
the tree under `package/forbidden-strings/cli.fuzz/seed` exists,
and `package/forbidden-strings/cli.fuzz/src/bin` has no tracked file.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record names a directory and a seeder file that are not in the tree,
so a reader looking for them lands on paths that are not there.

### Issue 4370

Verdict:
`holds`.
Evidence:
`doc/decision/gitignore-negations.md:50` still reads "Applies to `package/forbidden-strings/cli.fuzz` (1344 committed seeds)" while the tracked tree holds 51 files under `package/forbidden-strings/cli.fuzz/seed` and none under `corpus/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader relying on the record's exact seed count gets 1344 where the tree holds 51.

### Issue 4371

Verdict:
`holds`.
Evidence:
`doc/decision/font-subsetting.md:64` to `65`,
`71` to `72` and `79` to `80` still put the closing bold marker at the start of the continuation line:
line 64 ends "Transitive deps incompatible with workspace policy."
with line 65 beginning "** Pulls",
line 71 ends "WASM-memory-growth bug."
with line 72 beginning "** Captures",
and line 79 ends "Resource leak on `variationAxes` error paths."
with line 80 beginning "** Throws".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The span placement departs from rule MD8 without changing the prose's meaning or misleading a reader.

### Issue 4372

Verdict:
`holds`.
Evidence:
`doc/decision/file-enforcer-rust-rewrite.md:517` still reads "and the de facto crate `serde_json` is already in `rust-catalog.toml:91` (`serde_json = \">=1\"`)" while `rust-catalog.toml:114` reads "serde_json = \">=1.0.157\".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both the cited line and the recorded range are stale,
so a reader checking the approval evidence lands on a different dependency and reads an older floor.

### Issue 4374

Verdict:
`holds`.
Evidence:
`mise.lock` is absent from `origin/main`,
and `doc/decision/ide-releases.md:68`,
`185` to `190`,
`714`,
`966` and `989` still name it with no in-place note;
the tracked lock today is `chromapm.lock.json`,
which `AGENTS.md:1095` names in place of the older lock.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Five sentences point at a deleted file,
so a reader looking for the repository toolchain lock finds a path that is not there.

### Issue 4375

Verdict:
`holds`.
Evidence:
`doc/decision/ide-releases.md:182` to `186` still reads "The Rust toolchain of the release is whatever `stable` was when the image was built (`package/terminal/app/Containerfile`,
the `--default-toolchain stable` line),
not the `mise.lock` nightly."
while `package/terminal/app/Containerfile:60` and `:66` carry `ARG RUST_TOOLCHAIN` and `--default-toolchain "${RUST_TOOLCHAIN}"`,
`package/terminal/app/Containerfile.release:53` and `:59` carry the same,
and `.github/workflows/music-player-release.yml:300` installs the Rust toolchain pinned in `chromapm.lock.json`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Decision body states a floating `stable` toolchain and quotes a line no Containerfile carries,
so a reader verifying the release toolchain gets the wrong mechanism and the wrong file.

### Issue 4376

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-music-player-kopia-stack.md:7` to `11` still says "2 are device-verified to render" and "6 remain",
while the same file later says at line 108 "Three are now device-verified to render",
at line 189 "The other \"pending\" entries in this snapshot are all now FULL PASS;",
at line 572 "(18 render-verified both legs)" and at line 730 "Render is not a differentiator (all 18 pass);".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Status block gives a count that the same document contradicts,
so a reader stopping there gets the wrong gate status.

### Issue 4377

Verdict:
`holds`.
Evidence:
Dotted names and quoted spans still wrap mid-span,
for example `doc/decision/ios-iphone-x-vet-report/device-gate-results.md:79` to `80` reads "The GUI Simulator."
then "app (unreachable over SSH)",
lines 97 to 98 split the quoted `fails with usage text` phrase,
lines 350 to 351 split ".NET" into "."
and "NET trio",
lines 1086 to 1089 split `doc.qt.io/qt-6/ios.html` into four pieces,
lines 1257 to 1258 split `little.plan2433`,
and `doc/decision/ios-iphone-x-vet-report/vet-avalonia.md:88` to `90` splits the `Avalonia.iOS/AvaloniaAppDelegate.cs` path across three lines.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rendered page shows qualified names and URLs with spaces inside them and an unreadable path,
so search misses the names and a reader cannot use the citation as written.

### Issue 4378

Verdict:
`holds`.
Evidence:
Sixteen occurrences across ten vet reports still put a literal backslash before an inner double quote inside inline code,
for example `doc/decision/ios-iphone-x-vet-report/vet-avalonia.md:258` reads "`extern \"C\" int add(int,int)`",
`:260` reads "`[DllImport(\"__Internal\")]`",
and `doc/decision/ios-iphone-x-vet-report/vet-slint.md:278` reads "`extern \"C\"`".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the inline code gets a backslash that is not part of the identifier,
so the rendered token and the copied snippet are wrong.

### Issue 4379

Verdict:
`holds`.
Evidence:
Repeated source URLs are still written as inline autolinks with no reference definition,
for example `doc/decision/ios-iphone-x-vet-report/vet-ionic.md` writes `<https://capacitorjs.com/docs/plugins/ios>` seven times at lines 124,
149,
169,
188,
227,
312 and 385,
`doc/decision/ios-iphone-x-vet-report/vet-onsen.md` writes the Onsen Cordova guide six times,
`doc/decision/ios-iphone-x-vet-report/vet-qt.md` writes the Qt iOS platform notes five times,
and `doc/decision/ios-iphone-x-vet-report/vet-avalonia.md` writes the Mono interpreter page three times.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rendering is identical and nothing misleads a reader;
the cost is repetition and editing several copies when a URL moves.

### Issue 4380

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/vet-slint.md:114` to `115` and `:125` to `126` still cite music-player `Cargo.toml` line 143 for slint-build,
while `package/music-player/desktop-app/Cargo.toml:143` reads "trash = { workspace = true }",
line 257 reads "slint-build = { workspace = true }" and line 312 reads "slint-build = \">=1.19.1\".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The only checkable line citation points at an unrelated dependency instead of the slint-build entry,
so the citation is wrong and a reader must search the manifest.

### Issue 4381

Verdict:
`holds`.
Evidence:
`doc/decision/jsonc-comment-line-ownership.md:27` still cites `package/jsonc-edit/core-rust/src/scan.rs:216`,
where line 216 reads "pub fn consume(" rather than the line-ownership comparison;
the newline comparisons are today at lines 261 and 319.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Rust pointer lands on an unrelated scanner method,
so a reader checking the claimed asymmetry gets the wrong line.

### Issue 4383

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/device-gate-results.md:1789` still titles the pre-gate queue "Pending gates",
line 1906 still lists "Lynx (a `LynxModule` `.mm`),",
and lines 1934 to 1935 still instruct "Confirm `global.HermesInternal` truthy" and "a C++ JSI/TurboModule linking a Rust staticlib.",
while the results at lines 1900 to 1904 say RN passed "so no \"C++ JSI/TurboModule\" was needed" and line 1967 records the Lynx shim as a pure-Objective-C `.m` "(not the `.mm` originally assumed)".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The unmarked plan tells a reader reaching the last section to build the C++ TurboModule and `.mm` shape that the same record's results disprove.

### Issue 4384

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/vet-slint.md:437` to `444` and `503` to `513` still cite music-player `src/main.rs:2004 app.run()`,
`src/main.rs:19 include_modules!()`,
`main.rs:1181 fn main`,
`build.rs:5 slint_build::compile`,
`Cargo.toml` line 143 for slint-build,
line 75 for the slint pin and line 111 for cpal;
today `build.rs:75` is the compile call,
`src/main.rs` has 1232 lines with `fn main` at 637 and `app.run()` at 1224,
`include_modules!()` is invoked only at `src/slint_generated.rs:39`,
and `Cargo.toml:97`,
`:180`,
`:198` and `:257` carry the slint and cpal entries.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The pointers land on unrelated lines,
and the `main.rs:2004` citation lies past the end of the file,
so none of the cited constructs can be verified where named.

### Issue 4385

Verdict:
`holds`.
Evidence:
The four sibling reports still give four different floors under one current label:
`doc/decision/ios-iphone-x-vet-report/vet-onsen.md:43` "Current Capacitor 6/7 targets iOS 13.0+",
`vet-ionic.md:37` "Capacitor 7 (current) requires iOS 14.0+",
`vet-framework7.md:43` "current Capacitor major versions require iOS 14+",
and `vet-quasar.md:34` to `36` "iOS 15.0 (Capacitor's stated minimum for current major:
...
requires iOS 15+".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The records answer the same deployment-floor question four ways without naming the Capacitor version each belongs to,
so a reader choosing the floor gets conflicting values where at most one can be right for a given version.

### Issue 4387

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/vet-ui-automation.md:49` to `51` still points to "`../ios-iphone-x-music-player-kopia-stack.md`,
task 7",
while that decision has no task list or `task 7` and instead carries the heading "## Accessibility (VoiceOver) posture and the owner-owed on-device sweep" at line 952.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited heading exists under its own title,
so a reader following the invented ordinal has nothing to count against and must search for the section.
