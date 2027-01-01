# Release the music player

Use this to publish a GitHub pre-release of the music player (`package/music-player`),
to rehearse one with a dry run,
to recover when a release run fails,
and to rotate or restore the Android signing key.
The design and its reasons are in `doc/decision/music-player-releases.md`.
The workflow is `.github/workflows/music-player-release.yml`.

## What only a person can do

- Sign in with `gh auth login`,
  when `gh auth status` says that this computer is not signed in to GitHub any more.
- Bring back the age identity file that opens the encrypted backup of the signing keys,
  when it is missing on this computer.

Everything else is commands.
Merging a changed version into `main` starts the production run by itself,
so the owner is told once more before that merge
(`package/music-player/design/decisions.md`,
D178).

## An alpha release

An alpha has a version ending `-alpha.N` in both manifests,
with N at most 98,
and a short text in `package/music-player/changelog/<version>.md`.
Add both in a commit on `main` or on a branch;
a dispatch with `dry-run=false` from `main` also starts it.
The first alpha of a plain version whose tag does not exist yet may be lower than that plain version.
Once it is published,
it goes on the owner's phone and computer
(the last step of "Cut a release").
An alpha runs no `tests`,
no `android-checks` and no `desktop-e2e` job,
no speed check,
no test or smoke test step,
no Flatpak repository publish and no public release check;
its builds,
signing,
checksums,
attestations and GitHub pre-release stay as for any version.
It leaves no Flatpak repository update,
and an existing tag still skips it without failing.
So whoever installs an alpha's Flatpak file sees `flatpak update` refuse the older version of the repository
("Update is older than current version") and stays on the alpha until the next plain version is published.

## Default release path

Build once in the production workflow.
Run the required checks on that run and publish the files it produced.
A full rehearsal followed by a fresh build spends resources twice and checks a different set of bytes.
Never require a rehearsal to ship an ordinary version bump,
to recover a failed job or to cover unrelated changes on `main`.

### Setup

Use a checkout of `Aquaticats/Monochromatic` with the repository tools installed,
an authenticated GitHub CLI and permission to publish the requested version.
Run `gh auth status` and `gh repo view --json nameWithOwner` from the checkout.
Confirm the account and repository before changing either manifest.
The workflow supplies the signing material.

### Steps

1.  Batch the planned changes and run focused checks for the affected behavior.
    Keep the results and the revision in the handover.
