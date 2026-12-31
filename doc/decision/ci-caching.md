# CI caching policy

Decided on branch `chore/ci-caching`,
measured on real GitHub runs on 2026-10-15.

The owner deleted `.github/workflows/final-newline.yml` on 2026-10-15 because it recompiled the wrapper on every pull
request.
Every mention of that workflow in this document is a record of what was decided and measured;
today the `cli-git-native` cache belongs to the version job of `npm-release.yml` alone,
and the push to `main` that runs it is the only run that saves.

## Gradle downloads for the player

The owner asked "And why aren't Gradle deps cached?"
On 2026-12-16T22:32:51-05:00 Codex verified that `save_gradle_cache=false`
had survived the withdrawal of the Depot plan.
The Android job tried to restore a cache that no run could save.
The workflow uses the existing `main` save rule for `music-player-gradle-v2`.
The pruning workflow recognizes both versions.
The new key cannot restore the old full Gradle cache.

In production run 49994781807 the signed Android build and `Save Gradle dependencies and wrapper` succeeded.
Codex checked the GitHub cache listing at 2026-12-17T02:10:18-05:00.
It contained one `music-player-gradle-v2` entry for `refs/heads/main` of 473,944,339 bytes.
The replacement runner skipped.
Codex verified the matching production restore for the 0.1.17 build in
[the Android job](https://github.com/Aquaticats/Monochromatic/actions/runs/50012094810/job/154165421425).
At 2026-12-17T03:41:44-05:00 the runner restored the 473,944,339 bytes and reported `gradle exact_hit=true`.
The notices and signed build passed on that runner.
The replacement job skipped.
The owner requested "Avoid wasting compute,
even if free for us for now."
A dedicated build for a cache hit would repeat the Android work.

Codex tested the Gradle boundary with two disposable source trees and separate Gradle homes.
An empty Gradle home built both release APKs with the Gradle build cache disabled.
The dependency files and metadata under `modules-2` and the wrapper distribution compressed to 474,832,618 bytes.
A second checkout restored just these downloads and built offline with a changed manifest label.
Both builds ran all 53 tasks,
including the notices checks and assembly.
`aapt2 dump badging` read the changed label in both APKs.
This control exercised Gradle packaging without the native engine or production signing.
The release workflow tests those separately.

The glob library in the pinned cache action selected the files and metadata trees,
the wrapper distribution and its completion marker.
It omitted lock files,
`gc.properties`,
transforms,
project outputs and signing material.
Changing the Android Gradle plugin version,
Gradle version,
wrapper jar,
app build script,
settings or Gradle properties independently changed the key.
Changing only the manifest left the key unchanged.

### Production cache miss on 0.1.18 (2026-12-17T12:13:41-05:00)

Codex compared the [0.1.18 Android job](https://github.com/Aquaticats/Monochromatic/actions/runs/50095900952/job/154473076665)
with the 0.1.17 restore.
Both requested the same Gradle key.
The second job reported `Cache not found for input keys`,
built both signed APKs on the original runner,
and saved 473943380 bytes on `main`.
The separate native cache restored 547911968 bytes from a matching prefix.

The intervening [prune job](https://github.com/Aquaticats/Monochromatic/actions/runs/50039839320/job/154258835826)
listed 21 entries and deleted seven.
It logged no Gradle entry among either the kept or the deleted families.
At 2026-12-17T11:59:18-05:00 the repository cache API listed 16 entries totaling 10347591057 bytes.
The oldest access was at 16:34:05 UTC,
after the new build had started.
This shows turnover under the repository budget.
It does not identify the operation that removed the old entry.
The existing cold-build path and save on success remained necessary.
No owner acceptance of this observation is recorded.

### Confirmed production reuse on 0.1.19 (2026-12-17T12:38:31-05:00)

Codex checked the [Android job](https://github.com/Aquaticats/Monochromatic/actions/runs/50113294287/job/154517527358).
The cache action restored all 473943380 bytes from the exact key saved by 0.1.18.
The job logged `gradle exact_hit=true`.
The native restore fetched 547913945 bytes through its separate key.
The Gradle notices and signed build passed on the original runner.
Both APK signatures verified and the recovery runner skipped.
This establishes reuse when the entry is present.
The cold-build path still covers a missing entry.
This record cites no owner acceptance.

### Rebuilding both Android caches on 0.1.20 (2026-12-18T18:10:51-05:00)

Codex compared the [0.1.20 Android job][android-twenty] with the [0.1.19 restore][android-nineteen].
Among the Gradle key inputs,
only `package/music-player/android-app/app/build.gradle.kts` changed.
It now builds the host text bridge for the wiring tests.
The exact key changed and the fallback prefix also missed.
The [intervening scheduled cleanup][prune-eighteen] listed all 34 entries.
Its results mentioned the native cache but no Gradle cache among the kept or deleted entries.
The native restore requires the same Rust toolchain date.
The saved entry used the December 17 toolchain and the new build used December 18.

Both signed APKs passed on the original runner.
The runner saved 473943033 bytes of Gradle downloads and 572655595 bytes of native dependencies.
Codex verified both entries on `refs/heads/main` with `gh cache list`.
The listing held 29 entries totaling 12226257471 bytes.
The GitHub API returned HTTP 402 for the configured retention and storage limits.
The listing cannot establish why or when the old Gradle entry disappeared.
No extra build ran to test reuse.
This observation has no owner review recorded.

[android-twenty]: https://github.com/Aquaticats/Monochromatic/actions/runs/50404431969/job/155515993207
[android-nineteen]: https://github.com/Aquaticats/Monochromatic/actions/runs/50113294287/job/154517527358
[prune-eighteen]: https://github.com/Aquaticats/Monochromatic/actions/runs/50279172335/job/155080742499

## Android app Gradle build cache (2026-12-26)

The player's session made `:app:generateUniffiKotlin` and `:app:buildHeadingHost` cacheable in `main` at
`33a2534476b` on 2026-12-26,
with `org.gradle.caching=true` in the app's `gradle.properties` and test tasks never cached.
The family `music-player-gradle-build-v1` keeps Gradle's local build cache,
`caches/build-cache-1` under the Gradle user home.
That folder is the only path this family caches:
never `app/build` and never a Cargo target folder.
The player's session measured the two entries at 12,506 bytes and about 6.7 MB,
with the other cacheable tasks' entries beside them.
In run `52017248542` on 2026-12-26 the trimmed folder of the whole build held 331 files and 191,853,178 bytes,
which the Actions cache stored as about 183 MB.
That run's save step took 3 s
(2.6 s from the save log line to `Cache saved`),
and run `52018980984` restored the entry in 1 to 2 s on each leg,
with `:app:generateUniffiKotlin` and `:app:buildHeadingHost` logged as `FROM-CACHE`.
In that second run the digest matched the restored key,
so the key step named the same key and the save step was skipped.

Since 2026-12-31 `:app:buildKotlinBindgen` builds the UniFFI generator as a task of its own.
Its inputs are the generator's source,
its lock and the compiler,
so a changed crate of the app no longer makes each of the three Android jobs compile the generator again.
That compile took 94 to 138 seconds a job
(runs `53003165743` and `53021641747`).
Without `--release` it takes less than half of that when the cache cannot help,
and the Kotlin files are the same.
The entry is 4.5 MB.

The key of such an entry is `<family>-<runner.os>-<runner.arch>-<digest>`,
where `<digest>` is the SHA-256 of the sorted names of the files in `caches/build-cache-1` after the build.
Gradle names each entry by the content of its inputs:
every file of the seven crates `cargo metadata` finds,
the lock files,
`.cargo/config.toml`,
`rustc -vV` with the toolchain name,
`RUSTFLAGS` and the `CARGO_BUILD_` and `CARGO_PROFILE_` variables.
The same entry names therefore give the same key,
and a new entry gives a new key whatever source outside the app changed.
The restore prefix ends before the digest and takes the newest entry of that runner,
as the other families in this document do.

Only a run of `main` saves,
and each leg that keeps results saves them in a family of its own,
which `ANDROID_APP_GRADLE_FAMILIES` in `package/monorepo-task/core-exec/src/ci-push-checks-android-app-shards.ts` names:

- `music-player-gradle-build-v1`,
  the leg that runs `test.unit.app`,
  the one whose tasks fill the folder with both Rust codegen entries.
- `music-player-gradle-lint-v1`,
  the leg that runs `lint.android`.
- `music-player-gradle-device-tests-v1`,
  the leg that runs `test.instrumented.build`.

Until 2026-12-31 only the first leg saved.
No lint runs there,
so `:app:lintAnalyzeDebug` ran anew in each of the ten runs of `main` from 16:38Z to 19:05Z that day,
although `:app:compileDebugKotlin` came from the cache each time.
The legs run at the same time and an entry holds what one leg used,
so one shared family would let them replace each other's results.
A leg whose own family is still empty starts from the first one's.
Two runs of one commit measured it on 2026-12-31,
`53027713528` with empty families and `53030029054` with filled ones:
`lint.android` took 212 s and then 78 s,
and `test.instrumented.build` 180 s and then 67 s.
The lint family holds 11 MB and the device tests' 45 MB.
The save runs only when the digest differs from the restored key's.
Before the save,
the step reads the entry names Gradle logs as loaded or stored at info level and removes every other entry file
from the folder,
leaving the entries this build used or wrote and Gradle's metadata files
(`gc.properties` and the lock file).
So the folder does not grow with every change.
The step prints the kept and removed file counts and byte sizes.
The program is `package/monorepo-task/core-exec/src/ci-push-checks-android-app-gradle-build-cache.ts`.
`music-player-release.yml` does not take this family.

`.github/workflows/cache-prune.yml` holds the families as
`/^(?<family>music-player-gradle-(?:build|lint|device-tests)-v1-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}$/u`
in `package/monorepo-task/core-exec/src/cache-prune-rules.ts`,
so the prune keeps each one's newest entry on each ref and deletes the superseded ones.

## Amended 2026-12-16T17:34:03-05:00: `npm-release.yml` compiles no wrapper, so its cache is gone

The owner,
on 2026-12-16:
"Why would it need to rebuild and rebuild wrapper all the time?"

It did not need to.
The version job uses the wrapper for one step,
the bump of packages that depend on a changed one,
and it compiled the wrapper for that on every run.
The cache did not prevent it:
in the run of 2026-12-16T22:22:29Z (`gh run view 49919903676`) the cache was restored,
and the build still took 2 min 55 s,
because the wrapper's own crate had changed since.
The job fetches the released archive `chromapm.lock.json` names now,
through `.github/actions/repo-tools-setup`,
as `push-checks.yml` does.
So the family `cargo-v2-cli-git-release-` has no writer and no reader any more,
and it is out of `cache-prune.yml`.
What this page says of the `cli-git-native` cache is a record of the time before.

## Amended on 2026-12-06: the wrapper fuzz sidecar's build folder is cached

The plan of 2026-12-06 keeps one new large family only if it pays for its restore and its share of the cap
([the CI plan](../planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md),
"The cache").
The family measured here is the build folder of the fuzz sidecar's type check,
the step `Type-check the wrapper fuzz sidecar against the wrapper` of `.github/workflows/push-checks.yml`,
which ran 230 s with nothing cached in run 47699111456 (`gh run view 47699111456 --json jobs`:
the step ran from 2026-12-06T20:59:38Z to 21:03:28Z).
It pays,
so this document gains the family before the workflow gains its steps.

Measured 2026-12-06 on two rented OVHcloud `b3-16-flex` machines,
the size closest to a GitHub `ubuntu-latest` runner (4 vCPUs,
16 GB of memory,
Ubuntu 26.04):
`mise run //package/mvm/cli:run -- --backend ovh sizes --vcpus 4 --memory 16` marked it the size a create takes,
and [the GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
lists `ubuntu-latest` at 4 CPUs and 16 GB of memory.
Each machine ran the two cargo lines of `//package/git-policy/cli.fuzz:lint:types`
(`cargo check --all-targets --locked --offline`,
then `cargo clippy --all-targets --locked --offline -- -D warnings`)
with the lock's toolchain `nightly-2026-12-06` and its `clippy` component,
and the tree was `git archive` of the branch's head `99f6f62f55`.

- Cold,
  the first arm on each machine:
  126 s and 142 s of `cargo check` plus 1 s of Clippy.
  `cargo check` printed `Finished \`dev\` profile ... in 2m 05s` and `... in 2m 21s`.
- The folder a cache would hold,
  `package/git-policy/cli.fuzz/target`:
  747,810,816 and 748,027,904 bytes (713 MiB),
  3,569 files.
  `debug/build` is 380,760,064 bytes of it and `debug/incremental` 367,034,368.
- The entry,
  as `actions/cache` writes it:
  a `tar` of that folder (779,337,728 and 779,632,640 bytes) compressed with the toolkit's own words,
  `zstd -T0 --long=30`
  (`packages/cache/src/internal/tar.ts` of `actions/toolkit`),
  which gave 265,416,704 bytes (**253 MiB**).
  `zstd -3 --long=27 -T0`,
  the words this measurement used first,
  gave 283,303,936 and 285,491,200 bytes.
- Warm,
  the same folder kept in the same tree:
  1 s,
  because Cargo had nothing to do.
- Warm from a restored entry,
  which is what a runner does:
  a tree unpacked at the moment of the run with this moment's file times as `actions/checkout` gives them,
  and the entry unpacked over an empty build folder at the same path.
  44 s and 51 s of `cargo check` plus 1 s of Clippy.
  It rechecked 6 crates and recompiled 2 build scripts (`forbidden-regex`,
  `forbidden-strings`),
  whose sources are newer than the fingerprints the entry holds.
  Cargo's fingerprints name the paths they were written at,
  so a restored entry only works at the path that wrote it,
  which a runner's checkout always is.

So a run that restores the entry saves 83 to 92 s of the 127 to 143 s the compile takes on a machine of the runner's
size,
before the restore is subtracted:
2 to 15 s,
from this repository's own restore steps
(`gh run view <run> --json jobs`,
the step named for the restore):
172 MiB in 2 s (run 47687441094,
`version`),
530 MiB in 10 s (run 47451018990,
`build-android`),
931 MiB in 16 s (run 47446746918,
`test-alpine-x86_64`),
and 129 MiB in 7 s (run 47451018990,
`notices`).
Scaled to the runner's own 230 s step by the measured warm-to-cold ratio (0.346 and 0.357),
the cached step is about 80 s,
so the net saving on a run that hits is about 135 to 145 s of a job that bills 21 minutes.
The estimate for the runner is an inference from the rented machine,
not a measurement on one.

Saving it costs 3 to 5 s on `main` only
(run 47687441094's `Save cargo build artifacts` took 3 s for 172 MiB,
and the `nws` save in this document's 2026-10-15 measurements took 5 s for 262 MB),
and only when the restored entry was no exact hit.

How often a run hits it,
counted over the last 14 days of `main` (2026-11-22T19:03Z to 2026-12-06T21:19Z,
`git log --first-parent --since='14 days ago' origin/main --` the paths the check reads,
947 commits):

- 848 runs would restore the exact entry,
  because the toolchain lock and both Cargo locks were unchanged since the
  newest selected commit before them (89.5 percent);
- 38 would hit the restore prefix and recompile only what a moved lock changed (4.0 percent);
- 61 would find no entry of their toolchain,
  because `toolchain.lock.json` named a new nightly (6.4 percent).
  The lock named seven nightlies in those 14 days,
  and it changed in 69 of the 3,700 first-parent commits.

The new family's entry is 253 MiB compressed,
under the 650 MB one-entry limit in "Rules for the music player workflows".
One family keeping one entry per ref adds 0.25 GB to the steady state this document summed to about 9 GB,
and the live listing at 2026-12-06T21:22Z held 18 entries of 3,293,376,882 bytes,
so the cap has room and the prune keeps this family at one entry.

Its key is
`cargo-v2-cli-git-fuzz-<runner.os>-<hash of toolchain.lock.json>-<hash of package/git-policy/cli/Cargo.lock and package/git-policy/cli.fuzz/Cargo.lock>`,
with a restore prefix that ends before the lock hashes.
The toolchain stands in the key as the hash of the lock that pins it rather than as the compiler's commit hash,
which the crate and release caches use,
because a workflow step may hold two code lines and no command substitution
(`.github/workflows/monochromatic-lint.config.jsonc`),
and `hashFiles` reads the same lock the toolchain action installs from.
A run restores it before the step that compiles and saves it after that step passed,
saves nothing on a branch,
and saves nothing on an exact hit.
`.github/workflows/cache-prune.yml` holds the family as `/^(cargo-v2-cli-git-fuzz-[A-Za-z0-9]+)-/u`,
tested against the live key list at 2026-12-06T21:26Z:
it matched none of the 18 live keys,
which is right because no entry exists yet,
it matched two sample keys of the key shape this section gives and captured `cargo-v2-cli-git-fuzz-Linux` from each,
and it matched neither of the two live `cargo-v2-cli-git-release-` keys.

What this section does not cover:
no run of `.github/workflows/push-checks.yml` has restored or saved this entry yet,
so its restore and save times on a runner are estimates from the steps this section names
and the shape test pins the steps' names,
keys and guards rather than their effect.
A Pi round wrote this section on 2026-12-06;
it is unapproved and non-final,
and the owner declares completion.

## Amended on 2026-12-06: a dispatch from another branch restores and never saves

The owner was asked on 2026-12-06 whether release proof runs on a branch should stop saving build caches,
after 11 entries,
7,524,305,547 bytes,
that four proof dispatches of `music-player-release.yml` saved on one branch outlived its merge and pushed the repository
past the 10 GB cap.
The owner chose "Restore only (Recommended)",
whose text read:
"Branch proof runs start from main's caches and save none;
main's entries are never pushed out by a branch.
Changes the caching policy's rule to 'save only on main'."
Record:
[the CI plan of 2026-12-06](../planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md),
"Round four,
answered".

So every rule in this document that lets a dispatch save now means a dispatch from `main` alone:
a run saves only when its ref is `refs/heads/main`,
whatever its event,
and a dispatch from any other branch restores `main`'s entries and writes none.
`cache-prune.yml` also deletes every entry of a branch GitHub no longer has.

## Amended on 2026-10-18, withdrawn on 2026-11-01

The owner withdrew [the Depot CI adoption decision](depot-ci-adoption.md) on 2026-11-01:
"Delete .depot as a whole and update relevant docs.
We've decided to not adopt depot after all."
The GitHub Actions cache is the only cache system this repository uses again,
and this document is the whole cache policy again.
No Depot cache is used or planned.
The rest of this section records the amendment as it stood.

[The Depot CI adoption decision](depot-ci-adoption.md) extended the cache write policy to every
cache system this repository used.
The replaced scope was the statement at "pnpm store (not cached)" that "The tested cache system is
GitHub Actions `actions/cache` ... not Depot Cache or Cargo artifact caching":
that remains true of the measurements in this document.
Under that decision,
GitHub Actions cache,
Depot Actions cache,
Depot project BuildKit cache and organization-global Disk all admitted writes only from `main` and explicit dispatches,
restored only for pull requests and merge groups,
and cached no shipped,
attested or published bytes.
The measurements,
key shapes,
save authority and size rules in this document remain the 2026-10-15 record for the GitHub Actions cache they describe.

## Starting point

The repository was not caching nothing,
but the caches that existed did little.

- Every `cargo-publish.yml` publish job keyed its cache on the hash of `Cargo.lock` alone,
  with no `restore-keys`.
  That workflow only runs on a version bump,
  and a version bump changes the crate's own entry in `Cargo.lock`,
  so the key never matched on the push path.
  Every run stored a new 130 to 420 MB entry and restored nothing.
- The `cache: true` of `jdx/mise-action` saved nothing in any workflow.
  At the pinned `c2a8761` (v4.3.0),
  `src/index.ts` calls `saveCache` only inside `if (core.getBooleanInput('install'))`,
  and every workflow sets `install: false`.
  The cache listing held no `mise-v1-*` entry,
  and every run log says `mise cache not found` and never `Saving mise cache`.
  A working mise cache would also not hold the Rust toolchain,
  because mise links `installs/rust/<version>` to `~/.cargo/bin` and keeps the toolchain under `~/.rustup`.
  Noted 2026-12-15T17:41:49-05:00:
  no workflow contains a `jdx/mise-action` step since 2026-10-25 (`38cb13b4d1`);
  the tool setup steps are the local composite actions under `.github/actions/`
  (`task-cli-setup`,
  `repo-tools-setup` and `rust-toolchain-setup`).
- `final-newline.yml` (every pull request and merge group) and the version job of `npm-release.yml` compile
  `cli-git-native` in release mode with no cache.
  That compile takes 157 s cold.
- The repository was over its cap:
  11.3 GB of 10 GB at the first reading,
  7.5 GB after eviction,
  most of it music player feature-branch entries of 600 MB to 1 GB.

## What each workflow caches now

- `cargo-publish.yml`,
  publish jobs for `forbidden-strings`,
  `nested-wayland-session`,
  `monochromatic-lint`,
  and `monochromatic-git-policy-cli`:
  the crate's `target/` directory without `target/package`.
  The registry directories are not cached:
  the log shows the downloads finishing in about 1 s,
  and `target/` alone restores a full hit.
- `cargo-publish.yml`,
  publish jobs for `forbidden-regex` and `monochromatic-jsonc-edit`:
  nothing.
  The cold verify build takes 6 s and under 1 s,
  so an entry cannot pay for its restore and save steps.
- `cargo-publish.yml`,
  release binary matrices:
  nothing,
  by decision (see "Rules for the music player workflows").
- `final-newline.yml` and `npm-release.yml` (version job):
  one shared `target/` for `cli-git-native`.
  Pull request and merge group runs only restore;
  push and dispatch runs save.
- `logger-fuzz.yml`,
  `toml-edit-fuzz.yml`,
  `readonly-semantic-bridge.yml`:
  nothing.
  A pnpm store cache was measured and loses on every operating system (see "pnpm store (not cached)").
- `npm-release.yml`,
  `pnpr-publish.yml`,
  `kotlin-linter-publish.yml`:
  nothing.
  Their mise cache is inert (see "mise-action cache") and stays as it is in this change;
  a working one would save about 4 s of Node and pnpm installation per job.
  Noted 2026-12-15T17:41:49-05:00:
  since 2026-10-25 (`38cb13b4d1`) none of these workflows has a `jdx/mise-action` step or a mise cache;
  they use `.github/actions/task-cli-setup` for Node and pnpm,
  and `npm-release.yml` also uses `.github/actions/rust-toolchain-setup` for the Rust toolchain.
- `codeql.yml`:
  the CodeQL action's own `codeql-trap-*` entries (about 145 MB per main commit) and
  `codeql-overlay-base-database-*` entries (about 5 MB).
  They are not configured here.
- `forbidden-strings.yml` (the per-push scan):
  nothing;
  it downloads a prebuilt binary.
- `fs-id.yml`,
  `scorecard.yml`:
  nothing;
  they build nothing worth caching.
- `music-player-release.yml`,
  job `build-desktop-musl` (the Alpine release tarballs):
  nothing,
  decided 2026-10-15
  while the repository held 9.98 GB of 10 GB.
  It ships its bytes,
  which this document allows to stay uncached.
  A cache could save at most the dependency compile:
  9 min 07 s (x86_64) and 5 min 16 s (aarch64) per release.
  The release build leaves 684 MB of cargo home and 2.3 GB of target directory before any trim,
  and the compressed
  size of a trimmed entry was not measured (the Alpine guard's debug-build entries are 949 MB and 928 MB).
  Details:
   `doc/decision/music-player-releases.md`.
- `music-player-release.yml`,
   the Windows GNU job (`x86_64-pc-windows-gnu`,
   release asset `windows-x64-gnu.exe`):
  no cargo or target cache,
   decided 2026-10-15 while the repository held 11.4 GB of 10 GB.
  The cold job took 16 min 07 s,
   of which a cache could save at most the 7 min 14 s of dependency compilation,
   and it finished before the slowest job of the run.
   It restores and saves only the MSYS2 package downloads (70 MB) under
  the key that the `test-windows` job of the same workflow also uses.
   Details:
   `doc/decision/music-player-releases.md`.
- `music-player-release.yml`,
   both `jdx/mise-action` steps:
   pinned to mise 2026.10.9 without `minimum_release_age`,
   so they make no GitHub API call to resolve the version (a 403 from that call failed two jobs of run 38688512043).
   Noted 2026-12-15T17:41:49-05:00:
   since 2026-10-25 (`38cb13b4d1`) this workflow has no `jdx/mise-action` step;
   it uses `.github/actions/task-cli-setup` for Node and pnpm and `.github/actions/repo-tools-setup` for repository tools.

## Key shapes

Cargo publish jobs:

```text
cargo-v2-publish-<crate>-<runner.os>-<ImageOS>-<rustc commit hash>-<hash of Cargo.lock>
restore-keys: cargo-v2-publish-<crate>-<runner.os>-<ImageOS>-<rustc commit hash>-
```

`<crate>` is `fs`,
`nws`,
`ml`,
or `gpc`.
Amended 2026-12-06:
each of those four steps is now an `actions/cache/restore` step and an `actions/cache/save` step of its own,
with the same path,
key and restore prefix,
the save running only when `github.ref` is `refs/heads/main`,
which is this document's amendment of that date applied to this workflow.

Shared `cli-git-native` cache:

```text
cargo-v2-cli-git-release-<runner.os>-<ImageOS>-<rustc commit hash>-<hash of package/git-policy/cli/Cargo.lock>
restore-keys: cargo-v2-cli-git-release-<runner.os>-<ImageOS>-<rustc commit hash>-
```

Rules behind the shapes:

- The `v2` token invalidates the old `cargo-publish-*` keys,
  so a first run on a new key is a guaranteed cold run.
  Raise it to invalidate every entry at once.
- The toolchain and the runner image belong in the key and in the restore prefix.
  Cargo never prunes artifacts of an older compiler,
  so restoring a stale `target/` only enlarges the next save.
  The repository floats `rust = "nightly"`,
  so an entry serves runs that share a nightly day;
  it still serves every version bump of that day.
  `ubuntu-latest` becomes Ubuntu 26 on 2026-10-19,
  and the image name in the key keeps 24.04 artifacts from being restored there.
- The lock hash is the last segment and the restore prefix ends right before it.
  A lock change then restores the newest entry of the same toolchain and recompiles only what changed.
- No key may be a prefix of another workflow's key,
  so each family names its crate and operating system.
- `restore-keys` improves hit rate and does not reduce the number of entries:
  a prefix hit still saves a new entry under the new primary key.
  Entry count is controlled by deleting superseded entries.
- Never cache what the workflow ships.
  The `.crate` files and release binaries are built from source in the run,
  and `target/package` is excluded from the cache so the attested bytes cannot come from a restored directory.

## Who may save

- A cache can be restored from its own ref and from the default branch only.
  A pull request ref cannot read the branch
  that opened it,
  and no pull request can read another pull request.
- Pull request and merge group runs restore and never save,
  so a pull request cannot add an entry per pull request,
  and only runs of `main` write the entries that other refs read.
  The `cli-git-native` cache is seeded by the push-to-main
  run of `npm-release.yml` and by a dispatch of `final-newline.yml` from `main`.
- Proof runs from a feature branch write entries that nothing else can read.
  Delete them when the proof is done.
  Since 2026-12-06 they write none:
  a release workflow splits its cache steps so the save step runs on `main` alone
  (`cargo-publish.yml` does this since that date).

## Size budget against the 10 GB cap

The cap covers every workflow.
At the limit GitHub evicts the least recently used entry,
whatever workflow stored it,
and also evicts an entry unread for 7 days.
The steady state in this section keeps the newest entry of each family on `main`.

- `cargo-publish.yml`:
  101 MB (`fs`),
  262 MB (`nws`),
  351 MB (`ml`),
  117 MB (`gpc`),
  about 0.85 GB in total.
- `final-newline.yml` and `npm-release.yml`:
  80 MB.
- `codeql.yml`:
  about 145 MB per main run,
  which is weekly since 2026-12-31.
- `music-player-release.yml`:
  about 4.0 GB,
  as reported by its author (seven entries of 387 MB to 651 MB).
- The `test-windows` job of `music-player-release.yml`
  (a standalone Windows workflow until it moved into the release workflow on 2026-10-22):
  four entries of about 610 MB plus msys2 entries of about 69 MB,
  about 3 GB if each family keeps one entry.
- The `test-alpine` job of `music-player-release.yml`
  (a standalone Alpine workflow until it moved into the release workflow on 2026-10-22):
  two entries (x86_64 and aarch64) of 949 MB and 928 MB,
  about 1.9 GB.
  They exceed the 650 MB guide because the debug build of the `turso` crates alone holds about 400 MB of libraries;
  the entry is already trimmed of the registry sources and of every output of this repository's own crates.
  `doc/decision/music-player-alpine.md` has the measurements.

That sums to about 9 GB with no headroom,
so the rules for large entries in "Rules for the music player workflows" are binding.

Superseded entries are removed daily by `.github/workflows/cache-prune.yml`,
which the human approved on 2026-10-15 with the music player families (`music-player-desktop-v1`,
`music-player-android-native-v1`,
`music-player-gradle-v1`
and `mp-win-v1`) added to its `FAMILIES` list;
the patterns were tested against the live key list.
It keeps the newest entry of each family on each ref and deletes the rest.
Noted 2026-12-26:
the tests-only macOS test cache of `.github/workflows/music-player-tests-on-windows-and-mac.yml`
has the family `mp-mac-v1` in the `FAMILIES` list of `package/monorepo-task/core-exec/src/cache-prune-rules.ts`.
Without it,
superseded entries leave only through the 7-day idle rule or through cap eviction,
which can pick a music player entry instead.

Amended 2026-12-06:
the Rust trust cache of `.github/workflows/push-checks.yml`
(key `rust-catalog-trust-` and the hash of every package's `Cargo.lock`,
saved only from `main` and restored by the heavy Linux job) is a family of its own,
`rust-catalog-trust`,
in the `FAMILIES` list,
so the prune keeps its newest entry and deletes the superseded ones.
Its entries are small:
seven entries on `main` of 3,744 to 18,069 bytes,
read 2026-12-06T21:06Z,
when the pattern was tested against the live key list
and matched those seven and no other key.

## Amended on 2026-12-28: the Git Ubuntu packages of the Rust tests prepare-runner

Amended again on 2026-12-28:
the key is `git-apt-packages-v1-<git>-<ubuntu>-<image digest>`,
where `<image digest>` is SHA-256 of the runner's `/var/lib/dpkg/status` and `ImageVersion`,
and the restore prefix ends before that digest.
A newer image then restores the family's newest entry through the prefix;
if that set misses a dependency or meets a newer one,
`apt-get --no-download install` fails,
the step prints one line with apt's own words,
downloads the packages from the archive,
rewrites the manifest,
and the save step writes the renewed set under the new key.
Only when the server also fails is the step red,
naming both reasons.
The archive at `https://ppa.launchpadcontent.net/git-core/ppa/ubuntu` is the only server asked,
and its index is retried with growing pauses inside a 120-second bound.

The Rust tests prepare-runner of `.github/workflows/push-checks.yml`
restores and saves the Debian packages APT installs for a Git newer than the runner's,
under the key `git-apt-packages-v1-<Git release>-<Ubuntu release>-<image digest>`.
Its entry holds only Git,
its documentation and their dependencies,
and its manifest records each package's SHA-256 checksum,
which is checked before APT installs a restored package;
a missing or changed package is not installed,
and the step asks the archive again.

Unlike the build caches,
this family saves from every ref,
not only `main`:
a branch check of `push-checks.yml` asked for twice in a row must reuse its own entry,
and the checksum check makes the entry safe to restore into work `main` never proved.
The key changes with the Git release and the Ubuntu release,
so a different pair asks the archive again.
Its entries are small (two packages and their dependencies,
well under 100 MB),
The `FAMILIES` list of `package/monorepo-task/core-exec/src/cache-prune-rules.ts` holds `git-apt-packages-v1`,
so the daily prune keeps the newest entry of the family on each ref.

## The stored copy of the repository

`.github/workflows/store-the-repository-for-the-next-jobs.yml` stores `.git` with one commit of `main` once a day,
about 300 MB,
as the family `stored-repository-v1`.
Every Linux job that checks out the whole repository restores it before its checkout,
and the checkout then downloads only what is new.
A job that makes or publishes a release does not:
a restore unpacks an entry without checking it,
and the entry can put any file on the machine
([the owner's answer](owner-answers-of-2026-12-28-on-waste.md#every-job-starts-from-a-stored-copy-of-the-repository)).

- On 2026-12-30 a checkout took 44 seconds in the median,
  and 37 to 40 of them were the download.
  Leaving out the largest folders had saved only about 5 seconds on 2026-12-31.
- Three rounds on one kind of machine with a copy that was one day old:
  45 to 47 seconds without it,
  2 to 3 seconds for the restore and 9 to 11 for the checkout with it (run 52995165619).
- The stored commit needs a name,
  `refs/stored/repository`.
  Git tells GitHub only about commits a name points to,
  and without one GitHub sent everything again (run 52994296302).
- A checkout with `filter: blob:none` took 74 to 89 seconds in the same run,
  longer than a whole one,
  so the quick checks no longer use it.
- Jobs that take a few folders or the whole history,
  and jobs on Windows or macOS alone,
  do not use the copy.
- The entry is read every few minutes,
  so the size limit of the cache removes others first,
  and `cache-prune.yml` keeps only the newest copy.

## What the slowest lint rule worked out

The Oxlint job of `push-checks.yml` restores and stores `node_modules/.cache/prefer-readonly-parameter-type`,
the results of our rule `prefer-readonly-parameter-types`,
as the family `readonly-parameter-evidence-v1`.
The entry is about 12 MB.

- The rule took between 88% and 99.8% of the lint time in eight packages measured on 2026-12-31.
  All other rules together took under a second in most of them.
- Every package on one machine,
  four at once:
  635 seconds of linting without the results and 274 with them (run 53010415521),
  and 192 in a second run with them (run 53015007846).
  Without and with them each package got the same verdict.
- An outdated result is never used.
  The rule ties each one to the exact text of every file it rests on,
  to the lock file and to its own code
  ([its README](../../package/oxlint-plugin/prefer-readonly-parameter-type/README.md#demand-and-cache-boundaries)),
  and works it out again when one of them changed.
  So a change of `pnpm-lock.yaml`,
  of which `main` had one to seven a day in the last week of 2026,
  makes one run slow and no run wrong.
- The nightly run restores nothing.
  It lints every package from nothing,
  so a wrong result could stay unnoticed for one day at most,
  and what it stores holds no leftovers.
- The key ends with the digest of all results,
  so a run that worked out nothing new stores nothing.
- Only a run on a single machine stores.
  Each of several would store its own part,
  and the newest part would stand for the whole.

## The desktop notification library

The action `.github/actions/desktop-notification-library` gives three jobs of `push-checks.yml` the Rust library of
`package/desktop-notification/core` an earlier run of `main` compiled:
`package-tests`,
`oxlint-packages` and `heavy-linux`.
In run `53024264411` on 2026-12-31 eight of their machines compiled it,
32 to 57 seconds each and 323 seconds together,
although nothing in it had changed.
The library is 2 MB.

Its key is `desktop-notification-library-v1-<runner.os>-<runner.arch>-<compiler>-<digest>`.
`<compiler>` is the release `rustc` names,
because some of these jobs install the locked nightly and the others use the machine's own compiler;
without it each would delete the other's entry as superseded.
`<digest>` covers the files of the crates `c-library` and `core-rust`,
`.cargo/config.toml`,
the whole version of the compiler and the settings for Cargo in the environment,
as `package/desktop-notification/core/src/what-the-library-is-built-from.ts` works it out.

The build program `bin/build-rust-library.ts` works the digest out again and compares it with the one stored beside the
library,
so a restored library is used only when it is the one this machine would compile.
That also spares the build on a person's computer when nothing has changed.
A unit test asks Cargo for the crates the library is compiled from,
and fails when one of this repository is missing in the digest.
Only `main` stores,
as everywhere in this document,
and only when a job ends green.

## Rules for the music player workflows

These apply to `music-player-release.yml`,
including its `test-alpine` and `test-windows` jobs,
and to any later workflow that stores more than 100 MB.

- Save only on `main` and on dispatch;
  restore everywhere.
  Amended 2026-12-06:
  save only on `main`,
  a dispatch from `main` included;
  a dispatch from another branch restores only (see the amendment of that date).
  No save on pull request or merge group events.
- One family per target and operating system.
  The lock hash is the last key segment,
  and the restore prefix ends before it.
  Keys that embed a nightly date create a new full set every day the workflow runs,
  so either drop the date from the family used for pruning or key the toolchain by week.
- Cache the smallest directory that works.
  Measure `du` of each candidate and compare the cold step time with restore
  plus warm step time.
  Do not store the registry and `target/` twice across jobs of the same lock hash.
- Each entry stays under 650 MB compressed and each workflow stays inside its share of the "Size budget against the 10 GB cap".
  A new large family needs an edit to this document first.
- Add the workflow's key families to the `FAMILIES` list of `package/monorepo-task/core-exec/src/cache-prune-rules.ts`,
  or its superseded entries stay.
- Delete the entries a feature branch wrote once the branch has merged or been dropped.
- Never cache a path whose bytes are shipped,
  attested,
  or published.

## How to check hit rates and size

- Hit or miss of one run:
  `gh run view <run id> --log | rg "Cache hit|Cache not found|Cache restored from key"`.
  `Cache hit for:` is an exact hit,
  `Cache hit for restore-key:` is a prefix hit,
  and `Cache not found` is a miss.
- Time of one run's cache steps:
  `gh run view <run id> --json jobs`,
  comparing `Cache cargo build artifacts`,
  the build step,
  and the `Post` step.
- Whole repository:
  `gh api repos/{owner}/{repo}/actions/cache/usage` and
  `gh api "repos/{owner}/{repo}/actions/caches?per_page=100&sort=size_in_bytes&direction=desc"`.
- The cargo publish jobs log `target/` and registry sizes in the `Log cargo directory sizes` step.

## Measurements

All runs are GitHub-hosted `ubuntu-latest` unless noted.
Run-to-run spread on an unchanged build is about 10 percent
(`nws` cold:
49 s and 54.7 s).

### nested-wayland-session verify build, entry 262 MB

- Cold (run 38671738833):
  restore miss,
  build 54.7 s,
  save 5 s.
- Warm,
  exact hit (run 38671352265,
  previous key shape):
  restore 6 s,
  build 9 s.
- Prefix hit (run 38672459720):
  the log reads `Cache hit for restore-key`,
  restore 4 s,
  build 9.2 s,
  and a new entry is saved under the new primary key.
  The primary key was replaced by a literal suffix in a temporary commit,
  because a valid lock edit that changes only the hash needs a version bump.
  The temporary commit is reverted on the branch.
- A first attempt that edited the lock file by hand restored the prefix correctly and then failed in `cargo package`,
  because cargo rewrote the lock (run 38672141946).
  That run proves the restore only.

### monochromatic-lint verify build, entry 351 MB

- Cold (run 38672750851):
  build 104 s,
  save 12 s.
- Warm (run 38673762722):
  restore 11 s,
  build 7 s.
  The saving is 86 s of 104 s.
- The previous entry was 404 to 424 MB because it also held the registry.

### forbidden-strings verify build, entry 101 MB

- Cold (run 38674820030):
  build 133 s,
  save 3 s.
- Warm (run 38675277251):
  restore 3 s,
  build 82 s.
  The crate itself is the long part.

### forbidden-regex and jsonc-edit verify builds

- Cold build 6.5 s (run 38675138974,
  21 MB entry) and 0.22 s (run 38675533214,
  under 1 MB entry).
  Both caches were removed.

### monochromatic-git-policy-cli verify build

- Cold (run 38675660904):
  build 138 s,
  save 4 s,
  entry 117 MB.
- Warm (run 38676006582):
  restore 4 s,
  build 6.2 s.
  The saving is 128 s of 138 s.

### cli-git-native release build, shared entry 80 MB

- Cold dispatch of `final-newline.yml` (run 38671742063):
  build 157 s,
  save 3 s.
- Warm dispatch (run 38672083181):
  restore 1 s,
  build 100 s.
  The four workspace path crates rebuild because a fresh
  checkout gives their sources newer modification times than the cached fingerprints,
  so the saving is 57 s of 157 s.
- Pull request run (run 38672732073):
  `Cache not found`,
  build 160 s,
  no save.
  This shows that a pull request cannot read the entry a branch dispatch wrote,
  and that it does not save.
  Restoring from a `main` entry is documented GitHub behavior and is not yet exercised,
  because no such entry exists until this branch merges.

### Release binary matrices (not cached)

Release builds of `monochromatic-lint` in run 38672750851:

- Target directories:
  714 MB (Linux x86_64),
  702 MB (Linux arm64 musl),
  723 MB (macOS x86_64),
  828 MB (Windows arm64).
- Build step times:
  245 s to 279 s on Linux,
  340 s and 366 s on macOS,
  419 s and 622 s on Windows.
- Eight entries would cost roughly 1 GB of cap for this one crate at the 17 to 19 percent compressed-to-`du` ratio the
  verify builds show (not measured for release builds),
  and four crates run such matrices.
  The final link with fat link-time optimization is not cacheable,
  and these jobs ship attested binaries,
  so the shipped bytes come from a clean build.
  The matrices stay uncached;
  a saving for them was not measured.

### pnpm store (not cached)

The measured workflow is `readonly-semantic-bridge.yml`,
displayed as `readonly semantic bridge host evidence`.
Its jobs are `semantic bridge (ubuntu-latest)`,
`semantic bridge (windows-latest)` and `semantic bridge (macos-15)`.
The tested cache system is GitHub Actions `actions/cache` archiving the pnpm store,
not Depot Cache or Cargo artifact caching.
The comparison covers cache restoration plus workspace dependency installation,
excluding cache-save time unless explicitly stated.
The policy applies this result to other pnpm-installing workflows;
they are not separately measured regressions in this record.

Entry size 298 MB (Linux),
377 MB (Windows),
580 MB (macOS).
Run 38672732092 and its re-run:

- Linux:
  install 8 to 9 s without a cache;
  restore 7 s plus install 8 s with one.
- Windows:
  install 15.6 s without a cache;
  restore 15 s plus install 13 s,
  and the cold save took 11 s.
- macOS:
  install 14.7 s without a cache;
  restore 37 s plus install 8 s,
  and the cold save took 44 s.

Restoring costs as much as the whole install,
so the cache is reverted on the branch (`git log` shows the pair).

Amended 2026-12-05:
the site publish (`site-publish.yml`) trims its install instead of caching it,
at the owner's choice ("Trim the install (Recommended)",
`d030bd82e8`).
Its jobs install the site package alone,
with this runner's native binaries alone,
through the `native-binaries` input of `.github/actions/task-cli-setup`.
Setup steps took 25 s (build),
24 s (sweep) and 43 s (aws) in run 47500505935,
and 5 s,
6 to 8 s and 8 s in runs 47502680080 and 47503543569,
one sample each.

### mise-action cache

- Restore attempt 2 s and a miss in every run;
  no save ever.
  Rust toolchain installation takes 15.5 s and Node plus pnpm 3 to 4 s on Linux.
  The `cache: false` set in `cargo-publish.yml` removes the inert restore.
  Noted 2026-12-15T17:41:49-05:00:
  these are 2026-10-15 measurements.
  No workflow has a `jdx/mise-action` step since 2026-10-25 (`38cb13b4d1`),
  so no workflow sets `install: false` or `cache: false` and no `mise-v1-*` cache exists.
- Resolving the mise version through `minimum_release_age` takes about 10 s per job (log lines `Selected mise` after the
  restore line).
   A fixed `version` skips that lookup.
   This is not a cache;
   the two steps of `music-player-release.yml` use it since 2026-10-15 (see the measurements in this section),
   and the other workflows are left as they were.

## Not verified

- The version job of `npm-release.yml` was not run:
  a dispatch of that workflow can open pull requests or publish.
  Its cache steps are the same as the proven ones in `final-newline.yml`,
  and the file parses as YAML.
- Restoring the `cli-git-native` entry from a pull request after a `main` run saved it.
- The deletion path of `cache-prune.yml`:
  the listing and the selection were run against the real repository as a dry run
  and picked the expected entries,
  and the deletion call was not executed.
- `cache-prune.yml` has not run on GitHub as of its merge,
  because a new workflow file cannot be dispatched before it exists on `main`;
  its first dry-run dispatch is recorded in the handover.
  Noted 2026-12-15T17:41:49-05:00:
  no tracked file under `doc/handover/` mentions `cache-prune`;
  the handover this sentence named is gone.
  The workflow's delete path ran for real in run `39109951532`,
  as `doc/planning/music-player-production-implementation.md` records.

[rehearsal-queue]: ../troubleshooting/simultaneous-cargo-publish-rehearsals-cancelled-before-any-job-starts.md

## Other findings outside caching

- `kotlin-linter-publish.yml` does not set `MISE_AUTO_INSTALL: 'false'`,
  so `mise run` installs the whole root toolset;
  the 2026-08-16 run spent 472 s in that step.
  Noted 2026-12-15T17:41:49-05:00:
  `8a203c8f39` set `MISE_AUTO_INSTALL: 'false'` on 2026-10-15,
  and since 2026-10-25 (`38cb13b4d1`) the workflow uses `.github/actions/task-cli-setup` and no workflow contains a mise step.
- `cargo-publish.yml` used one concurrency group and one pending slot for every ref.
  A dispatch from a branch could replace a pending publication on `main`.
  At 2026-12-13T12:25:50+00:00,
  Codex verified [separate rehearsal groups][rehearsal-queue] for different crates.
  Uploads share a serial queue with `queue: max`.
  Check its state before dispatching another copy.
- `logger-fuzz.yml` fails at its coverage gate on this branch and on 2026-09-24,
  before this change.
- `toml-edit-fuzz.yml` spends 174 s in its conformance step (2026-09-24 run),
  more than everything a cache could remove.

Measured on GitHub 2026-12-06 (dated note on the wrapper fuzz sidecar cache):
in run 47706384048 (head `5c06567512`) the restore missed,
the type check took 232 s (`Finished` "in 3m 50s") and the save took 4 s;
in the next heavy run,
47707401774 (head `944531e595`),
the restore took 2 s for an entry of 125,521,829 bytes ("Cache Size:
~120 MB") and the type check took 58 s (`Finished` "in 56.18s"),
so that step went from 232 s to 60 s with its restore,
one cold and one warm sample.
The stored entry is about half the 253 MiB the rented machines measured before.
