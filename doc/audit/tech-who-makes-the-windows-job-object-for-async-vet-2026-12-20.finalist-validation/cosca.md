# Finalist validation: `cosca` 0.11.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Execution manifest

Written 2026-12-20T21:36:56-05:00 before the first guest command,
and amended after the runs with the commands and endpoints the runs reached.
No candidate code,
build,
test or script was executed before this manifest was written;
the host only cloned and read the pinned source and fetched its archives.

### Candidate and source pin

- Candidate:
  `cosca` `0.11.0`,
  source repository [`bindreams/cosca`](https://github.com/bindreams/cosca),
  tag `v0.11.0`,
  commit `4dee60accc7b1b5ecc7df9148f3d723156f8f62d`,
  commit date 2026-12-11T05:27:28+01:00.
- Clone origin:
  `gh repo clone bindreams/cosca <scratch>/source/cosca -- --depth 1 --branch v0.11.0`;
  `git rev-parse HEAD` printed `4dee60accc7b1b5ecc7df9148f3d723156f8f62d`.
- Downloaded archives:
  - `https://github.com/bindreams/cosca/archive/refs/tags/v0.11.0.tar.gz`
    SHA-256 `5237caec8d0d6cd77c9fe730413a9f8e72d470dd502b8738c09ddc3f566c3713`;
  - `https://static.crates.io/crates/cosca/cosca-0.11.0.crate`
    SHA-256 `e5f5b37f655385bbff165108404faf75936ac02ef2c9753995bec70687927f3e`,
    matching crates.io metadata.
- Source checksums matched in the guest before any build or test:
  - `Cargo.toml` SHA-256 `13ec8037e66bcbc6bde3f525f235562f073e4720c1e8f7182a284db98666ec7d`;
  - `Cargo.lock` SHA-256 `9892409fbdf92db4c5c0a10a1771c402a40d654857edbea40b1b3a2253ec8d43`;
  - `build.rs` SHA-256 `f9e2109b7ce0d19a73fc773fa873f58f509a494b1db341256dacd9a593f870e7`;
  - `src/containment/job.rs` SHA-256 `708183006399aa24a5a274d3761ab22a3c116a4c921419389ac14cad73b28993`;
  - `src/containment/windows.rs` SHA-256 `2c90c0d74f71bead2f823c96320e737f995ace7c5589a6ffbc73f9ed7ab3a908`;
  - `tests/windows_job_object.rs` SHA-256 `34b6fcd2f545343e42b1d1d8455a1874360b563431045b25cedb0d6ff5aa1f50`.
- License and published package:
  `Apache-2.0`;
  published manifest has `build = false`;
  includes `/src`,
  `/README.md` and `/LICENSE`;
  no lifecycle script,
  prebuilt artifact,
  Wasm module or downloaded binary.
- Consumer stand-in:
  a separate package under `C:\validate\standin` depending on `cosca = "=0.11.0"`;
  it calls `GetCurrentProcess` and `cosca::Job::assign(BorrowedHandle::borrow_raw(current))` before starting children.
  Built executable SHA-256 `a6c68f9f772423ec90489fa5d1de2683d75d22f8fbd7c8eefed87ce0255cac53`,
  `Cargo.lock` SHA-256 `775e0917542570b5d4f9004b2b06e7d3d53b9e771ed1ed85a8661e1556bdfcd7`,
  and its lock records `cosca` `0.11.0` from crates.io with checksum
  `e5f5b37f655385bbff165108404faf75936ac02ef2c9753995bec70687927f3e`.

### Files inspected to establish the command tree

- `Cargo.toml`,
  `Cargo.lock` hash and `build.rs`.
- `src/lib.rs` and `src/containment/job.rs`.
- `tests/windows_job_object.rs`,
  `tests/windows_process_cwd.rs`,
  `tests/elevation.rs` matches for `Job`,
  `contain` and `kill`,
  `tests/windows_suspended.rs`,
  `tests/windows_breakaway.rs`,
  `tests/windows_creation_flags.rs`.
- `.github/workflows/ci.yaml`,
  `.github/workflows/windows-probes.yaml`,
  `.github/workflows/semantic-pr.yaml`,
  `.github/workflows/draft-release.yaml`,
  `.github/workflows/publish-release.yaml`.
- `.github/ci-toolchain`,
  `.github/test-group-defaults.env`,
  `.config/nextest.toml`,
  `clippy.toml`,
  `prek.toml`.
- `.github/actions/setup-rust/action.yaml`,
  `.github/actions/windows-canaries/action.yaml`.
- `.github/scripts/clippy.sh`,
  `doc.sh`,
  `musl-check.sh`,
  `tools.sh`,
  `run-nextest.ps1`,
  `elevation-lane-windows.ps1`,
  and the header of `unattended-gui-elevation.py`.

### Exact top-level commands

Host commands ran from `~/Monochromatic` through `./node_modules/.bin/launcher exec -- mvm --backend libvirt <verb>`,
each inside `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` with `CPUQuota`,
`MemoryMax`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/cosca.md
./node_modules/.bin/launcher exec -- mvm --backend libvirt list --prefix jobobject-cosca-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 jobobject-cosca-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt push jobobject-cosca-validate-1 <scratch>/guest-files/<file> /<file>
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec jobobject-cosca-validate-1 -- '<guest command>'
./node_modules/.bin/launcher exec -- mvm --backend libvirt create --from jobobject-cosca-validate-1 jobobject-cosca-validate-1b
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-cosca-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-cosca-validate-1d
./node_modules/.bin/launcher exec -- mvm --backend libvirt list --prefix jobobject-cosca-validate-1
```

Guest setup scripts and files were placed in the shared folder `Z:\`
by `mvm push` and by direct copy into its host-side directory,
the same directory the guest mounts as `Z:\`.
The exact commands run in the guest are recorded under `Exact commands run` and `Consumer boundary`.

### Commands the tree can reach

- Cargo invokes `rustc`,
  `cargo-nextest`,
  `cargo-clippy`,
  `rustdoc`,
  `link.exe` and the MSVC tools for `x86_64-pc-windows-msvc`.
- Candidate root `build.rs` only prints link arguments for the `cosca_testbin_cwd` manifest;
  the published package excludes it,
  so the crates.io-dependent stand-in does not run it.
- Cargo fetches and compiles the workspace direct and transitive crates.io dependencies listed in `Cargo.lock`,
  including `windows` `0.62.2`,
  `tokio`,
  `serde`,
  `skuld` and dev-only `libsqlite3-sys` through `skuld`.
- Upstream test binaries include `cosca`,
  `cosca_testbin`,
  `cosca_testbin_gui`,
  `cosca_testbin_held_start`,
  `cosca_testbin_image`,
  `cosca_testbin_cwd` and `cosca-ctrl-proxy`.
- `run-nextest.ps1` compiles and runs a C# `Add-Type` job-object helper and runs each nextest command inside that job.
- The canary steps start path-resolution and ShellExecuteEx probes;
  the ShellExecuteEx step elevates and writes one volatile App Paths key in HKLM and one in HKCU.
- The stand-in worker calls `GetCurrentProcess`,
  `cosca::Job::assign`,
  opens the named pipe the PowerShell session holds,
  starts `git status --porcelain=v2` in `C:\validate\repo`,
  starts a child copy that starts a sleeping grandchild copy,
  and exits when the pipe reaches EOF.
- The session script creates and holds a named pipe server stream,
  starts the worker,
  and disposes the pipe,
  exits normally,
  or waits for the controller to kill it from outside.
- The controller lists processes through Win32 Toolhelp32 and `GetProcessTimes`,
  triggers the ending,
  and polls tracked handles through `OpenProcess` and `WaitForSingleObject`.

### Expected reads, writes, subprocesses and network

- Reads:
  `Z:\`,
  guest toolchains,
  `C:\validate\cosca`,
  stand-in source,
  throwaway repository and Windows system files.
- Writes:
  `C:\validate` for tools,
  source,
  stand-in,
  fixture,
  harness,
  run folders,
  logs and Cargo targets;
  the guest profile's temp and tool folders;
  the volatile App Paths registry key of the ShellExecuteEx canary;
  and the guest's `Z:\logs` and `Z:\evidence` shared-folder outputs.
- Subprocesses:
  `rustc`,
  `cargo`,
  `cargo-nextest`,
  `cargo-clippy`,
  `rustdoc`,
  `link.exe`,
  candidate test binaries and `cosca_testbin*` helpers,
  `git.exe` and its child processes,
  the stand-in worker,
  child and grandchild,
  `conhost.exe` children,
  PowerShell sessions,
  and the CI test processes.
- Guest network endpoints:
  `github.com` and its release host for PowerShell `7.7.1`,
  PortableGit `2.56.1.windows.2`,
  cargo-nextest `0.9.151` and the `cosca` tag archive;
  `static.rust-lang.org` for rustup and Rust `1.99.1`;
  `aka.ms`,
  `download.visualstudio.microsoft.com`,
  `go.microsoft.com` and `newsfeed.visualstudio.microsoft.com` for Build Tools and installer artifacts;
  `index.crates.io` and `static.crates.io` for Cargo dependencies.
  No credentials were sent.
- Host network endpoints:
  `github.com`,
  `api.github.com` and `static.crates.io` for the pinned source,
  checksums and release asset names.

### Guest image, environment and ceilings

- Guest image:
  cached `template-windows.qcow2` with SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`.
- Guest names over the run:
  `jobobject-cosca-validate-1` (first,
  failed create then slow boot),
  `jobobject-cosca-validate-1b` (clone),
  `jobobject-cosca-validate-1c` (clone),
  `jobobject-cosca-validate-1d` (final clone,
  used for all final checks).
  All four were destroyed by name through `mvm`.
- Resources:
  2 vCPUs and 6 GiB memory,
  the brief's size;
  the skill's 2 GiB default was exceeded because Windows Server with the guest agent,
  PowerShell 7,
  Build Tools and the Rust compiler needed more memory.
- Guest tools measured:
  Microsoft Windows Server 2025 Standard Evaluation,
  version 10.0.26100,
  build 26100,
  2 logical processors,
  6290912 KB visible memory,
  33655767040 bytes free on `C:` before setup;
  PowerShell `7.7.1`;
  Git `2.56.1.windows.2`;
  Rust `1.99.1` (`rustc 1.99.1 (58cf8f9c3 2026-10-13)`),
  Cargo `1.99.1`,
  Clippy `0.1.99`,
  rustfmt `1.10.0-stable`;
  cargo-nextest `0.9.151`;
  Visual Studio Build Tools MSVC `14.44.35207` at
  `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe`
  and Windows SDK `10.0.26100.0`.
- Ceilings:
  host create scopes 900 s,
  guest setup scopes up to 3600 s,
  upstream scope 5400 s,
  stand-in build scope 1800 s,
  consumer controller 600 s;
  in-guest process wait 10 s,
  poll interval 5 ms,
  session trigger wait 20 s.
- Policy:
  no host credentials,
  no host home-directory mount,
  no repository mount,
  no credentials sent,
  nothing published to GitHub or any service.

### Amendment: what execution reached

- Managed daemon:
  after the host guard refused mvm's own uncapped `systemd-run --user --unit=mvm-libvirt-session` invocation,
  this run started the managed unit itself with the required caps:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/cosca.md
systemd-run --user --unit=mvm-libvirt-session --collect --expand-environment=no \
  --property=MemoryMax=47364M --property=OOMPolicy=continue \
  --property=ExitType=cgroup --property=TasksMax=8192 \
  --property=CPUQuota=400% --property=RuntimeMaxSec=10800 \
  /usr/bin/virtqemud --timeout=120
```

No private runtime folder under `/run/user/1000` was created.
The unit was not stopped by this run.
- Clones:
  `mvm --backend libvirt create --from <source> <destination>` was used to
  preserve guest disk state after the shared managed daemon was killed three times during the run;
  each destination was destroyed before the next clone except the final `jobobject-cosca-validate-1d`.
- Guest environment changes made before the final checks:
  IPv6 binding disabled on `Ethernet 2` and `UsoSvc`/`wuauserv` stopped in the
  guest during Visual Studio installer diagnosis;
  `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\LongPathsEnabled` set to
  `1` before the rerun of the upstream test suite;
  `SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX)` set in the
  upstream check harness before rerunning the suite;
  WM_CLOSE tests launched in the active console session 1 through `WTSQueryUserToken` and `CreateProcessAsUser`.
- Installer workaround:
  Visual Studio bootstrapper `vs_BuildTools.exe` and extracted installer `3.14.2094` hung or required an update;
  the latest OPC from `https://aka.ms/vs/install/latest/installer`
  (SHA-256 computed in the guest,
  version `4.13.39.59135`) was extracted to `C:\Program Files (x86)\Microsoft Visual Studio\Installer` and run as
  `vs_installer.exe install --quiet --norestart --nocache --productId
  Microsoft.VisualStudio.Product.BuildTools --channelId VisualStudio.17.Release --channelUri
  https://aka.ms/vs/17/release/channel --add
  Microsoft.VisualStudio.Workload.VCTools --includeRecommended --locale en-US`.
