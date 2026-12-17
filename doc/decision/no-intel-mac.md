# No Intel Macs

## Status

Accepted.
The repository owner asked on 2026-12-17 to ban Apple x86 and x64 entirely from this repository.

## Decision

Apple platforms are arm64 only here,
on Macs and in iOS simulators alike.
The repository builds no binary for an Intel Mac,
releases none,
installs no dependency made for one,
uses no Intel Mac runner,
and gives no instructions for building on one.

Linux and Windows on x64 are unaffected.

## What changed

- `forbidden-strings` and `monochromatic-lint` releases no longer carry an `x86_64-apple-darwin` archive.
  Releases published before the ban keep theirs,
  because GitHub releases here are immutable.
- `.github/actions/task-cli-setup` stops with its unsupported-runner error on an Intel Mac runner.
- `@monochromatic-dev/electron-infra-core` has no `darwin-x64` target,
  and its `DistributionTarget` type cannot express one.
- An `overrides` entry in `pnpm-workspace.yaml` removes every optional dependency whose name holds `darwin-x64`,
  so `pnpm-lock.yaml` records no Intel Mac package.
- The music player,
  which already shipped for Apple silicon only
  ([music player releases](music-player-releases.md)),
  no longer tells Intel Mac users to build from source.

## Why the dependency ban is an override

`supportedArchitectures` in `pnpm-workspace.yaml` lists operating systems and processors separately,
and pnpm installs every combination.
Linux needs `x64` and macOS needs `darwin`,
so that setting cannot leave out the pair.

`ignoredOptionalDependencies` does the same job,
but pnpm 12 warns that pnpm 13 will stop reading it and names
[`overrides` with `:optional`][pnpm-overrides] as the replacement.

## What keeps it out

`package/monorepo-task/core-exec/src/no-intel-mac-target.unit.test.ts` fails when a workflow or composite action names an
Intel Mac target or runner,
and when `pnpm-lock.yaml` records a package that installs on Intel Macs alone.
The second case is how a new dependency whose name does not hold `darwin-x64` shows itself:
add its name to the override.

A `forbidden-strings` rule was not used.
That scanner cannot exempt a path,
so it would also refuse past audits,
test fixtures that hold other projects' release file names,
and the music player tests that prove `macos-x64` is refused.

## What the ban leaves alone

- Records of past runs,
  audits and vet reports keep the Intel Mac facts they measured.
- `chromapm` tests keep Intel Mac file names from other projects' releases,
  because they prove such a file is not picked by mistake.
- `cargo-shadow` and `chromapm` keep rustup's own list of target names,
  which they need to read any toolchain name.
- Published Rust crates do not refuse to compile on an Intel Mac,
  though nothing here builds or tests them there.
  The repository owner chose this on 2026-12-17 over a refusal in the command-line programs or in every crate:
  a refusal would stop `cargo install` on Intel Macs,
  and in a library it would also break other people's projects.

[pnpm-overrides]: https://pnpm.io/settings/dependency-resolution#dependency-type-selectors
