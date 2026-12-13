# The four shadow tools ship static musl release archives

## Status

Accepted by the owner at 2026-12-13T11:56:00+00:00,
verbatim:

> Ship static x86-64 and ARM64 musl archives after native rehearsal and install checks.
> Add checksums,
> attestations and lock entries.
> This adds release jobs.

The build and packaging path in `.github/workflows/cargo-publish.yml` is implemented and unapproved.
This round wrote the four build jobs and their release jobs,
checked the workflow locally with a YAML parse and the repository linter's shell rules,
and ran no runner:
no musl leg of these four crates has built,
and the native rehearsal the decision asks for has not run.
The lock rows,
the package READMEs,
the CI dispatch,
the install verification and the publication belong to the owner.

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

## Open and unproven

- No runner has built `ring` or `aws-lc-sys` for a musl target through `musl-gcc`,
  and the OVHcloud probe used `zig cc`.
  Reading `aws-lc-sys` 0.48.0's build script,
  both musl targets are among those its pregenerated bindings cover when `bindgen` and `fips` are off,
  so libclang is not expected to be needed.
  That is a source read and not a build.
  A first leg either works or fails loudly at the build step,
  and `fail-fast: false` keeps the other legs' results.
- Installing these tools from the generated lock on an Alpine host is the owner's check,
  as are the lock rows that name `linux-x64-musl` and `linux-arm64-musl`.
  The lock's platform chooser already selects a distinct Linux platform for a musl loader,
  which `package/monorepo-task/core-exec/src/mpm-shadow-lock-read.ts` reads,
  so an archive whose name says musl needs no rule change.
- Each shadow build job gains two legs,
  so a run whose four crates all qualify gains eight,
  on every release and every dry run of `cargo-publish.yml`.
  No run has yet measured what they cost.

## What does not change

The gnu archives and their named runners keep their glibc floor.
`monochromatic-nested-wayland-session` and `monochromatic-file-enforcer-cli` keep their gnu-only release.
`forbidden-strings` and `monochromatic-lint` keep their musl legs as they are.
Every other crate's jobs and the publication and attestation of `.crate` files are untouched.

## Why the music player's Alpine choice does not apply

[The Alpine choice for the desktop music player][music-player-alpine] was accepted 2026-10-14.
It rejects a static binary there,
because that program loads `libfontconfig`,
`libfreetype` and `libpipewire-0.3`,
and a static program cannot `dlopen` them.
A shadow tool opens no shared library,
so that constraint does not reach these four.

[musl-findings]: ../../package/mpm-shadow/cli/doc/the-findings-of-the-read-of-0.2.7-alpha.42-routed-and-what-a-musl-build-of-the-four-shadow-tools-would-take-2026-12-07.md
[zig-route]: ../troubleshooting/zig-cc-target-and-undefined-behavior-runtime-in-musl-shadow-builds.md
[compute-choices]: ./ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md
[music-player-alpine]: ./music-player-alpine.md
