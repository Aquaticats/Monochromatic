# The four shadow tools ship static musl release archives

The installer became `chromapm` on 2026-12-14.
The [first release under its current name][current-installer] provides two GNU and two static Linux builds.
The older names and dispatch commands in this record describe the 2026-12-13 releases.
Its [release archive guide](../../package/chromapm/cli/README.md#the-c-library-the-linux-archive-needs) covers both Linux builds.

## Status

The project made the release choice at 2026-12-13T11:56:32+00:00.

> Ship static x86-64 and ARM64 musl archives after native rehearsal and install checks.
> Add checksums,
> attestations and lock entries.
> This adds release jobs.

The four releases and their checksums are on GitHub.
Codex verified the archives and installers and pushed the pins in `15e22bf2e2`.
This report remains unapproved.

## Decision

The four shadow tools ship a static musl archive for each of the two Linux musl targets,
beside the gnu archive each already ships for the matching architecture.
The tools are `mpm-shadow`,
`cargo-shadow`,
`pnpm-shadow` and `search-shadow`.
Each archive travels the path the gnu archives already use:
it is attested in the build job,
listed in the release's checksums file,
and attached to the one immutable GitHub release of its version.

A static link is the shape.
Each of the four tools opens no shared library,
so a static binary is what an Alpine host can run without a loader of its own,
and the build host's glibc stops being part of the contract.

## What the workflow does now

Moved 2026-12-24:
the four jobs named in this section are now entries of the one `build-binary` job,
their targets and runners listed under `githubRelease.builds` in `package/crate-release/cli/releasable-crates.json`,
and `create-release` makes each release;
the names in this record stay as they were.

- The jobs are `ss-build-binary`,
  `ms-build-binary`,
  `ps-build-binary` and `cgs-build-binary`.
- Each of them holds four matrix rows:
  the two gnu rows unchanged,
  then `x86_64-unknown-linux-musl` on `ubuntu-latest`,
  `aarch64-unknown-linux-musl` on `ubuntu-24.04-arm`,
  and both marked `needs_musl: true`.
- Each musl leg is the native machine for its own target,
  as the musl legs of `forbidden-strings` are,
  so no cross C compiler is involved.
- The musl legs install `musl-tools` before `rustup target add`,
  which is the step `forbidden-strings` already runs.
- `mpm-shadow` and `cargo-shadow` hand the musl legs two variables,
  `CC_x86_64_unknown_linux_musl=musl-gcc` and `CC_aarch64_unknown_linux_musl=musl-gcc`.
  `cc-rs` and `cmake-rs` read those names,
  so the C parts of `cargo-shadow`'s `ring` and `mpm-shadow`'s `aws-lc-sys` build against musl's libc.
  The gnu legs never read a musl-only variable.
- A new step named "Check the musl binary is statically linked" reads two things:
  `readelf --program-headers` for a program interpreter,
  and `readelf --dynamic` for a `NEEDED` entry.
  The leg fails when either is present.
  A dynamically linked binary would still pass the smoke run on an Ubuntu runner,
  so this check is what tells the two shapes apart.
- The existing smoke run and "Verify the archive" steps run unchanged on the musl legs.
  Both run the binary on its own runner,
  so a wrong architecture fails there.
- The archive name keeps `<crate>-<version>-<target>.tar.gz`,
  which `[package.metadata.binstall]`'s `pkg-url` already resolves per target.
- Each `*-create-release` job now requires four archives,
  writes all four into `<crate>-<version>-sha256sums.txt`,
  and fails on a missing one instead of leaving a permanent gap.
  The release notes say gnu and static musl.

## What a dry run leaves behind

A dry run is the rehearsal the decision asks for,
and is how `package/crate-release/cli/README.md` proves a new runner setup.
Dispatch it on the crate:

```sh
gh workflow run cargo-publish.yml --ref main -f crate=monochromatic-mpm-shadow -f dry-run=true
```

A dispatch names its crate,
so the `detect` job answers `should_publish` true for it whatever the version's state,
and all four build legs run.
The build jobs are not gated on `!inputs.dry-run`,
so a dry run produces the archives,
keeps them as the run's workflow artifacts for one day,
and publishes nothing.
The artifact names are `ss-bin-<target>` and the like.
Attestation and the release stay behind `!inputs.dry-run`,
so a rehearsal holds no attestation and no Release upload,
and the release job alone writes the checksums file.
A rehearsal is therefore inspected by downloading the run's artifacts,
and by recomputing each archive's sha256 by hand.
The checksums file and the attestation are proven by the first real run.

## Evidence this rests on

- [The musl findings of 2026-12-07][musl-findings] hold the evidence:
  all four crates on both musl targets,
  `readelf` finding the requested machines and no interpreter or needed shared library,
  each binary printing its own version,
  and the native `musl-tools` jobs named as the rehearsal to try next.
- [The Zig route and its undefined-behavior failure][zig-route] record the route not taken:
  the same crates built through `zig cc`,
  and its closing line that a release runner can use the repository's existing `musl-tools` approach
  if its rehearsal passes.
- [The compute and release choices for the wrapper and shadows][compute-choices] grant the standing permission to
  publish prebuilt component binaries on GitHub Releases,
  and to reuse verified downloads and caches.
- `package/crate-release/cli/README.md` says a dry run is the way to prove a new runner setup.

## First published archives and verification at 2026-12-13T12:59:50+00:00

The run numbers identify GitHub Actions runs in `Aquaticats/Monochromatic`.
Each pair gives the native `cargo-publish.yml` rehearsal followed by the upload.

- `pnpm-shadow` `0.1.3-alpha.10` passed runs `49109116863` and `49111159319`.
- `search-shadow` `0.2.3-alpha.12` passed runs `49109116779` and `49111372562`.
- `cargo-shadow` `0.1.5-alpha.48` passed runs `49109116839` and `49111535059`.
- `mpm-shadow` `0.2.7-alpha.47` passed runs `49110398949` and `49111686393`
  after the missing-archive advice changed.

Both native architectures built and ran the binaries,
including the C dependencies of Cargo and mpm.
Codex downloaded all 16 archives,
checked each against its checksums file and the digest GitHub returned,
and verified each build attestation against the signed release revision and the publishing workflow.
The ELF headers gave the expected machines.
The eight musl executables had neither an interpreter nor a shared library requirement.
The GNU executables had interpreters.

In an isolated x86-64 Alpine container,
the released `mpm-shadow` resolved the four real tool declarations from a local HTTPS fixture.
The fixture served the published bytes.
The generated lock had both architectures and both C libraries for each tool.
All four launchers printed the expected versions.
A second frozen install made no requests.
Missing archives caused refusal before a download.
Adding a byte to each download caused four checksum failures,
left the lock untouched and installed no executable.
Restoring the original bytes made a clean retry pass.
A linked `find` still rejected the unbounded walk and allowed the bounded one after the old version was retired.

The clean repository lock passed `mise run toolchain:lock:check` for 69 entries.
Codex compared each of the 16 URLs and hashes to the published assets,
then compared the committed file byte for byte to the clean generated lock.
An unrelated local `rumdl` change remained outside the commit.
On the x86-64 GNU workstation all four current binaries matched the published files.
The working checkout's frozen install also selected its local `rumdl` version `0.4.2`.

## Verification limits

The native ARM64 build jobs ran the executables and checked their archives.
The Alpine installer and damaged-download checks used x86-64.
No ARM64 Alpine host installation was measured.
The published versions carry alpha labels and do not publish to crates.io.

## Verify the release wait and parallel registry reads at 2026-12-13T13:44:15+00:00

Codex ran the checks,
pending owner review.
Commit `4b49524207` makes each shadow's `release:wait` task require the GNU and musl archives for both CPUs
and the checksum file.
The four tasks found the assets on the published versions with only the release run and version as inputs.
The missing-archive control and the observed full releases exercise opposite outcomes.

For `mpm-shadow 0.2.7-alpha.48`,
the release rehearsal `49115833528` and the four native builds in `49115838662` passed.
The rehearsal installer on Alpine matched all four tools to the downloaded bytes.
The release run `49116479567` made signed commit `6cb4be49b2`.
The publish run `49116567780` supplied the four archives with checksums and attestations.
Codex verified every checksum,
attestation,
target CPU and linkage.
Both musl binaries have no interpreter and no needed shared library.

The published installer passed the same Alpine check.
In an isolated HTTPS fixture the GNU and musl executables reached crates.io,
npm and PyPI concurrently.
The [host lookup checks](../troubleshooting/chromapm-runs-out-of-threads-while-resolving-a-host.md)
cover operation without a spare thread.
These checks establish overlap and the resulting lock order.
They do not estimate public service response times.

The toolchain update produced the lock in `4d439b20be`.
The committed bytes matched a separate clean update.
The workstation retained its local `rumdl 0.4.2` change.
The frozen install reported one installation,
68 unchanged and zero failures.
All four installed shadows matched the GNU release bytes and reported their selected versions.

## What does not change

The gnu archives and their named runners keep their glibc floor.
`monochromatic-nested-wayland-session` and `monochromatic-file-enforcer-cli` keep their gnu-only release.
`forbidden-strings` and `monochromatic-lint` keep their musl legs as they are.
Every other crate's jobs and the publication and attestation of `.crate` files are untouched.

## Install the published Cargo update at 2026-12-13T20:32:32+00:00

Codex checked Cargo `0.1.5-alpha.49`,
mpm `0.2.7-alpha.48`,
pnpm `0.1.3-alpha.10` and search `0.2.3-alpha.12`.
Owner review remains open.
All four Cargo jobs in run `49156402992` built and ran the binary on its own architecture.
The musl ELF headers named x86-64 and AArch64 respectively.
Neither executable had a dynamic interpreter or a shared library dependency.
The GNU downloads had interpreters.

An isolated x86-64 Alpine container used the published mpm installer.
A local HTTPS fixture served the published archives with the network disabled outside the container.
The generated lock selected the correct CPU,
C library and SHA-256 for all 16 downloads it described.
Only the four x86-64 musl archives were requested.
Each installed program matched the bytes inside its archive and every launcher printed the correct version.
The second frozen install left the lock intact and made no network request.
The ARM64 jobs verified execution and packaging.
The full offline installer check ran only on x86-64.

## Why the music player's Alpine choice does not apply

[The Alpine choice for the desktop music player][music-player-alpine] was accepted 2026-10-14.
It rejects a static binary there,
because that program loads `libfontconfig`,
`libfreetype` and `libpipewire-0.3`,
and a static program cannot `dlopen` them.
A shadow tool opens no shared library,
so that constraint does not reach these four.

[musl-findings]: ../../package/chromapm/cli/doc/the-findings-of-the-read-of-0.2.7-alpha.42-routed-and-what-a-musl-build-of-the-four-shadow-tools-would-take-2026-12-07.md
[zig-route]: ../troubleshooting/zig-cc-target-and-undefined-behavior-runtime-in-musl-shadow-builds.md
[compute-choices]: ./ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md
[music-player-alpine]: ./music-player-alpine.md
[current-installer]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.2
