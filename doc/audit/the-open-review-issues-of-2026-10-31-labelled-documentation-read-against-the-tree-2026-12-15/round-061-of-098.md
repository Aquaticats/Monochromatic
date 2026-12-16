# Round 061 of 098, documentation issues read against the tree

This file records the reading of 20 open documentation issues from round 061 of 098,
read against `origin/main` at commit `0a151b042bd3a6546ad7fdbf2e93e8dd6d9f333f` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
The run changed nothing in the repository and posted nothing to GitHub.
Each entry gives the verdict,
the evidence found in the present tree,
whether a real run met the state by the issue's own evidence,
and what is lost while the issue stays open,
with the reason for that class.

## Counts

- Holds: 20.
- No longer holds: 0.
- Cannot tell: 0.

## Entries

### Issue 4388

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/vet-test-frameworks.md:189-190` still reads:
"The Android vet likewise used Temurin 17/21" and "for Gradle.".
The sibling `doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-test-frameworks.md:299`
pulls `docker.io/library/eclipse-temurin:21-jdk`,
and line 304 reads "Temurin JDK 21.0.11;".
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-android-e2e.md:29-30` reads:
"Temurin JDK 17 for Gradle,"
and "Temurin JDK 21 for Maestro,".
The one build tool is still credited with a two-version practice taken from two records.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sentence assigns both JDK versions to Gradle from a record that used one for Gradle
and another for Maestro,
so a reader reconstructing the Android vet environment gets the wrong toolchain facts.

### Issue 4389

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/vet-react-native.md:403` still quotes:
"Hacker News 40726948 ('JavaScriptCore doesn't use a JIT when used in your own apps');".
Line 504 still reads "The HN corroborating citation (id 40726948) could not be fetched (HTTP 429 rate-limit),".
Line 569 still reads "<https://news.ycombinator.com/item?id=40726948> (secondary corroborating citation - NOT fetched,".
Line 564 still reads "WebSearch corroboration (HN 18429757,",
with no entry for that id and no relation to 40726948.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the corroboration must search to resolve whether the quoted claim came from an
unfetched item and whether 18429757 is a distinct thread or a typo,
before the provenance can be trusted.

### Issue 4390

Verdict:
`holds`.
Evidence:
`doc/decision/ios-iphone-x-vet-report/vet-ui-automation.md:240-241` still introduces the client as
"`/Users/user/ios-vet/drive-sim.mjs`,"
and "the iOS analog of the Android `drive-counter.mjs`".
Line 260 still runs "$ node count.mjs dev.monochromatic.iosvet.hellodevice   # Flutter installed".
Line 496 still says only that "the captured trees and the client scripts live under
`/Volumes/MacData/ios-vet/` and `~/ios-vet/`.".
`count.mjs` is introduced nowhere and its path is never given.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reproducing the flow is given a script name with no path and cannot run the recorded command,
while the introduced script is named differently.

### Issue 4391

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-stack.md:235` still reads:
"(which reuses the repo's axum and reqwest crates),".
Line 247 still records "axum 0.8.9 plus reqwest 0.13.4 streamed a 256 MiB object end to end".
`git grep -n -E "axum|reqwest" origin/main -- '*.toml' '*.json'` finds neither crate outside `doc/`.
`rust-catalog.toml` holds no entry for either,
while the HTTP and runtime crates the repository does use sit there:
`rust-catalog.toml:75` reads `hyper = ">=1.13.1"`,
`rust-catalog.toml:76` reads `hyper-rustls = ">=0.27.10"`,
`rust-catalog.toml:77` reads `hyper-util = ">=0.1.22"`,
and `rust-catalog.toml:124` reads `tokio = ">=1.54.2"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The tie-break claims repository crates the repository does not carry,
so a reader relying on the reuse argument and on those pins relies on a false repository fact.

### Issue 4392

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-stack.md:55` still cites:
"`internal/backends/android-activity/javahelper.rs:251-307`".
Line 160 still cites "`SetFlagsFromString` at `Runtime.cpp:591`" and "`Isolate::New` at `:571`".
Line 265 still cites "`Async.java:398`",
and line 349 still cites "`KotlinFilter.java:14-52`".
None of these bare basenames carries a directory,
repository,
or checkout path,
and the document names no upstream tree for the line numbers.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking any decisive disqualification must search for the upstream tree each line number belongs to
before the citation can be verified.