- File movement:
  initial files used `mvm push`;
  after one push timed out,
  later updates and logs moved through the shared folder `Z:\` directly.

## Report metadata

- Candidate:
  `cosca` `0.11.0`,
  tag `v0.11.0`,
  commit `4dee60accc7b1b5ecc7df9148f3d723156f8f62d`,
  crates.io checksum `e5f5b37f655385bbff165108404faf75936ac02ef2c9753995bec70687927f3e`.
- Claim and decision relevance:
  a program can create a kill-on-close Windows job and assign its own process through `cosca::Job::assign`,
  before children start,
  and the kernel ends every descendant when the last job handle closes or the worker exits.
- Base component and overlays:
  inspectable open-source local technology;
  high-trust execution in a shell hook and worker,
  native and generated-code boundary for Win32 FFI,
  multi-platform claim for Linux and Windows x64.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Started:
  2026-12-20T21:36:56-05:00.
- Last updated:
  2026-12-20T23:58:00-05:00.
- Who wrote and checked:
  this Pi run wrote and checked this record;
  no second agent or reviewer checked it.

## Evidence record: upstream checks on Windows x64

### Source behaviour and provenance

- `cosca::Job::assign` creates an anonymous job with `CreateJobObjectW`,
  sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` with `SetInformationJobObject`,
  assigns the passed process handle with `AssignProcessToJobObject`,
  and closes the job handle on `Drop`
  (`src/containment/job.rs:53-66`,
  `src/containment/windows.rs:1109-1157,180-200`).
