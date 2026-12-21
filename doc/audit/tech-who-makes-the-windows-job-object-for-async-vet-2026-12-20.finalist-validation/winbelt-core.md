# Finalist validation: `winbelt-core` 0.4.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Execution manifest

Written 2026-12-20T21:34:51-05:00 before the first guest command,
and amended at 2026-12-20T22:35:07-05:00 with the commands,
endpoints and deviations the runs reached.
The manifest states every command,
write,
subprocess,
network endpoint and native boundary this run reached.

### Candidate and source pin

- Candidate:
  `winbelt-core` `0.4.0`,
  source repository [`LexianLix/WinBelt`](https://github.com/LexianLix/WinBelt),
  crates.io crate `winbelt-core` version `0.4.0`.
- Clone origin:
  `https://github.com/LexianLix/WinBelt`,
  cloned on the host with `gh repo clone LexianLix/WinBelt <scratch>/source/WinBelt -- --depth 1`.
- Revision:
  clone HEAD commit `a6d42a71b9577446c22da7bdbaccac6d4f6a40e0`,
  dated 2026-12-20T22:12:57+08:00,
  subject `docs: lead both READMEs with a reproducible Windows pipeline demo and quick start`.
  Tag `v0.4.0` points at commit `7f37175f7e6b77919ded7342727c003956134391`
  as reported by `git ls-remote --tags origin`.
- Published crate:
  `winbelt-core-0.4.0.crate` downloaded from `https://static.crates.io/crates/winbelt-core/winbelt-core-0.4.0.crate`,
  SHA-256 `7c708616795cf0a3f3ca339ba4fa5d41a18ef7ebe846286ff853ff73aaf5c86f`,
  matching the crates.io checksum recorded in the parent vet report.
  The archive's `.cargo_vcs_info.json` records `git.sha1 = "ab2dbb99233461b416256b50141ddfda308d38b8"` and
  `path_in_vcs = "crates/winbelt-core"`.
- Source checksums read from the host clone:
  `Cargo.toml` SHA-256 `0c62f24ada9c14b01b91913106a94e0d52c54dc20e51fb231e388cc7c8a22529`;
  `crates/winbelt-core/Cargo.toml` SHA-256 `623e9600a655aaa029aae7de43ce0ff3bbb234ff4dd36232581b4ddbff07d44f`;
  `crates/winbelt-core/src/job.rs` SHA-256 `32327972fe7a562f55338724a4c49c9f084626fe5b019b9e52cddca6706663c6`;
  `crates/winbelt-core/src/lib.rs` SHA-256 `2b79c0df15e337376078b9a47f67737da6e6d5a02bf037b929e330a2a4a49df6`;
  `.github/workflows/ci.yml` SHA-256 `6f2162ed1eb7f5ca19219206c8f3f99320a0e4532200c84c5efa802d80cc3037`;
  `scripts/test-installer.ps1` SHA-256 `f2cc4fa318aca3ac0bc50d467ee45e3bae8c2c9bf04038db40bb9aae23b7f057`;
  `install.ps1` SHA-256 `2a12648afe4970d8b786c284c944d6006c27d66f8bb3e77011598ee4bca9ea42`;
  `LICENSE` SHA-256 `35902660b7304f975225fc76966bee08d229407cbb11b8c6ef12636d9515ffae`.
  `diff -rq` between the extracted published crate `src` and the clone's
  `crates/winbelt-core/src` reported no difference.
- Licence:
  MIT (`LICENSE:1-3`,
  workspace `Cargo.toml` `license = "MIT"`).

### Files inspected to establish the command tree

- Root `Cargo.toml`:
  five workspace members and dependency versions.
- `crates/winbelt-core/Cargo.toml`:
  package manifest and five direct dependencies `encoding_rs`,
  `serde`,
  `thiserror`,
  `toml` and `windows` `0.61`.
- `crates/winbelt-core/src/lib.rs`,
  `job.rs` and the sibling modules `capture.rs`,
  `config.rs`,
  `encoding.rs`,
  `lock.rs`,
  `path.rs`,
  `process.rs`:
  module exports and the complete `ProcessJob` implementation.
- `Cargo.lock`:
  resolved dependency graph,
  including `windows` `0.61.3`
  and the `windows-*` crates.
- `.github/workflows/ci.yml`:
  the only workflow,
  with jobs `check-and-test` on `windows-latest` and tag-only `release`.
- `scripts/test-installer.ps1` and `install.ps1`:
  the offline installer check
  and the installer it exercises with stand-in functions.
- `scripts/bench-stream.py`:
  release-only benchmark script.
- Unit and integration tests under `crates/**/tests` and `#[cfg(test)]` modules in `crates/**/src`.
- `crates/winbelt-shell/src/executor.rs`,
  `crates/winbelt-sandbox/src/{sandbox,appcontainer,pty_bg,mcp_wrap}.rs`:
  workspace consumers of `ProcessJob`.
- `rg --files crates scripts .github packaging`:
  no `build.rs`,
  no proc-macro target,
  no fuzzing,
  mutation or coverage configuration,
  and one binary target `winbelt` in `crates/winbelt-cli/Cargo.toml`.

### Guest image, environment and ceilings

- Guest image:
  `mvm --backend libvirt create --image windows` from the cached `template-windows.qcow2` with SHA-256
  `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`.
- Guest name:
  `jobobject-winbelt-core-validate-1`,
  with `--vcpus 2` and `--memory 6`.
- Guest operating system:
  to be read in the guest;
  previous Windows guests on this image ran Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0.
- Guest tools planned:
  PowerShell `7.7.1` with PSReadLine `2.4.5` and .NET,
  Git for Windows,
  Rust stable `x86_64-pc-windows-msvc`,
  Visual Studio Build Tools 2024 with MSVC and Windows SDK,
  and `vc_redist.x64.exe`.
- Host boundaries:
  guest create,
  execution,
  guest file transfer and guest destruction run through `./node_modules/.bin/launcher exec -- mvm --backend libvirt`.
  Host commands run in `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
  with `CPUQuota=200%`,
  `MemoryMax=2G`,
  `TasksMax=512`,
  `IOWeight=1` and a `RuntimeMaxSec` bound.
  Scratch is under `${HOME}/temp/agent/validate-windows-job-object-winbelt-core-1-scratch`.
  Files enter the guest through the shared folder `Z:\`,
  because `mvm push` and `mvm pull` mishandle drive-letter guest paths
  (issue 7137).
- Guest working folder:
  `C:\validate`,
  containing `winbelt`,
  `standin`,
  `repo`,
  `logs`,
  `final-close`,
  `final-exit` and `final-kill`.
- Ceilings:
  guest create scope 600 s;
  guest setup build tools 2400 s;
  upstream checks 3600 s;
  consumer controller 300 s or 600 s;
  each guest download or setup command at most 30 minutes;
  each process wait in the consumer harness 10 s.
- Credential,
  environment,
  home and repository policy:
  no host credentials sent,
  no host home-directory mount in the guest,
  no repository mount in the guest;
  the guest shared folder is the only transfer route into the guest;
  guest network is used only for tooling downloads and crates.io dependencies with no credentials sent.
  The guest is a local `libvirt` guest created and destroyed through `mvm`;
  if a private libvirt daemon is needed it is this run's own and is stopped with its runtime folder removed at the end.

### Exact commands planned

Host commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/winbelt-core.md
gh repo clone LexianLix/WinBelt <scratch>/source/WinBelt -- --depth 1
curl -fsSL -A monochromatic-vet https://static.crates.io/crates/winbelt-core/winbelt-core-0.4.0.crate -o <scratch>/source/winbelt-core-0.4.0.crate
./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 jobobject-winbelt-core-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt push jobobject-winbelt-core-validate-1 <scratch>/guest-files/<file> /<file>
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec jobobject-winbelt-core-validate-1 -- '<guest command>'
./node_modules/.bin/launcher exec -- mvm --backend libvirt pull jobobject-winbelt-core-validate-1 /<file> <scratch>/keep/evidence/<file>
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-winbelt-core-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt list
```

Guest setup commands planned,
with files copied from `Z:\` into `C:\validate` before running:

- PowerShell `7.7.1` archive installation into `C:\pwsh`.
- Portable Git installation into `C:\git`.
- Rust stable `x86_64-pc-windows-msvc` installation through `rustup-init.exe`,
  plus `clippy` and `rustfmt` components.
- Visual Studio Build Tools workload `Microsoft.VisualStudio.Workload.VCTools`
  with recommended components and `vc_redist.x64.exe`.
- Throwaway repository setup with modified files and a submodule.

Guest upstream checks planned in `C:\validate\winbelt`:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/winbelt-core.md
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File scripts/test-installer.ps1
cargo test --workspace -- --nocapture
```

Guest consumer boundary commands planned in `C:\validate\standin`:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/winbelt-core.md
cargo build --release
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-close -OutRoot C:\validate\logs\final-close -Modes close -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-exit -OutRoot C:\validate\logs\final-exit -Modes exit -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-kill -OutRoot C:\validate\logs\final-kill -Modes kill -Runs 4
```

### Commands the tree could reach

- Cargo invokes `rustc`,
  `cargo-clippy`,
  `rustfmt`,
  `rustdoc` and the Visual Studio linker `link.exe`
  for `x86_64-pc-windows-msvc`.
  The candidate workspace has no build script,
  proc macro or downloaded binary.
- `cargo test --workspace` builds and runs unit tests of `winbelt-core`,
  `winbelt-shell`,
  `winbelt-sandbox`,
  `winbelt-desktop` and `winbelt-cli`,
  plus integration binaries `e2e` and `streaming`,
  which start the built `winbelt.exe` and use `cmd.exe` or shell commands
  in temporary fixtures and work with named pipes and sessions.
- `scripts/test-installer.ps1` overrides `Invoke-RestMethod`,
  `Invoke-WebRequest` and `Expand-Archive`,
  then calls `install.ps1` for each checksum case;
  it raises from the overridden `Expand-Archive` before any installation
  or PATH change.
- The stand-in worker depends on `winbelt-core` `0.4.0`,
  calls `ProcessJob::new` with default limits,
  then `assign_pid(std::process::id())` or `assign_raw_handle` in the candidate's way before starting children,
  opens a named pipe read handle,
  starts `git status --porcelain=v2` in the throwaway repository,
  and starts child and grandchild copies of itself.
  Inside `winbelt-core` the Win32 calls reached are `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject`,
  `TerminateJobObject`,
  `CloseHandle` and `OpenProcess` through `windows` `0.61.3`.
- PowerShell harness and controller create and hold a named pipe server,
  start the worker and session with `Start-Process`,
  list processes through the Toolhelp32 snapshot API,
  trigger each ending and poll process exit through `OpenProcess` and `WaitForSingleObject`.
- Guest setup scripts download installers from listed network endpoints,
  run `powershell.exe` and `pwsh.exe`,
  extract archives,
  run `msiexec` or installer executables and run `git`.

### Expected reads, writes, subprocesses and network

- Reads:
  the WinBelt clone and extracted crate inside `C:\validate\winbelt`,
  guest toolchains,
  the stand-in source,
  the throwaway repository and the shared folder `Z:\`.
- Writes:
  Cargo target folders and stand-in build under `C:\validate`,
  toolchain installation folders under the guest profile,
  the throwaway repository,
  and controller run folders under `C:\validate\final-close`,
  `C:\validate\final-exit` and `C:\validate\final-kill`.
- Subprocesses:
  `cargo`,
  `rustc`,
  `cargo-clippy`,
  `rustfmt`,
  `link.exe`,
  test binaries and `winbelt.exe` test children,
  `job-standin.exe` worker,
  child and grandchild,
  `git.exe` and its child,
  `conhost.exe` descendants,
  the session `pwsh.exe` process,
  including the session process killed in the outside-kill ending.
- Guest network endpoints:
  `github.com` and its release object host for PowerShell,
  PortableGit and the WinBelt tag archive if used;
  `static.rust-lang.org` for rustup and Rust components;
  `aka.ms` for Visual Studio Build Tools and VC redistributable;
  `index.crates.io` and `static.crates.io` for winbelt workspace dependencies.
  No credentials are sent.

### Success, failure, cleanup and stop conditions

- Success:
  every setup command exits 0;
  every upstream check in the Windows x64 CI `check-and-test` job exits 0;
  each consumer-boundary run records the worker tree before the ending
  and the end time of every tracked process after it;
  no tracked process survives an ending.
- Failure:
  every failure keeps its whole output under `keep/evidence/` under its own name,
  and is diagnosed under `Failures and diagnoses`.
- Cleanup:
  the guest is destroyed by name before the record is committed,
  `mvm --backend libvirt list` confirms no VMs,
  and any private daemon this run starts is stopped and its runtime folder removed.
- Stop conditions:
  an unexpected host permission error,
  an undeclared reachable command,
  or a run that cannot be bounded.

### Amendment 1: actual commands, endpoints and deviations

The guest was created at 2026-12-21T02:35:21Z with the command in the planned list and was ready at 02:35:36Z.
The cached template SHA-256 matched the value above.
The host's shared `mvm-libvirt-session.service` answered the create,
so this run started no private libvirt daemon and created no private runtime folder under `/run/user/1000/`.
The guest's PowerShell 5.1 probe printed `PSVersion=5.1.26100.1591`,
`OS=Microsoft Windows NT 10.0.26100.0`,
`Caption=Microsoft Windows Server 2025 Standard Evaluation`,
`Arch=AMD64`,
`LogicalProcessors=2` and `ZExists=True`.
The `mvm create` line reported 2 vCPUs and 6144 MiB of memory.

The tooling downloads were made on the host with `curl` and pushed through
the guest shared folder `Z:\` with `mvm push`:

- PowerShell `7.7.1` from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`.
- PortableGit `2.56.1.2` from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/PortableGit-2.56.1.2-64-bit.7z.exe`,
  SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`.
- `rustup-init.exe` and its published `.sha256` from
  `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe`,
  SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`.
- Visual Studio Build Tools from `https://aka.ms/vs/17/release/vs_BuildTools.exe`,
  SHA-256 `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`.
- VC redistributable from `https://aka.ms/vs/17/release/vc_redist.x64.exe`,
  SHA-256 `cc0ff0eb1dc3f5188ae6300faef32bf5beeba4bdd6e8e445a9184072096b713b`.
- Python `3.13.9` embeddable package from `https://www.python.org/ftp/python/3.13.9/python-3.13.9-embed-amd64.zip`,
  SHA-256 `91d828c2da3a029b41699e918674a0cb379c02cf20dab9c501306885f837402a`,
  added because the upstream tests call `python`;
  this hash was computed on the host,
  not compared inside the guest.

The guest verified the PowerShell,
PortableGit,
rustup,
Build Tools,
VC redistributable,
WinBelt source and crate hashes in its setup logs under `keep/evidence/guest-setup/`.
The guest installed PowerShell `7.7.1`,
Git `2.56.1.windows.2`,
Rust `1.100.1` with `clippy` and `rustfmt`,
Visual Studio Build Tools MSVC `14.44.35207`,
Windows SDK `10.0.26100.0`,
and Python `3.13.9`.
The guest setup used `C:\validate\scripts\run-detached.ps1` to start `setup-base.ps1`,
`setup-git.ps1`,
`setup-source.ps1`,
`setup-rust.ps1`,
`setup-buildtools.ps1`,
`setup-python.ps1`,
`setup-repo.ps1`,
`fetch-cargo.ps1`,
`add-repo-files.ps1`,
`build-standin.ps1` and `run-ci-checks.ps1` through Windows PowerShell 5.1.

Dependency fetch commands run inside the guest:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/winbelt-core.md
cargo fetch --locked
```

in `C:\validate\winbelt`,
and `cargo fetch` in `C:\validate\standin`.
Both exited 0.
The guest had network access during the build and test phase;
no `CARGO_NET_OFFLINE=true` was set.

Fixture changes:
`setup-repo.ps1` created a submodule `C:\validate\submodule` and a repository
`C:\validate\repo` with a dirty submodule and 6,000 modified files in the first trial.
`add-repo-files.ps1` extended it to 66,000 modified files;
`git status --porcelain=v2` then printed 66,001 lines and took 417 ms in a standalone timed guest run.

Upstream checks ran in `C:\validate\winbelt`:
`cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets -- -D warnings`,
`C:\pwsh\pwsh.exe -NoLogo -NoProfile -File scripts\test-installer.ps1`,
and `cargo test --workspace -- --nocapture`,
all through `run-ci-checks.ps1` with the stable toolchain.

Consumer-boundary commands ran in the guest:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/winbelt-core.md
cargo build --release
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File C:\validate\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript C:\validate\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -GitExe C:\git\cmd\git.exe -Repo C:\validate\repo -RunsRoot Z:\logs\vfinal-close -OutRoot Z:\logs\vfinal-close -Modes close -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File C:\validate\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript C:\validate\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -GitExe C:\git\cmd\git.exe -Repo C:\validate\repo -RunsRoot Z:\logs\vfinal-exit-clean -OutRoot Z:\logs\vfinal-exit-clean -Modes exit -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File C:\validate\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript C:\validate\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -GitExe C:\git\cmd\git.exe -Repo C:\validate\repo -RunsRoot Z:\logs\vfinal-kill -OutRoot Z:\logs\vfinal-kill -Modes kill -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File C:\validate\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript C:\validate\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -GitExe C:\git\cmd\git.exe -Repo C:\validate\repo -RunsRoot Z:\logs\vfinal-kill-more -OutRoot Z:\logs\vfinal-kill-more -Modes kill -Runs 4
```

Earlier trial controller commands used the same arguments with run folders `final-close`,
`final-close-final`,
`final-exit-final`,
`final-kill-final` and `vfinal-exit` and are kept where they show a controller or fixture failure.
The stand-in executable SHA-256 after the release build was
`6a17c5aab4f949c9f630a2e0dcdbb09f8d880a904cfbf9f9aa251974bd7ff184`.

The actual guest endpoints were:
`static.rust-lang.org` inside the guest for rustup and Rust components,
`index.crates.io` and `static.crates.io` inside the guest for cargo fetch,
and `github.com`,
`static.rust-lang.org`,
`aka.ms` and `python.org` on the host for tooling downloads.
No host credentials were sent.
The shared `mvm-libvirt-session.service` process was externally killed at
2026-12-21T03:32:33Z after the clean validation sets had finished,
which shut the guest off;
an additional attempted `checked-*` controller set therefore did not run.
`mvm destroy jobobject-winbelt-core-validate-1` then ran against the daemon another process had restarted and exited 0.

## Report metadata

- Candidate and exact version:
  `winbelt-core` `0.4.0`,
  repository [`LexianLix/WinBelt`](https://github.com/LexianLix/WinBelt),
  tag `v0.4.0` commit `7f37175f7e6b77919ded7342727c003956134391`,
  clone HEAD `a6d42a71b9577446c22da7bdbaccac6d4f6a40e0`,
  published crate commit `ab2dbb99233461b416256b50141ddfda308d38b8`,
  crates.io checksum `7c708616795cf0a3f3ca339ba4fa5d41a18ef7ebe846286ff853ff73aaf5c86f`.
- Claim and decision relevance:
  a Rust worker can make a kill-on-close job through `winbelt-core`
  and assign its own process before starting children,
  which decides the worker-self-assignment constraint,
  hard constraints H1 to H5 and criteria C1 to C7 in the parent vet report.
- Base component:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the async-prompt shell hook and worker;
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
  <https://github.com/LexianLix/WinBelt/tree/v0.4.0>,
  <https://crates.io/crates/winbelt-core/0.4.0>,
  accessed 2026-12-20.
- Started:
  2026-12-20T21:34:51-05:00.
- Last updated:
  2026-12-20T22:35:07-05:00.
- What was done and checked:
  source clone,
  published crate checksum and tag source checksums verified;
  one local `libvirt` Windows guest created,
  used for setup,
  upstream checks and the consumer boundary,
  and destroyed by name;
  upstream Windows x64 CI `check-and-test` steps ran with exit 0;
  the stand-in worker built from the published crate source;
  outside-pipe-close,
  normal PowerShell exit and outside PowerShell kill ran four times each in clean sets,
  plus four further clean kill runs and earlier trials;
  every tracked process ended and no process outlived an ending;
  the guest was destroyed and listed absent.
- What is open:
  the start-to-assignment window before `assign_pid` runs,
  a real terminal prompt cycle with PSReadLine,
  other Windows releases or architectures,
  the omitted tag-only release job,
  scoring and recommendation,
  which this record does not do.
- Who wrote and checked:
  this Pi run wrote and checked this record;
  no second agent or reviewer checked it.
- Validation status:
  consumer boundary pass for pipe close,
  normal PowerShell exit and outside PowerShell kill;
  upstream default Windows x64 CI checks pass;
  recommendation none;
  score not applicable.

## Evidence record: upstream checks on Windows x64

### Source behaviour and provenance

- Pinned source:
  tag `v0.4.0` archive checked inside the guest,
  and the published `winbelt-core-0.4.0` crate archive extracted under `C:\validate\crate\winbelt-core-0.4.0`.
  `crates/winbelt-core/src/job.rs` SHA-256 in both was
  `32327972fe7a562f55338724a4c49c9f084626fe5b019b9e52cddca6706663c6`.
- Adjacent source excerpts:

```rust
// LexianLix/WinBelt v0.4.0, crates/winbelt-core/src/job.rs:40-66
    pub fn new(limits: &JobLimits) -> Result<Self> {
        unsafe {
            let handle = CreateJobObjectW(None, None)...
            let mut ext = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            ...
            ext.BasicLimitInformation.LimitFlags = flags;
            SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &ext as *const _ as *const c_void,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )...
```

```rust
// LexianLix/WinBelt v0.4.0, crates/winbelt-core/src/job.rs:113-148
    pub fn assign_pid(&self, pid: u32) -> Result<()> {
        unsafe {
            let proc_handle = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, false, pid)...
            let res = AssignProcessToJobObject(self.handle, proc_handle)...;
            let _ = CloseHandle(proc_handle);
            res
        }
    }
    ...
impl Drop for ProcessJob {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}
```

- Claim tested:
  `ProcessJob::new(&JobLimits::default())` creates a job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `assign_pid(std::process::id())` assigns the worker itself to that job,
  children started afterwards inherit the job,
  and dropping `ProcessJob` closes the job handle and ends the process tree.
- Coarse source observations:
  the crate sets no breakaway limit,
  starts no process and is an in-process library;
  `assign_pid` opens the target with `PROCESS_SET_QUOTA | PROCESS_TERMINATE`
  and accepts the caller's own PID;
  `ProcessJob` has `unsafe impl Send` and `unsafe impl Sync` and only `Drop` closes the handle.
- Claim counterevidence:
  `crates/winbelt-core/src/job.rs` has no `#[cfg(test)]` module and no test references `ProcessJob`,
  `CreateJobObjectW` or `AssignProcessToJobObject`;
  its unit tests cover `encoding`,
  `path`,
  `process` and `lock` only.
  The runtime evidence below therefore rests on the stand-in written for this run,
  not on an upstream job-object test.
- Status:
  runtime pass on the consumer boundary,
  and upstream default Windows x64 CI checks pass.

### Upstream checks run

All commands ran in the guest on Windows Server 2025 Standard Evaluation,
Windows NT 10.0.26100.0,
AMD64,
2 logical processors,
with 2 vCPUs and 6 GiB requested for the guest,
PowerShell `7.7.1` with PSReadLine `2.4.5` and the .NET runtime from its archive,
Git `2.56.1.windows.2`,
Rust `1.100.1` stable `x86_64-pc-windows-msvc` with `clippy` and `rustfmt`,
MSVC `14.44.35207`,
Windows SDK `10.0.26100.0`,
and Python `3.13.9`.
The working directory was `C:\validate\winbelt`.
Logs are under `keep/evidence/guest-setup/` and `keep/evidence/upstream-checks/`.

- `cargo fetch --locked`:
  exit 0,
  34.5 s in the guest log,
  log `keep/evidence/guest-setup/cargo-fetch.log`.
- `cargo fetch` in `C:\validate\standin`:
  exit 0,
  log `keep/evidence/guest-setup/cargo-fetch.log`.
- `cargo fmt --all -- --check`:
  exit 0,
  0.96 s,
  logs `keep/evidence/upstream-checks/ci-fmt.log` and `ci-fmt.err.log`.
- `cargo clippy --workspace --all-targets -- -D warnings`:
  exit 0,
  38.97 s,
  logs `keep/evidence/upstream-checks/ci-clippy.log` and `ci-clippy.err.log`;
  output ended `Finished dev profile [unoptimized + debuginfo] target(s) in 38.75s`.
- `C:\pwsh\pwsh.exe -NoLogo -NoProfile -File scripts\test-installer.ps1`:
  exit 0,
  2.02 s,
  log `keep/evidence/upstream-checks/ci-installer.log`;
  printed `PASS missing`,
  `PASS wrong-name`,
  `PASS duplicate`,
  `PASS malformed`,
  `PASS mismatch`,
  `PASS valid`.
- `cargo test --workspace -- --nocapture`:
  exit 0,
  80.29 s,
  logs `keep/evidence/upstream-checks/ci-test.log` and `ci-test.err.log`;
  the output contains every suite and these passing test names:

```text
# keep/evidence/upstream-checks/ci-test.log
winbelt-cli unit tests: 0 passed
e2e (15 passed): e2e_conpty_bg_lifecycle_and_port_readiness,
  e2e_conpty_bidirectional_send_and_hook_guard_and_rollback,
  e2e_doctor_and_windows_list, e2e_lock_detector_finds_active_file_lock,
  e2e_mcp_stdio_protocol_handshake_and_tool_call,
  e2e_posix_exec_utf8_and_pipes, e2e_kernel_appcontainer_isolates_workspace,
  e2e_sandbox_audit_and_ro_guard, e2e_shell_jq_diff_and_setup_dry_run,
  invalid_input_and_runtime_errors_use_json,
  external_pipeline_preserves_binary_and_redirect_order,
  rollback_cli_stays_in_current_workspace_and_previews_changes,
  redirects_fail_before_command_and_respect_shell_fallback,
  unrelated_listener_does_not_signal_bg_ready,
  shared_deadline_covers_pipelines_and_xargs
streaming (9 passed): buffered_transforms_reject_oversize_input_instead_of_returning_partial_data,
  head_stops_a_sleeping_producer_and_closes_infinite_input,
  intermediate_and_file_bytes_bypass_capture_limit,
  mcp_output_budget_is_forwarded,
  blocked_reader_applies_backpressure_and_does_not_lose_bytes,
  output_limit_is_shared_across_streams_and_chains,
  sandbox_modes_share_the_capture_limit,
  terminal_and_mixed_stages_forward_before_producer_exits,
  timeout_unblocks_a_full_pipe
winbelt-core (7 passed): encoding::tests::decodes_gbk_chinese_without_mojibake,
  encoding::tests::decodes_utf8_and_strips_bom,
  encoding::tests::normalizes_crlf,
  path::tests::detects_path_containment,
  path::tests::translates_git_bash_and_wsl_paths,
  process::tests::enumerates_processes_and_ports,
  lock::tests::detects_self_lock_on_open_file
winbelt-desktop unit tests: 0 passed
winbelt-sandbox (12 passed): hook::tests::post_tool_auto_diagnoses_live_file_lock,
  hook::tests::pre_tool_blocks_ssh_and_root_wipe_and_allows_safe_cmd,
  pty_bg::tests::strips_ansi_escape_sequences,
  sandbox::tests::audits_created_files_in_sandbox,
  appcontainer::tests::appcontainer_blocks_outside_secret_read_and_allows_workspace_write,
  snapshot::tests::default_scope_never_falls_back_to_another_workspace,
  sandbox::tests::restricted_token_runs_cleanly,
  snapshot::tests::legacy_manifest_only_restores_backups,
  snapshot::tests::preview_and_missing_backup_leave_workspace_unchanged,
  snapshot::tests::skipped_large_file_survives_if_it_later_shrinks,
  snapshot::tests::snapshot_and_rollback_restores_exact_workspace_state,
  snapshot::tests::over_limit_preserves_every_original_file
winbelt-shell (7 passed): executor::tests::enforces_read_only_workspace_guard,
  executor::tests::expands_unquoted_globs_but_preserves_quoted_wildcards,
  executor::tests::runs_posix_chains_pipes_and_dev_null,
  executor::tests::supports_jq_base64_xargs_and_globbing,
  parser::tests::parses_chaining_pipelines_and_windows_paths,
  parser::tests::single_quotes_prevent_var_expansion,
  executor::tests::kills_timed_out_external_process_cleanly
Doc-tests winbelt_core, winbelt_desktop, winbelt_sandbox and winbelt_shell: 0 passed
```

- Stand-in release build:
  `cargo build --release` in `C:\validate\standin` compiled
  the published crate source as a path dependency and the stand-in;
  the final logged rebuild was exit 0,
  0.15 s,
  with the executable SHA-256 above;
  log `keep/evidence/consumer-boundary/standin-build.log`.

### Upstream CI inventory and omitted suites

`.github/workflows/ci.yml` is the only workflow at tag `v0.4.0`.

- Job `check-and-test`,
  `windows-latest`:
  it runs `actions/checkout@v4`,
  `dtolnay/rust-toolchain@stable` with `clippy` and `rustfmt`,
  and `Swatinem/rust-cache@v2`,
  then `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `./scripts/test-installer.ps1` under `shell: pwsh`,
  and `cargo test --workspace -- --nocapture`.
  All four behavioural commands ran in the guest with exit 0 as recorded above.
  The setup actions were replaced by installing the same stable toolchain,
  `clippy`,
  `rustfmt` and `pwsh` in the guest;
  they run no candidate code beyond toolchain provisioning.
  This is the default CI path on pushes to `main` and pull requests.
- Job `release`,
  `windows-latest`,
  tag-only on `refs/tags/v*`:
  exact commands are `cargo build --release --bin winbelt`,
  `python scripts/bench-stream.py --runs 3`,
  and a PowerShell packaging step producing a ZIP and `SHA256SUMS.txt` followed by `softprops/action-gh-release@v2`.
  Omitted because it is a tag-only release job,
  not a default check on `main`
  or a pull request;
  its packaging and release step publishes artifacts,
  which this run is forbidden to do;
  `bench-stream.py` measures `winbelt exec --timeout` and streaming output,
  not job-object creation,
  assignment or kill-on-close,
  and the library consumer does not run the release binary.
  The stand-in was built with `cargo build --release` independently.
- No fuzzing,
  mutation,
  coverage or other workflow files were found;
  `rg --files` over the repository showed no `build.rs`,
  no proc-macro target and no lifecycle script.
- Other suites:
  the workspace has no Linux or macOS CI job,
  no feature matrix beyond default features,
  and no separate job-object test to omit.

## Consumer boundary

### Stand-in and endings

- Stand-in source:
  a Rust binary `job-standin.exe` at `C:\validate\standin`,
  written for this run,
  with a path dependency on the extracted published crate source `C:\validate\crate\winbelt-core-0.4.0`,
  not the workspace.
  Source kept at `keep/evidence/harness-sources/Cargo.toml` and `main.rs`.
- Worker lifecycle:
  `ProcessJob::new(&JobLimits::default())`,
  logging `job_created`;
  then `job.assign_pid(std::process::id())`,
  logging `job_assigned`;
  then opening the read handle of the named pipe the PowerShell session holds;
  then starting plain `git status --porcelain=v2` in `C:\validate\repo`;
  then starting a child copy of itself,
  which starts a grandchild copy;
  child and grandchild log `child_start`,
  `grandchild_spawned`,
  `grandchild_start` and sleep 600 seconds;
  the worker reads the pipe until end of file or error and exits 0.
- The worker logs `worker_start`,
  `job_created`,
  `job_assigned`,
  `pipe_connected`,
  `git_spawned`,
  `child_spawned`,
  `pipe_closed_eof` and `worker_exit` in order in every run.
  Dropping `ProcessJob` then closes the only job handle.
- Throwaway repository:
  `C:\validate\repo` with a submodule `sub` from `C:\validate\submodule`,
  a dirty submodule and 66,000 modified files.
  Standalone `git status --porcelain=v2` printed 66,001 lines in 417 ms;
  submodule status printed ` a939f67c1a97f6e1f94f18c5085db70e58b80c1c sub (heads/main)`.
- PowerShell session:
  `C:\pwsh\pwsh.exe -NoLogo -NoProfile -File C:\validate\session.ps1` creates a named pipe server stream,
  starts `job-standin.exe`,
  waits for the worker to connect,
  logs `session_ready`,
  then waits for a trigger file.
  On `close` it logs `trigger`,
  disposes the pipe server stream and logs `pipe_closed`;
  on `exit` it logs `trigger` and exits 0;
  on `kill` it logs `armed` and sleeps until the controller kills it from
  outside with `Stop-Process -Id <session pid> -Force`.
- Controller:
  `C:\validate\controller.ps1` starts each fresh session with `Start-Process`,
  waits for the session and worker logs,
  snapshots processes with the Win32 Toolhelp32 snapshot API,
  opens each tracked PID with `OpenProcess`,
  triggers the ending,
  and polls each tracked handle with `WaitForSingleObject` every 5 ms for up to 10 seconds.
  It records end times relative to the trigger,
  and after each run scans all processes for leftover `job-standin.exe`,
  `git.exe` or `pwsh.exe`.
- Snapshot coverage:
  the worker tree starts at the worker PID and includes `git.exe` and its child when present,
  child,
  grandchild and the worker's `conhost.exe`;
  the session portion tracks the session `pwsh.exe` and its direct `conhost.exe` child.
  A system process whose stale parent PID matched the session conhost in a
  trial was removed from the session tracking after diagnosis below.

### Runs and observations

All times are milliseconds from `trigger_ms`.
Each clean set used fresh sessions and fresh run folders.
The clean sets are kept under `keep/evidence/consumer-boundary/`.
No run listed a survivor or a leftover.

#### Close the pipe

Clean set `keep/evidence/consumer-boundary/vfinal-close/`:

- `close-1`:
  worker 4536 ended 34,
  child 5476 ended 34,
  grandchild 2560 ended 34,
  conhost 884 ended 34,
  git pid 4992 had logged `git_spawned` but was absent at the snapshot,
  session 168 ended 51,
  session conhost 3232 ended 31;
  survivors none,
  leftovers none.
- `close-2`:
  worker 6012 ended 34,
  child 4184 ended 34,
  grandchild 5648 ended 34,
  conhost 1728 ended 39,
  git pid 580 was absent at the snapshot,
  session 4380 ended 45,
  session conhost 332 ended 45;
  survivors none,
  leftovers none.
- `close-3`:
  worker 4356 ended 35,
  child 1860 ended 35,
  grandchild 2624 ended 35,
  conhost 3592 ended 35,
  git pid 5564 was absent at the snapshot,
  session 5224 ended 62,
  session conhost 3160 ended 46;
  survivors none,
  leftovers none.
- `close-4`:
  worker 1268 ended 34,
  child 4416 ended 34,
  grandchild 2816 ended 34,
  conhost 668 ended 34,
  git pid 2896 was absent at the snapshot,
  session 5012 ended 40,
  session conhost 5104 ended 40;
  survivors none,
  leftovers none.
- Earlier trial `close-4` at `keep/evidence/trial-close-66000files-unfixed-handles/close-4/`
  caught Git alive with its child:
  worker 5212 ended 50,
  child 4400 ended 50,
  grandchild 2756 ended 50,
  `git.exe` 1792 ended 40,
  `git.exe` child 5260 ended 40,
  conhost 4980 ended 50,
  session 4252 ended 37,
  session conhost 3264 ended 28;
  survivors none,
  leftovers none.
- The 6,000-file trial is kept at `keep/evidence/trial-close-6000files/` and its four runs also had no survivor.
  Its `session_end_after_done_ms` was 3 to 26 in the clean close runs.

#### Exit the PowerShell session normally

Clean set `keep/evidence/consumer-boundary/vfinal-exit-clean/`:

- `exit-1`:
  worker 3440 ended 57,
  child 4272 ended 57,
  grandchild 5920 ended 57,
  `git.exe` 4336 ended 27,
  `git.exe` child 3732 was present in the snapshot but had exited before its handle was opened,
  so it is recorded absent at the snapshot,
  conhost 3264 ended 57,
  session 3044 ended 43,
  session conhost 3992 ended 57;
  survivors none,
  leftovers none.
- `exit-2`:
  worker 252 ended 47,
  child 5016 ended 47,
  grandchild 5568 ended 47,
  `git.exe` 4252 ended 39,
  `git.exe` child 5164 ended 39,
  conhost 3144 ended 47,
  session 2640 ended 47,
  session conhost 5252 ended 47;
  survivors none,
  leftovers none.
- `exit-3`:
  worker 3216 ended 59,
  child 1444 ended 59,
  grandchild 728 ended 59,
  `git.exe` 1036 ended 16,
  `git.exe` child 5472 ended 16,
  conhost 2380 ended 59,
  session 4292 ended 43,
  session conhost 5100 ended 43;
  survivors none,
  leftovers none.
- `exit-4`:
  worker 4688 ended 44,
  child 6128 ended 44,
  grandchild 2140 ended 44,
  git pid 1228 was absent at the snapshot,
  conhost 3484 ended 44,
  session 472 ended 44,
  session conhost 3584 ended 44;
  survivors none,
  leftovers none.

#### Kill the PowerShell process from outside it

Clean set `keep/evidence/consumer-boundary/vfinal-kill/`:

- `kill-1`:
  worker 3156 ended 21,
  child 5264 ended 21,
  grandchild 4724 ended 21,
  conhost 5980 ended 21,
  git pid 2984 was absent at the snapshot,
  session 5916 ended 21,
  session conhost 4576 ended 21;
  survivors none,
  leftovers none.
- `kill-2`:
  worker 2568 ended 31,
  child 2492 ended 31,
  grandchild 4732 ended 31,
  conhost 1272 ended 31,
  git pid 4648 was absent at the snapshot,
  session 424 ended 15,
  session conhost 3128 ended 15;
  survivors none,
  leftovers none.
- `kill-3`:
  worker 4180 ended 24,
  child 2972 ended 24,
  grandchild 404 ended 24,
  conhost 2112 ended 24,
  git pid 728 was absent at the snapshot,
  session 4652 ended 24,
  session conhost 4132 ended 8;
  survivors none,
  leftovers none.
- `kill-4`:
  worker 4736 ended 21,
  child 5440 ended 21,
  grandchild 5084 ended 21,
  conhost 5484 ended 21,
  git pid 3536 was absent at the snapshot,
  session 6088 ended 21,
  session conhost 5420 ended 21;
  survivors none,
  leftovers none.

Further clean kill set `keep/evidence/consumer-boundary/vfinal-kill-more/`:

- `kill-1`:
  worker 712 ended 42,
  child 3952 ended 42,
  grandchild 4600 ended 42,
  conhost 616 ended 42,
  session 4592 ended 21,
  session conhost 4608 ended 26,
  git pid 2768 absent;
  survivors none,
  leftovers none.
- `kill-2`:
  worker 3580 ended 17,
  child 3848 ended 17,
  grandchild 1168 ended 17,
  conhost 4960 ended 17,
  session 2804 ended 17,
  session conhost 5024 ended 17,
  git pid 256 absent;
  survivors none,
  leftovers none.
- `kill-3`:
  worker 5564 ended 24,
  child 2188 ended 24,
  grandchild 4916 ended 29,
  conhost 2444 ended 29,
  session 5020 ended 24,
  session conhost 2168 ended 24,
  git pid 4048 absent;
  survivors none,
  leftovers none.
- `kill-4`:
  worker 2860 ended 21,
  child 5736 ended 21,
  grandchild 3068 ended 21,
  conhost 2220 ended 32,
  session 5224 ended 16,
  session conhost 1724 ended 16,
  git pid 4144 absent;
  survivors none,
  leftovers none.

### What the runs rest on

- Every worker log recorded `job_assigned` before `git_spawned` and `child_spawned`.
- Every clean run snapshot listed worker,
  child,
  grandchild and worker conhost;
  Git and its child were listed when they were still alive at the snapshot,
  and in `vfinal-exit-clean` they ended before the worker's own end:
  git 16 to 39 ms and its child 16 to 39 ms.
- In the clean close and kill sets Git had usually exited before the snapshot;
  the worker still logged `git_spawned` after `job_assigned`.
  The observed close trial ends Git and its child at 40 ms.
- In every run the worker logged `pipe_closed_eof` and `worker_exit` after the ending,
  and the job handle was closed on drop.
- No process the run started survived any of the clean endings,
  and no leftover `job-standin.exe`,
  `git.exe` or `pwsh.exe` remained in any after-run scan.
- The stand-in is written for this run and the upstream crate has no job-object test;
  these runtime claims rest on the guest invocations and the kept logs.

## Failures and diagnoses

No failure was observed in the candidate's upstream checks or in the clean consumer-boundary runs.
Every failure below was in the host or the validation harness and is kept.

- The first `setup-base.ps1` guest invocation timed out at 90 seconds in
  `virsh guest-exec-status` while downloading PowerShell inside the guest;
  the script continued in the background and completed.
  Tooling downloads were moved to the host and pushed through `Z:\`,
  and long guest scripts were started detached with `run-detached.ps1`.
  Full output is `keep/evidence/host-logs/setup-base.log`.
- A startup command of five setup launchers expired its 120-second host scope before printing the fifth start line;
  the guest script had already started and completed.
  Output is `keep/evidence/host-logs/start-setup.log`.
- The first two `setup-repo.ps1` runs failed at `git submodule add`
  because Windows PowerShell 5.1 treated Git's stderr progress line
  `Cloning into 'C:/validate/repo/sub'...` as a terminating error under `$ErrorActionPreference = 'Stop'`.
  Setting `Continue` and checking `$LASTEXITCODE` on each Git call fixed it.
  The full log with both failures and the success is `keep/evidence/guest-setup/setup-repo.log`.
- The first fixed `build-standin.ps1` failed with
  `The system cannot find the path specified.` from misquoted `cmd.exe /c` around the cargo path;
  it exited 1 in 0.04 s.
  Quoting the inner command as a whole fixed it and the rebuild exited 0.
  The failure is kept as `keep/evidence/consumer-boundary/build-standin-failure-1.txt`.
- The first `build-standin.ps1` with `Start-Process -Wait` and redirected
  output to `Z:\logs` did not write its status after cargo finished;
  the guest process was stopped by PID 6012 and the script was changed to run cargo through `cmd.exe` redirection.
  The observed state is kept as `keep/evidence/consumer-boundary/build-standin-wait-hang-1.txt`.
- A one-line PowerShell `-Command` probe lost its variable through quoting;
  scripts were thereafter run with `-File`.
  Output is `keep/evidence/host-logs/mvm-exec-powershell-quoting-failure-1.txt`.
- A trial controller misclassified an absent Git placeholder handle as a
  survivor because a `-2` absent result became `-1` in a condition order;
  the trial is kept at `keep/evidence/trial-close-66000files-unfixed-handles/`.
  The condition order was fixed.
- One trial exit run reported four system processes
  (`csrss.exe`,
  `winlogon.exe`,
  `fontdrvhost.exe`,
  `dwm.exe`) as surviving
  because recursive session-tree traversal followed a stale parent PID
  whose number had been reused by the session `conhost.exe`.
  The trial is kept at `keep/evidence/trial-exit-66000files-stale-session-tree/`.
  Session tracking now includes only the session `pwsh.exe` and its direct `conhost.exe` child;
  all clean sets have no survivors.
- On the host,
  `mvm` sometimes tried to start `mvm-libvirt-session.service` itself,
  and this run's system-manager guard refused that call because mvm's unit arguments lacked `TasksMax`,
  `CPUQuota` and `RuntimeMaxSec`.
  This did not affect any measured guest run while a daemon answered.
  The refusal is kept in `keep/evidence/host-logs/checked-controllers.log`.
- At 2026-12-21T03:32:33Z the shared `mvm-libvirt-session.service` main
  process was killed by an external SIGKILL while an extra confirmatory set was being attempted;
  the guest shut off,
  the clean sets above had already completed,
  and the `checked-*` set did not run.
  The refused output is kept at `keep/evidence/host-logs/checked-controllers.log`;
  no measurement was lost because the earlier shared-folder logs were copied to `keep/evidence/`.

## Evidence limits and what was not done

- Only one Windows guest was created,
  Windows Server 2025 Standard Evaluation x64,
  Windows NT 10.0.26100.0,
  with one PowerShell `7.7.1` and one Rust stable toolchain.
  No other Windows release or architecture ran.
- The consumer boundary exercised pipe close,
  normal PowerShell exit and outside kill of the PowerShell process.
  It did not run a real terminal prompt cycle with Enter,
  PSReadLine multiline input,
  empty Enter or Ctrl+C,
  and it did not run PSReadLine repaint or the full `async-prompt` worker.
- The worker starts before `assign_pid` runs,
  so the brief start-to-assignment window remains;
  the worker logged `job_assigned` before starting Git or any child,
  and no candidate API closes the window for processes started by other code.
- Exit times are polled at 5 ms with `WaitForSingleObject`/`OpenProcess`,
  so each `end_ms` is bounded by the poll period;
  `trigger_ms` for close and exit comes from the session log,
  and for kill from the controller before `Stop-Process`.
- Git status finished before the snapshot in most clean close and all kill runs;
  Git and its child were observed alive and ending in the close trial and in three exit runs.
  A transient Git child that started and exited between polls could have been missed;
  the worker always logged `git_spawned` after `job_assigned`,
  and all after-run scans were empty.
- The session's own `conhost.exe` is tracked and ended;
  the parent-derived system processes that appeared in one trial were stale
  PID matches and are excluded after diagnosis.
- The tag-only release job commands were omitted with their purpose and reason above;
  no release was published and no workflow was dispatched.
- No second agent or reviewer checked this record;
  it is unapproved and non-final,
  and it does not score or recommend.

## Cleanup and what remains

- `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-winbelt-core-validate-1`
  exited 0 at 2026-12-21T03:33:49Z,
  reported the shared folder held 441 files and printed `VM jobobject-winbelt-core-validate-1 destroyed`.
  The output is `keep/evidence/host-logs/mvm-destroy.log`.
- `mvm --backend libvirt list` after the destroy printed no entry for `jobobject-winbelt-core-validate-1`;
  the listing is `keep/evidence/host-logs/mvm-list-after-destroy.log`.
  The guest folder under `~/.local/share/mvm/vms/` is absent.
- This run started no private libvirt daemon and made no private runtime folder under `/run/user/1000/`,
  so there is no private daemon to stop and no runtime folder to remove;
  the shared `mvm-libvirt-session.service` was not stopped by this run.
- No process or systemd-run unit this run started remains;
  the guest is destroyed and the remaining running unit is the driver's own run unit.
- What remains open:
  scoring,
  sensitivity,
  ranking,
  the owner's choice among finalists,
  a terminal prompt-cycle test,
  the start-to-assignment window,
  and the omitted release workflow.
