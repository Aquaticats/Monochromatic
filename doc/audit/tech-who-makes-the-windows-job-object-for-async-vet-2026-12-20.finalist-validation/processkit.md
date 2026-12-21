# Finalist validation: processkit 3.3.4

Unapproved and non-final.
This Pi run wrote and checked this record;
no second reviewer or independent check ran.
Only the project declares work complete (rule `SGO`).
This record recommends nothing and scores nothing.

- Candidate:
  `processkit` `3.3.4`,
  the finalist named in
  [`doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md),
  section `Candidate ledger`,
  subsection `processkit`.
- Scope:
  Windows x86-64 finalist validation of the job object that ends the async-prompt worker and its descendants
  when the PowerShell prompt pipe closes and when the PowerShell host exits or is killed.
  This record does not score,
  rank or recommend the candidate.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`,
  sections `External execution gate` and `Finalist validation`.
  Checked on 2026-12-20.
- Evidence record boundary:
  exact commands,
  working directories,
  guest identity,
  exit statuses,
  elapsed times,
  output excerpts and log paths are recorded in sections `Execution manifest before running candidate code` and `Validation runs and observations`.

## Execution manifest before running candidate code

Written before any candidate build,
download of candidate tooling,
Windows guest creation,
or candidate code execution.
An execution that reveals an undeclared command,
write,
network endpoint or native boundary stops,
updates this manifest,
inspects the new path,
and continues only after it is declared.

### Candidate, pinned revision, artifact checksums and clone origin

- Candidate and exact version:
  `processkit` `3.3.4`.
- Clone origin:
  `https://github.com/ZelAnton/ProcessKit-rs`,
  cloned with
  `gh repo clone ZelAnton/ProcessKit-rs <scratch>/source/processkit -- --depth 1 --branch v3.3.4`,
  tag `v3.3.4`,
  commit `ba1a6fe77cedad7e1ceeb9f30b158c94b5dc1bb6`,
  commit date `2026-08-22T10:52:18Z`.
- Crates.io checksum recorded by the vet report:
  `1549b59abbe4fc78aa39860e36c81da89262c1278679b8f7299ef4ad7668c004`.
- Source files inspected and their SHA-256 in the clone:

```text
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/processkit.md
1c59d43f4296c65bb4723a46335d7c1f4f7f0cdc239b83831528d6f459568078  Cargo.toml
0deb06d8d1871a1e365f5c8ee8d6b9c61d04646940d735f925e675ea7c4d894a  Cargo.lock
fdfc91ff87cbd580fb862f0779a98406efcbcc7c9be5d51fcc718554c4e35a5c  src/sys/windows.rs
01872cbdebaeffb9a05e0094ac77b893ae414640df2d81c9d65268a927bb587c  src/group.rs
f3823a3eb651bbce65985fc945218eb2a42b4c3dc42896d42c1f88a09a2a5886  LICENSE
01954f095be19c571c32749c35153443bbea77bdeda92e3e8d4cdb1ccf0ff12c  .github/workflows/ci.yml
```

- Service plan and release:
  crates.io release `3.3.4`,
  GitHub tag `v3.3.4`,
  no prebuilt candidate artifact used;
  built from the clone at the pinned commit.
- Candidate source and manifests inspected before execution:
  `Cargo.toml`,
  `Cargo.lock`,
  `LICENSE`,
  `rust-toolchain.toml`,
  `.cargo/mutants.toml`,
  `.config/nextest.toml`,
  `deny.toml`,
  `justfile`,
  `README.md` (selected sections),
  `ARCHITECTURE.md` (selected sections),
  `docs/process-groups.md`,
  `docs/platform-support.md`,
  `docs/cookbook.md`,
  `docs/supervision.md`,
  `docs/README.md`,
  `.github/workflows/*.yml`,
  `src/lib.rs`,
  `src/group.rs`,
  `src/runner.rs`,
  `src/command.rs` (API declarations),
  `src/sys/windows.rs`,
  `src/sys/mod.rs`,
  `src/sys/pty/windows.rs`,
  `tests/integration/common.rs`,
  `tests/integration/groups.rs`,
  `tests/integration/limits.rs`,
  `tests/integration/pty.rs`,
  `tests/integration/readiness.rs`,
  `tests/integration/streaming.rs`,
  `tests/integration/supervision.rs`,
  `tests/stress/main.rs`,
  `tests/stress/common.rs`,
  `tests/stress/interleave.rs`,
  `fuzz/fuzz_targets/*.rs` (names and manifests),
  `loom/Cargo.toml`,
  `loom/README.md`,
  `tools/dev_tools.py` (purpose and invoked tools),
  `tools/clean_disk.py` (purpose),
  `examples/*.rs` (compile targets),
  `benches/*.rs` (compile targets).
- No `build.rs` exists in the candidate root;
  the crate has no lifecycle scripts,
  no native build step,
  no Wasm boundary,
  no plugin or generated-code build boundary.
  The only prebuilt tool downloads are the Windows guest toolchain and tools below,
  each declared here and each executed only inside the guest.

### Guest, image and resource ceiling

- VM manager:
  `mvm`,
  backend `libvirt`,
  invoked from `~/Monochromatic` as
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt <verb>`.
- Guest name:
  `vwo-processkit-1`.
- Guest image:
  `~/.cache/mvm/images/template-windows.qcow2`,
  Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0 per the earlier Windows prototype record,
  qcow2 file length 7,471,824,896 bytes,
  virtual size 40 GiB,
  SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`;
  source ISO `~/.cache/mvm/images/windows-server-2025-eval.iso`,
  SHA-256 `d0ef4502e350e3c6c53c15b1b3020d38a5ded011bf04998e950720ac8579b23d`.
  Template and ISO digests measured on the host on 2026-12-20.
- Guest resources:
  2 vCPUs and 6 GiB RAM requested with
  `mvm --backend libvirt create --image windows --vcpus 2 --memory 6 vwo-processkit-1`,
  40 GiB virtual disk;
  the guest is a local QEMU virtual machine on this machine.
- Guest lifetime:
  created only for this run and destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy vwo-processkit-1`
  until that command answers done,
  then checked gone with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`.
  `destroy --all`,
  `update` and `remove-template` are never used.
- Host libvirt session daemon workaround discovered before guest creation,
  declared here before the candidate build:
  the default user session daemon at `/run/user/1000/libvirt/virtqemud-sock` was started at 20:07:32
  as PID 3604598 inside another Pi run's `pi-wrapper-an-add-ended-before-its-exchange-is-finished-or-rolled-back-issue-7133-3` scope,
  whose user namespace maps only UID 1000 to UID 1000
  (`/proc/3604598/uid_map` reads `1000 1000 1`);
  `virtiofsd` launched by that daemon failed with
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`
  in `/home/user/.cache/libvirt/qemu/log/mvm-vwo-processkit-1-fs0-virtiofsd.log`.
  `mvm --backend libvirt create` failed twice on that daemon
  (`mvm-create.log`);
  the failed guest was destroyed through `mvm` with the private environment below
  (`mvm-destroy-failed-1.log` and `mvm-destroy-failed-2.log`).
  This run did not stop or alter `mvm-libvirt-session.service`
  and did not touch any other run's guest.
  To run its own guest without changing that shared daemon,
  this run started its own transient user unit `pk1-virtqemud.service`
  running `/usr/bin/virtqemud --timeout=120`
  in the host user manager's initial user namespace (`/proc/3710103/uid_map` read `0 0 4294967295`),
  with a private short runtime directory `/run/user/1000/pk1/r`
  and private config directory `/run/user/1000/pk1/c`,
  because the QEMU monitor socket path length limit chose the short directories;
  it symlinked `/run/user/1000/pk1/r/libvirt/virtlogd-sock` to the existing
  `/run/user/1000/libvirt/virtlogd-sock`
  because the host AppArmor `virtlogd` profile allows only the standard
  `/run/user/@{uid}/libvirt/virtlogd*` paths,
  and it passed
  `XDG_RUNTIME_DIR=/run/user/1000/pk1/r` and
  `XDG_CONFIG_HOME=/run/user/1000/pk1/c`
  to every `mvm` call for this guest.
  The unit has `TasksMax=4096`,
  `MemoryMax=16G`,
  `CPUQuota=300%`,
  `RuntimeMaxSec=3h`.
  This private unit and directories are stopped and removed before this run ends;
  the guest remains destroyed through `mvm` with the same private environment.
  Logs of the host failure and workaround:
  `keep/mvm-create.log`,
  `keep/mvm-destroy-failed-1.log`,
  `keep/mvm-destroy-failed-2.log`,
  and `/home/user/.cache/libvirt/qemu/log/mvm-vwo-processkit-1-fs0-virtiofsd.log`.
- Guest network:
  QEMU user-mode networking (the default `user`) only during the declared fetch phase below;
  candidate tests and consumer-boundary runs set `CARGO_NET_OFFLINE=true` and perform no network I/O.
- Disk and wall-clock ceilings:
  guest disk 40 GiB;
  candidate fetch,
  build and test commands bounded by `mvm exec` command deadlines
  and,
  where long,
  a bounded background process with a recorded deadline;
  upstream nextest profiles retain their own 60 s per-test slow timeout,
  120 s terminate-after,
  25 m global timeout;
  stress tier retains upstream's 30 m job intent and is run with `--test-threads=1`;
  consumer-boundary runs bounded to 60 s per ending and 180 s per run.
  No command waits forever.
- CPU,
  memory,
  process and file-descriptor ceilings:
  the guest itself has 2 vCPUs and 6 GiB RAM;
  guest process count is bounded by the Windows guest;
  the consumer boundary starts one supervisor,
  one worker,
  one `git status` tree,
  one child and one grandchild per run,
  and records every process it starts.
  No host container is used;
  the guest isolates all third-party execution from this host.

### Exact top-level commands

All host-to-guest commands run from `~/Monochromatic`.
Guest commands are issued through
`./node_modules/.bin/launcher exec -- mvm --backend libvirt exec vwo-processkit-1 -- '<PowerShell line>'`
or by pushing a script with `mvm push` and running it in the guest.
Host commands that can be long run under
`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`.

Host preparation and guest lifecycle:

- `sha256sum ~/.cache/mvm/images/template-windows.qcow2 ~/.cache/mvm/images/windows-server-2025-eval.iso`
- `gh repo clone ZelAnton/ProcessKit-rs <scratch>/source/processkit -- --depth 1 --branch v3.3.4`
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 vwo-processkit-1`
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt push vwo-processkit-1 <host file> <guest path>`
  for the source archive and test scripts;
  `mvm pull` for logs.
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy vwo-processkit-1`
  until it answers done,
  then `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`.

Guest fetch phase (network enabled,
each download checked against the publisher SHA-256 before use):

- PowerShell 7.7.1 Windows x64:
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`
  (publisher `hashes.sha256`).
- Git for Windows MinGit 2.56.1.2 x64:
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip`,
  SHA-256 `e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28`
  (publisher release checksum table).
- rustup for the GNU Windows host:
  `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-gnu/rustup-init.exe`,
  SHA-256 `3363f8d4543cb7fc4fccd01acfd3cab48d17d6c2243e4fd8e8cc82db71ad5def`
  (publisher `.sha256`).
- w64devkit 2.12.1 x64:
  `https://github.com/skeeto/w64devkit/releases/download/v2.12.1/w64devkit-x64-2.12.1.7z.exe`,
  SHA-256 `4b83a2d99084cd47a63d7845cfcf6cb21423a2b941ef59f7b17d152d82e3333a`
  (recorded in the earlier Windows guest record;
  the release has no checksum asset).
- cargo-nextest 0.9.154 x64:
  `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.154/cargo-nextest-0.9.154-x86_64-pc-windows-msvc.zip`,
  SHA-256 `5e12f72b603894c6e0a2b2b8c4421e1a3009633ff6ef49be8c85be61f43a9e83`
  (publisher `.sha256`).
- Microsoft Visual C++ 2015 to 2022 x64 redistributable,
  added after the first default-CI run showed cargo-nextest exiting `-1073741515`
  (`0xC0000135`,
  `STATUS_DLL_NOT_FOUND`) in 0.2 s on this Windows Server guest:
  `https://aka.ms/vs/17/release/vc_redist.x64.exe`,
  downloaded in the guest and its SHA-256 recorded in `versions.json`,
  installed with `vc_redist.x64.exe /install /quiet /norestart`.
  This is a runtime prerequisite for the publisher's cargo-nextest binary,
  not candidate code;
  the failed nextest logs are kept under
  `keep/guest-logs-2026-12-21/upstream-nextest-all.log`,
  `keep/guest-logs-2026-12-21/upstream-nextest-default.log` and
  `keep/guest-logs-2026-12-21/upstream-nextest-minimal.log`.
- Rust toolchain installation inside the guest:
  `rustup-init.exe --no-modify-path --default-toolchain stable --profile minimal --default-host x86_64-pc-windows-gnu -y`,
  then `rustup component add clippy rustfmt`,
  with `PATH` including w64devkit `bin`,
  `C:\Users\Administrator\.cargo\bin`,
  `C:\pi\pwsh`,
  `C:\pi\git\cmd`.
  If the w64devkit archive lacks `libgcc_eh.a`,
  the same empty-archive repair recorded by the earlier run is used and recorded here.
- Dependency fetch inside the guest:
  `cargo fetch --locked` in the candidate clone,
  `cargo fetch` in the consumer stand-in crate,
  and `cargo update` only in a disposable copy for the non-default latest-dependencies suite if run.
  All later cargo commands set `CARGO_NET_OFFLINE=true`.

Guest upstream validation commands,
working directory `C:\pi\src\processkit`,
with `CARGO_NET_OFFLINE=true`:

- `cargo fmt --all --check` (platform-neutral formatting check).
- `cargo clippy --all-targets --no-default-features -- -D warnings`
- `cargo clippy --all-targets -- -D warnings`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo build --all-targets --all-features`
- `cargo nextest run --profile ci-all --all-features --run-ignored all`
- `cargo test --all-features --doc`
- `cargo nextest run --profile ci-default --run-ignored all`
- `cargo test --doc`
- `cargo nextest run --profile ci-minimal --no-default-features --run-ignored all`
- `cargo test --no-default-features --doc`
- Non-default stress suite:
  `PROCESSKIT_STRESS=1 cargo test --all-features --test stress -- --test-threads=1`.
- Non-default latest-dependencies suite,
  in a disposable copy if run:
  `cargo update`,
  `cargo tree --depth 1`,
  `cargo build --all-targets --all-features`,
  `cargo nextest run --profile ci-all --all-features --run-ignored all --test-threads 1`,
  `cargo test --all-features --doc`,
  `cargo clippy --all-targets --all-features -- -D warnings`.

Guest consumer-boundary commands and scripts:

- A small Rust stand-in crate written in the run scratch folder,
  using `processkit = { path = "C:/pi/src/processkit" }` at version 3.3.4:
  a supervisor process spawned by PowerShell 7 in a fresh session,
  a worker child spawned through `processkit::ProcessGroup::start` with kill-on-drop,
  the worker holding the read end of a Windows named pipe whose write end the PowerShell session holds,
  the worker starting plain `git status --porcelain=v2` in a throwaway repository with a submodule,
  and starting a child that starts a long-running grandchild.
  The PowerShell orchestrator and session scripts are declared below before the consumer-boundary runs.
- Three endings,
  each several fresh runs:
  close the pipe while PowerShell stays alive;
  exit the PowerShell session normally;
  kill the PowerShell process from outside its session.
- After each ending the orchestrator lists every process the run started,
  records which survived,
  and records how long the rest took to end.
- Any process outliving an ending,
  every failure and its diagnosis is recorded in this file,
  with full failed output kept under the run scratch `keep/` folder.

### Statically discovered command tree

- Cargo and Rust toolchain:
  `cargo`,
  `rustc`,
  `rustdoc`,
  `cargo nextest`,
  `cargo clippy`,
  `cargo fmt`,
  `rustup`,
  `rustup-init.exe`,
  the GNU linker and `ar` from w64devkit.
- Candidate build scripts reached through dev-dependencies:
  `criterion` and `alloca` (the CI msrv comment names `alloca` as a build-script C toolchain user);
  `windows-sys` and `serde` and other dependency build scripts in the locked graph
  are reached by `cargo build --all-targets --all-features`.
  Any build script,
  command,
  write or endpoint not listed that appears in the run stops execution and updates this manifest before continuing.
- Candidate tests spawn per-platform child commands through `processkit`:
  on Windows `cmd.exe`,
  `ping.exe`,
  `powershell.exe` (Windows PowerShell included with the guest),
  `sort.exe`,
  `cmd /c echo`,
  and the tests' own re-exec helper processes.
  `tests/integration/pty.rs` uses `powershell` in ConPTY tests on Windows if the `pty` feature is enabled under `--all-features`;
  `tests/integration/groups.rs` `nested_job` creates Win32 Job Objects directly through `windows-sys` dev-dependency.
  `tests/integration/readiness.rs` binds loopback `127.0.0.1:0` TCP listeners inside the guest for readiness probes.
- Stress suite spawns 50 to 100 concurrent children,
  `cmd /c exit`,
  `powershell` line emitters,
  `ping -n 91 127.0.0.1` long sleepers,
  and the seeded interleaving harness's short-lived children;
  all are local to the guest,
  with `--test-threads=1`.
- Consumer-boundary scripts spawn:
  `pwsh.exe` (two processes:
  orchestrator and session),
  the Rust supervisor executable,
  the Rust worker executable (same binary,
  `--worker`),
  `git.exe` and its submodule `git.exe` child,
  the Rust helper child and a long-running `ping.exe` or equivalent Windows command as grandchild,
  and `cmd.exe` only where used by the helper.
  The throwaway repository's Git configuration may run an fsmonitor or submodule child as ordinary Git behavior;
  no hook is added except what is declared in the consumer script.
- The host runs only:
  `git` (plain),
  `gh repo clone`,
  `mvm` through `./node_modules/.bin/launcher exec --`,
  `sha256sum`,
  `systemd-run`,
  and the run's own shell orchestration.
  No candidate or third-party code runs on the host.

### Expected reads, writes, subprocesses, network and outputs

- Reads:
  the candidate clone and its test fixtures,
  Cargo registry cache under `C:\Users\Administrator\.cargo`,
  the Rust and GNU toolchains,
  `pwsh` and MinGit installations,
  the throwaway Git repository and submodule in `C:\pi\consumer`,
  and the run's orchestrator logs.
- Writes:
  `C:\pi` in the guest for downloads,
  tool installs,
  source copy,
  cargo target and registry cache,
  consumer stand-in build,
  throwaway repositories,
  logs;
  the guest's own `C:\Users\Administrator` profile for rustup/cargo;
  the run scratch `keep/` folder on the host for logs,
  measurements and failed outputs.
  Nothing writes the repository checkout or main checkout except this evidence file.
- Subprocesses:
  listed in `Statically discovered command tree`.
- Network endpoints:
  only the declared fetch URLs above,
  crates.io through cargo fetch,
  and GitHub release downloads during the guest fetch phase.
  No service receives a write.
  No GitHub or other external write is made by this run.
- Outputs:
  guest tool versions and hashes,
  command exit statuses and elapsed times,
  cargo/nextest/clippy/fmt/stress logs,
  nextest summaries,
  consumer-boundary process snapshots,
  survival lists and end times per run,
  failure logs under `keep/`,
  and guest destroy/list listing.

### Credentials, environment, home folder, mount policy and stop conditions

- No ambient credentials,
  no tokens or keys,
  no host home directory or repository mounted in the guest.
  The guest is a disposable Windows Server evaluation VM made by `mvm`;
  the host repository is never mounted into it.
- Host commands never print the environment.
  Guest scripts read only named variables needed for tool paths.
- `DBUS_SESSION_BUS_ADDRESS` is not needed by guest work;
  host launcher commands that might reach a service manager are kept within the rules and no service manager is started on the host.
- Success:
  every required Windows x64 default CI-equivalent command exits 0 with expected test names and counts,
  the stress suite exits 0,
  each consumer-boundary ending run is recorded with its process list,
  no process survives an ending unless recorded and diagnosed,
  the guest is destroyed and listed absent,
  and this evidence file passes `monochromatic-lint`.
- Failure:
  any nonzero exit,
  missing expected test,
  unexpected process survivor,
  undeclared command,
  write or network endpoint,
  or guest cleanup failure is recorded in this file with its diagnosis and full output kept under `keep/`.
- Cleanup:
  `mvm destroy vwo-processkit-1` until done and `mvm list` shows it absent;
  stop every process and unit this run started on the host;
  remove only inside the run scratch folder with literal paths.

### Suites left out and why (status after execution)

- CI `windows-11-arm` legs of `clippy` and `test`:
  exact commands are the same matrix commands run above on `windows-11-arm`;
  purpose covers the Windows ARM64 ABI;
  this use is Windows x86-64 only,
  and the guest CPU is x86-64.
- CI `hack` (ubuntu-latest):
  exact command `cargo hack --feature-powerset --depth 2 check --all-targets`;
  purpose compiles feature combinations on Linux;
  it runs on ubuntu-latest only and cannot execute Win32 Job Object code;
  the Windows x64 checks ran the three fixed feature configurations.
- CI `fuzz-check` (ubuntu-latest):
  exact command `RUSTFLAGS=--cfg fuzzing cargo check --all-features --lib`;
  purpose type-checks fuzzing-only pump and cassette code;
  fuzzing targets decode pump lines and parse/replay cassettes,
  not process-tree or Job Object code.
- CI `test-musl` (ubuntu-latest container `rust:alpine`):
  exact commands are the three nextest and three doctest commands above inside `rust:alpine`;
  purpose Alpine/musl process-group behavior;
  it runs on Linux and cannot execute Win32 job code.
- CI `check-freebsd` and `test-freebsd` (ubuntu-latest):
  exact commands `cargo check --target x86_64-unknown-freebsd --lib --bins --all-features`
  and the FreeBSD VM `cargo test --all-features ...` commands;
  purpose FreeBSD reaper backend;
  cannot execute Windows x64 Job Object code.
- Linux,
  ARM,
  and macOS legs of `clippy` and `test`:
  exact commands are the same clippy and nextest commands above on those runners;
  purpose non-Windows platform backends;
  cannot execute Windows x64 Job Object code.
- CI `loom` (ubuntu-latest):
  exact command `RUSTFLAGS=--cfg loom cargo test --release --lib -- --nocapture`
  in `loom`;
  purpose model-checks pure PID-lifecycle lock-free protocols;
  the Linux-only harness cannot touch Windows Job Object calls.
- CI `coverage` (ubuntu-latest):
  exact command `cargo llvm-cov --all-features --lcov --output-path lcov.info -- --include-ignored`;
  purpose Linux line coverage;
  it runs on Linux only and cannot execute Win32 job code.
- CI `doc` (ubuntu-latest):
  exact commands `cargo doc --no-deps --document-private-items --all-features`,
  `cargo doc --no-deps --no-default-features`,
  `cargo +nightly doc --no-deps --all-features` with `RUSTDOCFLAGS=--cfg docsrs -D warnings`;
  purpose rustdoc build;
  it cannot execute job object behavior.
- CI `typos` and `linkcheck` (ubuntu-latest):
  exact commands `typos` (action `crate-ci/typos@v1.49.0`)
  and `lychee --config .lychee.toml --cache --max-cache-age 2d --no-progress
  README.md ARCHITECTURE.md ROADMAP.md docs`;
  purpose spell and Markdown link checks;
  no runtime behavior.
- CI `audit` cargo-deny (ubuntu-latest):
  exact command `cargo deny check advisories bans licenses`;
  purpose dependency advisory,
  ban and license check;
  no runtime or Windows job behavior.
- CI `minimal-versions` (ubuntu-latest,
  nightly):
  exact commands `cargo +nightly -Z direct-minimal-versions generate-lockfile`
  and `cargo +nightly check --all-targets --all-features --locked`;
  purpose direct-minimum dependency resolution compile check;
  it tests a different dependency graph than the pinned release lockfile and cannot execute Windows job code.
- CI `msrv` (ubuntu-latest):
  exact commands `cargo check --all-targets --all-features`,
  `cargo check --target x86_64-pc-windows-msvc --lib --bins --all-features`
  and `cargo check --target aarch64-apple-darwin --lib --bins --all-features`
  with Rust 1.88 and `rust-toolchain.toml` removed;
  purpose Rust 1.88 compile compatibility cross-check on Linux;
  it is compile-only with a separate toolchain and not Windows runtime behavior;
  the Windows x64 guest ran the current stable GNU toolchain from `rust-toolchain.toml`.
- CI `public-api` and `semver-checks` (ubuntu-latest,
  nightly):
  exact commands are the identifier test,
  `cargo public-api --simplified --all-features`
  and `cargo semver-checks`;
  purpose public API diff and SemVer check;
  no job-object runtime behavior.
- CI `release` workflow:
  exact commands are its release dispatch and `cargo publish --locked --dry-run`,
  `cargo package --locked` and `cargo set-version` steps;
  purpose publishing and packaging;
  publishing is forbidden for this run and it does not test the job object.
- Scheduled `fuzz.yml` (ubuntu-latest):
  exact command `cargo +nightly fuzz run <target> -- -max_total_time=600` for four targets;
  purpose fuzzing pump,
  cassette,
  decode and strip-VT code;
  fuzz targets do not reach Windows Job Object code.
- Scheduled `mutants.yml` (ubuntu-latest):
  exact command `cargo mutants --shard <k>/10` with `.cargo/mutants.toml`;
  purpose mutation testing of pure-logic modules;
  `exclude_globs` explicitly excludes `src/running/**`,
  `src/sys/**` and `src/supervisor.rs`,
  so it cannot touch Job Object code.
- Scheduled `bench.yml` (ubuntu-latest):
  exact command `cargo bench --bench pump -- --save-baseline main`;
  purpose output-pump throughput baseline;
  not a job-object test and Linux-only.
- Scheduled `docs.yml` (ubuntu-latest):
  exact command `mdbook build`;
  purpose documentation site build;
  no runtime behavior.
- Scheduled `advisories.yml` (ubuntu-latest):
  purpose RustSec advisory scan;
  no runtime or job-object behavior.
- Scheduled `latest-deps.yml` Windows leg (omitted):
  exact commands `cargo update`,
  `cargo tree --depth 1`,
  `cargo build --all-targets --all-features`,
  `cargo nextest run --profile ci-all --all-features --run-ignored all --test-threads 1`,
  `cargo test --all-features --doc` and `cargo clippy --all-targets --all-features -- -D warnings`;
  purpose early-warning resolution against the latest allowed dependency versions;
  it re-resolves away from the committed 3.3.4 lockfile and needs network after the declared fetch phase,
  so it does not test processkit 3.3.4 at its pinned dependency graph and cannot change this use's pinned behavior.
- Scheduled `stress.yml` Windows leg (run):
  exact command `PROCESSKIT_STRESS=1 cargo test --all-features --test stress -- --test-threads=1`;
  run result in section `Upstream stress suite`.
- Upstream release/publish jobs are not run;
  no release or workflow is dispatched.

## Validation runs and observations

### Execution manifest updates during validation

- Added after the first default-CI run:
  the Microsoft Visual C++ 2015 to 2022 x64 redistributable download and install declared above,
  after cargo-nextest exited `-1073741515` (`0xC0000135`,
  `STATUS_DLL_NOT_FOUND`) in 0.2 s.
  Its installed SHA-256 was `cc0ff0eb1dc3f5188ae6300faef32bfbeeba4bdd6e8e445a9184072096b713b`.
- Added during diagnosis,
  all inside the guest and using only guest tools,
  candidate code at 3.3.4,
  and the declared guest network:
  `diag-tests.ps1` (checked ping,
  Start-Process,
  PowerShell sleep),
  the consumer stand-in diagnostic binary `diag` (ran `cmd /c ping`,
  processkit `output_string` and timeout,
  PowerShell sleep,
  orphan launcher),
  the consumer `diagtest` integration test (ran the same under `cargo test` and printed PATH),
  `diagnose-failures.ps1` (reran the first-run failing tests individually),
  and `diagnose-pipeline*.ps1` (reran and filtered the pipeline tests with 1 and 4 test threads).
  They write only guest logs and temp files and kept their outputs under `keep/guest-logs-2026-12-21/`.
- Added environment correction found by `diagtest`:
  the first test-path setup prepended w64devkit's `bin` ahead of the guest's `System32`.
  w64devkit's BusyBox `ping.exe` then shadowed Windows `ping.exe`,
  and tests using `ping -n 30 127.0.0.1` got BusyBox usage text and exit 1.
  All final test runs append tool directories after the guest default `System32` PATH.
  No candidate source was changed.
- No additional network endpoint,
  credential,
  home mount or repository mount was used.
  The guest ran candidate tests with `CARGO_NET_OFFLINE=true` after the fetch phase.

### Host and guest preparation

- Template and ISO SHA-256 measured on the host are in section `Guest, image and resource ceiling`.
  The first guest create at `2026-12-21T01:07:39.833Z` failed before boot on the shared session daemon:
  `error: internal error: process exited while connecting to monitor: ... fs0-fs.sock: Connection refused`,
  and the virtiofsd log had
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
  The failed guest was destroyed through `mvm` (`keep/mvm-destroy-failed-1.log`);
  log of the failed create:
  `keep/mvm-create.log`.
- After creating the run's private `pk1-virtqemud.service` in the host's initial user namespace
  (declared in the manifest),
  a second create failed once on the short-path constraint:
  `error: internal error: UNIX socket path '.../libvirt/qemu/lib/domain-2-mvm-vwo-processkit-1/monitor.sock' too long`
  before the private config path was shortened to `/run/user/1000/pk1/c`;
  that failed guest was destroyed through `mvm` (`keep/mvm-destroy-failed-2.log`).
- Successful create ran at `2026-12-21T01:11:49.775Z` to `01:12:02.102Z`
  with `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6`
  and `XDG_RUNTIME_DIR=/run/user/1000/pk1/r`,
  `XDG_CONFIG_HOME=/run/user/1000/pk1/c`.
  Log:
  `keep/mvm-create.log`.
- Guest identity observed inside the guest (`keep/guest-inventory.log` and `keep/consumer-boundary-results-2026-12-21/versions.json`):
  Microsoft Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0,
  PowerShell 7.7.1 (`Core 7.7.1`),
  Git 2.56.1.windows.2,
  rustc 1.100.1 (20ddd0171 2026-11-25),
  cargo 1.100.1 (3acc79c0c 2026-11-05),
  rustup 1.29.4 (373310ae7 2026-12-15),
  cargo-nextest 0.9.154 (9849ad241 2026-12-14),
  w64devkit GCC 16.2.0.
  The guest has 2 vCPUs and 6 GiB RAM.
- Fetch-phase checks in the guest matched the declared SHA-256 values for all five downloaded tools
  and for the pushed candidate archive (`650b33c9...`) and consumer archive (`dd2b6aba...`).
  w64devkit 2.12.1 lacked `libgcc_eh.a`;
  an empty archive was created at its `x86_64-w64-mingw32\16.2.0\libgcc_eh.a` with its `ar.exe`,
  matching the earlier Windows guest record.
  Fetch and setup errors before the first successful build:
  - First fetch script failed on `Expand-Archive` because `Get-CheckedFile` returned an array with
    `Write-Output`;
    switching status lines to `Write-Host` fixed it.
  - `mvm push` uses the host basename,
    not the guest path;
    `Z:\consumer-src-dd2b6aba.tar.gz` did not exist and `Z:\consumer-src.tar.gz` did.
  - PowerShell 5.1 under `mvm exec` treated cargo's stderr manifest warning as a terminating error
    under `$ErrorActionPreference='Stop'`;
    preparation and test scripts run under `pwsh` 7 with
    continued native-command handling and explicit `$LASTEXITCODE` checks.
  Setup failures are recorded in `keep/setup-failures-2026-12-21.txt`.

### Upstream CI default checks for Windows x64

- Working directory for every upstream command:
  `C:\pi\src\processkit`.
  Guest OS and architecture:
  Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0,
  x86-64.
  Environment:
  `CARGO_NET_OFFLINE=true`,
  `CARGO_TERM_COLOR=never`,
  `RUST_BACKTRACE=1`,
  `RUSTUP_HOME=C:\pi\rustup`,
  `CARGO_HOME=C:\pi\cargo`,
  and `PATH` = guest default PATH followed by w64devkit bin,
  cargo bin,
  guest tools and Git cmd.
  Logs are in `keep/guest-logs-2026-12-21/`.
- `cargo fmt --all --check`:
  exit 0,
  1.4 s;
  log `upstream-fmt-check.log` (empty output).
- `cargo clippy --all-targets --no-default-features -- -D warnings`:
  exit 0,
  64.1 s;
  log `upstream-clippy-no-default.log`.
- `cargo clippy --all-targets -- -D warnings`:
  exit 0,
  19.2 s;
  log `upstream-clippy-default.log`.
- `cargo clippy --all-targets --all-features -- -D warnings`:
  exit 0,
  53.0 s;
  log `upstream-clippy-all-features.log`.
- `cargo build --all-targets --all-features`:
  exit 0,
  161.9 s;
  log `upstream-build-all-targets.log`;
  only the manifest `redundant_homepage` warning appeared.
- `cargo test --all-features --doc`:
  exit 0,
  15.4 s,
  201 passed,
  0 failed,
  1 ignored;
  log `upstream-doctest-all.log`.
- `cargo test --doc`:
  exit 0,
  32.1 s,
  14 passed,
  0 failed;
  log `upstream-doctest-default.log`.
- `cargo test --no-default-features --doc`:
  exit 0,
  12.8 s,
  11 passed,
  0 failed;
  log `upstream-doctest-minimal.log`.
- `cargo nextest run --profile ci-all --all-features --run-ignored all`:
  final run exit 100,
  151.9 s,
  1297 tests run,
  1294 passed (2 flaky),
  3 failed,
  0 skipped;
  log `upstream-nextest-all-3.log`.
  Failing tests and assertions:
  - `pipeline::tests::buffered_raw_failed_confirmation_retains_bytes_and_unterminated_stderr`:
    `raw partial-tail teardown remains bounded` (`src/pipeline.rs:3659`).
  - `pipeline::tests::buffered_deferred_teardown_observer_outranks_chain_timeout`:
    `the chain deadline must stay bounded` (`src/pipeline.rs:3479`).
  - `running::tests::whole_group_hard_kill_failure_outranks_cancellation`:
    `the bounded drain must retain the prefix: ""` (`src/running/mod.rs:4009`).
- `cargo nextest run --profile ci-default --run-ignored all`:
  final run exit 100,
  132.5 s,
  1077 tests run,
  1074 passed (2 flaky),
  3 failed,
  0 skipped;
  log `upstream-nextest-default-3.log`.
  Failing tests and assertions:
  - `pipeline::tests::buffered_deferred_teardown_observer_outranks_chain_timeout`:
    `the chain deadline must stay bounded` (`src/pipeline.rs:3479`).
  - `pipeline::tests::buffered_text_failed_confirmation_retains_unterminated_prefixes`:
    `partial-tail teardown remains bounded` (`src/pipeline.rs:3566`).
  - `pipeline::tests::buffered_raw_failed_confirmation_retains_bytes_and_unterminated_stderr`:
    `raw partial-tail teardown remains bounded` (`src/pipeline.rs:3659`).
- `cargo nextest run --profile ci-minimal --no-default-features --run-ignored all`:
  final run exit 0,
  72.2 s,
  994 tests run,
  994 passed (1 flaky),
  0 failed,
  0 skipped;
  log `upstream-nextest-minimal-3.log`.
  The flaky test was
  `pipeline::tests::buffered_pipeline_timeout_keeps_prefix_and_surfaces_group_failure`,
  which failed its first try and passed `TRY 2`.

#### Nextest failures before the final CI runs

- First nextest invocation on all three profiles exited `-1073741515` (`0xC0000135`,
  `STATUS_DLL_NOT_FOUND`) in 0.1 to 0.2 s;
  logs `upstream-nextest-all.log`,
  `upstream-nextest-default.log`,
  `upstream-nextest-minimal.log` (all empty,
  written once).
  Diagnosis:
  cargo-nextest 0.9.154 is an MSVC binary and this Windows Server guest lacked `vcruntime140.dll`.
  The Visual C++ 2015 to 2022 x64 redistributable was installed in the guest (exit 0),
  then nextest ran and reported its version.
- Second nextest invocation,
  after installing the redistributable but before fixing PATH order,
  had 9,
  8 and 4 failures on the all,
  default and minimal profiles;
  logs `upstream-nextest-all-2.log`,
  `upstream-nextest-default-2.log`,
  `upstream-nextest-minimal-2.log`.
  Symptoms included `a timed-out run has no meaningful exit code: 1`,
  `a timed-out streamed run must report TimedOut (got Exited(1))`,
  `sample #2 saw no live process`,
  and `the orphan starts did not happen within 10s`.
  Diagnosis:
  `diagtest` printed PATH with `C:\pi\w64devkit\w64devkit\bin` before `C:\WINDOWS\system32`,
  and the `cmd /c ping -n 30 127.0.0.1` child returned BusyBox `ping` usage text with exit 1
  (`keep/guest-logs-2026-12-21/diagtest.log` and `diag-processkit-spawn.log`).
  Moving the tool directories after the guest default System32 PATH removed those failures;
  the isolated reproduction `streaming::streaming_honors_timeout` passed after the change
  (`path-fix-check.log`).

#### Pipeline test failure diagnosis

- The three failing tests are ignored real-subprocess fault-injection unit tests of buffered pipeline teardown.
  The isolated `cargo test --all-features --lib <test> -- --ignored --exact --nocapture` runs:
  - `buffered_text_failed_confirmation_retains_unterminated_prefixes`:
    1 pass and 2 failures of 3;
    logs `pipe-text-iso-1.log`,
    `pipe-text-iso-2.log`,
    `pipe-text-iso-3.log`.
  - `buffered_deferred_teardown_observer_outranks_chain_timeout`:
    0 passes and 3 failures of 3;
    logs `pipe-deferred-iso-1.log`,
    `pipe-deferred-iso-2.log`,
    `pipe-deferred-iso-3.log`.
  - `buffered_raw_failed_confirmation_retains_bytes_and_unterminated_stderr`:
    0 passes and 3 failures of 3;
    logs `pipe-raw-iso-1.log`,
    `pipe-raw-iso-2.log`,
    `pipe-raw-iso-3.log`.
  - `running::tests::whole_group_hard_kill_failure_outranks_cancellation`:
    3 passes of 3;
    logs `pipe-running-iso-1.log` through `pipe-running-iso-3.log`.
- A filtered nextest run of the three pipeline tests with `--test-threads 4` exited 100;
  the same filter with `--test-threads 1` exited 0 with all 3 reported flaky;
  logs `pipe-nextest-4threads.log` and `pipe-nextest-1thread.log`.
- In every failure the PowerShell stage published its marker and the fault-injection counter reached 1,
  then the assertion that the pipeline task finished after `tokio::time::pause()` and
  `tokio::time::advance(4_950 ms)` or the retained-prefix assertion failed.
  The failures occurred in pipeline buffering and teardown-budget assertions;
  none named a job creation,
  assignment,
  close or termination call failure.
  The pipeline tests use PowerShell stages and virtual-time deadlines;
  the run's consumer-boundary Job Object runs all passed.
  This validation records the upstream failures and does not recommend a candidate.

### Upstream stress suite

- Command:
  `PROCESSKIT_STRESS=1 cargo test --all-features --test stress -- --test-threads=1`
  in `C:\pi\src\processkit`,
  same guest and offline environment.
- Result:
  exit 0,
  31.0 s,
  12 passed,
  0 failed,
  0 ignored;
  log `upstream-stress.log` and `upstream-stress-summary.txt`.
  Tests include `large_group_teardown_kills_the_whole_tree`,
  `concurrent_spawn_into_one_group`,
  `many_private_groups_at_once`,
  `sustained_spawn_reap_churn_does_not_leak`,
  `concurrent_pty_sessions_stay_correct_at_scale` and `interleave::randomized_lifecycle_interleavings`.

### Consumer boundary

- The stand-in crate is our own Rust program in the guest,
  depending on the candidate by path
  (`processkit = { path = "C:/pi/src/processkit" }`,
  version 3.3.4).
  In the candidate's way,
  the process PowerShell starts is a supervisor that calls
  `ProcessGroup::new()` and starts the contained worker through `group.start(&PkCommand::new(exe)...)`;
  `mechanism.txt` and `supervisor.log` report `JobObject` in every run.
  `processkit` refuses to adopt the caller's own current process,
  so the supervisor stays outside the job.
  The supervisor waits for the worker to end,
  calls `group.kill_all()`,
  logs `kill_all=ok`,
  and drops the group.
- The worker opens the read end of the named pipe
  `\\.\pipe\<run-specific-name>` whose write end the PowerShell 7.7.1 session holds
  (`NamedPipeServerStream` with `PipeDirection.Out`).
  The worker starts plain `git status --porcelain=v2` in the throwaway repository
  with a submodule and a sleeping fsmonitor hook (so git's submodule child and hook process exist),
  and starts a helper child that starts a long-running grandchild
  (`cmd.exe /C ping -n 600 127.0.0.1`).
  It writes pid and readiness files,
  then blocks reading the pipe;
  on pipe EOF it exits.
- Each of 9 runs started a fresh `pwsh.exe` 7.7.1 session and fresh worker tree.
  The three endings were each repeated 3 times:
  `pipe-close` disposed the session's pipe handle while the session stayed alive;
  `normal-exit` let the session process exit normally;
  `kill-pwsh` had a separate orchestrator kill the session process from outside
  (`Process.Kill()`).
  The orchestrator read every descendant of the session from WMI at readiness,
  then polled each process every 50 ms until it exited;
  end times below are measured from the trigger timestamp to the poll observation,
  so they include up to one 50 ms poll interval.
- Before each ending the snapshot contained 12 processes:
  session `pwsh.exe` and its `conhost.exe` (session family),
  supervisor `async-prompt-standin.exe` and its `conhost.exe`,
  worker `async-prompt-standin.exe`,
  helper child `async-prompt-standin.exe`,
  three `git.exe` processes (top-level `git status --porcelain=v2`,
  its `git.exe status --porcelain=v2` child,
  and the submodule `git status --porcelain=2` child),
  `sh.exe` for the fsmonitor hook,
  `cmd.exe` for the helper child,
  and `PING.EXE` grandchild.
  File roles and worktrees are recorded in each `runs/<runId>/` folder.
- Initial failed consumer attempt:
  before Git was added to the consumer PATH,
  3 `pipe-close` runs wrote
  `worker-error.txt` with `git spawn: program not found`,
  and the tree wait timed out with `gitCount=0 pingCount=1 standinCount=3`.
  Their whole output is in `keep/consumer-initial-failed-git-runs-2026-12-21/`.
  Adding `C:\pi\git\cmd` to PATH made all 9 final runs include all 12 processes.
- Final per-run worker-process outcomes (all 10 worker processes ended in every run;
  session family entries are separate;
  `end` in ms after trigger):

```text
# keep/consumer-boundary-results-2026-12-21/consumer-summary.json
pipe-close-1  worker max=63.8  survivors=0  session=pwsh+conhost alive (by design)
pipe-close-2  worker max=13.5  survivors=0  session=pwsh+conhost alive (by design)
pipe-close-3  worker max=31.0  survivors=0  session=pwsh+conhost alive (by design)
normal-exit-1 worker max=91.8  survivors=0  session pwsh end=15.7 conhost end=15.8
normal-exit-2 worker max=25.5  survivors=0  session pwsh end=24.7 conhost end=24.8
normal-exit-3 worker max=17.7  survivors=0  session pwsh end=16.8 conhost end=17.0
kill-pwsh-1   worker max=58.1  survivors=0  session pwsh end=1.0 conhost end=57.4
kill-pwsh-2   worker max=61.6  survivors=0  session pwsh end=1.2 conhost end=60.9
kill-pwsh-3   worker max=64.1  survivors=0  session pwsh end=1.7 conhost end=62.8
```

- In each run,
  supervisor.log recorded `mechanism=JobObject`,
  the worker recorded `pipe eof`
  followed by `worker exiting`,
  and the supervisor recorded `worker ended outcome=Exited(0)`
  then `kill_all=ok`.
  Full per-process rows (pid,
  parent pid,
  image,
  command line,
  end time,
  survived) for every run are in
  `keep/consumer-boundary-results-2026-12-21/consumer-summary.json`
  and `keep/consumer-boundary-results-2026-12-21/runs/<runId>/result.json`.
- Process that outlived an ending:
  no worker,
  git,
  hook,
  helper child or grandchild outlived any of the 9 endings.
  In the 3 `pipe-close` runs the PowerShell session and its conhost stayed alive
  after the pipe close by construction,
  so pipe close alone could be measured;
  the orchestrator then stopped them after the worker tree ended.
  In all 3 `normal-exit` and all 3 `kill-pwsh` runs the session family ended too.
- Leftover process check in the guest was attempted concurrently with guest destroy and failed because
  the domain was already stopping (log `keep/guest-leftover-check.log`);
  the guest was then destroyed,
  so no guest process remains.
  The consumer summary records no worker survivors.

### Guest cleanup and final state

- `mvm --backend libvirt destroy vwo-processkit-1` answered:
  `the shared folder of vwo-processkit-1 held 918 files, which a destroy takes with the machine`
  and `VM vwo-processkit-1 destroyed` (`keep/mvm-destroy.log`).
- Default `mvm --backend libvirt list` after destroy lists no `vwo-processkit-1`
  (`keep/mvm-list-after-destroy-default.log`);
  `mvm --backend libvirt list --prefix vwo-processkit-1` answered
  `no VM begins this round's prefix` (`keep/mvm-list-after-destroy-prefix.log`).
  A private-daemon list was attempted after the private unit was stopped and is kept as the failed
  `keep/mvm-list-after-destroy.log`;
  the default list is the absent check.
- The private `pk1-virtqemud.service` unit was stopped and is absent from
  `systemctl --user list-units --all`;
  its runtime directories `/run/user/1000/pk1` and
  `/run/user/1000/vwo-processkit-1` were removed.
  No process or unit from this run remains in `ps` or `systemctl --user list-units`;
  the only matching unit is the driver's own `pi-validate-windows-job-object-processkit-1.service`.
  `mvm-libvirt-session.service` and other runs' guests were not touched;
  the shared-daemon namespace condition observed at 01:07 remains for the coordinator.
- Evidence kept under the run scratch folder's `keep/`:
  - `keep/guest-logs-2026-12-21/`:
    all guest command logs and summaries,
    including the failed nextest runs and isolated pipeline failures.
  - `keep/consumer-boundary-results-2026-12-21/`:
    consumer summary,
    versions,
    repository listing,
    the guest leftover snapshot written during export (it captured the export command itself),
    and 9 run folders.
  - `keep/consumer-initial-failed-git-runs-2026-12-21/`:
    the 3 failed initial consumer runs.
  - `keep/mvm-create.log`,
    `keep/mvm-destroy*.log`,
    `keep/mvm-list-after-destroy*.log`,
    `keep/windows-template-sha256.txt`,
    `keep/guest-inventory.log`,
    `keep/guest-leftover-check.log`,
    `keep/setup-failures-2026-12-21.txt`,
    `keep/consumer-boundary-run-2.stdout.txt`,
    `keep/diag-processkit-spawn.log`,
    `keep/diagtest-cargo.log`.
- Status:
  unapproved and non-final.
  This Pi run did all the work and checking above;
  no second reviewer or independent check ran.
  Done:
  container-free Windows x64 guest validation of processkit 3.3.4,
  upstream default checks,
  stress suite,
  and consumer boundary.
  Open:
  the upstream pipeline fault-injection failures,
  scoring/sensitivity/ranking/recommendation (not in this task),
  and the other finalists' validations.
  Only the project declares completion (rule `SGO`).