- The upstream `tests/windows_job_object.rs` exercises `Job::assign` on a
  child created suspended with a raw `CreateProcessW`,
  resumes it,
  and tests `kill_tree`,
  `send_kill_tree`,
  `disarm` and `Drop` against a child and grandchild.
  It does not assign the calling process itself.
- Provenance and tag/source checksums are under `Candidate and source pin`.
- The published package and the tag archive agree on the six checked files;
  the crates.io archive SHA-256 matched crates.io metadata,
  and the stand-in's lock recorded the same checksum.
- Counterevidence:
  `cosca`'s documented `Job::assign` sequence is for a caller that creates a child suspended;
  self-assignment is not documented or tested upstream,
  as recorded in the targeted evidence.
  The consumer stand-in is the runtime evidence for self-assignment.

### Upstream checks run

All commands ran in `C:\validate\cosca` as `nt authority\system` with `RUSTUP_TOOLCHAIN=1.99.1`,
working folder on the guest disk,
against Windows Server 2025 x64 inside `jobobject-cosca-validate-1d`.
Exit statuses and elapsed times come from `keep/evidence/guest-1d-logs/`.

- `cargo build --locked --target x86_64-pc-windows-msvc`:
  exit 0,
  40.62 s;
  log `keep/evidence/guest-1d-logs/upstream-build.log`.
