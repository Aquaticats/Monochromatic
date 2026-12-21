# Finalist validation: `adk-sandbox` 3.0.0 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Execution manifest

Written 2026-12-20T21:38:56-05:00 before any guest or candidate command ran.
The manifest states every command,
write,
subprocess,
network endpoint and native boundary this run expects to reach.
Amendments after execution are recorded under `Amendments to the manifest`.

### Candidate and source pin

- Candidate:
  `adk-sandbox` `3.0.0`,
  a Rust library crate in the ADK-Rust workspace,
  source repository `https://github.com/zavora-ai/adk-rust`,
  tag `v3.0.0`,
  commit `e0a25a476ece00df131e3cd40362f66fa64ed06b`,
  commit date 2026-12-01T00:54:44+03:00,
  subject `test(agent): drain replayed events before the file-watch read check (#1579)`.
- crates.io release:
  `adk-sandbox` `3.0.0`,
  published 2026-11-30T23:22:32Z,
  licence `Apache-2.0`,
  archive SHA-256 `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`,
  from `https://crates.io/api/v1/crates/adk-sandbox/3.0.0/download`.
  The archive's `.cargo_vcs_info.json` names git sha1 `e0a25a476ece00df131e3cd40362f66fa64ed06b`,
  the same commit as tag `v3.0.0`.
- Host source clone for inspection and transfer:
  `https://github.com/zavora-ai/adk-rust`,
  cloned with `gh repo clone ... -- --depth 1 --branch v3.0.0` into the run scratch folder `src-inspect/adk-rust-300`.
- Source checksums measured on the host clone at tag `v3.0.0`:
  - `adk-sandbox/Cargo.toml`:
    `2a84e4232ce794c3a69981cf41d177b0cf096d8467265251c1509cb198dbe0fd`;
  - `adk-sandbox/src/process_tree.rs`:
    `4031ca2e0621edcb10e2a18f1c499508c504cb58d46a777a2395f3d9bcad4feb`;
  - `adk-sandbox/src/lib.rs`:
    `e5b907c185315c728e650b4a83f44a48784bbd14ed8d78bdc5a6edebc5695546`;
  - `adk-sandbox/src/process.rs`:
    `25181afe81d9cad5e68144aec4b9aac4f5808b73332ad295be3f08daae625671`;
  - `adk-sandbox/src/sandbox/windows.rs`:
    `549bd418454c14ed03e83a9dc40ac206276e9f212ca964900e8ff48e12e43e3c`;
  - `adk-sandbox/tests/process_tree_tests.rs`:
    `44fc7f55aa726a699c11df50337f0b217a3e89d2cd1bc03d4c0e7f7d96c965b3`;
  - `adk-sandbox/tests/windows_enforcer_tests.rs`:
    `d3256cb9d3f305dc8dc060450c9af17ace136982c45e74f2188110c93feb1d87`;
  - root `Cargo.toml`:
    `b4fe07dce1534481c9dd0f4e1b20d6b7883dbfe829766e0c91fde72b9fda89e8`;
  - root `Cargo.lock`:
    `e71af7acf2fb2442d1c948d060b7bdb0e2eeefc6758c0bcae0611aae1ca36169`;
  - `LICENSE`:
    `75c91d4587134adaa466af42d736b92aaae1ad52dcb1ddd6dd14fe79a8516c5f`;
  - `.github/workflows/ci.yml`:
    `cde63a662cdfc438700c3c7da630705a6a6f5e5c88423a591c4c91c5c3368ac8`;
  - `.github/workflows/ci-merge.yml`:
    `92d84ebac43007f6e64fea05409d73c946c6e154d4ea9387db96b2e0b83b2917`.
- Source archive transferred into the guest:
  `git archive --format=tar.gz HEAD` of the tag clone,
  SHA-256 `b9974868316e1ee9fc4c4af4b0ba84f22933c3b287690b5828cef783e891a43d`,
  extracted under `C:\validate\adk-rust`.
  The guest rechecks the named source file hashes before any build or test.

### Files inspected to establish the command tree

- Root `Cargo.toml` and `Cargo.lock`:
  workspace members,
  package version `3.0.0`,
  Rust version `1.95`,
  target dependencies and resolved versions.
- `adk-sandbox/Cargo.toml`:
  default feature `process`,
  `process-tree = ["dep:windows-sys"]`,
  `sandbox-windows = ["process-tree"]`,
  optional dependencies off the `process-tree` path,
  dev-dependencies `proptest`,
  `wiremock`,
  `tonic`,
  `tonic-prost`,
  `prost` and `tokio`,
  no `build.rs` in `adk-sandbox` or `adk-core`.
- `adk-sandbox/src/lib.rs`:
  feature-gated module exports,
  `process_tree` compiled only under `all(windows, feature = "process-tree")`.
- `adk-sandbox/src/process_tree.rs`:
  `JobObject::new`,
  `kill_on_close`,
  `assign`,
  `contain_suspended`,
  `terminate`,
  `terminate_and_wait`,
  `terminate_and_wait_async`,
  `active_processes`,
  `process_ids`,
  and `Drop` through `OwnedHandle`.
- `adk-sandbox/src/process.rs`:
  `ProcessBackend` and `ProcessConfig` used by default-feature tests.
- `adk-sandbox/src/sandbox/windows.rs`:
  `WindowsEnforcer` restricted-token path,
  its job use,
  ACL grants and spawned broker.
- `adk-sandbox/tests/process_tree_tests.rs`,
  `adk-sandbox/tests/windows_enforcer_tests.rs`,
  `adk-sandbox/tests/output_cap_tests.rs`,
  `adk-sandbox/tests/process_enforcement_tests.rs`,
  `adk-sandbox/tests/process_integration.rs`,
  `adk-sandbox/tests/process_group_tests.rs`,
  `adk-sandbox/tests/sandboxed_command_tests.rs`,
  `adk-sandbox/tests/nested_read_only_conformance_tests.rs`,
  `adk-sandbox/tests/property_tests.rs` and the other test files' `cfg` gates.
- `.cargo/config.toml`:
  Windows target sets `linker = "rust-lld"` and leaves other Linux sections unused here.
- `.config/nextest.toml`:
  `profile.ci` retries and slow timeouts used by the merge tier.
- `.github/actions/setup-rust/action.yml`:
  CI installs toolchain `1.95.0` and selected components.
- Every file in `.github/workflows/`:
  `ci.yml` (fmt,
  scope,
  clippy,
  test,
  feature-coverage,
  docs,
  macos,
  windows and other jobs),
  `ci-merge.yml` (cross-platform Windows/macOS full nextest),
  `ci-nightly.yml`,
  `sandbox-linux.yml`,
  `sandbox-docker.yml`,
  `kernel-service.yml`,
  `desktop.yml`,
  `semver.yml`,
  `docs-rs.yml`,
  `release-dry-run.yml`,
  `model-catalog-freshness.yml`,
  `codeql.yml`.
- A search for build scripts found none under `adk-sandbox` or `adk-core`;
  a search for `.ps1`,
  `.sh`,
  `.exe` and `.dll` under `adk-sandbox` found none.
  Generated Rust under `adk-sandbox/src/workspace/remote/modal/proto/` is not compiled under `process-tree`.

### Exact top-level commands planned

Host commands,
from `/home/user/Monochromatic` through `./node_modules/.bin/launcher exec -- mvm --backend libvirt <verb>`:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/adk-sandbox.md
systemd-run --user --unit=mvm-libvirt-session --collect --expand-environment=no \
  --slice=agent-work.slice --property=TasksMax=1024 --property=MemoryMax=47364M \
  --property=CPUQuota=200% --property=RuntimeMaxSec=21600 \
  --property=OOMPolicy=continue --property=ExitType=cgroup \
  /usr/bin/virtqemud --timeout=120
./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows \
  --vcpus 2 --memory 6 validate-windows-job-object-adk-sandbox-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt push \
  validate-windows-job-object-adk-sandbox-1 <host file> <name>
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-adk-sandbox-1 -- '<guest command>'
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy \
  validate-windows-job-object-adk-sandbox-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt list \
  --prefix validate-windows-job-object-adk-sandbox
