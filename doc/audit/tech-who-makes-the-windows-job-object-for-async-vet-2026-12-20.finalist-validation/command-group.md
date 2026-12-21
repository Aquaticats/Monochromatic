# Finalist validation: `command-group` 5.0.1 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `command-group` `5.0.1`,
  source repository [`watchexec/command-group`](https://github.com/watchexec/command-group),
  tag `v5.0.1`,
  commit `790d818d67ef091166bada894e1694cb543792bb`,
  crates.io checksum `a68fa787550392a9d58f44c21a3022cfb3ea3e2458b7f85d3b399d0ceeccf409`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Started:
  2026-12-20T20:08:20-05:00.
- Last updated:
  2026-12-20T21:02:00-05:00.
- What was done and checked:
  the source clone and execution manifest were written before any candidate code ran;
  one Windows guest was created through `mvm`,
  built the candidate and its upstream Windows x64 checks,
  ran the consumer-boundary harness for three endings with three repetitions each,
  and was destroyed through `mvm` afterward;
  this Pi run wrote and checked this record,
  and no second reviewer or independent check ran.
- What is open:
  scoring and recommendation,
  which this record does not do;
  a second-vendor review;
  the owner's choice;
  the upstream doctest failure and the Rust 1.68 dependency-resolution
  failure are recorded as observations and not fixed;
  the host AppArmor workaround recorded in Amendment 1 is run-local.

## Execution manifest

Written 2026-12-20T20:08:20-05:00 before the first guest command and before any candidate code ran.

### Candidate and source pin

- Clone origin:
  `https://github.com/watchexec/command-group`,
  cloned with `gh repo clone watchexec/command-group <scratch>/source/command-group -- --depth 1`,
  then checked out at tag `v5.0.1`.
- Revision:
  commit `790d818d67ef091166bada894e1694cb543792bb`,
  commit date 2023-11-18T21:46:34+13:00.
- Crates.io checksum for `command-group` `5.0.1`:
  `a68fa787550392a9d58f44c21a3022cfb3ea3e2458b7f85d3b399d0ceeccf409`,
  as recorded in the vet report;
  the guest build uses the cloned tag `v5.0.1` source.
- Source checksums read from the clone:
  - `Cargo.toml` SHA-256:
    `08a5e2f5b8c792b87fbad22e06d1b9d3bc442b9b6a46f803846f684a5587ccd9`;
  - `README.md` SHA-256:
    `e774fd71202fa603a0f68b8997bf1b334098023fa058f795a758c593c678e404`;
  - `COPYRIGHT` SHA-256:
    `79e3d78732053b970daae13f4240900019285afd4ce4bb9aa24bb18688cc1708`;
  - `src/lib.rs` SHA-256:
    `8bd09fed4059c44e27e76fc2f9c10adccd8ed3ef3dcd6df23c3988575a01becd`;
  - `src/winres.rs` SHA-256:
    `7e64a02edbaab160de1a53769ab2ae6fa828314cc248ec1b053a35e101901191`;
  - `src/builder.rs` SHA-256:
    `4df1a7a3ee7ac6cd64faa0025b7fd127a391579a2bd2bf75f34257df1157dc03`;
  - `src/stdlib.rs` SHA-256:
    `11d043d4a91b091c3ede026c03e39d34848086de0809cb4a3ad645c2ce65e8af`;
  - `src/stdlib/windows.rs` SHA-256:
    `9b3947292a35890a751a3364dded9e7b8fe1de6f909b3dd167edd9c75c69f5b6`;
  - `src/stdlib/child.rs` SHA-256:
    `bea678bdfd001bb4229fb12b8430f42f551f663d10c78f14c0ced6d81995ca1d`;
  - `src/stdlib/child/windows.rs` SHA-256:
    `c939a67f67cbea1c7865d96fe41519d97991d2b60b8f571e2e97fd47bbdb89e7`;
  - `src/tokio.rs` SHA-256:
    `8a627aa09dadad7043c5fffbbaa64d22f35290e49e357b2500bee796fccad49e`;
  - `src/tokio/windows.rs` SHA-256:
    `35e7b433ba9c6e89d7ff4a2db9b238304b5da39101a13627f3eb50a033c9aaf5`;
  - `src/tokio/child/windows.rs` SHA-256:
    `e95b3f5866e7faa03097e2d2a65efcecd7d8c4eed7026fb70340f19cea4ba23d`;
  - `tests/stdlib_windows.rs` SHA-256:
    `432928e2a67e66c19f1847fafe264b2ce0bbf5a43e2bf57306bfe8725786a99c`;
  - `tests/tokio_windows.rs` SHA-256:
    `c9daadceb8d76811af153d50179ad73c7ce5c882a226df94b967ac7fa1545b0c`;
  - `.github/workflows/test.yml` SHA-256:
    `2f85f1135368f63e756e5c26c5f687ad8cbd7a5dd6ae6c4d16c126cf642b5df0`.
- Files inspected to establish the command tree:
  - `Cargo.toml`:
    library manifest,
    features `default` and `with-tokio`,
    Windows dependency `winapi` `0.3.9`,
    Unix dependency `nix` `0.27.1`,
    dev dependency `tokio` `1.10.0`,
    explicit examples,
    and no `build.rs`.
  - `README.md`,
    `COPYRIGHT`,
    `CHANGELOG.md`:
    licence and succession notice.
  - `src/lib.rs`,
    `src/builder.rs`,
    `src/stdlib.rs`,
    `src/stdlib/child.rs`,
    `src/stdlib/windows.rs`,
    `src/stdlib/unix.rs`,
    `src/stdlib/erased.rs`,
    `src/winres.rs`,
    `src/unix_ext.rs`,
    `src/tokio.rs`,
    `src/tokio/child.rs`,
    `src/tokio/windows.rs`,
    `src/tokio/unix.rs`,
    `src/tokio/erased.rs`:
    production source.
  - `tests/stdlib_windows.rs`,
    `tests/tokio_windows.rs`,
    `tests/stdlib_unix.rs`,
    `tests/tokio_unix.rs`:
    integration tests.
  - `examples/basic.rs`,
    `examples/builder.rs`,
    `examples/async.rs`,
    `examples/kill_on_drop.rs`,
    `examples/daemon.rs`,
    `examples/with_flags.rs`:
    examples compiled by `--all-targets` and not run by the tests.
  - `.github/workflows/test.yml`:
    the only workflow;
    jobs `test` and `formatting`.
  - `bin/version`:
    release helper script,
    excluded from the crate and not run by the CI workflow.
  - A search found no `build.rs`,
    no `build =` and no lifecycle script in the candidate repository.
- The source inspection copy and checksum list are kept in the run's `keep/`
  folder as `keep/command-group-5.0.1-source-inspection.txt` and `keep/command-group-5.0.1-sha256.txt`.

### Exact top-level commands

Guest setup,
not candidate code:

- PowerShell 7.7.1 is installed in the guest from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`
  and verified against SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  the value recorded by the PowerShell on Windows prototype record.
- MinGit 2.56.1.2 is downloaded in the guest from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip`
  and its SHA-256 is recorded from the guest's `Get-FileHash`.
- Rust toolchain is installed in the guest with rustup from
  `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe`
  and its `.sha256`,
  with `stable` and `1.68.0` toolchains and the `clippy` and `rustfmt` components,
  using the guest's own linker toolchain.
- Microsoft Visual Studio Build Tools are installed in the guest from
  `https://aka.ms/vs/17/release/vs_BuildTools.exe` for the MSVC linker and Windows SDK,
  as recorded in Amendment 2.
- The candidate source archive is created on the host from the pinned clone
  and moved into the guest with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt push <guest> <archive> <guest-path>`
  or copied through the guest's shared folder when that route is present.
- Logs and measurement files move back with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt pull <guest> <guest-path> <host-path>`
  or through the guest's shared folder into the run's `keep/` folder.

Candidate build and upstream checks,
run inside the guest from the cloned `command-group` tag `v5.0.1` folder:

- `cargo test --features default --all-targets` on `stable` and `1.68.0`;
- `cargo test --features with-tokio --all-targets` on `stable` and `1.68.0`;
- `cargo clippy --features default` on `stable` and `1.68.0`;
- `cargo clippy --features with-tokio` on `stable` and `1.68.0`;
- `cargo fmt --check` on `stable`;
- `cargo test --doc --features default` and `cargo test --doc --features with-tokio` on `stable` as extra non-default
  doctest checks;
- `cargo tree --features default` and `cargo tree --features with-tokio` for `x86_64-pc-windows-msvc`.
- The CI workflow runs the `test` job on `windows-latest` for both toolchains
  and both feature sets with exactly those `cargo test` and `cargo clippy` commands;
  the `formatting` job runs `cargo fmt --check` on `ubuntu-latest`,
  and this run runs the same command in the guest.

Consumer-boundary stand-in,
written for this run and built in the guest with the candidate source as a path dependency:

- `cargo build --release` in the stand-in's folder;
- `pwsh -NoLogo -NoProfile -File C:\validate\harness\controller.ps1 <ending> <run-index>`
  for each ending and repetition.

### Commands the runs can reach

- Cargo invokes `rustc`,
  `cargo-clippy`,
  `rustfmt` and the MSVC linker `link.exe` for `x86_64-pc-windows-msvc`,
  and downloads dependency sources from crates.io.
  The candidate has no build script;
  dependency crates such as `winapi`,
  `tokio` and `async-trait` may run their own `build.rs` or proc-macro code inside the same guest boundary.
- `tests/stdlib_windows.rs` and `tests/tokio_windows.rs` spawn `powershell.exe /C echo hello`,
  `powershell.exe /C pause` and `findstr ^` through plain `Command` and grouped commands.
  They touch no network and write no file except Cargo build output.
- The examples compiled by `--all-targets` name `python3`,
  `ls`,
  `watch`,
  `yes` and a HTTP server;
  they are compiled,
  not run.
- The consumer-boundary harness uses `command-group` `5.0.1` as a path dependency.
  Its supervisor spawns a worker through `.group().kill_on_drop(true).spawn()`.
  The worker opens a named pipe read end,
  starts plain `git status --porcelain=v2` in a throwaway repository with a submodule,
  and starts a copy of itself as a child that starts a copy of itself as a long-running grandchild.
- The PowerShell controller creates the named pipe server,
  starts a fresh target `pwsh` process,
  observes process creation and exit through `Get-CimInstance Win32_Process`
  and `Get-Process`,
  closes the pipe in the first ending,
  waits for a normal session exit in the second,
  and calls `Stop-Process` on the target session in the third.
- `git` runs only inside the throwaway guest repository,
  with no remote and no network access.

### Expected reads, writes, subprocesses and network

- Reads:
  the cloned `command-group` source in the guest,
  the guest's toolchains,
  the stand-in source and the throwaway repository.
- Writes:
  the guest's PowerShell,
  MinGit,
  rustup,
  Visual Studio and Cargo folders under the disposable Administrator profile;
  `C:\validate` for the source,
  harness,
  throwaway repository,
  logs and measurements;
  the guest's shared folder when the file-transfer route uses it.
- Subprocesses:
  `cargo`,
  `rustc`,
  `link.exe`,
  test binaries,
  `powershell.exe`,
  `findstr`,
  the stand-in supervisor,
  worker,
  child,
  grandchild,
  `git`,
  its submodule status children if any,
  and the controller's target `pwsh`.
- Network endpoints inside the guest:
  `github.com` and `objects.githubusercontent.com` for PowerShell 7.7.1 and MinGit;
  `static.rust-lang.org` and `win.rustup.rs` for rustup and the Rust toolchain;
  `aka.ms`,
  `download.visualstudio.microsoft.com` and Microsoft's CDN hosts
  for the Build Tools installer;
  `index.crates.io` and `static.crates.io` for crate resolution.
  No credentials are sent.

### Guest, boundaries and ceilings

- One local `libvirt` Windows guest made with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 val-job-command-group-1`,
  from `~/Monochromatic`,
  and destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy val-job-command-group-1`,
  then checked gone with `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`.
- Guest image:
  the repository's baked Windows Server 2025 Standard Evaluation template,
  `template-windows.qcow2`,
  SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`;
  the guest disk is a disposable qcow2 overlay under `~/.local/share/mvm/vms`.
- Guest size:
  2 vCPUs,
  6 GiB of memory and a 40 GiB disk.
- Process and file-descriptor limits:
  Windows guest defaults,
  bounded by the guest's 2 vCPUs and 6 GiB.
- Guest working folder:
  `C:\validate`,
  disposable and removed with the guest.
- No real credentials,
  no host home folder mounted,
  no network server outside the guest,
  and no repository mount from the host.
- Network is enabled inside the guest only for the separately inspected toolchain and crate downloads;
  candidate code and tests run after those downloads and need no network.
- Wall-clock ceilings:
  guest create under the mvm guest-agent wait (five minutes);
  each setup command bounded to 30 minutes;
  Build Tools install bounded to 45 minutes;
  each cargo build or test command bounded to 30 minutes;
  each consumer-boundary run bounded to two minutes with a 15 second observation window after the ending;
  the whole task bounded by the driver session.
- Success:
  the toolchain and upstream checks complete in the guest with recorded exit status;
  every ending run records every process the run started,
  which survived and how long the rest took to end.
- Failure:
  every failure keeps its whole output in `keep/` under its own name and is diagnosed in this record.
- Cleanup:
  the guest is destroyed by name before the record is committed,
  and the final listing is recorded.
- Stop conditions:
  an unexpected host permission error,
  an unbounded or undeclared command discovered in the tree,
  a run that cannot be bounded,
  or a process that outlives an ending.
- Deviations from the skill's default isolation:
  the task requires a local Windows guest through `mvm` instead of a Linux container,
  6 GiB of memory instead of 2 GiB because the brief and Windows require it,
  and network enabled inside the guest for toolchain and crate downloads;
  the host repository is not mounted and credentials are absent.

### Amendment 1: host session-daemon failure and private daemon

Recorded 2026-12-20T20:15:30-05:00 after four failed `mvm create` attempts and
before any candidate code ran.

- The first two creates (`2026-12-21T01:08:31Z` and `01:11:46Z`) failed before the guest booted:
  `virsh --connect qemu:///session start mvm-val-job-command-group-1`
  reported `Failed to connect to ... fs0-fs.sock: Connection refused`.
  The guest's virtiofsd log held
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
  Each partial guest was destroyed by name through `mvm` at `01:08:59Z` and `01:11:49Z`,
  exit 0.
  Full outputs are `keep/failures/mvm-create-1-output.txt` and `keep/failures/mvm-create-2-output.txt`;
  the virtiofsd log is `keep/failures/mvm-val-job-command-group-1-fs0-virtiofsd.log`.
- Diagnosis measured on the host:
  `mvm` answered through another run's leftover `virtqemud` process
  (pid `3604598`,
  started by another run's scope) whose `/proc/3604598/uid_map` is `1000 1000 1` instead of the host mapping,
  so `newuidmap` cannot map `100000:65536`;
  the shared `mvm-libvirt-session.service` has `MainPID=0`.
  This run does not stop another run's process or the shared unit.
- Workaround:
  this run starts its own `/usr/bin/virtqemud --timeout=10800` as transient
  user service `val-job-command-group-1-virtqemud-b` in `agent-work.slice` with `CPUQuota=200%`,
  `MemoryMax=10G`,
  `TasksMax=1024`,
  `IOWeight=1` and `RuntimeMaxSec=10800`.
  Its `XDG_RUNTIME_DIR` is `/run/user/1000/vcg1`,
  a symlink to the run scratch folder `rt`,
  short enough for libvirt's unix socket paths.
  Every `mvm` command runs with `DBUS_SESSION_BUS_ADDRESS` unset and `XDG_RUNTIME_DIR=/run/user/1000/vcg1`.
- Two more creates failed on that private daemon before the guest booted:
  at `01:13:44Z` missing `.../libvirt/virtlogd-sock` because `virtlogd` could
  not create its pid file under the scratch path (AppArmor `virtlogd` profile denies it),
  kept in `keep/failures/mvm-create-3-output.txt` and `mvm-create-5-output.txt`;
  at `01:14:43Z` the guest-agent channel socket path was too long under the scratch root,
  kept in `keep/failures/mvm-create-4-output.txt`.
  Both partial guests were destroyed by name through `mvm`.
- The private daemon now uses `/run/user/1000/vcg1` and symlinks its
  `libvirt/virtlogd-sock` and `libvirt/virtlogd-admin-sock` to the shared
  sockets `/run/user/1000/libvirt/virtlogd-sock` and `virtlogd-admin-sock`;
  it does not stop or alter the shared daemon or its guests.
  The successful create at `2026-12-21T01:15:33Z` booted the guest and named it `val-job-command-group-1`.
- This workaround is run-local;
  the coordinator may replace it with an allowed AppArmor path.

### Amendment 2: Visual Studio Build Tools inside the guest

Recorded 2026-12-20T20:18:00-05:00 before the install runs.
The guest reports Windows Server 2025 Standard Evaluation,
Windows NT 10.0.26100.0,
PowerShell 5.1.26100.1591,
no git,
no pwsh and no `link.exe`,
`cl.exe` or `gcc.exe`.

- Install Microsoft Visual Studio Build Tools inside the guest from
  `https://aka.ms/vs/17/release/vs_BuildTools.exe` with
  `/quiet /wait /norestart /nocache --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended`,
  to provide the MSVC linker and Windows SDK that the Windows x64 Rust target needs.
  Endpoints reached by the installer are Microsoft's `aka.ms`,
  `download.visualstudio.microsoft.com` and its CDN hosts.
  It writes under `C:\Program Files (x86)\Microsoft Visual Studio`,
  `C:\Program Files (x86)\Windows Kits` and guest temporary folders,
  and is bounded to 45 minutes in the guest.

## Runs and observations

### Guest and tool setup

- Guest facts measured through `mvm exec` at 2026-12-21T01:16Z:
  `Microsoft Windows Server 2025 Standard Evaluation`,
  `Microsoft Windows NT 10.0.26100.0`,
  build `26100`,
  architecture `AMD64`,
  PowerShell `5.1.26100.1591`,
  command user `NT AUTHORITY\SYSTEM`,
  `C:` free space 33.69 GiB,
  `curl.exe` at `C:\WINDOWS\system32\curl.exe`,
  no `git.exe`,
  no `pwsh.exe`,
  no `link.exe`,
  `cl.exe` or `gcc.exe`,
  and `Z:` mounted from the guest's virtiofs share.
- Host failures before this guest booted are recorded in Amendment 1,
  with their full outputs in `keep/failures/`.
- The setup script `C:\validate\logs\setup-tools.log` ran with exit 0 in 56 s,
  and its whole stdout and stderr are kept as `keep/setup-tools-stdout.log` and `keep/setup-tools-stderr.log`.
- Downloaded files and hashes inside the guest:
  - `PowerShell-7.7.1-win-x64.zip` SHA-256:
    `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
    matching the value from the prototype record;
  - `MinGit-2.56.1.2-64-bit.zip` SHA-256:
    `e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28`;
  - `rustup-init.exe` SHA-256:
    `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
    matching the downloaded `.sha256` file.
- Versions installed and printed inside the guest:
  PowerShell `7.7.1`,
  Git `2.56.1.windows.2`,
  Rust stable `1.100.1` (`20ddd0171` 2026-11-25),
  Rust `1.68.0` (`2c8cc3432` 2023-03-06),
  Cargo `1.100.1` (`3acc79c0c` 2026-11-05).
- Build Tools install ran at 2026-12-21T01:19:23Z to `01:25:34Z` with exit code 0 and left MSVC `link.exe` at
  `C:\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe`;
  its bootstrapper SHA-256 was `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`,
  and its stdout and stderr are kept as `keep/install-buildtools-stdout.log` and `keep/install-buildtools-stderr.log`.
- The guest's `C:\validate` folder holds the tools,
  downloads,
  logs,
  runs,
  `source`,
  `harness`,
  `cargo` and `rustup`;
  all are removed with the guest when it is destroyed.

### Candidate source inspected

- The candidate's Windows spawn path is at `command-group@v5.0.1:src/stdlib/windows.rs:29-38`:
  it sets `CREATE_SUSPENDED`,
  calls `let (job, completion_port) = job_object(self.kill_on_drop)?`,
  spawns the child,
  calls `assign_child(child.as_raw_handle(), job)?`,
  and returns `GroupChild::new(child, job, completion_port)`.
- `command-group@v5.0.1:src/winres.rs:73-113` creates the job with `CreateJobObjectW`,
  creates the completion port,
  associates it,
  and sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` only when `kill_on_drop` is true;
  `src/winres.rs:32-37` closes the job and completion port handles in `JobPort::drop`;
  `src/winres.rs:117-150` assigns the child and resumes its threads by walking
  the system thread snapshot with `CreateToolhelp32Snapshot`.
- `command-group@v5.0.1:src/builder.rs:15-29` defaults `kill_on_drop` to `false`;
  `src/stdlib/child/windows.rs:62-64` implements `kill` with `TerminateJobObject`,
  and `:97-100` has `wait` call `wait_imp(INFINITE)` then `self.inner.wait()`.
- `command-group@v5.0.1:src/tokio/windows.rs:26-40` has the same spawn path
  for the async API;
  `src/tokio/child/windows.rs:97-124` waits on the inner child first and then the completion port,
  with two `ControlFlow` values marked `unused_must_use` in the build.

### Upstream build and checks

Logs for every step are in `keep/upstream-logs/`,
and the command summary is `keep/upstream-checks-stdout.log`.
All commands ran from `C:\validate\source\command-group` with `RUSTUP_HOME=C:\validate\rustup`,
`CARGO_HOME=C:\validate\cargo` and `PATH=C:\validate\tools\git\cmd;C:\validate\tools\pwsh;C:\validate\cargo\bin;...`.
Cargo resolved dependencies from crates.io on each step and wrote build output under `C:\validate\target`.

- `cargo +stable test --features default --all-targets`:
  exit 0,
  37.1 s;
  compiled and ran the library unit target (0 tests),
  `stdlib_unix` (0 tests,
  cfg-unix),
  `stdlib_windows` (15 passed,
  0 failed:
  `id_same_as_inner_group`,
  `inner_read_stdout_group`,
  `into_inner_write_stdin_group`,
  `inner_read_stdout_normal`,
  `into_inner_write_stdin_normal`,
  `kill_and_try_wait_normal`,
  `kill_and_try_wait_group`,
  `try_wait_after_die_normal`,
  `try_wait_after_die_group`,
  `wait_after_die_group`,
  `wait_after_die_normal`,
  `wait_group`,
  `wait_normal`,
  `wait_with_output_normal`,
  `wait_with_output_group`),
  `tokio_unix` (0 tests),
  `tokio_windows` (0 tests),
  and examples `basic` and `builder` (0 tests each);
  log `keep/upstream-logs/test-stable-default.log`.
- `cargo +stable test --features with-tokio --all-targets`:
  exit 0,
  47.2 s;
  `stdlib_windows` 15 passed,
  `tokio_windows` 15 passed (the same 15 names on Tokio),
  examples `async`,
  `basic`,
  `builder`,
  `daemon` and `kill_on_drop` compiled and ran 0 tests;
  log `keep/upstream-logs/test-stable-with-tokio.log`.
- `cargo +1.68.0 test --features default --all-targets`:
  exit 101,
  393.5 s;
  failed before compiling the candidate while resolving the current dev dependency graph,
  with `error: failed to parse manifest at ...\windows-link-0.101.0\Cargo.toml`
  and `this version of Cargo is older than the 2024 edition`;
  log `keep/upstream-logs/test-1.68-default.log`.
- `cargo +1.68.0 test --features with-tokio --all-targets`:
  exit 101,
  0.9 s;
  the same `windows-link v0.101.0` edition-2024 manifest failure from cached resolution;
  log `keep/upstream-logs/test-1.68-with-tokio.log`.
- `cargo +stable clippy --features default`:
  exit 0,
  2.0 s;
  warnings for tabs in doc comments,
  unused `ThreadSafeRawHandle`,
  empty doc comment and mismatched lifetime syntaxes;
  log `keep/upstream-logs/clippy-stable-default.log`.
- `cargo +stable clippy --features with-tokio`:
  exit 0,
  6.1 s;
  warnings including `needless_pub_self` and two unused `ControlFlow` values;
  log `keep/upstream-logs/clippy-stable-with-tokio.log`.
- `cargo +1.68.0 clippy --features default`:
  exit 0,
  5.5 s;
  warning for tabs in doc comments;
  log `keep/upstream-logs/clippy-1.68-default.log`.
- `cargo +1.68.0 clippy --features with-tokio`:
  exit 101,
  0.6 s;
  the same `windows-link v0.101.0` edition-2024 manifest failure;
  log `keep/upstream-logs/clippy-1.68-with-tokio.log`.
- `cargo +stable fmt --check`:
  first attempt exited 1 because the `rustfmt` component was not installed
  for stable,
  log `keep/upstream-logs/fmt-stable.log`;
  after `rustup component add rustfmt --toolchain stable`,
  the retry exited 0 with empty output,
  log `keep/upstream-logs/fmt-stable-retry.log`.
- `cargo +stable test --doc --features default`:
  exit 0,
  1.3 s;
  12 doctests passed,
  log `keep/upstream-logs/doc-stable-default.log`.
- `cargo +stable test --doc --features with-tokio`:
  exit 101,
  3.2 s;
  23 doctests passed and 1 failed in the doc example at
  `command-group@v5.0.1:src/tokio/windows.rs:17-25` because the example
  imports `CommandGroup` instead of `AsyncCommandGroup`,
  so `.group()` is not in scope;
  log `keep/upstream-logs/doc-stable-with-tokio.log`.
- `cargo +stable tree --features default --target x86_64-pc-windows-msvc`:
  exit 0,
  log `keep/upstream-logs/tree-stable-default.log`;
  runtime dependency is `winapi v0.3.9`;
  dev dependency `tokio v1.55.0` brings `bytes v1.12.2`,
  `mio v1.2.6`,
  `pin-project-lite v0.2.19`,
  `tokio-macros v2.7.2` (with `proc-macro2 v1.0.107`,
  `quote v1.0.47`,
  `syn v3.0.10`,
  `unicode-ident v1.0.27`),
  `windows-sys v0.61.2` with `windows-link v0.2.1`,
  and `windows-link v0.101.0`.
- `cargo +stable tree --features with-tokio --target x86_64-pc-windows-msvc`:
  exit 0,
  log `keep/upstream-logs/tree-stable-with-tokio.log`;
  adds `async-trait v0.1.92` (proc-macro) and `tokio v1.55.0` as runtime dependencies,
  with the same transitive set.

Suites and jobs left out:

- `cargo test --features default|with-tokio --all-targets` and
  `cargo clippy --features default|with-tokio` on `ubuntu-latest` and `macos-latest` for stable and 1.68.0
  (`cargo test --features <feature> --all-targets` and `cargo clippy --features <feature>`):
  purpose is the Unix process-group path in `src/stdlib/unix.rs` and `src/tokio/unix.rs` using `nix`;
  it cannot affect this use because those files are gated on Unix and the
  Windows job-object code in `src/stdlib/windows.rs`,
  `src/tokio/windows.rs` and `src/winres.rs` is never compiled there.
- Running examples as programs
  (`cargo run --example basic`,
  `builder`,
  `async`,
  `kill_on_drop`,
  `daemon`,
  `with_flags`):
  purpose is API demonstration;
  `--all-targets` compiled them,
  and they spawn `ls`,
  `yes`,
  `python3`,
  `watch` or an HTTP server not present
  or not part of this use;
  their job-object calls use the same API and spawn paths exercised by the Windows tests and the consumer harness.
- No benchmark,
  fuzz or mutation target exists in the candidate repository;
  no such suite was omitted by choice.

### Consumer boundary

- The throwaway repository is `C:\validate\fixture-repo`,
  with a submodule `sub` at `C:\validate\fixture-repo\sub`.
  `sub` has a modified tracked file `sub.txt`,
  a tracked 2 GiB file `big.bin` with its first byte modified,
  and 150000 untracked files under `many`.
  The superproject has 5000 untracked files under `many`.
  The missing `user.name` and `user.email` in the submodule clone caused one
  commit to fail during fixture setup and was fixed by setting the local identity before committing `big.bin`.
- A diagnostic `git status --porcelain=v2` in the fixture with
  `GIT_TRACE=1` showed parent `git status --porcelain=v2` running
  `cd sub; unset GIT_PREFIX; GIT_DIR=.git git status --porcelain=2`,
  and the timing probe showed parent pid `5840` and child pid `1860`
  (`git status --porcelain=2`) alive during a 7623 ms status run.
- The stand-in Rust program has four roles:
  a supervisor that spawns the worker through
  `Command::new(worker).arg("worker")...group().kill_on_drop(true).spawn()`,
  a worker that opens the named pipe `\\.\pipe\<name>` read end,
  starts `git.exe status --porcelain=v2` in the fixture,
  and starts a copy of itself as child;
  the child starts a copy of itself as long-running grandchild.
  The worker exits when its pipe read returns end of file;
  the supervisor waits for the worker and then drops the `GroupChild`,
  which closes the job handle and triggers kill-on-close.
- The target PowerShell 7.7.1 session is a fresh `pwsh.exe` started by the controller with a disposable run folder.
  It creates and holds a `NamedPipeServerStream` in the `Out` direction,
  starts the supervisor through `System.Diagnostics.Process`,
  and waits for the worker's ready file.
  The controller records every process created after the run started by
  `Win32_Process` snapshots and PID files written by the harness roles,
  triggers the ending,
  and records each process's exit time relative to the ending.
- The three endings are:
  `close-pipe` (the target session disposes the named pipe server and stays alive until observation ends),
  `exit-normal` (the target session is triggered to exit normally with `exit 0`),
  and `kill` (the controller calls `Stop-Process -Id <target> -Force` from outside the target session).
- All final run logs are in `keep/consumer/`.
  Every final run had `survivor_count=0` and `status=ok`.
  The `exit_elapsed_ms` values are relative to the recorded ending time;
  for `close-pipe` the target shell and its console host stayed alive until
  the controller's later cleanup and are not worker-tree survivors.
- `close-pipe-1` (`keep/consumer/close-pipe-1.txt`,
  ending_ms `1797818288482`,
  target shell pid `704`):
  shell pid 704 exit 106 ms,
  shell-conhost pid 1112 exit 106 ms,
  worker pid 4460 exit 24 ms,
  supervisor pid 5156 exit 50 ms,
  child pid 3536 exit 50 ms,
  grandchild pid 1076 exit 50 ms,
  git pid 4064 exit 50 ms,
  git-descendant pid 5668 exit 50 ms,
  descendant git pid 4832 exit 50 ms,
  descendant conhost pid 5244 exit 50 ms;
  no survivor.
- `close-pipe-2` (`keep/consumer/close-pipe-2.txt`,
  ending_ms `1797818302078`,
  target shell pid `1180`):
  shell pid 1180 exit 116 ms,
  shell-conhost pid 452 exit 116 ms,
  worker pid 1324 exit 10 ms,
  supervisor pid 2616 exit 52 ms,
  child pid 376 exit 52 ms,
  grandchild pid 1584 exit 52 ms,
  git pid 5992 exit 52 ms,
  git-descendant pid 5844 exit 52 ms,
  descendant git pid 3196 exit 52 ms,
  descendant conhost pid 1860 exit 68 ms;
  no survivor.
- `close-pipe-3` (`keep/consumer/close-pipe-3.txt`,
  ending_ms `1797818304077`,
  target shell pid `4348`):
  shell pid 4348 exit 144 ms,
  shell-conhost pid 6012 not observed to exit before the controller ended,
  worker pid 5564 exit 12 ms,
  supervisor pid 5144 exit 69 ms,
  child pid 5284 exit 69 ms,
  grandchild pid 2604 exit 69 ms,
  git pid 4808 exit 69 ms,
  git-descendant pid 2380 exit 69 ms,
  descendant git pid 3804 exit 69 ms,
  descendant conhost pid 2840 exit 90 ms;
  no worker-tree survivor.
- `exit-normal-1` (`keep/consumer/exit-normal-1.txt`,
  ending_ms `1797818369885`,
  target shell pid `4168`):
  shell pid 4168 exit 35 ms,
  shell-conhost pid 3736 exit 70 ms,
  worker pid 4216 exit 54 ms,
  supervisor pid 1488 exit 70 ms,
  child pid 5428 exit 70 ms,
  grandchild pid 4620 exit 70 ms,
  git pid 1316 exit 70 ms,
  git-descendant pid 452 exit 70 ms,
  descendant git pid 4000 exit 70 ms,
  descendant conhost pid 256 exit 81 ms;
  no survivor.
- `exit-normal-2` (`keep/consumer/exit-normal-2.txt`,
  ending_ms `1797818371954`,
  target shell pid `4048`):
  shell pid 4048 exit 34 ms,
  shell-conhost pid 2220 exit 67 ms,
  worker pid 1084 exit 67 ms,
  supervisor pid 5912 exit 86 ms,
  child pid 6132 exit 86 ms,
  grandchild pid 3996 exit 86 ms,
  git pid 4284 exit 86 ms,
  git-descendant pid 4872 exit 86 ms,
  descendant git pid 1764 exit 86 ms,
  descendant conhost pid 6092 exit 86 ms;
  no survivor.
- `exit-normal-3` (`keep/consumer/exit-normal-3.txt`,
  ending_ms `1797818420785`,
  target shell pid `796`):
  shell pid 796 exit 62 ms,
  shell-conhost pid 3976 exit 96 ms,
  worker pid 4648 exit 96 ms,
  supervisor pid 2776 exit 115 ms,
  child pid 3932 exit 115 ms,
  grandchild pid 384 exit 115 ms,
  git pid 3316 exit 115 ms,
  git-descendant pid 6140 exit 115 ms,
  descendant git pid 2676 exit 115 ms,
  descendant conhost pid 1788 exit 115 ms;
  no survivor.
- `kill-1` (`keep/consumer/kill-1.txt`,
  kill issued ms `1797818354296`,
  target gone ms `1797818354302`,
  target shell pid `5144`):
  shell pid 5144 exit 7 ms,
  shell-conhost pid 5080 exit 62 ms,
  worker pid 4308 exit 46 ms,
  supervisor pid 716 exit 72 ms,
  child pid 4340 exit 62 ms,
  grandchild pid 4832 exit 62 ms,
  git pid 4836 exit 62 ms,
  git-descendant pid 4932 exit 62 ms,
  descendant git pid 3340 exit 62 ms,
  descendant conhost pid 1076 exit 72 ms;
  no survivor.
- `kill-2` (`keep/consumer/kill-2.txt`,
  kill issued ms `1797818356223`,
  target gone ms `1797818356228`,
  target shell pid `2188`):
  shell pid 2188 exit 7 ms,
  shell-conhost pid 5516 exit 57 ms,
  worker pid 5580 exit 57 ms,
  supervisor pid 3036 exit 79 ms,
  child pid 5316 exit 79 ms,
  grandchild pid 3760 exit 79 ms,
  git pid 5692 exit 79 ms,
  git-descendant pid 3496 exit 79 ms,
  descendant git pid 6124 exit 79 ms,
  descendant conhost pid 2412 exit 79 ms;
  no survivor.
- `kill-3` (`keep/consumer/kill-3.txt`,
  kill issued ms `1797818358307`,
  target gone ms `1797818358313`,
  target shell pid `4192`):
  shell pid 4192 exit 7 ms,
  shell-conhost pid 2392 exit 73 ms,
  worker pid 3720 exit 48 ms,
  supervisor pid 3492 exit 95 ms,
  child pid 4132 exit 95 ms,
  grandchild pid 4444 exit 95 ms,
  git pid 4412 exit 95 ms,
  git-descendant pid 3644 exit 95 ms,
  descendant git pid 3156 exit 95 ms,
  descendant conhost pid 5776 exit 95 ms;
  no survivor.
- No candidate process outlived an ending in any final run.
  The guest process check after the runs found no `jobobject-harness.exe`,
  `git.exe` or `pwsh.exe` process left.

### Failures and diagnoses

- Four `mvm create` attempts before the guest booted failed as recorded in
  Amendment 1 (shared session daemon uid mapping and two private-daemon setup errors);
  all were diagnosed as host session-daemon/socket issues,
  not candidate code,
  and the guest was made and later destroyed through `mvm`.
- The first `mvm push` calls used a Windows guest path such as `C:\setup-tools.ps1`,
  which `mvm` kept as a shared-folder file name with a colon;
  subsequent pushes used `/setup-tools.ps1` and `/harness.tar.gz` and
  reached `Z:\setup-tools.ps1` and `Z:\harness.tar.gz`.
  One `mvm pull` of the guest log archive then failed with
  `ENOENT: no such file or directory, open '.../shared/C:\validate\logs\all-logs.zip'`;
  the archive was copied by a guest command into `Z:\all-logs.zip` and copied
  from the host side of the shared folder into `keep/`,
  so no guest log was lost.
- The first harness build command failed because `C:\validate\harness\build-harness.ps1` had not been extracted from
  `harness.tar.gz` yet;
  output `keep/failures/build-harness-1-output.txt`.
  Extraction before invocation fixed it.
- The second harness build command hung after cargo finished:
  Windows PowerShell `Start-Process -Wait` did not return although cargo had printed `Finished` and the binary existed;
  the script process pid 4420 was stopped from a later guest command;
  record `keep/failures/build-harness-2-hang.txt`.
  Later guest scripts invoke programs directly instead of using `Start-Process -Wait`.
- The first `cargo fmt --check` exited 1 because the `rustfmt` component was missing from the stable toolchain;
  `keep/upstream-logs/fmt-stable.log`.
  Installing it with `rustup component add rustfmt --toolchain stable` and
  rerunning exited 0 (`keep/upstream-logs/fmt-stable-retry.log`).
- Rust 1.68.0 test and with-tokio clippy commands failed before compiling
  candidate code because cargo 1.68 resolved current dependency `windows-link v0.101.0`,
  whose manifest uses edition 2024;
  logs `keep/upstream-logs/test-1.68-default.log`,
  `test-1.68-with-tokio.log` and `clippy-1.68-with-tokio.log`.
  The failure is outside the candidate source and in dependency resolution;
  the 1.68 default clippy command passed because it did not resolve the Tokio dev-dependency graph.
- The extra non-default with-tokio doctest failed one documentation example
  at `src/tokio/windows.rs:17-25` because the example imports `CommandGroup` instead of `AsyncCommandGroup`;
  log `keep/upstream-logs/doc-stable-with-tokio.log`.
  The production library and its 15 Tokio integration tests passed;
  upstream CI does not run doctests because it uses `--all-targets`.
- Consumer harness artifacts and fixes:
  - The first close-pipe attempt had a role bug:
    the Rust harness wrote the worker's process id into `git.pid` instead of the git child's id,
    and the controller counted the shell's `conhost.exe` as a survivor;
    output `keep/failures/consumer-close-pipe-1-harness-artifact.txt`.
    The Rust program now writes `git.id()`,
    and the controller treats `conhost.exe` under the shell as
    `shell-conhost` and excludes it from worker-tree survivors.
  - The first exit-normal attempts exited immediately after ready,
    before the controller could take a process snapshot;
    outputs `keep/failures/consumer-exit-normal-1-harness-artifact.txt`,
    `consumer-exit-normal-2-harness-artifact.txt` and `consumer-exit-normal-3-harness-artifact.txt`.
    The target session now waits for a trigger file before exiting normally,
    and the controller triggers it after its snapshot.
  - One exit-normal run reported `MicrosoftEdgeUpdate.exe` pid 656 as a
    survivor because its old `ParentProcessId` matched a reused git pid;
    output `keep/failures/consumer-exit-normal-3-pid-reuse-artifact.txt`.
    The controller was fixed to include only processes created at or after run start;
    the pre-existing process was terminated by the faulty cleanup inside the disposable guest,
    and the final rerun had no survivor.
    No candidate process was involved in that false positive.

### Cleanup and final state

- The guest `val-job-command-group-1` was destroyed by name through `mvm` at 2026-12-21T02:01:01Z to `02:01:03Z`,
  exit 0;
  the destroy reported that its shared folder held 9 files and removed them with the machine.
- `mvm --backend libvirt list` after the destroy showed no `val-job-command-group-1` entry;
  the full output is `keep/guest-list-after-destroy.txt`.
- The private user service `val-job-command-group-1-virtqemud-b` was stopped;
  the private `virtlogd` unit and the first private `virtqemud` unit were stopped or unloaded;
  no unit named for this run appears in the final `systemctl --user list-units --all` check.
- The `/run/user/1000/vcg1` symlink was removed;
  no process of this run's guest or harness is left on the host.
- No host AppArmor,
  firewall or configuration file was changed;
  the private daemon workaround is inside the run's scratch and service units only.

## Evidence limits

- All runtime evidence is from one local Windows Server 2025 Standard Evaluation guest,
  Windows NT 10.0.26100.0 build 26100,
  with 2 vCPUs and 6 GiB,
  PowerShell 7.7.1,
  Git 2.56.1.windows.2,
  Rust stable 1.100.1 and Rust 1.68.0;
  it does not cover another Windows version,
  Windows Terminal versus this headless PowerShell session,
  or another shell.
- The PowerShell pipe is a named pipe created by `NamedPipeServerStream` in the target `pwsh` session,
  not an anonymous inherited pipe.
  The worker and its supervisor are two processes because `command-group`
  wraps a spawned `Command` and has no current-process assignment API;
  the supervisor is outside the job.
- `kill_on_drop(true)` was required to set `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  dropping the supervisor's `GroupChild` closed the job handle and ended the worker tree.
- The system-wide thread snapshot and resume cost of `command-group`'s `resume_threads` was not measured in the guest;
  the source still uses `CreateToolhelp32Snapshot` at `src/winres.rs:117-143`.
- The dependency crates' own build scripts and proc-macro execution were not individually enumerated;
  cargo ran them inside the guest boundary.
- The upstream 1.68 CI jobs could not compile due current crates.io
  resolution of `windows-link v0.101.0` with edition 2024;
  no attempt was made to pin or patch dependencies.
- The upstream with-tokio doctest failure is a documentation-example defect
  and not run by upstream CI;
  it is recorded and not fixed.
- The host session-daemon workaround records an AppArmor denial and is run-local;
  the coordinator may replace it with an allowed profile path.
- This record recommends nothing and scores nothing;
  scoring,
  sensitivity and the owner's choice remain for the later round.
