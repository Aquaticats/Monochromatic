# Gradle downloads of the Android checks: what fills them

A record of 2026-12-24,
kept as the investigating agent wrote it.
Written by a Pi run on the writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What is done about it stands in
[the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Scratch files it names are gone.

## What fills 1.2 GB of Gradle downloads for the Android app's tests

## Scope, method and a missing premise

No repository file was changed,
no workflow was started and nothing was built.
The working tree and the proof run's head are `f1707fbff1013173753d7b9995734a82c17796b5`.

Neither the app's Gradle version catalog nor a Gradle dependency lock file exists in this checkout or on that head:

```bash
git ls-files | rg 'gradle\.lockfile|libs\.versions\.toml'
## no output

gh api 'repos/Aquaticats/Monochromatic/contents/package/music-player/android-app/gradle?ref=f1707fbff1013173753d7b9995734a82c17796b5' --jq '.[] | [.name,.type] | @tsv'
## wrapper	dir
```

The workflow cache key still names `package/music-player/android-app/gradle/libs.versions.toml` and
`package/music-player/android-app/**/gradle.lockfile` in `hashFiles(...)`;
both paths contribute nothing to the key today.
I reconstructed the dependency sets from `app/build.gradle.kts`,
the root and linter
`build.gradle.kts`,
the resolved library models that the local build left under
`package/music-player/android-app/app/build/intermediates` (`*-artifact-libraries.xml`),
and the local Gradle cache metadata and files.
The app uses AGP `9.5.3`,
Kotlin `2.5.0`,
Compose BOM `2026.12.00`,
Robolectric `4.18.1`,
`android-all-instrumented:16-robolectric-13921718-2-i7` and `nativeruntime-dist-compat:1.0.20`,
with Gradle `9.9.3`.
The detekt check is a separate Gradle build with Kotlin `2.4.21`,
detekt `2.0.0-alpha.6` and
Gradle `9.8.1`.

## Measured numbers

### The GitHub cache entry

Run `51681402680` restored the release entry and then measured the whole check job's Gradle cache.

```bash
gh run view 51681402680 --repo Aquaticats/Monochromatic --log
## Restore ... Cache Size: ~453 MB (474961951 B)
## Measure ... tar --create --zstd --file /tmp/gradle-downloads.tar.zst --directory /home/runner .gradle/caches/modules-2 .gradle/wrapper/dists
## Measure ... stat --format=%s /tmp/gradle-downloads.tar.zst
## 1201623933
```

Measured on GitHub:

- Restored release entry:
  `474,961,951` bytes compressed.
- Whole check-job cache after the run:
  `1,201,623,933` bytes compressed.
- Difference the checks add:
  `1,201,623,933 - 474,961,951 = 726,661,982` bytes,
  or 727 MB compressed,
  which is 60.5 percent of the whole cache.
- The Android job ran from `2026-12-24T22:52:34Z` to `2026-12-24T23:13:58Z`,
  21 minutes 24 seconds
  (`gh run view 51681402680 --repo Aquaticats/Monochromatic --json jobs`).
- Its restore step took 6 seconds;
  its check step ran 19 minutes 11 seconds.

The live repository cache listing,
read at the time of this investigation:

```bash
gh api 'repos/Aquaticats/Monochromatic/actions/caches?per_page=100&sort=size_in_bytes&direction=desc'
```

The response held `19` entries totalling `4,621,659,426` bytes.
The Gradle entry is `music-player-gradle-v2-Linux-X64-0efeae05d54bd7fa64beb935c2ac17f6915a2f8bee11dbf60a5abe54a99de4f8`
of `474,961,951` bytes on `refs/heads/main`.
The 10 GB cap is therefore 46.2 percent full by decimal GB (43.0 percent of 10 GiB) before any new entry.

### Local cache sizes and compressed estimates

This computer's cache is larger than a fresh runner's cache because it also holds older versions
(AGP `9.4.1`,
Robolectric `4.17`,
API 17 Robolectric jar and older detekt test artifacts):

```bash
node ~/temp/agent/ci-investigate-gradle-cache-scratch/inventory.ts
## FILES 1468 BYTES 1840174159
```

I selected the current versions and compressed those files with the same `tar --zstd` shape:

```bash
cd ~/.gradle
tar --create --zstd --file ... --files-from release-base-files.txt
tar --create --zstd --file ... --files-from checks-extras-unique.txt
```

Measured local compressed sizes:

- Release base modules plus Gradle `9.9.3` wrapper:
  modules `322,835,671` bytes plus wrapper `134,200,423` bytes = `457,036,094`.
  The GitHub release entry is `474,961,951`;
  the local selection omits about 18 MB of metadata and
  edge artifacts,
  so this pair is a lower bound and is used only to compare proportions.
- Check-only modules:
  `574,643,386` bytes compressed.
- Gradle `9.8.1` wrapper distribution,
  used only by the detekt check:
  `150,815,303` bytes compressed
  (directory size `170,458,961`,
  `du -sb`).
- Sum `574,643,386 + 150,815,303 = 725,458,689` bytes,
  against the measured GitHub delta of
  `726,661,982` bytes;
  the difference is `1,203,293` bytes,
  0.17 percent.
- Subsets of the check-only modules,
  compressed separately:
  unit and shared test modules `408,971,903`;
  detekt modules `164,162,801`;
  device-only `875,065`;
  lint-only `1,411,889`.
  These overlap slightly,
  so the union is `574,643,386`,
  not their sum.

### Hosts

The local Gradle metadata maps each cached file path to the URL it came from:

```bash
strings -n 10 ~/.gradle/caches/modules-2/metadata-2.107/resource-at-url.bin
```

Every one of the twenty largest check-only jar files is served by `repo.maven.apache.org` (Maven Central),
as are the smaller check-only Kotlin and detekt artifacts.
AndroidX test and Compose test artifacts are served by `dl.google.com`.
The Gradle `9.8.1` distribution is served by `services.gradle.org`.

`doc/troubleshooting/gradle-compose-plugin-rate-limit.md` records the owner's runner experiment:
Maven Central returned HTTP 429 for `HEAD` and `GET`;
Gradle treated 429 as transient and exhausted its bounded retry count;
the request for the Compose plugin marker ended as `could not resolve plugin artifact`.
The record names no refusal evidence for `dl.google.com` or `services.gradle.org`.

## Question 1: the largest artifacts in the difference

The sizes below are the jar or aar file sizes in this computer's
`~/.gradle/caches/modules-2/files-2.1`,
taken with `stat` through `node inventory.ts`.
The proof run's compressed entry cannot be split by artifact,
so this ranking uses the local
same-version files;
the total compressed split above matches the measured delta to 0.17 percent.

The twenty largest artifacts the check job needs beyond the release entry:

1. `219,890,011` `org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7`
   Unit tests.
   Declared as the `robolectricRuntime` configuration for the API 36 framework jar;
   loaded by Robolectric.
2. `164,809,912` `org.robolectric:nativeruntime-dist-compat:1.0.20`
   Unit tests.
   Robolectric's native runtime payload.
3. `61,903,538` `org.jetbrains.kotlin:kotlin-compiler:2.4.10`
   detekt.
   The linter's detekt `2.0.0-alpha.6` tooling brings this compiler.
4. `58,593,291` `org.jetbrains.kotlin:kotlin-compiler-embeddable:2.4.21`
   detekt.
   The linter Gradle build's Kotlin Gradle Plugin `2.4.21`.
5. `30,672,980` `org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21`
   detekt.
   The linter build's Kotlin plugin;
   its marker came from `plugins.gradle.org`,
   its jar from Maven Central.
6. `15,257,985` `com.ibm.icu:icu4j:79.1`
   Unit tests.
   Robolectric's Unicode and locale dependency.
7. `9,236,967` `dev.detekt:detekt-kotlin-analysis-api:2.0.0-alpha.6`
   detekt.
   The Kotlin analysis API used by the linter.
8. `7,224,011` `org.bouncycastle:bcprov-jdk18on:1.86`
   Unit tests.
   Robolectric's cryptography dependency.
9. `6,997,816` `org.conscrypt:conscrypt-openjdk-uber:2.8.0`
   Unit tests.
   Robolectric's TLS provider.
10. `5,046,013` `org.robolectric:shadows-framework:4.18.1`
    Unit tests.
    Robolectric's Android framework shadows.
11. `3,808,541` `org.jetbrains.kotlin:kotlin-reflect:2.4.21`
    detekt.
    Linter build's Kotlin reflection.
12. `3,456,633` `org.jetbrains.kotlin:kotlin-build-tools-impl:2.4.21`
    detekt.
    Linter build's Kotlin compiler runner.
13. `2,982,159` `com.google.guava:guava:33.7.2-jre`
    Unit tests.
    Robolectric's Guava dependency.
14. `2,692,446` `org.jetbrains.kotlin:kotlin-gradle-plugin-idea-proto:2.4.21`
    detekt.
    Linter build's Kotlin Gradle plugin.
15. `1,853,315` `org.jetbrains.kotlin:kotlin-stdlib:2.4.21`
    detekt.
    Linter build's Kotlin standard library.
16. `1,548,360` `org.jetbrains.kotlinx:kotlinx-coroutines-core-jvm:1.8.0`
    Android Lint.
    The lint tool classpath uses this older coroutines jar;
    the release job also runs
    `lintVitalRelease` inside `assembleRelease`,
    so this item may already be in the release entry and is
    at most a small edge of the difference.
17. `844,584` `org.jetbrains.kotlinx:kotlinx-html-jvm:0.12.0`
    detekt.
    detekt report dependency.
18. `800,439` `org.jetbrains.kotlin:kotlin-scripting-compiler-embeddable:2.4.21`
    detekt.
    Linter build's Kotlin scripting compiler.
19. `789,623` `dev.detekt:detekt-rules-style:2.0.0-alpha.6`
    detekt.
    Built-in detekt rules.
20. `751,138` `org.jetbrains.kotlin:kotlin-util-klib:2.4.21`
    detekt.
    Linter build's Kotlin KLIB utility.

The largest check-only item outside `modules-2/files-2.1` is the Gradle `9.8.1` distribution:
`170,458,961` bytes on disk and `150,815,303` bytes compressed.
Device tests contribute less than one megabyte of their own compressed bytes:
they share the
debug build and AndroidX test runner with the unit test and app configurations,
and add
`androidx.work:work-testing:2.12.0` (40,293-byte aar),
`androidx.test.ext:junit:1.3.0` and a few
small artifacts.

Android Lint's large jars are already in the release entry because the release job's
`assembleRelease` ran `lintVitalRelease`;
run `50713146799` logs `> Task :app:lintVitalAnalyzeRelease`,
`> Task :app:lintVitalReportRelease` and `> Task :app:lintVitalRelease`.
Those shared jars are therefore not in the delta,
but they are the largest Android Lint items:
`com.android.tools.external.com-intellij:kotlin-compiler:32.5.3` `51,566,947`,
`intellij-core:32.5.3` `34,451,148`,
`org.apache.groovy:groovy:4.0.29` `7,714,202` and
`com.android.tools.lint:lint-checks:32.5.3` `7,601,406`.
The largest shared release build artifacts are
`org.jetbrains.kotlin:kotlin-compiler-embeddable:2.5.0` `59,197,151`,
`org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0` `29,823,510`,
`com.android.tools.build:builder:9.5.3` `17,895,777`,
`com.android.tools.build:bundletool:1.18.3` `13,371,507`,
`com.android.tools.analytics-library:protos:32.5.3` `12,503,269`,
`com.android.tools.build:gradle:9.5.3` `12,344,248` and
`org.jetbrains.kotlin:typescript-export-standalone-embeddable:2.5.0` `11,378,167`.

## Question 2: what could be left out and what it costs

Up to `726,661,982` bytes compressed,
the whole check-only delta,
could be left out of the release
entry;
that is the current state for the release job.
The breakdown is:

- Unit test artifacts:
  about `409 MB` compressed,
  dominated by the `219,890,011`-byte
  `android-all-instrumented` jar and the `164,809,912`-byte `nativeruntime-dist-compat` jar.
  These are served by Maven Central.
- detekt and linter artifacts:
  about `164 MB` compressed,
  plus the `151 MB` compressed Gradle
  `9.8.1` distribution.
  Kotlin and detekt jars come from Maven Central;
  the distribution comes from
  `services.gradle.org`.
- Device test artifacts:
  under `1 MB` compressed,
  mostly AndroidX and Compose test artifacts from
  `dl.google.com` and small Maven Central jars.
- Android Lint:
  its large jars are shared with the release entry;
  the check adds at most about
  `1.4 MB` compressed.

Leaving all of it out is exactly what the check job does today.
It costs about `41 s` of download
per checks run by scaling the measured release cache download:
run `50095900952` had no cache and
its license-notices step took 80 s (`gh run view 50095900952 --json jobs`),
while run
`50113294287` had a cache and the same step took 53 s,
with an 8 s restore step;
the download
portion for `474,961,951` bytes was therefore about 27 s.
Scaling by
`726,661,982 / 474,961,951` gives about `41 s` for the check-only downloads.
This is an estimate from the release job,
because no checks run with the full check cache exists yet.
The consequence is also that every checks run asks Maven Central for the Robolectric,
Kotlin and
detekt jars,
so every checks run can meet the documented HTTP 429 refusal,
not only a cold run.

If a checks-owned entry must stay under the `650 MB` compressed guideline in
`doc/decision/ci-caching.md`,
leaving out the Gradle `9.8.1` distribution alone brings it from
`726,661,982` to `575,846,679` bytes compressed,
below `650 MB`.
That distribution is served by `services.gradle.org`,
which the rate-limit record does not name as
refusing runners.
The remaining `575,846,679` bytes still fetch the Maven Central Robolectric and
detekt jars on a miss.

## Question 3: three caching choices

All sizes below are compressed cache-entry bytes.
Shares use decimal 10 GB;
the binary 10 GiB share
is slightly smaller. "Stored now" is `4,621,659,426` bytes from the read-only cache API command
above,
which already includes the `474,961,951`-byte release entry.

### Option A: one shared entry for release and checks

Size of the one entry:
`1,201,623,933` bytes,
12.0 percent of 10 GB.
Beside what is stored now,
if it replaces the existing release entry,
the total becomes
`5,348,321,408` bytes,
53.5 percent of 10 GB.
Before the old entry is pruned it would be
`5,823,283,359` bytes,
58.2 percent.
It exceeds the 650 MB entry guideline by `551,623,933` bytes,
84.9 percent.

Estimated time saved per run:
the checks job avoids about `41 s` of downloads and pays about `7 s`
more restore for the extra `726,661,982` bytes,
for a net saving of about `34 s` per checks hit.
The release job gains no new saving and pays the extra restore,
about `7 s` per release hit.
These are estimates from the measured release cold/warm runs and the measured 106 MB/s restore
transfer,
not from a checks run with this entry.

What happens on a 429:
a warm hit needs no Maven Central request for any of the cached jars,
so it
avoids the refusal.
A miss,
a changed key or a cold first run requests all `726 MB` of extras and
can fail with the documented 429;
the save step runs only after a successful job,
so a refused run
leaves the entry absent or stale.
The release workflow has the `fresh_runner` replacement in
`music-player-android-gradle-step.ts`;
the push-checks job has no such replacement.

Pros:
one family,
one key shape and one prune pattern;
the whole checks job and release job reuse
the same bytes;
the largest round trip of Maven Central requests is skipped on every hit.
Cons:
it violates the 650 MB rule and needs a policy edit;
a release job restores 727 MB it does
not need;
the release and check workflows currently use the same key expression,
so an exact hit on
a smaller release entry makes the check job skip its save,
and a check-saved entry makes the release
job carry the checks' bytes.
It also consumes 12 percent of the 10 GB cap in one entry.

### Option B: a second entry for what only the checks need

The existing release entry stays `474,961,951` bytes.
The checks-only entry is `726,661,982` bytes on the measured delta,
7.3 percent of 10 GB;
with the release entry already stored,
the total becomes `5,348,321,408` bytes,
53.5 percent of
10 GB.
It exceeds 650 MB by `76,661,982` bytes,
11.8 percent.
If the Gradle `9.8.1` distribution is left out of the entry,
the entry is `575,846,679` bytes,
5.8 percent of 10 GB,
and the total becomes `5,197,506,105` bytes,
52.0 percent,
under the 650 MB guideline.
The distribution is then downloaded from `services.gradle.org` on each checks run.

Estimated time saved per run:
with the full entry,
the checks job avoids about `41 s` of downloads
and pays about `7 s` extra restore for the second entry,
saving about `34 s` per hit.
With the wrapper left out,
the checks job still downloads the `151 MB` distribution,
worth about
`8.5 s` by the same scaling,
while avoiding about `32 s` of Maven Central downloads and paying about
`5 s` extra restore,
saving about `27 s` per hit.
The release job is unchanged and saves `0 s`
compared with today.
No checks run with this entry exists yet;
these are estimates.

What happens on a 429:
release hits are unchanged.
Checks hits need no Maven Central request for the
cached jars;
the trimmed entry still needs `services.gradle.org` for the distribution.
A miss or cold run requests the Maven Central Robolectric,
Kotlin and detekt jars and can fail with
429 just as today.
The save runs only from `main` after a successful job,
and the new family must be
added to `cache-prune.yml` so superseded entries do not accumulate.

Pros:
keeps the release entry under 650 MB and release restores at 475 MB;
is under 650 MB once the
wrapper is left out;
isolates checks-only bytes from release jobs;
still removes most repeated
Maven Central requests on every hit;
needs no change to the release workflow.
Cons:
needs a new key family,
save rule and prune pattern in `push-checks.yml` and `cache-prune.yml`;
the full entry is over 650 MB;
the trimmed entry still downloads the Gradle `9.8.1` distribution on
every run;
the checks job pays the restore of two entries.

### Option C: no entry for checks

New entry size:
`0` bytes;
stored total remains `4,621,659,426` bytes,
46.2 percent of 10 GB.
Time saved per run:
`0 s`,
while the checks job continues to download the measured `726,661,982`
bytes of check-only data every run,
about `41 s` by the estimate above.

What happens on a 429:
every checks run makes the Maven Central requests for the Robolectric,
Kotlin and detekt jars and can fail with 429;
the release job's fresh-runner replacement does not
cover the push-checks job,
so recovery is a rerun that spends another Android job.

Pros:
no new cache entry,
no key or prune work,
no restore time and no cap use.
Cons:
spends about `41 s` of downloads per checks run;
repeats about `409 MB` of Maven Central
Robolectric downloads and about `164 MB` of Maven Central detekt downloads on every run;
keeps the
documented 429 failure available on every run;
and a failed run followed by a rerun spends the
compute the owner asked to avoid.

### Ranking

Ranking:
B > A > C,
because:

- B beats A:
  B keeps the release entry at `474,961,951` bytes and the release restore time
  unchanged,
  while A makes every release job restore `727 MB` extra and violates the 650 MB entry
  guideline in the single shared entry;
  B also avoids the same-key save conflict between the two
  jobs and reaches `575,846,679` bytes,
  under 650 MB,
  by leaving the `services.gradle.org`
  distribution out.
- A beats C:
  A saves about `34 s` per checks hit and removes the repeated Maven Central requests
  that carry the 429 risk,
  while C saves nothing,
  repeats about `726 MB` of downloads per run and
  leaves every checks run exposed to the documented 429 refusal;
  A's costs are a policy edit and
  about `7 s` more restore per release run.

No repository file was changed,
no workflow was started and nothing was built.
The logs,
cache listings,
resolved-artifact lists and compression measurements are in
`~/temp/agent/ci-investigate-gradle-cache-scratch/keep/`.