```

The daemon command above is a planned start of the shared managed service in the
initial user namespace because the current `mvm` requires the listener in that
unit and this run's guard refuses `mvm`'s internal `systemd-run` call that lacks `TasksMax`,
`CPUQuota` and `RuntimeMaxSec`.
The unit is left to its own 120-second idle exit after the guest is destroyed,
never stopped by this run.

Guest setup commands,
each run as `powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\<script>`:

- `setup-base.ps1`:
  creates `C:\validate`,
  copies the stand-in,
  session,
  controller and scripts from `Z:\`,
  downloads `PowerShell-7.7.1-win-x64.zip` from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  verifies SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  extracts to `C:\pwsh`,
  and prints its version.
- `setup-git.ps1`:
  downloads `PortableGit-2.56.1.2-64-bit.7z.exe` from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/PortableGit-2.56.1.2-64-bit.7z.exe`,
  verifies SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`,
  extracts it to `C:\Program Files\Git`,
  and prints `git version`.
- `setup-rust.ps1`:
  downloads `rustup-init.exe` and its `.sha256` from
  `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/`,
  verifies SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  installs toolchain `1.95.0` with `--profile minimal`,
  and adds components `clippy` and `rustfmt`.
- `setup-buildtools.ps1`:
  downloads `https://aka.ms/vs/17/release/vs_BuildTools.exe` and `https://aka.ms/vs/17/release/vc_redist.x64.exe`,
  verifies the bootstrapper SHA-256 `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`,
  installs the `Microsoft.VisualStudio.Workload.VCTools` workload and the VC redistributable,
  and locates `link.exe` under MSVC.
- `setup-source.ps1`:
  extracts the transferred tag archive into `C:\validate\adk-rust`,
  checks the source hashes named under `Candidate and source pin`,
  and prints `git rev-parse` equivalent commit information from the archive.
- `setup-repo.ps1`:
  creates a throwaway repository with a dirty submodule and modified files for `git status --porcelain=v2`,
  as the earlier validations did.
- `setup-standin.ps1`:
  downloads `adk-sandbox` `3.0.0` crate archive inside the guest,
  verifies SHA-256 `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`,
  and writes the stand-in manifest depending on `adk-sandbox = "=3.0.0"` with
  `default-features = false, features = ["process-tree"]`.

Guest upstream checks,
run in `C:\validate\adk-rust` with toolchain `1.95.0` and `--target x86_64-pc-windows-msvc`:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/adk-sandbox.md
cargo build -p adk-sandbox --features process-tree
cargo test -p adk-sandbox --test output_cap_tests
cargo test -p adk-sandbox --test process_enforcement_tests a_working_program_still_runs -- --exact
cargo test -p adk-sandbox --features sandbox-windows --lib sandbox::windows
cargo test -p adk-sandbox --features sandbox-windows --test windows_enforcer_tests
cargo test -p adk-sandbox --features process-tree --test process_tree_tests
cargo test -p adk-sandbox --features process-tree --all-targets
cargo clippy -p adk-sandbox --features process-tree --all-targets -- -D warnings
cargo fmt -p adk-sandbox -- --check
cargo tree -p adk-sandbox --features process-tree --edges normal
```

Guest consumer-boundary commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/adk-sandbox.md
cargo build --release
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 \
  -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 \
  -WorkerExe C:\validate\standin\target\release\adk-job-standin.exe \
  -Repo C:\validate\repo -RunsRoot C:\validate\final-close \
  -OutRoot C:\validate\logs\final-close -Modes close -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 \
  -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 \
  -WorkerExe C:\validate\standin\target\release\adk-job-standin.exe \
  -Repo C:\validate\repo -RunsRoot C:\validate\final-exit \
  -OutRoot C:\validate\logs\final-exit -Modes exit -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 \
  -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 \
  -WorkerExe C:\validate\standin\target\release\adk-job-standin.exe \
  -Repo C:\validate\repo -RunsRoot C:\validate\final-kill \
  -OutRoot C:\validate\logs\final-kill -Modes kill -Runs 4
```

### Commands the tree can reach

- Cargo invokes `rustc`,
  `cargo-clippy`,
  `rustfmt` and the workspace-configured Windows linker `rust-lld`,
  plus proc-macro helper programs built from crates.io
  dependencies and the Windows SDK libraries supplied by Build Tools.
  No `build.rs` exists in `adk-sandbox` or `adk-core`.
- The `adk-sandbox` unit and integration tests call Win32 job,
  thread,
  process and ACL APIs,
  and spawn `cmd.exe`,
  `ping.exe`,
  `conhost.exe`,
  `icacls.exe` and,
  where Git is installed at `C:\Program Files\Git`,
  `bash.exe`,
  `sh.exe` and `sleep.exe`.
  `output_cap_tests` spawns the test executable itself through a command shell.
  `process_enforcement_tests` spawns `rustc` through `ProcessBackend`.
- The stand-in worker is a Rust binary written for this run,
  depending on published `adk-sandbox` `3.0.0` with `process-tree`.
  It creates the job with `JobObject::new`,
  obtains its own pseudo-handle with a direct Win32 `GetCurrentProcess` call,
  assigns itself with `JobObject::assign(BorrowedHandle)` before starting any child,
  opens the named pipe read end,
  starts plain `git status --porcelain=v2` in the throwaway repository,
  starts a child copy
  which starts a grandchild copy,
  and exits on pipe end of file.
- The PowerShell harness creates and holds the named pipe server stream,
  starts the stand-in worker with .NET `Process`,
  lists processes with Win32 Toolhelp32 snapshots,
  triggers close,
  normal exit or outside kill,
  and polls process exit with `OpenProcess` and `WaitForSingleObject`.
- `git status --porcelain=v2` runs in the throwaway repository with a dirty submodule,
  and its own child `git.exe` processes may appear in snapshots.
- Guest network endpoints:
  `github.com`,
  `release-assets.githubusercontent.com` and `objects.githubusercontent.com` for PowerShell and PortableGit;
  `static.rust-lang.org` for rustup;
  `aka.ms` and `download.visualstudio.microsoft.com` for Build Tools and VC redistributable;
  `index.crates.io` and `static.crates.io` for `adk-sandbox` `3.0.0` and its dependencies.
  No credentials are sent.

### Expected reads, writes, subprocesses and network

- Reads:
  the extracted candidate workspace at `C:\validate\adk-rust`,
  the guest toolchains,
  the stand-in source and crate cache,
  and the throwaway repository.
- Writes:
  Cargo target folders under `C:\validate\adk-rust\target` and `C:\validate\standin\target`;
  guest toolchain folders under `C:\Users\Administrator`;
  guest temporary directories under `C:\validate`;
  the throwaway repository;
  controller run folders under `C:\validate\final-close`,
  `C:\validate\final-exit` and `C:\validate\final-kill`;
  and logs under `C:\validate\logs`.
- Subprocesses:
  setup installers,
  `rustc`,
  `rust-lld`,
  `cargo-clippy`,
  `rustfmt`,
  test binaries,
  `cmd.exe`,
  `ping.exe`,
  `icacls.exe`,
  `bash.exe`,
  `sh.exe`,
  `conhost.exe`,
  the stand-in worker,
  its child and grandchild,
  `git.exe` and its child,
  the PowerShell sessions and their `conhost.exe`,
  and the controller's `pwsh.exe`.
- The host guest is 2 vCPUs,
  6 GiB memory and 40 GiB disk from the cached `template-windows.qcow2` with SHA-256
  `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`,
  and the guest reports Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0.

### Isolation, ceilings and policy

- One local `libvirt` Windows guest through `mvm`,
  named `validate-windows-job-object-adk-sandbox-1`,
  destroyed by name before this record is committed.
- Host command ceilings:
  each `systemd-run --user` scope in `agent-work.slice` carries explicit `TasksMax`,
  `MemoryMax`,
  `CPUQuota`,
  `IOWeight=1` and `RuntimeMaxSec`;
  the managed daemon unit carries `TasksMax=1024`,
  `MemoryMax=47364M`,
  `CPUQuota=200%`,
  `RuntimeMaxSec=21600`,
  `OOMPolicy=continue`,
  `ExitType=cgroup`.
