# Finalist validation: `windows-sys` 0.101.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Execution manifest

Written 2026-12-20T20:03:00-05:00 before the first guest command,
and amended at 2026-12-20T20:47:39-05:00 with the commands and endpoints the runs reached.
The manifest states every command,
write,
subprocess,
network endpoint and native boundary this run reached.

### Candidate and source pin

- Clone origin:
  `https://github.com/microsoft/windows-rs`,
  cloned on the host with
  `gh repo clone microsoft/windows-rs <scratch>/windows-rs-101-source -- --depth 1 --branch 101`.
- Revision:
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  commit date 2026-11-30T12:02:41-06:00.
- Source checksums read from the host clone and from the guest archive:
  - root `Cargo.toml` SHA-256 `e4f743e8169ea71f37855285dbabfa69b4c3a25888bfe2ff92b68c161be20d22`;
  - `crates/libs/sys/Cargo.toml` SHA-256 `af1a83e3416afea07073415873978a017971210fd58fae30efdf926c37399a20`;
  - `crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs` SHA-256
    `3452e3582a603ed910b54a0050bb54faa18e5c24f196ed6c9663028c590108cf`;
  - `crates/tests/libs/sys/Cargo.toml` SHA-256 `2033c75603fbe0c27366c96f9d4637a579bae2ff1b2746d4dbf61efe042c5f01`.
- Crates.io record for `windows-sys` `0.101.0`:
  checksum `eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c`,
  published 2026-11-30T18:04:42Z,
  licence `MIT OR Apache-2.0`.
  The guest `C:\validate\standin\Cargo.lock` records the same checksum,
  and `windows-link` `0.101.0` checksum `f4e57b2aae53a240c62b65069a63eaf8d5fa747f5d0d8e670c5210a98847bce4`.
- Workspace source for the upstream checks:
  the tag `101` archive from `https://github.com/microsoft/windows-rs/archive/refs/tags/101.tar.gz`,
  extracted inside the guest under `C:\validate\windows-rs`.
  The four file checksums listed above matched before any check ran.
- Direct dependency of `windows-sys` `0.101.0`:
  `windows-link` `0.101.0` from the workspace path `crates/libs/link`.
  No build script exists in `windows-sys`,
  `windows-link` or `test_sys`.

### Files inspected to establish the command tree

- Root `Cargo.toml` at tag `101`:
  workspace members and dependency table.
- `crates/libs/sys/Cargo.toml`:
  package manifest,
  `[lib] test = false` and `doctest = false`,
  one dependency `windows-link`,
  feature list including `Win32_System_JobObjects = ["Win32_System"]`.
- `crates/libs/sys/src/lib.rs` and `crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs`:
  generated declarations,
  types and constants.
- `crates/libs/link/Cargo.toml` and `crates/libs/link/src/lib.rs`:
  `windows-link` manifest and link macro.
- `crates/tests/libs/sys/Cargo.toml`,
  `crates/tests/libs/sys/src/lib.rs` and `crates/tests/libs/sys/tests/*.rs`:
  all seven integration test files of `test_sys`.
- `.github/workflows/*.yml`:
  every workflow file read for the upstream CI inventory.

### Guest image, environment and ceilings

- Guest image:
  `mvm --backend libvirt create --image windows` from the cached `template-windows.qcow2` with SHA-256
  `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`.
- Guest name:
  `jobobject-windows-sys-validate-1`,
  with `--vcpus 2` and `--memory 6`.
- Guest operating system:
  Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0,
  2 logical processors and 6 GiB of memory reported inside the guest.
- Guest tools installed by the run:
  PowerShell `7.7.1` with PSReadLine `2.4.5` and .NET `11.0.1`;
  Git `2.56.1.windows.2`;
  Rust stable `1.100.1`,
  nightly `1.103.0-nightly`,
  and `1.85.1` for the MSRV check;
  Visual Studio Build Tools 2024 with MSVC `14.44.35207` and Windows SDK `10.0.26100.0`;
  `vc_redist.x64.exe`.
- Host boundaries:
  guest creation,
  execution,
  guest file push and guest destruction run through `mvm` under
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt`.
  Commands run in `systemd-run --user --scope --slice=agent-work.slice` with `--expand-environment=no`,
  `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`.
  Scratch is under `${HOME}/temp/agent/validate-windows-job-object-windows-sys-1-scratch`.
- Guest working folder:
  `C:\validate`,
  containing `downloads`,
  `standin`,
  `repo`,
  `windows-rs`,
  `pwsh`,
  `git`,
  `logs`,
  `final-close`,
  `final-exit` and `final-kill`.
- Ceilings:
  guest create scope 600 s;
  guest setup build-tools 2400 s;
  upstream checks 3600 s;
  MSRV check 1800 s;
  consumer controller 300 s or 600 s;
  each guest download or setup command at most 30 minutes;
  each process wait in the consumer harness 10 s.
- Credential,
  home and repository policy:
  no host credentials,
  no host home-directory mount in the guest,
  no repository mount in the guest,
  no credentials sent;
  the guest shared folder was the only transfer route into the guest.

### Exact commands run

Host commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/windows-sys.md
gh repo clone microsoft/windows-rs <scratch>/windows-rs-101-source -- --depth 1 --branch 101
./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 jobobject-windows-sys-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt push jobobject-windows-sys-validate-1 <scratch>/guest-files/<file> /<file>
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec jobobject-windows-sys-validate-1 -- '<guest command>'
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-windows-sys-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt list
sha256sum /home/user/.cache/mvm/images/template-windows.qcow2
```

Guest setup commands:

- `setup-base.ps1` copied the four harness files,
  downloaded `PowerShell-7.7.1-win-x64.zip` from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  verified SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  extracted to `C:\pwsh`,
  and printed `7.7.1`.
