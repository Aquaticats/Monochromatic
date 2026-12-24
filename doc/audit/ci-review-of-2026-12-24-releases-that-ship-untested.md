# Releases that ship what no test ran against

A record of 2026-12-24,
kept as the reviewing agent wrote it.
Written by a Pi run on the reviewer or writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What became of each finding stands in [the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Paths under `~/temp/agent` are gone.

Audit of the release and publish workflows read-only from source on this checkout.
No workflow was started and no `gh` call was made.
Known items listed in the brief are excluded.

## 1. No crate publish runs the crate's own tests

**What is wrong.**
Every crates.io upload and every crate GitHub release is gated only by compilation.
`cargo-publish.yml` contains no `cargo test`,
no `cargo nextest` and no package test task,
in any job.
Its publish jobs run `cargo package` (which "verifies by compiling",
`cargo-publish.yml:256-267`) and then `cargo publish --no-verify` (`:316`).
The release workflow adds one more compile only:
`release.ts` runs `cargo check` (`package/crate-release/cli/src/release-steps.ts:455`),
a lockfile refresh,
and `cargo publish --dry-run --locked --allow-dirty` (`:180-196`,
called at `:476`).
`releaseRunsCargoCheck` (`release-steps.ts:350`) skips even that check for every `-alpha.N`,
so an alpha bump reaches main and its binary build with nothing compiled by the release job.
A push that changes a crate manifest publishes directly (`cargo-publish.yml:40-62`,
`detect-publish-state.ts:286-302`),
without waiting for `push-checks`.
The bump commit that `crate-release.yml:142-148` sends through the GitHub API starts no `push` workflow at all (recorded in `doc/decision/releases-run-in-ci.md`,
"Consequences"),
so no CI ever sees it.

**What it lets through.**
All 19 crates reach crates.io and their GitHub releases while their unit,
integration,
doc and container tests are red or were never run.
Only seven workspace test tasks run anywhere in `push-checks.yml`;
none of them is required by the publish workflows.

**Rules broken.**
`VUB` ("compiling is not enough");
`PKG` (a package is complete only with passing tests covering every exported path);
`TCV`.
`doc/decision/releases-run-in-ci.md` says "The checks compile the crate" (Status/Context),
which is the limit this entry names.

**Smallest fix.**
In each `*-publish-crate` job of `cargo-publish.yml`,
before `cargo package`,
run the crate's nextest suite (`cargo nextest run --locked --workspace`,
or the package's `test` task) for the crate being published.
In `release-steps.ts`,
add the same test step beside `cargo check` so a red or unchecked crate never gets its bump committed.

## 2. pnpr publishes every workspace package version with no tests

**What is wrong.**
`pnpr-publish.yml:88-92` runs `//package/config/pnpr:publish`.
`publish-steps.ts:61-74` (`buildIfDeclared`) runs only the package's `build` target;
`publish-planned-package.ts:83-105` then packs,
inspects the tarball's manifest and uploads.
No step runs `test.unit` or any other test target,
and no test result gates the upload.
A push that touches any `package.json` on main publishes every missing version of every configured package (`pnpr-publish.yml:20-30`),
and the optional `rebuild_check` only packs,
without tests either.

**What it lets through.**
The private registry serves every package version whose own tests are red or never run.
A broken version lands in the registry as soon as a manifest changes.

**Rules broken.**
`VUB`;
`PKG`;
`TCV`.

**Smallest fix.**
In `publishPlannedPackage`,
run the package's declared test targets (at least `test.unit`,
plus any other test target its `BUILD` names) through Pants before `publishTarball`,
and fail the package on a non-zero exit.
The same test step belongs in `publish.dry-run` so the rebuild check exercises it.

## 3. The Kotlin linter is uploaded to Maven Central without running its tests

**What is wrong.**
`kotlin-linter-publish.yml:139-143` runs `//package/linter/kotlin:verify.publication`.
That Pants target,
generated in `package/linter/kotlin/BUILD:75`,
runs `./gradlew centralBundle` (`:27`,
`:45`) and a Gradle consumer resolve.
It never reaches `//package/linter/kotlin:test`,
which exists at `BUILD:146-148` (`./gradlew test`).
No workflow runs that test task:
`kotlin-linter-publish.yml` is the only workflow naming `package/linter/kotlin`.
The Sonatype upload at `kotlin-linter-publish.yml:239-240` uses `publishingType=AUTOMATIC`,
and a Central release cannot be withdrawn.