- Guest command ceilings:
  each guest command is bounded by its host scope's `RuntimeMaxSec`,
  setup batches at most 2700 s,
  upstream checks at most 3600 s,
  consumer controller at most 600 s,
  and each process wait in the harness 10 s.
- Credential,
  environment and mount policy:
  no host credentials,
  no host home-directory mount,
  no repository mount into the guest,
  no GitHub or other service mutation;
  files move only through the guest shared folder `Z:\`.
- The default `mvm` shared runtime and the guest's shared folder are the only
  host paths outside the run scratch this run expects to write through `mvm`;
  scratch and kept evidence are under `${HOME}/temp/agent/validate-windows-job-object-adk-sandbox-1-scratch`.

### Success, failure, cleanup and stop conditions

- Success:
  every setup command exits 0,
  the candidate source and crate hashes match,
  every relevant upstream check exits 0 or a failure is diagnosed as outside the claimed surface,
  and each consumer-boundary run records every process the run started and
  whether any survived.
- Failure:
  any failure keeps its whole output under `keep/evidence/` under a name of its own and is diagnosed in this record.
- Cleanup:
  the guest is destroyed by name,
  `mvm --backend libvirt list --prefix validate-windows-job-object-adk-sandbox` shows none of this run's guests,
  and no host process or unit started by this run is left,
  except a managed `mvm-libvirt-session.service` left to its own idle exit and any guest of another session inside it.
- Stop conditions:
  an unexpected host permission error,
  an undeclared reachable command or network endpoint,
  a run that cannot be bounded,
  or a process that outlives an ending.

### Amendments to the manifest

- Amendment 1,
  2026-12-20T21:40:00-05:00:
  the planned start of `mvm-libvirt-session.service` was refused with
  `Failed to start transient service unit: Unit mvm-libvirt-session.service was already loaded or has a fragment file.`
  The unit was already active,
  started at 2026-12-20T21:35:10-05:00 by another session's run,
  with `MainPID=3059752`,
  `ControlGroup=/user.slice/user-1000.slice/user@1000.service/agent.slice/mvm-libvirt-session.service`,
  `MemoryMax=10737418240` (10 GiB),
  `TasksMax=2048`,
  `CPUQuotaPerSecUSec=3s` (200 percent),
  `RuntimeMaxUSec=4h`,
  `OOMPolicy=continue` and `ExitType=cgroup`.
  Its `/proc/3059752/uid_map` is `0 0 4294967295`,
  the host's initial user namespace,
  so the `virtiofsd` mapping failure recorded in the troubleshooting document does not apply to this daemon.
  This run did not stop,
  restart or alter the shared unit,
  and every `mvm` call used it for checks and launches
  (`mvm-libvirt-session.service` answered as the managed listener).
  The planned private-daemon alternative was not used because the current
  `mvm` refuses a new launch through a listener outside the managed unit.
- Amendment 2,
  2026-12-20T21:47:00-05:00:
  the first `create` of `validate-windows-job-object-adk-sandbox-1` exited 1
  after 406 s with `mvm: guest agent on validate-windows-job-object-adk-sandbox-1 did not respond within 300s`.
  Its stdout and stderr are kept as `keep/evidence/failures/mvm-create-1-stdout.log` and
  `keep/evidence/failures/mvm-create-1-stderr.log`.
  The machine was left defined and running with its folder at
  `/home/user/.local/share/mvm/vms/validate-windows-job-object-adk-sandbox-1`;
  its `qemu-system-x86_64` and `virtiofsd` were alive,
  its disk was growing,
  and it was kept for the remaining setup instead of creating a second guest.
  Measured host state at 21:47:
  seven Windows guests of this round and their helper processes were booting
  at once on 2 host CPUs inside the shared unit's 10 GiB memory cap;
  `virsh -c qemu:///session list --all` took 22.4 s,
  above `mvm`'s 10 s daemon probe deadline,
  so `mvm exec`,
  `mvm list` and `mvm destroy` intermittently failed with the guard's refusal of `mvm`'s internal `systemd-run` call.
  The guest was reached and destroyed through `mvm` only,
  never through a bare `virsh` after this diagnosis.
- Amendment 3,
  2026-12-20T22:27:00-05:00:
  after the adk-sandbox suite and consumer boundary,
  one post-primary Check of an upstream consumer crate was added:
  `cargo test -p adk-tool --features mcp --test mcp_manager_status_tests --target x86_64-pc-windows-msvc`
  in `C:\validate\adk-rust`,
  to exercise `adk-tool`'s own Windows job-object consumer tests
  (CI `.github/workflows/ci.yml:785`).
  It reads and writes the same workspace `target` folder,
  downloads additional crates.io dependencies of `adk-tool` from `index.crates.io` and `static.crates.io`,
  runs `rustc` and `link.exe`,
  and starts the test binary's stdio MCP server child processes with `ping` descendants.
  It adds no host path or credential.

## Report metadata

