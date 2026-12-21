# Finalist validation: `prick-exec` 2026.1213.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `prick-exec` `2026.1213.0`,
  source repository [`yashau/prick`](https://github.com/yashau/prick),
  tag `v2026.1213.0`,
  commit `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d`,
  crates.io checksum `b1e0f909ced5303a8d82fad1e5c26e00645efe499d62edee519585c55f5751fc`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Owner choice:
  [`owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`](../../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `The worker holds its own job object on Windows`.
- Started:
  2026-12-20T21:33:37-05:00.
- Last updated:
  2026-12-20T22:31:00-05:00.
- What was done and checked:
  read the rules every Pi brief carries,
  the governing skill,
  the vet report and its `prick-exec` targeted evidence,
  the accepted design,
  the owner's 2026-12-21 choice,
  the libvirt session-daemon workaround record,
  and the upstream source at tag `v2026.1213.0`;
  wrote the execution manifest before any candidate code ran;
  created one Windows guest named `prick-exec-val-1` through `mvm`
  and destroyed it by name;
  built the candidate at `2026.1213.0` in the guest;
  ran the Windows x64 CI checks and the published crate's tests;
  built a Rust stand-in worker on the candidate's public `winjob::Job` path with self-assignment before children;
  ran pipe close,
  PowerShell normal exit and external PowerShell kill each three times
  in fresh PowerShell 7 sessions and listed every tracked process;
  recorded failures and diagnoses.
- What is open:
  scoring and recommendation,
  which this record does not do;
  another finalist's comparison.

## Execution manifest

Written 2026-12-20T21:33:37-05:00 before any candidate code ran.
Amended after the runs with the guest identity,
the restore of export-ignored files,
the shared session daemon actually used,
the `AWS_LC_SYS_PREBUILT_NASM` setting,
and the command and endpoint list actually reached.
Logs named below live under the run scratch folder's `keep/` folder.

### Candidate and source pin

- Upstream repository:
  `https://github.com/yashau/prick`,
  tag `v2026.1213.0`,
  commit `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d`,
  commit date 2026-12-13T22:29:20+05:00.
- Source clone on the host:
  `gh repo clone yashau/prick <scratch>/source/prick -- --depth 1 --branch v2026.1213.0`,
  read-only source inspection only,
  no candidate code built or run on the host.
- Crate artifacts downloaded and checksum-verified inside the guest:
  `https://static.crates.io/crates/prick-exec/prick-exec-2026.1213.0.crate`,
  SHA-256 `b1e0f909ced5303a8d82fad1e5c26e00645efe499d62edee519585c55f5751fc`;
  dependency `https://static.crates.io/crates/prick-core/prick-core-2026.1213.0.crate`,
  SHA-256 `9e73e9328a00d69dfa3e4354a0b1cac9edea8f7ba7c722435d2a156e5642c9ff`.
  The published `prick-exec` archive's `.cargo_vcs_info.json` names
  `sha1` `6ad1a399dda20e8fdf5d40dc6c7684e5220ea82d` and `dirty: true`.
  Guest checksum log:
  `keep/guest-setup/guest-identity-final.log`.
- Tag archive:
  `https://github.com/yashau/prick/archive/refs/tags/v2026.1213.0.tar.gz`,
  downloaded inside the guest,
  measured SHA-256 `14ed28344767dc578d5b429da6158e8cc7013cfe9e4c8b26c60d11170091c1aa`.
  Because `.gitattributes` marks `.github/`,
  `e2e/` and `docs/` with `export-ignore`,
  the tag archive lacks those paths.
  A tar archive of those paths from the host clone at the same tag
  was copied from `Z:\` into the guest and unpacked over the tag checkout
  before the rerun.
  Its `docs/openapi.json` matched the host clone's SHA-256
  `b5e941c0693886e61b9b5dadd65acd8d5bceda81cc8f3cf505a3f00186dfdedb`.
  No candidate source file changed.
- Files inspected to establish the command tree,
  read on the host at tag `v2026.1213.0`:
  `.github/workflows/ci.yml`,
  `.github/workflows/cli-release.yml`,
  `.github/workflows/codeql.yml`,
  `.github/workflows/docs-release.yml`,
  `.github/workflows/pr-title.yml`,
  `Cargo.toml`,
  `Cargo.lock`,
  `mise.toml`,
  `.config/nextest.toml`,
  `.cargo/config.toml`,
  `deny.toml`,
  `rust-toolchain.toml`,
  `crates/prick-exec/Cargo.toml`,
  `crates/prick-exec/src/*.rs`,
  `crates/prick-exec/tests/*.rs`,
  and the published `prick-exec` and `prick-core` manifests.
  No `build.rs` exists in the workspace itself.
  The workspace lockfile includes dependencies that build native code on Windows:
  `aws-lc-sys` `0.47.0`,
  `ring` `0.17.14` and `cc` `1.14.0`.
  The candidate `prick-exec` itself has no build script,
  no native artifact and no generated source.

### Exact top-level commands

Host commands,
run from `~/Monochromatic` through `./node_modules/.bin/launcher exec -- mvm --backend libvirt <verb>`:

- first attempt with a private `virtqemud` as transient user unit `prick-exec-val-virtqemud.service`
  under `/run/user/1000/pe1/r` and `/run/user/1000/pe1/c`,
  with `CPUQuota=200%`,
  `MemoryMax=10G`,
  `TasksMax=1024`,
  `IOWeight=1`,
  `RuntimeMaxSec=10800` and a private `qemu.conf` setting `stdio_handler = "file"`;
  `mvm --backend libvirt list` and `mvm --backend libvirt create --image windows --vcpus 2 --memory 6 prick-exec-val-1`
  were refused by the current listener placement check.
  The private unit was stopped and `/run/user/1000/pe1` removed.
- the guest was then created through the existing shared `mvm-libvirt-session.service`
  started at 2026-12-20T21:35:10-05:00 by another concurrent run,
  with `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 prick-exec-val-1`;
- files moved through the guest's shared folder `Z:\`;
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt exec prick-exec-val-1 -- '<guest command>'`;
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy prick-exec-val-1`;
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`
  and `list --prefix prick-exec-val` to confirm the guest was gone;
- no unit or process started by this run was left behind.
  The shared `mvm-libvirt-session.service` is another run's and was not started or stopped by this run.

Guest setup commands,
not candidate code:

- `setup-base.ps1`:
  downloaded and checksum-verified PowerShell 7.7.1,
  Git for Windows 2.56.1 PortableGit,
  rustup `x86_64-pc-windows-msvc` with rustc `1.100.1` and the `clippy` and `rustfmt` components,
  and the `cargo-nextest` `0.9.152` release archive;
  extracted the published crate and the tag archive.
- `setup-vs.ps1`:
  downloaded and checksum-verified the Visual Studio Build Tools 2022
  bootstrapper and installed the `VCTools` workload with recommended components into `C:\BuildTools`,
  giving MSVC `14.44.35207` `link.exe` and `cl.exe`,
  Windows SDK `10.0.26100.0`,
  CMake `3.31.6-msvc6` in the Build Tools folder,
  and MSBuild.
  No standalone CMake or NASM download ran.
  The workspace runs set `AWS_LC_SYS_PREBUILT_NASM=1`,
  so `aws-lc-sys` used its bundled prebuilt NASM objects.
- `setup-fixture.ps1`:
  created a throwaway repository with 3000 modified files and a dirty
  submodule of 1500 files under `C:\work\pe\fixture-repo`.
  A clean status during setup measured 7952 ms and printed 3001 lines,
  including the submodule line
  `1 .M S.M. 160000 160000 160000 cd9fb2ee2490120b15ad4d75d3dbd9f2d6678745 cd9fb2ee2490120b15ad4d75d3dbd9f2d6678745 sub`.
- `setup-worker.ps1`:
  built the stand-in worker with `cargo build --release` as a path
  dependency on the extracted published `prick-exec-2026.1213.0` crate
  and the extracted published `prick-core-2026.1213.0` crate.

Candidate build and upstream checks,
run inside the guest:

- `cargo fmt --all -- --check` in the tag checkout
  (the upstream `fmt:check:rust` command,
  normally on ubuntu-24.04);
- `cargo nextest run --workspace --all-features --locked`
  (`mise run test:rust`,
  the Windows CI test step);
- `cargo nextest run --package prick-api --test windows_system_proxy --run-ignored only --all-features --locked`
  (`mise run test:rust:system-proxy`,
  the Windows CI extra test step);
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
  (`mise run lint:rust`,
  the Windows CI extra check);
- `cargo test --locked` in the extracted published `prick-exec-2026.1213.0` crate folder.

Consumer-boundary stand-in and harness:

- `cargo build --release` in `C:\work\pe\worker`;
- `pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File C:\work\pe\driver.ps1 ...` once for a single close check,
  then `matrix.ps1` ran the driver for each ending three times.
  `driver.ps1` started a fresh inner `pwsh` session,
  started the stand-in
  as a .NET `Process` with its standard input redirected and held open,
  waited for `ready.txt`,
  recorded process states,
  triggered the ending,
  and polled every tracked process.
- The stand-in worker:
  calls `prick_exec::winjob::Job::create_kill_on_close()`,
  calls the public unsafe `Job::assign(GetCurrentProcess())` with its own process handle before starting any child,
  holds its standard input read end,
  starts plain `git status --porcelain=v2` in `C:\work\pe\fixture-repo`,
  starts itself in `child` mode which starts itself in `grandchild` mode sleeping 600 seconds,
  writes `ready.txt` with the worker,
  git,
  child and grandchild pids,
  reads standard input until end of file,
  logs `pipe_eof` and `dropping_job`,
  and drops the `Job`.

### Commands the runs reached

- Cargo invoked `rustc`,
  `link.exe`,
  `lib.exe`,
  proc-macro helper programs,
  CMake,
  MSVC `cl.exe`,
  and the build scripts of registry dependencies including `aws-lc-sys` and `ring`.
  `prick-exec` itself has no build script.
- The upstream `prick-exec` tests started the `prick-exec-child` fixture,
  `cmd.exe` batch shims,
  temporary files and ACLs,
  and `prick_exec::run` including its own job creation and spawn-then-assign path.
  The workspace tests also started mock HTTP servers and wiremock fixtures.
- The stand-in called Win32 job object APIs through `prick-exec` and
  `GetCurrentProcess` through its own `windows-sys` `0.61.2` dependency,
  and `std::process::Command` for `git.exe`,
  its child and grandchild.
- The PowerShell harness used .NET process and pipe APIs,
  `Get-CimInstance Win32_Process`,
  `Stop-Process -Force`,
  and `pwsh`.
- Network endpoints reached inside the guest:
  `static.crates.io` and `index.crates.io` for crate sources,
  `static.rust-lang.org` for rustup and toolchains,
  `github.com`,
  `release-assets.githubusercontent.com` and `objects.githubusercontent.com`
  for PowerShell,
  Git for Windows,
  the tag archive and the nextest release archive,
  `aka.ms` for the Build Tools bootstrapper,
  and `download.visualstudio.microsoft.com` and Microsoft update endpoints the Build Tools installer used.
  No host network call was made by candidate code.

### Isolation, limits and policy

- One local `libvirt` Windows guest named `prick-exec-val-1`,
  made through `mvm` with 2 vCPUs and 6 GiB of memory,
  and destroyed by name through `mvm` at 2026-12-20T22:29:00-05:00.
- Guest image:
  the cached `template-windows.qcow2`,
  SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`
  measured on the host before the guest was made
  (`keep/host/image-sha256.txt`).
- The guest working folder was `C:\work\pe` on the guest's own disk.
  No credentials,
  host home folder or repository mount were exposed to the guest;
  files moved through `Z:\`.
- Host commands ran in `systemd-run --user --scope --slice=agent-work.slice` scopes with `--expand-environment=no`,
  `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight` and `RuntimeMaxSec` sized to the command.
- Wall-clock bounds inside the guest were per step,
  with a deadline for each command;
  long guest work ran detached and was polled by its logs.
- Success,
  failure,
  cleanup and stop conditions:
  every guest command's exit status and output were recorded;
  every test and boundary failure kept its whole output under `keep/`;
  the guest was destroyed by name and `mvm list` confirmed it gone;
  the private daemon unit this run started was stopped and `/run/user/1000/pe1` removed;
  no process or unit this run started was left behind.
- No process,
  guest,
  script or command of this run was published anywhere;
  nothing was posted to GitHub or another service.

## Host failures and diagnoses

- Private session daemon refused:
  `mvm --backend libvirt list` with the private daemon not running tried
  to start `mvm-libvirt-session.service` and the command guard refused
  that `systemd-run` call because it lacked `TasksMax`,
  `CPUQuota` and `RuntimeMaxSec` (`keep/host/mvm-list-before.txt` and the earlier log).
  A private `virtqemud` unit was then started in `agent-work.slice`,
  and `mvm --backend libvirt create` refused it with
  `Cannot safely start a libvirt guest. Listener /run/user/1000/pe1/r/libvirt/virtqemud-sock has PID 3058913 in
  .../agent-work.slice/prick-exec-val-virtqemud.service. Cannot check mvm-libvirt-session.service.` Diagnosis:
  the current `mvm` listener placement check requires the listener to belong to `mvm-libvirt-session.service`,
  so the private daemon workaround from the troubleshooting record is refused by current `main`.
  The private unit was stopped and `/run/user/1000/pe1` removed.
  The guest was then created through the existing shared
  `mvm-libvirt-session.service` started by another concurrent run at 21:35:10.
  That unit had full host uid mapping and two other guests were running;
  this run did not start or stop that unit.
  Logs:
  `keep/host/mvm-create.log` and `keep/host/mvm-create-attempt-2.log`.
- Intermittent guest-agent timeouts:
  `mvm --backend libvirt exec` for a PowerShell identity command and for
  `cmd /c echo hello` hung until the scope deadline,
  with `Terminated` at 120 s and 180 s
  (`keep/host/guest-identity-probe.log` and `keep/host/guest-exec-hello.log`).
  A later `mvm exec` failed because `virsh` did not finish a
  `guest-exec-status` call within 90 s and `mvm` read the daemon as not answering
  (`keep/host/guest-exec-hello-2.log`),
  and direct `virsh qemu-agent-command guest-ping` timed out at 21:54:56 and 21:55:36
  (`keep/host/guest-ping-direct.log` and `keep/host/guest-status-328.log`).
  Later direct probes and `mvm exec` answered and all remaining work ran.
  Diagnosis:
  not established beyond an unresponsive guest agent during a period when
  six other Windows guests and their QEMU processes shared two host CPUs
  and a shared 10 GiB session-unit cap;
  the guest agent was responsive before some stalls and after them.
  The two setup launch commands using detached `Start-Process` also hit
  their scope deadlines with empty console logs while the guest-side setup logs showed both scripts ran
  (`keep/guest-setup/launch-setup.log` and `keep/guest-setup/setup-vs.log`,
  `setup-base.log`);
  that launch stall is recorded as the same guest-agent symptom,
  not as a candidate failure.
- First fixture creation failure:
  `setup-fixture.ps1` stopped at `git submodule add` with `Cloning into 'C:/work/pe/fixture-repo/sub'...`
  (`keep/guest-setup/setup-fixture.log`).
  Diagnosis:
  the script had `$ErrorActionPreference = 'Stop'` and did not set
  `GIT_ALLOW_PROTOCOL=file` before the file submodule clone.
  Setting `$ErrorActionPreference = 'Continue'` and `$env:GIT_ALLOW_PROTOCOL = 'file'` fixed the fixture;
  the rerun added the submodule and printed 3001 status lines.
- First worker build stopped at `Updating crates.io index`:
  `setup-worker.ps1` used `$ErrorActionPreference = 'Stop'` while piping cargo's stderr through `ForEach-Object`,
  so native command stderr ended the script
  (`keep/guest-setup/setup-worker.log`).
  Changing `$ErrorActionPreference` to `Continue` let the build finish with exit 0.
- First workspace test run failed 4 tests in `prick-api::contract`:
  all four panicked at `crates/prick-api/tests/contract.rs:215`
  with `crates\prick-api\../../docs/openapi.json must be readable:
  The system cannot find the path specified. (os error 3)`.
  Full output:
  `keep/upstream-tests/first-run-failed/workspace-nextest.err`.
  Diagnosis:
  the GitHub tag archive applies the repository's `.gitattributes` `export-ignore` entries and omits `docs/`,
  `.github/` and `e2e/`.
  Unpacking those paths from the host clone at the same tag restored `docs/openapi.json`,
  and the rerun passed all 866 tests with 1 skipped.
  No candidate source changed.
- The stand-in worker's first build and all later consumer runs had no failure.
  The early `mvm exec` host timeouts besides those recorded above had no candidate test or consumer failure.

## Runs and observations

### Guest identity and tool versions

Measured inside the guest
(`keep/guest-setup/guest-identity-final.log`):

- Windows:
  `Microsoft Windows Server 2025 Standard Evaluation`,
  version `10.0.26100`,
  build `26100`,
  64-bit,
  2 logical processors,
  `6143` MB visible memory,
  `24764788736` bytes free on `C:` before setup.
- Session user:
  `nt authority\system`;
  Cargo home was `C:\WINDOWS\system32\config\systemprofile\.cargo`.
- PowerShell:
  `7.7.1`.
- Git:
  `git version 2.56.1.windows.2`.
- Rust:
  `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  `cargo 1.100.1 (3acc79c0c 2026-11-05)`.
- cargo-nextest:
  `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)`.
- Build tools:
  Visual Studio Build Tools 2022 VCTools with MSVC `14.44.35207` and Windows SDK `10.0.26100.0`;
  CMake `3.31.6-msvc6` found at `C:\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe`.
- Checked download hashes inside the guest:
  PowerShell zip `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`;
  PortableGit `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`;
  rustup `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`;
  nextest archive `0384fc89a5a547d4fd5e183fcc101d31dba2837feafd8e64d5ea003a0ddb1941`;
  `prick-exec` crate `b1e0f909ced5303a8d82fad1e5c26e00645efe499d62edee519585c55f5751fc`;
  `prick-core` crate `9e73e9328a00d69dfa3e4354a0b1cac9edea8f7ba7c722435d2a156e5642c9ff`;
  tag tar `14ed28344767dc578d5b429da6158e8cc7013cfe9e4c8b26c60d11170091c1aa`;
  Build Tools bootstrapper `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`.
  Stand-in executable SHA-256:
  `17ba840ca5e6efc34e8f31c6783b6776572e83e7a55029105d6118cb73c93a4a`
  (`keep/consumer-boundary/stand-in-sha256.txt`).

### Upstream CI inventory and Windows x64 validation

Upstream CI workflows at tag `v2026.1213.0`:

- `.github/workflows/ci.yml`:
  `rust-fmt` and `rust-lint` on `ubuntu-24.04`;
  `rust-test` matrix on `ubuntu-24.04`,
  `macos-15` and `windows-2025` running `mise run test:rust`,
  then on Windows `mise run test:rust:system-proxy` and `mise run lint:rust`,
  and on ubuntu `mise run test:doc`;
  `rust-deny` on `ubuntu-24.04`;
  `rust-miri` on `ubuntu-24.04`,
  gated on `prick-core`;
  `fuzz` on `ubuntu-24.04`,
  with `ci.yml:171-174` stating `prick-exec` and `prk` are never fuzzed;
  `js-check`,
  `docs-check`,
  `e2e`,
  `workflows`,
  `version-sync` and `ci-ok` on `ubuntu-24.04`.
- `.github/workflows/cli-release.yml`:
  tag or dispatch release build and publish workflow.
- `.github/workflows/docs-release.yml`:
  tag or dispatch documentation deploy workflow.
- `.github/workflows/codeql.yml`:
  `analyze` on `ubuntu-24.04`.
- `.github/workflows/pr-title.yml`:
  `lint` on `ubuntu-24.04`.

Runs on the tag checkout in `C:\work\pe\src\prick-2026.1213.0`
(workspace version `0.0.0-dev`,
as the tag repository builds it before release stamping):

- `cargo fmt --all -- --check`:
  exit 0,
  2206 ms (`keep/upstream-tests/workspace-fmt-check.err`).
- `cargo nextest run --workspace --all-features --locked`:
  first run exit 100 at 374013 ms with the four `prick-api::contract` failures recorded above.
  After restoring `docs/`,
  `.github/` and `e2e/` from the tag clone,
  rerun exit 0 at 18151 ms,
  `Summary [ 16.759s] 866 tests run: 866 passed, 1 skipped`
  (`keep/upstream-tests/rerun/workspace-nextest-rerun.err`
  and `keep/upstream-tests/rerun/rerun-summary.txt`).
  The one skipped test is the ignored `prick-api::windows_system_proxy` test,
  run separately next.
- `cargo nextest run --package prick-api --test windows_system_proxy --run-ignored only --all-features --locked`:
  exit 0,
  41067 ms,
  `Summary [ 0.081s] 1 test run: 1 passed, 0 skipped`
  (`keep/upstream-tests/workspace-system-proxy.err`).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`:
  exit 0,
  48793 ms (`keep/upstream-tests/workspace-clippy.err`).
- `cargo test --locked` in the published extracted `prick-exec-2026.1213.0` crate:
  exit 0,
  21753 ms;
  62 unit tests passed,
  `src/bin/child.rs` 0 passed,
  `tests/launch.rs` 9 passed,
  `tests/unix_exec.rs` 0 passed (Unix-only code compiles empty on Windows),
  `tests/windows_batch.rs` 10 passed,
  `tests/windows_owner_only.rs` 2 passed,
  doc-tests 0 passed,
  each `test result: ok`
  (`keep/upstream-tests/published-prick-exec-test.out` and `.err`).
  The upstream tests do not call `Job::assign` directly or exercise a grandchild under kill-on-close;
  this run's stand-in covers that gap.

Suites left out and why:

- `cargo test --workspace --doc --locked` (`mise run test:doc`):
  runs doctests for the workspace,
  a CI step on `ubuntu-24.04` only while `ci.yml` says doc tests are
  platform independent and running them three times buys nothing;
  `prick-exec`'s own doc-tests ran on Windows in the published crate command above with 0 tests,
  and doctests do not exercise the Windows job-object path.
- `cargo deny check` (`mise run deny`,
  `rust-deny` on ubuntu-24.04):
  reads the lockfile for licences,
  bans,
  advisories and sources;
  runs no compiled code and cannot touch job creation,
  self-assignment or kill-on-close behaviour.
- `cargo miri nextest run --package prick-core` (`mise run miri`):
  ubuntu-only,
  gated on `prick-core`,
  and `docs/contributing/testing.mdx:137-145` says miri cannot reach `prick-exec`'s `unsafe` Win32 FFI;
  it cannot touch job creation,
  assignment or end behaviour.
- `cargo test --manifest-path fuzz/Cargo.toml --lib --locked`
  (`mise run test:fuzz`) and the fuzz targets:
  ubuntu-only and `ci.yml:171-174` states `prick-exec` and `prk` are never fuzzed;
  cannot touch the Windows job-object use.
- The `ubuntu-24.04` and `macos-15` matrix legs of `mise run test:rust`:
  the candidate path is `cfg(windows)` native job-object code,
  and this validation is scoped to Windows x64;
  those legs cannot run `winjob.rs`.
- `js-check`,
  `docs-check`,
  `e2e`,
  `workflows`,
  `version-sync` and `ci-ok` jobs:
  ubuntu-only JavaScript,
  docs,
  workflow,
  version and browser checks with no Windows job-object path.
- `cli-release.yml`,
  `docs-release.yml`,
  `codeql.yml` and `pr-title.yml`:
  release publishing,
  docs deploy,
  ubuntu code analysis and pull-request title checks;
  not default Windows x64 test checks,
  and publishing or workflow dispatch was forbidden for this run.

### Consumer-boundary stand-in and harness

- Fixture repository:
  `C:\work\pe\fixture-repo` with 3000 modified files and a dirty submodule `sub` whose repository holds 1500 files.
  `git status --porcelain=v2` returned 3001 lines including the dirty submodule line during setup
  (`keep/guest-setup/setup-fixture.log`).
- Stand-in source and manifest are kept at `keep/consumer-boundary/stand-in/main.rs`,
  `Cargo.toml` and `Cargo.lock`.
  It depends on the verified published `prick-exec` `2026.1213.0` and
  `prick-core` `2026.1213.0` sources and on `windows-sys` `0.61.2`.
  The resolved tree also holds `base64`,
  `percent-encoding`,
  `serde`,
  `sha2`,
  `secrecy`,
  `thiserror`,
  `which`,
  `zeroize`,
  `windows-link`,
  `syn`,
  `quote`,
  `proc-macro2` and their transitive entries
  (`keep/guest-setup/setup-worker.log`).
- Every run's `worker.log` records in order:
  `worker_start pid=...`,
  `job_created kill_on_close=true`,
  `job_assigned_current pid=...`,
  `git_spawned pid=...`,
  `child_spawned pid=...`,
  `ready_written ...`,
  `pipe_eof`,
  `dropping_job pid=...`.
  No run logged `job_dropped`,
  because closing the worker's only job handle with the worker itself
  assigned terminates the worker inside `drop(job)` before the next log line,
  which is the expected kill-on-close effect on the worker itself.
- `driver.ps1` started one fresh inner `pwsh` per run,
  opened the stand-in with `RedirectStandardInput = $true`,
  recorded its tracked processes,
  and for each run:
  wrote `trigger.txt` for pipe close or normal exit,
  or called `Stop-Process -Id <inner pwsh pid> -Force` from the driver process for the external kill;
  then polled every tracked pid every 5 ms up to 30 s,
  scanned new processes named `pe-worker.exe`,
  `git*.exe` and `pwsh.exe` every 120 ms,
  and wrote `result.txt`.
  The worker returned from `ready.txt` and `processes.log`;
  process roles come from the ready file where the scan missed a short-lived name.
- `AliveAtTrigger` was read just before the ending action.
  An `alive_at_trigger=False` process had already ended before the ending;
  its `ended_ms_after_ending` is the first poll after the ending that found it gone,
  not its total lifetime.

### Consumer-boundary results

In the matrix and in the extra single close check,
no process outlived an ending:
every `result.txt` has `worker_tree_survivors=none` and `marker_survivors=none`,
no `SURVIVED` line appeared,
and the guest-wide scan after the matrix found zero `pe-worker.exe`,
`git*.exe` or `pwsh.exe` processes
(`keep/consumer-boundary/guest-leftover-scan.log`).

Per-run logs are under `keep/consumer-boundary/matrix-output/<ending>-run-<n>/`.
The extra single close check is `keep/consumer-boundary/single-close-attempt-1.log`.

#### Pipe close

Run 1,
ending start `2026-12-21T03:27:32.9683259Z`:

- inner pwsh,
  pid 6028,
  alive at trigger,
  ended 368 ms after,
  after the driver wrote `done.txt`.
- worker,
  pid 2520,
  alive at trigger,
  ended 59 ms after.
- child,
  pid 2348,
  alive at trigger,
  ended 59 ms after.
- grandchild,
  pid 2844,
  alive at trigger,
  ended 59 ms after.
- git,
  pid 3000,
  not alive at trigger,
  gone by 29 ms after.
- `worker.log`:
  assigned before spawning;
  `pipe_eof` and `dropping_job` at 1797823653020,
  320 ms after the ready write.
- `inner.log`:
  trigger seen `03:27:33.011`,
  pipe closed `03:27:33.020`,
  inner exit `03:27:33.310`.

Run 2,
ending start `2026-12-21T03:27:34.4567560Z`:

- inner pwsh,
  pid 3916,
  alive at trigger,
  ended 342 ms after,
  after `done.txt`.
- worker,
  pid 5824,
  alive at trigger,
  ended 74 ms after.
- child,
  pid 4608,
  alive at trigger,
  ended 74 ms after.
- grandchild,
  pid 4300,
  alive at trigger,
  ended 74 ms after.
- git,
  pid 992,
  not alive at trigger,
  gone by 43 ms after;
  the scan had not caught its name,
  so its name is `unknown` and its pid comes from `ready.txt`.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823654522.
- `inner.log`:
  trigger seen `03:27:34.513`,
  pipe closed `03:27:34.522`,
  inner exit `03:27:34.782`.

Run 3,
ending start `2026-12-21T03:27:35.9332610Z`:

- inner pwsh,
  pid 3364,
  alive at trigger,
  ended 387 ms after,
  after `done.txt`.
- worker,
  pid 5408,
  alive at trigger,
  ended 71 ms after.
- child,
  pid 5456,
  alive at trigger,
  ended 71 ms after.
- grandchild,
  pid 1988,
  alive at trigger,
  ended 71 ms after.
- git,
  pid 4164,
  not alive at trigger,
  gone by 17 ms after.
- git child,
  pid 1956,
  not alive at trigger,
  gone by 17 ms after.
- git child,
  pid 5860,
  not alive at trigger,
  gone by 17 ms after.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823655998.
- `inner.log`:
  trigger seen `03:27:35.989`,
  pipe closed `03:27:35.999`,
  inner exit `03:27:36.286`.

Extra single close check before the matrix,
ending start `2026-12-21T03:27:18.4010443Z`:

- inner pwsh,
  pid 5188,
  alive at trigger,
  ended 344 ms after,
  after `done.txt`.
- worker,
  pid 4196,
  alive at trigger,
  ended 78 ms after.
- git,
  pid 2008,
  alive at trigger,
  ended 78 ms after.
- git child,
  pid 3232,
  alive at trigger,
  ended 78 ms after.
- child,
  pid 1604,
  alive at trigger,
  ended 78 ms after.
- grandchild,
  pid 3828,
  alive at trigger,
  ended 78 ms after.
- `worker.log`:
  assigned before spawning;
  `pipe_eof` at 1797823638467 and `dropping_job` at 1797823638468.
- `inner.log`:
  trigger seen `03:27:18.456`,
  pipe closed `03:27:18.468`,
  inner exit `03:27:18.730`.

#### PowerShell normal exit

Run 1,
ending start `2026-12-21T03:27:37.6423597Z`:

- inner pwsh,
  pid 5464,
  alive at trigger,
  ended 99 ms after.
- worker,
  pid 1916,
  alive at trigger,
  ended 99 ms after.
- child,
  pid 6128,
  alive at trigger,
  ended 99 ms after.
- grandchild,
  pid 5724,
  alive at trigger,
  ended 99 ms after.
- git,
  pid 5612,
  not alive at trigger,
  gone by 31 ms after;
  name `unknown` in the scan,
  pid from `ready.txt`.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823657737.
- `inner.log`:
  trigger seen `03:27:37.713`,
  normal exit `03:27:37.720`.

Run 2,
ending start `2026-12-21T03:27:39.0006941Z`:

- inner pwsh,
  pid 3172,
  alive at trigger,
  ended 72 ms after.
- worker,
  pid 5364,
  alive at trigger,
  ended 72 ms after.
- child,
  pid 6108,
  alive at trigger,
  ended 72 ms after.
- grandchild,
  pid 6052,
  alive at trigger,
  ended 72 ms after.
- git,
  pid 5876,
  not alive at trigger,
  gone by 17 ms after.
- git child,
  pid 2492,
  not alive at trigger,
  gone by 17 ms after.
- git child,
  pid 5304,
  not alive at trigger,
  gone by 17 ms after.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823659066.
- `inner.log`:
  trigger seen `03:27:39.040`,
  normal exit `03:27:39.047`.

Run 3,
ending start `2026-12-21T03:27:40.5398467Z`:

- inner pwsh,
  pid 4792,
  alive at trigger,
  ended 67 ms after.
- worker,
  pid 1660,
  alive at trigger,
  ended 67 ms after.
- child,
  pid 3184,
  alive at trigger,
  ended 67 ms after.
- grandchild,
  pid 6064,
  alive at trigger,
  ended 67 ms after.
- git,
  pid 3692,
  not alive at trigger,
  gone by 23 ms after;
  name `unknown` in the scan,
  pid from `ready.txt`.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823660601.
- `inner.log`:
  trigger seen `03:27:40.570`,
  normal exit `03:27:40.587`.

#### External PowerShell kill

Run 1,
ending start `2026-12-21T03:27:41.8871402Z`,
killed inner pwsh pid 3768 with `Stop-Process -Force` from the driver:

- inner pwsh,
  pid 3768,
  alive at trigger,
  ended 16 ms after.
- worker,
  pid 3644,
  alive at trigger,
  ended 16 ms after.
- child,
  pid 824,
  alive at trigger,
  ended 16 ms after.
- grandchild,
  pid 5160,
  alive at trigger,
  ended 16 ms after.
- git,
  pid 4024,
  not alive at trigger,
  gone by 16 ms after.
- git child,
  pid 3540,
  not alive at trigger,
  gone by 16 ms after.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823661903.

Run 2,
ending start `2026-12-21T03:27:43.3015102Z`,
killed inner pwsh pid 4556:

- inner pwsh,
  pid 4556,
  alive at trigger,
  ended 15 ms after.
- worker,
  pid 3652,
  alive at trigger,
  ended 15 ms after.
- child,
  pid 5900,
  alive at trigger,
  ended 15 ms after.
- grandchild,
  pid 220,
  alive at trigger,
  ended 15 ms after.
- git,
  pid 4608,
  not alive at trigger,
  gone by 15 ms after.
- git child,
  pid 5504,
  not alive at trigger,
  gone by 15 ms after.
- git child,
  pid 3568,
  not alive at trigger,
  gone by 15 ms after.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823663316.

Run 3,
ending start `2026-12-21T03:27:44.7661839Z`,
killed inner pwsh pid 5312:

- inner pwsh,
  pid 5312,
  alive at trigger,
  ended 19 ms after.
- worker,
  pid 5064,
  alive at trigger,
  ended 37 ms after.
- child,
  pid 2424,
  alive at trigger,
  ended 37 ms after.
- grandchild,
  pid 5280,
  alive at trigger,
  ended 37 ms after.
- git,
  pid 5672,
  not alive at trigger,
  gone by 19 ms after.
- git child,
  pid 3732,
  not alive at trigger,
  gone by 19 ms after.
- `worker.log`:
  `pipe_eof` and `dropping_job` at 1797823664793.

### Survivors and cleanup

- No process outlived any ending in any of the nine matrix runs or the extra single close check.
- Every worker,
  child and grandchild alive at an ending ended within the poll times above:
  59 to 74 ms for the matrix pipe-close runs,
  78 ms for the extra pipe-close check,
  67 to 99 ms for normal exit,
  15 to 37 ms for external kill.
- In every run where Git's process was not alive at the trigger,
  it had finished before the ending action;
  the extra pipe-close check had Git's `status --porcelain=v2` process and
  its submodule child alive at the ending and both ended within 78 ms.
- The guest-wide scan after the matrix found no `pe-worker.exe`,
  `git*.exe` or `pwsh.exe` process.
- Guest destroy by name exited 0 at 2026-12-20T22:29:00-05:00,
  reported `VM prick-exec-val-1 destroyed`,
  and `mvm --backend libvirt list --prefix prick-exec-val` answered `no VM begins this round's prefix`
  (`keep/host/mvm-destroy.log`,
  `keep/host/mvm-list-after-destroy.log`,
  `keep/host/mvm-list-prefix-after-destroy.log`).
- The private daemon unit this run started was stopped,
  `/run/user/1000/pe1` was removed,
  and no process or unit this run started was left.
  The shared `mvm-libvirt-session.service` belongs to another run and was left running.

## Evidence limits and what was not done

- Only one finalist,
  `prick-exec` `2026.1213.0`,
  was validated here.
  No scoring,
  weighting,
  sensitivity,
  ranking or comparison with another finalist ran,
  and no recommendation is made.
- Only one Windows Server 2025 Standard Evaluation build 26100 x64 guest was used,
  with PowerShell 7.7.1,
  Git 2.56.1,
  rustc 1.100.1,
  cargo 1.100.1 and cargo-nextest 0.9.152.
  Guest commands ran as `nt authority\system`,
  not as an interactive user.
- The workspace build used `AWS_LC_SYS_PREBUILT_NASM=1` and the CMake
  bundled with Visual Studio Build Tools because standalone NASM was not installed.
  That setting affects the dependency `aws-lc-sys` used by `prick-api`,
  not `prick-exec`;
  the Windows CI runner has NASM available and this run did not reproduce that one build input.
- The tag archive was completed with `docs/`,
  `.github/` and `e2e/` from the tag clone because `export-ignore` removed them.
  The first failing test output is kept under `keep/upstream-tests/first-run-failed/`.
- The stand-in is a made-up worker for this validation,
  not the shipped `async-prompt` worker.
  Its pipe is the .NET `Process.StandardInput` anonymous pipe;
  the design's eventual PowerShell hook pipe creation and lifetime were not exercised beyond that pipe.
- In the matrix runs Git's status process and its children had finished
  before the ending action;
  only the extra single pipe-close check had Git and its child alive at the ending.
  The process scan sampled every 120 ms and may have missed a short-lived Git child,
  and several Git pids are named `unknown` because the name scan missed them while the ready file retained the pid.
- The external PowerShell kill was `Stop-Process -Id <pid> -Force` from another PowerShell process
  (`TerminateProcess`),
  not a console control event or a window close from a terminal emulator.
  No real Windows Terminal or OdyTTY console host was driven.
- The stand-in assigns itself before spawning children as the owner chose;
  the spawn-to-assignment race in `prick_exec::run` was not relevant to
  that topology and was not probed separately.
  An abrupt kill of the worker itself and a PowerShell host already inside a restrictive nested job were not probed.
- The host shared `mvm-libvirt-session.service` was started by another
  run and carried other guests during this validation.
  Intermittent guest-agent unresponsiveness occurred before and during
  setup and is recorded above without a proven root cause.
- The libvirt listener workaround in the troubleshooting record is refused by current `mvm` listener placement checks;
  this run used the existing shared unit instead and did not change host configuration.
- No second-vendor or second-agent reviewer checked this record.
  The record is unapproved and non-final.

## Terminal state of this record

- Finalist validation for `prick-exec` `2026.1213.0` on Windows x64:
  upstream workspace format,
  nextest with the ignored proxy test run separately,
  clippy and the published crate tests passed after restoring the export-ignored tag paths;
  the consumer boundary with pipe close,
  PowerShell normal exit and external PowerShell kill had no process outlive an ending in any run.
- Recommendation:
  none.
- Score:
  not applicable.
- The project declares completion (rule `SGO`).