**What it lets through.**
A version with failing or unchallenged detekt rules is uploaded and published to Maven Central on every version bump of `gradle.properties`.
The bundle validation checks checksums,
signatures and POM fields,
not behaviour.

**Rules broken.**
`VUB`;
`PKG`;
`TCV`.

**Smallest fix.**
Run `pants --no-pantsd export-codegen //package/linter/kotlin:test` in the publish job before `verify.publication` (and make it a `verify.publication` execution dependency).

## 4. The Playwright image is pushed without ever running inside the built image

**What is wrong.**
`playwright-image.yml` computes the tag (`:63`),
builds (`:78-83`),
pushes (`:85-93`) and attests (`:97`).
No step runs a program in the built image.
The only post-push check,
`playwright-image-anonymous-pull-check.ts` (`:104-110`),
checks that a pull works and its own comment says it is advisory and never fails a run.
The workflow header states that once the content tag exists nothing is rebuilt or pushed,
so the first push is permanent.
No task tests the built image before publishing;
`//package/monorepo-task/core-exec:playwright-image` only pulls or builds.

**What it lets through.**
A `playwright.Dockerfile` that builds but ships missing browsers,
a broken `bun`,
or missing system libraries is published under its content tag,
and the tag cannot be repaired.
The browser suites in the root `BUILD` (lines 948 and 962) run against a locally built image,
not against the image this workflow pushes.

**Rules broken.**
`VUB` ("compiling is not enough");
`VB1` (check responses,
not startup);
`SCF` (verify the settled window and the published artifact).

**Smallest fix.**
Before `Push the image`,
run a smoke check inside the tagged image (for example `podman run --rm ... <image>:<tag> sh -c 'bun --version && npx playwright --version'`,
and a browser launch);
fail the job on non-zero.
Make the anonymous pull check blocking after the push.

## 5. The music player publishes its Linux desktop and Android artifacts without running their test suites

**What is wrong.**
The Windows and macOS legs run `cargo nextest run --locked` before building (`music-player-desktop/action.yml:69-99` and `:100-107`),
and the Alpine legs run `unit-tests` (`music-player-alpine/action.yml`,
"Unit tests (cargo nextest)").
The Linux desktop legs (`linux-x64`,
`linux-arm64`) skip both steps:
the two test steps are gated on `runner.os` being Windows or macOS,
and `music-player-desktop-action.ts` only runs a `--version` smoke test.
`build-android` (`music-player-release.yml:246`) runs only `notices` (`:463`) and `build:release` (`:469`);
`package/music-player/android-app/BUILD` declares `test.unit` (`:146`) and `test.native` (`:163`),
and no workflow runs either.
`doc/decision/music-player-releases.md` says "CI starts each desktop binary with `--version` and nothing more",
which understates what Windows,
macOS and Alpine now do.

**What it lets through.**
The glibc Linux archives and both signed APKs ship while their own unit suites were red or never run.
For Android the native engine tests and the Robolectric unit tests never gate the APK.

**Rules broken.**
`VUB`;
`TCV`;
the owner's "some packages don't have the correct kinds of tests".

**Smallest fix.**
Add the same `cargo nextest run --locked --target "$TARGET"` step to the Linux desktop legs before `Build the desktop binary`.
Run `//package/music-player/android-app:test:unit` and `:test.native` before `build:release` in the Android job.

## 6. The forbidden-strings and monochromatic-lint archives are never run or inspected before release

**What is wrong.**
Nine of the eleven binary matrices in `cargo-publish.yml` contain a `Smoke-run the binary` step and a `Verify the archive` step (for example `nws-build-binary` at `:712` and `:751`).
`build-binary` for forbidden-strings (`:319-436`) and `ml-build-binary` for monochromatic-lint (`:2858-2970`) contain neither:
they build,
copy the binary into a tar or zip,
attest and upload.
Their `create-release` jobs check only that the expected file names exist (`forbidden-strings` at `:454-469`,
`monochromatic-lint` at `:2971-3003`),
then create an immutable release.

**What it lets through.**
A binary that links but cannot start,
or an archive with a wrong layout,
wrong name or a damaged member,
is published permanently for seven targets (including macOS and both Windows targets).

**Rules broken.**
`VUB`;
`VB1`;
`SCF`.

**Smallest fix.**
Copy the `Smoke-run the binary` and `Verify the archive` steps from `nws-build-binary` into these two jobs,
with the version check for each target.

## 7. Ten shipped crate binaries are compiled by the runner's unpinned Rust, not the locked nightly

