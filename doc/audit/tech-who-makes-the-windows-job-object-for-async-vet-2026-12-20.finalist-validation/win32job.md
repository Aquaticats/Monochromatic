# Finalist validation: `win32job` 2.1.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `win32job` `2.1.0`,
  source repository [`ohadravid/win32job-rs`](https://github.com/ohadravid/win32job-rs),
  tag `v2.1.0`,
  commit `9c980106cf7ac69cd471539300c21aca67c2e066`,
  crates.io checksum `21b25acac91041257d64f5625690b626133e0ca9e4e17814552b5803b1a82f7c`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Started:
  2026-12-20T20:05:00-05:00.
- Last updated:
  2026-12-20T20:42:00-05:00.
- What was done and checked:
  read the pinned tag source and the published crate artifact;
  wrote the execution manifest before any candidate code ran;
  created one Windows guest through `mvm` and destroyed it by name;
  built `win32job` `2.1.0` in the guest with the stable MSVC toolchain for
  Windows x64 and the Windows SDK linker that the CI runner has;
  ran the upstream `cargo test` on the published crate and on a fresh
  checkout of tag `v2.1.0`;
  built a Rust stand-in worker on the candidate's way;
  ran pipe close,
  PowerShell normal exit and external PowerShell kill each
  three times in fresh PowerShell 7 sessions and listed every process;
  recorded failures and diagnoses.
- What is open:
  scoring and recommendation,
  which this record does not do;
  another finalist's comparison.

## Execution manifest

Written 2026-12-20T20:12:00-05:00 before any candidate code ran,
and updated at 2026-12-20T20:23:00-05:00 with the guest identity and the
published crate's own lock file,
still before any candidate code ran.
The `mvm create` attempts before the successful one are recorded under
section `Host failures and diagnoses`.
Logs named below live under the run scratch folder's `keep/` folder.

### Candidate and source pin

- Upstream repository:
  `https://github.com/ohadravid/win32job-rs`,
  tag `v2.1.0`,
  commit `9c980106cf7ac69cd471539300c21aca67c2e066`,
  commit date 2026-11-10T20:34:52+02:00.
- Crate artifact:
  `https://static.crates.io/crates/win32job/win32job-2.1.0.crate`,
  SHA-256 `21b25acac91041257d64f5625690b626133e0ca9e4e17814552b5803b1a82f7c`,
  as recorded in the vet report.
  The artifact was downloaded inside the guest and its SHA-256 checked there.
- Tag archive:
  `https://github.com/ohadravid/win32job-rs/archive/refs/tags/v2.1.0.tar.gz`,
  downloaded inside the guest for the CI-equivalent checkout,
  SHA-256 `e6c6ac17a22c58e6e7a9a6ded1bfa2997d523259306f7b509b2e67319066afd9`
  as measured in the guest.
- Source checksums:
  the vet report's `Cargo.toml` SHA-256
  `03f530be6d2e280192d7e01b72f6f3264eba32ca7d8e5d75c39d95bd73201f17`,
  `src/job.rs` SHA-256
  `5f4e7119701f33a724d631c7ce9cd68c1713fa3952170ddeed473c643b347e97`
  and `src/limits.rs` SHA-256
  `00cfda289437cbccbe6ef26fd5e501bb23aa5f13f96b4c85b694f2a503303ee5`
  are the LF-normalized files of the GitHub tag.
  The guest measured those exact values on the tag archive in
  `keep/upstream-tests/run-ci-check.out`.
  The published `.crate` holds the same text with CRLF line endings
  (`src/job.rs` file SHA-256
  `8e3d06d0faaa5bae3e98471f660907ba7352818388e3beb5f0c7d4853e06a919`,
  `src/limits.rs` file SHA-256
  `db47ed1bfb4bfc94b193343c9e860bdf6b249efa9fb6412866d81e273ac3dc04`),
  and its Cargo-normalized `Cargo.toml` SHA-256
  `296b447eeec996367ee9b64ad62f5ec6aac7fd3399edeca18b16a2ffa3a25ca4`
  beside `Cargo.toml.orig`,
  whose LF content matches the tag.
  Stripping `\r` from the crate's `src/job.rs` and `src/limits.rs`
  reproduces the vet report's SHA-256 values exactly.
- The published `.crate` also carries `Cargo.lock` (SHA-256
  `94d1af192d99c392c8134bf0c9e1c13727fae742bb13694d90482bf06ec7dcfb`)
  with these versions pinned:
  `windows` `0.62.2`,
  `thiserror` `1.0.69`,
  `rusty-fork` `0.3.1`,
  `syn` `2.0.119`,
  `quote` `1.0.47`,
  `proc-macro2` `1.0.107`,
  `tempfile` `3.27.0`,
  `rustix` `1.1.6`,
  `windows-sys` `0.61.2`,
  `windows-core` `0.62.2`,
  `windows-collections` `0.3.2`,
  `windows-future` `0.3.2`,
  `windows-numerics` `0.3.1`,
  `windows-result` `0.4.1`,
  `windows-strings` `0.5.1`,
  `windows-link` `0.2.1`,
  `windows-threading` `0.2.1`,
  `windows-implement` `0.60.2`,
  `windows-interface` `0.59.3`,
  `wait-timeout` `0.2.1`,
  `quick-error` `1.2.3`,
  `fnv` `1.0.7`,
  `fastrand` `2.5.0`,
  `getrandom` `0.4.3`,
  `once_cell` `1.21.4`,
  `bitflags` `2.13.2`,
  `cfg-if` `1.0.5`,
  `errno` `0.3.14`,
  `libc` `0.2.191`,
  `linux-raw-sys` `0.12.1`,
  `r-efi` `6.0.0`,
  `unicode-ident` `1.0.27`.
  The vet report's claim that `win32job` depends on `windows` `0.62` is
  `0.62.2` in this lock.
  The actual lock read in the guest is quoted in section
  `Upstream build and CI validation`.
- Files inspected to establish the command tree,
  read at tag `v2.1.0` through the GitHub API:
  `.github/workflows/test.yml`,
  `.github/workflows/release.yml`,
  `Cargo.toml`,
  `README.md`,
  `src/lib.rs`,
  `src/job.rs`,
  `src/limits.rs`,
  `src/query.rs`,
  `src/utils.rs`,
  `src/error.rs`.
  The repository tree at tag `v2.1.0` holds no `build.rs`,
  no `tests/` folder,
  no `fuzz/` folder and no other workflow.
  A search for fuzzing or mutation evidence found none.

### Exact top-level commands

Guest setup,
not candidate code:

- `mvm --backend libvirt create --image windows --vcpus 2 --memory 6 wj1`
  with a private `XDG_RUNTIME_DIR` and a private `virtqemud` service,
  from `~/Monochromatic` through
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt <verb>`.
- Inside the guest,
  downloads and installs:
  PowerShell 7.7.1 from the publisher's release zip,
  Git for Windows 2.56.1 from its PortableGit release,
  rustup with the stable `x86_64-pc-windows-msvc` toolchain (rustc 1.100.1),
  and the Visual Studio Build Tools 2022 `VCTools` workload with
  MSVC tools 14.44.35207 and Windows SDK 10.0.26100.0 for the `link.exe`
  linker the CI runner has.

Candidate build and upstream checks,
run inside the guest on the published
`win32job-2.1.0` crate folder:

- `cargo test` (the complete default CI job that
  `.github/workflows/test.yml` runs on `windows-latest`).

CI-equivalent checkout check,
run inside the guest on the unpacked tag
archive `win32job-rs-2.1.0` with no lock file:

- `cargo test`.

Consumer-boundary stand-in,
written for this run and built in the guest as a
path dependency on the verified `win32job-2.1.0` crate source:

- `cargo build --release` in the stand-in's folder;
- `pwsh -NoLogo -NoProfile -File Z:\matrix.ps1`
  which runs `Z:\driver.ps1` and `Z:\inner.ps1` for each ending and run.

The stand-in worker:

- creates a job with `ExtendedLimitInfo::new().limit_kill_on_job_close()`,
  `Job::create_with_limit_info(&info)` and `job.assign_current_process()`
  before starting any child;
- holds the read end of a pipe the PowerShell session holds open as the
  .NET `Process.StandardInput` write end;
- starts plain `git status --porcelain=v2` in a throwaway repository that
  has a submodule;
- starts a child process that starts a long-running grandchild process;
- polls `Job::query_process_id_list` every 5 ms in a monitor thread and logs
  every process id the job reports;
- drops the `Job` when the pipe reports end of file and then exits.

### Commands the runs can reach

- Cargo invokes `rustc`,
  the Windows `link.exe` linker,
  `lib.exe` and proc-macro helper programs;
  `win32job` has no build script.
  The stand-in's resolved dependency tree is in
  `keep/consumer-boundary/stand-in-cargo-tree.log`.
- `win32job` tests create and query a job object,
  assign the current process,
  set limits including kill-on-close,
  and use `rusty-fork` to re-execute
  test binaries for isolated job tests.
- The stand-in calls Win32 job object APIs through `win32job` and
  `std::process::Command` for `git.exe`,
  its child and grandchild.
- The PowerShell harness uses .NET process and pipe APIs and `pwsh`.
- Network endpoints inside the guest:
  `static.crates.io` and `index.crates.io` for crate sources,
  `static.rust-lang.org` for rustup and toolchains,
  `github.com`,
  `release-assets.githubusercontent.com`,
  `objects.githubusercontent.com` and `aka.ms` for PowerShell,
  Git for Windows,
  the tag archive and the Visual Studio Build Tools bootstrapper,
  and `download.visualstudio.microsoft.com` and Microsoft update endpoints
  the Build Tools installer uses.
  No host network call was made by candidate code.

### Isolation, limits and policy

- One local `libvirt` Windows guest named `wj1`,
  made through `mvm` with a private `XDG_RUNTIME_DIR` under
  `/run/user/1000/wj1/r` and a private `XDG_CONFIG_HOME` under
  `/run/user/1000/wj1/c`
  (short paths because libvirt's UNIX socket paths must stay under
  108 bytes),
  and a private `virtqemud` transient user service named
  `win32job-val-virtqemud.service`;
  2 vCPUs,
  6 GiB memory,
  40 GiB disk;
  destroyed by name through `mvm` at 2026-12-21T01:38:21Z before this
  record was committed,
  and `mvm --backend libvirt list --prefix wj1` answered
  `no VM begins this round's prefix`.
- Guest identity read inside the guest:
  Microsoft Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0,
  build 26100,
  2 logical processors,
  6290912 KB visible memory,
  about 35.9 GB free on `C:` before setup,
  PowerShell 5.1.26100.1591 present in the image,
  no `pwsh`,
  git,
  rustc,
  cargo or `link.exe` present before setup.
- Guest image:
  the cached `template-windows.qcow2`,
  baked from the Windows Server 2025 Standard Evaluation ISO used by `mvm`,
  with SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`
  measured on the host before the guest was made.
- No credentials,
  host home folder or repository mount were exposed to the
  guest;
  the guest working folder was `C:\wjval`,
  on the guest's own disk.
- Host commands ran in a `systemd-run --user --scope --slice=agent-work.slice`
  scope with `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight` and `RuntimeMaxSec` sized to the command;
  the private `virtqemud` ran as a transient user service in that slice
  with `CPUQuota=200%`,
  `MemoryMax=10G`,
  `TasksMax=1024`,
  `IOWeight=1` and `RuntimeMaxSec=10800`,
  with `XDG_RUNTIME_DIR=/run/user/1000/wj1/r`,
  `XDG_CONFIG_HOME=/run/user/1000/wj1/c`
  and a `qemu.conf` there setting `stdio_handler = "file"`
  so libvirt did not start the host's AppArmor-confined `virtlogd`.
- Wall-clock bounds inside the guest were per step,
  with a recorded deadline
  for each command;
  long commands ran through the `process` tool.
- Success,
  failure,
  cleanup and stop conditions:
  every guest command's exit status and output were recorded;
  every test and boundary failure kept its whole output under the run
  scratch `keep/` folder under its own name;
  the guest was destroyed by name and `mvm list` confirmed it gone;
  the private daemon was stopped by the unit this run started;
  no process or unit this run started was left behind.
- No process,
  guest,
  script or command of this run was published anywhere;
  nothing was posted to GitHub or another service.

## Host failures and diagnoses

- `mvm --backend libvirt create ... win32job-val-1` at
  2026-12-21T01:07:56Z and 01:08:53Z failed before the guest booted:
  `virsh --connect qemu:///session start mvm-win32job-val-1` reported
  `Failed to connect to ... fs0-fs.sock: Connection refused`,
  and the guest's `virtiofsd` log held
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
  Each failed create left the guest defined and shut off;
  both were destroyed by name through `mvm` at 01:08:29Z and 01:10:28Z.
- Diagnosis of those two:
  another run's leftover `virtqemud` process was serving the shared
  `/run/user/1000/libvirt` socket from a restricted user namespace
  (its `/proc/<pid>/uid_map` read `1000 1000 1` instead of the host's own
  mapping),
  so `newuidmap` could not add the subordinate uid range,
  and the shared `mvm-libvirt-session.service` had `MainPID=0` while older
  guests kept its cgroup loaded.
  This run does not stop another run's process or the shared unit.
  It started its own `virtqemud` through a private `XDG_RUNTIME_DIR`.
- Further attempts before a guest booted,
  all with that private daemon:
  - runtime dir under the run scratch at 01:11:46Z:
    start failed because
    `virtlogd-sock` was absent;
    the private `virtqemud` had started a
    `virtlogd` that inherited the host's AppArmor `virtlogd` profile and
    could not open its pid file under the scratch path
    (`virtlogd (enforce)`,
    `Permission denied`).
    Setting `stdio_handler = "file"` in a private `qemu.conf` removed the
    need for `virtlogd`.
  - runtime dir under the run scratch at 01:12:50Z:
    start failed with
    `UNIX socket path ... too long` for libvirt's guest-agent channel.
  - runtime dir `/run/user/1000/wj1/r` with config in the run scratch at
    01:13:47Z:
    `domain 'mvm-win32job-val-1' already exists`;
    the earlier failed creates had left stale definitions in the run scratch's private
    libvirt config and in `~/.config/libvirt/qemu/`,
    and each was undefined
    through `mvm --backend libvirt destroy` under the daemon whose config
    held it at 01:14:25Z and 01:14:32Z.
  - final create of guest `wj1` at 01:15:48Z with both runtime dir and
    config under `/run/user/1000/wj1/`:
    succeeded,
    guest agent ready at
    01:16:15Z,
    ready at 01:16:25Z.
- Guest setup failures and fixes:
  - the first `setup1.ps1` run could not redirect its log to `C:\wjval`
    before the folder existed;
    the folder was created first and the script
    reran.
  - the first `fixture.ps1` run failed at `git submodule add` with
    `fatal: transport 'file' not allowed`;
    setting `GIT_ALLOW_PROTOCOL=file` and passing `-c protocol.file.allow=always` to each fixture git call
    fixed it,
    and the fixture rebuilt cleanly.
  - the first `setup-worker.ps1` build of the stand-in failed in the
    stand-in's own code:
    `error[E0382]` for `pids` moved into a `for` loop
    before the debug log borrowed it.
    Full output:
    `keep/consumer-boundary/stand-in-build-attempt-1-failed.log`.
    The stand-in was fixed to iterate over `&pids`,
    and the second build
    exited 0.

## Runs and observations

### Guest identity and tool versions

Measured inside the guest:

- Windows:
  `Microsoft Windows Server 2025 Standard Evaluation`,
  version `10.0.26100`,
  build `26100`,
  2 logical processors,
  `6290912` KB visible memory,
  `35887091712` bytes free on `C:` before setup.
- PowerShell:
  7.7.1 at `C:\wjval\pwsh\pwsh.exe`,
  verified against SHA-256
  `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`.
- Git:
  `git version 2.56.1.windows.2` at `C:\wjval\git\cmd\git.exe`,
  extracted from a PortableGit archive verified against SHA-256
  `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`.
- Rust:
  rustup init verified against SHA-256
  `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  rustc `1.100.1` (`20ddd0171` 2026-11-25),
  LLVM `23.1.5`,
  host `x86_64-pc-windows-msvc`,
  cargo `1.100.1` (`3acc79c0c` 2026-11-05).
- Linker:
  Visual Studio Build Tools 2022 installed with exit 0,
  `link.exe` at
  `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe`,
  Windows SDK libs version `10.0.26100.0`.
  The Build Tools bootstrapper SHA-256 was
  `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`.
- Crate:
  `win32job-2.1.0.crate` SHA-256 matched the vet report's value;
  the extracted crate's `Cargo.toml`,
  `src/job.rs` and `src/limits.rs`
  hashes match the CRLF form of the tag,
  and stripping `\r` matches the
  vet report's hashes.
  Logs:
  `keep/guest-setup/wj-setup1.log`,
  `keep/guest-setup/wj-rustup-msvc.log`,
  `keep/guest-setup/wj-setup-vs.log`,
  `keep/guest-setup/wj-fixture.log`.

### Upstream build and CI validation

Upstream CI workflows at tag `v2.1.0`:

- `.github/workflows/test.yml`:
  one job `test` on `windows-latest`,
  steps `actions/checkout@v7`,
  `actions-rs/toolchain@v1` with stable,
  and `actions-rs/cargo@v1` with `command: test`;
  its sole test command is `cargo test`.
  This is the default CI check for Windows x64.
- `.github/workflows/release.yml`:
  triggered only by a `v[0-9]+.[0-9]+.[0-9]+` tag push;
  runs `cargo-semver-checks-action@v2`,
  then `cargo publish` with
  `secrets.CRATES_IO_TOKEN` on `windows-latest`.
  It is left out of this validation:
  its purpose is a semver API diff gate and publishing on a version tag;
  it is not a default test or check on a branch or pull request;
  it needs a tag trigger and a crates.io token,
  and publishing is forbidden
  for this run;
  it cannot touch job object creation,
  assignment or end behaviour.
  No test,
  integration,
  fuzz or bench suite exists beside the unit tests
  and doctests that `cargo test` runs.

Published crate run,
command `cargo test` in
`C:\wjval\crate\win32job-2.1.0`:

- exit status 0;
- rustc/cargo versions as in section `Guest identity and tool versions`;
- crate resolved from its bundled lock;
- compiled in `27.63s`;
- unit tests:
  `error::tests::job_error_into_io_error`,
  `job::tests::it_works`,
  `limits::tests::kill_on_job_close_limits`,
  `limits::tests::affinity_limits`,
  `limits::tests::priority_class_limits`,
  `limits::tests::scheduling_class_limits`,
  `limits::tests::working_mem_limits`,
  `query::tests::accounting_info_maps_every_member`,
  `query::tests::query_proc_id`,
  `query::tests::ticks_to_duration`,
  `query::tests::query_basic_and_io_accounting`,
  11 passed,
  0 failed,
  0 ignored,
  0.53s;
- doctests:
  `src\lib.rs - (line 11)`,
  `src\lib.rs - (line 29)`,
  `src\lib.rs - test_readme::_DoctestReadme (line 80)`,
  `src\lib.rs - test_readme::_DoctestReadme (line 98)`,
  4 passed,
  0 failed,
  0 ignored,
  1.21s.
  Logs:
  `keep/upstream-tests/cargo-test.log` and `keep/upstream-tests/run-cargo-test.out`.

CI-equivalent checkout run,
command `cargo test` in the unpacked tag
archive `C:\wjval\ci-src\win32job-rs-2.1.0`:

- the tag archive has no `Cargo.lock` (`lock_present=False`);
- tag file SHA-256 values matched the vet report's three values;
- exit status 0;
- cargo resolved a fresh lock:
  `getrandom` `0.4.4` (against the published
  crate's lock `0.4.3`),
  all other versions equal to the published lock;
  the generated lock's SHA-256 was
  `52a1ec6cdb9f937a4b601edab6fbb6d45796ec87914722727afe10c78a5139d9`;
- same 11 unit tests and 4 doctests all passed,
  unit tests 0.20s and doctests 0.75s;
- logs:
  `keep/upstream-tests/ci-cargo-test.log` and `keep/upstream-tests/run-ci-check.out`.

Stand-in build:
`cargo build --release` in `C:\wjval\worker` with
`win32job = { path = "../crate/win32job-2.1.0" }` exited 0;
`cargo tree` resolved `win32job v2.1.0`,
`thiserror v1.0.69`,
`windows v0.62.2` and its `windows-*`,
`syn`,
`quote`,
`proc-macro2` dependencies,
all matching the published crate's lock;
logs:
`keep/consumer-boundary/stand-in-build/run-worker-build.out`,
`keep/consumer-boundary/stand-in-build/worker-build.log` and
`keep/consumer-boundary/stand-in-cargo-tree.log`.

### Consumer-boundary stand-in and harness

- Fixture repository `C:\wjval\fixture-repo`:
  git repository with 5000 files under 25 directories and one submodule
  `sub` pointing at `C:/wjval/fixture-sub`,
  submodule commit `63841e33d8884331e6bb85306210ac4b3f21899f`.
  During setup a clean `git status --porcelain=v2` took 244 ms and returned
  no lines.
  Before the consumer runs,
  `sub/sub.txt` was modified so the repository
  reports the submodule:
  `1 .M S.M. 160000 160000 160000 63841e33d8884331e6bb85306210ac4b3f21899f 63841e33d8884331e6bb85306210ac4b3f21899f sub`.
  A dirty-submodule `git status --porcelain=v2` took 102 ms.
- The stand-in `wj-worker.exe` (source and manifest written for this run,
  kept under the run scratch) creates one anonymous job with
  `ExtendedLimitInfo::new().limit_kill_on_job_close()`,
  `Job::create_with_limit_info(&info)` and `job.assign_current_process()`,
  logs `job_created_and_assigned pid=... handle=...`,
  spawns `git status --porcelain=v2` with working directory
  `C:\wjval\fixture-repo`,
  spawns `wj-worker.exe child <run-dir>` which spawns
  `wj-worker.exe grandchild <run-dir>` sleeping 300 seconds,
  writes `ready.txt` with the four pids,
  then blocks reading its standard input.
  On EOF it logs `pipe_eof`,
  stops its monitor thread,
  logs `job_members_before_drop=[...]`,
  logs `dropping_job` and drops the `Job`.
- The monitor thread calls `job.query_process_id_list()` every 5 ms and
  logs each new pid as `job_member pid=...`;
  every run's `worker.log`
  shows the worker,
  git,
  git's children,
  child and grandchild as job
  members.
- PowerShell inner session `inner.ps1` starts the stand-in as a .NET
  `Process` with `RedirectStandardInput = $true`,
  holds the write end as
  `$p.StandardInput` and,
  on the ending trigger from the driver:
  calls `$p.StandardInput.Close()` for pipe close,
  calls `exit 0` for normal exit,
  or stays idle until killed for the external kill case.
- PowerShell driver `driver.ps1` starts a fresh `pwsh` inner session per
  run,
  polls for `ready.txt`,
  scans process names from the start,
  records which tracked pids are alive just before the ending,
  writes the trigger or calls `Stop-Process -Id <pwsh pid> -Force` from
  outside the session,
  then polls each pid with
  `[System.Diagnostics.Process]::GetProcessById` every 5 ms until all are
  gone or 30 s pass.
  `ending_start_utc` is taken immediately before the trigger write or the
  `Stop-Process` call;
  `ended_ms_after_ending` is the first poll that
  found the pid gone,
  so it includes the poll and any scan granularity.
  A final `Get-CimInstance Win32_Process` scan reports any process named
  `wj-worker.exe` or `git*.exe` running `status` that still stands.
- Each run used a fresh run folder under `C:\wjval\runs\<ending>-<n>`;
  the fixture repository was reused unchanged.

### Consumer-boundary results

In all runs,
no process outlived an ending:
every listed process ended,
every run logged `marker_survivors=none`,
and no run reported `SURVIVED`.
In every run the stand-in pool of processes was the worker,
plain `git`,
git's child processes (each named `git` in the process scan or recorded
as a job member pid),
the child and the long-running grandchild.
A process with `alive_at_trigger=False` had already ended before the
ending action;
its `ended_ms_after_ending` is the first poll after the
ending that found it gone.
`name=unknown` means the driver's name scan did not catch the pid before
the ending;
its role comes from `ready.txt` and its pid from the ready file
or `worker.log`.

#### Pipe close

Run 1,
ending start `2026-12-21T01:35:27.9558179Z`:

- worker,
  `wj-worker`,
  pid 3188,
  alive at trigger,
  ended 37 ms after.
- git,
  `git`,
  pid 2028,
  not alive at trigger,
  gone by 14 ms after.
- git child,
  `git`,
  pid 3856,
  not alive at trigger,
  gone by 12 ms after.
- git child,
  `git`,
  pid 5900,
  not alive at trigger,
  gone by 14 ms after.
- child,
  `wj-worker`,
  pid 2564,
  alive at trigger,
  ended 37 ms after.
- grandchild,
  `wj-worker`,
  pid 3640,
  alive at trigger,
  ended 37 ms after.
- inner log:
  ready at `01:35:27.8735828Z`,
  trigger seen `01:35:27.9769962Z`,
  pipe closed `01:35:27.9854787Z`.
- `worker.log`:
  job members after spawn
  `[3188, 2028, 2564, 3856, 3640]`,
  later member `5900`,
  members before drop `[3188, 2564, 3640]`.
- the PowerShell session stayed alive after the pipe closed until the
  driver wrote `done.txt`;
  it exited at `01:35:28.1967462Z`.

Run 2,
ending start `2026-12-21T01:35:29.2663565Z`:

- worker,
  `wj-worker`,
  pid 5244,
  alive at trigger,
  ended 61 ms after.
- git,
  `git`,
  pid 5400,
  alive at trigger,
  ended 21 ms after.
- git child,
  `git`,
  pid 6900,
  alive at trigger,
  ended 19 ms after.
- git child,
  `git`,
  pid 4892,
  not alive at trigger,
  gone by 21 ms after.
- child,
  `wj-worker`,
  pid 3044,
  alive at trigger,
  ended 61 ms after.
- grandchild,
  pid 6336,
  alive at trigger,
  ended 61 ms after.
- inner log:
  ready at `01:35:29.2173134Z`,
  trigger seen `01:35:29.2953390Z`,
  pipe closed `01:35:29.3044673Z`.
- `worker.log`:
  members after spawn `[5244, 5400, 3044]`,
  later members `6900`,
  `6336`,
  `4892`,
  members before drop `[5244, 3044, 6336]`.
- the PowerShell session exited at `01:35:29.5008510Z`.

Run 3,
ending start `2026-12-21T01:35:30.5055934Z`:

- worker,
  `wj-worker`,
  pid 3416,
  alive at trigger,
  ended 46 ms after.
- git,
  `git`,
  pid 1344,
  not alive at trigger,
  gone by 14 ms after.
- git child,
  `git`,
  pid 3476,
  not alive at trigger,
  gone by 13 ms after.
- child,
  `wj-worker`,
  pid 6020,
  alive at trigger,
  ended 46 ms after.
- grandchild,
  `wj-worker`,
  pid 2244,
  alive at trigger,
  ended 46 ms after.
- `worker.log` also records another job member pid 332 joining at
  `1797816930459` and gone before drop;
  the process scan did not catch
  its name.
- `worker.log`:
  members after spawn
  `[3416, 1344, 6020, 2244, 3476]`,
  later member `332`,
  members before drop `[3416, 6020, 2244]`.
- inner log:
  ready at `01:35:30.4403991Z`,
  trigger seen `01:35:30.5200822Z`,
  pipe closed `01:35:30.5290145Z`.
- the PowerShell session exited at `01:35:30.6769470Z`.

#### PowerShell normal exit

Run 1,
ending start `2026-12-21T01:35:31.7040077Z`:

- worker,
  `wj-worker`,
  pid 2296,
  alive at trigger,
  ended 100 ms after.
- git,
  `git`,
  pid 2708,
  alive at trigger,
  ended 98 ms after.
- git child,
  `git`,
  pid 5672,
  alive at trigger,
  ended 100 ms after.
- child,
  `wj-worker`,
  pid 1504,
  alive at trigger,
  ended 100 ms after.
- grandchild,
  pid 3924,
  alive at trigger,
  ended 100 ms after.
- `worker.log` also records job member pid 4340 joining before drop and
  listed in `job_members_before_drop=[2296, 2708, 1504, 3924, 5672, 4340]`;
  the process scan did not catch its name.
- inner log:
  ready at `01:35:31.6233113Z`,
  normal exit at
  `01:35:31.7496155Z`;
  PowerShell process exit recorded 74 ms after ending.

Run 2,
ending start `2026-12-21T01:35:32.9855033Z`:

- worker,
  `wj-worker`,
  pid 1444,
  alive at trigger,
  ended 121 ms after.
- git,
  `git`,
  pid 2856,
  alive at trigger,
  ended 75 ms after.
- git child,
  `git`,
  pid 1940,
  alive at trigger,
  ended 75 ms after.
- git child,
  `git`,
  pid 1816,
  first seen after the ending trigger,
  gone by 48 ms after;
  `worker.log` records it as job member at
  `1797816933007`,
  before EOF at `1797816933043`,
  and not in
  `job_members_before_drop`.
- child,
  pid 692,
  alive at trigger,
  ended 122 ms after.
- grandchild,
  pid 944,
  alive at trigger,
  ended 122 ms after.
- inner log:
  ready at `01:35:32.9800911Z`,
  normal exit at
  `01:35:33.0222104Z`;
  PowerShell process exit recorded 66 ms after ending.
- `worker.log`:
  members before drop `[1444, 2856, 692, 944, 1940]`.

Run 3,
ending start `2026-12-21T01:35:34.1506786Z`:

- worker,
  `wj-worker`,
  pid 5596,
  alive at trigger,
  ended 59 ms after.
- git,
  `git`,
  pid 6616,
  not alive at trigger,
  gone by 16 ms after.
- child,
  `wj-worker`,
  pid 6604,
  alive at trigger,
  ended 59 ms after.
- grandchild,
  pid 1120,
  alive at trigger,
  ended 59 ms after.
- `worker.log` also records job members pids 7132 and 2280 joining and
  gone before drop;
  the process scan did not catch their names.
- inner log:
  ready at `01:35:34.0772680Z`,
  normal exit at
  `01:35:34.1807658Z`;
  PowerShell process exit recorded 59 ms after ending.

#### External PowerShell kill

Run 1,
ending start `2026-12-21T01:35:35.1492191Z`,
killed PowerShell pid 3556 with `Stop-Process -Force` from the driver:

- worker,
  `wj-worker`,
  pid 4076,
  alive at trigger,
  ended 44 ms after.
- git,
  pid 6500,
  alive at trigger,
  ended 43 ms after.
- git child,
  `git`,
  pid 6696,
  alive at trigger,
  ended 42 ms after.
- child,
  pid 6764,
  alive at trigger,
  ended 44 ms after.
- grandchild,
  pid 6540,
  alive at trigger,
  ended 44 ms after.
- `worker.log`:
  members before drop `[4076, 6500, 6764, 6540, 6696]`,
  with an extra member pid 6928 joining and gone before drop.
- PowerShell process exit recorded 45 ms after ending.

Run 2,
ending start `2026-12-21T01:35:36.1473832Z`,
killed PowerShell pid 392:

- worker,
  `wj-worker`,
  pid 3484,
  alive at trigger,
  ended 52 ms after.
- git,
  `git`,
  pid 4060,
  alive at trigger,
  ended 53 ms after.
- git child,
  `git`,
  pid 520,
  alive at trigger,
  ended 53 ms after.
- child,
  `wj-worker`,
  pid 6268,
  alive at trigger,
  ended 53 ms after.
- grandchild,
  pid 6252,
  alive at trigger,
  ended 53 ms after.
- `worker.log`:
  members before drop `[3484, 4060, 6268, 6252]`,
  with an extra member pid 3196 joining and gone before drop.
- PowerShell process exit recorded 55 ms after ending.

Run 3,
ending start `2026-12-21T01:35:37.1797126Z`,
killed PowerShell pid 6936:

- worker,
  `wj-worker`,
  pid 5532,
  alive at trigger,
  ended 37 ms after.
- git,
  `git`,
  pid 3856,
  alive at trigger,
  ended 36 ms after.
- git child,
  `git`,
  pid 2668,
  alive at trigger,
  ended 35 ms after.
- git child,
  `git`,
  pid 4448,
  alive at trigger,
  ended 37 ms after.
- child,
  `wj-worker`,
  pid 3840,
  alive at trigger,
  ended 36 ms after.
- grandchild,
  pid 4392,
  alive at trigger,
  ended 37 ms after.
- `worker.log`:
  members before drop `[5532, 3856, 3840, 4392, 2668]`.
- PowerShell process exit recorded 39 ms after ending.

### Survivors and cleanup

- No process outlived any ending in any of the nine runs:
  no `SURVIVED` line,
  `marker_survivors=none` in every `result.txt`,
  and every job process alive at the ending ended within 122 ms.
- Leftover PowerShell processes after each run:
  the inner session of a pipe-close run stayed alive by design until the
  driver wrote `done.txt` and then exited;
  normal-exit and kill runs ended their PowerShell process as the ending.
- A guest-wide process scan after the matrix,
  for `wj-worker.exe`,
  `git*.exe` and `pwsh.exe`,
  returned no process.
- No process of the stand-in,
  git or PowerShell was left in the guest
  before destroy.
- Per-run logs are under
  `keep/consumer-boundary/pipe-close/run-1` to `run-3`,
  `keep/consumer-boundary/normal-exit/run-1` to `run-3` and
  `keep/consumer-boundary/kill-pwsh/run-1` to `run-3`,
  each holding `result.txt`,
  `inner.log`,
  `worker.log` and `processes.log`.
  The console capture of the matrix is
  `keep/consumer-boundary/matrix-console.log`.

### Run failures and diagnoses

- First consumer attempt `pipe-close-1` at
  `2026-12-21T01:31:32Z` failed before the worker started its job
  children:
  `worker.log` held `git_spawn_failed error=Error { kind: NotFound, message: "program not found" }`
  and the driver ended with `FAILED ending=pipe-close ready_missing`.
  Diagnosis:
  the inner PowerShell session inherited a PATH without
  `C:\wjval\git\cmd`,
  so `Command::new("git")` found no program.
  The harness was fixed by prepending `C:\wjval\git\cmd` to PATH in
  `inner.ps1`;
  this is a harness defect,
  not a candidate failure.
  Kept outputs:
  `keep/consumer-boundary/pipe-close-attempt-1-failed-driver.log` and
  `keep/consumer-boundary/pipe-close-attempt-1-failed-worker.log`.
- First matrix driver invocation failed because a host `printf` format
  interpreted backslash sequences in the guest command line and split the
  Windows paths;
  no guest run started from it.
  Full output:
  `keep/consumer-boundary/matrix-attempt-1-failed-quoting.log`.
  The matrix was moved into `matrix.ps1` inside the guest and reran cleanly.
- The stand-in's first compile failure is recorded under
  `Host failures and diagnoses`.
- No candidate test or consumer-boundary failure occurred:
  every `cargo test` run exited 0 and every consumer run had no survivor.

## Evidence limits and what was not done

- Only one finalist,
  `win32job` `2.1.0`,
  was validated here.
  No scoring,
  weighting,
  sensitivity,
  ranking or comparison with another
  finalist ran,
  and no recommendation is made.
- Only Windows Server 2025 Standard Evaluation build 26100 x64,
  PowerShell 7.7.1,
  Git 2.56.1 and rustc 1.100.1 with MSVC were run.
  PowerShell versions differ from the owner's PowerShell 7.7.1 only by
  the same 7.7.1 build recorded in the prototype;
  Windows build and
  Git version could differ from the owner's workstation.
- The stand-in is a made-up worker for this validation,
  not the shipped
  `async-prompt` worker.
  Its pipe is the .NET `Process.StandardInput` pipe;
  the design's eventual PowerShell pipe creation and lifetime were not
  exercised beyond that pipe.
- The consumer test launched `git status --porcelain=v2` in a repository
  with a modified submodule so porcelain v2 prints a submodule line;
  git's child processes were observed as job members and as `git`
  processes in the scan,
  but their individual command lines were not
  captured.
- The process-name scan sometimes missed a short-lived process name
  (`name=unknown`) or a very short-lived job member pid that only
  `worker.log` recorded;
  the role and pid still appear in the listing
  above where the ready file or job query recorded them.
- The external PowerShell kill was `Stop-Process -Id <pid> -Force` from
  another PowerShell process (`TerminateProcess`),
  not a console control
  event or a window close from a terminal emulator.
  No real Windows Terminal or OVS console host was driven.
- The start-to-assignment race (a child spawned before
  `assign_current_process`) was not probed;
  the stand-in assigns its own
  process before spawning any child,
  so the run exercised job membership
  and kill-on-close from assignment onward.
- `cargo-semver-checks`,
  `cargo publish`,
  crate release uploads and any
  GitHub workflow dispatch were not run.
- The tag archive run resolved `getrandom` `0.4.4` where the published
  crate lock holds `0.4.3`;
  both test runs passed.
- The host's AppArmor profile and shared `mvm-libvirt-session` conflict
  were worked around with a private `virtqemud` and a private config,
  not fixed on the host;
  the host-side remediation belongs to the
  coordinating session.
- The private runtime and config directories `/run/user/1000/wj1/r` and
  `/run/user/1000/wj1/c` were left in place after the daemon unit stopped,
  because this run deletes only inside its scratch folder;
  they are ephemeral under `/run/user` and hold no guest.
- No second-vendor or second-agent reviewer checked this record.
  The record is unapproved and non-final.

## Terminal state of this record

- Finalist validation for `win32job` `2.1.0` on Windows x64:
  upstream `cargo test` passed on both the published crate and the
  CI-equivalent tag checkout;
  the consumer boundary with pipe close,
  PowerShell normal exit and
  external PowerShell kill had no process outlive an ending in any run.
- Recommendation:
  none.
- Score:
  not applicable.
- The project declares completion (rule `SGO`).