- `setup-git.ps1` downloaded `PortableGit-2.56.1.2-64-bit.7z.exe` from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/PortableGit-2.56.1.2-64-bit.7z.exe`,
  computed SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`,
  extracted to `C:\git`,
  and printed `git version 2.56.1.windows.2`.
- `setup-source.ps1` downloaded the tag `101` archive,
  extracted it to `C:\validate\windows-rs`,
  and verified the four source checksums listed under `Candidate and source pin`.
- `setup-rust.ps1` downloaded `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe`
  and its `.sha256`,
  verified SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  and installed stable `x86_64-pc-windows-msvc` into the guest profile.
- `setup-buildtools.ps1` downloaded `https://aka.ms/vs/17/release/vs_BuildTools.exe` and
  `https://aka.ms/vs/17/release/vc_redist.x64.exe`,
  computed installer SHA-256 `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`,
  installed the `Microsoft.VisualStudio.Workload.VCTools` workload with recommended components and `vc_redist`,
  both with exit 0,
  and found `link.exe` under MSVC `14.44.35207`.
- `setup-repo.ps1` created `C:\validate\submodule` and `C:\validate\repo`,
  made 3000 modified files,
  added a submodule and left it dirty,
  and printed `repo_status_lines=3001`.
- `rustup component add --toolchain stable-x86_64-pc-windows-msvc clippy rustfmt`,
  `rustup toolchain install nightly`,
  `rustup component add --toolchain nightly clippy rustfmt`,
  and `rustup toolchain install 1.85 --profile minimal` installed the remaining toolchains and components,
  each with exit 0.

Guest upstream checks:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/windows-sys.md
cargo test -p test_sys --target x86_64-pc-windows-msvc
cargo test -p windows-sys --target x86_64-pc-windows-msvc
cargo check -p windows-sys --target x86_64-pc-windows-msvc --no-default-features
cargo check -p windows-sys --target x86_64-pc-windows-msvc --all-features
cargo +nightly clippy -p windows-sys -p test_sys --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo doc --no-deps -p windows-sys --target x86_64-pc-windows-msvc
cargo tree -p test_sys --target x86_64-pc-windows-msvc --edges normal,dev
cargo +stable check -p test_no_std --target x86_64-pc-windows-msvc
cargo +1.85 check -p windows-sys --all-features --target x86_64-pc-windows-msvc
cargo +stable fmt --all -- --check
cargo +stable fmt -p windows-sys -p test_sys -p windows-link -- --check
```

`RUSTFLAGS=-D warnings` accompanied the `cargo test` and `cargo check` commands from the upstream `test.yml`,
and `RUSTDOCFLAGS=-D warnings` accompanied the `cargo doc` command.

Guest consumer boundary commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/windows-sys.md
cargo build --release
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-close -OutRoot C:\validate\logs\final-close -Modes close -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-exit -OutRoot C:\validate\logs\final-exit -Modes exit -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-kill -OutRoot C:\validate\logs\final-kill -Modes kill -Runs 4
```

The release build ran in `C:\validate\standin` and finished in `11.57s`.
The stand-in executable SHA-256 is `0c548f44d10d3809b870660e8bdbbff493751e742b91e88c38e528b251c811e0`.

### Commands the tree could reach

- Cargo invokes `rustc`,
  `cargo-clippy`,
  `rustdoc` and the MSVC linker `link.exe`
  for the `x86_64-pc-windows-msvc` target.
  No build script,
  generated command,
  lifecycle script or plugin exists in `windows-sys`,
  `windows-link` or `test_sys`.
- `test_sys` calls Win32 APIs directly:
  `LdapMapErrorToWin32`,
  `GetTickCount`,
  `wsprintfA`,
  `AlphaBlend`,
  `WaitOnAddress`,
  `K32EnumProcesses`,
  `EnumProcesses`,
  `GetSpoolFileHandle`,
  `strlen`,
  `wcslen`,
  `SetLastError`,
  `GetLastError`,
  `LoadIconW`,
  `CreateEventW`,
  `SetEvent`,
  `WaitForSingleObject`,
  `CloseHandle` and `EnumWindows`.
  The tests start no child process and write no file except Cargo output.
- The stand-in worker calls `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject` with `GetCurrentProcess`,
  `GetLastError` and `CloseHandle`,
  opens a named pipe read handle,
  and starts `git` and copies of itself.
- `git status --porcelain=v2` runs in `C:\validate\repo`,
  which has 3000 modified files and a dirty submodule.
- The PowerShell harness creates and holds a named pipe server stream,
  starts the stand-in worker,
  lists processes with the Win32 Toolhelp32 snapshot API,
  triggers each ending and polls process exit through `OpenProcess` and `WaitForSingleObject`.

### Expected reads, writes, subprocesses and network

- Reads:
  the cloned `windows-rs` workspace in the guest,
  the guest toolchains,
  the stand-in source and the throwaway repository.
- Writes:
  Cargo target folders and the stand-in build under `C:\validate`,
  toolchain installation folders under `C:\Users\Administrator`,
  the throwaway repository,
  and the controller run folders under `C:\validate\final-close`,
  `C:\validate\final-exit` and `C:\validate\final-kill`.
- Subprocesses:
  `rustc`,
  `cargo-clippy`,
  `rustdoc`,
  `link.exe`,
  the `test_sys` test binaries,
  `job-standin.exe` worker,
  child and grandchild,
  `git.exe` and its child `git.exe`,
  `conhost.exe` descendants,
  and the session `pwsh.exe` process,
  including the child `pwsh.exe` killed in the outside-kill ending.
- Guest network endpoints:
  `github.com` and its release object host for PowerShell 7.7.1,
  PortableGit and the `windows-rs` tag archive;
  `static.rust-lang.org` for rustup and Rust channel components;
  `aka.ms` for the Visual Studio Build Tools and VC redistributable;
  `index.crates.io` and `static.crates.io` for `windows-sys` and `windows-link`.
  No credentials were sent.