**What is wrong.**
Every `*-publish-crate` job installs the pinned toolchain through `.github/actions/rust-toolchain-setup`.
Of the eleven `*-build-binary` jobs,
only `gpc-build-binary` does so (`cargo-publish.yml:3209`).
All the others build the released binaries with whatever `rustc` the runner image carries:
forbidden-strings at `:377`,
nws at `:707`,
search-shadow at `:1141`,
chromapm at `:1490`,
pnpm-shadow at `:1831`,
before-enter at `:2173`,
async-prompt at `:2526`,
monochromatic-lint at `:2919`,
file-enforcer-cli at `:3800`,
cargo-shadow at `:4120`.
Comments at `:2765` record this as a choice,
and `package/git-policy/cli/doc/the-gate-image-and-every-release-build-with-the-locks-nightly-2026-12-02.md` records that only the wrapper was moved.
`.github/actions/rust-toolchain-setup/action.yml` states the owner decision that a release must not be built with a compiler no gate ran.

**What it lets through.**
The archives users install are the output of a compiler that neither the crate check nor the publish job ran,
and which changes whenever GitHub updates the runner image.

**Rules broken.**
The owner decision quoted in `.github/actions/rust-toolchain-setup/action.yml`;
`VUB` (the tested artifact is not the published one).

**Smallest fix.**
Add `uses: ./.github/actions/rust-toolchain-setup` to each of the ten `*-build-binary` jobs before `Add rust target`.

## 8. `pants-setup` downloads Node and pnpm without checking the checksums the lock records

**What is wrong.**
`.github/actions/pants-setup/action.yml:91-93` curls `nodejs.org` and pipes the tarball straight into `tar`,
and `:108-112` downloads the Windows zip with no check.
`chromapm.lock.json` holds SHA-256 values for Node under `.tools.node.artifacts.<platform>.sha256` (linux-x64,
linux-arm64,
their musl builds and macos-arm64),
and this action reads only `.tools.node.version` (`:57`).
The Pants download in the same action does check its lock checksum (`:166-170`),
which shows the pattern was available.
The pnpm install (`:123`) also ignores `.tools.pnpm.artifacts.<platform>.sha256`.
The lock has no Windows Node artifact row,
so the Windows zip has neither a lock checksum nor a check against `nodejs.org`'s `SHASUMS256.txt`.

**What it lets through.**
Every workflow,
all ten release workflows included,
installs the Node that runs its release programs and the pnpm that packs its packages from an unverified download.
A compromised or truncated response is extracted and executed.

**Rules broken.**
The brief's "every download without a checksum or signature check";
`doc/decision/chromapm-adoption.md` keeps URL and checksum in the lock as the tool's record.

**Smallest fix.**
Download to a file,
then check `.tools.node.artifacts[platform].sha256` with `sha256sum --check` (and `Get-FileHash` on Windows,
adding a Windows row or checking against `SHASUMS256.txt`),
the same way Pants is checked at `:166-170`.
Install pnpm from the lock's verified archive instead of `npm install --global`.

## 9. `async-prompt-speed` executes a downloaded release asset without verifying it

**What is wrong.**
`async-prompt-speed.yml:63-64` runs `gh release download "$TAG"` for the previous release tarball,
extracts it,
and `:72-75` runs `last-release/async-prompt --version` and passes the binary as the timing baseline.
The workflow never checks the release's `*-sha256sums.txt` or the release attestation,
although every other release note in this repository tells consumers exactly those two commands.
This workflow's gate is what decides whether a new async-prompt release is made (`cargo-publish.yml:2687`,
`ap-create-release` needs `ap-speed`).

**What it lets through.**
A tampered or replaced baseline asset runs on the runner and sets the timing bar a new release must beat.

**Rules broken.**
The brief's "every download without a checksum or signature check";
the release notes' own verification promise.

**Smallest fix.**
Download the release's checksum file too and run `sha256sum --check` on the archive before `tar --extract`,
or run `gh attestation verify last-release.tar.gz --repo "$GH_REPO"`.

## 10. npm-publish runs only `test.unit`, skipping a published package's other test target

**What is wrong.**
`npm-publish.yml:41-42` runs `pants --no-pantsd export-codegen "//package/$NPM_PACKAGE:build"` and `...:test.unit`.
For `logger/core`,
which this workflow publishes,
`package/logger/core/BUILD:286-297` declares `test.burst-capacity` (`src/burst-capacity.test.ts`,
a memory-capped test).
No step of `npm-publish.yml` runs it;
it appears only in `push-checks.yml:831-838`,
which a dispatch does not wait for.
The same pattern leaves the site's `test.unit` and `test.cloudfront-function` (`package/ssg/aquati.cat/BUILD:621`,
`:701`) unrun in `site-publish.yml`,
whose build job runs only `:build`,
`test.caddy-block` (`:214`) and the sweep (`:216`).

