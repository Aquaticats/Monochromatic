# Round 091 of 098 documentation review with lost classes

This file records a read of the 20 open documentation review issues of round 091 of 098
against the tree at `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

The verdict `holds` covers 19 entries.
The verdict `no longer holds` covers 1 entry.
The verdict `cannot tell` covers 0 entries.

## Entries

### Issue 5915

Verdict:
`holds`.
Evidence:
All fifteen pointer lines in the issue still stand at the current paths.
For example,
`doc/decision/file-enforcer-fuzzing.md:81` reads
"the proto and null defects above had sat undetected behind passing example tests.",
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-jetpack-compose.md:175` reads "Verified on-device above.",
`doc/decision/toml-edit-fuzzing.md:250` reads
"The property suite imports the built artifact by design (the import-boundary deviation above),",
and `doc/decision/rust-closure-lint-dylint.md:158` reads
"and the consequence above (only the IDE keeps a check) was not known to them.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who needs the passage called "above" or "below" must search the file to find what it points at.

### Issue 5916

Verdict:
`holds`.
Evidence:
`doc/decision/mise-free-ci.md:24` still reads
"`mise.no-env.toml` and `mise.lock` remain as the local developer task system and the pinned-tool source of truth;",
and `doc/decision/mise-free-ci.md:138` still reads
"`mise.no-env.toml` and `mise.lock` are unchanged and remain the local developer surface;".
Commit `7bbe5719d5` replaced `mise.no-env.toml` and commit `4cb480344f` deleted `mise.lock`,
and `git ls-tree -r --name-only origin/main` tracks neither file.
Lines `:27` to `:29` of the record add "Moved on 2026-10-26" for `mise.lock` alone,
so neither site carries an in-place note for `mise.no-env.toml` and line `:138` has no note at all.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record tells a reader two files remain as the local developer surface when neither is in the tree,
a path that is not there.

### Issue 5917

Verdict:
`holds`.
Evidence:
`doc/decision/artifact-stores-the-block-pairing.md:26` still reads
"and `pass-entry.ts` calls `discardSliceCache` after the artifact write,",
`:39` still reads "It was added to `SettledPreparationV2` as an optional key,",
`:42` still reads "with the reasoning written into `artifact-v2-read.ts`:",
and `:126` still reads "The field is written by `buildSettledArtifactV2` and read by `parseSettledArtifactV2`,".
In the present tree,
the reasoning stands at `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-read.ts:179`
as "ABSENT AND EMPTY ARE DIFFERENT ANSWERS.",
`package/translation-repair/corpus-pass/src/corpus-run/pass-entry-caches.ts:143` calls `discardSliceCache`,
and `package/translation-repair/artifact/src/corpus-run/artifact-two-lane-contract.ts:951` declares
`export type SettledPreparation = {`.
The three V2 symbol names occur only in documents,
and commit `4bd1aea8d5` split translation-repair into 36 packages.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record names a file and three symbols that are not in the tree,
so a reader following them finds paths that are not there.

### Issue 5918

Verdict:
`holds`.
Evidence:
`doc/decision/aube-vs-pnpm-no-aube.md:41` still reads
"and resolves and installs the whole 117-package workspace without surprises.".
`pnpm-workspace.yaml:583` still lists `- 'package/*/*'`,
and `git ls-tree -r --name-only origin/main` counts 252 `package/*/*/package.json` files today,
with 258 `package.json` files under `package/` in all.
The record carries no in-place note giving the current count and date.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sentence tells a reader the workspace holds 117 packages while the tree holds 252 manifests at that depth,
so a reader takes a wrong census of the workspace.

### Issue 5919

Verdict:
`holds`.
Evidence:
All six files still inline each repeated URL twice with no reference label.
`doc/decision/cachyos-zfs-desktop.md:29` and `:237` repeat inline
`../runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md`.
`doc/decision/ci-caching.md:15` and `:157` repeat inline
`where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`.
`doc/decision/depot-ci-adoption.md:16` and `:158` repeat the independent-review URL.
`doc/decision/desktop-app-code-signing.md:65` and `:146` repeat the signing-requirement URL.
`doc/decision/env-local-json-store-loading.md:7` and `:339` repeat the secrets-loading URL.
`doc/decision/translation-repair-multi-provider.md:23` and `:377` repeat the provider-verification URL.
The cachyos file still defines reference labels for its other links at `:307` to `:309`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Every repeated link still resolves,
and the finding is a style rule about reference labels that misleads nobody.

