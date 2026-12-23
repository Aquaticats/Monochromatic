# Windows dev tools layer measurements

Measured on 2026-12-23 while other guests and agents ran on the host.
The host was not idle;
the numbers are as observed.

## Bake the Server Core layer

The bake ran in a scratch home with `template-windows.qcow2` as the plain base
(7,471,824,896 bytes).
The layer recipe digest was `f400596034b43293e356a74db359b736`.
The finished standalone template was
`template-windows-dev-tools-f400596034b43293e356a74db359b736-2026-12-23T06-27-10.214Z.qcow2`,
14,694,678,528 bytes,
7,222,853,632 bytes more than the plain template.

- Host wall time:
  443 seconds,
  from 06:27:10 to 06:34:31 UTC.
- Overlay creation:
  1.2 seconds.
- VM boot and guest agent ready:
  19.5 seconds.
- Install script:
  284 seconds,
  06:27:31 to 06:32:15 UTC.
- Clean shutdown wait:
  66 seconds.
- Conversion to standalone template:
  65 seconds.
- Longest install steps:
  Git 114.7 seconds,
  Rust 64.7 seconds,
  MinGW-w64 55.7 seconds.
  The VC runtime step printed a distorted time because
  the fresh guest clock stepped about five hours once Windows time synced;
  the remaining install time after the other steps is about 27 seconds.
- Other steps:
  PowerShell 7 12.1 seconds,
  Node 6.1 seconds,
  pnpm 2.5 seconds,
  cargo-nextest 1.6 seconds.

The visible install log kept in scratch `keep/windows-bake-2.log` shows the
step markers and tool `--version` output.

## Bake the Desktop Experience layer

The bake ran over the newest plain desktop template
(12,090,736,640 bytes).
The layer recipe digest was `e061ceacc28a9d491f1054b992814984`.
The finished standalone template was
`template-windows-desktop-dev-tools-e061ceacc28a9d491f1054b992814984-2026-12-23T06-46-47.442Z.qcow2`,
17,352,753,152 bytes,
5,262,016,512 bytes more than the plain template.

- Host wall time:
  345 seconds.
- Install script:
  218 seconds.
- Conversion to standalone template:
  73 seconds.
- Shutdown wait:
  20 seconds.
- Longest install steps:
  Rust 63.7 seconds,
  MinGW-w64 50.8 seconds,
  Git 48.7 seconds.
- Other steps:
  PowerShell 7 9.3 seconds,
  Node 7.6 seconds,
  pnpm 5.9 seconds,
  cargo-nextest 1.4 seconds.

The visible install log is in scratch `keep/windows-desktop-bake.log`.

## Guest verification

The Server Core baked template booted a real Windows guest through
`mvm --backend libvirt run --image windows`.

- The marker at `C:\mvm-dev-tools\manifest` listed the digest and every
  release:
  Rust `nightly-2026-12-22`,
  components `clippy rust-src llvm-tools rustc-dev rustfmt`,
  rustup 1.29.3,
  cargo-nextest 0.9.154,
  node 26.15.1,
  pnpm 12.30.1,
  git 2.56.1.windows.2,
  PowerShell 7.7.1,
  Mingw-w64 gcc-16.2.0-llvm-23.1.3-mingw-w64ucrt-14.0.0-r3,
  VC++ redistributable 14.44.35211 and `msvc=none`.
- The machine `Path` held all ten tool folders,
  and `LongPathsEnabled` was 1 while Git's system `core.longpaths` was true.
- Every tool printed its version:
  `rustc 1.103.0-nightly (bd0fb336e 2026-12-21)`,
  `cargo 1.103.0-nightly (27b02cce6 2026-12-18)`,
  cargo-nextest 0.9.154,
  node v26.15.1,
  pnpm 12.30.1,
  git 2.56.1.windows.2,
  GNU bash 5.3.20,
  PowerShell 7.7.1,
  gcc 16.2.0 and GNU ld 2.47.20260726.
- `cl.exe` was absent,
  as recorded by `msvc=none`.
- `cargo build --target x86_64-pc-windows-gnu` built a small crate,
  its binary ran and printed `hello from windows-gnu`,
  and `cargo nextest run --target x86_64-pc-windows-gnu` ran one test and passed.
- The Desktop Experience baked template also booted,
  showed the same marker and
  machine `Path` entries,
  had the `user` account enabled,
  and printed every
  tool version above.

## Time from `mvm run` to the first command

A small `Write-Output` command was run through
`mvm --backend libvirt run --image <image>` twice in alternating order,
while other guests ran on the host.
The time is from starting the CLI to the marker line arriving on stdout.

- Round 1:
  `windows-plain` 37.0 seconds,
  `windows` 23.7 seconds.
- Round 2:
  `windows` 17.1 seconds,
  `windows-plain` 15.5 seconds.

The plain and baked templates differ by no fixed amount under this host load;
both boot to the first command in the same tens of seconds.

## Guard checks

Each new guard test was shown failing when its guard was removed,
one at a
time,
with the source restored afterward.
The failure logs are in scratch `keep/guard-*.log`.

- Removing `exit 0` from the marker early-exit block made the recipe test fail
  on the missing early exit.
- Removing the plain template's name and size from the recipe digest made the
  digest test fail because a different template kept the same digest.
- Removing the cached-digest branch in `ensureWindowsDevToolsTemplate` made the
  bake test fail because a second create baked a new template.
- Removing the old-template removal call made the bake test fail because the
  old digest template stayed.
- Removing the overlay cleanup before old-template removal made the bake test
  fail because the unreadable overlay kept every old template.
- Removing the failed-install throw made the failure test fail because the
  bake published a template instead of throwing.
- Removing the unchanged-digest branch in `refreshWindowsDevToolsTemplate`
  made the update test fail because update replaced the cached template.
- Removing the no-lock fallback made the bake test fail with the
  `NO_LOCK_ROOT` symbol reaching the lock reader.

## Automated checks

`pants --no-pantsd export-codegen //package/mvm/cli:lint.types
//package/mvm/cli:lint.oxlint //package/mvm/cli:test.unit` passed with zero
lint warnings and errors and all package unit tests passing,
including the new
recipe,
bake,
update and plain desktop cases.