**What it lets through.**
A package or site with a red non-unit test is published;
the release gate silently covers fewer branches than the package's own declared tests.

**Rules broken.**
`TCV`;
the owner's "some packages don't have the correct kinds of tests".

**Smallest fix.**
Add `//package/logger/core:test.burst-capacity` to the npm pack job's test step (or a package test aggregate),
and add `//package/ssg/aquati.cat:test.unit` and `:test.cloudfront-function` to the site build job before the release.

## 11. The npm publish workflow's choice list covers two of the public packages

**What is wrong.**
`npm-publish.yml:13-15` limits `package` to `fs-path/core` and `logger/core`.
42 `package.json` files under `package/` lack `"private": true` (two of them under `dist/`),
so the other packages cannot be targeted by this workflow:
`workflow_dispatch` `choice` inputs reject values outside the list.
`doc/decision/npm-publishing.md` says publishing is a hand-started run of `npm-publish.yml`.

**What it lets through.**
Any publish of those packages has to run outside this workflow,
where none of the pack job's test,
tarball-inspection or smoke steps exist.

**Rules broken.**
`doc/decision/npm-publishing.md` (publishing is a run of `npm-publish.yml`);
`VUB` for the packages that bypass it.

**Smallest fix.**
Derive the choice list from the workspace manifests (or add the remaining public packages),
or move the tests and tarball checks into a reusable job any publish path must call.

## 12. The IDE release runs none of the IDE's test suites

**What is wrong.**
`ide-release.yml:325` builds `//package/ide/app:bundle` and the job runs the inspect and archive checks (`:385`,
`:471`);
it runs no `test`,
`test:native`,
`test.bin`,
`test.cli` or other target from `package/ide/app/BUILD`.
No workflow runs them either:
`push-checks.yml` has no `ide/app` job.
`doc/decision/ide-releases.md`,
"Checks left out,
and why",
records leaving the test suites out because they recompile the debug profile and some need a GPU.

**What it lets through.**
The IDE archive ships from a commit whose test suites are red or were never run.
The decision records the trade-off,
but the owner's later instruction ("some packages don't have the correct kinds of tests") and `VUB` are not met.

**Rules broken.**
`VUB`;
`PKG`;
`TCV`.

**Smallest fix.**
Run the non-GPU test targets (`test.bin`,
`test.cli`,
the pure Rust tests) in the build job before packaging,
and record in the decision which targets remain excluded and why.

## Suspicions I could not confirm

- Whether the remaining public npm packages are actually published on `registry.npmjs.org` today.
  I made no network call;
  settling it needs `npm view` for each of the 40 package names.
- Whether `agent-browser install --with-deps` (`repo-tools-setup-npm-installs.ts`) verifies the Chrome for Testing download;
  I did not read that package's installer.
  The module doc says the lock records no browser version,
  so this is at least an unchecked version.
- `crate-release`'s watch-path comparison is documented in `doc/decision/releases-run-in-ci.md` as missing files a build script reads outside the crate and its path dependencies;
  I did not re-derive the closure.
- `crate-release/cli` contains about ninety source files;
  I read `release-steps.ts` in full and `detect-publish-state.ts` only in part.
  A defect in `push-release.ts`,
  `publish-commit-guard.ts` or `await-release.ts` would not have been seen.
- Whether `//package/config/pnpr:smoke:tarballs` would catch a manifest broken by `prepareManifestForPnpr` is untested by the publish job,
  which never calls it;
  I did not run the smoke task.

## Places named in the brief I did not get to

- I read all ten named workflows and all seven `.github/actions/` actions.
- Decision pages:
  read `doc/decision/releases-run-in-ci.md` in full,
  `ide-releases.md` through "Files",
  `npm-publishing.md` through the release-workflow section,
  and `nested-wayland-session-releases.md`,
  `music-player-releases.md`,
  `container-base-distro.md` in excerpts.
  Did not read the full `music-player-releases.md`,
  `private-npm-registry.md`,
  or the site/playwright decision and design documents (`package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md`,
  `doc/runbook/publish-playwright-image.md`,
  `package/linter/kotlin/HANDOVER.maven-central-credentials.md`).
- `package/crate-release/cli`:
  read `release-steps.ts` in full,
  `detect-publish-state.ts` partially,
  and the README's first sections;
  the other source files and unit tests were not read.
- No runs were inspected through `gh`;
  every finding comes from source in this checkout.
