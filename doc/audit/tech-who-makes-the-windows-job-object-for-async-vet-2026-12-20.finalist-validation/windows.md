# Finalist validation: `windows` 0.101.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `windows` `0.101.0`,
  source repository [`microsoft/windows-rs`](https://github.com/microsoft/windows-rs),
  tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  crates.io checksum `fa86febe1d5f623619e56067e9c6f84c368cf94f9f36df738875a0dc5affd752`.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Started:
  2026-12-20T20:09:18-05:00.
- Last updated:
  2026-12-20T20:42:00-05:00.
- What was done and checked:
  source clone pinned to tag `101` and crates.io checksum;
  execution manifest written before any candidate code ran;
  one local `libvirt` Windows guest created,
  used for the checks and consumer boundary,
  and destroyed by name;
  upstream `windows` feature build,
  clippy,
  docs,
  MSRV feature check,
  no-default-features check,
  `test_result` slim-errors suite,
  `test_no_std` check,
  `test_core` diagnostics tests,
  and `test_windows` suites run on Windows x64;
  consumer boundary exercised for pipe close,
  PowerShell normal exit and outside kill of the PowerShell process;
  every process started and every survivor recorded.
- What is open:
  the upstream failures whose causes are in the guest environment,
  the MSVC toolchain the upstream CI uses,
  a Git process observed alive at an ending,
  the start-to-assignment window of the program-made job,
  scoring and recommendation,
  which this record does not do.

## Execution manifest

Written 2026-12-20T20:09:18-05:00 before the first guest command,
with amendments recorded below after the host and guest failures.
The original manifest and its amendments together state every command,
write,
network endpoint and native boundary this run reached.

### Candidate and source pin

- Clone origin:
  `https://github.com/microsoft/windows-rs`,
  cloned with `gh repo clone microsoft/windows-rs <scratch>/windows-rs -- --depth 1`
  then `git fetch --depth 1 origin tag 101` and `git checkout 101`.
- Revision:
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  commit date 2026-11-30T12:02:41-06:00.
- Source checksums read from the host clone and from the guest copy:
  - root `Cargo.toml` SHA-256 `e4f743e8169ea71f37855285dbabfa69b4c3a25888bfe2ff92b68c161be20d22`;
  - `crates/libs/windows/Cargo.toml` SHA-256 `ffc49e22647de4cd097b04de1e0893112e3b9106909f2b850c58594c8806499c`;
  - `crates/libs/windows/src/Windows/Win32/System/JobObjects/mod.rs` SHA-256
    `be152200fe6cf61009546c79468731587ddde4169bd003d29ecdeace78cb27f0`;
  - `crates/tests/libs/windows/Cargo.toml` SHA-256 `2860c72692b29c201c12335e387a481b0cc52a4a4e9b2b9c3cccd69abc19affd`.
- Crates.io record for `windows` `0.101.0`:
  checksum `fa86febe1d5f623619e56067e9c6f84c368cf94f9f36df738875a0dc5affd752`,
  published 2026-11-30T18:04:55Z,
  licence `MIT OR Apache-2.0`.
  The guest downloaded `https://static.crates.io/crates/windows/windows-0.101.0.crate`
  and verified that checksum.
- Workspace source for the build:
  the tag `101` archive from `https://github.com/microsoft/windows-rs/archive/refs/tags/101.tar.gz`,
  extracted inside the guest and checked for the source checksums above.
  Archive SHA-256 `772c374c8f0874a76ea6d7705c7cfa3018bda571c689584ff1b2b997f2b7f8c0`.
- Direct dependencies of `windows` `0.101.0` at tag `101`:
  `windows-collections`,
  `windows-core`,
  `windows-future`,
  `windows-numerics`,
  `windows-reference` and `windows-time`,
  all local workspace crates at `0.101.0`.
  Their transitive local crates are `windows-result`,
  `windows-strings`,
  `windows-link`,
  `windows-implement`,
  `windows-interface` and `windows-threading`.
  Crates.io dependencies were resolved by `cargo fetch` in the guest;
  the resolved lockfiles are `keep/windows-rs-Cargo.lock.txt` and `keep/worker-Cargo.lock.txt`.
  The stand-in worker used the crates.io `windows` `0.101.0` package after its checksum was verified;
  the extracted crate's `JobObjects/mod.rs` hash matched the tag source hash.

### Files inspected to establish the command tree

- Root `Cargo.toml` at tag `101`:
  workspace members and dependency table.
- `crates/libs/windows/Cargo.toml`:
  package manifest,
  `[lib] test = false` and `doctest = false`,
  six workspace dependencies and the generated feature list.
- `crates/libs/windows/src/lib.rs` and `crates/libs/windows/src/Windows/Win32/System/JobObjects/mod.rs`:
  the generated projections and job-object functions.
- `crates/libs/windows/src/Windows/Win32/Foundation/mod.rs` (`CloseHandle`),
  `crates/libs/windows/src/Windows/Win32/System/Threading/mod.rs`
  (`GetCurrentProcess`) and `crates/libs/windows/src/Windows/Win32/Security/mod.rs`.
- Manifests of the local dependency crates listed above,
  and `crates/libs/link/src/lib.rs` for `windows_link::link!`.
- `crates/tests/libs/windows/Cargo.toml`,
  `src/lib.rs` and `tests/*.rs`:
  the upstream test crate `test_windows`.
- `.github/workflows/`:
  `test.yml`,
  `clippy.yml`,
  `fmt.yml`,
  `no-default-features.yml`,
  `doc.yml`,
  `msrv-windows.yml`,
  `slim_errors.yml`,
  `no_std.yml`,
  `msrv.yml`,
  `cross.yml`,
  `interop.yml`,
  `miri.yml`,
  `publish.yml`,
  `reactor.yml`,
  `webview.yml`,
  `gen.yml`,
  `bindgen.yml` and `web.yml`.
- A search found no `build.rs`,
  no `build =` and no lifecycle script in `crates/libs/windows` or the local dependency crates.
- `crates/tests/libs/windows` holds the behavior tests for `windows`;
  the crate itself declares no library tests and no doctests.
- Registry build scripts found after the dependency fetch and read in `keep/registry-build-scripts-inspect.log`:
  `proc-macro2-1.0.107`,
  `quote-1.0.47`,
  `serde-1.0.230`,
  `serde_core-1.0.230`,
  `serde_json-1.0.157` and `zmij-1.0.23`.
  `proc-macro2` runs its own `rustc` compile probes into a temporary `OUT_DIR` subdirectory and removes it;
  `quote` and `zmij` run `rustc --version`;
  `serde`,
  `serde_core` and `serde_json` write `private.rs` or `private_test.rs` into `OUT_DIR`;
  none runs a shell script,
  network client or native tool.

### Exact top-level commands

Host commands,
all from `~/Monochromatic` through `./node_modules/.bin/launcher exec -- mvm --backend libvirt ...`,
with long runs in a bounded `systemd-run --user --scope`:

- read-only template checksum:
  `sha256sum ~/.cache/mvm/images/template-windows.qcow2`;
- create:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 winjob-val-windows-20261220-1`;
- guest setup,
  checks,
  and consumer runs:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt exec winjob-val-windows-20261220-1 ...`
  running the guest PowerShell scripts described below;
- file transfer:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt push` and `pull`
  for the small harness payload and kept logs;
- destroy:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy winjob-val-windows-20261220-1`,
  then `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`.

Guest setup,
not candidate code:

- PowerShell 7.7.1 from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  extracted to `C:\val\pwsh`.
- w64devkit 2.12.1 from `https://github.com/skeeto/w64devkit/releases/download/v2.12.1/w64devkit-x64-2.12.1.7z.exe`,
  SHA-256 `4b83a2d99084cd47a63d7845cfcf6cb21423a2b941ef59f7b17d152d82e3333a`,
  extracted to `C:\val\w64devkit`.
- PortableGit 2.56.1.2 from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/PortableGit-2.56.1.2-64-bit.7z.exe`,
  SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`,
  extracted to `C:\val\git`.
- Rust through `rustup-init.exe` from `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-gnu/rustup-init.exe`,
  SHA-256 `3363f8d4543cb7fc4fccd01acfd3cab48d17d6c2243e4fd8e8cc82db71ad5def`,
  matching the publisher's `.sha256` file read in the guest,
  installed for host and target `x86_64-pc-windows-gnu` with `clippy` and `rustfmt`.
- The guest has no MSVC Build Tools;
  the Windows x64 build therefore uses `x86_64-pc-windows-gnu` with w64devkit as linker,
  the substitution the repository's earlier Windows validation runs made.
  Upstream CI's `windows-2025-vs2026` matrix uses `x86_64-pc-windows-msvc`.
- Guest tool versions measured inside it:
  `Microsoft Windows [Version 10.0.26100.1742]`,
  PowerShell `7.7.1`,
  PSReadLine `2.4.5`,
  `git version 2.56.1.windows.2`,
  `rustc 1.100.1 (20ddd0171 2026-11-25)`,
  `cargo 1.100.1 (3acc79c0c 2026-11-05)`,
  `rustup 1.29.4 (373310ae7 2026-12-15)`,
  `gcc.exe (GCC) 16.2.0`,
  and Rust `1.85.1` for the `1.85` toolchain.

Candidate build and upstream checks inside the guest,
from the extracted tag `101` workspace in `C:\val\windows-rs-101`:

- dependency fetch with network:
  `cargo fetch` in `C:\val\windows-rs-101` and in `C:\val\worker`;
- `cargo test -p test_windows --target x86_64-pc-windows-gnu --locked --offline` with `RUSTFLAGS=-D warnings`,
  and the follow-up `cargo test -p test_windows --target x86_64-pc-windows-gnu --locked --offline --no-fail-fast`
  with `RUSTFLAGS=-D warnings`;
- `cargo build -p windows --target x86_64-pc-windows-gnu --locked --offline` with features `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading`,
  and `RUSTFLAGS=-D warnings`;
- `cargo check -p windows --no-default-features --target x86_64-pc-windows-gnu --locked --offline`;
- `cargo clippy -p windows --all-targets --target x86_64-pc-windows-gnu --locked --offline --features Win32_Foundation,Win32_Security,Win32_System_JobObjects,Win32_System_Threading -- -D warnings`
  and `cargo clippy -p test_windows --all-targets --target x86_64-pc-windows-gnu --locked --offline -- -D warnings`;
- `RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps -p windows --target x86_64-pc-windows-gnu --locked --offline`;
- `cargo fmt --all -- --check`;
- `cargo fmt -p windows -p test_windows -- --check`;
- `RUSTFLAGS="--cfg windows_slim_errors -D warnings" cargo test -p test_result --target x86_64-pc-windows-gnu --locked --offline`;
- `cargo check -p test_no_std --target x86_64-pc-windows-gnu --locked --offline`;
- `RUSTFLAGS="-D warnings --cfg windows_cast_diagnostics" cargo test -p test_core --test live_objects --test cast_diagnostics --target x86_64-pc-windows-gnu --locked --offline`;
- `cargo +1.85 check -p windows --target x86_64-pc-windows-gnu --locked --offline --features Win32_Foundation,Win32_Security,Win32_System_JobObjects,Win32_System_Threading`.

Suites and jobs left out,

with the exact upstream command,
purpose and why it cannot affect the consumed job-object surface:

- full workspace test (`test.yml` step `Test`),
  `cargo test --all --target x86_64-pc-windows-msvc --exclude windows-composition --exclude canvas-standalone --exclude text-vertical --exclude test_composition --exclude composition-standalone --exclude composition-minesweeper --exclude composition-canvas --exclude test_interop --exclude 'csharp-*'`:
  it builds and tests unrelated workspace crates,
  code generators,
  Reactor,
  Composition,
  C# interop and samples;
  the consumed surface is `windows` with the four job-object features,
  covered by `test_windows`,
  the feature-scoped build and the consumer worker.
- full workspace clippy (`clippy.yml` step `Check`),
  `cargo clippy --workspace --all-targets --exclude test_no_std --exclude windows-composition --exclude canvas-standalone --exclude text-vertical --exclude test_composition --exclude composition-standalone --exclude composition-minesweeper --exclude composition-canvas -- -D warnings`:
  same unrelated workspace crates;
  scoped clippy covers the `windows` crate's consumed features and `test_windows`.
- system Composition tests
  (`test.yml` step `Test system Composition stack`,
  `cargo test -p windows-canvas -p windows-composition -p canvas-standalone -p text-vertical -p test_composition -p composition-standalone -p composition-minesweeper -p composition-canvas --features windows-canvas/system --target x86_64-pc-windows-msvc`)
  and `clippy.yml` step `Check system Composition stack`
  (`cargo clippy -p windows-canvas -p windows-composition -p canvas-standalone -p text-vertical -p test_composition -p composition-standalone -p composition-minesweeper -p composition-canvas --features windows-canvas/system --all-targets -- -D warnings`):
  they test `windows-canvas`,
  `windows-composition` and Composition crates,
  which do not contain the job-object surface;
  `reactor.yml`
  (`cargo clippy -p windows-reactor --all-targets --quiet`,
  `cargo clippy -p test-reactor --all-targets --quiet`,
  `cargo test -p test-reactor --quiet`) tests Reactor crates with no job-object surface.
- `interop.yml`
  (`cargo test --target x86_64-pc-windows-msvc -p test_interop -p 'csharp-*'`):
  cross-language C# and C++ interop;
  no job object is used there.
- `webview.yml` (`cargo run -p test-webview -- --headless`):
  WebView2 control tests;
  unrelated to job objects and needs WebView2 runtime.
- `miri.yml`
  (all `cargo +nightly miri test --target <linux-target> -p ...` commands in `.github/workflows/miri.yml`):
  Miri tests of metadata,
  strings,
  core and interface crates on Linux targets;
  `windows` is not in the list and Miri does not run Win32 FFI.
- `gen.yml` and `bindgen.yml`:
  their binding generation and no-diff commands
  (`cargo check -p windows-bindgen --lib`,
  `cargo test -p windows-bindgen`,
  `cargo run -p tool-* --release` and the matrix steps in those workflows) regenerate bindings;
  they test code generation,
  not job-object runtime behavior.
- `publish.yml` (`cargo publish --workspace --dry-run`):
  packaging and manifest dry-run;
  it does not execute tests and publishing is forbidden for this run.
- `cross.yml` (`cargo test --no-run -p test_windows --target x86_64-pc-windows-gnu`):
  cross-compiles `test_windows` on Linux;
  the guest ran the same GNU target test binary on Windows x64 instead.
- `msrv.yml` (1.95 and 1.85 checks of sibling crates):
  it does not check the `windows` crate;
  the consumed `windows` features are checked on 1.85 separately.
- `msrv-windows.yml` (`cargo check -p windows --all-features` on 1.85):
  it compiles every generated API projection in the crate,
  not only the consumed features;
  the consumed features are checked on 1.85 by the feature-scoped command.
- `fmt.yml` (`cargo fmt --all -- --check`):
  the upstream job runs on `ubuntu-24.04`,
  not Windows x64;
  a Windows attempt failed with the OS command-line-length error recorded below,
  while package-scoped formatting of `windows` and `test_windows` passed.
- `test.yml` step `Provision libclang` (`cargo run -q -p tool-clang -- path`):
  the libclang/clang native tooling is outside the job-object surface;
  `Check diff` (`git add -N . && git diff --exit-code`)
  was not available because the guest source was a tag archive without a `.git` directory;
  the extracted source files matched the tag checksums at extraction.
- non-x64 matrix jobs (`i686`,
  `aarch64`,
  `x86_64-pc-windows-gnullvm`):
  required platform is Windows x64 only.
- `no-default-features.yml` non-Windows Linux job
  (`cargo build --target x86_64-unknown-linux-gnu --no-default-features -p <crate>` for the listed crates and `cargo test --target x86_64-unknown-linux-gnu -p test_linux`):
  it builds on Linux,
  not the required Windows platform;
  the Windows no-default-features check for `windows` ran in the guest,
  and the job's `cargo check -p <other> --no-default-features` checks of sibling crates are outside the candidate.
- `doc.yml` `other` job:
  it documents sibling crates,
  not `windows`.

### Commands the runs can reach

- Cargo invokes `rustc`,
  `cargo-clippy`,
  `rustdoc`,
  `rustfmt` and the w64devkit GNU linker and `ar`.
- Build scripts of crates.io dependencies listed above run their standard
  `rustc --version` and cfg probes and write `OUT_DIR`;
  no undeclared script or command appeared in run output.
- `test_windows` exercises generated `windows` APIs:
  `GetTempFileNameA`/`W`,
  `CreateEventW`,
  `SetEvent`,
  `WaitForSingleObject`,
  `CloseHandle`,
  `D3DCreateLinker`,
  `AlphaBlend`,
  `WaitOnAddress`,
  `GetSpoolFileHandle`,
  `ORCreateHive`/`ORCloseHive`,
  `LoadIconW`,
  `inet_ntop`,
  `GetKeyboardState`,
  `SetKeyboardState`,
  `CreateStreamOnHGlobal`,
  XML Lite,
  `CreateUri`,
  `RegOpenKeyExA`,
  `DebugCreateEx` and `SetThreadPreferredUILanguages`.
  The tests start no child process and open no network socket;
  the temp-file tests write temporary files into the test crate's working folder.
- The stand-in worker calls `CreateJobObjectW`,
  `SetInformationJobObject` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`,
  `AssignProcessToJobObject` with `GetCurrentProcess`,
  `QueryInformationJobObject` for the job process list,
  `CloseHandle` at pipe end,
  and reads the read end of a named pipe through the standard library.
  It starts `git status --porcelain=v2` in a throwaway repository with a submodule,
  and starts a PowerShell child that starts a long-running PowerShell grandchild.
- The PowerShell harness creates and holds a named pipe,
  starts the stand-in worker,
  snapshots processes,
  triggers each ending,
  polls process exit times and writes logs.
- `git` runs only inside the throwaway guest repository and creates its throwaway repository,
  submodule and commits there.

### Expected reads, writes, subprocesses and network

- Reads:
  the extracted `windows-rs` workspace in the guest,
  the guest's Rust,
  pwsh,
  Git and w64devkit installations,
  the Cargo registry cache,
  the stand-in source,
  the throwaway repository and its submodule,
  and the harness scripts.
- Writes:
  the guest's `C:\val` folder (tools,
  source,
  Cargo target and cache,
  throwaway repository,
  run logs and state files),
  the guest's `USERPROFILE` and PowerShell profile folders,
  and the run scratch `keep/` folder on the host.
  Nothing wrote the repository or the main checkout.
- Subprocesses:
  `rustc`,
  `cargo`,
  `cargo-clippy`,
  `rustdoc`,
  `rustfmt`,
  the GNU linker,
  dependency build-script commands,
  the `test_windows`,
  `test_result`,
  `test_no_std` and `test_core` test binaries,
  the stand-in worker,
  `git`,
  the worker's PowerShell child and grandchild,
  the harness's PowerShell sessions and conhost children,
  and downloader commands during the fetch phase.
- Network endpoints inside the guest:
  `github.com` and `objects.githubusercontent.com` for PowerShell 7.7.1,
  w64devkit,
  Git for Windows and the `windows-rs` tag archive;
  `static.rust-lang.org` and its rustup distribution paths for rustup and toolchains;
  `static.crates.io` and `index.crates.io` for the published crate and workspace dependency resolution.
  No credentials were used and no service received a write from this run.

### Guest, boundaries and ceilings

- One local `libvirt` Windows guest made with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 winjob-val-windows-20261220-1`
  from `~/Monochromatic`,
  and destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy winjob-val-windows-20261220-1`,
  then checked gone with `list`.
  `destroy --all`,
  `update` and `remove-template` were never used.
- Guest image:
  `~/.cache/mvm/images/template-windows.qcow2`,
  SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`,
  Windows Server 2025 Standard Evaluation,
  with the template's 40 GiB disk.
- Guest size:
  2 vCPUs and 6 GiB of memory.
- Guest working folder:
  `C:\val`,
  disposable and removed with the guest.
- No real credentials,
  no host home folder mounted,
  no host repository mount,
  and no network server outside the guest.
- Host scopes:
  each non-trivial host command ran in `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
  with `CPUQuota=200%`,
  `MemoryMax=4G`,
  `TasksMax=1024`,
  `IOWeight=1` and a `RuntimeMaxSec` deadline,
  and a GNU `timeout` slightly shorter.
- Guest command deadlines:
  create and destroy bounded by the mvm guest-agent waits and host timeout;
  setup commands bounded to 30 minutes;
  each cargo build,
  test or check bounded to 30 minutes;
  each consumer-boundary run bounded to two minutes.
- Success:
  the toolchain and checks complete in the guest with recorded exit status and expected test names;
  every ending run records its started processes and their end times;
  the guest is destroyed and listed absent.
- Failure:
  every failure keeps its whole output in `keep/` under its own name and is diagnosed in this record.
- Cleanup:
  the guest is destroyed by name before the record is committed,
  the final listing is recorded,
  and no host process or systemd-run unit of this run remains.
- Stop conditions:
  an unexpected host permission error,
  an unbounded or undeclared command discovered in the tree,
  or a run that cannot be bounded.

### Amendment 1: host session daemon, private daemon and guest setup failures

- Host create attempts at 2026-12-21T01:13:41Z and 01:14:10Z failed before the guest booted:
  `virsh --connect qemu:///session start mvm-winjob-val-windows-20261220-1` reported
  `Failed to connect to '.../fs0-fs.sock': Connection refused`.
  Logs:
  `keep/mvm-create-1-failed-virtiofsd.log`,
  `keep/mvm-create-2.log`.
  The virtiofsd log kept at `keep/mvm-winjob-val-windows-20261220-1-fs0-virtiofsd.log` held
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
  Each failed create left the guest defined and shut off;
  both were destroyed by name through `mvm`
  (`keep/mvm-destroy-after-failed-create.log`,
  `keep/mvm-destroy-after-failed-create-2.log`).
- Diagnosis:
  the shared user runtime `/run/user/1000/libvirt` was served by another run's leftover `virtqemud` process,
  as recorded in the sibling finalist validation records;
  this run did not stop another run's process or the shared unit.
  Workaround:
  this run created private runtime and config directories `/run/user/1000/wjo1/r` and `/run/user/1000/wjo1/c`,
  symlinked `/run/user/1000/wjo1/r/libvirt/virtlogd-sock` to the existing
  shared `/run/user/1000/libvirt/virtlogd-sock`,
  and started `/usr/bin/virtqemud --timeout=10800` as transient user service
  `wjobj-win-virtqemud-1` in `agent-work.slice` with `CPUQuota=200%`,
  `MemoryMax=8G`,
  `TasksMax=1024`,
  `IOWeight=1` and `RuntimeMaxSec=10800`.
  Every later `mvm` command ran with `DBUS_SESSION_BUS_ADDRESS` unset,
  `XDG_RUNTIME_DIR=/run/user/1000/wjo1/r` and `XDG_CONFIG_HOME=/run/user/1000/wjo1/c`.
  The third create exited 0 at 01:15:06Z and the guest agent was ready at
  01:15:41Z (`keep/mvm-create-3-private-daemon.log`).
  The private unit was stopped after the guest was destroyed.
- Guest setup failures,
  each kept whole under its own name:
  - `keep/setup-tools-1-failed-powershell-native-stderr.log`:
    `powershell.exe` 5.1 stopped the setup script when `rustup-init.exe` wrote
    progress to standard error and `$ErrorActionPreference` was `Stop`.
    Fixed by raising only the native-command handling to `Continue` and checking `$LASTEXITCODE`.
  - `keep/setup-tools-2-failed-rustup-no-default.log`:
    the partially installed rustup had no default toolchain;
    fixed by running `rustup default stable` before adding components.
    `keep/setup-tools-3.log` then exited 0 and installed stable 1.100.1,
    clippy,
    rustfmt and the 1.85.1 toolchain.
  - `keep/build-worker-1-failed-quoting.log`:
    a one-line command through `mvm exec` lost quoting around a path variable;
    fixed by writing `build_worker.ps1` and invoking it with `-File`.
  - `keep/build-worker-2-failed-missing-libgcc-eh.log`:
    the first link failed with `ld.exe: cannot find -lgcc_eh`;
    w64devkit 2.12.1 lacked `libgcc_eh.a`.
    An empty archive was created at `C:\val\w64devkit\w64devkit\lib\gcc\x86_64-w64-mingw32\16.2.0\libgcc_eh.a`
    with the kit's `ar.exe`,
    as the earlier validation record did.
    `keep/build-worker-3.log` then built the worker in 37.93 s;
    `keep/build-worker-4.log` rebuilt it after the job-PID query fix.
    Worker executable SHA-256 `9a2e687b28508413f8e72a6ceec8b518c6e3dc18d2469bb9cc79eabc7e68d872`.
- Additional commands run after the manifest was written,
  all inside the already declared guest boundary:
  `inspect_build_scripts.ps1`,
  `rerun_test_windows.ps1`,
  `check_fmt_packages.ps1`,
  `setup_repo.ps1`,
  `diagnose_test_binaries.ps1` and `guest_leftover_check.ps1`.
- Measured download hashes inside the guest
  (`keep/guest-hashes-and-leftovers.log`):
  PowerShell zip `8f4c…a48`,
  w64devkit `4b83…333a`,
  PortableGit `61c3…f391`,
  rustup-init `3363…5def`,
  `windows-rs` archive `772c…f8c0`,
  crate `fa86…fd752`,
  matching the declared values above.

### Amendment 2: guest OS and toolchain boundary

- The guest ran as `NT AUTHORITY\SYSTEM` through the QEMU guest agent,
  without an interactive desktop session;
  the consumer boundary therefore used PowerShell 7 sessions started inside the
  guest by the driver rather than an interactive Windows Terminal.
- The named pipe returned by `System.IO.Pipes.NamedPipeServerStream` was used as the shell-held pipe;
  the worker opened its read end with `std::fs::OpenOptions::read`.
  Closing the server stream,
  exiting its PowerShell process and killing that
  process from outside each closed the pipe and the worker read returned zero.
- The worker assigned itself to the job after the process had started;
  every child was spawned after `AssignProcessToJobObject` succeeded.
  The start-to-assignment window of a child created before assignment was not exercised by this run.

## Runs and observations

All guest logs and snapshots named here are kept under `keep/` in the run scratch;
`keep/validation-evidence.zip` is the guest archive carrying `keep/guest-evidence/results`,
`keep/guest-evidence/logs` and `keep/guest-evidence/runs`.

### Build and upstream checks

- Source fetch and checksum verification (`keep/fetch-sources.log`,
  exit 0):
  tag `101` archive extracted to `C:\val\windows-rs-101`;
  `JobObjects/mod.rs` hash `be15…7f0`,
  `windows/Cargo.toml` hash `ffc4…99c`,
  root `Cargo.toml` hash `e4f7…0d22`;
  published crate checksum `fa86…fd752` checked and its `JobObjects/mod.rs` hash matched the tag source;
  `cargo fetch` locked 49 packages for the workspace and 17 for the worker.
- Worker build (`keep/build-worker-4.log`,
  exit 0):
  `cargo build --release --locked --offline` finished in 2.29 s incremental with `winjob-worker.exe` 1,283,838 bytes;
  built against crates.io `windows` `0.101.0`.
- Upstream checks (`keep/upstream-checks.log` and `keep/guest-evidence/results/checks-summary.txt`):
  - `cargo test -p test_windows` first run:
    exit 101,
    312.47 s;
    compiled `test_windows` in 5 m 11 s and failed at `arrays.rs` test `shared_size`;
    cargo stopped at that target.
    Log excerpt:
    `assertion failed: 0 != SetICMMode(dc, ICM_ON)`.
  - `cargo test -p test_windows --no-fail-fast`:
    exit 101,
    10.23 s;
    log `keep/test-windows-no-fail-fast.log`.
    Targets passed:
    `calling_convention` (1),
    `generic_guids` (3),
    `guid_helper` (1),
    `layout` (4),
    `resources` (1),
    `return_struct` (1),
    `std` (4),
    `structs` (2),
    `unions` (3),
    `winsock` (6),
    `xmllite` (2),
    `arrays` (5 passed,
    1 failed),
    `params` (6 passed,
    1 failed),
    doctest (1 passed).
    Five targets failed:
    `arrays`,
    `deprecated`,
    `link`,
    `params`,
    `win32`.
  - `cargo build -p windows --features <four job-object features>`:
    exit 0,
    13.97 s.
  - `cargo check -p windows --no-default-features`:
    exit 0,
    3.15 s.
  - `cargo clippy -p windows --all-targets --features <four>`:
    exit 0,
    13.12 s;
    one `unknown lint: clippy::try_from_instead_of_from_str` warning from the workspace lint configuration,
    ignored by `-D warnings`.
  - `cargo clippy -p test_windows --all-targets`:
    exit 0,
    95.65 s;
    same unknown-lint warning.
  - `RUSTDOCFLAGS=-Dwarnings cargo doc --no-deps -p windows`:
    exit 0,
    6.78 s.
  - `cargo fmt --all -- --check`:
    exit 1,
    1.37 s:
    `The filename or extension is too long. (os error 206)`
    while invoking the workspace-wide format check on Windows;
    log `keep/guest-evidence/logs/fmt-check.txt`.
    The upstream `fmt.yml` job runs on `ubuntu-24.04`.
  - `cargo fmt -p windows -p test_windows -- --check`:
    exit 0 (`keep/fmt-packages.log`).
  - `RUSTFLAGS="--cfg windows_slim_errors -D warnings" cargo test -p test_result`:
    exit 0,
    38.23 s.
  - `cargo check -p test_no_std`:
    exit 0,
    14.77 s.
  - `RUSTFLAGS="-D warnings --cfg windows_cast_diagnostics" cargo test -p test_core --test live_objects --test cast_diagnostics`:
    exit 0,
    23.19 s.
  - `cargo +1.85 check -p windows --features <four>`:
    exit 0,
    46.33 s;
    rustc 1.85.1,
    not 1.85.0,
    because `1.85` resolved to the latest 1.85 patch.

### Diagnoses of the failing `test_windows` targets

All five failing targets exercise APIs outside `Win32::System::JobObjects`;
none imports a job-object function.
A search of `crates/tests` found no job-object test in the upstream tag.

- `arrays.rs::shared_size`:
  `SetICMMode(dc, ICM_ON)` returned 0 in the guest's non-interactive session 0;
  the test drives GDI color-management APIs (`arrays.rs:75-105`) and does not import job objects.
- `deprecated.rs::test`:
  `KnownContactField::Email()` returned `HRESULT(0x80040154)` "Class not registered";
  the WinRT Contacts class is absent on this Server Core image;
  the source imports only `ApplicationModel::Contacts`.
- `params.rs::reserved`:
  the registry query for `HKEY_CLASSES_ROOT\.txt`'s `Content Type` returned
  `HRESULT(0x80070002)` "The system cannot find the file specified";
  the test (`params.rs:71-105`) covers reserved-parameter calls and registry lookup,
  not job objects.
- `link.rs`:
  the test executable failed to start with `0xc0000135`
  (`STATUS_DLL_NOT_FOUND`);
  `objdump -p` in `keep/diagnose-test-binaries.log` lists an import of `offreg.dll`,
  which is not present in `C:\Windows\System32` on this guest,
  because `link.rs` statically links `ORCreateHive`/`ORCloseHive` from `Wdk::System::OfflineRegistry`;
  no job-object import appears in that executable.
- `win32.rs`:
  the test executable failed to start with `0xc0000135`;
  its imports include `api-ms-win-gaming-expandedresources-l1-1-0.dll`,
  absent from the guest's System32,
  from `Win32::Gaming::HasExpandedResources`;
  no job-object import appears in that executable.
  The other missing API-set names in the import listing are normal API-set
  contract names rather than files in System32.
- Therefore these failures are environment gaps in the mvm Windows Server guest or the GNU toolchain path,
  not failures of the consumed job-object surface.
  The `windows` crate itself compiles cleanly with the four job-object features under build,
  clippy,
  doc,
  no-default-features and 1.85 checks.

### Consumer boundary: stand-in worker and harness

The stand-in worker is a small Rust program written for this run at the candidate revision,
built with the crates.io `windows` `0.101.0` package after its checksum check.
It does the candidate's job-object work:

- `CreateJobObjectW(None, PCWSTR::null())`;
- `SetInformationJobObject` with `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
- `AssignProcessToJobObject(job, GetCurrentProcess())`
  before spawning any child;
- opens the read end of a named pipe held by the PowerShell session;
- starts plain `git status --porcelain=v2` in a throwaway repository with a submodule;
- starts a PowerShell child that starts a long-running PowerShell grandchild;
- queries the job process list with `QueryInformationJobObject` using `JobObjectBasicProcessIdList`;
- blocks reading the pipe;
  when the read returns zero after pipe closure it calls `CloseHandle(job)`
  and lets kill-on-close terminate the job and itself.

The throwaway repository (`keep/setup-repo.log`) contains a committed
submodule at `sub` with 1,800 untracked files at its root.
A plain `git status --porcelain=v2` baseline in it took 0.064 s.
In every consumer run Git exited before the ending:
the worker spawned Git about 0.3 s before it wrote ready,
and the driver's process snapshot and trigger followed ready.
Thus no run observed Git or a Git child alive when the job closed;
Git's membership rests on documented child inheritance and the job query,
not on a process seen killed.
The worker,
child,
grandchild and the console-host processes they created were alive at the ending and were listed before it.

The harness is a driver PowerShell 7 process that starts a fresh PowerShell 7
session per run and one fresh job per worker.
The session creates a `NamedPipeServerStream` in `Out` direction,
starts the worker,
waits for its ready file,
then either disposes the pipe (close pipe),
exits normally,
or waits for the driver to kill its PowerShell process from outside with `Stop-Process -Force`.
The driver records the action time,
polls every tracked PID every 20 ms,
records who was alive before the action and the time each ended relative to it,
and writes the before and after process snapshots.
A process whose PID tree descends from the worker,
or whose command line carries the run id,
is in the snapshot;
the session process and driver process are excluded from the worker list.
`keep/guest-leftover-check.log` found no matching boundary process after all runs.

### Consumer boundary results

- `close-pipe-1` and `close-pipe-2` were the first runs under the initial harness version:
  worker,
  child,
  grandchild and both conhost.exe descendants all ended
  (`close-pipe-1`:
  18 ms each;
  `close-pipe-2`:
  24 ms each),
  and the PowerShell session remained alive until the driver wrote its quit file and then exited.
  The initial driver script wrongly counted that expected session as a `SURVIVED` survivor and exited 3 and 1;
  the worker tree had zero survivors in both runs.
  Logs:
  `keep/boundary-close-pipe-1.log`,
  `keep/boundary-close-pipe-2.log`.
- After the driver classification fix,
  three fresh runs per ending:

`close-pipe-3` (`keep/boundary-close-pipe-3.log`):
- worker 16 ms,
  child 16 ms,
  grandchild 16 ms,
  conhost descendant_0 16 ms,
  conhost descendant_1 44 ms;
- git pid 5484 ended before action;
- zero survivors;
- session alive until quit,
  then `SESSION_ALIVE_AFTER_QUIT=False`;
- worker log:
  `JOB_PIDS [5548, 4508, 2160, 3344]`,
  `PIPE_CLOSED result=Ok(0)`.

`close-pipe-4` (`keep/boundary-close-pipe-4.log`):
- worker,
  child,
  grandchild,
  both conhost descendants all 20 ms;
- git ended before action;
- zero survivors;
- session exited after quit;
- worker log:
  `JOB_PIDS [3576, 3680, 3052, 5604]`,
  `PIPE_CLOSED result=Ok(0)`.

`close-pipe-5` (`keep/boundary-close-pipe-5.log`):
- worker 17 ms,
  child 17 ms,
  grandchild 17 ms,
  conhost descendants 44 ms and 17 ms;
- git ended before action;
- zero survivors;
- session exited after quit;
- worker log:
  `JOB_PIDS [2264, 2428, 5052, 5904]`,
  `PIPE_CLOSED result=Ok(0)`.

`exit-session-1` (`keep/boundary-exit-session-1.log`):
- worker,
  child and grandchild 2 ms,
  conhost descendant 2 ms and 43 ms;
- git ended before action;
- zero survivors;
- session normal exit recorded;
- worker log:
  `JOB_PIDS [4876, 3724, 3952, 5140]`,
  `PIPE_CLOSED result=Ok(0)`.

`exit-session-2` (`keep/boundary-exit-session-2.log`):
- worker,
  child,
  grandchild and conhost descendant 1 ms,
  conhost descendant 26 ms;
- git ended before action;
- zero survivors;
- session normal exit;
- worker log:
  `JOB_PIDS [4704, 2092, 4640, 3852]`,
  `PIPE_CLOSED result=Ok(0)`.

`exit-session-3` (`keep/boundary-exit-session-3.log`):
- worker,
  child and grandchild 2 ms,
  conhost descendants 2 ms and 44 ms;
- git ended before action;
- zero survivors;
- session normal exit;
- worker log:
  `JOB_PIDS [4676, 3088, 1976, 1832]`,
  `PIPE_CLOSED result=Ok(0)`.

`kill-session-1` (`keep/boundary-kill-session-1.log`):
- worker,
  child,
  grandchild and conhost descendant 18 ms,
  other conhost 54 ms;
- git ended before action;
- zero survivors;
- kill action recorded 1797817138775 to 1797817138779 ms;
- worker log:
  `JOB_PIDS [2804, 4932, 2452, 1808]`,
  `PIPE_CLOSED result=Ok(0)`.

`kill-session-2` (`keep/boundary-kill-session-2.log`):
- worker,
  child,
  grandchild and conhost descendants 17 ms and 56 ms;
- git ended before action;
- zero survivors;
- kill action recorded 1797817141030 to 1797817141036 ms;
- worker log:
  `JOB_PIDS [4012, 5104, 5392, 4384]`,
  `PIPE_CLOSED result=Ok(0)`.

`kill-session-3` (`keep/boundary-kill-session-3.log`):
- worker,
  child,
  grandchild and both conhost descendants all 32 ms;
- git ended before action;
- zero survivors;
- kill action recorded 1797817143557 to 1797817143562 ms;
- worker log:
  `JOB_PIDS [3920, 2360, 5884, 4524]`,
  `PIPE_CLOSED result=Ok(0)`.

For every run the worker log shows,
in order,
`START`,
`CREATE_JOB ok`,
`SET_KILL_ON_CLOSE ok`,
`ASSIGN_SELF ok`,
`PIPE_CONNECTED ok`,
`SPAWN_GIT`,
`SPAWN_CHILD`,
`GRANDCHILD_PID`,
`JOB_PIDS`,
`READY`,
and after the ending `PIPE_CLOSED result=Ok(0)`.
There is no `CLOSE_JOB` line because `CloseHandle` on the last job handle
terminates the worker itself under kill-on-close.
Every final run's `snapshots/processes-after-ending.txt` is empty (0 bytes).
The before snapshot in each final run contains five entries:
the worker,
the Git PID (already absent at action),
the child,
the grandchild and one or (in runs with two console hosts) two `conhost.exe` children.
The process listings and per-run files are in `keep/guest-evidence/runs/<run-id>/`.

### Process survivors and failures

- Processes that outlived an ending:
  no worker-tree process outlived any ending in any run.
  The longest lived worker-tree process was a `conhost.exe` at 56 ms.
  The PowerShell session outlived pipe closure until the driver wrote the quit file,
  as designed,
  and then exited;
  the session was listed separately from the worker tree.
- The only non-environment failure was the initial harness classification bug in `close-pipe-1` and `close-pipe-2`,
  which counted the still-interactive session as a survivor;
  the raw measurements showed the worker tree fully ended and the driver was fixed.
- Host failures:
  two failed guest creates from the shared virtqemud's uid-map failure,
  both guest remnants destroyed;
  the shared unit was not touched;
  the private virtqemud was used and later stopped.
- Guest setup and build failures:
  PowerShell 5.1 native-stderr termination,
  missing rustup default toolchain,
  mvm exec quoting loss,
  and missing `libgcc_eh.a` in w64devkit;
  all diagnosed with logs and fixed inside the guest.
- Upstream failures:
  five `test_windows` targets and workspace-wide `cargo fmt` failed for the diagnosed guest-environment reasons above;
  the consumed `windows` job-object feature build and the consumer boundary passed.

### Cleanup

- Guest destroy:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy winjob-val-windows-20261220-1`
  printed `VM winjob-val-windows-20261220-1 destroyed` and exited 0
  (`keep/mvm-destroy-1.log`);
  the private-daemon `mvm ... list` printed `no VMs found`
  (`keep/mvm-list-after-destroy.log`);
  no `winjob-val-windows-20261220-1` folder remains under the vms directory.
- Host processes and units:
  the private `wjobj-win-virtqemud-1` user service was stopped with
  `systemctl --user stop --no-ask-password wjobj-win-virtqemud-1.service`
  and its `virtqemud` PID 3797406 exited;
  no `winjob` QEMU process,
  `winjob-worker` process or run scope remains.
- Leftover runtime directory:
  `/run/user/1000/wjo1` (private runtime/config) remains;
  it was created outside the scratch folder and the run's deletion rule keeps deletions inside the scratch folder.
- Scratch:
  the evidence needed by this record is under `keep/`;
  the rest of the scratch folder and the clone expire under the scratch rule.

## Evidence limits

- The guest had no MSVC Build Tools;
  upstream CI's Windows x64 jobs use `x86_64-pc-windows-msvc`,
  while this run built with `x86_64-pc-windows-gnu` and w64devkit.
  The job-object feature build,
  clippy and consumer tests did not depend on MSVC.
- Whole-workspace tests,
  clippy,
  Composition,
  Reactor,
  interop,
  WebView,
  Miri,
  binding generation and publish dry-run were not run;
  each omission and its reason is listed in the manifest.
- Workspace-wide rustfmt failed on the Windows path-length limit;
  package-scoped rustfmt of the consumed crates passed instead.
- Git exited before every ending,
  so the run did not observe a live Git process
  or a Git child being terminated by job closure;
  it observed the child and grandchild,
  which the task names,
  and the job process list at ready did not include Git because it had exited.
- The consumer boundary used a `NamedPipeServerStream` rather than an anonymous
  inherited pipe and used PowerShell sessions launched by a driver rather than an interactive terminal;
  the accepted design does not fix the pipe implementation and no terminal was claimed.
- The worker assigned itself to the job after process creation;
  a child created before that assignment was not exercised.
- No second-vendor or second-agent review ran;
  this record is unapproved and non-final.
- No scoring,
  sensitivity,
  ranking or recommendation is made here;
  scoring waits on equal-depth validation of every finalist and the project's later steps.