### Issue 5920

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:87` to `:88` still reads "The repo has about 106 packages (101 `package.json`,
5 `Cargo.toml`);".
The present tree tracks 258 `package.json` files under `package/` and 44 `Cargo.toml` files.
The record dates its measurements to 2026-06-11 at `:34` to `:35`,
but the scaling sentence states the current tree in the present tense and has no in-place note with current counts.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader sizing the fuzz and mutation rollout from the sentence works from counts the tree contradicts,
so the plan starts from a wrong census.

### Issue 5921

Verdict:
`holds`.
Evidence:
`doc/decision/ci-provider.md:48` still reads "Every workflow in `.github/workflows/` runs on `ubuntu-latest`,".
The tree contradicts that universal claim:
`.github/workflows/push-checks.yml:641` reads `runs-on: macos-15`,
`.github/workflows/push-checks.yml:671` reads `runs-on: windows-latest`,
`.github/workflows/cargo-publish.yml:318` reads `runner: windows-latest`,
and `package/monorepo-task/core-exec/src/music-player-release-platforms.ts:236` sets runner `macos-15`
with `:248` setting runner `windows-2025`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sentence states a universal runner inventory the workflows contradict,
so a reader relying on it holds a wrong fact about where CI runs,
even though the billing conclusion survives.

### Issue 5922

Verdict:
`holds`.
Evidence:
`doc/decision/aube-vs-pnpm-no-aube.md:71` to `:72` still reads "The 1."
then "x line is not a tooling artifact:",
`:76` to `:77` still reads "A 1."
then "x version conventionally signals a committed,",
and `:103` to `:104` still reads "(scoped-package misresolution on bun."
then "lock import).".
All three hard wraps still split the token.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The rendered text reads "1.
x" and "bun. lock",
so a reader searching for `bun.lock` or `1.x` finds no hit and must reconstruct the token.

### Issue 5923

Verdict:
`holds`.
Evidence:
`doc/decision/ci-caching.md:253` still reads
"Their mise cache is inert (see above) and stays as it is in this change;",
`:294` still reads "both `jdx/mise-action` steps:",
`:637` still reads "The `cache: false` set in `cargo-publish.yml` removes the inert restore.",
and `:664` still reads "`kotlin-linter-publish.yml` does not set `MISE_AUTO_INSTALL: 'false'`,".
A `git grep` of `jdx/mise-action` in `.github` at `origin/main` returns nothing.
The workflows instead call `./.github/actions/task-cli-setup`,
for example at `.github/workflows/cargo-publish.yml:158`,
and `./.github/actions/repo-tools-setup`,
for example at `.github/workflows/music-player-release.yml:1174`.
No `cache: false` or `MISE_AUTO_INSTALL` setting appears under `.github/`,
and the record has no in-place note naming the replacement and its date.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The present-state sections name tool steps and settings no workflow carries,
so a reader acting on them works from instructions that do not exist in `.github/`.

### Issue 5924

Verdict:
`no longer holds`.
Evidence:
`doc/decision/container-base-distro.md:101` still reads "keep their Ubuntu 24.04 runners.",
and the workflow now matches that claim for every archive that carries a glibc floor.
On 2026-11-09,
commit `57c2b7773c` named the gnu runners of the forbidden-strings and monochromatic-lint archives,
and `.github/workflows/cargo-publish.yml:304` and `:634` now set `runner: ubuntu-24.04`
for the `x86_64-unknown-linux-gnu` legs,
with the comment at `:299` to `:302` saying the gnu archive links the build host's glibc
and the musl legs stay on `ubuntu-latest` because a static musl binary carries no glibc floor.
`package/monorepo-task/core-exec/src/music-player-release-platforms.ts:212` and `:224`
give the music-player Linux builds `ubuntu-24.04` and `ubuntu-24.04-arm` runners.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Before the named runners landed,
the record stated a runner label the workflow did not use,
so a reader relying on the exception could not trust which glibc floor published crates held.

### Issue 5925

Verdict:
`holds`.
Evidence:
The four headings still sit directly under a preceding line with no blank line.
At `doc/decision/prefer-readonly-result-provenance.md:1287`,
the heading `## Consequences of the provenance replacement, measured`
sits directly under `:1286` "so the two are already separated by the returned set rather than by type shape.".
At `doc/decision/rust-closure-lint-dylint.md:164`,
"### Answers of 2026-10-19 to the proposal" sits directly under `:163`.
`:185` reads "## Known limits to carry into the lint's README"
directly under `:184` "and the IDE keeps error severity because it has no findings.".
`doc/decision/slint-ide-0x-scope.md:476` reads "### Interface decisions (UI batch 3b)"
directly under `:475` `[implementation]: ../planning/slint-ide-implementation.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The renderer still produces each heading,
and only its preceding blank line is missing,
a layout rule with nobody misled.

### Issue 5927

Verdict:
`holds`.
Evidence:
At `doc/decision/deps-cube.md:60`,
the record reads "Use `@deck.gl/core@9.3.2` plus `@deck.gl/layers@9.3.2`.",
and `:224` records "`@deck.gl/core@9.3.2` and `@deck.gl/layers@9.3.2` were on disk at audit time,".
The catalog at `pnpm-workspace.yaml:25` to `:27` resolves `@deck.gl/core`,
`@deck.gl/layers` and `@deck.gl/mesh-layers` at `>=9.4.2`,
and `package/dependency-catalog/cli-cube/package.json:30` to `:32` depends on all three through `catalog:`.
No line in the record names the newer range or `@deck.gl/mesh-layers`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the record takes the 9.3.2 pair while the workspace resolves the 9.4.2 range
and a third package the cube manifest needs.

### Issue 5930

Verdict:
`holds`.
Evidence:
The file still breaks a trailing period from `NET` across 29 line pairs.
At `doc/decision/ios-iphone-x-music-player-kopia-stack.md:99`,
the text reads "Flutter and the ."
followed by `:100` "NET trio AOT-compile.",
and `:429` reads "and the ."
followed by `:430` "NET trio);".
The same shape splits "ASP."
from "NET Core" at `:167` to `:168`
and "kotlin."
from "test" at `:903` to `:904`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The rendered page puts a space after the period before `NET`,
so a reader searching for `.NET` or `kotlin.test` misses every occurrence and must search another way.

### Issue 5931

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-android-runtime.md:3` to `:5`
still carries the three-line note:
"> Scratch-path note:",
"> `/tmp/agent` paths in this document are historical.",
"> Use `~/temp/agent` for current work.".
A `git grep` of the historical-paths sentence under `doc/decision/` lists 44 files today,
17 of them under `doc/decision/kotlin-android-kopia-pcloud-vet-report/`.
The note gives no move date and no shared include or owner document defines the convention.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The repeated note is a duplicate that still names the current path,
and it misleads no reader.