- `cargo nextest run --locked --no-run --target x86_64-pc-windows-msvc --profile ci`:
  first exit 104,
  143.09 s because `SKULD_LABELS` was set to an empty string
  by the harness and `skuld` rejected the empty label expression;
  rerun with the variable removed:
  exit 0,
  13.52 s;
  logs `keep/failures/upstream-build-tests-1.log` and `keep/evidence/guest-1d-logs/upstream-build-tests-2.log`.
- `./.github/scripts/run-nextest.ps1 tests cargo nextest run --locked --target x86_64-pc-windows-msvc`:
  the first attempt was interrupted by a host daemon kill and had a
  precondition failure `no_route_spawns_from_a_long_cwd_even_when_long_path_aware`
  because `LongPathsEnabled` was `0`,
  plus a slow test on an invalid PE image;
  after setting `LongPathsEnabled=1` and `SetErrorMode` in the harness it ran exit 0 in 156.76 s:
  `2230 tests run: 2230 passed, 86 skipped`;
  logs `keep/failures/upstream-tests-1.log` and `keep/evidence/guest-1d-logs/upstream-tests.log`.
- Drive mapping:
  `./.github/scripts/run-nextest.ps1 drive-mapping cargo nextest run --locked --target x86_64-pc-windows-msvc --test windows_process_cwd --no-tests=fail`,
  with `COSCA_TEST_DRIVE_MAPPING=1`,
  `COSCA_TEST_DRIVE_MAPPING_CONSENT=1` and `SKULD_LABELS=drive_mapping`:
  exit 0,
  1.86 s,
  `3 tests run: 3 passed`;
  log `keep/evidence/guest-1d-logs/upstream-drive-mapping.log`.
- Console-event proxy:
  `./.github/scripts/run-nextest.ps1 ctrl-proxy cargo nextest run --locked --features tokio --target x86_64-pc-windows-msvc --lib --test ctrl_proxy_bin --no-tests=fail`,
  with `COSCA_TEST_CTRL_PROXY=1`,
  `COSCA_TEST_CTRL_PROXY_CONSENT=1` and `SKULD_LABELS=ctrl_proxy`:
  exit 0,
  61.57 s,
  `29 tests run: 29 passed`;
  log `keep/evidence/guest-1d-logs/upstream-ctrl-proxy.log`.
- WM_CLOSE:
  `./.github/scripts/run-nextest.ps1 wm-close cargo nextest run --locked --features tokio --target x86_64-pc-windows-msvc --lib --no-tests=fail`,
  with `COSCA_TEST_WM_CLOSE=1`,
  `COSCA_TEST_WM_CLOSE_CONSENT=1` and `SKULD_LABELS=wm_close`:
  in service session 0 exit 100,
  2.08 s,
  `10 passed, 1 failed` at `stop::wm_close::wm_close_real_tests::the_visible_unowned_windows_are_asked_and_no_other`
  because `the runner's station is not interactive`;
  rerun in active console session 1:
  exit 0,
  0.95 s,
  `11 tests run: 11 passed`;
  logs `keep/failures/upstream-wm-close-1.log` and `keep/evidence/guest-1d-logs/upstream-wm-close-session1.log`.
- `pty` feature build and run:
  build exit 0,
  85.36 s;
  run `./.github/scripts/run-nextest.ps1 pty cargo nextest run --locked --features pty --target x86_64-pc-windows-msvc`
  exit 0,
  158.90 s,
  `2231 tests run: 2231 passed, 86 skipped`;
  logs `keep/evidence/guest-1d-logs/upstream-build-pty.log`
  and `upstream-run-pty.log`.
- `tokio` feature build and run:
  build exit 0,
  111.92 s;
  run exit 0,
  164.92 s,
  `2542 tests run: 2542 passed, 94 skipped`;
  logs `keep/evidence/guest-1d-logs/upstream-build-tokio.log`
  and `upstream-run-tokio.log`.
- `serde` feature build and run:
  build exit 0,
  83.36 s;
  run exit 0,
  137.05 s,
  `2248 tests run: 2248 passed, 86 skipped`;
  logs `keep/evidence/guest-1d-logs/upstream-build-serde.log`
  and `upstream-run-serde.log`.
- `cosca-path` build and run:
  build exit 0,
  10.64 s;
  run exit 0,
  20.28 s,
  `158 tests run: 158 passed`;
  logs `keep/evidence/guest-1d-logs/upstream-build-path.log`
  and `upstream-run-path.log`.
- `cargo test --locked --no-fail-fast --doc --workspace --all-features --target x86_64-pc-windows-msvc`:
  exit 0,
  9.47 s,
  `12 passed; 0 failed; 1 ignored`;
  log `keep/evidence/guest-1d-logs/upstream-doctests.log`.
- `CARGO_BUILD_TARGET=x86_64-pc-windows-msvc bash .github/scripts/doc.sh`:
  exit 0,
  29.44 s;
  log `keep/evidence/guest-1d-logs/upstream-cargo-doc.log`.
- `bash .github/scripts/clippy.sh`:
  exit 0,
  154.14 s;
  log `keep/evidence/guest-1d-logs/upstream-cargo-clippy.log`.
- `cargo fmt --all -- --check`:
  exit 0,
  13.15 s;
  log `keep/evidence/guest-1d-logs/upstream-fmt.log`.
