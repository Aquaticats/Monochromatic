# Finalist validation: process-wrap 11.1.0 for the Windows job object (2026-12-21)

Not final and not approved.
This file records finalist validation of one candidate only.
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Status and scope

- Status:
  validation run completed on 2026-12-21 for `process-wrap` `11.1.0` only;
  unapproved and non-final.
- Lifecycle phase:
  finalist validation evidence recorded for `process-wrap` `11.1.0` only.
  This file does not validate another finalist,
  rate criteria,
  run sensitivity,
  rank candidates,
  or recommend a candidate.
  Only the project declares work complete (rule `SGO`).
- Subject:
  who makes the Windows job object for async-prompt.
- Candidate:
  `process-wrap` `11.1.0`,
  [crates.io](https://crates.io/crates/process-wrap/11.1.0),
  source repository [`watchexec/process-wrap`](https://github.com/watchexec/process-wrap),
  tag `v11.1.0`,
  commit `f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5`,
  crates.io checksum `4a09c5e166b18572c1a5a18ba88b6626bb6c869fb63f1f20da7246b173e9e140`,
  published 2026-12-09T05:26:27Z.
- Scope:
  the Windows job object that ends the async-prompt worker and every process
  it starts when the prompt ends and when the PowerShell host exits or is killed,
  for the accepted design in
  [`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
  The consumer boundary is PowerShell 7 on Windows x64 exiting normally and being killed.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Prior vet report:
  [`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
- What was done and checked:
  read the vet report,
  the accepted design,
  the governing skill,
  the Pi brief rules,
  and the `dum-dum-non-ts` skill;
  pinned `process-wrap` at tag `v11.1.0`,
  commit `f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5`;
  wrote this execution manifest before running candidate code;
  created one Windows Server 2025 x64 guest under `mvm` with 2 vCPUs and 6 GiB;
  installed PowerShell 7.7.1,
  Git 2.56.1.2,
  w64devkit 2.12.1,
  and Rust stable,
  1.88.0 and nightly in the guest only;
  built and ran the upstream Windows x64 CI-equivalent test,
  clippy,
  formatting and documentation checks;
  built a Rust stand-in consumer using `process-wrap` `JobObject` and `KillOnDrop`;
  ran three endings three times each in fresh runs with a Git repository with a submodule and a long-running child and
  grandchild;
  recorded every process,
  its survival or end time,
  and every failure and diagnosis;
  destroyed the guest by name and checked the listing;
  kept failed and final logs under the run scratch `keep/` folder.
- What is open:
  scoring,
  sensitivity,
  ranking,
  the owner's choice,
  the omitted suites listed in section `Suites left out and why`,
  and the limits in section `Evidence limits and open questions`.

## Execution manifest

This manifest was written before any candidate code,
any Rust toolchain,
or any PowerShell 7 binary was run in the guest.
If execution reveals an undeclared command,
write,
network endpoint,
or native boundary,
work stops,
the manifest is updated,
the path is inspected,
and work continues only after it passes.

### Candidate and source pinning

- Candidate:
  `process-wrap` `11.1.0` at `v11.1.0`,
  commit `f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5`,
  commit date 2026-12-09T03:31:19Z.
- Clone origin:
  `https://github.com/watchexec/process-wrap`,
  cloned with `gh repo clone watchexec/process-wrap <scratch>/source/process-wrap-2026-12-21 -- --depth 1`,
  then `git fetch --depth 1 origin tag v11.1.0` and `git checkout --detach v11.1.0`.
  The clone is under the run's scratch and expires.
- Artifact checksums inspected before execution:
  - crates.io `11.1.0` checksum from the vet report:
    `4a09c5e166b18572c1a5a18ba88b6626bb6c869fb63f1f20da7246b173e9e140`.
  - `Cargo.toml` SHA-256 `11420e756876334c722daad386f983c56b304968141d1bf44aa55436dfc8eb6d`.
  - `Cargo.lock` SHA-256 `63db6e972a04fb88ac27b14c3d953a30a218e0863c247c77f3602107e754d6cf`.
  - `.github/workflows/test.yml` SHA-256 `199070b28c1bea384411fb9e332096671848af2c66ece387b30fb4c98e16a8b5`.
  - `.github/workflows/coverage.yml` SHA-256 `032113b8efa2d1b478a8ede8bcc45e7431e53c67dd3f13f14a396a1c7a0dc623`.
  - `.github/workflows/release-plz.yml` SHA-256 `99f1347590772a56f0d93c1e3e5031de6bfc0d8f686ddf3e6138750c955a7670`.
  - `README.md` SHA-256 `251f6bae91d535f7b3fb784670b4c6025699722f109a31f07a2829150b4a6694`.
- Source archive pushed to the guest:
  `process-wrap-v11.1.0.tar.gz` of the checked-out staging tree without `.git`,
  created in the run scratch and pushed into the guest;
  SHA-256 `a36bebfc73811f434cce407ce3e2e10e782f80d214b2c988eb616223f7140ded`.
- Guest image:
  this repository's `mvm --backend libvirt` `windows` image,
  Windows Server 2025 Standard Evaluation x64,
  built from `/home/user/.cache/mvm/images/template-windows.qcow2`,
  virtual size 42,949,672,960 bytes,
  actual size 5,938,442,752 bytes,
  SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`;
  base ISO `/home/user/.cache/mvm/images/windows-server-2025-eval.iso`,
  SHA-256 `d0ef4502e350e3c6c53c15b1b3020d38a5ded011bf04998e950720ac8579b23d`.

### Guest environment and tools

- Guest:
  one Windows guest named `validate-windows-job-object-process-wrap-1`,
  created through
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 validate-windows-job-object-process-wrap-1`.
  It was destroyed by name at 2026-12-21T01:59:33Z and
  `mvm --backend libvirt list --prefix validate-windows-job-object-process-wrap`
  then printed `no VM begins this round's prefix`.
- Guest disk and office:
  the guest's own system disk;
  working folder `C:\validate\process-wrap`;
  disposable user profile for consumer runs under `C:\validate\profiles\<run>`;
  throwaway repository under `C:\validate\repo`.
- Guest tools to install inside the guest only:
  - PowerShell 7.7.1 from
    `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
    expected SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
    verified against the release asset digest and inside the guest with `Get-FileHash -Algorithm SHA256`.
  - Rust through `rustup-init.exe` from
    `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-gnu/rustup-init.exe`,
    expected SHA-256 `3363f8d4543cb7fc4fccd01acfd3cab48d17d6c2243e4fd8e8cc82db71ad5def`,
    verified inside the guest before running it.
    w64devkit 2.12.1 x64 from
    `https://github.com/skeeto/w64devkit/releases/download/v2.12.1/w64devkit-x64-2.12.1.7z.exe`,
    expected SHA-256 `4b83a2d99084cd47a63d7845cfcf6cb21423a2b941ef59f7b17d152d82e3333a`,
    extracted to `C:\validate\w64devkit\w64devkit` for the GNU linker.
    The guest has no MSVC Build Tools,
    so builds use `x86_64-pc-windows-gnu`,
    the same substitution earlier Windows validation runs in this repository made;
    upstream CI's `windows-latest` uses `x86_64-pc-windows-msvc`.
    Toolchains installed under `C:\validate\rustup` and `C:\validate\cargo`:
    stable (static channel dated 2026-11-27,
    cargo 0.101.0),
    1.88.0,
    and nightly for the `cargo +nightly -Zscript` helper script;
    components `clippy` and `rustfmt` added as the CI asks.
    The exact `rustc --version` values are recorded after install.
  - MinGit 2.56.1.2 64-bit from
    `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip`,
    expected SHA-256 `e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28`,
    verified inside the guest before use,
    placed at `C:\validate\git` and added to the guest `PATH` for the consumer runs.
  - No tool is installed on the host.
- Network:
  guest user-mode networking for downloading the tools and crates.io cargo dependencies;
  candidate and test code run only inside the guest.
  The host runs no candidate code and installs nothing.

### Exact top-level commands

Every non-trivial host command runs in its own
`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` with `CPUQuota`,
`MemoryMax`,
`TasksMax` and `RuntimeMaxSec` sized to it.
The guest's own limits are 2 vCPUs,
6 GiB memory,
40 GiB disk.
The QEMU process is capped by the host scope that started the guest;
a guest command is capped by the guest's own resources.

Host commands (working directory `/home/user/Monochromatic`):

1. Inspect source and image:
   `gh repo clone`,
   `git fetch`,
   `git checkout`,
   `sha256sum`,
   `qemu-img info`,
   `gh api` release metadata,
   `curl` for the rustup SHA-256 and stable channel manifest.
2. Create one guest:
   `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 <guest>`
   in a host scope with `CPUQuota=200%`,
   `MemoryMax=8G`,
   `TasksMax=1024`,
   `RuntimeMaxSec=1800`.
3. Move a source archive and guest scripts with `mvm push`;
   retrieve logs with `mvm pull`.
4. Run guest commands with
   `./node_modules/.bin/launcher exec -- mvm --backend libvirt exec <guest> -- '<PowerShell line>'`
   in a host scope sized for a guest build
   (`CPUQuota=200%`,
   `MemoryMax=8G`,
   `TasksMax=1024`,
   `RuntimeMaxSec` at most 3600).
   Guest commands redirect large output to files under `C:\validate\logs`
   and the files are pulled back.
5. Destroy the guest by name:
   `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy <guest>` in a host scope,
   then check `mvm --backend libvirt list --prefix <round prefix>` shows no guest of this round.

Guest commands,
each in PowerShell on Windows x64 as the guest's command wrapper:

1. Verify and install tools:
   `Get-FileHash` on each downloaded archive;
   `Expand-Archive` PowerShell and MinGit;
   `Start-Process rustup-init.exe -ArgumentList ... -Wait`;
   `rustup toolchain install 1.88.0 nightly`,
   `rustup component add clippy rustfmt`,
   and record `rustc --version`,
   `cargo --version`,
   `rustup --version`,
   `pwsh --version`,
   `git --version`.
2. Extract the candidate source under `C:\validate\process-wrap`.
3. Run upstream CI-equivalent checks on Windows x64 from the candidate folder:
   - `cargo test --locked --features std --all-targets`
   - `cargo test --locked --features tokio1 --all-targets`
   - `cargo test --locked --no-default-features --features std --all-targets`
   - `cargo test --locked --no-default-features --features tokio1 --all-targets`
   - `cargo clippy --locked --features std`
   - `cargo clippy --locked --features tokio1`
   - `cargo test --locked --all-features --all-targets`
   - `cargo check --locked --no-default-features --lib` (CI runs it on Ubuntu;
     run here if the default check needs it for the consumer surface)
   - `cargo fmt --check`
   - `cargo doc --locked --all-features --no-deps` with `RUSTDOCFLAGS=-D warnings`
   - the CI helper step exactly as written (`tests/multiproc_helper.rs 1 1`) and,
     if Windows cannot execute the shebang file directly,
     its intended equivalent `cargo +nightly -Zscript tests/multiproc_helper.rs 1 1` with the result recorded.
   - The matrix repeats stable and 1.88.0 for the test and clippy steps as CI does.
   - Omitted suites and reasons are recorded in this file:
     coverage workflow's `cargo llvm-cov` measurement and OIDC upload,
     release-plz workflow's publishing,
     semver check that CI runs only on pull requests,
     and any platform-specific Unix-only test module that `cfg(unix)` excludes on Windows.
4. Consumer boundary:
   write a small Rust stand-in worker under `C:\validate\consumer` using `process-wrap` `11.1.0` from the local path,
   with `std` feature and `JobObject` + `KillOnDrop`,
   and a PowerShell driver under `C:\validate\harness`.
   Each fresh run:
   - PowerShell creates a pipe whose read handle the stand-in worker inherits,
     starts the stand-in worker as a .NET `Process` under `process-wrap`'s
     supervisor wrapper and holds the write handle;
   - the stand-in supervisor runs a worker child inside the process-wrap job;
     the child opens the inherited read handle and waits for it to close;
   - the worker child starts `git status --porcelain=v2` in a throwaway
     repository with a submodule and starts a child that itself starts a long-running grandchild;
   - each run is ended in one of three ways:
     close the pipe,
     exit the PowerShell session normally,
     or kill the PowerShell process from outside it;
   - after each ending the harness lists every process the run started,
     records which survived,
     and measures how long the rest took to end;
   - run each ending several times.
   The throwaway repository is created by `git init` under `C:\validate\repo`
   with a submodule and a local file-protocol configuration.
   Its submodule configures `core.fsmonitor=C:/validate/fixture-fsmonitor.sh`,
   a fixture script that runs `C:/Windows/System32/ping.exe -n 6 127.0.0.1`
   and prints `0`,
     so plain `git status --porcelain=v2` in the superproject
   starts its submodule `git status` child and that child's fsmonitor hook,
   as the design says Git can start children for each submodule and a filesystem monitor hook.
   A timing probe in the guest measured the plain command at about 5.25 s with that hook,
     so the Git tree is still running when each ending starts.
   The process listing uses `Get-CimInstance Win32_Process` with a PID and creation-marker list from the run's own log,
     not a shell job table.
   The fixture hook script is written by this run,
     not third-party code;
   `ping.exe` is the Windows system command it runs while waiting.
5. Read every pulled log into the run scratch and record exact failures,
   surviving processes and diagnoses in this file.

### Statically discovered commands and effects

Inspected files:
`Cargo.toml`,
`Cargo.lock`,
`README.md`,
`.github/workflows/test.yml`,
`.github/workflows/coverage.yml`,
`.github/workflows/release-plz.yml`,
`src/lib.rs`,
`src/windows.rs`,
`src/std/job_object.rs`,
`src/std/kill_on_drop.rs`,
`src/tokio/job_object.rs`,
`src/tokio/kill_on_drop.rs`,
`tests/**`,
and `tests/multiproc_helper.rs`.

Discovered commands and effects before execution:

- `cargo` reads `Cargo.toml` and `Cargo.lock`,
  resolves crates.io dependencies into the guest cargo home,
  downloads and builds dependency crates from source,
  writes target artifacts under the candidate folder or a target folder,
  and runs any build scripts a dependency ships.
  The lockfile pins versions and checksums;
  `--locked` is passed to every cargo command.
  Expected network:
  `index.crates.io`,
  `static.crates.io` (and git index if cargo chooses it).
- Test binaries run process-wrap wrappers around:
  `powershell.exe`,
  `cmd.exe`,
  `findstr`,
  and their own test executable;
  tests spawn children and descendants,
  some with `CREATE_SUSPENDED`,
  job assignment,
  termination and drop.
  These are test-local child processes,
  not network clients.
- `tests/multiproc_helper.rs` is a cargo script intended to be run with `cargo +nightly -Zscript`;
  it spawns copies of itself as children and sleeps or parks for the given timeout,
  then kills its children.
  It writes only its process ids to stdout and stderr.
- `cargo clippy`,
  `cargo fmt --check` and `cargo doc` read the source and write build or documentation artifacts;
  `cargo doc` with `RUSTDOCFLAGS=-D warnings` only checks documentation.
- The candidate does not open network sockets,
  use credentials,
  read the host home folder,
  or touch a service manager.
  Its Windows code calls kernel32 job object,
  completion-port,
  process and thread APIs.
- The consumer stand-in uses local compiled Rust code and Git;
  Git reads and writes only the throwaway repository under `C:\validate\repo`.
  PowerShell reads and writes only `C:\validate`.
- Expected reads:
  candidate source,
  git metadata for version,
  guest toolchains,
  crates.io cache,
  Windows system DLLs and API sets,
  the throwaway repository.
- Expected writes:
  `C:\validate` (source,
  target,
  cargo and rustup homes,
  logs,
  profiles),
  guest temporary folders for compiler and test files,
  and the throwaway repository.
  No host path other than the run scratch and the document is written.
- Expected outputs:
  cargo and test standard output and error in `C:\validate\logs`,
  pulled into the run scratch,
  and the final evidence in this document.

### Host session-daemon failure and private daemon record

The first `mvm create` attempt on 2026-12-21T01:08:14.354Z failed before the guest booted:
`virsh --connect qemu:///session start mvm-validate-windows-job-object-process-wrap-1`
reported `Failed to connect to ... fs0-fs.sock: Connection refused`,
and `/home/user/.cache/libvirt/qemu/log/mvm-validate-windows-job-object-process-wrap-1-fs0-virtiofsd.log`
held `virtiofsd: sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
The guest it left defined and shut off was destroyed by name through `mvm` at 2026-12-21T01:10:26Z.
The diagnosis measured on the host:
`mvm` answered through another run's leftover `virtqemud` process
(pid 3604598,
parent `systemd`,
its cgroup in another agent scope),
whose `/proc/3604598/uid_map` was `1000 1000 1` instead of the host mapping;
a `virtiofsd` it starts cannot map the subordinate uid range `100000:65536`,
so `newuidmap` fails with `EPERM`.
The shared `mvm-libvirt-session.service` has `MainPID=0` while older guests keep its cgroup loaded.
This run does not stop another run's process or the shared unit.
To keep the validation on `mvm` and avoid that daemon,
this run starts its own `virtqemud` in a private `XDG_RUNTIME_DIR` under the run scratch,
in a transient user service named for this run under `agent-work.slice` with `CPUQuota=200%`,
`MemoryMax=10G`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec=10800`,
and runs every `mvm` command with that private `XDG_RUNTIME_DIR`
and `DBUS_SESSION_BUS_ADDRESS` unset,
so no command contacts the shared session bus or the shared daemon.
The private daemon,
its guest and any child it starts are stopped by this run
through the unit it created or by `mvm destroy` before the run ends.

A second attempt on 2026-12-21T01:11:00Z failed with
`Failed to connect socket to '/home/user/temp/agent/validate-windows-job-object-process-wrap-1-scratch/libvirt/virtlogd-sock': No such file or directory`,
and the journal showed at 2026-12-21T01:11:05Z:
`virtlogd[3700160]: Failed to open pid file '/home/user/temp/agent/validate-windows-job-object-process-wrap-1-scratch/libvirt/virtlogd.pid': Permission denied`.
The same uid could write a file in that directory directly under a run scope,
so the failure is an AppArmor denial on the `virtlogd (enforce)` profile,
whose `/etc/apparmor.d/virtlogd` allows a pid file only under `owner @{run}/user/@{uid}/libvirt/virtlogd.pid`.
This is recorded as an unexpected permission error with its command,
exact error and time.
The shared `/run/user/1000/libvirt/virtlogd-sock` of the already-running daemon remains available;
this run's private `virtqemud` uses a private runtime and
config folder under `/run/user/1000/vpw1/` and a symlink there to the existing virtlogd socket,
so it needs no host profile change and does not stop or alter the shared daemon or its guests.
This workaround is run-local and is reported for the coordinator to replace with an allowed profile path if required.

### Deviations and repairs recorded during execution

- Guest tool versions measured on 2026-12-21T01:20Z:
  PowerShell `7.7.1`,
  Git `2.56.1.windows.2`,
  GCC `16.2.0`,
  rustc stable `1.100.1 (20ddd0171 2026-11-25)`,
  cargo stable `1.100.1 (3acc79c0c 2026-11-05)`,
  rustc 1.88.0 `6b00bc388 2025-06-23`,
  rustc nightly `1.103.0-nightly (47a8f579a 2026-12-20)`,
  Windows Server 2025 Standard Evaluation `10.0.26100`.
- w64devkit extracted one folder deeper than the declared path,
  at `C:\validate\w64devkit\w64devkit`;
  the guest scripts use its `bin` directory there.
- The w64devkit 2.12.1 archive lacks `libgcc_eh.a`,
  so the first cargo build and test attempt failed with `ld.exe: cannot find -lgcc_eh: No such file or directory`.
  The first attempt's logs are kept under the run scratch `keep/` folder,
  named `first-ci-*.log`,
  `first-run-ci-console.log` and `first-install-tools.log`.
  The repair is an empty archive at `C:\validate\w64devkit\w64devkit\lib\gcc\x86_64-w64-mingw32\16.2.0\libgcc_eh.a`
  made with the kit's own `ar.exe`,
  the same repair recorded in
  `doc/audit/evidence-on-alacritty-terminal-for-reading-a-shells-screen-in-tests-2026-12-20.md`.
  The first and later attempt's results are recorded under `Runs and observations`.
- The upstream CI step `tests/multiproc_helper.rs 1 1` failed on Windows
  PowerShell 5.1 because Windows cannot execute a shebang `.rs` file directly:
  `Program 'multiproc_helper.rs' failed to run: The operation attempted is not supported`.
  The intended upstream command `cargo +nightly -Zscript tests/multiproc_helper.rs 1 1`
  is run as well and its result is recorded.

### Limits, credentials, stop conditions and cleanup

- Isolation:
  one disposable `mvm` Windows guest,
  2 vCPUs,
  6 GiB memory,
  40 GiB disk;
  no host repository mount is available to candidate code;
  no credentials or host home folder are exposed to the guest.
- Host command ceilings:
  `CPUQuota=200%`,
  `MemoryMax=8G`,
  `TasksMax=1024` for creates and guest builds;
  `RuntimeMaxSec=1800` for create and each build/test command batch,
  shorter for small reads and destroys.
  The host scope is capped,
  not merely wrapped in an external timeout.
- Guest ceilings:
  2 vCPUs,
  6 GiB memory,
  40 GiB disk;
  each guest command has a wall-clock bound through its host scope.
- Stop conditions:
  a guest failure whose cause is in the candidate,
  a test failure in a claimed surface,
  a process that survives an ending,
  an undeclared network or host path,
  or a destroy that does not confirm the guest gone.
  The guest remains until all runs and pulls finish,
  then is destroyed by name;
  `mvm --backend libvirt list --prefix validate-windows-job-object-process-wrap` must show none of this round.
- Success:
  upstream CI-equivalent checks pass or each failure is diagnosed as outside the claimed and consumed surface,
  consumer runs show the worker,
  Git child and grandchild ending on pipe close,
  PowerShell normal exit and PowerShell kill,
  and no undeclared path ran.
- Cleanup:
  stop every host process and host scope this run started,
  delete the guest through `mvm`,
  keep the evidence file and its named logs in the run's `keep/`,
  and let the rest of the scratch expire.

## Runs and observations

### Guest creation and tool verification at 2026-12-21T01:13Z

- Successful create:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 validate-windows-job-object-process-wrap-1`
  through the private `virtqemud` unit `validate-process-wrap-virtqemud-2026-12-21c.service`
  with `XDG_RUNTIME_DIR=/run/user/1000/vpw1/r`
  and `XDG_CONFIG_HOME=/run/user/1000/vpw1/c`,
  with `DBUS_SESSION_BUS_ADDRESS` unset.
- Guest reported `Microsoft Windows Server 2025 Standard Evaluation 10.0.26100`,
  Windows PowerShell `5.1.26100.1591`,
  PowerShell `7.7.1`,
  Git `2.56.1.windows.2`,
  GCC `16.2.0`,
  rustc stable `1.100.1 (20ddd0171 2026-11-25)`,
  cargo stable `1.100.1 (3acc79c0c 2026-11-05)`,
  rustc `1.88.0 (6b00bc388 2025-06-23)`,
  and rustc nightly `1.103.0-nightly (47a8f579a 2026-12-20)`.
- Tool archives checked inside the guest by SHA-256 against the manifest values:
  PowerShell `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  MinGit `e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28`,
  rustup-init `3363f8d4543cb7fc4fccd01acfd3cab48d17d6c2243e4fd8e8cc82db71ad5def`,
  w64devkit `4b83a2d99084cd47a63d7845cfcf6cb21423a2b941ef59f7b17d152d82e3333a`.
  All matched
  (`first-install-tools.log` holds the install run output).
- Candidate source checksums computed inside the guest after extraction matched the manifest:
  `Cargo.toml` `11420e756876334c722daad386f983c56b304968141d1bf44aa55436dfc8eb6d`,
  `Cargo.lock` `63db6e972a04fb88ac27b14c3d953a30a218e0863c247c77f3602107e754d6cf`,
  `.github/workflows/test.yml` `199070b28c1bea384411fb9e332096671848af2c66ece387b30fb4c98e16a8b5`.
- Working folders inside the guest:
  `C:\validate\process-wrap` (candidate),
  `C:\validate\consumer` (stand-in),
  `C:\validate\repo` (throwaway repository),
  `C:\validate\logs` (logs),
  `C:\validate\profiles` (throwaway profiles per run).

### Upstream validation at 2026-12-21T01:34Z

All commands ran in the candidate folder in the guest as admin,
with `RUSTUP_HOME=C:\validate\rustup`,
`CARGO_HOME=C:\validate\cargo`,
`CARGO_TARGET_DIR=C:\validate\target`,
and `PATH` beginning with `C:\validate\w64devkit\w64devkit\bin;C:\validate\cargo\bin;C:\validate\git\cmd;C:\validate\pwsh`.
The target was `x86_64-pc-windows-gnu` because the guest has no MSVC Build Tools.
Upstream CI uses `windows-latest` with `x86_64-pc-windows-msvc`.

- `cargo fetch --locked`:
  exit 0,
  3934 ms.
- `tests/multiproc_helper.rs 1 1` exactly as the workflow writes it:
  exit 1,
  512 ms.
  Full output is kept in `final-ci-helper-direct.log`.
  Diagnosis:
  PowerShell cannot execute the shebang `.rs` file directly and reported
  `Program 'multiproc_helper.rs' failed to run: The operation attempted is not supported`.
  The workflow runs on `windows-latest` whose default shell is `pwsh`;
  whether a GitHub-hosted runner behaves the same was not measured.
  This is a CI script-launch path,
  not job-object code.
- Intended helper command `cargo +nightly -Zscript tests/multiproc_helper.rs 1 1`:
  exit 0,
  5947 ms;
  output recorded `selfid=5476`,
  `5476:1244`,
  `selfid=1244`.
  Full output is kept in `final-ci-helper-nightly-script.log`.
- `cargo +stable test --locked --features std --all-targets`:
  exit 0,
  87805 ms;
  57 passed,
  0 failed,
  5 ignored.
  The Windows suite ran 40 tests:
  35 passed,
  5 ignored helper entry points.
- `cargo +stable test --locked --no-default-features --features std --all-targets`:
  exit 0,
  15060 ms;
  30 passed,
  0 failed,
  0 ignored.
- `cargo +stable clippy --locked --features std`:
  exit 0,
  13748 ms.
- `cargo +stable test --locked --features tokio1 --all-targets`:
  exit 0,
  31534 ms;
  54 passed,
  0 failed,
  6 ignored.
  The Tokio Windows suite ran 38 tests:
  32 passed,
  6 ignored helper entry points.
- `cargo +stable test --locked --no-default-features --features tokio1 --all-targets`:
  exit 0,
  15016 ms;
  28 passed,
  0 failed,
  0 ignored.
- `cargo +stable clippy --locked --features tokio1`:
  exit 0,
  12405 ms.
- `cargo +1.88.0 test --locked --features std --all-targets`:
  exit 0,
  75559 ms;
  57 passed,
  0 failed,
  5 ignored.
- `cargo +1.88.0 clippy --locked --features std`:
  exit 0,
  13446 ms.
- `cargo +1.88.0 test --locked --features tokio1 --all-targets`:
  exit 0,
  30453 ms;
  54 passed,
  0 failed,
  6 ignored.
- `cargo +1.88.0 clippy --locked --features tokio1`:
  exit 0,
  16173 ms.
- `cargo +stable test --locked --all-features --all-targets`:
  exit 0,
  48499 ms;
  109 passed,
  0 failed,
  11 ignored.
- `cargo +stable check --locked --no-default-features --lib`:
  exit 0,
  89 ms.
- `cargo +stable fmt --check`:
  exit 0,
  1183 ms.
- `RUSTDOCFLAGS=-D warnings cargo +stable doc --locked --all-features --no-deps`:
  exit 0,
  10136 ms.

The output lines name the suites and their tests.
Job-object tests observed as `ok` include:
`std_windows::creation_flags_job_object::creation_flags_alone_reach_the_process`,
`std_windows::creation_flags_job_object::leaves_explicit_suspension_in_both_orders`,
`std_windows::creation_flags_job_object::preserves_flags_and_resumes_in_both_orders`,
`std_windows::creation_flags_job_object::resume_process_runs_explicitly_suspended_child_in_both_orders`,
`std_windows::creation_flags_job_object::resume_process_runs_suspended_child_without_job_object`,
`std_windows::job_handle::terminates_the_job_while_another_thread_waits_on_the_child`,
`std_windows::job_handle::terminates_the_job_after_the_child_is_dropped`,
`std_windows::job_wait::try_wait_is_none_until_the_descendant_exits`,
`std_windows::job_wait::wait_returns_once_the_descendant_exits`,
`std_windows::kill_on_drop::kill_on_drop`,
`std_windows::kill_on_drop::into_inner_disarms`,
`std_windows::process_handle::*`,
`tokio_windows::job_handle::terminates_the_job_from_another_thread_while_the_child_is_awaited`,
`tokio_windows::job_handle::keeps_a_kill_on_drop_job_open_after_the_child_is_dropped`,
`tokio_windows::job_object_kill_on_drop::job_detects_kill_on_drop_in_both_orders`,
`tokio_windows::job_wait::try_wait_is_none_until_the_descendant_exits`,
`tokio_windows::job_wait::wait_returns_once_the_descendant_exits`,
`tokio_windows::process_handle::*`,
`windows::creation_flag_tests::adds_suspension_without_losing_user_flags`,
and `windows::creation_flag_tests::preserves_explicit_suspension`.
The ignored entries (`job_wait_parent`,
`job_wait_leaf`,
`job_handle_parent`,
`kill_on_drop_leaf`,
`descendant_parent`,
`descendant_leaf`) are subprocess helpers invoked by the passing parent tests;
upstream CI does not pass `--ignored`.
Full command outputs are kept in `final-ci-stable-*.log`,
`final-ci-188-*.log`,
`final-ci-all-features-test.log`,
`final-ci-check-nodefault-lib.log`,
`final-ci-fmt-check.log`,
`final-ci-doc.log`,
`final-ci-cargo-fetch.log`,
`final-ci-helper-nightly-script.log`,
`final-ci-summary.txt`,
and `final-run-ci-console.log`.

### Consumer boundary at 2026-12-21T01:57Z

The stand-in is a Rust program `vpw-worker.exe` built in the guest from
`C:\validate\consumer` with `process-wrap = { path = "../process-wrap", features = ["std"] }`.
Its launcher role is started by a fresh PowerShell 7.7.1 session and holds the read
end of a Windows named pipe whose server end the PowerShell session holds open.
It spawns the inner role through `CommandWrap`,
registering `KillOnDrop` and `JobObject` (the same wrapper order watchexec uses),
so process-wrap creates the job,
starts the child suspended,
assigns it and resumes it.
On pipe end of file the launcher drops the wrapped child and exits;
the drop closed the job handle with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` set.
The inner role starts plain `git status --porcelain=v2` in the throwaway repository
`C:\validate\repo` and starts a `child` role which starts a long-running `grandchild` role.
The repository has one submodule,
and its `core.fsmonitor` is configured to `C:/validate/fixture-fsmonitor.sh`,
a run-written fixture script that waits with `C:\Windows\System32\ping.exe -n 6 127.0.0.1` and prints `0`.
Plain `git status --porcelain=v2` therefore starts Git helper and submodule
`git status` children plus the fsmonitor hook `sh` and `ping` processes;
a timing probe in the guest measured that command at about 5.25 s.
Each run also has a `conhost.exe` process created as a child of the launcher.

Each ending ran in a fresh run directory under a new timestamp,
with three runs per ending:
`close` (PowerShell disposes its pipe end while staying alive),
`exit` (PowerShell exits normally with code 0),
and `kill` (the orchestrator kills the PowerShell process with `Stop-Process -Force`).
The orchestrator recorded every tracked process with `Get-CimInstance Win32_Process`
and polled tracked process ids with `Get-Process -Id` every 2 ms after the ending trigger;
the reported elapsed times are the first poll at which a process was absent,
including PowerShell polling overhead,
not sub-millisecond event timestamps.
All nine runs exited 0 and are kept in
`final-consumer-1797818271153-close-1.log` through `final-consumer-1797818271153-kill-3.log`
and `final-consumer-console.log`.

#### Run `close-1`

- Ending:
  `close`,
  `trigger_sent_ms=1797818272367`,
  `pipe_close_before_ms=1797818272338`.
- Processes started and observed end time from the pipe close:
  extra/PING.EXE pid 1840 33 ms;
  inner/vpw-worker.exe pid 3328 33 ms;
  grandchild/vpw-worker.exe pid 3420 33 ms;
  extra/sh.exe pid 3660 33 ms;
  git/git.exe pid 3748 33 ms;
  extra/git.exe pid 4156 33 ms;
  launcher/vpw-worker.exe pid 4240 33 ms;
  child/vpw-worker.exe pid 4740 33 ms;
  extra/sh.exe pid 4920 33 ms;
  extra/git.exe pid 5388 33 ms;
  extra/conhost.exe pid 5968 33 ms.
- Worker survivors: 0.
- Shell process:
  session pid 4716 stayed alive for the pipe-close measurement,
  then exited 0 after the finish signal.
- Launcher logged `dropped elapsed_ms=3`.

#### Run `close-2`

- Ending:
  `close`,
  `trigger_sent_ms=1797818273418`,
  `pipe_close_before_ms=1797818273385`.
- Processes started and observed end time from the pipe close:
  extra/sh.exe pid 220 33 ms;
  extra/git.exe pid 612 33 ms;
  inner/vpw-worker.exe pid 1260 33 ms;
  grandchild/vpw-worker.exe pid 2136 33 ms;
  launcher/vpw-worker.exe pid 2152 33 ms;
  extra/git.exe pid 3336 33 ms;
  git/git.exe pid 3712 33 ms;
  extra/conhost.exe pid 3972 33 ms;
  extra/sh.exe pid 4308 33 ms;
  child/vpw-worker.exe pid 4456 33 ms;
  extra/PING.EXE pid 5600 33 ms.
- Worker survivors: 0.
- Shell process:
  session pid 4216 stayed alive for the pipe-close measurement,
  then exited 0 after the finish signal.
- Launcher logged `dropped elapsed_ms=2`.

#### Run `close-3`

- Ending:
  `close`,
  `trigger_sent_ms=1797818274513`,
  `pipe_close_before_ms=1797818274495`.
- Processes started and observed end time from the pipe close:
  extra/git.exe pid 460 19 ms;
  child/vpw-worker.exe pid 1288 19 ms;
  extra/sh.exe pid 1760 19 ms;
  extra/git.exe pid 1884 19 ms;
  inner/vpw-worker.exe pid 3188 19 ms;
  extra/sh.exe pid 4064 19 ms;
  launcher/vpw-worker.exe pid 4228 19 ms;
  grandchild/vpw-worker.exe pid 4356 19 ms;
  git/git.exe pid 4492 19 ms;
  extra/PING.EXE pid 5148 19 ms;
  extra/conhost.exe pid 5836 19 ms.
- Worker survivors: 0.
- Shell process:
  session pid 2364 stayed alive for the pipe-close measurement,
  then exited 0 after the finish signal.
- Launcher logged `dropped elapsed_ms=2`.

#### Run `exit-1`

- Ending:
  `exit`,
  `trigger_sent_ms=1797818275575`,
  `session_exit_ms=1797818275611`,
  `exit_code=0`.
- Processes started and observed end time from the session exit:
  extra/sh.exe pid 924 13 ms;
  extra/conhost.exe pid 3216 13 ms;
  inner/vpw-worker.exe pid 4408 4 ms;
  child/vpw-worker.exe pid 4612 13 ms;
  launcher/vpw-worker.exe pid 4652 13 ms;
  extra/PING.EXE pid 4768 13 ms;
  extra/git.exe pid 4844 13 ms;
  extra/git.exe pid 4928 13 ms;
  grandchild/vpw-worker.exe pid 5444 13 ms;
  git/git.exe pid 5688 13 ms;
  extra/sh.exe pid 5764 13 ms.
- Worker survivors: 0.
- Shell process:
  session pid 4780 was gone at measurement end with exit code 0.
- Launcher logged `dropped elapsed_ms=13`.

#### Run `exit-2`

- Ending:
  `exit`,
  `trigger_sent_ms=1797818276638`,
  `session_exit_ms=1797818276690`,
  `exit_code=0`.
- Processes started and observed end time from the session exit:
  grandchild/vpw-worker.exe pid 516 1 ms;
  extra/sh.exe pid 1256 1 ms;
  extra/PING.EXE pid 1284 1 ms;
  extra/git.exe pid 1588 1 ms;
  launcher/vpw-worker.exe pid 1724 1 ms;
  extra/conhost.exe pid 3060 6 ms;
  inner/vpw-worker.exe pid 3768 1 ms;
  extra/git.exe pid 4404 1 ms;
  child/vpw-worker.exe pid 5068 1 ms;
  extra/sh.exe pid 5132 1 ms;
  git/git.exe pid 5924 1 ms.
- Worker survivors: 0.
- Shell process:
  session pid 5344 was gone at measurement end with exit code 0.
- Launcher logged `dropped elapsed_ms=11`.

#### Run `exit-3`

- Ending:
  `exit`,
  `trigger_sent_ms=1797818277844`,
  `session_exit_ms=1797818277888`,
  `exit_code=0`.
- Processes started and observed end time from the session exit:
  child/vpw-worker.exe pid 824 21 ms;
  grandchild/vpw-worker.exe pid 1180 21 ms;
  extra/git.exe pid 2240 21 ms;
  extra/git.exe pid 3428 21 ms;
  extra/conhost.exe pid 3884 21 ms;
  git/git.exe pid 4524 21 ms;
  extra/PING.EXE pid 4700 21 ms;
  extra/sh.exe pid 4732 21 ms;
  inner/vpw-worker.exe pid 5376 1 ms;
  extra/sh.exe pid 5556 21 ms;
  launcher/vpw-worker.exe pid 5696 21 ms.
- Worker survivors: 0.
- Shell process:
  session pid 3520 was gone at measurement end with exit code 0.
- Launcher logged `dropped elapsed_ms=14`.

#### Run `kill-1`

- Ending:
  `kill`,
  `trigger_sent_ms=1797818278954`,
  `session_gone_ms=1797818278972`.
- Processes started and observed end time from the killed session:
  grandchild/vpw-worker.exe pid 1144 1 ms;
  extra/git.exe pid 1772 1 ms;
  extra/sh.exe pid 2076 1 ms;
  git/git.exe pid 2220 1 ms;
  extra/sh.exe pid 2544 1 ms;
  child/vpw-worker.exe pid 2660 1 ms;
  extra/git.exe pid 3020 1 ms;
  extra/conhost.exe pid 4332 16 ms;
  launcher/vpw-worker.exe pid 5052 1 ms;
  extra/PING.EXE pid 5516 1 ms;
  inner/vpw-worker.exe pid 6020 1 ms.
- Worker survivors: 0.
- Shell process:
  session pid 5356 was killed by the orchestrator and was gone at measurement end.
- Launcher logged `dropped elapsed_ms=8`.

#### Run `kill-2`

- Ending:
  `kill`,
  `trigger_sent_ms=1797818279996`,
  `session_gone_ms=1797818280019`.
- Processes started and observed end time from the killed session:
  extra/sh.exe pid 3024 0 ms;
  launcher/vpw-worker.exe pid 3152 0 ms;
  extra/git.exe pid 3252 0 ms;
  extra/PING.EXE pid 3484 0 ms;
  grandchild/vpw-worker.exe pid 3900 1 ms;
  extra/git.exe pid 4328 1 ms;
  child/vpw-worker.exe pid 4708 1 ms;
  git/git.exe pid 5492 1 ms;
  inner/vpw-worker.exe pid 5552 1 ms;
  extra/sh.exe pid 5956 1 ms;
  extra/conhost.exe pid 6008 6 ms.
- Worker survivors: 0.
- Shell process:
  session pid 1268 was killed by the orchestrator and was gone at measurement end.
- Launcher logged `dropped elapsed_ms=8`.

#### Run `kill-3`

- Ending:
  `kill`,
  `trigger_sent_ms=1797818280990`,
  `session_gone_ms=1797818281004`.
- Processes started and observed end time from the killed session:
  git/git.exe pid 2196 1 ms;
  extra/git.exe pid 2728 1 ms;
  launcher/vpw-worker.exe pid 3352 1 ms;
  extra/sh.exe pid 3656 1 ms;
  grandchild/vpw-worker.exe pid 3660 1 ms;
  child/vpw-worker.exe pid 4696 1 ms;
  extra/conhost.exe pid 5044 7 ms;
  extra/sh.exe pid 5288 1 ms;
  extra/git.exe pid 5568 1 ms;
  inner/vpw-worker.exe pid 5684 1 ms;
  extra/PING.EXE pid 5800 1 ms.
- Worker survivors: 0.
- Shell process:
  session pid 876 was killed by the orchestrator and was gone at measurement end.
- Launcher logged `dropped elapsed_ms=6`.

All eleven worker-tree processes per run ended in every one of the nine runs;
no worker process outlived an ending.
In the three close-pipe runs the PowerShell session itself stayed alive by test design
until the measurement finished and then exited 0;
it is the shell,
not a worker process.
In the three normal-exit runs the session exited 0;
in the three kill runs the session was terminated by the orchestrator.
The extra processes are the Git helper and submodule status processes,
the fsmonitor hook `sh` processes and their `ping.exe`,
and the console host `conhost.exe` of the launcher;
every one of them was tracked and ended with the job tree.

### Failures and diagnoses

Host and guest setup failures:

- First `mvm create` at 2026-12-21T01:08:14Z failed in the shared session daemon:
  `virsh ... start` reported `Failed to connect to ... fs0-fs.sock: Connection refused`,
  and `virtiofsd` logged `newuidmap: write to uid_map failed: Operation not permitted`.
  The leftover guest was destroyed by name at 01:10:26Z.
  Diagnosis:
  another run's leftover `virtqemud` (pid 3604598) ran in a
  restricted user namespace (`/proc/3604598/uid_map` was `1000 1000 1`),
  and the shared `mvm-libvirt-session.service` had `MainPID=0`.
  Fixed by not touching that process or the shared unit and starting a private daemon under this run's own unit.
  Full output is kept as `failed-mvm-create-shared-daemon.log`.
- First private-daemon attempt with `XDG_RUNTIME_DIR` under the long run scratch
  failed with `Path .../virtqemud-admin-sock too long for unix socket: File name too long`
  (status `6/NOTCONFIGURED`) and the host scope ended 143.
  Diagnosis:
  one Unix socket path exceeded the 108-byte limit.
  Fixed by moving the private runtime to short `/run/user/1000/vpw1/r`.
  Full output is kept as `failed-mvm-create-long-socket.log`.
- Second private-daemon attempt at 2026-12-21T01:11:00Z failed with
  `virtlogd: Failed to open pid file '/home/user/temp/agent/validate-windows-job-object-process-wrap-1-scratch/libvirt/virtlogd.pid': Permission denied`.
  The same uid could write that directory directly,
  so this is an AppArmor denial on the `virtlogd (enforce)` profile,
  which allows only `@{run}/user/@{uid}/libvirt` paths.
  Fixed locally by symlinking `/run/user/1000/vpw1/r/libvirt/virtlogd-sock` to the already-existing
  `/run/user/1000/libvirt/virtlogd-sock`;
  no host profile was changed and no shared daemon or guest was stopped.
  Full output is kept as `failed-mvm-create-virtlogd.log`.
- One `mvm destroy` at 2026-12-21T01:12:23Z failed because the private daemon had
  already been stopped and mvm tried the shared session unit,
  which this run's guard refuses.
  A private `virtqemud` was started again and the destroy succeeded at 01:12:41Z.
  Full output is kept as `failed-mvm-destroy-stopped-daemon.log`.
- Guest install attempt one failed with `error: toolchain 'x86_64-pc-windows-gnu' is not installed`
  from `rustup default x86_64-pc-windows-gnu`;
  the default host target is set by rustup-init and the default toolchain is `stable`.
  Fixed by `rustup default stable`.
- Guest install attempt two failed because Windows PowerShell 5.1 with
  `$ErrorActionPreference='Stop'` treated rustup's progress on stderr as a terminating `NativeCommandError`.
  Fixed by using `Continue` and checking `$LASTEXITCODE` explicitly.
  Full install failures are kept as `failed-install-tools.log`.
- w64devkit extracted to `C:\validate\w64devkit\w64devkit`,
  one level below its declared path,
  so the first `gcc.exe` probe was not found;
  guest scripts use the nested `bin` path.
- First upstream CI attempt at 2026-12-21T01:25Z failed all 12 cargo test,
  clippy and documentation commands with exit 101 and `ld.exe: cannot find -lgcc_eh: No such file or directory`.
  Full logs are kept as `first-ci-stable-std-test.log`,
  `first-ci-stable-std-test-nodefault.log`,
  `first-ci-stable-std-clippy.log`,
  `first-ci-stable-tokio1-test.log`,
  `first-ci-stable-tokio1-test-nodefault.log`,
  `first-ci-stable-tokio1-clippy.log`,
  `first-ci-188-std-test.log`,
  `first-ci-188-std-clippy.log`,
  `first-ci-188-tokio1-test.log`,
  `first-ci-188-tokio1-clippy.log`,
  `first-ci-all-features-test.log`,
  `first-ci-doc.log`,
  `first-ci-helper-direct.log`,
  `first-ci-helper-nightly-script.log`,
  `first-ci-summary.txt`,
  and `first-run-ci-console.log`.
  Diagnosis:
  w64devkit 2.12.1 lacks `libgcc_eh.a` in the `x86_64-w64-mingw32\16.2.0` folder.
  Fixed with an empty archive made by the kit's `ar.exe`,
  the same repair recorded in the alacritty Windows evidence record;
  the next CI attempt passed every cargo command.
- Guest `setup-repo.ps1` first run stopped after staging the submodule because
  PowerShell 5.1 treated Git's clone progress on stderr as an error.
  The fixture was finished with a direct commit (`2123d1e add submodule`) and clean `git status --porcelain=v2` output.
  Full output is kept as `failed-setup-repo.log`.
- The first fsmonitor probe used `sleep` inside the fixture script;
  MinGit's `sh` reported `sleep: command not found`.
  Fixed by using `C:/Windows/System32/ping.exe -n 6 127.0.0.1`,
  measured at 5.25 s.
  Full output is kept as `failed-fsmonitor-sleep.log`.
- A manual child probe left grandchild PID 4604 alive after the child was stopped;
  it was killed by its recorded PID and the probe files left in the guest.

Harness development failures before the final consumer runs:

- `debug-smoke-close.log`:
  `timeout waiting for role=grandchild started`.
  Diagnosis:
  the PowerShell session did not have Git's `cmd` folder on `PATH`,
  so the Rust inner role panicked on `Command::new("git").spawn()`.
  Fixed by setting the session process `PATH` to include `C:\validate\git\cmd`.
- `debug-smoke-close2.log`:
  `Cannot convert value "1797817352135" to type System.Int32`.
  Diagnosis:
  Epoch milliseconds were cast to `int`;
  fixed to `long`.
- `debug-smoke-close3.log`:
  close pipe fired immediately and session/conhost were counted as survivors.
  Diagnosis:
  the run directory was reused and a stale `close` signal file remained.
  Fixed by unique timestamped run directories;
  session is now reported separately from worker processes.
- `debug-smoke-close4.log` and `debug-smoke-close5.log`:
  `timeout waiting for role=grandchild started`.
  Diagnosis:
  `ReadAllLines` opened the shared run log with a share mode that refused a concurrent writer,
  so child or grandchild log append panicked with stderr discarded.
  Fixed by reading with shared read/write/delete access.
- `debug-smoke-close7.log`:
  session `AppendAllText` failed with
  `The process cannot access the file ... because it is being used by another process`.
  Diagnosis:
  the session writer and other writer handles had incompatible share modes.
  Fixed with a retrying `FileStream` append using `FileShare.ReadWrite`.
- Smoke runs `debug-smoke-close6.log`,
  `debug-smoke-close8.log` and `debug-smoke-close9.log` passed the close-pipe check and are kept;
  the final nine runs are the ones reported above.

Upstream CI launch failure:

- `tests/multiproc_helper.rs 1 1` on Windows PowerShell failed with
  `Program 'multiproc_helper.rs' failed to run: The operation attempted is not supported`
  (kept as `final-ci-helper-direct.log`).
  Diagnosis:
  PowerShell cannot execute a shebang `.rs` file as a command on Windows.
  The intended `cargo +nightly -Zscript tests/multiproc_helper.rs 1 1` passed
  (`final-ci-helper-nightly-script.log`).
  This is outside job-object behavior;
  the exact CI behavior on GitHub's `windows-latest` runner was not tested.

### Suites left out and why

- Coverage workflow on Windows:
  `cargo llvm-cov --locked --all-features --all-targets --lcov --output-path lcov.info`
  plus Codecov upload.
  Purpose:
  coverage measurement and OIDC upload.
  It runs the same `--all-features --all-targets` tests already run and passed;
  it measures coverage and uploads it over the network with no available OIDC token,
  so it cannot touch job-object behavior beyond those tests.
- Release-plz workflow:
  `release-plz/action` release and release-pr jobs on `push main`.
  Purpose:
  release tagging and publishing with `RELEASE_PLZ_TOKEN`/`GITHUB_TOKEN`.
  It publishes releases and cannot affect job-object creation or ending.
- Semver workflow job (pull requests only):
  `cargo install --locked --version 0.50.0 cargo-semver-checks` then
  `cargo semver-checks check-release --all-features --baseline-rev "$BASE_SHA"`.
  Purpose:
  API compatibility against a pull-request base commit.
  The pinned tag checkout has no pull-request base commit,
  the tool needs a separate install,
  and this is not runtime Windows behavior.
- Linux and macOS matrix legs of `cargo test --locked --features ... --all-targets`,
  `cargo test --locked --no-default-features --features ... --all-targets`,
  `cargo clippy --locked --features ...`,
  and `cargo test --locked --all-features --all-targets`:
  same commands run on Windows x64 here;
  purpose is other platform backends and cannot execute Windows x64 job-object code.
- Linux and macOS coverage legs:
  same `cargo llvm-cov` command on other platforms;
  coverage only,
  not Windows job-object behavior.
- The `--ignored` subprocess helper entries were not run as standalone tests;
  upstream default CI does not pass `--ignored`,
  and the passing parent tests invoke those helper entries.

### Final cleanup and guest destruction

- Guest `validate-windows-job-object-process-wrap-1` was destroyed by name at
  2026-12-21T01:59:33Z through the private `mvm` backend;
  mvm reported that 77 files in its shared folder went with it
  after this run pulled the kept logs and scripts.
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt list --prefix validate-windows-job-object-process-wrap`
  printed `no VM begins this round's prefix`.
- The private `virtqemud` unit `validate-process-wrap-virtqemud-2026-12-21c.service` was stopped and is inactive.
- The run's failed host scopes were reset with `systemctl --user reset-failed` by their literal unit names;
  no process or active scope from this run remains in `ps` or `systemctl --user list-units`.
- The private runtime directory `/run/user/1000/vpw1` was left with no process behind it
  because the brief permits deletions only inside the run scratch.
- The shared `mvm-libvirt-session.service`,
  its virtlogd and other runs' guests were not stopped or changed.
- Kept evidence files in the run scratch `keep/` folder are:
  `first-ci-*.log`,
  `first-run-ci-console.log`,
  `first-install-tools.log`,
  `final-ci-*.log`,
  `final-ci-summary.txt`,
  `final-run-ci-console.log`,
  `final-consumer-1797818271153-*.log`,
  `final-consumer-console.log`,
  `consumer-setup-repo.log`,
  `consumer-build-console.log`,
  `consumer-build.log`,
  `consumer-git-trace.log`,
  `failed-mvm-create-shared-daemon.log`,
  `failed-mvm-create-long-socket.log`,
  `failed-mvm-create-virtlogd.log`,
  `failed-mvm-destroy-stopped-daemon.log`,
  `failed-install-tools.log`,
  `failed-setup-repo.log`,
  `failed-fsmonitor-sleep.log`,
  and `debug-smoke-close*.log`.

### Evidence limits and open questions

- The guest build used `x86_64-pc-windows-gnu` with w64devkit,
  not the upstream CI's `x86_64-pc-windows-msvc` target,
  because the guest has no MSVC Build Tools.
  The Windows job-object calls and tests are the same Win32 API surface;
  timing and linker behavior may differ on MSVC.
- The guest's `C:\validate\w64devkit` copy was repaired with an empty `libgcc_eh.a` archive as described;
  this is a guest toolchain limitation,
  not candidate source.
- The upstream helper invocation `tests/multiproc_helper.rs 1 1` failed in the
  guest PowerShell and was replaced for diagnostic purposes by its shebang's
  intended `cargo +nightly -Zscript` command,
  which passed.
- Process end times were measured by polling Windows process ids through PowerShell;
  clocks were read in the guest and polling overhead is included.
  The exact sub-millisecond order among processes was not traced.
- The close-pipe runs intentionally kept the PowerShell session alive after the
  pipe closed so that the worker tree's end could be isolated from shell exit;
  the session then exited cleanly.
  The exit and kill runs exercised shell exit
  and shell-kill paths with the pipe still held.
- The fixture configured a fsmonitor hook inside the submodule so plain Git
  status starts and holds child processes long enough to be observed;
  without the hook,
  Git status and its children finished in about 100 ms before the snapshot.
- The host `mvm` shared-daemon failure and the AppArmor `virtlogd` path denial
  are recorded for the coordinator because they are host-level conditions this run did not change.
- No scoring,
  sensitivity,
  ranking,
  recommendation,
  or adoption was performed.
  No second agent or reviewer checked this evidence record.

## Terminal result for this run

- Outcome:
  validation evidence recorded for one finalist only,
  `process-wrap` `11.1.0`.
  All nine consumer-boundary runs ended their worker trees completely;
  the upstream Windows x64 test,
  clippy,
  format and documentation checks passed,
  with the shebang-helper CI command failure and the omitted suites recorded.
- Recommendation:
  none.
  Score:
  not applicable.
  The project decides completion (rule `SGO`).