### Issue 4393

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-android-e2e.md:440`,
the file's last line,
still reads `</content>`,
one line after the Cleanup bullet "no commits).",
with no opening tag and no fence around it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stray delimiter is leftover copy noise that renders after the report closes;
it states nothing false and no instruction or fact changes.

### Issue 4394

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-android-runtime.md:359` still reads:
"WorkManager 2.11.2 (built/verified 2.10.0) coordinating a dataSync FGS,".
No later line in the file records why the version delta from 2.10.0 does not affect the decision.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader adopting WorkManager 2.11.2 on the record's authority relies on a version never built or run,
and the record does not show the delta harmless.

### Issue 4395

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-tauri.md:377` still reads:
"### vs Compose Multiplatform (Kotlin/JVM) -- `/tmp/agent/vet-compose.md`".
The sibling report stands at `doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-compose.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The heading links a scratch path that is not there instead of the sibling report that is,
so a reader following the reference gets nothing.

### Issue 4396

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-pitest.md:126` still reads:
"TSDoc reads "Quick dirty hack to filter out some of the junk mutations created for kotlin classes."
while the quoted file at line 125 is `KotlinFilter.java`.
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-test-frameworks.md:76` still says
"the word "property" appears in TSDoc-style prose at" `Assertions.kt:599+`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The quoted comment and the observation stand;
only the format name is wrong (Javadoc for the Java file,
KDoc for the Kotlin source),
a terminology defect that gives no wrong instruction.

### Issue 4397

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-compose.md:11` still reads:
"Verdict summary at the bottom.".
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-nativescript.md:14` still reads:
"Verdict and summary are at the bottom.".
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-tauri.md:11` still reads:
"Verdict and a sub-400-word summary are at the bottom.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointers work because the verdicts still stand at the end of each file;
only rule `WR5`'s naming requirement breaks and nobody is misled.

### Issue 4398

Verdict:
`holds`.
Evidence:
Em dashes remain as clause separators in the vet reports,
for example `doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-kotlinx-fuzz.md:75`,
which reads "`kotlinx.fuzz.engine/.../KFuzzEngine.kt:6-36` — clean engine SPI",
and `doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-compose.md:522`,
which reads "APK still builds) — noisy and alarming.".
Em dashes also stand in `vet-slint-rust.md`,
`vet-slint-testing.md`,
`vet-tauri.md`,
and `vet-android-e2e.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The punctuation departs from rule `WR2` and changes no fact or instruction.

### Issue 4399

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-jazzer.md:177` still holds the heading
`## 4. FULL VERIFICATION (bounded fuzz in a podman container -- crash FOUND)`.
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-jetpack-compose.md:46` still holds
`## 2. FULL VERIFICATION: build + run on device`.
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-android-runtime.md:177` still holds
`## FULL VERIFICATION on the Pixel 6 (commands + output)`.
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-compose.md:272` still holds
`### 3b. Desktop JVM + runComposeUiTest  -- PASS`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The heading caps and double hyphens depart from rules `WR2`,
`WR3`,
and `MD6`,
and mislead nobody about the sections they name.

### Issue 4400

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-tauri.md:429` still reads:
"I did not get an independent Slint-on-Pixel-6 run this session,".
Its ranking rationale names maturity only and never cites the sibling report,
which at `doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-slint-rust.md:317` reads:
"The RUN **fails hard on the user's Pixel 6** (GrapheneOS) — a reproducible startup crash with no UI.".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader weighing the Slint ranking must find and read the sibling Slint record to learn
the reproducible Pixel 6 startup crash instead of being pointed to it.

### Issue 4401

Verdict:
`holds`.
Evidence:
`doc/decision/kwin-window-tabs.md:109-110` still holds `- **No-UI proof spike:`
then `** 10 to 20 hours.`.
The same shape stands at lines 111-112,
114-115,
117-118,
129-130,
131-132,
134-135,
and 137-138,
closing each bold label at the start of the next line.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The split marker departs from rule `MD8`,
so the labels lose emphasis and a literal marker renders,
with every figure still readable and nothing false.

### Issue 4402

Verdict:
`holds`.
Evidence:
`doc/decision/pnpm-supported-architectures.md:63-64` still holds `**Deferred.`
then `** Revisit if pnpm ever stores platform variants in the lockfile`.
Lines 73-74 still hold `**Rejected.`
then `** It breaks the normal workflow where developers add deps locally`.
Lines 83-84 still hold `**Rejected.`
then `** Explicitly opted out because of the frozen-lockfile failure mode described above.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The closing marker on the next line departs from rule `MD8` and the verdicts still read plain;
no reasoning or choice changes.