- Windows canary path resolution:
  `./.github/scripts/run-nextest.ps1 canary-path cargo nextest run --locked --target x86_64-pc-windows-msvc --test windows_path_resolution --no-capture --no-tests=fail`,
  with `COSCA_TEST_PATH_PROBES=1`,
  consent,
  `SKULD_LABELS=path_probes`,
  `NEXTEST_PROFILE=ci-canary` and marker folder:
  exit 0,
  18.15 s,
  `27 tests run: 27 passed`;
  log `keep/evidence/guest-1d-logs/upstream-canary-path.log`.
- Windows canary ShellExecuteEx:
  `./.github/scripts/run-nextest.ps1 canary-shell-execute cargo nextest run --locked --target x86_64-pc-windows-msvc --test windows_shell_execute --no-capture --no-tests=fail`,
  with `COSCA_TEST_SHELL_EXECUTE=1`,
  consent,
  `SKULD_LABELS=shell_execute`,
  `NEXTEST_PROFILE=ci-shell-execute` and marker folder:
  exit 0,
  2.16 s,
  `3 tests run: 3 passed`;
  log `keep/evidence/guest-1d-logs/upstream-canary-shell-execute.log`.

### Upstream CI inventory and omitted suites

Every workflow file at tag `v0.11.0` was read.
The Windows x64 `Test (windows/amd64)` job steps ran except the Windows Elevation lane listed below.
Omitted suites and their exact commands,
purposes and reasons:

- Lint job on `ubuntu-latest`:
  purpose is Linux prek hooks (`cargo-fmt`,
  `musl-check`,
  `tools-fmt`,
  `tools-clippy`,
  `libtest-lint`,
  external whitespace/shebang/editorconfig/ prettier checks),
  with `SKIP: cargo-doc`.
  Commands include `prek run --all-files`,
  `cargo fmt`,
  `cargo check --locked --all-features --lib --target x86_64-unknown-linux-musl`,
  `cargo clippy --locked --all-targets -- -D warnings` in `.github/libtest-lint` and `scripts/skuld-rewrite`,
  `cargo run --quiet --release --locked --manifest-path .github/libtest-lint/Cargo.toml`,
  and external hook runners.
  Omitted because it is a Linux-only formatting/tooling/musl job;
  the Windows lane ran its own `cargo-clippy`,
  `cargo-doc` and `fmt` checks
  and none of the Linux hooks enter the Windows job-object path.
- `test-path-old-windows` (`windows-2022`):
  `./.github/scripts/run-nextest.ps1 path cargo nextest run --locked -p cosca-path --target x86_64-pc-windows-msvc`.
  Purpose is `cosca-path` coverage under Windows 10 build 20348 old device-name rules;
  this guest is Windows Server 2025 build 26100 with new rules and `cosca-path` tests already ran there (`158 passed`);
  the old-build rules cannot affect Windows job-object creation or kill-on-close.
- Windows arm64 matrix job (`windows-11-arm`):
  commands are the same build,
  nextest,
  drive-mapping,
  ctrl-proxy,
  WM_CLOSE,
  pty,
  tokio,
  serde,
  cosca-path,
  doctest and canary steps for `aarch64-pc-windows-msvc`.
  Omitted because the required platform is Windows x64 and the job-object code path is x64-specific test evidence;
  this run exercised Windows x64 only.
- Linux amd64,
  Linux arm64 and macOS arm64/amd64 matrix jobs:
  their build,
  nextest,
  pty/tokio/serde,
  cosca-path,
  doctest,
  root lanes,
  cgroup lanes,
  setuid lanes,
  tracer/stray-signal lanes and old-kernel shim builds test Unix or macOS process containment,
  not the Windows job object;
  no Windows job-object path is compiled on those targets.