- Candidate:
  `adk-sandbox` `3.0.0`,
  source repository [`zavora-ai/adk-rust`](https://github.com/zavora-ai/adk-rust),
  tag `v3.0.0`,
  commit `e0a25a476ece00df131e3cd40362f66fa64ed06b`,
  crates.io checksum `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`.
- Claim and decision relevance:
  a Rust worker can make a kill-on-close Windows job object through `adk_sandbox::process_tree::JobObject`,
  assign its own process to it before starting children,
  and end the worker and every descendant when the prompt's pipe closes
  or the PowerShell host exits or is killed,
  which decides hard constraints H1 to H5 and criteria C1 to C7 in the parent vet report.
- Base component:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the async-prompt PowerShell hook and worker;
  native and generated-code boundary for Win32 FFI and generated bindings;
  multi-platform claim for Linux and Windows x64.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Owner constraint applied:
  the worker creates the job and assigns itself before starting children
  ([`owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`](../../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `The worker holds its own job object on Windows`).
- Primary URLs and access date:
  <https://github.com/zavora-ai/adk-rust/tree/v3.0.0/adk-sandbox>,
  <https://crates.io/crates/adk-sandbox/3.0.0>,
  accessed 2026-12-20 and 2026-12-21.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  the vet report,
  the targeted evidence,
  the design,
  the owner answer,
  and the libvirt troubleshooting record;
  cloned tag `v3.0.0` and read the candidate manifest,
  `src/process_tree.rs`,
  `src/lib.rs`,
  `src/sandbox/windows.rs`,
  the tests,
  the workflows and the Rust setup action;
  wrote the execution manifest before running candidate code;
  created one Windows guest through `mvm` and destroyed it by name;
  verified the source and published crate checksums inside the guest;
  installed PowerShell 7.7.1,
  Git for Windows 2.56.1,
  Rust 1.95.0 and the MSVC Build Tools;
  built and checked the candidate for Windows x64;
  built a stand-in worker using the published `adk-sandbox` `3.0.0` crate;
  ran pipe close,
  normal PowerShell exit and external PowerShell kill in fresh sessions;
  recorded every failure and its diagnosis.
- What is open:
  scoring and recommendation,
  which this record does not do;
  a real interactive prompt cycle with Enter,
  multiline,
  empty Enter and Ctrl+C;
  Windows releases other than Windows Server 2025 x64;
  the omitted upstream workspace suites listed below;
  the changed behaviour of `adk-core` and `tokio` as transitive dependencies
  when the worker uses the crate;
  a second review.
- Who wrote and checked:
  this Pi run `validate-windows-job-object-adk-sandbox-1` wrote and checked this record;
  no second agent or reviewer checked it.
- Started:
  2026-12-20T21:31:00-05:00.
- Last updated:
  2026-12-20T22:36:00-05:00.

## Source provenance and behaviour

- Source clone at tag `v3.0.0`,
  commit `e0a25a476ece00df131e3cd40362f66fa64ed06b`,
  and every source checksum under `Candidate and source pin` were rechecked
  inside the guest after extracting the transferred archive:
  `archive_sha256=b9974868316e1ee9fc4c4af4b0ba84f22933c3b287690b5828cef783e891a43d`,
  and every `file_sha256=` line matched
  (`keep/evidence/setup-source-2.log`).
  The first extraction attempt failed hashing the 159 MiB archive directly on the `Z:\` virtiofs mount with
  `Get-FileHash : The file 'Z:\adk-rust-v3.0.0.tar.gz' cannot be read: Error performing inpage operation`;
  copying the archive to `C:\validate\downloads` first fixed it
  (`keep/evidence/setup-source.log` is the failed attempt,
  `keep/evidence/setup-source-2.log` the successful one).
- Published crate archive `adk-sandbox-3.0.0.crate`,
  SHA-256 `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`,
  was downloaded inside the guest and checked with `sha256sum` equivalent
  (`crate_sha256=` in `keep/evidence/setup-standin.log`);
  its `src/process_tree.rs` has SHA-256 `4031ca2e0621edcb10e2a18f1c499508c504cb58d46a777a2395f3d9bcad4feb`,
  identical to the tag source,
  and its `.cargo_vcs_info.json` records git sha1 `e0a25a476ece00df131e3cd40362f66fa64ed06b`.
- The workspace manifest declares `version = "3.0.0"`,
  `edition = "2024"`,
  `rust-version = "1.95"` and `license = "Apache-2.0"`
  (`Cargo.toml:141-146`).
  `adk-sandbox/Cargo.toml:1-13` declares the package and excludes `tests/` from the published crate.
  `process-tree = ["dep:windows-sys"]` (`adk-sandbox/Cargo.toml:95`);
  the module is compiled only under `all(windows, feature = "process-tree")`
  (`adk-sandbox/src/lib.rs:79-84`).
- Job creation and default kill-on-close (`adk-sandbox/src/process_tree.rs:130-140`):

```rust
// adk-sandbox/src/process_tree.rs:130-140, tag v3.0.0
pub fn new() -> io::Result<Self> {
    let handle = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    let job = Self { handle, companions: Companions::default() };
    job.kill_on_close(true)?;
    Ok(job)
}
```

- Assignment (`adk-sandbox/src/process_tree.rs:174-182`) takes any borrowed process handle:

```rust
// adk-sandbox/src/process_tree.rs:174-182, tag v3.0.0
pub fn assign(&self, process: BorrowedHandle<'_>) -> io::Result<()> {
    if unsafe { AssignProcessToJobObject(self.handle.as_raw_handle(), process.as_raw_handle()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
```

- `kill_on_close(true)` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
  (`adk-sandbox/src/process_tree.rs:366-382`);
  `terminate` calls `TerminateJobObject` (`:216-222`);
  the handle is an `OwnedHandle` closed on drop (`:90`,
  `:137`);
  `contain_suspended` creates a process-suspended containment path for children
  (`:154-166`).
  No breakaway flag is set in the crate.
  The crate provides no `GetCurrentProcess` helper and no `assign_current_process`;
  the stand-in obtains its pseudo-handle with its own Win32 declaration,
  wraps it in `std::os::windows::io::BorrowedHandle`,
  and passes it to the public `assign`.
- Upstream Windows process-tree tests (`adk-sandbox/tests/process_tree_tests.rs:100-209`)
  create `cmd.exe` suspended with `CREATE_SUSPENDED`,
  call `JobObject::contain_suspended`,
  let it start background `ping` processes,
  and assert on `terminate`,
  closing the job,
  released jobs and `terminate_and_wait`.
  None assigns the current process or exercises the worker-self-assignment path.
- No build script exists under `adk-sandbox` or `adk-core`;
  no `.ps1`,
  `.sh`,
  `.exe` or `.dll` is present under `adk-sandbox`;
  the only generated Rust under the crate is the unused optional Modal protobuf backend.

## Upstream build and CI validation

### Guest and tool setup

- Guest identity read inside the guest (`keep/evidence/setup-base.log`):
  `Microsoft Windows Server 2025 Standard Evaluation`,
  Windows NT `10.0.26100.0`,
  64-bit,
  2 logical processors,
  6,290,912 KB visible memory,
  and with `C:` free space about 36 GiB before setup.
  Guest user read by `whoami` inside the guest was `nt authority\system`.
- PowerShell `7.7.1` from the release zip,
  SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  checked and extracted to `C:\pwsh` (`keep/evidence/setup-base.log`).
- Git `2.56.1.windows.2` from the PortableGit `7z.exe`,
  SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`,
  extracted to `C:\Program Files\Git` so the suite's `C:\Program Files\Git\usr\bin\bash.exe`
  check runs instead of skipping (`keep/evidence/setup-git.log`).
- Rust `1.95.0` (`rustc 1.95.0 (59807616e 2026-04-14)`) with `clippy` and `rustfmt` from rustup,
  SHA-256 of `rustup-init.exe` checked against the publisher's `.sha256`
  (`keep/evidence/setup-rust.log`).
- Visual Studio Build Tools `VCTools` workload and VC redistributable,
  bootstrapper SHA-256 `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`,
  installed at `C:\BuildTools`,
  MSVC `14.44.35207`,
  Windows SDK `10.0.26100.0`,
  `link.exe` at `C:\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe`
  (`keep/evidence/setup-buildtools.log`).
  The Build Tools install ran 438 s with exit 0.
- Candidate archive extracted to `C:\validate\adk-rust`;
  the archive SHA-256 and all twelve source file SHA-256 values matched
  (`keep/evidence/setup-source-2.log`).
- Throwaway repository created with a submodule and 3,000 modified files:
  `repo_status_lines=3000`,
  submodule commit `e57b95ffff54c074fecc92ee2044957d791943db`
  (`keep/evidence/setup-repo.log`).
- Published crate downloaded inside the guest,
  SHA-256 `7c626c85958b901b47b3e7cc35a46dd4b88db036b7b2aca7e348f0141a56627b`,
  `src/process_tree.rs` SHA-256 `4031ca2e0621edcb10e2a18f1c499508c504cb58d46a777a2395f3d9bcad4feb`,
  `.cargo_vcs_info.json` git sha1 `e0a25a476ece00df131e3cd40362f66fa64ed06b`
  (`keep/evidence/setup-standin.log`).
- All setup and test commands ran inside the guest through `mvm exec` from `/home/user/Monochromatic`,
  each under a transient `systemd-run --user --scope` in `agent-work.slice` with `TasksMax`,
  `MemoryMax`,
  `CPUQuota`,
  `IOWeight=1` and `RuntimeMaxSec`.
- Host guest creation,
  pushes,
  execs and destroy ran as `./node_modules/.bin/launcher exec -- mvm --backend libvirt <verb>`
  with the shared managed daemon active.

### Upstream checks run

All commands ran in `C:\validate\adk-rust` on Windows x64 MSVC with Rust `1.95.0`.
Elapsed times and exit codes come from `keep/evidence/upstream-summary.txt`
and `keep/evidence/upstream-summary2.txt`;
raw logs are under `keep/evidence/upstream-logs/`,
the decoded copies are named `keep/evidence/test-output-cap.txt`,
`keep/evidence/test-process-enforcement-one.txt`,
`keep/evidence/test-process-tree.txt`,
`keep/evidence/test-sandbox-windows-lib.txt`,
`keep/evidence/test-windows-enforcer.txt` and `keep/evidence/test-all-targets-process-tree-first-attempt.txt`,
and the final guest log archive is `keep/evidence/guest-final-logs.zip`.

- `cargo build -p adk-sandbox --features process-tree --target x86_64-pc-windows-msvc`:
  exit 0,
  377.1 s;
  log `keep/evidence/upstream-logs/build-process-tree.log`.
- `cargo test -p adk-sandbox --target x86_64-pc-windows-msvc --test output_cap_tests`:
  exit 0,
  153.3 s;
  7 passed (`output_producer`,
  `small_output_is_returned_intact`,
  `a_process_exceeding_the_cap_still_exits_cleanly`,
  `stderr_far_beyond_the_cap_is_capped`,
  `the_cap_is_configurable`,
  `truncated_output_carries_a_notice`,
  `stdout_far_beyond_the_cap_is_capped`);
  log `keep/evidence/test-output-cap.txt`.
- `cargo test -p adk-sandbox --target x86_64-pc-windows-msvc --test process_enforcement_tests a_working_program_still_runs -- --exact`:
  exit 0,
  2.1 s;
  1 passed and 3 filtered out;
  log `keep/evidence/test-process-enforcement-one.txt`.
- `cargo test -p adk-sandbox --features sandbox-windows --target x86_64-pc-windows-msvc --lib sandbox::windows`:
  exit 101,
  47.1 s;
  17 passed and 1 failed with
  `the confined command runs: EnforcerFailed { enforcer: "restricted-token", message: "the process token carries no logon SID" }`
  in `sandbox::windows::imp::tests::network::the_first_acknowledged_restrictive_policy_warns_once`;
  56 filtered out;
  log `keep/evidence/upstream-logs/test-sandbox-windows-lib.log`,
  decoded as `keep/evidence/test-sandbox-windows-lib.txt`.
- `cargo test -p adk-sandbox --features sandbox-windows --target x86_64-pc-windows-msvc --test windows_enforcer_tests`:
  exit 101,
  11.8 s;
  1 passed (`the_users_namespace_name_is_the_one_the_runtime_reports`) and 15 failed.
  Thirteen fail with the same `the process token carries no logon SID` from `adk-sandbox/src/sandbox/windows.rs:1513`;
  the tests that call `private_dir` also fail at the earlier `icacls set the directory's ACL` assertion
  because the SYSTEM account has no interactive logon session.
  Log `keep/evidence/upstream-logs/test-windows-enforcer.log`,
  decoded as `keep/evidence/test-windows-enforcer.txt`.
- `cargo test -p adk-sandbox --features process-tree --target x86_64-pc-windows-msvc --test process_tree_tests`:
  exit 0,
  8.6 s;
  4 passed (`closing_the_job_ends_the_whole_tree`,
  `terminate_and_wait_returns_once_no_process_is_left`,
  `terminate_ends_every_process_the_shell_started`,
  `a_released_job_leaves_its_processes_running`);
  log `keep/evidence/test-process-tree.txt`.
- `cargo test -p adk-sandbox --features process-tree --target x86_64-pc-windows-msvc --all-targets`:
  first attempt exit 101,
  16.9 s,
  71 library tests passed and 1 failed:
  `process::tests::test_python_execution` panicked with `ExecutionFailed("I/O error: program not found")`
  because the guest has no `python3`;
  `where python3` returned `INFO: Could not find files for the given pattern(s).`;
  log `keep/evidence/test-all-targets-process-tree-first-attempt.txt`.
  The rerun with `--no-fail-fast -- --skip process::tests::test_python_execution` exited 0 in 19.8 s,
  with every remaining target passing:
  71 library tests (the one filtered out is the Python test),
  7 `output_cap_tests`,
  2 `capability_reporting_tests`,
  2 `policy_builder_property_tests`,
  4 `process_enforcement_tests`,
  4 `process_tree_tests`,
  1 `property_tests`,
  and 5 ignored `process_integration` tests;
  logs `keep/evidence/test-all-targets-process-tree-2.txt`,
  `keep/evidence/upstream-summary2.txt`,
  and `keep/evidence/extracted/test-all-targets-process-tree-2.log`.
- `cargo clippy -p adk-sandbox --features process-tree --all-targets --target x86_64-pc-windows-msvc -- -D warnings`:
  exit 0,
  33.4 s;
  log `keep/evidence/upstream-logs/clippy-process-tree.log`.
- `cargo fmt -p adk-sandbox -- --check`:
  exit 0,
  1.1 s;
  empty log `keep/evidence/upstream-logs/fmt-package.log`.
- `cargo tree -p adk-sandbox --features process-tree --target x86_64-pc-windows-msvc --edges normal`:
  exit 0,
  0.8 s;
  the resolved normal dependencies include `adk-core` `3.0.0`,
  `tokio` `1.54.1`,
  `windows-sys` `0.61.2`,
  `find-msvc-tools` `0.1.15`,
  `serde` `1.0.229`,
  `tempfile` `3.27.0`,
  `thiserror` `2.0.21` and `tracing` `0.1.44`;
  log `keep/evidence/upstream-logs/tree-process-tree.log`.
- Post-primary consumer crate check,
  `cargo test -p adk-tool --features mcp --test mcp_manager_status_tests --target x86_64-pc-windows-msvc`:
  exit 0,
  322.3 s;
  5 passed and 1 ignored
  (`stdio_server` runs only as the child server);
  the Windows tests `stopping_a_server_ends_the_processes_it_started` and
  `dropping_the_manager_ends_the_processes_its_servers_started` passed;
  log `keep/evidence/adk-tool-mcp-manager-status.txt`
  and `keep/evidence/adk-tool-mcp-manager-status-decoded.txt`.

### Why the restricted-token failures are outside the consumed surface

The accepted async-prompt use depends on `adk_sandbox::process_tree::JobObject`
for direct worker self-assignment,
not on the optional `sandbox-windows` restricted-token enforcer.
The failing enforcer path returns at `adk-sandbox/src/sandbox/windows.rs:1513`
with `the process token carries no logon SID` while building the restricted token,
before it creates or assigns any job object;
`windows_enforcer_tests.rs:490` reports the same probe failure.
The guest's `mvm` guest-agent commands run as `NT AUTHORITY\SYSTEM`,
which has no logon SID,
whereas GitHub's `windows-latest` runner runs as an interactive user with a logon session.
The direct JobObject suite (`process_tree_tests`) and the consumer boundary below both passed,
and `adk-tool`'s Windows JobObject consumer tests passed.
No process,
job or prompt behavior used by the design reaches the failing token-plan path;
the failure is diagnosed as an environment precondition of the restricted-token enforcer,
not a JobObject failure.

### Upstream CI inventory and omitted suites

Every workflow in `.github/workflows/` at tag `v3.0.0` was read:
`ci.yml`,
`ci-merge.yml`,
`ci-nightly.yml`,
`codeql.yml`,
`desktop.yml`,
`docs-rs.yml`,
`kernel-service.yml`,
`model-catalog-freshness.yml`,
`release-dry-run.yml`,
`sandbox-docker.yml`,
`sandbox-linux.yml`,
`semver.yml`.
The suites below were omitted for the given reason;
the JobObject path is compiled and tested only by `adk-sandbox`'s Windows suites,
the `adk-tool` MCP manager tests ran,
and the consumer boundary covers the design's direct path.

- `ci.yml`,
  job `fmt`:
  `cargo fmt --all -- --check`.
  Purpose:
  whole-workspace formatting.
  Omitted for other crates;
  `cargo fmt -p adk-sandbox -- --check` ran with exit 0 and cannot alter runtime behavior.
- `ci.yml`,
  job `clippy`:
  `cargo clippy --workspace --all-targets -- -D warnings`.
  Purpose:
  Linux workspace lint.
  Omitted because required platform is Windows x64 and only candidate code can affect JobObject;
  package-scoped Windows clippy ran exit 0.
- `ci.yml`,
  job `test`:
  `cargo nextest run --workspace --profile ci`.
  Purpose:
  full Linux workspace tests.
  Omitted because it runs Linux targets and other crates;
  package-scoped Windows `cargo test -p adk-sandbox --features process-tree --all-targets` ran.
- `ci.yml`,
  job `feature-coverage`:
  `bash scripts/check-feature-coverage.sh <shard>`.
  Purpose:
  Linux feature-pair tests for listed packages.
  Omitted because it runs Linux and checks unrelated feature pairs;
  `adk-sandbox` process-tree was compiled and tested directly.
- `ci.yml`,
  jobs `web` and `surface-e2e`:
  `npm ci; npm run verify`,
  `npm pack --dry-run`,
  `bash scripts/check-surface-api.sh`,
  Playwright e2e.
  Purpose:
  web home and generated surface API.
  Omitted because none builds or calls Windows JobObject code.
- `ci.yml`,
  job `postgres`:
  `bash scripts/test-postgres.sh` and four `cargo nextest` server suites.
  Purpose:
  live PostgreSQL,
  Redis and Qdrant integration tests.
  Omitted because services and stores do not touch Windows JobObject.
- `ci.yml`,
  job `docs`:
  `cargo test --workspace --doc --exclude adk-rust` and `cargo test -p adk-rust --features full --doc`.
  Purpose:
  rustdoc and doctests.
  Omitted because doctests do not exercise process-tree and the package build compiled docs targets;
  the crate's docs are not changed by this use.
- `ci.yml`,
  job `examples-compile`:
  `cargo check --workspace --examples`.
  Purpose:
  compile examples.
  Omitted because it compiles other crates and examples,
  none in the consumed path.
- `ci.yml`,
  jobs `kernel-scenarios`,
  `website-scenarios`,
  `vision-scenarios`:
  scripted harness scenario runs.
  Purpose:
  scenario suites over the kernel and web surfaces.
  Omitted because they do not call `process-tree::JobObject` directly
  and require external fixtures and services.
- `ci.yml`,
  jobs `doc-gates` and `templates`:
  documentation and template checks.
  Purpose:
  documentation gates and templates.
  Omitted because no runtime code is exercised.
- `ci.yml`,
  job `macos`:
  `cargo build --workspace` and the Seatbelt enforcement tests.
  Purpose:
  macOS build and Seatbelt enforcer.
  Omitted because the required platform is Windows x64 and Seatbelt is not used.
- `ci.yml`,
  job `windows`:
  `cargo build --workspace`,
  `Install cmake`,
  `Install protoc`,
  the restricted-token steps,
  `cargo clippy -p adk-site --features gen-zola,gen-hugo,gen-astro,gen-build-awesome --all-targets -- -D warnings`,
  `cargo test -p adk-harness --test integration 'shell_sandbox_windows_tests::'`,
  `cargo test -p adk-tool --features mcp --test mcp_manager_status_tests`,
  `cargo test -p adk-kernel --lib -- drivers::launch::tests::the_plan_records`,
  `cargo test -p adk-kernel --test integration driver_scenarios::a_drivers_process_tree`,
  `cargo test -p adk-harness --lib fsutil::tests`,
  `cargo test -p adk-cli --bin adk-rust sessions::tests`,
  `cargo test -p adk-kernel --lib -- control:: service::`,
  `cargo test -p adk-cli --bin adk-rust -- harness_cli::service:: harness_cli::up::`,
  `cargo test -p adk-cli --test kernel_service_cli`.
  The adk-sandbox steps and the adk-tool MCP manager test ran as recorded above.
  The full workspace build and cmake/protoc were omitted because the candidate and its
  path dependency `adk-core` require neither in this build,
  and other workspace crates do not affect the JobObject path;
  `cargo build -p adk-sandbox --features process-tree` ran exit 0.
  `adk-site` clippy and the adk-harness,
  adk-cli,
  adk-kernel suites were omitted
  because they test unrelated crates or restricted-token shell behavior,
  not the direct JobObject API.
- `ci.yml`,
  job `pr-gate`:
  aggregate status only.
  Purpose:
  branch-protection summary.
  Omitted because it runs no tests.
- `ci-merge.yml`,
  job `cross-platform-test`:
  `cargo nextest run --workspace --profile ci --no-fail-fast` on macOS and Windows.
  Purpose:
  full post-merge workspace suite.
  Omitted because only `adk-sandbox` and the JobObject surface are claimed;
  package-scoped Windows tests ran and the macOS leg is out of scope.
- `ci-merge.yml`,
  jobs `kernel-scenarios-macos`,
  `doc-examples`,
  `computer-use-receipt`:
  scripted macOS kernel scenarios,
  documentation check script,
  and macOS receipt tests.
  Purpose:
  post-merge checks.
  Omitted because they are macOS or documentation only.
- `sandbox-linux.yml`:
  `cargo nextest run -p adk-sandbox --features sandbox-linux,egress-proxy --no-fail-fast`,
  the ignored sandbox integration run,
  `shell_sandbox_tests`,
  `driver_sandbox_tests`,
  `tool_governance_tests`.
  Purpose:
  bubblewrap Linux sandbox suite.
  Omitted because required platform is Windows x64 and the Linux enforcer is not used.
- `sandbox-docker.yml`:
  `cargo nextest run -p adk-sandbox --features workspace-docker ...`,
  container shell and container scenario.
  Purpose:
  Docker backend tests.
  Omitted because Docker and the workspace feature are not used by the worker.
- `ci-nightly.yml`:
  feature-combination clippy matrix,
  feature-coverage-isolated shards,
  `cargo audit; cargo deny check`,
  durable-store conformance suites,
  secret-gated live provider tests,
  site host and generator suites,
  vision benchmark,
  mistralrs inference tests.
  Purpose:
  scheduled broad coverage.
  Omitted because they run other crates,
  need live services or secrets,
  or exercise optional backends unrelated to `process-tree::JobObject`;
  no dependency was changed by this validation.
- `kernel-service.yml`:
  kernel pipe/service tests and Windows service install smoke.
  Purpose:
  kernel service lifecycle.
  Omitted because it tests named pipes and service installation,
  not JobObject.
- `desktop.yml`:
  desktop Rust tests and Tauri compile.
  Purpose:
  desktop shell build.
  Omitted because the desktop crate does not use the JobObject path.
- `semver.yml`:
  `SEMVER_RELEASE_TYPE=major` makes it a no-op;
  its commands would run `cargo semver-checks` on published crates.
  Purpose:
  API compatibility.
  Omitted because it changes no runtime behavior and the release type is major.
- `docs-rs.yml`:
  `bash scripts/check-docs-rs.sh <shard> 6`.
  Purpose:
  docs.rs build check.
  Omitted because it builds documentation only.
- `release-dry-run.yml`:
  `cargo xtask publish --dry-run`.
  Purpose:
  package publication dry run.
  Omitted because no package was published and it does not test JobObject.
- `codeql.yml`:
  CodeQL analysis.
  Purpose:
  static security analysis.
  Omitted because it is a static scan,
  not a test of JobObject behavior.
- `model-catalog-freshness.yml`:
  model catalog and pricing scripts.
  Purpose:
  documentation consistency checks.
  Omitted because it checks unrelated model pages.

## Consumer boundary

### Stand-in and endings

- Stand-in source:
  a Rust binary `adk-job-standin.exe` in `C:\validate\standin`,
  written for this run,
  whose `Cargo.toml` depends on published
  `adk-sandbox = { version = "=3.0.0", default-features = false, features = ["process-tree"] }`.
  Its source is `keep/evidence/consumer-standin-main.rs`
  and its build log is `keep/evidence/standin-build.log`.
  The release build exited 0 in 78.4 s;
  executable SHA-256 `465198e76e802331fe4dc0c266238bda481f412280f2b47677f847b3e55cc4c7`.
  Cargo fetched the published crate and its normal dependencies;
  logs `keep/evidence/standin-fetch.log` and `keep/evidence/standin-build.log`.
- Worker lifecycle:
  `JobObject::new()` creates the unnamed job and enables
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` by default (`job_created`);
  the worker obtains its own pseudo-handle through a direct Win32
  `GetCurrentProcess` declaration and passes a `BorrowedHandle` to `JobObject::assign` (`job_assigned`);
  only then it opens the named pipe read end (`pipe_opened`),
  starts `git status --porcelain=v2` in `C:\validate\repo`,
  starts its own child copy,
  which starts a grandchild copy;
  the worker reads the pipe until EOF,
  logs `pipe_closed_eof`,
  and drops the job object.
  Dropping the last job handle closes it with kill-on-close,
  which ends the worker and the children together,
  so the worker's `job_dropped` and `worker_exit` lines never run;
  that is expected from self-assignment.
- PowerShell session:
  `pwsh.exe -NoLogo -NoProfile -File C:\validate\session.ps1` creates a named pipe server stream,
  starts `adk-job-standin.exe`,
  waits for the worker to open the pipe,
  writes `session_ready` to `events.log`,
  then awaits a signal file.
  On `close`,
  it disposes the pipe server stream;
  on `exit`,
  it logs `trigger` and exits 0;
  on `kill`,
  it sleeps until the controller kills its process from outside.
- Controller:
  `C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 ...`
  starts each session with `Start-Process -FilePath C:\pwsh\pwsh.exe`,
  waits for `session_ready`,
  waits until the worker logged `worker_start`,
  `job_created`,
  `job_assigned`,
  `git_spawned`,
  `child_spawned` and `grandchild_spawned`,
  snapshots all worker-tree processes through `CreateToolhelp32Snapshot`,
  triggers the ending,
  and polls each tracked process through `OpenProcess` and `WaitForSingleObject(0)` every 5 ms for up to 10 seconds.
  `end_ms` is milliseconds from `trigger_ms` to the observed exit.
- Snapshot coverage:
  the worker-tree traversal starts at the worker PID from `worker.log`;
  the session's own `conhost.exe` child is logged as `session_child` with `tracked=false`.

### Runs and observations

Each ending ran four times in fresh sessions and fresh run directories.
All times are milliseconds from `trigger_ms`.
`survivors` was empty and `leftover_job_standin_pids` was empty in every counted run.
Full snapshots,
events and worker logs are under `keep/evidence/extracted/final-close/`,
`keep/evidence/extracted/final-exit2/` and `keep/evidence/extracted/final-kill2/`.

#### Close the pipe

- `close-1`:
  worker 4804 ended 33,
  git 2172 ended 35,
  child 5060 ended 35,
  grandchild 1020 ended 35,
  conhost 5572 ended 35;
  survivors none;
  session 4528 ended after stop at 67.
- `close-2`:
  worker 520 ended 48,
  git 3404 ended 48,
  child 4836 ended 48,
  grandchild 5104 ended 48,
  conhost 6032 ended 48;
  survivors none;
  session 1916 ended after stop at 32.
- `close-3`:
  worker 4840 ended 61,
  git 4032 ended 62,
  child 5872 ended 62,
  grandchild 3232 ended 46,
  conhost 5944 ended 78;
  survivors none;
  session 3256 ended after stop at 35.
- `close-4`:
  worker 6020 ended 34,
  git 5488 ended 34,
  child 3816 ended 34,
  grandchild 2856 ended 35,
  conhost 5540 ended 50;
  survivors none;
  session 1564 ended after stop at 35.

#### Exit the PowerShell session normally

- `exit-1`:
  worker 4820 ended 42,
  git 4068 ended 44,
  child 5716 ended 44,
  grandchild 5672 ended 44,
  conhost 4152 ended 44,
  git child 4964 ended 44;
  survivors none;
  session 2036 ended 24.
- `exit-2`:
  worker 2436 ended 36,
  git 1156 ended 36,
  child 6104 ended 36,
  grandchild 2740 ended 36,
  conhost 4252 ended 36,
  git child 4244 ended 36;
  survivors none;
  session 1316 ended 12.
- `exit-3`:
  worker 5824 ended 48,
  git 6076 ended 48,
  child 4492 ended 48,
  grandchild 5944 ended 48,
  conhost 5052 ended 48,
  git child 976 ended 48;
  survivors none;
  session 5108 ended 8.
- `exit-4`:
  worker 4756 ended 36,
  git 2404 ended 36,
  child 5044 ended 36,
  grandchild 4520 ended 36,
  conhost 2424 ended 52,
  git child 6088 ended 52;
  survivors none;
  session 4836 ended 23.

#### Kill the PowerShell process from outside it

- `kill-1`:
  worker 3972 ended 96,
  git 456 ended 98,
  child 1212 ended 99,
  grandchild 3912 ended 99,
  conhost 5792 ended 99,
  git child 4204 ended 100;
  survivors none;
  session 3320 ended 72.
- `kill-2`:
  worker 3220 ended 44,
  git 3988 ended 44,
  child 3872 ended 60,
  grandchild 5256 ended 45,
  conhost 5804 ended 45,
  git child 5556 ended 45;
  survivors none;
  session 5384 ended 32.
- `kill-3`:
  worker 3756 ended 62,
  git 4012 ended 62,
  child 4780 ended 62,
  grandchild 3848 ended 42,
  conhost 5240 ended 62;
  survivors none;
  session 3852 ended 42.
- `kill-4`:
  worker 6000 ended 59,
  git 3552 ended 59,
  child 3672 ended 78,
  grandchild 476 ended 59,
  conhost 2592 ended 78,
  git child 3944 ended 59;
  survivors none;
  session 1864 ended 58.

### What the runs rest on

- Every valid run recorded `job_created` and `job_assigned` before `pipe_opened`,
  `git_spawned` and `child_spawned` in `worker.log`.
- Every snapshot listed `worker`,
  `git`,
  `child` and `grandchild` alive
  before the ending,
  and most also listed the worker's `conhost.exe` and a nested `git.exe` child.
- In every valid run the worker logged `pipe_closed_eof` at the ending,
  then all tracked processes ended.
- No tracked process survived any of the 12 counted endings.
  The slowest observed end time was 100 ms.
- After the final counted runs the guest command
  `Get-Process adk-job-standin,pwsh,git` returned `leftover_process_count=0`
  (`keep/evidence/zip-logs-host.log`),
  and the guest had 24,067,424,256 bytes free on `C:`.

## Failures and diagnoses

- First guest create,
  2026-12-20T21:39:47 to 21:46:33-05:00:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 validate-windows-job-object-adk-sandbox-1`
  exited 1 after 406 s with
  `mvm: guest agent on validate-windows-job-object-adk-sandbox-1 did not respond within 300s`.
  Logs:
  `keep/evidence/failures/mvm-create-1-stdout.log` and `keep/evidence/failures/mvm-create-1-stderr.log`.
  Measured cause:
  seven concurrent Windows validations were booting inside one managed daemon
  unit with a 10 GiB memory cap on a 2-CPU host;
  the unit hit its cap and swapped,
  responses took tens of seconds,
  and the guest's first-boot disk writes continued after the create's wait ended
  (disk.qcow2 grew from 7.8 MB to 37.8 MB and later to 14.8 GB while setup ran).
  The existing defined guest was kept,
  setup completed against it once the guest agent answered,
  and no second guest was created.
- Direct `mvm list`,
  `mvm exec` and `mvm destroy` calls intermittently failed with
  `mvm: mvm starts libvirt's session daemon ... and it is not answering`
  because `mvm`'s 10 s libvirt probe timed out under the shared unit's load;
  its internal `systemd-run` retry was refused by this run's guard for missing `TasksMax`,
  `CPUQuota` and `RuntimeMaxSec`.
  Full output:
  `keep/evidence/failures/mvm-create-1-output.log` and the host logs recorded below.
  Diagnosis:
  22.4 s `virsh list --all` under load against `PROBE_DEADLINE_MS=10_000`;
  not a candidate failure.
- Two bare read-only `virsh --connect qemu:///session list --all` calls were run
  on the host during this diagnosis at 21:51 and 21:52,
  with `LIBVIRT_AUTOSTART=0` and a 20 s bound.
  They changed no runtime state,
  but the brief forbids a bare `virsh`;
  this is recorded as a run violation.
  All guest lifecycle mutations and final cleanup used `mvm` only.
- The first `setup-source.ps1` read `Z:\adk-rust-v3.0.0.tar.gz` directly and failed with
  `Get-FileHash : The file 'Z:\adk-rust-v3.0.0.tar.gz' cannot be read: Error performing inpage operation`.
  Copying to `C:\validate\downloads` first fixed it;
  logs `keep/evidence/setup-source.log` and `keep/evidence/setup-source-2.log`.
- The first combined `cargo test -p adk-sandbox --features process-tree --all-targets` failed one library test,
  `process::tests::test_python_execution`,
  with `ExecutionFailed("I/O error: program not found")`;
  the guest has no `python3` (`where python3` found none).
  The rerun skipped only that test and passed all other targets.
  Logs `keep/evidence/test-all-targets-process-tree-first-attempt.txt` and
  `keep/evidence/test-all-targets-process-tree-2.txt`.
- The restricted-token enforcer tests failed under `nt authority\system`
  because its process token has no logon SID
  (`adk-sandbox/src/sandbox/windows.rs:1513`),
  and their `icacls` helper assertions fail for the same SYSTEM-account reason.
  The direct JobObject tests,
  `adk-tool` Windows MCP manager tests and the consumer boundary passed.
  Logs `keep/evidence/test-sandbox-windows-lib.txt`,
  `keep/evidence/test-windows-enforcer.txt` and `keep/evidence/adk-tool-mcp-manager-status.txt`.
- First exit and kill controller batches were started in parallel in the same guest,
  so they interfered with each other's `Get-Process adk-job-standin` check
  and snapshot timing.
  `final-exit` run 3 reported leftover PIDs 2720,
  4756 and 6088,
  which were the worker,
  child and grandchild of the simultaneous `final-kill` run 3;
  `final-kill` run 1 reported leftover PIDs 1244,
  2036 and 5532,
  which were the worker,
  child and grandchild of the simultaneous `final-exit` run 1.
  Both first-attempt logs are kept as `keep/evidence/final-exit-contaminated.log`
  and `keep/evidence/final-kill-contaminated.log`;
  those runs are excluded and were rerun sequentially as `final-exit2` and `final-kill2`,
  where every run had empty survivors and empty leftover lists.
- At 2026-12-20T22:32:33-05:00 the shared managed unit `mvm-libvirt-session.service` was killed with signal 9
  (`Main process exited, code=killed, status=9/KILL`) during the post-primary check.
  The journal records no attribution to this run;
  this run did not send a signal or stop it.
  That ended the guest's qemu process while its VM definition remained.
  At 22:32:51 this run started the managed unit itself in its initial user namespace with the planned caps,
  checked the guest with `mvm list`,
  destroyed it by name,
  and confirmed `no VM begins this round's prefix`.
  The guest's shared folder of 36 files was removed by the destroy.
- No candidate JobObject behavior failed.
  Every counted ending ended the worker,
  Git and its child,
  the child and the grandchild,
  with no survivor.

## Cleanup and what remains

- Guest `validate-windows-job-object-adk-sandbox-1` was destroyed by name at 2026-12-20T22:33:07-05:00 with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy validate-windows-job-object-adk-sandbox-1`,
  exit 0;
  log `keep/evidence/destroy.log`.
  Its host VM folder is absent and
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt list --prefix validate-windows-job-object-adk-sandbox`
  printed `no VM begins this round's prefix`.
- The managed unit this run started at 22:32:51 was left alone after other sessions' guests (`mvm-shepval1`,
  `mvm-jobobject-firehazard-validate-1` and `mvm-drivecheck7137`) began running in it,
  because the brief forbids stopping `mvm-libvirt-session.service` while a guest runs.
  No private `virtqemud` daemon or private `/run/user/1000/` runtime folder was created by this run,
  so none remains to remove;
  the unit has `RuntimeMaxSec=1800` and exits after its idle timeout.
- No host process started by this run remains beyond that shared unit's virtqemud,
  and no scratch deletion outside `/home/user/temp/agent/validate-windows-job-object-adk-sandbox-1-scratch` was done.
  The run scratch folder and its `keep/` evidence remain for the coordinator.
- No process outlived any counted ending;
  every guest process the runs started ended and the guest reported `leftover_process_count=0` before destruction.

## Evidence limits and what was not done

- Only one Windows guest,
  Windows Server 2025 Standard Evaluation x64,
  2 vCPUs,
  6 GiB memory,
  and one Rust `1.95.0` toolchain were used.
  The guest commands ran as `NT AUTHORITY\SYSTEM`,
  not an interactive user;
  the restricted-token enforcer failures are attributed to that token.
- The consumer boundary exercised the pipe close,
  normal PowerShell exit,
  and outside PowerShell kill.
  It did not run an interactive PSReadLine prompt cycle with Enter,
  multiline input,
  empty Enter,
  or Ctrl+C.
- The observer measured process exit by polling `OpenProcess` and `WaitForSingleObject` at 5 ms intervals,
  so each `end_ms` is an upper bound within the poll period;
  `trigger_ms` for close and exit comes from the session log,
  and for kill from the controller call before `Stop-Process`.
- The session's own `conhost.exe` child was logged as `session_child` with `tracked=false`;
  it is outside the worker job.
- This validation did not examine nested-job behavior in the owner's terminal tree beyond the shared managed guest,
  and it did not test non-default Windows releases.
- Whole-workspace build,
  full nextest,
  feature-coverage shards,
  restricted-token integration suites,
  nightly suites,
  Linux and Docker sandboxes,
  and other platform workflows were omitted with their commands and reasons above.
- The full minimal published dependency licence closure was not resolved to a separate license report;
  the build resolved crates.io dependencies and the targeted source evidence records the direct and `adk-core` surface.
- No second agent or reviewer checked this record.
  It is unapproved and non-final.
  No recommendation and no score are given.

## Commands run

Host Linux x86_64 working directory `/home/user/Monochromatic`;
macOS and Windows guest commands as listed above.
Every non-trivial host command ran in a transient
`systemd-run --user --scope --slice=agent-work.slice` scope with explicit `TasksMax`,
`MemoryMax`,
`CPUQuota`,
`IOWeight=1` and `RuntimeMaxSec`,
except the single `systemd-run --user --unit=mvm-libvirt-session` start at 22:32:51.

- Host source inspection:
  `gh repo clone zavora-ai/adk-rust <scratch>/src-inspect/adk-rust-300 -- --depth 1 --branch v3.0.0`,
  `git archive --format=tar.gz HEAD`,
  `sha256sum` on the named source files,
  `rg` and `sed` reads of the workflow,
  manifest and source files.
- Guest transfer:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt push` for each script,
  stand-in source and the source archive,
  all through the `Z:\` shared folder.
- Guest setup:
  `powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\<script>`
  for `setup-base.ps1`,
  `setup-git.ps1`,
  `setup-rust.ps1`,
  `setup-buildtools.ps1`,
  `setup-source.ps1`,
  `setup-repo.ps1` and `setup-standin.ps1`;
  exit 0 for each after the archive-copy repair.
  Outputs:
  the `setup-base.log`,
  `setup-git.log`,
  `setup-rust.log`,
  `setup-buildtools.log`,
  `setup-source.log`,
  `setup-source-2.log`,
  `setup-repo.log` and `setup-standin.log` files under `keep/evidence/`.
- Guest crate fetch and build:
  `cargo fetch` (exit 0,
  `keep/evidence/standin-fetch.log`),
  `cargo build --release` in `C:\validate\standin` (exit 0,
  78.4 s,
  `keep/evidence/standin-build.log`),
  and the upstream commands in section `Upstream checks run`.
- Guest consumer runs:
  `C:\pwsh\pwsh.exe -NoLogo -NoProfile -File C:\validate\controller.ps1` with `-Modes close -Runs 4`,
  then `-Modes exit -Runs 4`,
  then `-Modes kill -Runs 4`,
  each in its own run folder and output folder;
  the first exit/kill attempt was contaminated by running both together and was repeated sequentially (`final-exit2`,
  `final-kill2`).
  Host outputs:
  `keep/evidence/final-close-host.log`,
  `keep/evidence/final-exit2-host.log`,
  `keep/evidence/final-kill2-host.log`,
  and the contaminated-attempt logs.
- Guest log archive pulled through the shared folder:
  `Compress-Archive` to `Z:\final-logs.zip`,
  copied to `keep/evidence/guest-final-logs.zip`.
- Host cleanup:
  `mvm destroy validate-windows-job-object-adk-sandbox-1`,
  `mvm list --prefix validate-windows-job-object-adk-sandbox`,
  and `systemctl --user show mvm-libvirt-session.service`.
