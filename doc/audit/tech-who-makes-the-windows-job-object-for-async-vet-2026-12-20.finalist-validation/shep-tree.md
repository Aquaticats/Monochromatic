# Finalist validation: `shep-tree` 0.25.2 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `shep-tree` `0.25.2`,
  source repository [`shep-pm/shep`](https://github.com/shep-pm/shep),
  tag `shep-tree-v0.25.2`,
  tag commit `645a72362a3b0551cc6bd629e28007a5781c915d`,
  crates.io checksum `ec29df741b063dc6ea320baee7a67e3b53da96ff8d32b98f17459ade087820e4`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  sections `When a prompt starts and ends` and `How it is built`.
- Owner constraint:
  the worker creates the job object and assigns itself before starting children,
  recorded in
  [`owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`](../../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `The worker holds its own job object on Windows`.
- Started:
  2026-12-20T21:31:00-05:00.
- Last updated:
  2026-12-20T22:54:00-05:00.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  the vet report,
  this candidate's targeted evidence,
  the accepted design and the owner's worker-self-assignment decision;
  downloaded the published crate and tag archive on the host without executing them
  and matched the crate checksum and file checksums to the targeted evidence;
  wrote this execution manifest before any candidate code ran;
  created one local Windows guest through `mvm`,
  installed PowerShell 7.7.1,
  Git 2.56.1,
  rustup `stable` 1.100.1 and `1.88.0`,
  cargo-nextest 0.9.154 and VS 2022 Build Tools in it,
  built the published `shep-tree` `0.25.2` crate and tag checkout,
  ran their Windows x64 test,
  doctest,
  nextest,
  clippy,
  fmt,
  no-default-features and `x86_64-pc-windows-gnu` checks,
  built a Rust stand-in worker that creates the job with `Job::create_kill_on_close`,
  assigns its own process with `GetCurrentProcess`
  and `Job::assign` before children,
  ran pipe close,
  PowerShell normal exit and external PowerShell kill three times each in fresh PowerShell 7 sessions,
  listed every process and its end time,
  recorded failures and their diagnoses,
  destroyed the guest by name through `mvm`,
  and verified `mvm list --prefix shepval` shows no machine.
  A second reviewer did not check this record.
- What is open:
  scoring,
  sensitivity,
  ranking and recommendation,
  which this record does not do;
  a second-vendor review;
  the owner's choice among finalists;
  the full accepted prompt cycle and repaint in PowerShell 7,
  which is out of scope for this one-way consumer-boundary task;
  the shared-host unit replacement failures recorded under `Host failures and diagnoses`,
  which belong to the coordinating session.

## Host failures and diagnoses

- The first guest `shepval1` was created at 2026-12-21T02:35:23Z and its setup-base script ran under `mvm exec`.
  At 2026-12-21T02:57Z the shared `mvm-libvirt-session.service` unit that this
  run had started reached its 10G memory cap:
  `memory.events` showed `oom_kill 1`,
  the `mvm-shepval1` QEMU stopped running,
  and `mvm --backend libvirt list` showed `shepval1 shut off`.
  Other concurrent finalist runs' guests had joined the same unit because the
  daemon answers for all callers of that unit name.
  Diagnosis:
  the run's first unit start sized `MemoryMax` for one guest (10G) rather than the daemon's own cap;
  this is a host sizing defect of this run,
  not a candidate failure.
  Recovery:
  `mvm --backend libvirt destroy shepval1` at 02:59:32Z,
  `mvm --backend libvirt list --prefix shepval` answered `no VM begins this round's prefix`,
  `systemctl --user set-property mvm-libvirt-session.service` raised `MemoryMax=47364M`,
  `CPUQuota=1600%` and `TasksMax=8192`,
  and a fresh `shepval1` was created at 02:59:51Z and was ready at 03:00:08Z.
- The first `mvm exec` of setup-base at 02:36Z was stopped after 90 seconds
  with `virsh did not finish within 90 seconds` on `guest-exec-status` for guest PID 6112;
  the hung status call held the domain job until QEMU exited.
  Its cause was the same shrinking/under-capped unit (the guest was busy
  downloading and extracting while other guests took the rest of the cap).
- The rebuilt guest `shepval1` ran setup-base,
  setup-rust,
  the Windows test fixture and the stand-in worker build,
  then passed tag-checkout `cargo test -p shep-tree` and `cargo nextest run -p shep-tree`.
  At about 03:32Z all QEMU guests in the shared `mvm-libvirt-session.service` unit disappeared at once,
  `mvm --backend libvirt list --prefix shepval` showed `shepval1 shut off`,
  and the unit name was then held by a new `virtqemud` process under
  another run's `agent-work.slice` scope with a `30min` runtime cap.
  Diagnosis:
  a concurrent finalist run stopped or replaced the shared session unit,
  which killed every guest in it (the same shared-unit hazard the earlier record warns about);
  this is a host and concurrency failure,
  not a candidate failure.
  The successful tag `cargo test` and `nextest` outputs were copied to
  `keep/upstream-tests/` before the guest was destroyed.
  Recovery:
  `mvm destroy shepval1` at 03:33:42Z,
  `mvm list --prefix shepval` answered `no VM begins this round's prefix`,
  the shared unit was left running (never stopped by this run),
  its caps were raised to `CPUQuota=800%` and `TasksMax=4096`,
  and a third `shepval1` was created at 03:33:55Z;
  setup-base and setup-rust were rerun on it and exited 0 at 03:35:50Z.
- At 03:36:29Z the third guest's setup-vs began,
  and at about 03:37Z the shared unit name was taken over by another fresh `virtqemud` under a
  different run's `3h` runtime cap,
  killing the third `shepval1` QEMU as
  before.
  `mvm list --prefix shepval` showed it `shut off`;
  it was destroyed at 03:39:16Z,
  verified gone,
  and a fourth `shepval1` was created at 03:39:21Z.
  This run then ran one inside-guest orchestration script
  (`run-all.ps1`) so that setup and upstream checks ran under one `mvm exec` connection on the stable shared unit.

## Execution manifest

Written 2026-12-20T21:36:00-05:00 before the guest was created and before any candidate code ran.
Logs named below live under the run scratch folder's `keep/` folder.

### Candidate and source pin

- Upstream repository:
  `https://github.com/shep-pm/shep`,
  tag `shep-tree-v0.25.2`,
  tag commit `645a72362a3b0551cc6bd629e28007a5781c915d`,
  commit date 2026-11-09T19:35:25Z.
- Published crate artifact:
  `https://static.crates.io/crates/shep-tree/shep-tree-0.25.2.crate`,
  downloaded on the host to the run scratch folder,
  SHA-256 `ec29df741b063dc6ea320baee7a67e3b53da96ff8d32b98f17459ade087820e4`,
  matching the vet report and the crates.io checksum.
  The host download is source inspection only;
  the artifact is built and run only inside the guest.
- Tag archive:
  `https://github.com/shep-pm/shep/archive/refs/tags/shep-tree-v0.25.2.tar.gz`,
  downloaded on the host to the run scratch folder,
  SHA-256 `4cf37cc0493a50f65d022b3b94e2e6b0dc7f6f7994a0e0ba30369c4c5d3a12bb`.
- Source checksums from the downloaded published `.crate`:
  - `Cargo.toml` SHA-256:
    `d8308b332f6d362a85729e34eeb42f184974534b9ec7c3e3fc9931fc306d1451`;
  - `Cargo.lock` SHA-256:
    `469a2782f55aa9dcd142fc4104e8d521ca5ed85affd0ec7e3f30378ff6e771ee`;
  - `src/job.rs` SHA-256:
    `d38118cc3f0d126eb330b88ecf03fd58c19a708517c13e5ac28cd6b2b1243122`;
  - `src/lib.rs` SHA-256:
    `79cd8dfcc18b53183f06c4a521ce3317b44ce1304cb351350f9f0057e0dfc158`;
  - `src/stop.rs` SHA-256:
    `de33793fd18f464460efe3540d77226c7dd4f7fe72dbc07d0a22eecdf159a4ab`;
  - `src/group.rs` SHA-256:
    `339bfb9e3b349fba59779fcad50463812cb77a903e2e6b4c001b063a3241d7e0`;
  - `src/instant.rs` SHA-256:
    `35b1eed8dececc1e06427b146c6b79d86b97b3b05e738d83d9d213a6d833430f`;
  - `src/sweep.rs` SHA-256:
    `ae290c1f8e99112a62fc0d12e269812d50b6b29f01e79350c7db10ad909e0743`;
  - `src/sweep/table.rs` SHA-256:
    `9fe059cd3905696778cd875d0085b6cf47f59f32e9fe8f2a537487f9d0956638`;
  - `src/sweep/tests.rs` SHA-256:
    `61cecf2a0f393b1dab2a1c9257ac0298df3a97c132041e686541d101ab70a561`;
  - `README.md` SHA-256:
    `b72a66ceb9e8fe7f48c8948d28407a2f1fd8756e0a076f94254c6b4af1987998`.
  The tag archive's `crates/shep-tree/src` files match the published crate files byte for byte;
  the published crate differs by Cargo's normalized `Cargo.toml`,
  `Cargo.toml.orig`,
  `.cargo_vcs_info.json` and `Cargo.lock`.
  The source checksum list is kept in `keep/source-inspection/shep-tree-0.25.2-sha256.txt`.
- Files inspected to establish the command tree:
  `crates/shep-tree/Cargo.toml`,
  `crates/shep-tree/src/lib.rs`,
  `src/job.rs`,
  `src/stop.rs`,
  `src/group.rs`,
  `src/instant.rs`,
  `src/sweep.rs`,
  `src/sweep/table.rs`,
  `src/sweep/tests.rs`,
  the root `Cargo.toml`,
  root `rust-toolchain.toml`,
  `Cargo.lock`,
  `.config/nextest.toml`,
  and `.github/workflows/test.yml` at the tag commit.
  The crate has no `build.rs`,
  no procedural macro,
  no generated source,
  no prebuilt binary,
  no lifecycle script and no binary target.
  Its Windows job code calls only `CreateJobObjectW`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and `CloseHandle` through `windows-sys` `0.61`.
  Development dependencies are none.

### Exact top-level commands

Host setup,
not candidate code:

- `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 shepval1`
  from `~/Monochromatic`,
  under a host `systemd-run --user --scope --slice=agent-work.slice` with CPU,
  memory,
  task,
  I/O and wall-clock caps.
- One managed libvirt session unit started by this run before `mvm create`:
  `systemd-run --user --unit=mvm-libvirt-session --collect --expand-environment=no` with `TasksMax`,
  `MemoryMax`,
  `CPUQuota`,
  `RuntimeMaxSec`,
  `OOMPolicy=continue` and `ExitType=cgroup`,
  running `virtqemud --timeout=120`.
  The unit is the shared service name mvm expects;
  this run starts it with the caps the run guard requires and lets it exit
  after the guest is destroyed.
- Files for the guest are written to the machine's `shared/` folder on the host
  and read inside the guest through `Z:\`;
  results and logs are copied from `Z:\` back into the run's `keep/` folder.
  `mvm push` and `mvm pull` are not used because of issue 7137's drive-letter path defect.

Guest setup inside the guest,
not candidate code:

- Windows Server 2025 Standard Evaluation x64 guest from the cached `windows` template,
  working folder `C:\shepval`.
- PowerShell 7.7.1 installed from the publisher's `PowerShell-7.7.1-win-x64.zip`
  and verified against the SHA-256 recorded by the PowerShell on Windows prototype record:
  `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`.
- Git for Windows 2.56.1 installed from the Git for Windows release archive.
- rustup installed from `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe`
  with its published `.sha256`,
  toolchains `stable` and `1.88`,
  components `clippy` and `rustfmt`,
  and target `x86_64-pc-windows-msvc`.
- Visual Studio 2022 Build Tools installed with the MSVC `VCTools` workload
  and Windows SDK for `link.exe`,
  as the `windows-latest` CI runner has.

Candidate build and upstream checks,
run inside the guest:

- published crate,
  `C:\shepval\crate\shep-tree-0.25.2`:
  `cargo test --locked --all-features` on `stable` and `1.88`,
  `cargo test --locked --all-features --doc` on `stable`,
  `cargo test --locked --no-default-features` on `stable`,
  `cargo nextest run --profile ci --locked --all-features` on `stable`,
  `cargo clippy --locked --all-targets --all-features -- -D warnings` on `stable`,
  `cargo fmt --check` on `stable`;
- cargo-nextest `0.9.154` prebuilt Windows MSVC archive downloaded from
  `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.154/cargo-nextest-0.9.154-x86_64-pc-windows-msvc.zip`
  beside its `.sha256` file,
  expanded into `C:\shepval\cargo\bin` after checking its SHA-256 against
  that file,
  to run the CI's `nextest` commands for this crate;
  added to this manifest before any `nextest` command ran;
- tag checkout,
  `C:\shepval\tag\shep-shep-tree-v0.25.2`:
  `cargo test -p shep-tree --locked --all-features` on `stable`,
  equivalent to the Windows x64 `test` matrix job for this candidate crate;
  `cargo nextest run --profile ci -p shep-tree --locked --all-features` on `stable` and `1.88`,
  equivalent to the Windows x64 `test` matrix job for this crate;
  `cargo test -p shep-tree --locked --all-features --doc` on `stable`;
  `cargo clippy -p shep-tree --locked --all-targets --all-features -- -D warnings` on `stable`;
  `cargo check -p shep-tree --locked --all-targets --all-features --target x86_64-pc-windows-gnu`
  as the crate-local form of the `windows-gnu` compile-only CI job.

Consumer-boundary stand-in,
written for this run and built in the guest as a path dependency on the published `shep-tree-0.25.2` source:

- `cargo build --release` in `C:\shepval\worker`;
- `pwsh -NoLogo -NoProfile -File Z:\matrix.ps1`,
  which runs `Z:\driver.ps1` and `Z:\inner.ps1` for each ending and repetition.

The stand-in worker:

- creates a kill-on-close job with `shep_tree::job::Job::create_kill_on_close()`;
- obtains its own process handle through a Win32 call outside the crate
  (`GetCurrentProcess` from `windows-sys`,
  already a `shep-tree` dependency) and assigns its own process with `Job::assign` before starting any child;
- holds the read end of a pipe the PowerShell session holds open as the .NET `Process.StandardInput` write end;
- starts plain `git status --porcelain=v2` in a throwaway repository with a submodule;
- starts a child process that starts a long-running grandchild process;
- writes its own PID,
  Git's PID,
  the child's PID and the grandchild's PID to the run's `ready.txt` and logs each spawn and pipe end in `worker.log`;
- drops the `Job` when the pipe reports end of file and then exits.

### Commands the runs can reach

- Cargo invokes `rustc`,
  the Windows `link.exe` linker,
  `lib.exe` and proc-macro helpers;
  `shep-tree` has no build script.
- `shep-tree` tests create and terminate a job,
  assign a spawned child,
  drop kill-on-close and default jobs,
  and spawn `cmd /C ping -n 600 127.0.0.1` as a direct child.
- The stand-in calls Win32 job APIs through `shep-tree` and direct `windows-sys` calls,
  and `std::process::Command` for `git.exe`,
  its child and grandchild.
- The PowerShell harness uses .NET process,
  pipe and CIM APIs and `pwsh`.
- Network endpoints inside the guest:
  `static.crates.io` and `index.crates.io` for crate sources,
  `static.rust-lang.org` for rustup and toolchains,
  `github.com`,
  `release-assets.githubusercontent.com`,
  `objects.githubusercontent.com` and `aka.ms` for PowerShell,
  Git for Windows,
  the tag archive and the Visual Studio Build Tools bootstrapper,
  and Microsoft endpoints the Build Tools installer uses.
  No host network call is made by candidate code.

### Isolation, limits and policy

- One local `libvirt` Windows guest named `shepval1`,
  made through `mvm` with `--image windows --vcpus 2 --memory 6`,
  running in the shared `mvm-libvirt-session.service` unit that this run starts in `agent.slice` with caps.
  Amendment at 2026-12-21T03:00:00Z:
  the unit was first started with `MemoryMax=10G`,
  `CPUQuota=300%` and `TasksMax=2048`;
  concurrent finalist runs' guests joined that unit through the same shared daemon,
  the unit reached its 10G cap and the kernel killed the first `shepval1` QEMU (see `Host failures and diagnoses`),
  and the caps were raised to `MemoryMax=47364M`,
  `CPUQuota=1600%` and `TasksMax=8192` with `systemctl --user set-property`
  before the guest was recreated.
  The unit keeps `RuntimeMaxSec=14400`,
  `OOMPolicy=continue` and `ExitType=cgroup`.
- The guest has its own disk and disposable `C:\shepval` folder;
  no credentials,
  host home folder or repository mount are exposed to it.
  The only host share is the machine's disposable `shared/` folder as `Z:\`.
- Host commands run in a `systemd-run --user --scope --slice=agent-work.slice` scope with `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight` and `RuntimeMaxSec` sized to the command.
- Wall-clock bounds inside the guest are per step,
  with a recorded deadline for each command;
  long commands run through the `process` tool.
- Success,
  failure,
  cleanup and stop conditions:
  every guest command's exit status and output are recorded;
  every test and boundary failure keeps its whole output under `keep/` under its own name;
  the guest is destroyed by name through `mvm`,
  `mvm --backend libvirt list --prefix shepval` confirms it gone,
  the session unit is allowed to exit after the guest is gone,
  and no process or unit this run started is left behind.
- No process,
  guest,
  script or command of this run is published anywhere;
  nothing is posted to GitHub or another service.
- Amendment at 2026-12-20T22:54:00-05:00 with the final guest's identity:
  Windows NT 10.0.26100.0,
  2 logical CPUs,
  `6290912` KB visible memory,
  `36178272256` bytes free on `C:` before setup,
  Windows PowerShell 5.1.26100.1591,
  PowerShell 7.7.1,
  Git `2.56.1.windows.2`,
  rustc `1.100.1` (`20ddd0171` 2026-11-25) with cargo `1.100.1`
  (`3acc79c0c` 2026-11-05),
  rustc `1.88.0` (`6b00bc388` 2025-06-23),
  cargo-nextest `0.9.154` (`9849ad241` 2026-12-14) from the verified `cargo-nextest-0.9.154-x86_64-pc-windows-msvc.zip`
  with SHA-256 `5e12f72b603894c6e0a2b2b8c4421e1a3009633ff6ef49be8c85be61f43a9e83`,
  and Visual Studio Build Tools 2022 `VCTools` installed with exit 0
  and Windows SDK lib version `10.0.26100.0`.
  The guest image was the cached `template-windows.qcow2`
  with SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`
  as recorded by the `win32job` validation record.
  The stand-in `shep-worker.exe` built with exit 0 in 8.80 s had SHA-256
  `5ce7c949480c6294035d139255cfd416b6e6472d04fdbe03c684ec83d283b7f6`;
  its `cargo tree` was `shep-worker`,
  `shep-tree` `0.25.2` (path dependency),
  `windows-sys` `0.61.2` and `windows-link` `0.2.1`.
  The fixture repository had 5000 files and a dirty submodule at commit `5e8762b719099645f3ab7d9eb56fd4e483d21a74`,
  and plain `git status --porcelain=v2` printed `1 .M S.M. 160000 160000 160000 5e8762b7... sub`.
  Logs:
  `keep/guest-setup/setup-base.log`,
  `keep/guest-setup/setup-rust.log`,
  `keep/guest-setup/setup-vs.log`,
  `keep/guest-setup/worker-build.log`,
  `keep/guest-setup/worker-tree.log`,
  `keep/guest-setup/run-all-status.txt` and `keep/guest-setup/guest-identity-and-fixture.log`.

## Upstream build and CI validation

### Published crate checks

All commands ran in `C:\shepval\crate\shep-tree-0.25.2` on the guest Windows Server image named in the manifest,
with `RUSTUP_HOME=C:\shepval\rustup` and `CARGO_HOME=C:\shepval\cargo`.
The command logs are under `keep/upstream-tests/`.

- `cargo test --locked --all-features` on stable `rustc 1.100.1`:
  exit 0.
  Compiled in 55.20 s;
  29 unit tests passed,
  0 failed,
  0 ignored,
  including the four `job::tests` cases `an_empty_job_is_created_and_terminated_without_error`,
  `a_child_assigned_to_a_job_is_killed_by_terminate`,
  `a_kill_on_close_job_ends_its_child_when_dropped` and `a_default_job_leaves_its_child_running_when_dropped`,
  and `stop::tests::a_kill_on_close_tree_ends_its_child_when_dropped`;
  doctest `src\sweep\table.rs - sweep::table::ProcessTable (line 23)` passed (1 passed);
  log `crate-stable-test-all-features.log`.
- `cargo +1.88 test --locked --all-features`:
  exit 0,
  29 unit tests and 1 doctest passed;
  log `crate-188-test-all-features.log`.
- `cargo test --locked --all-features --doc`:
  exit 0,
  1 doctest passed;
  log `crate-stable-test-doc.log`.
- `cargo test --locked --no-default-features`:
  exit 0,
  28 unit tests passed,
  0 doctests;
  log `crate-stable-test-no-default.log`.
  This is the candidate-scoped build without `sysinfo` and only `windows-sys`.
- `cargo nextest run --locked --all-features` on stable:
  exit 0,
  `Summary [0.865s] 29 tests run: 29 passed (1 leaky), 0 skipped`;
  log `crate-stable-nextest-default.log`.
  The first attempt used `--profile ci` and exited 96 with `error: profile 'ci' not found`,
  because the published crate carries no workspace `.config/nextest.toml`;
  that failed output is `keep/failures/crate-nextest-attempt-1-profile-ci-missing.log`.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`:
  exit 0,
  elapsed 11.4 s;
  log `crate-stable-clippy.log`.
- `cargo fmt --check`:
  exit 0,
  log `crate-stable-fmt.log`.
- `cargo check --locked --all-targets --all-features --target x86_64-pc-windows-gnu`:
  exit 0,
  elapsed 19.4 s;
  log `crate-stable-windows-gnu.log`.

### Tag checkout checks

All commands ran in `C:\shepval\tag\shep-shep-tree-v0.25.2` at tag `shep-tree-v0.25.2`,
commit `645a72362a3b0551cc6bd629e28007a5781c915d`.
These are the candidate-scoped Windows x64 equivalents of the CI `test` matrix and the `windows-gnu` compile job.

- `cargo test -p shep-tree --locked --all-features` on stable:
  exit 0,
  29 unit tests and 1 doctest passed;
  log `tag-stable-test.log`.
- `cargo nextest run --profile ci -p shep-tree --locked --all-features` on stable:
  exit 0,
  `Summary [0.864s] 29 tests run: 29 passed (1 leaky), 0 skipped`;
  log `tag-stable-nextest.log`.
- `cargo +1.88 nextest run --profile ci -p shep-tree --locked --all-features`:
  exit 0,
  `Summary [0.833s] 29 tests run: 29 passed (1 leaky), 0 skipped`;
  log `tag-188-nextest.log`.
- `cargo test -p shep-tree --locked --all-features --doc` on stable:
  exit 0,
  1 doctest passed;
  log `tag-stable-doc.log`.
- `cargo clippy -p shep-tree --locked --all-targets --all-features -- -D warnings`:
  exit 0,
  elapsed 13.0 s;
  log `tag-stable-clippy.log`.
- `cargo check -p shep-tree --locked --all-targets --all-features --target x86_64-pc-windows-gnu`:
  exit 0,
  elapsed 13.8 s;
  log `tag-stable-windows-gnu.log`.

The command summary timestamps and exit statuses are in `keep/upstream-tests/upstream-crate-status.txt`,
`keep/upstream-tests/upstream-tag-status.txt` and `keep/upstream-tests/finish-status.txt`.
The `cargo nextest` runs mark `job::tests::a_default_job_leaves_its_child_running_when_dropped` as
`LEAK` because that upstream test spawns `cmd /C ping -n 600 127.0.0.1`
with a default (not kill-on-close) job and then kills only the `cmd` child,
leaving the `ping` grandchild alive for its ten-minute sleep.
Our harness stopped each such orphan `PING` after each test command
(recorded PIDs in the status files);
no `PING`,
worker or `git` process remained before guest destruction.
This is upstream test cleanup behavior,
not the kill-on-close path.

## Upstream CI inventory and omitted suites

Workflows at tag commit `645a72362a3b0551cc6bd629e28007a5781c915d` were read from the GitHub
API and saved in the run's source inspection:
`.github/workflows/test.yml` and the ten other workflow files `commits.yml`,
`doc-length.yml`,
`dog-release.yml`,
`file-size.yml`,
`manifests.yml`,
`pages.yml`,
`release-artifacts.yml`,
`release-plz-pr.yml`,
`release-plz-release.yml` and `web.yml`.
Omitted suites follow,
each with its command,
purpose,
and why it cannot touch the `shep-tree` job-object use.

- `test.yml` job `changes`:
  path-filter action only,
  no test command;
  cannot affect job behavior.
- `test.yml` job `packaging` (`windows-latest`):
  PowerShell parses `packaging/**/*.ps1` with `[System.Management.Automation.Language.Parser]::ParseFile` and parses
  `packaging/**/*.nuspec` with `[xml](Get-Content ...)`;
  packaging-script syntax only,
  contains no `shep-tree` code and cannot affect job calls.
- `test.yml` job `formula` (`macos-latest`):
  `brew style` on `packaging/homebrew/shep.rb`;
  macOS packaging style only,
  cannot affect Windows job behavior.
- `test.yml` job `lint` (`ubuntu-latest`,
  Rust 1.93):
  `cargo +1.93 fmt --all -- --check` and `cargo +1.93 clippy --workspace --all-targets --all-features -- -D warnings`;
  workspace formatting/lint on Linux;
  candidate-scoped `cargo clippy --all-targets --all-features -- -D warnings`
  and `cargo fmt --check` ran on Windows with exit 0;
  the remaining workspace crates have no `shep-tree` code.
- `test.yml` job `docs` (`ubuntu-latest`,
  nightly):
  `cargo +nightly doc --workspace --all-features --no-deps --document-private-items`
  with `RUSTDOCFLAGS=-Dwarnings --cfg docsrs`;
  documentation build on Linux;
  no runtime or Windows job behavior.
- `test.yml` job `typos` (`ubuntu-latest`):
  `crate-ci/typos@v1.51.1`;
  prose typo check only.
- `test.yml` job `test` (`windows-latest` legs,
  stable and 1.88,
  and other OS legs):
  full workspace commands
  `cargo +${{ matrix.toolchain }} nextest run --profile ci --workspace --locked --all-features -E 'not (test(::slow::) or test(two_concurrent_boots) or test(signal_ignored_then_kill_tree_reaps) or test(a_reload_costs_a) or test(both_pipes_filled_to_capacity))'`
  and `cargo +${{ matrix.toolchain }} test --workspace --locked --all-features --doc`.
  Purpose is the whole workspace test matrix.
  Ran for `shep-tree` on Windows x64 on stable and 1.88 (commands and results in
  section `Upstream build and CI validation`);
  rg found no `shep-tree` test matching any of the five excluded names,
  so the unfiltered candidate run equals the CI filter.
  Omitted:
  other workspace crates (no `shep-tree` code),
  `ubuntu-latest`,
  `ubuntu-24.04-arm` and `macos-latest` legs
  (required platform is Windows x64 and Unix `cfg` code is not this use),
  and the tag 1.88 doctest duplicate because the published crate ran
  `cargo test --all-features` on 1.88 including its 1 doctest with exit 0 on the same source.
- `test.yml` job `minimal-versions` (`ubuntu-latest`):
  `cargo +nightly generate-lockfile -Z minimal-versions`,
  `cargo +stable nextest run --profile ci --workspace -E 'not (...)'`,
  `cargo +stable test --workspace --doc`;
  dependency lower-bound resolution on Linux.
  Omitted because it is not the Windows x64 platform and does not exercise job-object calls;
  the crate's published lock resolves `windows-sys` 0.61.2
  and lower-bound compile compatibility is unverified.
- `test.yml` job `musl` (`ubuntu-latest`):
  `cargo nextest run --profile ci --workspace --locked --target x86_64-unknown-linux-musl --test-threads 2 -E 'not (...)'`
  and `cargo test --workspace --locked --target x86_64-unknown-linux-musl --doc`;
  Linux musl target only;
  job code is `cfg(windows)` and this cannot touch it.
- `test.yml` job `windows-gnu` (`ubuntu-latest`):
  `cargo check --workspace --all-targets --all-features --locked --target x86_64-pc-windows-gnu`;
  purpose is compile-only GNU ABI cross check.
  Ran crate-scoped on stable for the published crate and tag (both exit 0);
  omitted the other workspace crates and the Ubuntu mingw toolchain,
  whose artifacts cannot run on Windows and the consumer target is MSVC.
- `test.yml` job `features` (`ubuntu-latest`,
  `windows-latest`):
  `cargo nextest run --profile ci -p shep-daemon --locked --no-default-features -E 'not (...)'`,
  `cargo test -p shep-daemon --locked --no-default-features --doc`,
  `cargo test -p shep-client --locked --no-default-features`,
  `cargo test -p shep --lib --locked`,
  `cargo check -p shep-client --locked`,
  `cargo check -p shep-channel --locked --no-default-features`,
  `cargo nextest run --profile ci --workspace --locked --all-features -E 'not (...)'`,
  `cargo test --workspace --locked --all-features --doc`;
  purpose is feature combinations of other crates and the workspace.
  Ran the candidate's no-default-features test and all-features test/doc;
  omitted features of `shep-daemon`,
  `shep-client`,
  `shep` and `shep-channel`
  and the Linux leg because those crates are outside the candidate's dependency and runtime surface.
- `test.yml` job `slow` (`ubuntu-latest`,
  `macos-latest`,
  `windows-latest`):
  `cargo nextest run --profile ci-slow --workspace --locked --all-features -E 'test(::slow::) or test(two_concurrent_boots) or test(signal_ignored_then_kill_tree_reaps) or test(a_reload_costs_a) or test(both_pipes_filled_to_capacity)'`;
  slow timing tests;
  rg confirmed no `shep-tree` test matches any filter name,
  so the job cannot touch `shep-tree`.
- `test.yml` job `coverage` (`ubuntu-latest`):
  `cargo llvm-cov clean --workspace`,
  `cargo nextest run --profile ci --workspace --locked --all-features -E 'not (...)'`,
  `cargo llvm-cov report --failure-mode all --lcov --output-path lcov.info`;
  Linux coverage instrumentation only;
  cannot affect job-object behavior.
- `test.yml` job `deny` (`ubuntu-latest`):
  `cargo +stable deny --log-level warn --all-features check`;
  license/advisory policy over the workspace lockfile;
  omitted because it is not a Windows runtime test,
  the candidate's direct source/license closure was audited in the targeted-evidence record,
  and it cannot affect job creation,
  assignment or termination.
- `test.yml` job `bench` (`ubuntu-latest`):
  `cargo +${{ matrix.toolchain }} bench --manifest-path benches/Cargo.toml -- --test`;
  separate `benches` workspace;
  not a dependency of `shep-tree`.
- `test.yml` job `versus-pm2` (`ubuntu-latest`):
  `bash -n benches/versus-pm2/versus-pm2.sh` and
  `python3 -m unittest discover --start-directory benches/versus-pm2 --verbose`;
  benchmark-script checks only,
  unrelated to job objects.
- `test.yml` job `cgroups` (`ubuntu-latest`):
  builds `shep-daemon` test binary and runs eight cgroup tests under `systemd-run --scope --quiet -p Delegate=yes`;
  Linux cgroup tests of another crate;
  cannot run Windows job code.
- `test.yml` job `privileged` (`ubuntu-latest`,
  container `rust:1.88`):
  `cargo test -p shep-daemon --test real_runner --locked --all-features -- --ignored --exact identity::a_dropped_child_runs_as_the_requested_user`,
  `cargo test -p shep-daemon --test daemon_e2e --locked --all-features -- --ignored --exact launch_link::a_launched_sheep_with_a_user_reads_its_table_while_the_control_socket_stays_refused`,
  and two `runner::log_path_security` tests;
  Linux root and ownership tests of `shep-daemon`;
  cannot touch `shep-tree`.
- Other workflows:
  `commits.yml` runs a shell `git log --no-merges --format='%s' "$BASE..$HEAD"` conventional-subject check;
  `doc-length.yml` runs `python3 scripts/check-doc-length.py`;
  `file-size.yml` calls the reusable `shep-pm/rust-house-style` `file-size.yml@v0.1.0` workflow with
  `baseline: .github/rust-file-size-baseline.txt`;
  `manifests.yml` runs `python3 scripts/check-dev-deps.py` and
  `python3 -m unittest discover --start-directory scripts --verbose`;
  `pages.yml` runs `npm ci` and `npm run build` for the website;
  `web.yml` runs `npm ci`,
  `npx astro check` and `npm run build` for the website;
  `dog-release.yml` builds dog binaries with
  `cargo build --release --locked --package "$PACKAGE" --bin "$BIN" --target "$TARGET"`
  and runs release upload steps;
  `release-artifacts.yml` runs `taiki-e/upload-rust-binary-action` and Chocolatey,
  Homebrew,
  deb,
  Scoop and winget packaging jobs;
  `release-plz-pr.yml` and `release-plz-release.yml` run
  `release-plz/action@v0.5.147` with write tokens and publish steps.
  All are prose,
  website,
  packaging,
  release or publication jobs;
  none compiles or runs `shep-tree` job-object code,
  and releases/publishing were forbidden for this run.

## Consumer-boundary stand-in and harness

- Stand-in source written for this run:
  `C:\shepval\worker\Cargo.toml` and `src\main.rs`,
  kept in `keep/guest-setup/worker-build.log` and `worker-tree.log` output and in the run's scratch harness.
  It depends on `shep-tree` through path `C:\shepval\crate\shep-tree-0.25.2` with `default-features = false`
  and on `windows-sys = "=0.61.2"` with features `Win32_Foundation`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
- The worker calls `shep_tree::job::Job::create_kill_on_close()`,
  `job.assign(GetCurrentProcess())` from `windows-sys`
  before starting any child,
  logs `job_created`,
  `job_assigned`,
  `pipe_ready`,
  spawns,
  `ready_written`,
  `pipe_closed_eof` and `dropping_job`,
  and drops `Job` when its standard input pipe reaches end of file.
  Its own PID,
  Git's PID,
  the child's PID and the grandchild's PID are written to `ready.txt`.
- PowerShell inner session `inner.ps1` starts the worker as a .NET `Process` with `RedirectStandardInput = $true`,
  holds `$p.StandardInput` open,
  and handles `pipe-close` by `$writer.Close()`,
  `normal-exit` by `exit 0`,
  and `kill-pwsh` by waiting for the driver's `Stop-Process -Force`.
- Driver `driver.ps1` starts a fresh `pwsh` inner session per run,
  scans `shep-worker*` and `git*` process names from the start,
  records `snapshot-before.txt` with `Get-CimInstance Win32_Process`
  and `GetProcessById` liveness,
  writes the trigger or calls `Stop-Process -Id <pwsh pid> -Force` from outside the session,
  polls every process with `GetProcessById` every 5 ms for up to 30 s,
  emits `ended_ms_after_ending` for each gone PID or `SURVIVED`,
  and scans `Win32_Process` for `shep-worker.exe` and `git*.exe` running `status` as `marker_survivors`.
- Fixture repository:
  `C:\shepval\fixture-repo` with 5000 files under 25 folders,
  one submodule `sub` at commit `5e8762b719099645f3ab7d9eb56fd4e483d21a74`,
  with `sub\sub.txt` modified so plain `git status --porcelain=v2` printed
  `1 .M S.M. 160000 160000 160000 5e8762b719099645f3ab7d9eb56fd4e483d21a74 ... sub`.
  Each of the nine runs used a new run folder under `C:\shepval\runs\<ending>-<n>` and reused the fixture unchanged.

## Consumer-boundary results

Attempt 2 of the matrix,
with the corrected grandchild invocation,
ran all nine runs and exited 0.
In every run,
worker,
Git,
Git's child process,
the child and the long-running grandchild are listed in `result.txt` with their roles and PIDs;
`grandchild_start` appears in every `worker.log`;
`job_created` and `job_assigned` precede every spawn;
no row is `SURVIVED`;
every `result.txt` ends with `marker_survivors=none` and `result_complete=1`;
and the final guest process scan for `shep-worker`,
`git.exe` and `PING` returned no process.
In pipe-close runs the PowerShell session stayed alive by design until the driver wrote `done.txt`;
it was not a worker descendant and then exited.
`pwsh_exit` is listed separately for each run.

### Close the pipe

- Run 1,
  ending start `2026-12-21T03:51:48.6555199Z`:
  worker `shep-worker` pid 2336 alive at trigger,
  ended 64 ms after;
  Git `git` pid 4556 alive at trigger,
  ended 62 ms;
  Git child `git` pid 2144 first seen after the ending,
  gone by 65 ms;
  child `shep-worker` pid 5960 alive at trigger,
  ended 65 ms;
  grandchild `shep-worker` pid 1320 alive at trigger,
  ended 65 ms;
  `observed_ms=66`;
  inner session remained alive until `done.txt`.
- Run 2,
  ending start `2026-12-21T03:51:50.2042983Z`:
  worker pid 4060 ended 57 ms;
  Git pid 3444 ended 57 ms;
  Git child pid 3372 ended 57 ms;
  child pid 3744 ended 56 ms;
  grandchild pid 5492 ended 57 ms;
  all alive at trigger;
  `observed_ms=58`.
- Run 3,
  ending start `2026-12-21T03:51:51.7086426Z`:
  worker pid 2936 ended 59 ms;
  Git pid 5440 ended 59 ms;
  Git child pid 2896 ended 58 ms;
  child pid 2340 ended 59 ms;
  grandchild pid 4900 ended 59 ms;
  all alive at trigger;
  `observed_ms=60`.

### Exit the PowerShell session normally

- Run 1,
  ending start `2026-12-21T03:51:53.1142133Z`:
  worker pid 956 ended 77 ms;
  Git pid 624 ended 77 ms;
  Git child pid 4944 ended 77 ms;
  child pid 3676 ended 77 ms;
  grandchild pid 5312 ended 76 ms;
  all alive at trigger;
  PowerShell pid 4800 exited 57 ms after the ending;
  `observed_ms=78`.
- Run 2,
  ending start `2026-12-21T03:51:54.5312588Z`:
  worker pid 932 ended 75 ms;
  Git pid 6104 ended 75 ms;
  Git child pid 1644 ended 75 ms;
  child pid 4752 ended 73 ms;
  grandchild pid 4100 ended 75 ms;
  all alive at trigger;
  PowerShell pid 6032 exited 75 ms after the ending;
  `observed_ms=76`.
- Run 3,
  ending start `2026-12-21T03:51:56.0312336Z`:
  worker pid 4480 ended 82 ms;
  Git pid 4140 ended 82 ms;
  Git child pid 5600 ended 82 ms;
  child pid 1524 ended 81 ms;
  grandchild pid 3980 ended 82 ms;
  all alive at trigger;
  PowerShell pid 5132 exited 65 ms after the ending;
  `observed_ms=83`.

### Kill the PowerShell process from outside it

- Run 1,
  ending start `2026-12-21T03:51:57.6585463Z`,
  `Stop-Process -Id 1248 -Force` from the driver:
  worker pid 3516 ended 60 ms;
  Git pid 6028 ended 60 ms;
  Git child pid 5760 ended 58 ms;
  child pid 5688 ended 60 ms;
  grandchild pid 4920 ended 60 ms;
  all alive at trigger;
  PowerShell pid 1248 exited 63 ms after the ending;
  `observed_ms=64`.
- Run 2,
  ending start `2026-12-21T03:51:59.2079730Z`,
  `Stop-Process -Id 4380 -Force`:
  worker pid 324 ended 30 ms;
  Git pid 2168 was not alive at trigger and was gone by 29 ms;
  Git child pid 4872 was not alive at trigger and gone by 30 ms;
  child pid 4520 ended 30 ms;
  grandchild pid 5440 ended 30 ms;
  PowerShell pid 4380 exited 31 ms after the ending;
  `observed_ms=32`.
- Run 3,
  ending start `2026-12-21T03:52:00.6653528Z`,
  `Stop-Process -Id 340 -Force`:
  worker pid 5804 ended 33 ms;
  Git pid 4516 was not alive at trigger and gone by 32 ms;
  Git child pid 2812 gone by 33 ms;
  Git child pid 3884 gone by 33 ms;
  child pid 2848 ended 33 ms;
  grandchild pid 3368 ended 33 ms;
  PowerShell pid 340 exited 34 ms after the ending;
  `observed_ms=35`.

## Survivors and cleanup

- No process outlived any ending in any of the nine runs of the final matrix:
  no `SURVIVED` line was emitted,
  every run had `marker_survivors=none`,
  and every job process alive at the ending ended within 82 ms.
- `worker.log` of every run ends at `dropping_job` with no following `worker_exit`,
  so closing the last job handle terminated the worker itself together with its child and grandchild;
  `job_created` and `job_assigned` precede every child spawn in every run.
- A guest-wide process scan after the matrix for `shep-worker`,
  `git.exe` and `PING` returned no process.
- Per-run logs are under `keep/consumer-boundary/pipe-close/run-1` to `run-3`,
  `keep/consumer-boundary/normal-exit/run-1` to `run-3` and `keep/consumer-boundary/kill-pwsh/run-1` to `run-3`,
  each holding `result.txt`,
  `inner.log`,
  `worker.log`,
  `processes.log`,
  `snapshot-before.txt`,
  `ready.txt` and `done.txt` where written.
  The matrix console capture is `keep/consumer-boundary/matrix-console.log`.
- Guest `shepval1` was destroyed through `mvm` by name at `2026-12-21T03:53:06Z`,
  and `mvm --backend libvirt list --prefix shepval` answered `no VM begins this round's prefix`.
  The shared `mvm-libvirt-session.service` was started by another run
  and was not stopped or modified further by this run;
  this run's last `mvm` scope and all its host processes exited.
  An earlier failed transient scope of this run,
  `pi-validate-windows-job-object-shep-tree-1-3172420-9cd0ddd6.scope`,
  was reset with `systemctl --user --no-ask-password reset-failed` by its exact unit name after no process remained.
- No process or `systemd-run` unit this run started remains running.

## Run failures and diagnoses

- First guest create at 02:35Z:
  the guest was created and ready in 14 s,
  but the host `tee` of its log failed because the scratch `logs` folder had not been created;
  the guest itself was ready and the failure was only the host log path.
- First `setup-rust.ps1` attempt at 03:03Z failed its checksum check:
  the `.sha256` release file lists several assets,
  and the script compared the zip against the first line (the tar.gz);
  output `keep/guest-setup/setup-rust-attempt-1-failed.log`.
  The fix selected the line naming `cargo-nextest-0.9.154-x86_64-pc-windows-msvc.zip`,
  verified SHA-256 `5e12f72b603894c6e0a2b2b8c4421e1a3009633ff6ef49be8c85be61f43a9e83`,
  and nextest then ran.
- First worker build attempt at 03:17Z failed before compiling:
  `$ErrorActionPreference = 'Stop'` treated cargo's stderr progress line as an error;
  output `keep/failures/worker-build-attempt-1-failed.stderr.log` and `.stdout.log`.
  The setup script now uses `Continue` and checks `$LASTEXITCODE`;
  the second build exited 0.
- Tag test attempts 1 through 4 hung because the upstream test
  `job::tests::a_default_job_leaves_its_child_running_when_dropped`
  leaves its `PING.EXE` grandchild alive and that process inherited the PowerShell host pipe;
  a waiting PowerShell 5.1 pipeline did not finish
  until the orphan exited or was killed.
  The whole outputs of attempted runs are kept as `keep/failures/tag-stable-test-attempt-1-hung-on-inherited-pipe.log`,
  `keep/failures/tag-stable-nextest-attempt-1-hung-on-inherited-pipe.log`,
  `keep/failures/tag-stable-test-attempt-2-hung-on-inherited-pipe.log`,
  `keep/failures/tag-stable-test-attempt-3-hung-on-inherited-pipe.log`,
  `keep/failures/tag-stable-nextest-attempt-3-interrupted.log`,
  `keep/failures/tag-stable-test-attempt-4-hung-on-inherited-pipe.log` and
  `keep/failures/tag-stable-test-attempt-4-hung-on-inherited-pipe.err.log`.
  Diagnosis:
  harness waiting on inherited pipes,
  not a candidate hang;
  the tests themselves printed `29 passed`.
  The harness was changed to start commands through .NET
  `ProcessStartInfo` with file redirection and to stop leftover `PING` processes after each command.
- Attempt 5 of the tag script failed all steps immediately with
  `error: could not find Cargo.toml in C:\Windows\System32` because `ProcessStartInfo.WorkingDirectory` was not set;
  outputs `keep/failures/tag-tests-attempt-5-harness-working-dir-error.log`
  and `keep/failures/tag-stable-test-attempt-5-harness-working-dir-error.log`.
  Setting `WorkingDirectory = (Get-Location).Path` fixed it.
- The published-crate `cargo nextest run --profile ci` attempt failed
  with exit 96 `profile 'ci' not found` because that package has no workspace `.config/nextest.toml`;
  output `keep/failures/crate-nextest-attempt-1-profile-ci-missing.log`.
  It was rerun with the default profile and passed 29 tests
  (1 leaky,
  the same orphan-PING test).
- First consumer matrix attempt at 03:50Z ran nine runs with no survivors,
  but its grandchild was already gone before each ending (`alive_at_trigger=False`
  and no `grandchild_start` in `worker.log`).
  Diagnosis:
  the stand-in parsed `--run-dir` before branching to `grandchild`,
  and the child's grandchild invocation passed no `--run-dir`,
  so each grandchild exited 2 before sleeping.
  Its whole results and console are kept under
  `keep/failures/consumer-matrix-attempt-1-grandchild-exited-immediately/`.
  The stand-in was fixed to parse `--run-dir` after the grandchild branch,
  rebuilt (SHA-256 `5ce7c949480c6294035d139255cfd416b6e6472d04fdbe03c684ec83d283b7f6`),
  and rerun;
  the final matrix in section `Consumer-boundary results` is that second run.
- A late identity query omitted `RUSTUP_HOME` and `CARGO_HOME`,
  so its rustc/cargo lines reported a missing default toolchain,
  and its PowerShell version expression had a parser error;
  output `keep/guest-setup/guest-identity-and-fixture.log`.
  The tool versions in this record come from `setup-rust.log` and the test logs where those variables were set.

## Evidence limits and what was not done

- Only `shep-tree` `0.25.2` was validated here.
  No scoring,
  weight,
  sensitivity,
  ranking or recommendation ran.
- Only Windows Server 2025 Standard Evaluation build 26100 x64 in the cached `template-windows.qcow2` guest was run,
  with PowerShell 7.7.1,
  Git 2.56.1.windows.2,
  rustc 1.100.1 and 1.88.0,
  and MSVC Build Tools;
  the owner's workstation OS build,
  Git and terminal host were not exercised.
- The stand-in is a made-up worker written for this run,
  not the `async-prompt` worker.
  Its pipe is the .NET `Process.StandardInput` pipe;
  the accepted design's complete PowerShell prompt cycle (Enter,
  incomplete/multiline Enter,
  empty Enter,
  Ctrl+C,
  new prompt,
  PSReadLine and repaint) was not run here.
- The crate exposes no current-process handle helper;
  the stand-in obtained `GetCurrentProcess` directly from `windows-sys`,
  which is already a `shep-tree` Windows dependency but not re-exported.
  No nested outer-job hierarchy was placed around the stand-in in the guest;
  the guest's own process tree did not deny self-assignment.
- `cargo nextest` marks the upstream `a_default_job_leaves_its_child_running_when_dropped` test leaky because
  it leaves a `ping` grandchild;
  the harness killed those orphan pings after each test command.
- The full workspace CI checks,
  the Ubuntu-only lint,
  doc,
  deny,
  coverage,
  minimal-versions,
  musl,
  cgroups and privileged jobs,
  the macOS/arm64/Linux legs,
  and the website,
  packaging and release workflows listed in section `Upstream CI inventory and omitted suites` were left out;
  their exact commands and reasons are there.
- The shared `mvm-libvirt-session.service` was repeatedly replaced by concurrent finalist runs,
  which killed the first three guests;
  the fourth guest completed the checks and was destroyed.
  Evidence from the successful checks on the fourth guest is in `keep/`;
  earlier failed or interrupted guest outputs were kept under `keep/failures/` and `keep/guest-setup/`.
- No second-vendor or second-agent reviewer checked this record.
  This record is unapproved and non-final;
  only the project declares completion (rule `SGO`).

## Terminal state of this record

- Finalist validation for `shep-tree` `0.25.2` on Windows x64:
  published crate and tag-checkout tests,
  doctests,
  no-default-features build/test,
  stable and 1.88 nextest,
  clippy,
  fmt and x86_64-pc-windows-gnu checks passed,
  with the upstream leaky test noted.
  The consumer boundary with pipe close,
  PowerShell normal exit and external PowerShell kill had no process outlive an ending in any of the nine final runs.
- Recommendation:
  none.
- Score:
  not applicable.
- The project declares completion (rule `SGO`).