- Windows Elevation lane inside the Windows x64 test job:
  commands are `python .github/scripts/unattended-gui-elevation.py --this-machine-is-disposable`,
  `cargo nextest archive --locked --features tokio --target
  x86_64-pc-windows-msvc --archive-file "$env:RUNNER_TEMP\elevation.tar.zst"`,
  `./.github/scripts/run-nextest.ps1 elevation pwsh -File ./.github/scripts/elevation-lane-windows.ps1
  "$env:RUNNER_TEMP\elevation.tar.zst" (Get-Command cargo-nextest).Source` with `NEXTEST_PROFILE=ci-elevation`,
  then cleanup and `unattended-gui-elevation.py --this-machine-is-disposable --revert`.
  Purpose is elevation authentication as a fresh unelevated local administrator;
  it runs only `binary(=elevation)`.
  Evidence it cannot affect the job-object use:
  `tests/elevation.rs` contains no `cosca::Job`,
  `contain`,
  or job-object assignment;
  it tests `ShellExecuteEx` runas,
  token/elevation routes and `kill()` on a non-contained elevated child;
  `cosca::Job::assign` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` are not in that selection.
  The lane also changes machine policy and creates an account,
  so it was not run in this single disposable guest.
- `windows-probes.yaml` scheduled and dispatch workflow:
  its `path-resolution` job runs the same canaries already run above
  (including the `windows-11-arm` runner),
  and its `executing` job runs only
  when dispatched with `run_executing_probes=true`;
  it executes batch probes through ShellExecuteEx and is not a default pull-request/push CI check.
  The path and ShellExecuteEx canaries that are default Windows x64 checks ran.
- `semantic-pr.yaml`,
  `draft-release.yaml` and `publish-release.yaml`:
  PR-title lint and release workflows;
  not code validation,
  not default Windows x64 test steps,
  and no job-object path.
- No fuzzing or mutation workflow exists in the tag repository;
  `.github/workflows` has no fuzz or mutation job.

## Consumer boundary

### Stand-in and endings

- Stand-in source:
  `C:\validate\standin\src\main.rs`,
  depending on published crate `cosca = "=0.11.0"`.
  It logs Unix millisecond events to a per-run `worker.log`.
- Worker lifecycle:
  logs `worker_start`,
  calls `GetCurrentProcess` (Win32 kernel32),
  calls `cosca::Job::assign(BorrowedHandle::borrow_raw(current))`,
  logs `job_assigned`,
  opens `\\.\pipe\<name>` read handle,
  logs `pipe_opened`,
  spawns `git status --porcelain=v2` in `C:\validate\repo`,
  logs `git_spawned`,
  spawns its own copy as `child`
  which spawns a sleeping `grandchild` copy,
  then reads the pipe.
  On EOF it logs `pipe_closed_eof`,
  `worker_exit`,
  drops the `Job` and exits.
- Throwaway repository:
  `C:\validate\repo` with 5000 modified files under `many\` and a dirty submodule `sub` at `C:\validate\submodule`;
  `git status --porcelain=v2` printed 5001 lines.
- Session:
  `pwsh.exe -NoLogo -NoProfile -File Z:\session.ps1` creates a named pipe server stream,
  starts `cosca-job-standin.exe`,
  waits for connection,
  logs `session_ready`,
  waits for a trigger file;
  on `close` logs `trigger`,
  disposes the pipe,
  waits for `stop` and exits 0;
  on `exit` logs `trigger` and exits 0;
  on `kill` waits until killed from outside.
- Controller:
  starts each session with `Start-Process`,
  waits for worker log events (`worker_start`,
  `job_assigned`,
  `pipe_opened`,
  `git_spawned`,
  `child_spawned`,
  `grandchild_start`),
  snapshots session and worker process subtrees through `CreateToolhelp32Snapshot` plus `GetProcessTimes`,
  filters stale parent PIDs by checking that each child's creation time is not earlier than its parent's,
  triggers the ending,
  polls tracked process handles with `OpenProcess` and `WaitForSingleObject` every 5 ms for up to 10 s,
  and records every process and end time.
- Endings:
  `close` closes the pipe server end;
  `exit` exits PowerShell normally;
  `kill` kills PowerShell with `Stop-Process -Force` from the controller outside it.
  Each ending ran four times in fresh sessions and fresh run folders.

### Runs and observations

All 12 runs used the session `pwsh.exe` launched by the controller,
the stand-in worker,
the child and grandchild copies,
`git.exe`,
`conhost.exe` descendants and any `git.exe` child.
Snapshots and result files are under `keep/evidence/consumer-boundary-final/consumer-close`,
`consumer-exit` and `consumer-kill`.
Times are milliseconds from the session's `trigger` timestamp.
No process survived any ending in any run.

#### Close the pipe

- `close-1`:
  session 2684 ended 60,
  session conhost 2608 ended 60,
  worker 1272 ended 19,
  worker conhost 1316 ended 19,
  git 1484 ended 19,
  child 1592 ended 19,
  grandchild 1768 ended 19;
  survivors none.
- `close-2`:
  session 1996 ended 45,
  session conhost 1980 ended 45,
  worker 4580 ended 18,
  worker conhost 3204 ended 18,
  git 3852 ended 18,
  git child 3428 ended 18,
  child 3880 ended 18,
  grandchild 3976 ended 18;
  survivors none.
- `close-3`:
  session 5036 ended 61,
  session conhost 5104 ended 61,
  worker 4664 ended 18,
  worker conhost 4244 ended 30,
  git 1464 ended 18,
  git child 3900 ended 30,
  child 2024 ended 18,
  grandchild 3888 ended 18;
  survivors none.
- `close-4`:
  session 5296 ended 60,
  session conhost 5364 ended 60,
  worker 5508 ended 29,
  worker conhost 5432 ended 29,
  git 5176 ended 29,
  git child 5752 ended 29,
  child 5776 ended 29,
  grandchild 5876 ended 29;
  survivors none.

#### Exit the PowerShell session normally

- `exit-1`:
  session 4324 ended 36,
  session conhost 4936 ended 36,
  worker 4884 ended 36,
  worker conhost 5644 ended 36,
  git 5700 ended 36,
  git child 4660 ended 36,
  child 5668 ended 36,
  grandchild 6096 ended 36;
  session exit code 0;
  survivors none.
- `exit-2`:
  session 2468 ended 46,
  session conhost 3144 ended 46,
  worker 2784 ended 46,
  worker conhost 1040 ended 46,
  git 4120 ended 46,
  git child 2588 ended 46,
  child 3468 ended 46,
  grandchild 2640 ended 46;
  session exit code 0;
  survivors none.
- `exit-3`:
  session 2772 ended 46,
  session conhost 4100 ended 46,
  worker 3452 ended 46,
  worker conhost 3456 ended 46,
  git 2832 ended 46,
  git child 2940 ended 46,
  child 2728 ended 46,
  grandchild 2904 ended 46;
  session exit code 0;
  survivors none.
- `exit-4`:
  session 3232 ended 35,
  session conhost 4684 ended 61,
  worker 4152 ended 35,
  worker conhost 3744 ended 61,
  git 4488 ended 35,
  git child 4368 ended 61,
  child 4992 ended 35,
  grandchild 4156 ended 35;
  session exit code 0;
  survivors none.

#### Kill the PowerShell process from outside it

- `kill-1`:
  session 1184 ended 20,
  session conhost 344 ended 36,
  worker 3196 ended 20,
  worker conhost 3760 ended 36,
  git 4016 ended 20,
  git child 2112 ended 20,
  child 2408 ended 20,
  grandchild 3596 ended 20;
  session exit code -1;
  survivors none.
- `kill-2`:
  session 2456 ended 10,
  session conhost 2044 ended 26,
  worker 4240 ended 26,
  worker conhost 5276 ended 26,
  git 3896 ended 26,
  git child 4672 ended 26,
  child 3460 ended 26,
  grandchild 4852 ended 26;
  session exit code -1;
  survivors none.
- `kill-3`:
  session 4280 ended 22,
  session conhost 3124 ended 22,
  worker 5496 ended 22,
  worker conhost 5676 ended 22,
  git 5880 ended 22,
  git child 5412 ended 22,
  child 5832 ended 22,
  grandchild 5420 ended 22;
  session exit code -1;
  survivors none.
- `kill-4`:
  session 5440 ended 10,
  session conhost 5528 ended 25,
  worker 4848 ended 25,
  worker conhost 4512 ended 25,
  git 4952 ended 25,
  git child 5940 ended 25,
  child 5944 ended 25,
  grandchild 5968 ended 10;
  session exit code -1;
  survivors none.

### What the runs rest on

- Every run recorded `job_assigned` before `git_spawned` and `child_spawned` in `worker.log`.
- Every snapshot listed the worker,
  git,
  child and grandchild alive before the ending,
  and in every run also a `git.exe` child and the worker `conhost.exe`.
- In every run the worker ended within 10 to 29 ms of the trigger,
  and every worker-tree process ended within 61 ms.
- No process in the tracked worker tree survived any of the 12 endings.
- The session ended in 10 to 61 ms;
  `close` and `exit` sessions exited 0,
  `kill` sessions exited -1.

## Failures and diagnoses

- First two `mvm create --image windows` attempts for `jobobject-cosca-validate-1` failed with
  `guest agent on jobobject-cosca-validate-1 did not respond within 300s` at 2026-12-21T02:37:38Z and 02:43:25Z.
  Each left the VM defined and running;
  the first was destroyed,
  the second later booted slowly under host load and was used for setup.
  Logs:
  `keep/failures/mvm-create-1-stdout.log`,
  `mvm-create-1-stderr.log`,
  `mvm-create-2-stdout.log`,
  `mvm-create-2-stderr.log`.
- `mvm --backend libvirt list` and several commands failed because mvm tried
  to start `mvm-libvirt-session.service` through `systemd-run` without the host guard's required caps,
  and the guard refused it with exit 77.
  Diagnosis:
  this host's guard requires `TasksMax`,
  `MemoryMax`,
  `CPUQuota` and `RuntimeMaxSec` on every `systemd-run --user` unit;
  mvm's own unit call omits three of them.
  Workaround:
  started the managed unit once with the caps shown under `Amendment: what execution reached`,
  without creating a private runtime.
- The shared managed unit `mvm-libvirt-session.service` was killed with
  SIGKILL at 2026-12-20 22:32:33 and 22:36:51 local,
  and stopped at 22:56:35 and 23:20:09 local,
  by a cause outside this run's commands;
  every time all guests in it ended.
  Guest state was preserved by cloning the disk with `mvm create --from` to `-1b`,
  `-1c`,
  then `-1d`;
  the destroyed guests are `-1`,
  `-1b`,
  `-1c`,
  and the final `-1d`.
- `setup-tools.ps1` first failed parsing `throw "sha256 mismatch for $Path: ..."` because PowerShell read `$Path:`
  as a drive-qualified variable;
  changed to `${Path}`.
  A capture is `keep/failures/setup-tools-1-stderr.log`.
- PortableGit extraction returned before `cmd\git.exe` appeared;
  the script now waits for the file with a deadline.
- The nextest `.sha256` file contains hashes for both tar.gz and zip and the
  first hash did not match the downloaded zip;
  the script now selects the zip line.
  The zip hash used was `ba35ee0ce14ace65cd8c7aaa9613adb7d2644b0fe3866e85131eb4c269786efb`.
  Log:
  `keep/failures/setup-tools-3-stderr.log`.
- `cargo-nextest.exe` first failed with exit `-1073741515` before the Visual Studio runtime was installed;
  after installing Build Tools and VC redistributable,
  nextest ran all test suites normally.
- `rustup-init.exe` was missing because the earlier `setup-tools` run stopped
  before downloading it;
  downloaded it on the host,
  verified SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  copied it into the guest,
  and installed Rust `1.99.1` with clippy and rustfmt.
  Log:
  `keep/failures/setup-rust-1.log`.
- `mvm exec` returned after 90 s waiting for `guest-exec-status` while Visual Studio installer ran in the guest.
  The guest process kept running;
  long guest tasks were then started through a detached PowerShell wrapper writing a marker file in `Z:\logs`,
  monitored from the host.
- Visual Studio Build Tools installation failed to progress with the
  bootstrapper and the extracted installer `3.14.2094`;
  the installer log said `Please update Visual Studio Installer before proceeding` and direct
  `vs_installer.exe` with unknown switches exited 87.
  Diagnosis and fix as under `Amendment: what execution reached`:
  extracted the latest installer OPC (`4.13.39.59135`) and ran `vs_installer.exe install` with `--productId`,
  `--channelId` and `--channelUri`;
  it completed,
  installed MSVC `14.44.35207` and SDK `10.0.26100.0`,
  and `vc_redist` exited 0.
- `setup-buildtools` first run was also affected by IPv6/network stalls in the installer:
  the guest Ethernet 2 IPv6 binding was disabled and `wuauserv`/`UsoSvc` stopped during diagnosis.
  Logs:
  `keep/evidence/pre-daemon-kill-2/setup-buildtools3.log`,
  `setup-buildtools4.log`,
  `setup-buildtools5.log`.
- `cargo nextest run --no-run` failed exit 104 with
  `skuld: SKULD_LABELS: invalid label expression` because the harness set
  `SKULD_LABELS` to an empty string when clearing it;
  fixed by removing the environment variable with `Remove-Item Env:SKULD_LABELS`.
  Log:
  `keep/failures/upstream-build-tests-1.log`.
- First upstream test run failed `no_route_spawns_from_a_long_cwd_even_when_long_path_aware`:
  `long_paths_enabled=false`;
  diagnosis:
  guest registry `LongPathsEnabled` was 0.
  Set to 1,
  and the test passed.
  Log:
  `keep/failures/upstream-tests-1.log`.
- The same first test run was interrupted by the host daemon kill at
  23:20:09 while a test that creates an invalid PE image was slow.
  After setting `SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX)`
  in the harness and setting `LongPathsEnabled=1`,
  the complete suite passed 2230 tests with no failure.
- `wm-close` first failed in the guest agent session 0 with
  `the runner's station is not interactive, so its lines would not be the interactive desktop's`;
  diagnosis:
  `mvm exec` runs under `nt authority\system` in non-interactive service session 0.
  Fixed by launching the test in active console session 1 through `WTSQueryUserToken` and `CreateProcessAsUser`;
  rerun passed 11 tests.
  Logs:
  `keep/failures/upstream-wm-close-1.log` and `keep/evidence/guest-1d-logs/upstream-wm-close-session1.log`.
- First consumer controller run reported false survivors
  (`servercoreshell.exe`,
  `cmd.exe`,
  `powershell.exe` from boot,
  then the controller's own PowerShell) because Windows reused a parent PID as `git.exe` or a worker PID.
  Diagnosis:
  traversal matched stale parent PIDs.
  Fixed by adding process creation times from `GetProcessTimes` and rejecting
  a child whose creation time predates its supposed parent;
  all 12 runs were
  then rerun with no survivors.
  Old run output:
  `keep/failures/consumer-runs-before-creation-filter/`.
- One `mvm push` command timed out at 50 s;
  subsequent file updates were copied directly into the host-side shared folder that the guest mounts at `Z:\`,
  and the guest read them there.

## Evidence limits and what was not done

- One Windows guest release (Windows Server 2025 Standard Evaluation,
  build 26100,
  x64),
  one PowerShell `7.7.1`,
  one Rust toolchain set
  (`1.99.1`) and one MSVC toolchain (`14.44.35207`) were used.
  No other Windows release or architecture ran.
- The consumer boundary exercised pipe close,
  normal PowerShell exit and outside kill,
  four times each.
  It did not run a real terminal prompt cycle with Enter,
  multiline input,
  empty Enter,
  Ctrl+C or PSReadLine repainting;
  that is outside this task's same consumer boundary for every finalist.
- The guest was cloned three times after host daemon kills;
  the final guest disk carried the installed tools,
  prefetched crates,
  source,
  fixture and stand-in from earlier clones.
  All final checks ran on the final clone `jobobject-cosca-validate-1d`.
- Upstream suite step differences from a hosted GitHub Windows runner:
  `LongPathsEnabled` was set to 1 in the guest because the runner image enables it;
  service-session WM_CLOSE was run in console session 1 because the guest agent runs in session 0;
  `SetErrorMode` was set in the harness to avoid a critical-error dialog for the invalid-PE test.
  The Windows Elevation lane,
  `test-path-old-windows`,
  the Windows arm64 job,
  Linux and macOS jobs,
  the Lint job and the dispatch-only executing-probes
  job were omitted with commands and reasons under `Upstream CI inventory and omitted suites`.
- `mvm push` and `mvm pull` drive-letter path bug (issue 7137) was avoided by using the shared folder `Z:\`;
  no `mvm pull` was run because logs and results were read from the host side of the shared folder before destroy.
- The consumer controller's snapshot sees processes alive at the snapshot and tracks their handles;
  a transient Git child that starts and exits between snapshot and trigger could be missed,
  though snapshots listed a `git.exe` child in every one of the 12 counted runs.
- The interactive launch for WM_CLOSE used `WTSQueryUserToken` and `CreateProcessAsUser` from SYSTEM;
  this is guest harness setup,
  not candidate code.
- No second agent or reviewer checked this record.
  It is unapproved and non-final.
- Scoring and recommendation are not done in this record.

## Terminal state of this record

Unapproved and non-final.
The candidate built on Windows x64,
passed the default Windows x64 CI steps run here,
and its consumer stand-in ended its worker tree with no surviving process in each of 12 endings.
The final guest `jobobject-cosca-validate-1d` was destroyed by name through `mvm`,
and `mvm --backend libvirt list --prefix jobobject-cosca-validate-1` printed `no VM begins this round's prefix`.
No guest folder of this run remains.
This record makes no recommendation and no score.