### Success, failure, cleanup and stop conditions

- Success:
  every setup command exits 0;
  every relevant upstream check exits 0,
  except the whole-workspace `cargo fmt` call diagnosed under `Failures and diagnoses`;
  each consumer-boundary run records the worker tree before the ending
  and the end time of every tracked process after it.
- Failure:
  every failure keeps its whole output under `keep/evidence/` under its own name,
  and is diagnosed under `Failures and diagnoses`.
- Cleanup:
  the guest is destroyed by name before the record is committed,
  `mvm --backend libvirt list` under the guest's runtime confirms no VMs,
  and the private `virtqemud` scope started for this run is killed.
- Stop conditions:
  an unexpected host permission error,
  an undeclared reachable command,
  or a run that cannot be bounded.
  The AppArmor denial under `Failures and diagnoses` was recorded
  and the run continued through the existing session log socket.

## Report metadata

- Candidate:
  `windows-sys` `0.101.0`,
  source repository [`microsoft/windows-rs`](https://github.com/microsoft/windows-rs),
  tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  crates.io checksum `eed2df9f5f458664c87437f6758f0d93085b06433bf66b2b84c23c19f3d2012c`.
- Claim and decision relevance:
  a program can make a job object through `windows-sys`,
  set kill-on-close,
  assign itself with `GetCurrentProcess` and `AssignProcessToJobObject`,
  and watch the design's pipe,
  which decides hard constraints H1 to H5 and criteria C1 to C7 in the parent vet report.
- Base component:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the async-prompt PowerShell hook and worker;
  native and generated-code boundary for Win32 FFI;
  multi-platform claim for Linux and Windows x64.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Primary URLs and access date:
  <https://github.com/microsoft/windows-rs/tree/101/crates/libs/sys/src/Windows/Win32/System/JobObjects>,
  <https://crates.io/crates/windows-sys/0.101.0>,
  accessed 2026-12-20.
- Started:
  2026-12-20T20:00:27-05:00.
- Last updated:
  2026-12-20T20:47:39-05:00.
- What was done and checked:
  source clone and checksum verified;
  one local `libvirt` Windows guest created,
  used for setup,
  upstream checks and the consumer boundary,
  and destroyed by name;
  upstream `test_sys` suite,
  `windows-sys` test,
  no-default-features check,
  all-features check,
  nightly clippy,
  docs,
  dependency tree,
  no_std check,
  MSRV 1.85 check,
  and package-scoped format check ran;
  outside-pipe-close,
  normal PowerShell exit and outside PowerShell kill ran four times each;
  every tracked process was alive at the snapshot and every one ended;
  no tracked process outlived an ending.
- What is open:
  the start-to-assignment window of the program-made job,
  a real terminal prompt cycle with Enter,
  multiline,
  empty Enter and Ctrl+C,
  other Windows versions or architectures,
  the full upstream workspace checks listed as omitted,
  scoring and recommendation,
  which this record does not do.
- Who wrote and checked:
  this Pi run wrote and checked this record;
  no second agent or reviewer checked it.

## Evidence record: upstream checks on Windows x64

### Source behaviour and provenance

- Source ranges in the pinned tag:
  `crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:2,6,21,25`,
  `crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:434,496`,
  `crates/libs/sys/src/Windows/Win32/System/Threading/mod.rs:164`,
  `crates/libs/sys/src/Windows/Win32/Foundation/mod.rs:1,6`
  and `crates/libs/sys/Cargo.toml:3,6,15-17,213`.
- Adjacent source excerpts:

```rust
// https://github.com/microsoft/windows-rs/blob/101/crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:2-6,21,25
#[cfg(feature = "Win32_Foundation")]
windows_link::link!("kernel32.dll" "system" fn AssignProcessToJobObject(hjob : super::super::Foundation::HANDLE, hprocess : super::super::Foundation::HANDLE) -> windows_sys::core::BOOL);
#[cfg(all(feature = "Win32_Foundation", feature = "Win32_Security"))]
windows_link::link!("kernel32.dll" "system" fn CreateJobObjectW(lpjobattributes : *const super::super::Security::SECURITY_ATTRIBUTES, lpname : windows_sys::core::PCWSTR) -> super::super::Foundation::HANDLE);
#[cfg(feature = "Win32_Foundation")]
windows_link::link!("kernel32.dll" "system" fn SetInformationJobObject(hjob : super::super::Foundation::HANDLE, jobobjectinformationclass : JOBOBJECTINFOCLASS, lpjobobjectinformation : *const core::ffi::c_void, cbjobobjectinformationlength : u32) -> windows_sys::core::BOOL);
#[cfg(feature = "Win32_Foundation")]
windows_link::link!("kernel32.dll" "system" fn TerminateJobObject(hjob : super::super::Foundation::HANDLE, uexitcode : u32) -> windows_sys::core::BOOL);
```

```rust
// https://github.com/microsoft/windows-rs/blob/101/crates/libs/sys/src/Windows/Win32/System/JobObjects/mod.rs:434,496
pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: JOB_OBJECT_LIMIT = 8192;
pub const JobObjectExtendedLimitInformation: JOBOBJECTINFOCLASS = 9;
```

- Claim tested:
  `windows-sys` provides the declarations needed to create a job object,
  set kill-on-close,
  assign the current process,
  close the handle and observe children inherit the job.
- Status:
  runtime evidence pass on the consumer boundary,
  upstream checks pass with the omissions and one format failure recorded.
- Counterevidence:
  no upstream test in this repository references `JobObjects`,
  `CreateJobObject` or `AssignProcessToJobObject`;
  the only hit outside the generated source is the feature entry `crates/libs/sys/Cargo.toml:213`.
  The consumer stand-in written for this run is therefore the only job-object runtime evidence.

### Upstream checks run

All commands ran in `C:\validate\windows-rs` with Rust stable `1.100.1`,
nightly `1.103.0-nightly` or `1.85.1` as named below.
Exit statuses and elapsed times are from the guest summary:

- `cargo test -p test_sys --target x86_64-pc-windows-msvc`,
  with `RUSTFLAGS=-D warnings`:
  exit 0,
  elapsed 6.3 s.
  Output contains:
  unittests 0 passed;
  `calling_convention` 2 passed (`calling_convention`,
  `variadic`);
  `layout` 2 passed (`arch`,
  `arch_feature`);
  `link` 4 passed (`gdi`,
  `not_dll`,
  `wait_on_address`,
  `psapi`);
  `literals` 1 passed (`test`);
  `resources` 1 passed (`sys`);
  `simple` 3 passed (`callback`,
  `simple`,
  `types`);
  `unions` 2 passed (`test`,
  `test_arch`);
  doc-tests 1 passed (`readme.md` line 24 compile).
  The full output is `keep/evidence/test-sys-2.log`.
- `cargo test -p windows-sys --target x86_64-pc-windows-msvc`,
  with `RUSTFLAGS=-D warnings`:
  exit 0,
  elapsed 0.2 s.
  The crate has `test = false` and `doctest = false`,
  so it has no test target;
  log `keep/evidence/windows-sys-test-2.log`.
- `cargo check -p windows-sys --target x86_64-pc-windows-msvc --no-default-features`,
  with `RUSTFLAGS=-D warnings`:
  exit 0,
  elapsed 0.3 s;
  log `keep/evidence/check-no-default-features-2.log`.
- `cargo check -p windows-sys --target x86_64-pc-windows-msvc --all-features`,
  with `RUSTFLAGS=-D warnings`:
  exit 0,
  elapsed 0.2 s after the first compile of 55.85 s;
  log `keep/evidence/check-all-features-2.log`.
- `cargo +nightly clippy -p windows-sys -p test_sys --all-targets --target x86_64-pc-windows-msvc -- -D warnings`:
  exit 0,
  elapsed 10.3 s;
  log `keep/evidence/clippy-windows-sys-test-sys-2.log`.
- `cargo doc --no-deps -p windows-sys --target x86_64-pc-windows-msvc`,
  with `RUSTDOCFLAGS=-D warnings`:
  exit 0,
  elapsed 1.3 s;
  log `keep/evidence/doc-windows-sys-2.log`.
- `cargo tree -p test_sys --target x86_64-pc-windows-msvc --edges normal,dev`:
  exit 0,
  elapsed 0.2 s;
  printed `test_sys` depending on `windows-link` `0.101.0` and `windows-sys` `0.101.0`,
  and `windows-sys` depending on `windows-link`;
  log `keep/evidence/tree-test-sys-2.log`.
- `cargo +stable check -p test_no_std --target x86_64-pc-windows-msvc`:
  exit 0,
  elapsed 37.57 s;
  log `keep/evidence/no-std-check.log`.
- `cargo +1.85 check -p windows-sys --all-features --target x86_64-pc-windows-msvc`:
  exit 0,
  elapsed 52.60 s;
  log `keep/evidence/msrv-1.85-check.log`.
- `cargo +stable fmt -p windows-sys -p test_sys -p windows-link -- --check`:
  exit 0;
  log `keep/evidence/fmt-package-check.log`.
- `cargo +stable fmt --all -- --check`:
  exit 1;
  diagnosed under `Failures and diagnoses`;
  log `keep/evidence/fmt-check-2.log`.

### Upstream CI inventory and omitted suites

Every workflow in `.github/workflows/` at tag `101` was read.
The suites omitted below each give their command,
their purpose and why they cannot affect the claimed JobObjects use.

- `test.yml`,
  job `test`,
  matrix `stable x64`:
  purpose is full workspace test on Windows x64.
  Its test command is

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/windows-sys.md
cargo test --all --target x86_64-pc-windows-msvc --exclude windows-composition --exclude canvas-standalone --exclude text-vertical --exclude test_composition --exclude composition-standalone --exclude composition-minesweeper --exclude composition-canvas --exclude test_interop --exclude 'csharp-*'
```

The three Windows x64 steps beyond the candidate's own test crate are
`cargo test -p windows-canvas -p windows-composition -p canvas-standalone -p text-vertical -p test_composition -p composition-standalone -p composition-minesweeper -p composition-canvas --features windows-canvas/system --target x86_64-pc-windows-msvc`,
`cargo test -p test_core --test live_objects --test cast_diagnostics --target x86_64-pc-windows-msvc`
with `RUSTFLAGS=-D warnings --cfg windows_cast_diagnostics`,
and the `Check diff` shell step `git add -N .; git diff --exit-code`.
The job also runs `rustup target add i686-pc-windows-msvc x86_64-pc-windows-msvc aarch64-pc-windows-msvc`,
the `fix-environment` action,
the `cache-clang` action,
`tool-clang` path provisioning,
and `enable-animations`.
Omission:
the full workspace was not run because `test_sys` is the Windows system-API
test crate and no workspace test outside `test_sys` references the JobObjects module;
`rg` over `crates` found JobObjects only in `crates/libs/sys` and in the separate `crates/libs/windows` finalist.
Other workspace crates and the composition and COM diagnostic steps do not call the JobObjects declarations,
so they cannot affect this use.
The full output of the relevant `test_sys` and `windows-sys` runs is recorded.
- `test.yml`,
  matrix `stable i686` and `stable arm64`:
  commands are the same `cargo test --all --target i686-pc-windows-msvc`
  and `--target aarch64-pc-windows-msvc` with the same exclusions.
  Purpose is the same workspace suite on x86 and arm64.
  Omitted because the required platform is Windows x64 and the job tests
  no JobObjects code beyond the same `test_sys` source.
- `clippy.yml`,
  job `clippy`:
  purpose is workspace clippy under nightly.
  Command:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/windows-sys.md
cargo clippy --workspace --all-targets --exclude test_no_std --exclude windows-composition --exclude canvas-standalone --exclude text-vertical --exclude test_composition --exclude composition-standalone --exclude composition-minesweeper --exclude composition-canvas -- -D warnings
cargo clippy -p windows-canvas -p windows-composition -p canvas-standalone -p text-vertical -p test_composition -p composition-standalone -p composition-minesweeper -p composition-canvas --features windows-canvas/system --all-targets -- -D warnings
```

Omitted for the workspace and composition steps because only
`windows-sys` and `test_sys` are in this candidate's surface;
the package-scoped nightly clippy of both ran with exit 0.
The other crates contain no JobObjects use.
- `no-default-features.yml`:
  purpose is feature-gating compile checks.
  Commands include `cargo check -p windows-sys --no-default-features` in the Windows job,
  `cargo build --target x86_64-unknown-linux-gnu --no-default-features -p <crate>`
  for other crates,
  and `cargo test --target x86_64-unknown-linux-gnu -p test_linux`.
  The Windows `windows-sys` command ran with `--target x86_64-pc-windows-msvc`
  and exit 0;
  the Linux job and other packages are omitted because they compile
  other crates or Linux targets and cannot touch Windows JobObjects.
- `no_std.yml`,
  job `no_std`:
  command `cargo check -p test_no_std`.
  Purpose is to prove the no-std crates compile without `std`.
  Ran as `cargo +stable check -p test_no_std --target x86_64-pc-windows-msvc` with exit 0;
  `test_no_std` depends on `windows-sys` with default features off.
- `msrv.yml`,
  job `msrv`:
  purpose is the declared Rust 1.95 and 1.85 minimums for the workspace.
  Its `cargo check -p windows-sys --all-features` step ran as
  `cargo +1.85 check -p windows-sys --all-features --target x86_64-pc-windows-msvc` with exit 0.
  Omitted steps are checks of `windows-bindgen`,
  `windows-canvas`,
  `windows-clang`,
  `windows-composition`,
  `windows-metadata`,
  `windows-pickers`,
  `windows-rdl`,
  `windows-reactor`,
  `windows-reactor-setup`,
  `windows-webview`,
  `windows-window`,
  `cppwinrt`,
  `windows-animation`,
  `windows-clang-sys`,
  `windows-collections`,
  `windows-core`,
  `windows-default`,
  `windows-future`,
  `windows-implement`,
  `windows-interface`,
  `windows-link`,
  `windows-numerics`,
  `windows-reference`,
  `windows-registry`,
  `windows-result`,
  `windows-services`,
  `windows-strings`,
  `windows-text`,
  `windows-threading`,
  `windows-time`,
  `windows-version`,
  and `cargo +1.95 test -p test_bindgen --test bindgen generated_bindings_support_runtime_msrv`;
  they test other packages and cannot affect the pinned `windows-sys` JobObjects declarations.
- `msrv-windows.yml`,
  job `msrv-windows`:
  command `cargo check -p windows --all-features` under Rust 1.85.
  Purpose is the `windows` crate MSRV.
  Omitted because `windows` is a different finalist
  and cannot affect `windows-sys` code.
- `fmt.yml`,
  job `fmt`:
  command `cargo fmt --all -- --check`.
  Purpose is formatting only.
  Ran on the Windows guest;
  the whole-workspace command failed with OS error 206,
  and `cargo +stable fmt -p windows-sys -p test_sys -p windows-link -- --check` passed with exit 0.
  Formatting cannot affect runtime JobObjects behavior,
  and the candidate package files pass the same check.
- `doc.yml`,
  jobs `windows` and `other`:
  commands include `cargo doc --no-deps -p windows`,
  `cargo doc --no-deps -p cppwinrt -p windows-animation ... -p windows-sys ... --features windows-clang/projection`,
  and composition docs.
  Purpose is documentation generation.
  The `windows-sys` documentation command ran with `--target x86_64-pc-windows-msvc` and `RUSTDOCFLAGS=-D warnings`,
  exit 0;
  other packages are docs-only and cannot affect runtime behavior.
- `gen.yml`,
  job `gen`:
  commands are `cargo run -p tool-<tool> --release -- <args>`
  for the tool matrix `[bindings, package, reactor-metadata, reactor, webview, win32, winrt, composition, roundtrip, yml, license, workspace, features, clang, clang-sys]`,
  with `--partial --sdk-imports --sdk-macros` for `win32`,
  then `git add -N .; git diff --exit-code`.
  Purpose is regeneration of checked-in bindings.
  Omitted because it is a generator reproducibility check for the whole
  repository and needs the tag's Git tree and generator tooling;
  the pinned source hashes match the published tag and crates.io checksum,
  and the declarations were compiled and called natively in the guest.
- `bindgen.yml`,
  job `linux`:
  commands `cargo check -p windows-bindgen --lib`,
  `cargo test -p windows-bindgen`,
  `cargo clippy -p windows-bindgen --all-targets -- -D warnings`,
  `cargo run -p tool-bindings --release`,
  `cargo run -p tool-package --release`,
  and `git add -N .; git diff --exit-code`.
  Purpose is Windows metadata generator testing on Linux.
  Omitted because `windows-bindgen` is not part of the `windows-sys`
  runtime path and cannot affect JobObjects behavior.
- `cross.yml`,
  job `cross`:
  commands are `cargo test --no-run --target <target> -p test_windows --message-format=json-render-diagnostics`
  and the test-binary run for targets `x86_64-pc-windows-gnu`,
  `aarch64-pc-windows-gnullvm`,
  `x86_64-pc-windows-gnullvm` and `i686-pc-windows-gnullvm`.
  Purpose is cross GNU and gnullvm compile and link.
  Omitted because required platform is Windows x64 MSVC;
  these jobs test `test_windows`,
  not `test_sys`,
  and no runtime JobObjects check is in them.
- `interop.yml`,
  job `test`:
  commands are `cargo test --target <target> -p test_interop -p 'csharp-*'`
  for Windows x64,
  i686 and arm64,
  plus a .NET runtime install step.
  Purpose is cross-language interop.
  Omitted because no JobObjects declarations are used and no job-object runtime test exists;
  the crates and .NET interop cannot affect the `windows-sys` JobObjects path.
- `miri.yml`,
  job `miri`:
  commands include Miri tests of `test_metadata`,
  `test_strings`,
  `test_bindgen`,
  `test_core`,
  `test_future` and `windows-collections` under multiple targets.
  Purpose is undefined-behavior checking of pure-Rust code.
  Omitted because Miri cannot execute Win32 job-object calls,
  and its test list contains no `windows-sys` JobObjects test.
- `publish.yml`,
  job `publish`:
  command `cargo publish --workspace --dry-run`.
  Purpose is package publication dry run.
  Omitted because no package was published or changed,
  and a dry run does not test JobObjects behavior.
- `reactor.yml`,
  job `test`:
  commands include `cargo clippy -p windows-reactor --all-targets --quiet`,
  `cargo public-api -p windows-reactor ...`,
  and `cargo test -p test-reactor --quiet`.
  Purpose is Windows Reactor projection checks.
  Omitted because the Reactor crates do not use JobObjects
  and cannot affect this use.
- `slim_errors.yml`,
  job `slim_errors`:
  command `cargo test -p test_result --target <x64 or i686>` with `RUSTFLAGS=--cfg windows_slim_errors -D warnings`.
  Purpose is `windows-result` error-shape tests.
  Omitted because `windows-sys` does not use `windows_slim_errors`
  and `test_result` has no JobObjects test.
- `webview.yml`,
  job `selftest`:
  command `cargo run -p test-webview -- --headless` after installing WebView2.
  Purpose is WebView2 selftest.
  Omitted because it is unrelated to JobObjects and requires WebView2.
- `web.yml`:
  purpose is GitHub Pages deployment of `web/`.
  Omitted because it is a documentation site deployment and cannot affect JobObjects behavior.
- No fuzzing or mutation workflow exists in `.github/workflows/` at tag `101`;
  the only mutation and fuzz references are in other repository tooling or samples,
  not this crate.

## Consumer boundary

### Stand-in and endings

- Stand-in source:
  a Rust binary `job-standin.exe` in `C:\validate\standin`,
  written for this run,
  with `windows-sys = "=0.101.0"` and features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
  It logs its own events with Unix millisecond timestamps.
- Worker lifecycle:
  `CreateJobObjectW(NULL, NULL)`;
  `SetInformationJobObject(JobObjectExtendedLimitInformation, JOBOBJECT_LIMIT_KILL_ON_JOB_CLOSE)`;
  `AssignProcessToJobObject(job, GetCurrentProcess())`;
  opens the named pipe the PowerShell session holds;
  starts `git status --porcelain=v2` in `C:\validate\repo`;
  starts its own copy as a child process,
  which starts another copy as a grandchild process;
  both child and grandchild log `child_start` or `grandchild_start`
  and sleep for 600 seconds;
  the worker reads the pipe until EOF or error and exits 0.
- Throwaway repository:
  `C:\validate\repo` with 3000 modified files and `C:\validate\repo\sub` as a dirty submodule.
  `git status --porcelain=v2` printed 3001 lines,
  and `git submodule status` printed the submodule commit `ae47a927af8ff871dca3c8a5324498838477601e`.
- PowerShell session:
  `pwsh.exe -NoLogo -NoProfile -File Z:\session.ps1` creates a named pipe server stream,
  starts `job-standin.exe`,
  waits for the worker to open the pipe,
  writes `session_ready` to `events.log`,
  then waits for a signal file.
  On `close`,
  it disposes the pipe server stream and logs `trigger`;
  on `exit`,
  it logs `trigger` and exits 0;
  on `kill`,
  it sleeps until the controller kills its process from outside.
- Controller:
  `controller.ps1` starts each session with
  `Start-Process -FilePath C:\pwsh\pwsh.exe ... -PassThru -WindowStyle Hidden`,
  waits for `session_ready`,
  waits until `job-standin.exe` logged `worker_start`,
  `job_assigned`,
  `git_spawned`,
  `child_spawned` and `grandchild_spawned`,
  snapshots all worker-tree processes through `CreateToolhelp32Snapshot`,
  triggers the ending,
  and polls each tracked process through `OpenProcess` and `WaitForSingleObject(0)` every 5 ms for up to 10 seconds.
  `end_ms` is milliseconds from `trigger_ms` to the observed exit.
- Snapshot coverage:
  the worker-tree traversal starts at the worker PID from `worker_log`;
  the session's own `conhost.exe` child is logged as `session_child` with `tracked=false`,
  and the worker's `conhost.exe` child is tracked as a worker-tree descendant.

### Runs and observations

Each ending ran four times in fresh sessions and fresh run directories.
All times are milliseconds from `trigger_ms`.
`survivors` was empty in every run,
and `leftover_job_standin_pids` was empty in every run.
Full snapshots,
events and worker logs are in `keep/evidence/final-close/`,
`keep/evidence/final-exit/` and `keep/evidence/final-kill/`.

#### Close the pipe

- `close-1`:
  worker 3580 ended 19,
  git 3664 ended 20,
  child 5304 ended 20,
  grandchild 4028 ended 21,
  conhost 2804 ended 21,
  git child 5880 ended 21;
  survivors none;
  session 1976 ended after stop at 23.
- `close-2`:
  worker 5840 ended 25,
  git 2552 ended 25,
  child 2052 ended 25,
  grandchild 5408 ended 25,
  conhost 4392 ended 25,
  git children 1644 and 4772 ended 6 and 6;
  survivors none;
  session 3720 ended after stop at 33.
- `close-3`:
  worker 3428 ended 15,
  git 3132 ended 15,
  child 5388 ended 15,
  grandchild 4752 ended 15,
  conhost 3872 ended 15,
  git child 2068 ended 15;
  survivors none;
  session 1540 ended after stop at 29.
- `close-4`:
  worker 2600 ended 17,
  git 5792 ended 17,
  child 3684 ended 17,
  grandchild 3120 ended 17,
  conhost 2060 ended 17,
  git child 4084 ended 17;
  survivors none;
  session 3520 ended after stop at 20.
- In every close run the worker logged `pipe_closed_eof` and `worker_exit` within the same millisecond after `trigger`.
  The runtime tree included `git.exe` in every snapshot,
  and a `git.exe` child in close-1,
  close-2,
  close-3 and close-4.

#### Exit the PowerShell session normally

- `exit-1`:
  worker 5740 ended 84,
  git 5536 ended 85,
  child 5248 ended 85,
  grandchild 5112 ended 85,
  conhost 3660 ended 85;
  no git child was listed at snapshot;
  survivors none;
  session 3404 ended 46.
- `exit-2`:
  worker 4452 ended 44,
  git 2832 ended 44,
  child 5400 ended 44,
  grandchild 5412 ended 44,
  conhost 4020 ended 44,
  git child 3376 ended 44;
  survivors none;
  session 812 ended 20.
- `exit-3`:
  worker 5356 ended 36,
  git 3984 ended 36,
  child 4128 ended 36,
  grandchild 4676 ended 36,
  conhost 5568 ended 36,
  git child 5748 ended 37;
  survivors none;
  session 4412 ended 14.
- `exit-4`:
  worker 3552 ended 34,
  git 4852 ended 34,
  child 4772 ended 50,
  grandchild 6000 ended 50,
  conhost 1732 ended 50,
  git child 4520 ended 50;
  survivors none;
  session 4048 ended 10.

#### Kill the PowerShell process from outside it

- `kill-1`:
  worker 4076 ended 30,
  git 2916 ended 62,
  child 4920 ended 62,
  grandchild 3732 ended 63,
  conhost 2808 ended 63,
  git child 3456 ended 63;
  survivors none;
  session 4956 ended 29.
- `kill-2`:
  worker 3316 ended 26,
  git 4104 ended 46,
  child 4036 ended 46,
  grandchild 2172 ended 46,
  conhost 3624 ended 46;
  no git child was listed at snapshot;
  survivors none;
  session 4012 ended 26.
- `kill-3`:
  worker 4652 ended 49,
  git 4492 ended 49,
  child 3032 ended 49,
  grandchild 2784 ended 49,
  conhost 5860 ended 62,
  git child 1548 ended 49;
  survivors none;
  session 5264 ended 38.
- `kill-4`:
  worker 3440 ended 54,
  git 4544 ended 54,
  child 1456 ended 54,
  grandchild 2420 ended 54,
  conhost 4496 ended 54;
  no git child was listed at snapshot;
  survivors none;
  session 1160 ended 44.

### What the runs rest on

- Every run recorded `job_assigned` before `git_spawned` and `child_spawned` in `worker.log`.
- Every snapshot listed `worker`,
  `git`,
  `child` and `grandchild` alive
  before the ending,
  and in many runs also a nested `git.exe` child
  and the worker's `conhost.exe`.
- In every run the worker logged `pipe_closed_eof` and `worker_exit`
  after the pipe close,
  session exit or session kill.
- No process in the tracked worker tree survived any of the 12 endings.
  The slowest observed end time in the 12 final runs was 85 ms.
- After all final runs,
  the guest command `Get-Process job-standin,pwsh,git` printed none,
  and the guest destroy output did not leave a shared folder or VM.

### Cleanup and what remains

- Before destruction the guest command `Get-Process job-standin,pwsh,git -ErrorAction SilentlyContinue`
  printed no process for `job-standin`,
  `pwsh` or `git`.
- The guest was destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-windows-sys-validate-1`
  at 2026-12-21T01:46:01Z to 01:46:02Z.
  It reported that its shared folder held 144 files and printed
  `VM jobobject-windows-sys-validate-1 destroyed` with exit 0.
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`
  under the same private runtime printed `no VMs found`,
  and the host VM folder for the guest was absent.
- The private `validate-windows-job-object-windows-sys-1-virtqemud.scope` unit started for this run was ended with
  `systemctl --user kill --signal=SIGKILL validate-windows-job-object-windows-sys-1-virtqemud.scope`,
  and no process or unit of this run remains.
- The private libvirt socket directories created under `/run/user/1000/`
  for the short socket paths remain;
  no process uses them.
  The run deleted nothing outside its scratch folder.

## Failures and diagnoses

- Host guest creation failed twice at 2026-12-21T01:07:37Z and 2026-12-21T01:08:35Z with:
  `Failed to connect to '/home/user/.config/libvirt/qemu/lib/domain-14-mvm-jobobject-window/fs0-fs.sock': Connection refused`.
  The libvirt log for the guest showed
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
  Diagnosis:
  the existing `mvm-libvirt-session.service` daemon belonged to another
  session and its process sat in user namespace `user:[4026533790]`,
  where `newuidmap` could not write a subordinate uid map.
  The failed guest was destroyed by name after each attempt.
  A private `virtqemud --timeout=600` was then started in this run's own `systemd-run --user --scope` under
  `/run/user/1000/v-wsys1-20261220` in the initial user namespace;
  it started the guest successfully.
- An AppArmor permission error occurred at 2026-12-20T20:10-05:00 to
  20:11-05:00 while starting a separate `virtlogd` in that private runtime:
  `openat(AT_FDCWD, "/run/user/1000/v-wsys1-20261220/libvirt/virtlogd.pid", O_WRONLY|O_CREAT, 0644) = -1 EACCES (Permission denied)`.
  The command was
  `env XDG_RUNTIME_DIR=/run/user/1000/v-wsys1-20261220 XDG_CONFIG_HOME=/run/user/1000/v-wsys1-20261220-cfg /usr/bin/virtlogd --timeout=10 --verbose`,
  and the profile `/etc/apparmor.d/virtlogd:29` allows only `owner @{run}/user/@{uid}/libvirt/virtlogd.pid rwk`.
  The profile was not widened.
  The private `virtqemud` was given symbolic links in its runtime
  directory to the session's existing `virtlogd-sock` and `virtlogd-admin-sock` instead,
  and guest creation then succeeded.
- A first guest setup invocation with `powershell.exe -File C:\setup-base.ps1` failed because the scripts
  were pushed into the guest at `Z:\` and not copied to `C:\`.
  Running `Z:\setup-base.ps1` succeeded with exit 0.
- The first Rust setup printed a `rustup` warning to standard error,
  `warn: installing msvc toolchain without its prerequisites`.
  Windows PowerShell with `$ErrorActionPreference='Stop'` treated that
  native warning as terminating and the script returned 1 even though `cargo 1.100.1`,
  `rustc 1.100.1` and stable toolchain were installed.
  The setup script was changed to `Continue` and explicit exit checks;
  the versions were rechecked and the build later used the toolchain.
- The first clippy and fmt guest checks exited 1 because the minimal
  Rust profile had no `clippy` or `rustfmt` components:
  `error: 'cargo-clippy.exe' is not installed for the toolchain` and
  `error: 'cargo-fmt.exe' is not installed for the toolchain`.
  Installing the stable and nightly `clippy` and `rustfmt` components
  and rerunning made the package-scoped clippy and format checks exit 0.
- The whole-workspace format check,
  `cargo +stable fmt --all -- --check`,
  exited 1 with `The filename or extension is too long. (os error 206)`.
  Diagnosis:
  the Windows guest hit an OS path-length limit in the full workspace
  format command before reporting formatting differences.
  The package-scoped format check of `windows-sys`,
  `test_sys` and `windows-link` exited 0;
  formatting cannot affect JobObjects behavior,
  and the failure output is kept as `keep/evidence/fmt-check-2.log`.
- The first trial close run failed because the controller and session
  opened `events.log` with file sharing that blocked the other writer.
  The session lost its trigger write,
  the controller reported `WARN mode=close run=1 missing_trigger_ts`,
  and the run was not counted.
  The log is `keep/evidence/close-test.log`.
- The next trial close run failed with `Specified argument was out of range. (Parameter 'index')`
  because an `[ordered]@{}` dictionary was indexed by integer PIDs.
  String keys were used instead,
  and the trial close logs `keep/evidence/trial-close.log`,
  `trial-close2.log` and `trial-close3.log` record the progression.
- A trial close snapshot listed an unrelated `vctip.exe` as a descendant
  of the session `conhost.exe` because Windows reused a parent process ID.
  The final controller roots its worker-tree walk at the worker PID,
  so that stale-parent process is not in the final tracked tree;
  the trial log is `keep/evidence/trial-close2.log`.
- The first four-run close controller exited 1 at its final summary write
  because its `OutRoot` directory did not yet exist:
  `Could not find a part of the path 'C:\validate\logs\final-close\controller-summary.txt'`.
  The four runs themselves completed and wrote their `result.txt` files;
  the summary was rebuilt from those files,
  and the final exit and kill runs used existing `OutRoot` directories.
  The controller output is `keep/evidence/final-close.log`.
- No candidate failure was observed:
  every tracked process ended in every counted run,
  and no process outlived an ending.

## Evidence limits and what was not done

- Only one Windows guest,
  one Windows Server 2025 x64 release,
  one PowerShell `7.7.1` and one Rust toolchain set were used.
  No other Windows release or architecture ran.
- The consumer boundary tested the pipe close,
  the normal PowerShell exit
  and the outside kill.
  It did not run a real terminal prompt cycle with Enter,
  multiline input,
  empty Enter or Ctrl+C;
  it did not run PSReadLine or repaint a prompt.
- The observer measured process exit by polling `OpenProcess` and `WaitForSingleObject` at 5 ms intervals,
  so each `end_ms` is an upper bound within the poll period;
  the `trigger_ms` for close and exit comes from the session log,
  and for kill from the controller call before `Stop-Process`.
- The session's own `conhost.exe` child was logged as `session_child`
  with `tracked=false` and was not polled for survival;
  it is outside the worker job.
  The worker's `conhost.exe` child was tracked and ended in every run.
- A `git.exe` child was observed in the snapshot of many runs,
  but its presence depends on timing;
  the three final runs that did not list a git child still listed the `git.exe` process itself.
  A transient git child that started and exited between polls could have been missed;
  the after-run guest `Get-Process job-standin,pwsh,git` check was empty.
- The upstream `windows-sys` crate has no JobObjects test and its own test and doctest targets are disabled;
  the consumer stand-in is written for this run and its runtime claims
  rest on the guest invocations recorded under `Consumer boundary`.
- Whole-workspace `cargo test --all`,
  workspace-excluded clippy steps,
  cross targets,
  interop,
  Miri,
  generation,
  publish dry-run,
  Reactor,
  slim-errors,
  WebView2,
  Pages and the multiple Linux workflows were omitted with their commands and reasons under
  `Upstream CI inventory and omitted suites`.
- The execution manifest in this file was first written before the runs
  and amended after the runs with the Visual Studio Build Tools,
  Rust components,
  nightly and 1.85 toolchains and private libvirt runtime commands that execution required.
- No second agent or reviewer checked this record.
  It is unapproved and non-final.
- Scoring and recommendation are not done in this record.