### Issue 5932

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-kotlinx-fuzz.md:14` opens the emphasis
as "**kotlinx."
and the closing "**" stands at the start of `:17` before "Its sole artifact repository",
so the bold span wraps across lines.
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-nativescript.md:406` opens "**DISQUALIFIED,"
and `:408` holds the closing "**" alone on its own line.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wrapped emphasis is a style rule break in the source,
and its words remain readable,
so nobody is misled.

### Issue 5935

Verdict:
`holds`.
Evidence:
`doc/decision/prefer-readonly-binding-origin-accumulation.md:203` still reads
"rebuilt by `ensureOxlintConfig` in `mise.no-env.toml:417` at every `lint:oxlint`).".
`mise.no-env.toml` is not tracked in `origin/main` (commit `7bbe5719d5` replaced it),
and `ensureOxlintConfig` now occurs only in documents.
The record has no in-place note giving the current location.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record cites a line in a file the tree no longer tracks,
so a reader following the citation finds a path that is not there.

### Issue 5936

Verdict:
`holds`.
Evidence:
`doc/audit/em-dash.md:65` and `:103` still open `<table>` blocks,
with `<th>Category</th>` at `:68` and `<th>Outside intentional</th>` at `:107`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both HTML tables render as the summary they describe,
and the finding is only the MD5 table ban,
with nobody misled.

### Issue 5937

Verdict:
`holds`.
Evidence:
`doc/audit/let.md:744` heads "### Status table" and `:746` opens `<table>`,
with `<th>Phase</th>` at `:749`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The phase table renders as intended,
and the finding is only the MD5 table ban,
with nobody misled.

### Issue 5940

Verdict:
`holds`.
Evidence:
The three ALL CAPS emphasis lines still stand at
`doc/audit/reading-a-picture-at-the-user-boundary-avif-refusal-and-the-size-cap-that-was-ours.md:38`
as "WORTH KEEPING AS A METHOD NOTE.",
at `:65` as "WHAT STILL READS THEM.",
and at `:152` as "THAT ORDERING MATTERS.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The lines are emphasis in capitals,
a WR3 style rule break,
and no reader is misled by them.

### Issue 5941

Verdict:
`holds`.
Evidence:
`doc/audit/reading-a-picture-at-the-user-boundary-first-probes-and-attachment.md:139`
still reads "STATED AS THE SMALL SAMPLE IT IS.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The line is emphasis in capitals,
a WR3 style rule break,
and no reader is misled by it.