2.  Follow [Cut a release](#cut-a-release) and merge the version bump once.
    A push to `main` starts the production run.
3.  Follow that run through the `release` job.
    The job that creates the pre-release must use the artifacts of this run.
    A failed build,
    test,
    desktop end-to-end check,
    license check,
    signing check or incomplete asset set must stop publication.

### What to check

Confirm the intended commit,
version and full platform set.
The workflow's last job,
`verify-published`,
runs by itself after the release is public and its Flatpak repository is published.
It downloads every public release file from its anonymous address,
compares `SHA256SUMS`,
checks each file's [attestation](#verifying-attestations),
starts the Linux x64 program with `--version`,
installs the Flatpak from the player's own repository into a throwaway installation,
compares its version and signing key and starts it with `--version` and once on a headless compositor,
and asks that the help page the app opens and the package's READMEs and changelog at that tag answer.
A dry run skips this job because nothing is public.
Its last lines say in plain words what is wrong and what to do;
the release cannot be taken back,
so a bad release entry is corrected by releasing the next patch version,
as the section "A published entry with missing or wrong files" says.
Every plain release ran the desktop end-to-end suite against the packed Linux x64 file before anything was signed,
attested,
tagged or published;
`desktop-e2e` keeps its summary and pictures as the workflow artifact `music-player-desktop-e2e-failure` when a check is red.
An alpha leaves that job out.
What is still done by hand after that job is the phone:
install the Android APK on a physical phone and use it,
and use the desktop build on a real desktop when a change needs that check.
Confirm that the [Music Player README](../../package/music-player/README.md) points to the verified tag
and shows the shipped interface.
A successful workflow can also mean an existing tag caused publication to be skipped.
For a reported defect,
check the installed application and keep the issue open until a user exercises the fix via the production channel.

### Restore

For a failure before publication use [When a job fails](#when-a-job-fails).
After publication the tag and files are immutable.
Correct a file by releasing a higher version.
For a correction to the notes alone,
preserve the rest of the release body and use `gh release edit <tag> --notes-file <file> --verify-tag`.
Check the public text and compare the tag and asset digests with the published ones.

## What a release is

One release holds one file per platform and a checksum file:

- `music-player-<version>-windows-x64-setup.exe` and `music-player-<version>-windows-arm64-setup.exe`
  (Inno Setup installers for the current account,
  each smoke-tested by its Windows job)
- `music-player-<version>-windows-x64.exe` and `music-player-<version>-windows-arm64.exe` (linked by Visual Studio)
- `music-player-<version>-windows-x64-gnu.exe` (built with MinGW-w64 and GNU ld,
   no Microsoft toolchain) and `music-player-<version>-windows-x64-gnu-setup.exe` (its Inno Setup installer)
- `music-player-<version>-macos-arm64.dmg` (Intel Macs are not supported)
- `music-player-<version>-linux-x64.tar.gz` and `music-player-<version>-linux-arm64.tar.gz` (glibc)
- `music-player-<version>-linux-musl-x64.tar.gz` and `music-player-<version>-linux-musl-arm64.tar.gz` (Alpine,
  musl)
- `dev.monochromatic.musicplayer.flatpak` (x86_64 only;
  the one release file without the version in its name;
  a single file built in the freedesktop SDK that carries the repository's address,
  runtime repository and public signing key,
  with the desktop notices inside,
  that runs on the Flathub runtime and updates itself from the repository named after this list)
- `music-player-<version>-android-arm64-v8a.apk` and `music-player-<version>-android-x86_64.apk`
  (one APK per ABI,
  no universal APK;
  phones,
  tablets and foldables take the `arm64-v8a` one)
- `music-player-<version>-desktop-third-party-licenses.txt` and
  `music-player-<version>-android-third-party-licenses.txt`
  (license notices;
  see [License notices](#license-notices))
- `SHA256SUMS`

The tag is `music-player-v<version>`.
Every release is flagged as a pre-release.
Every file is attested with GitHub build provenance.

After a real release is public,
the job `publish-flatpak` uploads the Flatpak and its description files to the player's own repository
at `https://music-player-flatpak.aquaticat.workers.dev`,
so a client installs and updates from there.
The GitHub environment `music-player-flatpak` holds the secrets
`MUSIC_PLAYER_FLATPAK_WRITE_TOKEN` and `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY`.
The job `build-flatpak` also uses that environment to sign the single file's commit and embed the committed public key,
and `publish-flatpak` checks the secret's public halves against that key file before any upload.
[The Flatpak repository runbook](music-player-flatpak-repository.md) makes,
restores or rotates them.
A failure in that job never fails the run or touches the GitHub release.

After a real release is public and `publish-flatpak` has ended,
also when that failed,
the workflow's last job `verify-published` tries those public files as a stranger would:
every release file downloaded from its public address,
`SHA256SUMS` compared,
every attestation verified,
the Linux x64 program started with `--version`,
the Flatpak installed with the documented command from the player's own repository,
its version and signing key compared and its program started with `--version` and on a headless compositor,
and the help page the app opens and the READMEs and changelog at the tag asked for.
Nothing else in the workflow does these checks on the published files;
a dry run skips this job.
The job runs on `ubuntu-24.04` with read-only rights to contents and attestations,
and its last lines name what is wrong and what to do.

What is still done by hand is the phone:
installing and using the Android app on a physical phone,
as the platform tests do not replace that.

The workflow takes this list from `releaseFiles` in
`package/monorepo-task/core-exec/src/music-player-release-platforms.ts`.
A new file is one entry there,
and a sentence in the Downloads section of
`package/monorepo-task/core-exec/src/music-player-release-notes-template.ts`;
a test of the package fails while the notes do not name it.
The job that builds the file still has to produce it and upload it with its `asset-*` artifact.

Releases are immutable in this repository (a repository setting).
After a release is published,
its tag and its files can never be replaced or added to,
so a bad release is fixed only by releasing a higher version.
This is why the first real release of a new version is a deliberate act and not an experiment.

## Speed checks

The `speed` job of the release workflow calls the reusable `.github/workflows/music-player-speed.yml`
beside the builds,
and the `release` job needs it,
so a slower build is not published (D184).
A real release and a dry run both run it.
Its `limits` job builds the desktop player's tests in a release build on `ubuntu-24.04`,
without fat LTO,
and runs only the tests that call `hold_to_the_limit`,
one at a time with `--no-capture`,
so the log shows each `TIME` line and a passed limit fails the job.
The nextest profile `limits` in the desktop app's `.config/nextest.toml` selects those tests;
`hold_to_the_limit` checks every test's `NEXTEST_TEST_NAME` against that filter in every build,
so a caller missing from it fails the ordinary suite.
A second job,
`turns`,
starts the last released player and this build in turns on one runner,
in the nested compositor with a few thousand short songs,
and times what a person waits for:
the first songs on the screen,
from a click until it plays,
and from closing the window until the process is gone.
It fails when this build takes more than one frame of a 60 Hz screen longer than the last release and more than a
quarter longer;
the log's `SPEED` lines name each figure and what decided
(`tests/how_fast_the_desktop_player_is.rs`).
The last release is the newest tag that is no alpha and not this version,
so a dry run of a version that is out already compares with the one before it.
In its first run,
[51958432781](https://github.com/Aquaticats/Monochromatic/actions/runs/51958432781),
0.2.0 showed its first songs after 159 ms where 0.1.21 took 219,
played a clicked song after 9 ms instead of 19,
and closed in 39 ms instead of 17,
which the job refuses.
This is **written by Claude**:
that stays as it is,
because closing takes the window off the screen first and then saves.

Run the limits by hand from `package/music-player/desktop-app`:

```bash
# package/music-player/desktop-app
env CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 SLINT_EMIT_DEBUG_INFO=1 SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types cargo nextest run --profile limits --release --locked --no-capture
```

Or dispatch the workflow on a branch,
once the workflow file exists on `main`:

```bash
# Repository root
gh workflow run music-player-speed.yml --ref <branch>
```

## The version

The product has one version.
Its single source is the `version` line of the `[package]` table in `package/music-player/desktop-app/Cargo.toml`.
The Android app reads it at build time:
`versionName` is the version,
and `versionCode` is `(major * 10000 + minor * 100 + patch) * 100 + suffix`,
where the suffix is 99 for a plain version and N for `-alpha.N`
(version `1.2.3` is code `1020399`,
`1.2.3-alpha.1` is code `1020301`).
So an alpha installs over the version before it,
and the plain version installs over its alphas.

The rules the workflow enforces,
and fails loudly on:

- The version is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`,
  with minor and patch at most 99 and N at most 98.
  Any other suffix,
  such as `-beta.1`,
  is refused,
  because it would give two versions the same Android code.
- `package/music-player/android-app/rust/Cargo.toml` carries the same version.
  Bump both files together;
  the run fails on a mismatch.
- On a push,
  the new version is higher than the old one.

## Cut a release

1.  Pick the new version.
    Write the user-visible changes since the previous release in `package/music-player/changelog/<version>.md`.
    Start with a second-level heading naming the previous version.
    Use the [0.1.21 entry](../../package/music-player/changelog/0.1.21.md) as an example.
    Commit the entry with the bump.
    Production checks for a nonempty entry before building and inserts it before Downloads.
    A dry run can proceed without one.
    Edit both manifests by hand:
    the `version` line in `package/music-player/desktop-app/Cargo.toml`
    and the one in `package/music-player/android-app/rust/Cargo.toml`.
    Both files are managed by `file-enforcer`,
    but it does not own `version`:
    the `toml-keys` rules in `file-enforcer.config.jsonc` list edition,
    license,
    publish,
    lints,
    repository,
    readme,
    homepage and profiles,
    and `rust-catalog` renders the shared dependencies;
    with both versions bumped `file-enforcer write` leaves the bumps in place (it sets only the keys its rules name).
    Run `pants --no-pantsd export-codegen //:sync.files` after the edit,
    as for any manifest change,
    and commit whatever it rewrites.
2.  Refresh both lock files without touching any dependency,
    because the release builds with `--locked` and fails on a stale `Cargo.lock`:
    run `cargo update --workspace` in `package/music-player/desktop-app`
    and in `package/music-player/android-app/rust`.
    Each lock file changes by exactly one line (the crate's own `version` in its `[[package]]` entry;
    checked offline on both crates,
    and `cargo metadata --locked --offline` then resolves).
3.  Move the Alpine base when Alpine has cut a newer stable release than the one it names,
    as the owner chose on 2026-12-05 (`doc/decision/music-player-alpine.md`):
    nothing else moves the `ARG ALPINE=` line of `package/music-player/desktop-app/Containerfile.alpine`.
    Alpine cuts a stable branch each May and November ([Alpine release branches](https://alpinelinux.org/releases/)).
    The first command prints the newest stable tag,
    and the second prints the digest of its multi-arch index,
    which goes after `@sha256:` in that line:

    ```bash
    # The newest Alpine stable tag, then the digest of its multi-arch index.
    skopeo list-tags docker://docker.io/library/alpine | rg --only-matching '"[0-9]+\.[0-9]+\.[0-9]+"' | tr --delete '"' | sort --version-sort | tail --lines=1
    skopeo inspect --raw 'docker://docker.io/library/alpine:<version>' | sha256sum
    ```

    The musl archives' `INSTALL.txt` and the release notes then promise the new release by themselves,
    read from the runtime image's `/etc/alpine-release`,
    and the release run checks the move on both architectures.
4.  Commit the version changes and review the proposed merge.
    Check the actual release inputs,
    including the compiler,
    dependency locks and signing setup.
    If a relevant input changed,
    repeat only the checks it invalidates.
    Check new paths for names Windows cannot check out.
    From the branch being released run:

    ```bash
    # Repository root
    git fetch origin main
    sh -c 'tree=$(git merge-tree --write-tree origin/main HEAD); git diff --stat HEAD "$tree" -- chromapm.lock.json package/music-player .github/workflows/music-player-release.yml; git diff --name-only --diff-filter=AR origin/main "$tree" | rg "[<>:\"|?*]"'
    gh run list --workflow music-player-release.yml
    ```

    Resolve any conflicts or incompatible file names.
    Check for a production run already queued or active before merging.
    Do not dispatch a second run for the same version.
    Merge the approved version bump into `main`.
    The push starts the production workflow.

5.  Watch the run:
    `gh run list --workflow music-player-release.yml` and `gh run watch <run id> --interval 60`
    ([why a minute](../troubleshooting/gh-run-watch-asks-for-every-job-and-rate-limit-shows-another-count.md)).
    The `tests` job beside the builds runs the Rust tests of the crates the player is built from,
    through `.github/actions/release-rust-tests`,
    and `build-android`,
    the checksums job and the release job need it
    ([why](../decision/a-product-release-runs-its-own-tests.md)).
    The `android-checks` job runs the Android host checks (`music-player-android-app`) in two legs,
    and `build-android` and the checksums job need it too,
    so no APK is signed with the release key before both passed.
    The `build-linux-x64` job builds the glibc Linux x64 release file of its own,
    out of the desktop matrix,
    and the `desktop-e2e` job unpacks that packed file and runs the whole
    `package/music-player/desktop-e2e` suite against the unpacked program;
    `build-android`,
    the checksums job and the release job need `desktop-e2e` too,
    and so does every job that needs `tests`.
    An alpha leaves it out as it leaves out `tests`.
    The `desktop-e2e` job keeps the suite's summary and pictures as the artifact
    `music-player-desktop-e2e-failure` when it is red.
    Its setup and run are one tested program,
    `package/monorepo-task/core-exec/src/music-player-desktop-e2e-job.ts`,
    and the decision with the measured minutes is
    [the desktop end-to-end decision](../decision/music-player-release-runs-the-desktop-app-through-its-checks.md).
    The release starts no other run and waits for none.
    Nothing is attested,
    tagged or published before the `tests`,
    `android-checks` and `desktop-e2e` jobs succeeded;
    a red test fails its job and its log names the test,
    and a red desktop end-to-end check ends its job with its `FAILED` lines.
    Check the platform plan in the `detect` summary and confirm the release job actually ran.
    In the layout after 0.1.16 the same job prepares the desktop notices once.
    Five desktop runners cover both Linux and Windows architectures and Apple silicon.
    Each Linux runner builds glibc and Alpine.
    The Apple silicon runner is a Namespace machine (`nscloud-macos-sequoia-arm64-6x14`),
    not a GitHub one
    ([D186](../../package/music-player/design/decisions.md)).
    The Flatpak has a job of its own on `ubuntu-24.04`,
    which builds the file,
    runs the desktop tests on the Flatpak runtime,
    starts the built file and only then uploads it.
    After publication the `publish-flatpak` job uploads that release to the player's Flatpak repository;
    it continues on error so the GitHub release stands even when the upload does not.
    Windows x64 builds MSVC before GNU.
    Android signs both APKs on its own runner.
    Its recovery job normally skips.
    Checksums and publication are separate jobs.
    The publishing job recomputes the hashes in the downloaded directory and compares the full list with `SHA256SUMS`.
    A difference blocks the upload.
6.  Open the release page `https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v<version>`
    and check that every file listed above and `SHA256SUMS` are attached and that it is marked as a pre-release.
7.  Verify one file as a user would (see the section on verifying attestations).
8.  Update the [Music Player README](../../package/music-player/README.md) on `main`.
    Describe current behavior,
    settings,
    shared libraries and platform limits in the README.
    Keep the download link current.
    Put changes by version in the release notes and verification history in the release record.
    Point the version label at the verified public tag.
    Compare the install instructions with the assets and check the feature descriptions against both apps.
    Check that the release page shows the changelog before Downloads.
    If the interface changed,
    use the [gallery tasks](../../package/music-player/readme-gallery/README.md) to update affected views
    in both colour schemes with the invented library.
    Verify the app versions first.
    Inspect every new image before publishing it.
    Open the rendered README signed out,
    follow its download link and check that the images load.
    Record the result with the release checks.
9.  Put the release on the owner's phone and computer without asking,
    an alpha too ([D187](../../package/music-player/design/decisions.md)).
    Take the published files:
    `gh release download`,
    then `sha256sum --check --ignore-missing SHA256SUMS` and `gh attestation verify`.

    - The phone:
      `$ANDROID_HOME/platform-tools/adb install -r` with the `android-arm64-v8a.apk`,
      while nothing plays on it
      ([the system's `adb` cannot open the file](../troubleshooting/adb-of-the-system-cannot-open-an-app-file-outside-downloads.md)).
      Never remove the app first:
      that would delete its library and settings.
      When `adb devices` does not list the phone,
      say so in the handover and install it when the phone is plugged in again.
      Then start the player once and compile it:
      `adb shell cmd package compile -f -m speed-profile dev.monochromatic.musicplayer`.
      An app that comes from a file and not from a shop is compiled only some time later,
      while the phone is idle and charging;
      until then it starts half as fast
      (on a Snapdragon 835 on 2026-12-31,
      three rounds in turns:
      720 to 784 ms against 357 to 398,
      and 3 to 4 percent late frames in the song list against almost none).
      Leave the phone's own volume alone.
      Before anything plays,
      silence the player itself with its slider in Settings:
      [`node set-the-players-own-volume-on-a-phone.ts <serial> 0`](set-the-players-own-volume-on-a-phone.ts).
      It prints what the slider said before,
      and ends with an error unless the row then reads "0%,
      silent":
      in that case play nothing.
      When playback is paused again,
      put the slider back to what it said before with the same program.
    - The computer:
      the steps of `INSTALL.txt` in the `linux-x64.tar.gz`.
      Leave a running player alone and tell the owner to quit it and start it again:
      until then it runs the old program.

    Record both with the release checks.

If the tag already exists when the run starts,
the run skips the release and succeeds with a notice.
It never overwrites a tag.

## The first release of an existing version

For an authorized version already on `main` without a release,
verify that the tag is absent and no production run is active or pending.
A push that leaves the version unchanged does not trigger publication.
Dispatch once from `main`.

```bash
# Repository root, after confirming the version and missing tag
gh workflow run music-player-release.yml --ref main --field dry-run=false
```

## Dry run

Use a branch dispatch only for a specific unanswered question,
such as testing a new packaging step on a platform unavailable locally before the release is authorized.
State the question and the narrowest platform set that answers it.
Check whether a shared input would expand it to every platform.
Prefer a focused local test or existing evidence when either suffices.
A dry run is optional and its artifacts are never the release.

A dry run builds,
packages and signs the files of the platforms it builds,
runs the same checks as a real run,
uploads the files as workflow artifacts that expire after one day,
and prints in the `release` job log the exact `gh release create` command,
the tag,
the asset list and the release notes it would use.
It skips attestation and creates no tag and no release.

Amended 2026-12-06:
a dry run no longer builds every file on every dispatch.
Its `platforms` input names the platforms to build,
its default is `all`,
and a dispatch from a branch builds only what it names
unless the branch changed something every platform's build reads
(`pnpm-lock.yaml`,
`pnpm-workspace.yaml`,
the root `package.json`,
`chromapm.lock.json`,
`rust-catalog.toml`,
a `.cargo` setting,
this workflow,
a composite action under `.github/actions`,
or anything under `package/monorepo-task`),
which builds every platform and says in the log which file asked for it.
The `detect` job's step "Select the platforms to build" prints the selection,
the reason for it,
the platforms the change reaches that the run does not build,
and the changed paths no platform and no shared input is known to cover,
and writes the same summary into the run's own summary page.
The rule and both lists are in `package/monorepo-task/core-exec/src/music-player-release-selection.ts`
and `.../music-player-release-platforms.ts`.
Round two of the planning record is the owner's "Touched only" answer:
`doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`.

Start one with `gh workflow run music-player-release.yml --ref <branch> --field dry-run=true`
(the workflow file must exist on `main` before `gh workflow run` can find it),
naming the platforms a change touches:

```bash
# One platform of a branch's change, then two more.
gh workflow run music-player-release.yml --ref <branch> --field dry-run=true --field platforms=linux-x64
gh workflow run music-player-release.yml --ref <branch> --field dry-run=true --field platforms=android,windows-x64
```

The platform names are `android`,
`linux-x64`,
`linux-arm64`,
`linux-musl-x64`,
`linux-musl-arm64`,
`linux-flatpak-x64`,
`macos-arm64`,
`windows-x64`,
`windows-x64-gnu` and `windows-arm64`.
A name this workflow does not build fails the step instead of building less,
`all` cannot be mixed with other names,
and `checksums` and the release job accept a shortened set only on a dry run:
the run either checks the set its platform plan promised,
or fails.
A real release always builds every platform,
and one dispatched with a subset is refused.

On any ref other than `main` the Android app is signed with a throwaway key made for that run,
and the run refuses `dry-run=false`.
On `main` every run builds every platform,
because that is the tree a release publishes;
a dry run there signs with the real release key,
so the signing path is proven without publishing.

Download a dry run's files with `gh run download <run id> --dir <new empty directory>`.
When `gh` cannot write its temporary file under `/tmp`
(an agent's shell printed `error initializing temporary file: open /tmp/gh-artifact.3508552663.zip: permission denied`
on 2026-12-05),
set `TMPDIR` to another new empty directory for that command.
Each `asset-*` artifact becomes a subdirectory.

Check the Alpine files of a dry run in a second new empty directory:

```bash
# Extract the x64 Alpine archive, then print the program interpreter of its binary.
tar --extract --gzip --file '<download dir>/asset-linux-musl-x64/music-player-<version>-linux-musl-x64.tar.gz' --directory '<extract dir>'
readelf --program-headers '<extract dir>/music-player-<version>-linux-musl-x64/bin/music-player'
```

The interpreter line must read `/lib/ld-musl-x86_64.so.1`,
and `file` on the arm64 binary must say `ARM aarch64`.
The job has already started both binaries with `--version` in an Alpine image that holds only the packages of
`INSTALL.txt`.
To repeat that by hand,
mount the binary into the Alpine release its `INSTALL.txt` names,
run the `apk add` line of `INSTALL.txt` first,
and bound the container with `podman run --memory=2g --cpus=2 --rm`.

Check the Windows files of a dry run the same way,
in a new empty directory.
The three plain `.exe` files print their imports in the log of the step "Package (Windows executable and setup)",
and the step "Check the linker rustc ran (Windows)" prints the linker program:
`link.exe` for the two MSVC files,
`x86_64-w64-mingw32-gcc` (GNU ld) for `windows-x64-gnu.exe`.
To repeat the import check on a download,
parse the import tables with a PE reader such as the Python `pefile` package
in a throwaway virtual environment (`objdump -p` from mingw-w64 also works).
The MSVC files must import no `vcruntime*` or `msvcp*` DLL;
the GNU file imports the Windows C runtime (`api-ms-win-crt-*`) and system DLLs,
and must import none of `libgcc_s*`,
`libwinpthread*` and `libstdc++*`.
The same step prints the `subsystem` value of each file and fails unless it is 2 (Windows GUI),
because a console-subsystem file (3) opens a console window on a double-click;
`objdump -p` prints the same field as `Subsystem`.

Check the Flatpak of a dry run in two places,
the log of the job `build-flatpak`
and its artifact `music-player-flatpak-start`:

- The step "Run the package's tests inside the Flatpak runtime" prints `/.flatpak-info` of the sandbox the tests run
  in (its `runtime=` line names `org.freedesktop.Platform`),
  then nextest's summary line with the number of tests run.
  The tests are compiled in the SDK from the sources the Flatpak was built from,
  crates vendored and `zbus` patched as the manifest says,
  and run on the runtime.
- The step "Start the built bundle in a throwaway installation" installs the single file as a person would,
  with the runtime from Flathub,
  and checks `--version`,
  `--licenses` against the notices file,
  and that the window on a headless `weston` lists the tracks of the Music folder without a panic.
  The artifact holds the player's log,
  the compositor's log,
  what `--licenses` printed and a picture of the screen.
- The tests that do not run there:
  those the package marks `#[ignore]`,
  and the unmounted drive test,
  which returns early because the sandbox refuses `unshare`.
  The notification tests talk to the runner's `dbus-daemon`,
  because neither the SDK nor the runtime has one.
- This shows nothing about sound,
  a graphics card,
  the desktop's portals,
  notifications,
  the keyring or a real desktop,
  and nothing about other distributions than the runner's.

To try the file of a dry run on a machine with Flatpak:
`flatpak install --user <download dir>/asset-linux-flatpak-x64/dev.monochromatic.musicplayer.flatpak`,
then `flatpak run dev.monochromatic.musicplayer`.
`flatpak uninstall --user dev.monochromatic.musicplayer` removes it.

Check the license notices of a dry run:

- The desktop notice log lists,
  for every desktop target,
  how many third-party crates it links and that all are covered,
  then the size of the file.
- The desktop notice log prints cargo-about's `LicenseRef-Slint-Royalty-free-2.0 has no license file` warnings,
  one per Slint crate.
  They are expected:
  the script adds the Slint license text itself.
  The desktop file has a heading starting `Slint (` and ending ` crates): Slint Royalty-free Desktop`.
- Every desktop job's step "Smoke test the binary (--version)" compares `--licenses` with that file byte for byte.
- The Linux and Alpine archives must hold `THIRD-PARTY-LICENSES.txt` next to `LICENSE`
  (`tar --list --file <archive>`),
  and the disk image must hold it at its root and in `Music Player.app/Contents/Resources`.
- The APK must hold `assets/THIRD-PARTY-LICENSES.txt`
  (`unzip -l <apk> assets/THIRD-PARTY-LICENSES.txt`),
  equal to `music-player-<version>-android-third-party-licenses.txt`.

## License notices

Every release carries the license notices of everything built into its programs
(decision:
`doc/decision/music-player-third-party-licenses.md`).
Use the same tasks locally as in the desktop notice action and the Android job.
They need network access for `cargo fetch` and the repository toolchain.
`pants --no-pantsd run //:chromapm.install` installs `cargo:cargo-about` from `chromapm.lock.json`.

```bash
# Repository root
pants --no-pantsd export-codegen //package/music-player/desktop-app:notices
pants --no-pantsd export-codegen //package/music-player/android-app:notices
```

When one of them fails,
nothing is released.
Read the message:

- cargo-about's `failed to satisfy license requirements` names a crate whose license is not on the allow-list of
  `package/music-player/desktop-app/about.toml` or `package/music-player/android-app/rust/about.toml`.
  Read the crate's license.
  Add it to the `accepted` list only when it can be combined with the LGPL version 3 (both apps;
  the desktop programs use Slint under its Royalty-free license,
  so they are not GPL works),
  and write the reason in the comment above the list and in the decision document;
  otherwise replace or drop the dependency.
- `does not match the checksum recorded in this script` or `does not ship ... with the vendored license text`
  means the vendored Slint license file is not,
  byte for byte,
  the file the Slint crates ship.
  A Slint release that changed its Royalty-free license file is one cause.
  Read the new text,
  and in particular its section 2 (attribution):
  the Licenses page of the desktop Settings must keep showing the `AboutSlint` widget,
  and the release notes template in `package/monorepo-task/core-exec/src/music-player-release-notes-template.ts`
  must keep the Slint attribution badge
  (the `#MadeWithSlint` image line near the top;
  section 2(b)).
  Reread the badge's file name and license in `logo/README.md` of the Slint repository,
  and move the commit in the image URL to the current Slint `master` head.
  Then replace `desktop-app/notices/slint-royalty-free-2.0.md` and the SHA-256 in `package/third-party-notices/core/src/slint-license.ts`.
  A new license identifier (a version other than `LicenseRef-Slint-Royalty-free-2.0`) fails the gate first;
  see `doc/troubleshooting/cargo-about-licenseref-text-is-dropped.md` for why the script supplies the text.
  A rewrap by this repository is the other cause,
  and then the license changed nothing:
  compare the vendored file with `LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` of a Slint crate in the cargo
  registry (`sha256sum` both,
  they hold the pinned `5167f5056e85...`),
  restore the crate's bytes,
  and leave the SHA-256 alone.
  `doc/troubleshooting/cargo-about-licenseref-text-is-dropped.md` tells the two causes apart.
- cargo-about naming `cfg_block` (or another crate with a `clarify` entry) means the crate's license file changed:
  read the new file and update the license and the SHA-256 in that entry.
- `links crates the notice does not cover` means `cargo tree` found a linked crate that cargo-about did not list;
  compare the two for that target before changing anything.
- `licenseeAndroidRelease` failing names an Android library whose license is not in the `licensee` block of
  `package/music-player/android-app/app/build.gradle.kts`.
  Only Apache-2.0 is allowed,
  because the notices script carries only its text;
  another license needs its text added to the `licenseTexts` table of `desktop-app/bin/third-party-notices.ts` as well.
- A desktop build failing in `build.rs` with `MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES is true`,
  or the Android build failing in `thirdPartyLicensesAsset`,
  means the notices file did not reach the build.

## When a job fails

Read the failed step with `gh run view <run id> --log-failed`.
If publication might have started,
check the tag and public release before taking any other action.
For a transient failure before upload,
use `gh run rerun <run id> --failed` on the same revision.
That preserves completed jobs.
The grouped desktop jobs replace their own workflow artifacts on retry.
A retry repeats the targets on that runner.
If an older workflow reports an upload conflict,
check for an existing release and use a fresh production dispatch only when recovery requires it.
For a code defect,
fix the cause,
verify the changed path and merge the correction.
If the version is unchanged and no tag exists,
use [the existing version procedure](#the-first-release-of-an-existing-version).
Do not insert a full rehearsal into recovery.

An Alpine step failing while every job on the Rust nightly passes
can be a crate whose `rust-version` is above the rustc of the Alpine image.
`package/music-player/desktop-app/Containerfile.alpine` pins that image by digest to Alpine 3.25.1,
whose rustc is 1.100.1
(`apk search --exact rust` printed `rust-1.100.1-r0` in `alpine:3.25.0` on 2026-12-04T19:48:09-05:00),
and `parlance` 0.1.2 asks for 1.96 (`package/music-player/desktop-app/Cargo.lock`).
A crate that asks for more than the pinned rustc fails those four jobs
until the pin moves to an Alpine stable release whose rustc is new enough,
by the Alpine base step of "Cut a release".
The owner chose stable releases over edge on 2026-12-05;
`doc/decision/music-player-alpine.md` has the answers and the measurements behind them.

The release job can fail after it started.
Look at `gh release list --repo Aquaticats/Monochromatic`:

- No entry,
  or a draft entry:
  nothing was published.
  Delete a draft with `gh release delete music-player-v<version> --yes`,
  check that `git ls-remote --tags origin music-player-v<version>` prints nothing,
  and dispatch again.
- A published entry with missing or wrong files:
  it cannot be repaired,
  because the release is immutable and its tag is reserved even if you delete the release.
  Release the next patch version instead,
  and state in that release's notes that the previous version is broken.

### When Namespace has no Mac

The Mac file of a release is built on a Namespace machine (`nscloud-macos-sequoia-arm64-6x14`,
macOS 15 Sequoia;
[D186](../../package/music-player/design/decisions.md)).
When Namespace has no Mac for the job,
the job is started again there:
cancel the run with `gh run cancel <run id>` and start it again by the procedure above,
or rerun its failed jobs with `gh run rerun <run id> --failed` once it has ended.
Never change the runner of the macOS platform back to `macos-15` in
`package/monorepo-task/core-exec/src/music-player-release-platforms.ts`:
no release of the music player waits for a Mac of GitHub's any more.

### Failure modes a previous run met

The 0.1.14 runs met these failures that no job name explains:

- A committed file whose name holds a colon cannot be checked out on Windows.
  Dry run 47217363381 failed at checkout on evidence files with colons in their names,
  and they were renamed in `b608c23bb7`.
- A path past 260 characters needs `core.longpaths true` before the checkout,
  which every Windows job sets with `git config --global core.longpaths true`.
  The same dry run failed at checkout without it.
- The Android job's toolchain install made GitHub lookups without a token,
  which the anonymous rate limit refuses.
  `f32d472df3` fixed that lookup path.
- `bundle:macos` read no version from the manifests,
  which `f32d472df3` fixed as well,
  and that fix corrected the release notes' tested-platform text too.
- A desktop deck test that fixes its window width assumes Linux font metrics and fails on Windows.
  The deck tests now measure each arrangement's width (`817bddc8d6`).

The 0.1.15 release run 47446746918 met one more on its first attempt:

- `test-alpine-x86_64` stopped at the smoke's PipeWire scenario,
  which waited 30 seconds for the log line "audio output buffer sizes".
  The engine logs the output's buffer sizes once,
  at its first meter report (`MeterReporter::record` in `package/sound-engine/core-rust/src/audio_meter.rs`),
  and that report held one short callback,
  so it logged "audio output underran in the last second" with the same sizes instead,
  and the sizes line never followed.
  Nothing was published;
  `gh run rerun 47446746918 --failed` passed and made the release.
  The smoke has accepted either line since the merge `3b0269626d`,
  whose dry run 47451018990 passed all 18 jobs.
  What that gives up:
  a PipeWire output whose first report underruns now passes the scenario,
  which still requires the stream to be linked to the null sink.

The first run for 0.2.0,
51918166737 of 2026-12-26,
published nothing.
Its Flatpak,
Alpine and Windows for ARM jobs run in a release and in dry runs only,
and the last whole dry run was a day old (51770634398),
so what had changed since then showed there first
(**Written by Claude**):

- Six tests of the sound loop,
  on Windows for ARM,
  and one of them also on Alpine and in the push checks,
  emptied the ring a thousand times before the thread that reads the next song had run once.
  They wait for it now (`package/music-player/desktop-app/src/pump_sound_for_tests.rs`).
- The bar for opening ten thousand songs had no figure for the unoptimized build the tests run in.
  Windows needs 600 to 667 ms there,
  alone and beside other tests,
  so starting the job again would not have helped.
- A test that starts a `dbus-daemon` used the system's own configuration file,
  which the Flatpak runtime does not have.
  It brings its own now.
- The Alpine container that builds the nested compositor saw only that crate's folder,
  and the crate had begun to name another one by path.
  It sees the whole `package/` folder now,
  as the containers of the desktop app do,
  and `music-player-alpine-action.unit.test.ts` looks at every container.

The second run,
51922051945 of 2026-12-26,
published nothing either
(**Written by Claude**):

- The push checks at the released commit and the Mac met three more tests that fail when a busy machine delays one thread:
  the search beside a merge,
  the folders asked while a song file is open,
  and a second start while the first one still ends.
  Each is proven red with a late thread and green with its mend,
  but for the last,
  which could not be made red again;
  its failure now says which place and which levels are there.
  To find what was left of this kind,
  the whole suite ran with eight tests at once on two processors:
  two of 2,521 failed,
  both by giving up too early.
- Both Android jobs of the push checks were red as well,
  and nobody had read them:
  a comment of 127 characters,
  and `MediaIndexListingHeapTest`,
  red in about one run of four.
  That test was right.
  The last list shown while the songs still came stayed held beside the whole one,
  and how large it was depended on the clock;
  `LibraryIngest` lets it go now.
  Read every red job of the push checks before another run is started:
  `gh run view <id> --json jobs --jq '.jobs[]|select(.conclusion=="failure")|.name'`.
- Times decide nothing in the ordinary suite any more
  ([D184](../../package/music-player/design/decisions.md)).
- The trial start on Alpine waited for the log line of a list that comes as one piece.
  Started with one song,
  the player puts the list together from batches and writes another line.
- The license notices had moved into `package/third-party-notices/core`,
  and the Flatpak build takes only the folders it knows.
  A folder that the player's tests read and no `Cargo.toml` names belongs into `sourceFolders`
  in `bin/build-flatpak-from-the-commit.ts`.

The third run,
51931393706 of 2026-12-26,
published nothing:
every job was green but the Mac's,
for which GitHub had no machine in three tries.
The Mac file is built on a Namespace machine since
([D186](../../package/music-player/design/decisions.md)).

Before the fourth run the push checks of main were red for faults that no release job shows
(a file over the line limit,
a package's unexplained dependency,
a program without the shared retry flags),
and the job `proof` would have stopped the run after its builds.
Look at the last push run of main first,
by the command named with the second run
(**Written by Claude**).

The fourth run,
51948335447 of 2026-12-26,
published nothing
(**Written by Claude**):

- Three tests of a pulled drive rename a folder,
  which Windows refuses while the folder watcher still holds it.
  They had come to main two hours before and never run on Windows.
  They wait until it is let go now (`rename_once_it_is_let_go`).
  A change to the desktop player runs on Windows and the Mac before it lands:
  `gh workflow run music-player-tests-on-windows-and-mac.yml --ref <branch>`.

The fifth run,
51951776237 of 2026-12-26,
published 0.2.0,
and only its last job,
`verify-published`,
failed
(**Written by Claude**):

- The runner's node stops at `await using` in the check's programs.
  The job sets up the repository's pinned node first now,
  as every job that starts one of these programs has to.
- With that node the check stood still for a cause nobody saw,
  because ending the whole job lost its log.
  The step has a bound of its own now,
  which keeps the log.
- On a rented machine the installed Flatpak did not start:
  its bus proxies listen on a socket in the runtime folder,
  and the path had 112 characters where Linux takes 107.
  With a shorter folder the check passed there and on GitHub.

### Music Player 0.1.16 rehearsal (2026-12-16T20:50:52-05:00)

The owner requested "Publish 0.1.16 after the checks pass".
Codex checked the failed jobs in dry run 49954181870 and fixed the test inputs in `ab8d0b2d702`.

- Both Alpine jobs failed in `the_notices_script_finds_its_files_under_a_path_with_a_space`
  with `the fixture file is copied` and `No such file or directory`.
  The container mounts only `package/music-player`.
  The fixture looked outside it for the root license files.
  Codex reproduced the missing paths in the pinned image and checked that the copies in
  `desktop-app/LICENSES` matched the originals byte for byte.
  The test uses those copies and the Linux test images now include Node to run the script.
  The fixture also needs the parser and accepted licenses supplied in `f11f76a426e`.
- Every Alpine and Windows test job reported `tasks with no env field: ["lint:types"]`.
  Each task in `package/music-player/desktop-app/task.ts` needs the Slint environment from `mise.toml`.
  New tasks now live in `package/music-player/desktop-app/BUILD`.

The TypeScript check and all 19 selected license and task tests passed locally,
including both failing cases.

The Android job also failed at `:app:mergeReleaseResources`.
The root Git attributes turn PNGs into Git LFS pointers,
and the release job checks out the tree without fetching LFS objects.
A local build with those objects already present did not catch the difference.
Codex reproduced the failure with `aapt2 compile` on the committed pointer.
The compiler reported "file does not start with PNG signature".
Run 49956854737 was cancelled while pending because it still contained the pointers.

The exception in `package/music-player/android-app/.gitattributes` keeps only
`app/src/main/res/mipmap-*/ic_launcher.png` in ordinary Git.
From a source archive of `daaa283af83` with LFS disabled,
Codex verified that all five icons matched the original SHA-256 digests and compiled with AAPT2.
The five icons and their exception were removed on 2026-12-25:
the app needs Android 8,
which always takes the adaptive icon.
Codex cancelled run 49957644019 when the compositor used in the Alpine checks changed.
Run 49958647193 passed all 18 jobs.
Codex checked all 12 files against the checksum list and ran the Linux x64 archive under a nested compositor.
Switching from Repeat to Shuffle Aimer centered the visible content and kept the segment edges fixed.

### Publication after passing platform tests (2026-12-16T21:36:20-05:00)

The owner asked for publication "after the checks pass".
A test job can fail while every file still exists.
The checksum job had run after test failures in 49954181870.
The missing APKs prevented a complete file set in that rehearsal.

Codex updated the release job in `518a532c95f` to reject failed dependencies and require both the Alpine and
Windows test jobs to succeed before publishing.
A dry run may still omit test jobs for platforms outside the plan.
Claude Sonnet reviewed the change and reported no blocker.
Codex evaluated the old and new expressions locally for 512 combinations of build,
test and checksum results,
the dry run and build switches and an upstream failure.
The former allowed 17 simulated cases in which publication should stop.
The replacement allowed none.
The simulation did not publish any files or exercise GitHub's scheduler.

Run 49961535942 then exercised the failure case on GitHub.
All files passed the checksum job and the Windows x64 search test failed.
The release job was skipped.
The search test had stopped collecting answers after 920 ms while accepting debug latencies up to 1500 ms.
Codex changed it to observe the worker's replies through the last keystroke and the subsequent batch refreshes.
The latency assertions still apply.
All five Windows and Alpine test jobs passed in run 49964574402.

### Gradle repository failures (2026-12-16T22:32:51-05:00)

Run 49964574402 stopped in the Android notices task.
Gradle reported `could not resolve plugin artifact` for `org.jetbrains.kotlin.plugin.compose` version `2.5.0`.
Codex checked the plugin marker at Maven Central and the Gradle Plugin Portal.
Both returned HTTP 200 after that failure.
The runner's reason for failing to resolve it is unknown.

The owner asked "Surely you can make our stack more resilient?"
and "And why aren't Gradle deps cached?"
Codex found `save_gradle_cache=false` in the workflow and no entries under `music-player-gradle-` on GitHub.
The [Depot plan](../planning/depot-cache-admission.md) that introduced the hold was withdrawn.
Codex replaced it with the [download cache](../decision/ci-caching.md#gradle-downloads-for-the-player)
and one replacement Android job on a fresh runner.

#### Android runner recovery (2026-12-17T00:48:43-05:00)

Codex reproduced the [Gradle failure](../troubleshooting/gradle-compose-plugin-rate-limit.md) in run 49981048907.
Rerunning Gradle on the same host still got HTTP 429 from Maven Central.
Run 49976778274 succeeded after a failed-job rerun.
The original failure lacked the HTTP status needed to establish the same cause.

The Android notices and assembly steps keep the original logs.
After a failed plugin lookup or an HTTPS `GET` or `HEAD` failure reported by Gradle,
`package/monorepo-task/core-exec/src/music-player-android-gradle-step.ts` signals `fresh_runner=true`.
The primary job skips the remaining build and publication steps and still removes its signing key.
`android-fresh-runner` repeats the Android job once.
A skipped replacement is expected when the primary succeeds.
If the replacement fails,
check the coordinate and the configured repositories.
Run 49981820746 exercised the handoff with stub build and upload steps.
The signed Android job in rehearsal 49981931999 passed on its primary runner.
A compilation,
license or signing error alone ends the step immediately.

## Caches

Only runs on `main` save caches,
including manual dispatches on that branch.
Other branches can restore them.
The Gradle key covers the settings and build scripts,
Gradle properties,
wrapper properties and jar,
version catalog and dependency lock files.
On a miss the Android build resolves missing modules as usual.
Check the Android job's cache notice and the save step separately.
A changed lock file starts from the previous entry and rebuilds only what changed.
The entries together are about 4 GB,
against the repository's 10 GB cap.
The Alpine jobs restore and save a cache for their test and debug steps
(`music-player-alpine-<arch>-<toolchain>-<lock hash>`),
but their release binary is built in fresh `RUNNER_TEMP/cargo` and `RUNNER_TEMP/target` directories,
off the restored caches,
so every shipped Alpine file still comes from a cold build
(14 to 20 minutes for those jobs in the two dry runs measured,
which makes them the longest jobs of a release run).
The Windows GNU job caches no Cargo registry or target directory,
so every run builds it from a clean registry and target directory
(its time is in `doc/decision/music-player-releases.md`).
The Flatpak job caches nothing either.
Every run installs the freedesktop SDK,
runtime and two SDK extensions from Flathub
(5.6 GB once installed,
more than one cache entry may hold) and fetches the crates of `Cargo.lock` (132 MB).
The Windows GNU checks and packaging share MSYS2 downloads (about 70 MB,
key `msys2-pkg-v1-...`).
The notice step in `detect` caches only Cargo registry downloads (key `music-player-notices-v1-...`),
because cargo-about and `cargo tree` compile nothing.

```bash
# List the entries with their sizes.
gh cache list --repo Aquaticats/Monochromatic --key music-player- --limit 50

# Delete one entry, for example when it is suspected to be bad.
gh cache delete <key> --repo Aquaticats/Monochromatic
```

To invalidate a cache family at once,
raise its `v1` (or `v2` for Gradle) in the `key` and `restore-keys` of the workflow's restore and save steps;
the Alpine key has no version token.
The log of each build job prints a notice titled `cache` with `exact_hit` and the matched key.

## Release tool versions

The [shared setup action](../../.github/actions/pants-setup/action.yml) reads `chromapm.lock.json`.
Check the Node and pnpm versions in its setup log.
On Linux and Apple silicon the action verifies the Pants archive and runs `pants --version`.
Compare that output with `tools.pants.version` in the lock.

## The Android signing key

The release key signs every Android release.
Android installs an update only if it is signed by the same key as the installed app,
so the key must never be lost or replaced casually.

Where it lives:

- Four repository secrets in `Aquaticats/Monochromatic`:
  `MUSIC_PLAYER_KEYSTORE_BASE64` (the PKCS12 keystore,
  base64),
  `MUSIC_PLAYER_KEYSTORE_PASSWORD`,
  `MUSIC_PLAYER_KEY_ALIAS` (`music-player-release`),
  and `MUSIC_PLAYER_KEY_PASSWORD`.
  A PKCS12 keystore uses one password for the store and the key,
  so the two password secrets hold the same value.
  Secrets cannot be read back from GitHub.
- A backup outside GitHub,
  encrypted with sops to the identity `~/.config/monochromatic-dev/age.txt`:
  `music-player-release.p12.sops.json` (the keystore) and `credentials.txt.sops.json` (its alias and password),
  in `~/.config/monochromatic-dev/music-player-release-keys` on the maintainer's primary machine
  (directory mode 700,
  files mode 600).
  The hourly `kopia-snapshot-all` user service carries `~/.config` to the maintainer's pCloud,
  so the backup and its identity are there too,
  behind Kopia's own password.
  Restore the keystore with
  `env SOPS_AGE_KEY_FILE="$HOME/.config/monochromatic-dev/age.txt" sops --decrypt --input-type json --output-type binary FILE`
  and write the output to the file name without the `.sops.json` suffix.
  Substitute the encrypted file path for `FILE`.
  The backup is only as safe as that age identity:
  without `age.txt` nobody can open it.
- The public certificate fingerprint is written in the workflow as `EXPECTED_ANDROID_CERT_SHA256`.
  A real release fails if the APK carries any other certificate.
  Print the fingerprint of a keystore with `keytool -list -v -keystore <file>`.

If the key is lost,
every installed copy of the app can no longer be updated:
users must uninstall (losing the app's settings and caches) and install the new build.
Restore from the backup first;
only if the backup is gone,
create a new key:

1.  Generate a keystore with the command below.
    Give the passwords with `-storepass:file` and `-keypass:file` pointing at a mode 600 file,
    never on the command line.

    ```bash
    keytool -genkeypair -alias music-player-release -keyalg RSA -keysize 4096 -validity 36500 -dname 'CN=Music Player release, O=Monochromatic' -storetype PKCS12 -keystore '<file>' -storepass:file '<password file>' -keypass:file '<password file>'
    ```
2.  Set the four secrets with `cat '<file>' | gh secret set '<name>' --repo Aquaticats/Monochromatic`
    (the keystore secret is the base64 of the file).
3.  Replace `EXPECTED_ANDROID_CERT_SHA256` in the workflow with the new certificate fingerprint.
4.  Back up the new keystore and passwords as "The Android signing key" describes.
5.  State in the next release's notes that the signing key changed and that the app must be reinstalled.

If the key may have leaked,
rotate it the same way at once and delete the old secrets.

## Verifying attestations

Each file carries build provenance that binds its bytes to this workflow run and commit:

```bash
# Verify one downloaded file; fails if the bytes were changed after the workflow built them.
gh attestation verify music-player-<version>-linux-x64.tar.gz --repo Aquaticats/Monochromatic

# Releases up to 0.1.4 were attested under the earlier owner name: use --owner Aquaticat for those
# (checked on 2026-10-18: 0.1.4 verifies with --owner Aquaticat only, 0.1.5 with --repo Aquaticats/Monochromatic).

# Compare the whole set with the checksum file (verify SHA256SUMS itself the same way).
sha256sum --check --ignore-missing SHA256SUMS
```

Dry runs are not attested.

The 0.1.14 release,
published on 2026-12-03T20:15-05:00 by run 47237815617,
holds all twelve files and `SHA256SUMS`.
Its Linux x64 archive passed `sha256sum --check` against that file
and `gh attestation verify --owner Aquaticats`.

The 0.1.15 release,
published on 2026-12-04T18:58:01-05:00 by the second attempt of run 47446746918,
holds all twelve files and `SHA256SUMS`.
Its Linux x64 archive passed `sha256sum --check` against that file,
and the archive and `SHA256SUMS` each passed `gh attestation verify --repo Aquaticats/Monochromatic`.

### Published Music Player 0.1.16 (2026-12-17T02:16:59-05:00)

The owner chose "Publish 0.1.16 after the checks pass".
Codex verified all 12 asset hashes in run 49989451286 before merging `7d1fafd2d8b`.
That rehearsal used a throwaway Android signing key.
[Production run 49994781807](https://github.com/Aquaticats/Monochromatic/actions/runs/49994781807)
published [the immutable pre-release](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.16) from that merge.
The active workflow still had separate platform test jobs.
All 18 required jobs passed and the replacement Android job skipped.

Codex verified the tag target,
all 13 GitHub asset digests,
all 12 entries in `SHA256SUMS` and both APKs' production certificate and version code 116.
The checksum file,
Linux x64 archive and Android arm64 APK passed `gh attestation verify`
with the production commit and workflow enforced.
Codex installed the public Linux x64 binary through the existing launcher location and restarted the application.
The new window's process matched the downloaded executable byte for byte.
In the public build a wheel scroll to 720 followed by two clicks selected and then paused song 12 at that offset.
The measured title,
clock and mode edges matched the corrected capture.
The owner confirmed the local animation before release.
After trying the published desktop build the owner reported "Nice.
I'm trying it and I think everything works."
Codex checked that the running executable still matched the public Linux download and
[closed issue 6942](https://github.com/Aquaticats/Monochromatic/issues/6942#issuecomment-7798660176)
at 2026-12-17T02:31:38-05:00.
The previous closure had cited the truncation fix on `main` alone.

The owner rejected mandatory rehearsals and requested "Update the runbook."
The grouped workflow merged in `aa3f57dfdb3` after this release began.
Use [the default path](#default-release-path) for subsequent versions.

### Published Music Player 0.1.17 (2026-12-17T04:26:31-05:00)

The owner said "Publish."
Codex updated both manifests and refreshed both workspace locks offline.
Only the product version changed.
Both locked metadata checks passed.
Claude Sonnet reviewed the version change and found no blocker.
[Production run 50012094810](https://github.com/Aquaticats/Monochromatic/actions/runs/50012094810)
published [the immutable pre-release](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.17)
from merge `872a70681ff` on its first attempt.
The [grouped release checks](../decision/music-player-releases.md#first-grouped-release-2026-12-17t042631-0500) passed.

Codex checked the tag target and public download list,
downloaded all 13 files without signing in,
verified the GitHub digests and all 12 entries in `SHA256SUMS`,
and verified every file's attestation against the merge and the release workflow.
Both APKs reported version 0.1.17,
code 117,
the expected ABI and the production signing certificate.
The notice files matched the copies in both APKs,
all Linux archives and the macOS app.
The downloaded Linux x64 executable reported 0.1.17 and printed the exact desktop notices.
In an isolated 1280 by 900 desktop window its Licenses row showed the notices on the right.
Invert theme and the expanded Text size controls worked and saved their values.
This check left installed copies untouched.
No user confirmation of use is recorded here.

### Published Music Player 0.1.18 (2026-12-17T12:13:41-05:00)

The owner requested "Do it,
release."
for the large-text heading correction on Android,
then reported vertical misalignment of Shuffle and CJK names.
Codex shipped both corrections and the desktop engine test isolation.
Claude Sonnet reviewed the release and the folder-height correction.

The [production workflow](https://github.com/Aquaticats/Monochromatic/actions/runs/50095900952)
published [the immutable pre-release](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.18)
from `817b31dade8`.
All target jobs passed on their original runners.
The fresh Android runner skipped.
Codex checked the public asset list,
all 13 download digests,
every entry of `SHA256SUMS` and all attestations against the source commit and signer workflow.
Both APKs reported the correct ABI,
version code 118 and the production certificate.
The x64 Linux program printed 0.1.18.
Its printed and bundled notices matched the published desktop notices.

Codex upgraded the emulator from the public 0.1.17 APK through the public x86_64 APK.
At 130%,
150% and 200%,
the visible centers of Shuffle and 花譜 differed by at most half a pixel with and without the check.
At 150% the folder and separator centers were 1 px apart and at 200% they were 2 px apart.
Short and long titles kept the controls in place.
The [reporter confirmed the heading fix][heading-confirmation] after publication.

### Published Music Player 0.1.19 (2026-12-17T13:18:38-05:00)

The owner chose "Publish 0.1.19 after checks (Recommended).
Run the production workflow once for all platforms."
The owner specified "HE-AAC uses an installed FFmpeg on desktop,
without bundling it."
Codex shipped the desktop changes after 0.1.18 became public.
Claude Sonnet found no publication blocker after the skip correction.
Across the local runs all 1759 enabled desktop tests passed,
including the 175 affected by the final changes.
The real-library benchmark stayed excluded.
Clippy passed.
For the Android changes in 0.1.18,
Codex ran 1560 tests,
lint and detekt,
then 19 focused tests for the folder-height correction.

The [production run](https://github.com/Aquaticats/Monochromatic/actions/runs/50113294287)
published [the immutable pre-release](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.19)
from `bd41947cadc` on its first attempt.
The Android job [restored the Gradle cache][gradle-hit].
The recovery runner skipped.
The other nine jobs passed.
Codex downloaded all 13 files,
checked each digest against GitHub,
matched the 12 entries in `SHA256SUMS`
and verified every attestation against the release commit and signing workflow.
The Linux archive contents,
Windows executable architectures and macOS disk image inventory passed inspection.
The x64 Linux binary printed 0.1.19 and its embedded and bundled notices matched the published file.

Codex ran the downloaded Linux binary on an isolated desktop with a private audio sink.
A byte-identical copy of the reported MP4 played with installed FFmpeg.
The [HE-AAC check](../troubleshooting/symphonia-he-aac-sbr.md) recovered 97.5 seconds,
showed 3:26 and +3.7 dBTP,
sought in both directions,
paused and returned to the start.
No FFmpeg child remained at exit.
The original file and the owner's restored session were unchanged.
The [warning check](../troubleshooting/music-player-repeated-unplayable-notification.md) recorded one warning,
none on restart,
none on recovery,
one on failure again and none on another restart.
The row still showed the failure.
The [paused clock](../troubleshooting/music-player-paused-restore-position.md) showed 0:01 on restoring 1.408 seconds.
Skipping an unavailable track started the next one at zero.
Skipping a recovered track during analysis still cleared its warning.

Both Android APKs carried the production certificate,
expected ABI and version code 119.
The [emulator stopped before installation][resume-failure].
Codex compared the verified 0.1.18 x86_64 APK with the public 0.1.19 x86_64 APK.
Only the manifest,
license notices and native player library differed among the 172 archive entries.
Both 0.1.19 APKs had byte-identical `classes.dex` and `resources.arsc` to that tested 0.1.18 APK.
Codex did not exercise 0.1.19 on a physical Android device or play audio on Windows or macOS.

[gradle-hit]: ../decision/ci-caching.md#confirmed-production-reuse-on-0119-2026-12-17t123831-0500
[resume-failure]: ../troubleshooting/android-emulator-37-software-renderer-sigsegv.md

### Installed desktop and confirmed Android use (2026-12-17T16:17:05-05:00)

The owner authorized interruptions and releases for the current session.
Codex verified the public Linux x64 archive against the published checksums and replaced the installed 0.1.16 binary.
The launcher and icon already matched.
The desktop launcher started one 0.1.19 process whose executable matched the downloaded bytes.
The [restored position](../troubleshooting/music-player-paused-restore-position.md) matched the saved 1.408 seconds.
The [startup scan](../troubleshooting/symphonia-he-aac-sbr.md) used installed FFmpeg for the reported MP4.

The owner said "I can confirm #7020 works."
Codex [closed the Android heading issue][heading-confirmation] as completed after publication and user confirmation.
The confirmation did not specify which of the two published versions was used.

[heading-confirmation]: https://github.com/Aquaticats/Monochromatic/issues/7020#issuecomment-7821243804

### Published Music Player 0.1.20 (2026-12-18T18:27:53-05:00)

The owner approved the [heading design](../../package/music-player/design/questions/deck-heading-edges.html)
with "Approved.
Go implement."
The owner also asked for the text layout to live in a library
and authorized releases and interruptions for this session.
Codex merged [the shared layout](../../package/music-player/paired-text/README.md) and the apps in `5a97a25c1ae`.
The Git wrapper raised the patch version in 102 workspace manifests when the task package changed.
Codex compared the merge with the proposed tree.
Only those manifest versions differed.
The [production workflow](https://github.com/Aquaticats/Monochromatic/actions/runs/50404431969)
published [the immutable pre-release](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.20)
on its first attempt.
The nine required jobs passed.
Android signed both packages on the original runner,
[rebuilt the caches](../decision/ci-caching.md#rebuilding-both-android-caches-on-0120-2026-12-18t181051-0500)
and skipped recovery.

Before publication Codex checked the library,
both native adapters and the release selection and cache tests.
The library passed nine tests.
The desktop suite passed 1,760 tests and skipped the opt-in library benchmark.
The Android host suite passed 1,564 tests.
After the version-word correction,
the focused suites passed 24 desktop tests and 18 Android tests.
Clippy,
Android lint,
detekt,
Slint checking and task type checks passed.
The three Windows test runs each passed 1,705 enabled tests.
Each Alpine runner passed 1,761 enabled tests and the smoke check.
The macOS disk image passed `hdiutil` verification.

Codex checked the public tag against the merge and opened the downloads signed out.
The 13 signed assets from `gh release verify` matched both the anonymous and authenticated listings.
The 12 file digests matched `SHA256SUMS`.
For the checksum file,
both notices,
both APKs and the Linux x64 archive,
Codex downloaded the files and verified their contents and build attestations against the workflow,
run,
attempt and source commit.
The other files were checked against the signed release metadata.
Both APKs passed certificate,
version code 120,
ABI and embedded notice checks.
The Linux executable printed `0.1.20` and its embedded and packaged notices matched.

Codex updated the Linux installation and the connected Pixel 6 from the public downloads.
The running desktop executable and the installed APK matched those files byte for byte.
The [measurements](../troubleshooting/music-player-deck-heading-cuts-a-folder-with-room-left.md) cover the visible gap,
wrapping,
tap targets and the one-pixel difference between the first strokes on the phone.
No owner assessment of the installed 0.1.20 change is recorded.

### Music Player 0.1.21 release request (2026-12-20T20:37:15-05:00)

The owner asked "Release and upgrade everything."
and "Upgrade the music player on my desktop too."
They approved reopening the running desktop player once,
with playback paused.
Codex prepared `5e197ae64c2` and merged it in `641394e52a6`.
The [production run](https://github.com/Aquaticats/Monochromatic/actions/runs/50708692187) started on that merge.
The [Search and cache checks][shared-search-checks] include 195 Search tests,
1,680 desktop tests,
113 true-peak tests and 1,559 Android host tests that passed.
The 98 affected host tests passed again after the generation fix.
The [Pixel 6 comparison][pixel-comparison] used isolated packages.
The version change affected only the two manifests and their own entries in the Cargo lockfiles.
Both resolved offline with `--locked`.
The Alpine tag and index digest matched the newest stable version,
3.25.1.

[shared-search-checks]: ../planning/music-player-shared-search-on-uniffis-jni-backend.md#9-documentation-and-verification-on-2026-12-20t191806-0500
[pixel-comparison]: ../planning/music-player-shared-search-on-uniffis-jni-backend.md#8-verify-on-the-device

### Recovery of the 0.1.21 release (2026-12-20T20:58:57-05:00)

The first production run stopped before publication.
Codex checked the failed job logs,
fixed the following causes and merged the repairs in `f6fbe4a22d9`.

- Both Linux architectures and macOS printed the correct version and the full notice file.
  The smoke test still asked for `turso_core`,
  which the encrypted cache replaced.
  The same rule also appeared in the Alpine check.
  Codex reproduced four failures with the current dependencies in `3b0652e32d5`.
  The shared check in `f7375228293` passed the desktop,
  Alpine and line ending suites.
  It accepted the notice file from this run for every platform.
  Removing the entry for `aes-gcm`,
  `icu_collator`,
  `windows` or `alsa` made the corresponding check reject the file.
- Each Windows runner passed 1,624 tests and failed both early restore tests during setup.
  Creating 5,001 names for one file raised Windows error 1142 (`TooManyLinks`).
  In `324e6f60b55` each name gets its own file.
  All nine restore tests then passed on Linux with the same track count and timing checks.
- Android setup stopped at `chromapm install` with HTTP 403 from GitHub for OpenTofu,
  hcloud and Betterleaks.
  The `prepare.android` task omitted the workflow's `GITHUB_TOKEN` from the installer's environment.
  Codex reproduced the omission with a dummy value and a stand-in installer in a disposable Pants workspace.
  The command in `c46a1b6c013` passed the marker directly to the stand-in.
  The workflow uses the binary verified by `.github/actions/repo-tools-setup`
  and requires the frozen lockfile.

Codex confirmed the tag was absent and dispatched the [next production run][retry-0121] on `main` at `33ad4f827c2`.
The intervening commit changed no player or release task files.
No owner assessment of the repairs is recorded.

[retry-0121]: https://github.com/Aquaticats/Monochromatic/actions/runs/50711098286

### Android compiler selection and macOS packaging (2026-12-20T21:14:56-05:00)

The next run installed all the Android tools.
Both Windows architectures passed all 1,626 enabled tests with two skipped,
including successful runs of both restore cases.
Both Linux architectures uploaded their glibc archives.
The macOS executable passed the revised license checks.
Codex stopped this run after the following failures prevented publication.

- Rust emitted `E0463` for `core` on `aarch64-linux-android` after the installer added both Android targets.
  The Android Pants tasks passed `RUSTUP_HOME` and dropped `RUSTUP_TOOLCHAIN`.
  Codex reproduced `E0463` for `std` by running the same native task with a disposable Rust library.
  The default nightly compiler had only the Linux target.
  With `446568b2b53` the task selected the nightly from the lockfile and produced both Android libraries.
  Codex checked the architectures with `file`.
- The macOS packaging action reported `spawn pants ENOENT`.
  Only Linux received Pants from the shared setup action.
  Codex updated the action in `91a4f6c18bc` to use the locked Apple silicon binary.
  The action selected the matching lock entries on Linux x64,
  Linux ARM64 and macOS ARM64 in a local check.
  The macOS checksum command accepted the downloaded ARM64 executable and rejected an altered digest.

Codex confirmed the release was absent and started [a new production run][platforms-0121] on `c8bbdfd0d7e`.
No owner assessment of these changes is recorded.

[platforms-0121]: https://github.com/Aquaticats/Monochromatic/actions/runs/50713146799

### Published Music Player 0.1.21 (2026-12-20T21:54:09-05:00)

The [production workflow][platforms-0121] published [0.1.21][release-0121] from `c8bbdfd0d7e`.
All nine required jobs passed.
The Android recovery job skipped.
Each Windows test run passed 1,626 tests and each Alpine run passed 1,681,
with two skipped in each run.
The restore cases passed on every test runner.
On macOS `hdiutil` verified the disk image and the mounted player reported `0.1.21`.

Codex verified the tag and all 13 downloads against the signed release and the workflow attestations,
including the source commit and run attempt.
All 12 file entries in `SHA256SUMS` matched.
The four Linux archives carried the desktop notices,
and the Linux x64 binary printed them byte for byte.
Both APKs passed certificate,
version code 121,
ABI,
alignment and embedded notice checks.

Codex updated the Pixel 6 in place.
The installed APK matched the public ARM64 download.
The original installation date and audio and notification permissions remained intact.
The app opened paused with the shared index and encrypted cache active.
The visible window contained Search,
Settings and playback controls.

Codex replaced the desktop executable and closed the existing window through KDE.
The process started with `gtk-launch` exited before the window check.
Starting the same desktop entry with `kioclient exec` left one KDE window.
Its process matched the public Linux x64 executable.
The player reported the saved nonzero position and text sizes,
paused playback and an active cache.
Codex did not start playback on either device.
No owner assessment of the installed version is recorded.

### Changelog in release notes (2026-12-20T22:17:49-05:00)

The owner said "Changelog doesn't belong in README" and "A,
and make releases carry changelog somehow."
Codex implemented the accepted checklist change in `bbe6ee5d509`.
Pi updated the feature and library descriptions.
Codex checked the package documentation,
moved version history out of the READMEs and followed the updated download link signed out.
All 109 images loaded.
The gallery keeps its existing images of the normal player states.
It has no capture of the new key store warnings.

Codex added the [0.1.21 changelog](../../package/music-player/changelog/0.1.21.md) to the published release body.
The public page showed the changes before Downloads.
The tag,
publication time and all asset IDs and digests were unchanged.
The workflow change in `397e1248dfa` applies to future releases.
Codex ran its detection and release notes steps in a disposable workspace.
Missing and blank entries stopped production,
a populated entry passed and a dry run could omit it.
With the published archives the resulting text matched the original body plus the entry.
The automatic insertion has yet to run on a new production version.

[release-0121]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.1.21

### Published Music Player 0.2.0 (2026-12-26T08:58:43-05:00)

The [production workflow][platforms-0200] published [0.2.0][release-0200] from `f160018bb95`.
This is **written by Claude**:
the coordinating Claude session started the run,
checked the files and wrote this record.

Every build and test job passed.
The run took 40 minutes for Windows x64,
50 for Linux x64 on a slow runner,
41 for Linux ARM64 and 5 for the Mac file,
which a Namespace machine built.

The job `verify-published` failed in that run before it checked anything,
because the runner's own node cannot read the check's programs.
The same job,
with the pinned node and a shorter folder for Flatpak's sockets,
passed against the public release later that morning
([its run][verify-0200]):

- all 17 public files carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.0`;
- the Flatpak installs from the player's own repository with the README's command,
  says 0.2.0,
  trusts the signing key that both description files name,
  and shows its song list on a headless screen;
- the help page,
  the READMEs and the changelog answer at the tag.

The published ARM64 file was put on the owner's phone,
a Pixel 6,
at 2026-12-26T17:58:41-05:00;
0.2.1-alpha.2 replaced it at 18:04.
The coordinating Claude session installed it over the 0.1.21 there with `adb install -r`:
the digest was the published one,
the phone took the certificate and says 0.2.0 with the code 20099,
the place in the song was still there,
the song played on at its normal speed with the sound turned down,
and nothing crashed.

Nobody has installed the released files on a Mac or a Windows computer yet.
No owner assessment of the published version is recorded.

[platforms-0200]: https://github.com/Aquaticats/Monochromatic/actions/runs/51951776237
[release-0200]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.0
[verify-0200]: https://github.com/Aquaticats/Monochromatic/actions/runs/51962150942

### Published Music Player 0.2.1-alpha.1 (2026-12-26T10:24:22-05:00)

The first alpha of the player,
[0.2.1-alpha.1][release-021a1],
came out by the push of its version (`a033c35d17d`,
[run][platforms-021a1]).
This is **written by Claude**:
the coordinating Claude session started it under the owner's standing permission for alphas,
checked the files and wrote this record.

The run took 33 minutes from the push to the page.
It left out the tests,
the Android checks,
the speed check and the upload to the Flatpak repository,
as an alpha does.
The slowest build was Linux ARM64 with 29 minutes;
the Mac file took 3.

An alpha has no `verify-published`,
so the files were checked by hand:

- all 17 carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.1-alpha.1`;
- the Android file has the certificate of 0.2.0 and the code 20101,
  above its 20099,
  so Android takes it as an update;
- the page is marked as a pre-release and shows the changelog.

The Flatpak file installs and starts on a rented Ubuntu machine.
`flatpak update` keeps the alpha and ends with an error there,
"Update is older than current version",
because the player's repository still serves 0.2.0.

[platforms-021a1]: https://github.com/Aquaticats/Monochromatic/actions/runs/51963880980
[release-021a1]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.1

### Published Music Player 0.2.1-alpha.2 (2026-12-26T15:49:43-05:00)

[0.2.1-alpha.2][release-021a2] came out by the merge of its version (`82226990491`,
[run][platforms-021a2]),
32 minutes after the push.
This is **written by Claude**:
the coordinating Claude session started it under the owner's standing permission for alphas,
checked the files and wrote this record.

Before the merge the whole Android check passed on the commit of the version,
with the desktop app's last change in it.
The files were checked by hand:

- all 17 carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.1-alpha.2`;
- the Android file has the certificate of 0.2.0 and the code 20102;
- the page is marked as a pre-release and shows the changelog,
  and the READMEs,
  the changelog and the help page answer at the tag.

It is on the owner's phone and computer since 2026-12-26T18:04-05:00
([D187](../../package/music-player/design/decisions.md)),
installed by the coordinating Claude session:

- on the phone over 0.2.0,
  where the place in the song was still there,
  the song played on with the sound turned down and nothing crashed;
- on the computer over 0.1.21 by the steps of `INSTALL.txt`,
  where the installed program says its version and equals the published one byte for byte.
  Its window was not opened,
  because the owner's 0.1.21 was still running.

The step `cp bin/music-player ~/.local/bin/` of `INSTALL.txt` fails with "Text file busy" while the player runs.
From the next release on it is `cp -f`,
which replaces the file.

The Flatpak file was not tried again:
its packaging and the release workflow are those of the first alpha.

[platforms-021a2]: https://github.com/Aquaticats/Monochromatic/actions/runs/52002992157
[release-021a2]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.2

### Published Music Player 0.2.1-alpha.3 (2026-12-26T19:12:44-05:00)

[0.2.1-alpha.3][release-021a3] came out by the merge of its version (`1be360180f6`,
[run][platforms-021a3]),
33 minutes after the push.
This is **written by Claude**:
the coordinating Claude session started it under the owner's standing permission for alphas,
checked the files and wrote this record.

It mends what the owner saw in 0.2.1-alpha.2:
the bar on the taskbar button jumped between the song and the measuring
([why](../troubleshooting/plasma-shows-a-jobs-progress-on-the-apps-taskbar-button.md)).
Before the merge the whole desktop check passed on a rented machine except five tests of the notification package,
which need KDE's `kreadconfig6`;
on the owner's computer,
which has it,
all of that package's tests passed.
The files were checked by hand:

- all 17 carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.1-alpha.3`;
- the Android file has the certificate of 0.2.1-alpha.2 and the code 20103;
- the page is marked as a pre-release and shows the changelog,
  and the READMEs and the changelog answer at the tag.

It is on the owner's phone and computer since 2026-12-26T19:14-05:00
([D187](../../package/music-player/design/decisions.md)),
installed by the coordinating Claude session:

- on the phone over 0.2.1-alpha.2,
  where a song played on from its place with the sound turned down and nothing crashed;
- on the computer over 0.2.1-alpha.2 by the steps of `INSTALL.txt`,
  while the player ran:
  the installed program says its version and equals the published one byte for byte.
  The running player stays 0.2.1-alpha.2 until the owner quits it and starts it again,
  so the bar was not yet seen with this version.

The Flatpak file was not tried again:
its packaging and the release workflow are those of the first alpha.

[platforms-021a3]: https://github.com/Aquaticats/Monochromatic/actions/runs/52026284357
[release-021a3]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.3

### Published Music Player 0.2.1-alpha.4 (2026-12-27T02:10:16-05:00)

[0.2.1-alpha.4][release-021a4] came out by the merge of its version (`d0683413d8f`,
[run][platforms-021a4]),
36 minutes after the push.
This is **written by Claude**:
the coordinating Claude session started it under the owner's standing permission for alphas,
checked the files and wrote this record.

It brings the larger File details of both apps ([D188](../../package/music-player/design/decisions.md))
and the song selected in the file manager ([D189](../../package/music-player/design/decisions.md)).

Before the merge the whole desktop and the whole Android check passed on rented machines,
and the tests on Windows and the Mac at GitHub and Namespace
([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52060451954)).
After those runs only comments,
the place of two tests and the width of short values in the Android dialog changed;
the Android check ran again after the last of these.
While the files were built,
the version was used on a rented Linux machine,
by hand and by the checks of `package/music-player/desktop-e2e`.
Eight of these were red.
The same checks on the published 0.2.1-alpha.3 showed six of them red as well,
and in the other two the app was right and the check read its list too early,
so the release went on.
What was left was tried on the published file:
the trash and both ways to take a song back,
a song with a comma,
a number sign and Japanese letters in the file manager,
closing File details,
and a quit and start in the middle of a song.
Everything worked ([record](../audit/music-player-0.2.1-alpha.4-desktop-used-like-a-person.md)).

The files were checked by hand:

- all 17 carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.1-alpha.4`;
- the Android file has the certificate of 0.2.1-alpha.3 and the code 20104;
- the page is marked as a pre-release and shows the changelog,
  and the READMEs and the changelog answer at the tag.

It is on the owner's computer since 2026-12-27T02:11-05:00
([D187](../../package/music-player/design/decisions.md)),
installed by the coordinating Claude session over 0.2.1-alpha.3 by the steps of `INSTALL.txt` while the player ran:
the installed program says its version and equals the published one byte for byte.
It is on the owner's phone since 2026-12-27T04:06-05:00,
installed over the version there by a script of the same session,
which waited for the phone to be plugged in:
the phone says 0.2.1-alpha.4 with the code 20104,
the app came back with its song and place,
played and paused,
and the crash log has no line of it.
That script played it loudly at night,
because Android had ignored the command that sets the volume;
step 9 of "Cut a release" says what is read back since then.

The Flatpak file was not tried again:
its packaging and the release workflow are those of the first alpha.

[platforms-021a4]: https://github.com/Aquaticats/Monochromatic/actions/runs/52069580652
[release-021a4]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.4

### Published Music Player 0.2.1-alpha.5 (2026-12-27T09:26:41-05:00)

[0.2.1-alpha.5][release-021a5] came out of `6f1ffbdd69c` ([run][platforms-021a5]),
33 minutes after its dispatch.
This is **written by Claude**:
the coordinating Claude session started it under the owner's standing permission for alphas,
checked the files and wrote this record.

The merge of the version (`a713cd033ab`) had started a [first run][stopped-021a5] at 08:30.
The session stopped it during its first job:
a late report from the emulator said that the arrow keys could not leave 0% of the new volume slider on Android,
and by then the same held for 100%.
An unchanged version starts no run by itself,
so the mended one was dispatched once from `main`.

It brings WebM and Matroska files in both apps and the installed FFmpeg for files Symphonia refuses
([D190](../../package/music-player/design/decisions.md)),
the song after a hard stop ([D192](../../package/music-player/design/decisions.md)),
how films are offered and told ([D193](../../package/music-player/design/decisions.md))
and the volume slider in Settings ([D194](../../package/music-player/design/decisions.md)).

Before the merge these passed:

- a dry run of the whole release with every platform
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52103159657));
- the tests on Windows and the Mac
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52103162550));
- the whole Linux check and the whole Android check on rented machines;
  after the last whole Android check only the keys of the slider and two comments changed,
  and the slider's own tests,
  Android lint and the style check ran again on that state;
- the checks of `package/music-player/desktop-e2e` on the running desktop app.

Both apps were used by hand while they were built,
the Android app on an emulator:
[WebM and FFmpeg on the desktop](../audit/music-player-webm-and-ffmpeg-on-the-desktop-used-like-a-person.md),
[WebM on Android](../audit/music-player-webm-on-the-android-emulator-used-like-a-person.md)
and [the sound of the desktop slider](../audit/music-player-the-sound-of-the-desktop-volume-slider.md).
The steps a screen reader makes on the Android slider were not tried there,
only in the unit tests.

The files were checked by hand:

- all 17 carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.1-alpha.5`;
- the Android file has the certificate of 0.2.1-alpha.4 and the code 20105;
- the page is marked as a pre-release and shows the changelog,
  and the READMEs and the changelog answer at the tag.

It is on the owner's computer since 2026-12-27T09:27-05:00
([D187](../../package/music-player/design/decisions.md)),
installed by the coordinating Claude session over 0.2.1-alpha.4 by the steps of `INSTALL.txt` while the player ran:
the installed program says its version and equals the published one byte for byte.
The owner's phone was plugged in that night,
and a script of the same session installed the published file there over the version before at 2026-12-27T23:50-05:00:
the phone names 0.2.1-alpha.5 and the code 20105,
the first installation keeps its date,
the volume read 0 before the app started and again right before it played,
a song played and paused,
and the crash log is empty.

The Flatpak file was not tried by hand;
its job ran the desktop tests on the Flatpak runtime,
installed the file and opened its window.

[platforms-021a5]: https://github.com/Aquaticats/Monochromatic/actions/runs/52118643123
[release-021a5]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.5
[stopped-021a5]: https://github.com/Aquaticats/Monochromatic/actions/runs/52115884270

### Published Music Player 0.2.1-alpha.6 (2026-12-28T00:39:36-05:00)

[0.2.1-alpha.6][release-021a6] came out by the merge of its version (`8c85989661d`,
[run][platforms-021a6]),
33 minutes after that merge.
This is **written by Claude**:
the coordinating Claude session started it under the owner's standing permission for alphas,
checked the files and wrote this record.

It is the first version with Symphonia from our own fork
([D195](../../package/music-player/design/decisions.md)):
songs end where their files say,
more files play without FFmpeg,
and every level is measured once more
([D196](../../package/music-player/design/decisions.md)).

Before the merge these passed on the state it brought:

- the whole Linux check and the tests of the Android engine on rented machines;
- the tests on Windows and the Mac
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52226644642)),
  before the last mend of the fork came in,
  which the fork's own tests cover on Windows and Linux but not on a Mac,
  because GitHub had none free;
- the repository's own checks
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52226318953)),
  whose only finding was in two sentences of documents and mended.

The checks of `package/music-player/desktop-e2e` ran on the same state while the release was built,
and passed after one of them got a file that the fork still refuses.

The files were checked by hand:

- all 17 carry an attestation,
  and the 16 that `SHA256SUMS` lists match it;
- the Linux x64 program says `music-player 0.2.1-alpha.6`;
- the Android file has the certificate of 0.2.1-alpha.5 and the code 20106;
- the page is marked as a pre-release and shows the changelog,
  and the READMEs and the changelog answer at the tag.

It is on the owner's computer and phone since 2026-12-28T00:41-05:00
([D187](../../package/music-player/design/decisions.md)),
installed by the coordinating Claude session over 0.2.1-alpha.5.
The player on the computer ran meanwhile and stays the older one until the owner quits it and starts it again.
On the phone the volume read 0 before the app started and again right before it played;
a song played and paused,
and the crash log is empty.

The changelog says that songs end exactly where their files say.
That is not yet so for WebM files that state no durations:
they end up to 11 milliseconds late,
found by comparing the owner's library with FFmpeg while this version was built.

The Flatpak file was not tried by hand;
its job ran the desktop tests on the Flatpak runtime,
installed the file and opened its window.

[platforms-021a6]: https://github.com/Aquaticats/Monochromatic/actions/runs/52229014022
[release-021a6]: https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.6

## Limits of platform testing

The checks include desktop playback on Linux x86_64 and Android rendering on an emulator.
CI starts the Windows and macOS programs and the Linux arm64 build with `--version`.
All three Windows jobs run the automated tests,
under MSVC on x64 and arm64 and under GNU on x64.
Each Windows job also builds its setup file,
installs it silently,
starts the installed program once,
removes it and checks the Start menu shortcut,
the registry entries and that the settings and cache stay.
That setup smoke test does not click through the installer's window,
SmartScreen or the Start menu,
Open with and Default apps dialogs.
The macOS job runs the desktop tests and verifies the disk image.
These checks leave interactive playback on those platforms unverified.
The Alpine builds are started with `--version` in an Alpine container in the release run;
the Alpine checks in `.github/workflows/music-player-release.yml` run the unit tests and a
headless window and sound check in Alpine containers on both architectures,
on debug builds and not on the released files,
and the release waits on it.
No real Alpine machine has run them.
The Flatpak's job builds the file,
runs the desktop tests on the Flatpak runtime,
installs the single file in a throwaway installation with the runtime from Flathub and opens its window on a compositor
without a screen,
on a GitHub runner.
It proves neither sound nor a graphics card nor the desktop's portals,
notifications or keyring,
and nothing about a real desktop or another distribution than Ubuntu 24.04.
It was used once by hand in GNOME and Plasma sessions on Fedora 43 guests
([record](../audit/music-player-desktop-as-a-flatpak-in-gnome-and-plasma-on-wayland-2026-12-24.md)).
On the owner's Pixel 6,
0.1.13 was installed during the targetSdk 37 check on 2026-12-02.
A debug build at targetSdk 37 was installed alongside it on 2026-12-03.
The [large-text report](../troubleshooting/music-player-android-deck-heading-at-large-text.md)
also records use of 0.1.16 on that phone.
The installed 0.1.20 comparison covers playback headings on that phone and on Linux x64.