### Issue 4405

Verdict:
`holds`.
Evidence:
`doc/decision/pi-model-retirement.md:116` still reads:
"Ordering via `compareVersions` in `@monochromatic-dev/pi-shared-model-selection`.",
with no in-place note of a move.
The helper now lives in `@monochromatic-dev/agent-harness-shared-model-selection`
(`package/agent-harness-shared/model-selection/package.json:2`),
with `compareVersions` defined at `package/agent-harness-shared/model-selection/src/version.ts:111`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking the rejected ordering alternative must search the workspace for the renamed package
before the helper can be found.

### Issue 4411

Verdict:
`holds`.
Evidence:
`doc/decision/stable-syntax-modules.md:25` still reads:
"`module-hyperscript` stays focused on generic syntax Adapters".
Line 36 still says "it should not be promoted into `module-hyperscript` or a shared package".
No workspace package carries that name,
and the package is `@monochromatic-dev/hyperscript-core` at `package/hyperscript/core`
(`package/hyperscript/core/package.json:2`),
with no in-place note in the decision.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader applying the decision must map the retired handle to the current package name before
the instruction names anything in the tree.

### Issue 4412

Verdict:
`holds`.
Evidence:
`doc/decision/oxlint-one-var-direction.md:48` still reads:
"Before 1447 warnings in `module-translation-repair`,".
No package carries that name;
the package directory is `package/translation-repair`,
whose manifests carry names such as `@monochromatic-dev/translation-repair-adjudication`
(`package/translation-repair/adjudication/package.json:3`),
with no in-place note in the decision.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trying to reproduce the before-count must search for the renamed package before the 1447-warning
measurement can be checked.

### Issue 4413

Verdict:
`holds`.
Evidence:
All eight old-owner links remain and carry no in-place note of the rename:
`doc/decision/remove-stylelint.md:101`,
`doc/decision/rust-dependency-catalog.md:6`,
`:152`,
`:154`,
`:155`,
`doc/decision/test-all-equal-matcher.md:120`,
`doc/decision/toml-edit-ci-scope.md:165`,
and `:166`,
for example `[hosted-run]: https://github.com/Aquaticat/Monochromatic/actions/runs/34421626248`.
The current owner is spelled `Aquaticats` at `package/agent-harness-shared/model-selection/package.json:38`
and in `doc/decision/rust-dependency-catalog.md:100`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
GitHub's owner redirect still resolves these links and each record's claim stands;
only the `WR6` in-place note of the move is missing.

### Issue 4414

Verdict:
`holds`.
Evidence:
All four documents still name `mise.lock` as the current record with no move note.
`doc/decision/music-player-releases.md:54` reads:
"The repository pins one Rust toolchain for every package in `mise.lock`:".
Further uses stand at `:181`,
`:275`,
`:283`,
`:303`,
`:343`,
`:712`,
and `:713`.
`doc/decision/music-player-third-party-licenses.md:132` says "the version in `mise.lock`",
and `:294` installs node and cargo-about from it.
`doc/decision/music-player-windows-linkers.md:303` installs "`<mise.lock version>-x86_64-pc-windows-gnu`".
`doc/decision/nested-wayland-session-releases.md:43` says "`mise.lock` records 0.6.1 under that backend".
Commit `4cb480344f` deleted `mise.lock`.
`doc/decision/mise-lock-linux-only-stopgap.md:20-24` records that commit `a5cdc3158d` removed the setting
and commit `4cb480344f` deleted the lockfile,
and that `toolchain.lock.json` replaced it;
the tree holds neither file as a tracked path,
with `chromapm.lock.json` and `toolchain.lock.json` as the current lock machinery.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader or workflow following these instructions looks for `mise.lock` and builds a version string from it,
and that path is no longer there.
