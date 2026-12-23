# Choosing Linux archives for the supported glibc

## Release selection checked at 2026-12-21T12:32:08-05:00

Codex reproduced [issue 7147][issue] in the nextest controls at `2457a5c3c8c`.
The [owner's glibc decision][decision] sets 2.39 as the minimum supported host.
The old chooser refused the plain and glibc 2.36 GNU archives as equally good.
One pattern ending in `-gnu.tgz` also loses musl and Apple arm64.
Keeping the existing tool plans and comparing the versioned files solves both problems.

Codex implemented the choice in `9b89e6452fa` and `bca236c01b0`.
The [chooser][chooser] checks the stated requirement against the repository baseline,
even on the development machine where `getconf GNU_LIBC_VERSION` printed `glibc 2.44`.
The checks cover numeric ordering,
the exact limit,
a newer version,
malformed requirements,
explicit filters,
other architectures and a tie between different programs.
The full `//package/chromapm/cli:test` run passed 1,576 tests and skipped eight.
The package's `lint.clippy` target passed.

With a disposable copy of the plan and lock,
`chromapm update cargo-binstall` resolved the real [1.31.0 release][upstream].
It selected the glibc 2.36 file for both GNU targets and kept both musl files and the Apple arm64 archive.
Codex checked the GNU downloads against the candidate lock.
For both files `readelf --version-info` showed `GLIBC_2.34` and `GLIBC_ABI_DT_RELR`.
Looking at numeric symbols alone would miss the latter requirement.
In a networkless Ubuntu 24.04 container reporting glibc 2.39,
the x86_64 binary printed `1.31.0` for `cargo-binstall -V` and displayed its help.
The ARM64 file was inspected but was not executed locally.

Codex checked the [release workflow][workflow].
All 22 GNU target entries in `cargo-publish.yml` used Ubuntu 24.04 runners.
The [IDE workflow][ide] set `GLIBC_FLOOR` to `2.39`.
Codex verified the attestation of the x86_64 GNU artifact from the [publish run][publish]
against its source commit `d61be559ce6`.
Its newest numeric glibc symbol was 2.39.
The extracted program printed `chromapm 0.3.0-alpha.12` and its update help on Ubuntu 24.04.
This check covers the named binaries and release configuration.
It does not certify all third-party downloads,
particularly those with no declared requirement in the name.
No separate owner review of the implementation is recorded.

[issue]: https://github.com/Aquaticats/Monochromatic/issues/7147
[decision]: ../../../../doc/decision/container-base-distro.md#repository-glibc-minimum-decided-at-2026-12-21t121512-0500
[chooser]: ../src/toolchain/update_github_assets/glibc_variants.rs
[upstream]: https://github.com/cargo-bins/cargo-binstall/releases/tag/v1.31.0
[workflow]: ../../../../.github/workflows/cargo-publish.yml
[ide]: ../../../../.github/workflows/ide-release.yml
[publish]: https://github.com/Aquaticats/Monochromatic/actions/runs/50857590777

## Installed commands checked at 2026-12-21T12:37:42-05:00

Codex compared the published x86_64 GNU archive byte for byte with the attested CI download.
It passed the release checksum and provenance checks.
The checkout update in `3e8edec4742` installed `chromapm 0.3.0-alpha.12`.
The global command follows the same installation through `current/chromapm`.
The released chooser updated `cargo-binstall` to `1.31.0` in both scopes,
with `0d891b00183` recording the checkout change.
Each update preserved every other tool row.
Each frozen install replaced one tool.
The checkout and global listings reported 70 and 60 tools in sync respectively.

The two managed `cargo-binstall` executables matched the tested x86_64 download byte for byte.
Both printed `1.31.0` with `-V`.
With each managed directory first on `PATH`,
`cargo binstall -V` also printed `1.31.0`.
[Chromapm's child environment][env] uses the [scope's own directories][path] first.
The inherited shell finds a separate Cargo installation of `1.27.0` in `~/.cargo/bin` first.
The [manager policy][policy] leaves that program and shell order under the user's control.
Codex closed [issue 7147][delivered].
No other installation was requested.

[env]: ../src/toolchain/runner/the_environment_a_program_gets.rs
[path]: ../src/toolchain/layout/manager_homes.rs
[policy]: ../../../../doc/decision/chromapm-adoption.md
[delivered]: https://github.com/Aquaticats/Monochromatic/issues/7147#issuecomment-7920996480
