# Finalist validation: `win-custody` 0.1.7 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for [the Windows job-object vet report][vet].
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  `win-custody` `0.1.7`,
  source repository [`115dkk/Win-Custody.rs`](https://github.com/115dkk/Win-Custody.rs),
  tag `v0.1.7`,
  commit `2715156d844fa3996ab1d00121f55d87210c7e18`,
  crates.io checksum `cfa7047ab48b00da23546f909c4572feb8224775afba7ed14570b0c5503f1b9d`.
- Claim and decision relevance:
  the `async-prompt` worker can make a kill-on-close job object through
  `win-custody` and assign its own process before starting children.
  This decides hard constraints H1 to H5 and criteria C1 to C7 in the parent vet report.
- Base component:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the async-prompt PowerShell hook and worker;
  native-boundary overlay for Win32 FFI through `windows-sys`;
  multi-platform claim for Linux and Windows x64.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [the async-prompt design][design],
  section `When a prompt starts and ends`.
- Owner decision:
  [the owner answers of 2026-12-20][o],
  section `The worker holds its own job object on Windows`.
- Primary URLs and access date:
  <https://github.com/115dkk/Win-Custody.rs/tree/v0.1.7>,
  <https://crates.io/crates/win-custody/0.1.7>,
  accessed 2026-12-20.
- Started:
  2026-12-20T21:31:00-05:00.
- Last updated:
  2026-12-21T01:35:00-05:00.
- What was done and checked:
  read the Pi brief rules,
  the governing skill,
  the parent vet report,
  the candidate targeted evidence,
  the accepted async-prompt design,
  the owner's worker-self-assignment decision,
  and the candidate source at tag `v0.1.7`;
  wrote an execution manifest before running candidate code,
  then amended it after the host placement behaviour changed;
  created a Windows Server 2025 guest through `mvm` on the shared managed libvirt session service,
  destroyed the first failed guest,
  and used the retained guest after its agent answered;
  verified the published crate checksum,
  the tag archive checksum,
  and six source file checksums inside the guest;
  installed PowerShell 7.7.1,
  Git for Windows 2.56.1,
  rustup stable 1.100.1 and 1.77.2,
  and Visual Studio Build Tools MSVC 14.44.35207 with Windows SDK 10.0.26100.0;
  ran the CI default checks and upstream test suites on the published crate
  and on the CI-equivalent tag checkout for Windows x64;
  built a Rust stand-in worker using the candidate's own `Job::create`,
  `JobLimits::kill_on_close(true)` and `Job::assign_current_process` before any child;
  ran pipe close,
  PowerShell normal exit,
  and external PowerShell kill three times each in fresh PowerShell 7 sessions;
  listed every worker-tree process and its end time in every run;
  diagnosed every failure and recorded its output under `keep/`;
  destroyed the guest by name and checked that no guest remained;
  stopped the private daemon and removed its runtime folder.
- What is open:
  scoring,
  sensitivity,
  ranking,
  recommendation,
  and comparison with another finalist;
  a real terminal prompt cycle with Enter,
  multiline,
  empty Enter and Ctrl+C;
  the start-to-assignment race in a worker that spawns before assigning itself;
  PowerShell host kill by terminal close or console control event;
  the other Windows versions,
  PowerShell versions,
  and Git versions an owner may run;
  the owner's full upstream runner environment,
  which differs from this guest's SYSTEM command token.
- Who wrote and checked:
  this Pi run wrote and checked this record;
  no second agent or reviewer checked it.

## Execution manifest

Written 2026-12-20T21:35:00-05:00 before any candidate code ran.
Amended 2026-12-21T01:35:00-05:00 with the host placement behaviour observed,
the retained guest after the failed create,
the build-tool command timeout,
and the cleanup results.
The candidate pin,
command tree,
guest image,
network endpoints,
isolation rules,
and ceilings did not change.
The manifest states every candidate command,
write,
subprocess,
network endpoint and native boundary this run reached.
Log paths named with `keep/` are relative to the run scratch folder.

### Candidate and source pin

- Candidate:
  `win-custody` `0.1.7`,
  repository `https://github.com/115dkk/Win-Custody.rs`,
  tag `v0.1.7`,
  commit `2715156d844fa3996ab1d00121f55d87210c7e18`,
  commit date 2026-12-20T00:55:23Z.
- Published crate:
  `https://static.crates.io/crates/win-custody/win-custody-0.1.7.crate`,
  SHA-256 `cfa7047ab48b00da23546f909c4572feb8224775afba7ed14570b0c5503f1b9d`,
  matched in the guest against the vet report value.
- Tag archive:
  `https://github.com/115dkk/Win-Custody.rs/archive/refs/tags/v0.1.7.tar.gz`,
  downloaded in the guest,
  SHA-256 `d4916c1dd00e764f15bf97e6db88f323974bfab08a241ced21a7a43591c6dbbc` measured in the guest.
- Source checksums at tag `v0.1.7`,
  computed on the host from the pinned clone
  and verified in the guest from the tag archive:
  `Cargo.toml` SHA-256 `d7bc1d7a9890d9aeb6ee1e62417aaeba561c0a2f14b3ee744e7763bf8cba6cf2`;
  `src/job.rs` SHA-256 `f95844c6eee08e51804b8348dcec063da155d96e2d8adb59acb6b4aa0a2090e0`;
  `src/launch.rs` SHA-256 `3eb5a3e677720aef98cc2d986dd486bf2d28eb85f1a9e8c1ccebc3270efc0245`;
  `src/lib.rs` SHA-256 `f79a5288428362efff40e2c834b1d841059a009b27eadf43572a1a6ecea49e26`;
  `.github/workflows/ci.yml` SHA-256 `13063a18147a37c2335f2c04a76ef9136f7aeb01a5c5147082260abaa0f763d5`;
  `.github/workflows/release.yml` SHA-256 `e1c06d2c10595990ec1c6d565d87c57f9abc13baaf09ef2150935d991ca73351`.
- Published `src/job.rs` file SHA-256 in the crate archive:
  `194bfc5f4196b383ac204826ad7bbe913ce1e9a42e514eded440f7d9b1caf873`,
  and its LF-normalized SHA-256 equals the tag value above.
- Published package runtime dependency:
  `windows-sys` `0.61.2`,
  checksum `ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc`,
  with `windows-link` `0.2.1`,
  checksum `f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5`,
  as resolved in the guest build and in `keep/upstream-tests/logs/ci-Cargo.lock`.
- Dev dependency:
  `tempfile` `3.27.0`,
  resolved with its Windows dependency closure in `keep/upstream-tests/logs/ci-Cargo.lock`.
- Files inspected to establish the command tree at tag `v0.1.7`:
  `Cargo.toml`,
  `src/job.rs`,
  `src/launch.rs`,
  `src/lib.rs`,
  `README.md`,
  `.github/workflows/ci.yml`,
  `.github/workflows/release.yml`,
  and the published crate file list.
  The repository tree has no `build.rs`,
  no `tests/` folder,
  no `fuzz/` folder,
  no `benches/` folder,
  no procedural macro and no generated source.
  The only runtime dependency is Windows-only `windows-sys = "0.61"`;
  `tempfile = "3"` is a Windows dev-dependency.
  No lifecycle script exists.

### Guest image, identity and boundaries

- Guest image:
  cached `template-windows.qcow2`,
  SHA-256 `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`
  measured on the host before guest creation.
- Guest name:
  `validate-windows-job-object-win-custody-1`,
  created through
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6`.
- Guest reported OS:
  `Microsoft Windows Server 2025 Standard Evaluation 10.0.26100 build 26100`,
  6290912 KB visible memory,
  two configured vCPUs (reported as two processor entries with one logical processor each),
  and hostname `TEMPLATE-SETUP` because the naming step timed out.
  Log:
  `keep/guest-setup/guest-identity-2.log`.
- Guest tools:
  PowerShell 7.7.1,
  Git for Windows 2.56.1.windows.2,
  cargo 1.100.1,
  rustc 1.100.1,
  rustc 1.77.2,
  MSVC `14.44.35207`,
  and Windows SDK `10.0.26100.0`.
- Guest working folder:
  `C:\validate`,
  on the guest's own disk.
  The guest shared folder was mounted as `Z:\`;
  files moved through `Z:\` because `mvm push` and `mvm pull` mishandle drive-letter guest paths (issue 7137).
- The guest received no host credentials,
  no host home-directory mount and no repository mount.
- Host commands ran in a `systemd-run --user --scope --slice=agent-work.slice` scope with `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight` and `RuntimeMaxSec` sized to the command.
- The shared managed libvirt session service `mvm-libvirt-session.service`
  was used because the current `mvm` listener check requires the listener in that unit.
  Its `MemoryMax` was observed as `10737418240` bytes at 21:56,
  then as `49664753664` bytes at 21:59;
  this run did not change it and did not stop the unit.
  That service had been removed by the time the guest was destroyed;
  the final `mvm list` check used a fresh `mvm-libvirt-session` unit started
  with caps that exited after its ten-second idle timeout.
- Credential,
  home and repository policy:
  no host credentials or host home mount entered the guest;
  nothing was posted to GitHub or another service;
  no candidate code ran on the host.
- Wall-clock ceilings:
  guest create scope 900 s;
  guest setup commands at most 1800 s;
  upstream checks at most 1800 s;
  stand-in build at most 900 s;
  consumer matrix at most 600 s;
  each process wait in the controller 10 s;
  destroy at most 300 s;
  the run had a 10800 s wall limit from the harness.
- Success,
  failure,
  cleanup and stop conditions:
  every command exit status and output was recorded;
  failed tests and failures kept their output under `keep/`;
  the guest was destroyed by name through `mvm`;
  no process or unit this run started was left behind;
  the private runtime folder was removed.

### Exact top-level commands run

Host commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/win-custody.md
mkdir -p /run/user/1000/wc1/r /run/user/1000/wc1/c/libvirt
printf '%s\n' 'stdio_handler = "file"' \
  > /run/user/1000/wc1/c/libvirt/qemu.conf
systemd-run --user --unit=validate-win-custody-virtqemud.service --collect \
  --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=200% --property=MemoryMax=10G \
  --property=TasksMax=1024 --property=IOWeight=1 \
  --property=RuntimeMaxSec=10800 \
  /usr/bin/env -u DBUS_SESSION_BUS_ADDRESS \
  XDG_RUNTIME_DIR=/run/user/1000/wc1/r \
  XDG_CONFIG_HOME=/run/user/1000/wc1/c \
  /usr/bin/virtqemud --timeout=10800
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=200% --property=MemoryMax=1G \
  --property=TasksMax=1024 --property=IOWeight=1 \
  --property=RuntimeMaxSec=900 \
  /usr/bin/env XDG_RUNTIME_DIR=/run/user/1000 \
  XDG_CONFIG_HOME=/home/user/.config \
  ./node_modules/.bin/launcher exec -- mvm --backend libvirt create \
  --image windows --vcpus 2 --memory 6 \
  validate-windows-job-object-win-custody-1
cp -f keep/guest-files/* \
  /home/user/.local/share/mvm/vms/validate-windows-job-object-win-custody-1/shared/
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\setup-base.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\setup-git.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\setup-rust.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\setup-source.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\setup-repo.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\setup-buildtools.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\run-fetch.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\run-upstream.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\recheck-tests.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\build-standin.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec \
  validate-windows-job-object-win-custody-1 \
  "powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File Z:\run-matrix.ps1"
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy \
  validate-windows-job-object-win-custody-1
```

The private daemon start above was refused for guest creation by the current `mvm` placement check;
the create command then ran against the shared `mvm-libvirt-session.service` with the same guest name and shape.
The guest used for all validation was the one left defined by create attempt 3
after its agent timeout,
and its agent answered at 2026-12-21T02:59:46Z.

Guest setup and validation commands:

- `Z:\setup-base.ps1` downloaded `PowerShell-7.7.1-win-x64.zip` from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  verified SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`,
  and extracted it to `C:\pwsh`;
  output `keep/guest-setup/setup-base.out`.
- `Z:\setup-git.ps1` downloaded `PortableGit-2.56.1.2-64-bit.7z.exe` from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/PortableGit-2.56.1.2-64-bit.7z.exe`,
  verified SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`,
  and extracted it to `C:\git`;
  output `keep/guest-setup/setup-git.out`.
- `Z:\setup-rust.ps1` downloaded `rustup-init.exe` and its `.sha256` from
  `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe`,
  verified SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  installed stable `x86_64-pc-windows-msvc`,
  added `clippy` and `rustfmt`,
  and installed toolchain `1.77` with minimal profile;
  output `keep/guest-setup/setup-rust.out`.
- `Z:\setup-source.ps1` downloaded the published crate and tag archive,
  checked the crate SHA-256 and six tag file checksums listed under `Candidate and source pin`,
  extracted them to `C:\validate\crate\win-custody-0.1.7` and `C:\validate\ci-src\Win-Custody.rs-0.1.7`;
  output `keep/guest-setup/setup-source.out`.
- `Z:\setup-repo.ps1` created `C:\validate\repo` with a submodule `sub` from `C:\validate\submodule`,
  modified 30 folders of 100 files each,
  and left the submodule dirty;
  it printed `repo_status_lines=3000` and
  `submodule_status= 70bbb07a8367995820c13fbf6012b35b8cb3016a sub (heads/main)`;
  output `keep/guest-setup/setup-repo.out`.
- `Z:\setup-buildtools.ps1` downloaded `https://aka.ms/vs/17/release/vs_BuildTools.exe`,
  verified SHA-256 `83fd908a87523ed6430a7ab69473ff075ee55f04b69d7c6ee0cee1b9a30aa2f0`,
  installed `Microsoft.VisualStudio.Workload.VCTools` with recommended components to `C:\BuildTools`,
  and had planned to install `vc_redist.x64.exe`;
  the guest-side command was interrupted by the `mvm exec` timeout,
  and the later check found `link.exe`,
  MSVC `14.44.35207`,
  and Windows SDK `10.0.26100.0`;
  output `keep/guest-setup/setup-buildtools.out` and `keep/guest-setup/buildtools-check.out`.
- `Z:\run-fetch.ps1` ran `cargo fetch --locked` in the published crate and `cargo fetch` in the tag checkout;
  both exited 0;
  output `keep/upstream-tests/fetch.out` and `keep/upstream-tests/fetch/`.

Upstream validation commands,
run in the guest with `RUSTFLAGS=-D warnings` and `CARGO_NET_OFFLINE=true`
after the fetch:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/win-custody.md
cargo test --all-targets --locked      # published crate
cargo test --doc --locked              # published crate
cargo fmt --all -- --check             # tag checkout
cargo clippy --all-targets -- -D warnings
cargo test --all-targets               # tag checkout
cargo test --doc                       # tag checkout
cargo doc --no-deps                    # tag checkout, RUSTDOCFLAGS=-D warnings
cargo +1.77 check --lib                # tag source copy in C:\validate\ci-msrv
```

Suites left out and why:

- Cross-target clippy jobs in `.github/workflows/ci.yml`:
  `cargo clippy --target <target> --all-targets -- -D warnings` for `aarch64-pc-windows-msvc`,
  `i686-pc-windows-msvc` and `x86_64-pc-windows-gnu`.
  Their purpose is compile and lint on other CPU or C runtime targets.
  They are not Windows x64 runtime suites,
  their target code cannot run on Windows x64 in this use,
  and they cannot touch the x64 job-object path at runtime.
- Non-Windows job `cargo test` and `cargo package --allow-dirty` on `ubuntu-latest`.
  Its purpose is to show the crate compiles empty on Linux and packages.
  The crate body is `#![cfg(windows)]`,
  so it executes no job-object code and cannot touch the consumed surface.
- Release workflow `.github/workflows/release.yml` on `main` and tag triggers:
  its version check,
  `cargo test --all-targets` on `windows-2025`,
  crates.io trusted publishing and tag push are release steps,
  not default CI on pull requests.
  Publishing and posting are forbidden for this run,
  and its test command equals the CI test command already run.

Consumer-boundary commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/win-custody.md
cargo tree --edges normal              # in C:\validate\standin
cargo build --release                  # in C:\validate\standin
powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass \
  -File Z:\run-matrix.ps1
powershell.exe -NoLogo -NoProfile -Command \
  "Get-Process wc-standin,git,pwsh -ErrorAction SilentlyContinue"
```

### Commands the runs can reach

- Cargo invokes `rustc`,
  `cargo-clippy`,
  `rustdoc`,
  `rustfmt`,
  the MSVC linker `link.exe`,
  `lib.exe` and proc-macro helper programs.
  The candidate has no build script or lifecycle script.
- `win-custody` tests create and configure jobs,
  launch children in jobs,
  kill children with kill-on-close,
  test process creation and ACLs,
  and run Windows token and pipe tests.
- The stand-in calls `win_custody::Job::create`,
  `JobLimits::kill_on_close(true)`,
  `Job::assign_current_process`,
  `std::process::Command` for `git.exe`,
  and copies of itself as child and grandchild.
- The PowerShell harness uses .NET process and pipe APIs,
  `pwsh.exe` and `git.exe`.
- Network endpoints inside the guest:
  `static.crates.io`,
  `index.crates.io`,
  `static.rust-lang.org`,
  `github.com`,
  `release-assets.githubusercontent.com`,
  `objects.githubusercontent.com`,
  `codeload.github.com`,
  `aka.ms`,
  `download.visualstudio.microsoft.com`,
  and Microsoft installer update endpoints.
  The candidate tests and consumer matrix ran with `CARGO_NET_OFFLINE=true` after the declared fetch.
  No host network call was made by candidate code.

### Consumer-boundary stand-in and harness

- The stand-in is a Rust executable written for this run at `C:\validate\standin`,
  with a path dependency on the verified published `win-custody-0.1.7` source.
- Its source and manifest are `keep/guest-files/main.rs` and `keep/guest-files/Cargo.toml`.
  It creates the job with `job = Job::create(&JobLimits::new().kill_on_close(true))`,
  then calls `job.assign_current_process()` before opening the pipe or starting any child.
- It opens the read end of a named pipe whose server end the PowerShell session holds open.
- It starts plain `git status --porcelain=v2` in `C:\validate\repo`,
  which has a submodule and many modified files.
- It starts a child copy of itself that starts a long-running grandchild copy sleeping 600 seconds.
- It logs each event to `worker.log`,
  blocks on the pipe until end of file,
  then logs `pipe_closed_eof` and `worker_exit` and exits 0.
- PowerShell `session.ps1` creates a `NamedPipeServerStream`,
  starts the worker as a .NET `Process` with redirected standard output and error,
  holds the server end,
  and on the driver's trigger either disposes the pipe,
  exits normally,
  or stays idle for the external kill.
- PowerShell `controller.ps1` starts a fresh `pwsh` inner session for each run,
  waits for worker,
  git,
  child and grandchild pids,
  snapshots the process tree with Toolhelp32 and `OpenProcess`,
  triggers one ending,
  and polls each tracked pid with `WaitForSingleObject` every 5 ms until gone
  or 10 seconds pass.
- The controller runs three fresh runs for each of `close`,
  `exit` and `kill`,
  for nine runs in total.
  The `kill` ending calls `Stop-Process -Id <pwsh pid> -Force` from outside the inner session.
- Every tracked process alive at the snapshot is recorded by role,
  pid,
  name and milliseconds after the ending trigger;
  any process still alive at the timeout is recorded as a survivor.
- The harness and stand-in scripts are in `keep/guest-files/`.

## Deviations, failures and repairs

- Private libvirt daemon refusal at 2026-12-20T21:35:42-05:00:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create ...`
  with private `XDG_RUNTIME_DIR=/run/user/1000/wc1/r` failed with exit 1 and `Cannot safely start a libvirt guest.`
  The output named listener `/run/user/1000/wc1/r/libvirt/virtqemud-sock`,
  PID 3060046 in `validate-win-custody-virtqemud.service`,
  and `Cannot check mvm-libvirt-session.service.` Diagnosis:
  the current `mvm` enforces the issue 7136 listener check and requires the
  listener to belong to `mvm-libvirt-session.service`;
  the earlier private-daemon workaround predates that check.
  The private unit was stopped at 21:36:06,
  and the shared managed service was used for guest creation.
  Full output:
  `keep/guest-setup/mvm-create-attempt1-refused.log`.
- Guest create attempt 2 at 21:36:25-05:00:
  it reached guest agent ready at 21:39:39,
  then hung in `nameTheGuest`,
  and failed at 21:47:04 with `The command started in mvm-validate-windows-job-object-win-custody-1`
  `as guest process 1580, but the domain is now unknown to libvirt`
  and `error: Disconnected from qemu:///session due to keepalive timeout`.
  Diagnosis:
  the shared `mvm-libvirt-session.service` was capped at 10 GiB and held six guests;
  its journal showed the kernel OOM killer killing processes in the unit,
  and the guest agent disconnected under that pressure.
  The failed guest was destroyed by name at 21:48:43-05:00.
  Full output:
  `keep/guest-setup/mvm-create-attempt2-naming-failed.log`.
- Guest create attempt 3 at 21:49:02-05:00:
  it failed at 21:55:42 with `guest agent on validate-windows-job-object-win-custody-1 did not respond within 300s`
  and left the guest defined and running.
  The shared unit's `MemoryMax` was observed as `49664753664` bytes at 21:59,
  the guest disk grew at 21:59:27,
  and the guest agent answered at 21:59:46.
  This run did not change the unit's memory cap.
  The retained guest was then used,
  and no new guest was created after the timeout.
  Full output:
  `keep/guest-setup/mvm-create-attempt3-agent-timeout.log`.
- `setup-buildtools.ps1` at 22:12:22-05:00:
  `mvm exec` returned exit 1 with
  `virsh did not finish within 90 seconds and was stopped; libvirt's session daemon is missing or not answering`
  and `Command did not finish within 90000 ms: virsh ... {"execute":"guest-exec-status","arguments":{"pid":5488}}`.
  Diagnosis:
  the guest was busy running the Visual Studio Build Tools installer;
  the guest-side PowerShell command continued after `mvm` stopped waiting.
  The later check found `link.exe` true,
  MSVC `14.44.35207` and Windows SDK `10.0.26100.0`.
  The script's `vc_redist.x64.exe` step was not reached,
  and no test needed it.
  Full output:
  `keep/guest-setup/setup-buildtools.out`;
  check output:
  `keep/guest-setup/buildtools-check.out`.
- Upstream CI-equivalent tests failed at 2026-12-20T22:14-05:00:
  `cargo test --all-targets` exited 101 on the published crate and on the tag checkout,
  with 71 passed,
  2 failed and 1 ignored in each.
  The two failures are `security::tests::a_privilege_stays_enabled_until_its_last_guard_is_dropped`
  at `src/security.rs:662:9` with `assertion failed: !privilege_is_enabled(name)`,
  and `security::tests::a_tree_reset_from_sddl_reads_back_as_the_same_allowed_aces` at `src/security.rs:594:9`
  with `left: 2` and `right: 3`.
  Diagnosis:
  `mvm exec` runs guest processes as `nt authority\system` with SID `S-1-5-18`
  (`keep/upstream-tests/recheck/whoami-user.log`),
  and `whoami /priv` shows `SeIncreaseWorkingSetPrivilege` enabled
  (`keep/upstream-tests/recheck/whoami-priv.log`).
  The first test expects that privilege disabled before its guard.
  The second test expects the current user's SID to be distinct from the explicit `SY` ACE,
  but both are `S-1-5-18` under SYSTEM,
  so the duplicate ACE leaves two DACL entries rather than three.
  Both tests failed again when run alone on the published crate
  (`keep/upstream-tests/recheck/priv-alone.log` and `keep/upstream-tests/recheck/tree-alone.log`).
  Both are in the security module (privilege and ACL code),
  not in `src/job.rs` or the job-object launch tests;
  the job-object tests passed in the same runs.
  Full suite logs:
  `keep/upstream-tests/logs/published-test-all-targets.log` and `keep/upstream-tests/logs/ci-test-all-targets.log`.
- Destroy attempt at 2026-12-21T01:31:42-05:00:
  `mvm --backend libvirt destroy` failed because the libvirt session daemon
  was not answering and the run guard refused `mvm`'s internal `systemd-run` call that lacked `TasksMax`,
  `CPUQuota` and `RuntimeMaxSec`.
  A retry at 01:32:01-05:00 found a fresh `virtqemud` answering and destroyed the guest with exit 0:
  `VM validate-windows-job-object-win-custody-1 destroyed`,
  after reporting its shared folder held 108 files.
  Output:
  `keep/guest-setup/mvm-destroy.out`.
- First `mvm list` after destroy at 01:35:02-05:00 failed with the same missing-daemon refusal.
  A fresh `mvm-libvirt-session` unit was started with caps and a ten-second idle timeout,
  and `mvm list` then printed `no VMs found`;
  `mvm list --prefix validate-windows-job-object-win-custody` printed `no VM begins this round's prefix`.
  Outputs:
  `keep/guest-setup/mvm-list-after-destroy-success.out` and
  `keep/guest-setup/mvm-list-prefix-after-destroy-success.out`.
  The unit exited after its idle timeout and `systemctl --user show` reported `LoadState=not-found`.
- No other failure was seen in the candidate build,
  the stand-in build,
  or the nine consumer-boundary runs.

## Runs and observations

### Guest identity and tool versions

Measured inside the guest
(`keep/guest-setup/guest-identity-2.log`):

- OS:
  `Microsoft Windows Server 2025 Standard Evaluation 10.0.26100 build 26100`.
- Memory:
  `6290912` KB visible.
- Processors:
  the domain requests two vCPUs;
  Win32 reports two processor entries with one logical processor each.
- PowerShell:
  `7.7.1` at `C:\pwsh\pwsh.exe`,
  archive SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`.
- Git:
  `git version 2.56.1.windows.2` at `C:\git\cmd\git.exe`,
  archive SHA-256 `61c3b2828a05e801c8b0f70abfd6df3d8af8c25dfd117d96aadb28f6f326f391`.
- Rust:
  rustup-init SHA-256 `0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b`,
  cargo `1.100.1 (3acc79c0c 2026-11-05)`,
  rustc `1.100.1 (20ddd0171 2026-11-25)`,
  rustc `1.77.2 (25ef9e3d8 2024-04-09)`.
- Linker:
  MSVC `14.44.35207`,
  `C:\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64\link.exe` present,
  Windows SDK `10.0.26100.0` present.
- Crate:
  `win-custody-0.1.7.crate` SHA-256 matched the vet report value;
  tag file checksums matched the six values in the pin;
  the published `src/job.rs` LF-normalized SHA-256 matched the tag value.
  Log:
  `keep/guest-setup/setup-source.out`.
- Guest command user:
  `nt authority\system`,
  SID `S-1-5-18` (`keep/upstream-tests/recheck/whoami-user.log`).

### Upstream checks on Windows x64

Published crate,
in `C:\validate\crate\win-custody-0.1.7`:

- `cargo fetch --locked`:
  exit 0;
  log `keep/upstream-tests/fetch/pub-fetch.log`.
- `cargo test --all-targets --locked`:
  exit 101;
  71 passed,
  2 failed,
  1 ignored;
  finished in 5.89 s;
  the two failures are the security tests named under `Deviations, failures and repairs`.
  Log:
  `keep/upstream-tests/logs/published-test-all-targets.log`.
- `cargo test --doc --locked`:
  exit 0;
  six doctests passed;
  finished in 3.16 s.
  Log:
  `keep/upstream-tests/logs/published-test-doc.log`.

CI-equivalent tag checkout,
in `C:\validate\ci-src\Win-Custody.rs-0.1.7`:

- `cargo fetch`:
  exit 0;
  resolved 13 packages in the lock,
  including `win-custody` `0.1.7`,
  `windows-sys` `0.61.2`,
  `windows-link` `0.2.1`,
  and dev closure through `tempfile` `3.27.0`.
  Logs:
  `keep/upstream-tests/fetch/ci-fetch.log` and `keep/upstream-tests/logs/ci-Cargo.lock`.
- `cargo fmt --all -- --check`:
  exit 0;
  log `keep/upstream-tests/logs/ci-fmt.log`.
- `cargo clippy --all-targets -- -D warnings`:
  exit 0;
  log `keep/upstream-tests/logs/ci-clippy.log`.
- `cargo test --all-targets`:
  exit 101;
  71 passed,
  2 failed,
  1 ignored;
  finished in 8.07 s;
  the same two security tests failed.
  Log:
  `keep/upstream-tests/logs/ci-test-all-targets.log`.
- `cargo test --doc`:
  exit 0;
  six doctests passed;
  finished in 0.43 s.
  Log:
  `keep/upstream-tests/logs/ci-test-doc.log`.
- `cargo doc --no-deps` with `RUSTDOCFLAGS=-D warnings`:
  exit 0;
  generated `target\doc\win_custody\index.html`;
  log `keep/upstream-tests/logs/ci-doc.log`.
- `cargo +1.77 check --lib`:
  exit 0;
  downloaded `windows-link` `0.2.1` and `windows-sys` `0.61.2`;
  log `keep/upstream-tests/logs/ci-msrv-1.77-check-lib.log`.
- Overall summary:
  failures `published-test-all-targets,ci-test-all-targets`;
  log `keep/upstream-tests/logs/summary.txt`.

Job-object and launch test results included in both all-targets runs:

- `job::tests::limits_read_back_as_they_were_set`,
  `job::tests::a_cpu_time_limit_between_two_ticks_reads_back_rounded_up`,
  `job::tests::cpu_time_converts_to_whole_ticks_and_back`,
  `job::tests::cpu_time_limits_windows_cannot_count_are_refused`,
  `job::tests::an_empty_limit_set_reads_back_empty`,
  and `job::tests::zero_limits_are_refused_before_the_job_exists` passed.
- `launch::tests::a_child_created_in_a_job_is_a_member_while_still_suspended`,
  `launch::tests::a_child_created_in_a_job_still_receives_its_standard_output`,
  `launch::tests::a_child_in_a_kill_on_close_job_reports_its_exit_code`,
  `launch::tests::a_child_created_in_a_job_dies_when_its_parent_is_killed`,
  `launch::tests::closing_the_job_kills_the_child`,
  `launch::tests::a_full_job_refuses_the_child_instead_of_letting_it_exist_outside`,
  and `launch::tests::supervisor_process_for_the_killed_parent_test` passed.
- `launch::tests::appcontainer_process_reports_its_capability` was ignored
  because the paired test `appcontainer_capability_is_visible_inside_the_child` runs it.

### Stand-in build

- `cargo tree --edges normal` in `C:\validate\standin`:
  exit 0;
  resolved `wc-standin v0.1.0`,
  `win-custody v0.1.7` from the verified crate path,
  `windows-sys v0.61.2`,
  `windows-link v0.2.1`.
  Log:
  `keep/consumer-boundary/standin-build/tree.log`.
- `cargo build --release`:
  exit 0;
  compiled `windows-link`,
  `windows-sys`,
  `win-custody`,
  and `wc-standin` in 6.74 s.
  `wc-standin.exe` SHA-256:
  `7c2f743e034e32dca24a1660b4ee987c5c9b715974bf24a6136c1e2ba4f9f714`.
  Logs:
  `keep/consumer-boundary/standin-build/build-release.log`,
  `keep/consumer-boundary/standin-build/summary.txt`,
  and `keep/consumer-boundary/standin-cargo.lock` under `keep/consumer-boundary/`.
- Build wall time measured by the process tool:
  12 s.
  Output:
  `keep/consumer-boundary/stand-in-build.out`.

### Consumer-boundary results

Nine fresh runs ran at 2026-12-21T03:17:11Z to 03:17:19Z.
Every run's snapshot shows worker,
git,
child,
grandchild,
and any observed descendant alive at the trigger,
and every one ended after the trigger with no survivor.
Every worker log shows `job_assigned` before `git_spawned` and `child_spawned`.
Every worker log ends with `pipe_closed_eof` and `worker_exit`.
The controller summary is `keep/consumer-boundary/controller/controller-summary.txt`;
per-run files are under `keep/consumer-boundary/runs/<ending>-<n>/`.

#### Pipe close

Run 1,
ending start 2026-12-21T03:17:11.806Z:

- worker `wc-standin.exe` pid 5744:
  ended 26 ms after.
- git `git.exe` pid 2192:
  ended 27 ms after.
- child `wc-standin.exe` pid 5624:
  ended 27 ms after.
- grandchild `wc-standin.exe` pid 460:
  ended 27 ms after.
- descendant `conhost.exe` pid 3456:
  ended 28 ms after.
- survivor list:
  none.
- PowerShell session pid 3000 ended after the stop trigger in 28 ms;
  its own `conhost.exe` child pid 4964 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823031624`,
  `git_spawned` at `1797823031695`,
  `child_spawned` at `1797823031699`,
  `grandchild_spawned` at `1797823031714`,
  `pipe_closed_eof` and `worker_exit` at `1797823031805`.

Run 2,
ending start 2026-12-21T03:17:12.599Z:

- worker `wc-standin.exe` pid 1704:
  ended 51 ms after.
- git `git.exe` pid 1148:
  ended 75 ms after.
- child `wc-standin.exe` pid 3336:
  ended 75 ms after.
- grandchild `wc-standin.exe` pid 6032:
  ended 75 ms after.
- descendant `conhost.exe` pid 5232:
  ended 82 ms after.
- survivor list:
  none.
- PowerShell session pid 2188 ended after the stop trigger in 45 ms;
  its own `conhost.exe` child pid 1108 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823032529`,
  `git_spawned` at `1797823032533`,
  `child_spawned` at `1797823032537`,
  `grandchild_spawned` at `1797823032569`,
  `pipe_closed_eof` and `worker_exit` at `1797823032598`.

Run 3,
ending start 2026-12-21T03:17:13.488Z:

- worker `wc-standin.exe` pid 3484:
  ended 40 ms after.
- git `git.exe` pid 5696:
  ended 54 ms after.
- child `wc-standin.exe` pid 5628:
  ended 54 ms after.
- grandchild `wc-standin.exe` pid 4440:
  ended 54 ms after.
- descendant `conhost.exe` pid 832:
  ended 70 ms after.
- survivor list:
  none.
- PowerShell session pid 5876 ended after the stop trigger in 36 ms;
  its own `conhost.exe` child pid 4536 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823033348`,
  `git_spawned` at `1797823033366`,
  `child_spawned` at `1797823033371`,
  `grandchild_spawned` at `1797823033400`,
  `pipe_closed_eof` and `worker_exit` at `1797823033487`.

#### PowerShell normal exit

Run 1,
ending start 2026-12-21T03:17:14.320Z:

- worker `wc-standin.exe` pid 3228:
  ended 114 ms after.
- git `git.exe` pid 4560:
  ended 114 ms after.
- child `wc-standin.exe` pid 1996:
  ended 114 ms after.
- grandchild `wc-standin.exe` pid 1972:
  ended 130 ms after.
- descendant `conhost.exe` pid 3516:
  ended 114 ms after.
- survivor list:
  none.
- PowerShell session pid 1792 exited in 53 ms;
  its own `conhost.exe` child pid 4060 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823034157`,
  `git_spawned` at `1797823034163`,
  `child_spawned` at `1797823034167`,
  `grandchild_spawned` at `1797823034208`,
  `pipe_closed_eof` and `worker_exit` at `1797823034400`.

Run 2,
ending start 2026-12-21T03:17:15.160Z:

- worker `wc-standin.exe` pid 3572:
  ended 75 ms after.
- git `git.exe` pid 4604:
  ended 89 ms after.
- child `wc-standin.exe` pid 1668:
  ended 89 ms after.
- grandchild `wc-standin.exe` pid 4328:
  ended 89 ms after.
- descendant `conhost.exe` pid 2936:
  ended 89 ms after.
- descendant `git.exe` pid 2976,
  child of git pid 4604:
  ended 75 ms after.
- survivor list:
  none.
- PowerShell session pid 3140 exited in 35 ms;
  its own `conhost.exe` child pid 5984 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823035023`,
  `git_spawned` at `1797823035028`,
  `child_spawned` at `1797823035032`,
  `grandchild_spawned` at `1797823035057`,
  `pipe_closed_eof` and `worker_exit` at `1797823035197`.

Run 3,
ending start 2026-12-21T03:17:15.942Z:

- worker `wc-standin.exe` pid 4248:
  ended 90 ms after.
- git `git.exe` pid 4288:
  ended 90 ms after.
- child `wc-standin.exe` pid 3196:
  ended 90 ms after.
- grandchild `wc-standin.exe` pid 2108:
  ended 90 ms after.
- descendant `conhost.exe` pid 3380:
  ended 90 ms after.
- descendant `git.exe` pid 5616,
  child of git pid 4288:
  ended 90 ms after.
- survivor list:
  none.
- PowerShell session pid 1876 exited in 72 ms;
  its own `conhost.exe` child pid 5516 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823035813`,
  `git_spawned` at `1797823035818`,
  `child_spawned` at `1797823035821`,
  `grandchild_spawned` at `1797823035861`,
  `pipe_closed_eof` and `worker_exit` at `1797823035998`.

#### External PowerShell kill

Run 1,
ending start 2026-12-21T03:17:16.669Z,
inner PowerShell pid 3856 killed with `Stop-Process -Force` from the controller:

- worker `wc-standin.exe` pid 5016:
  ended 77 ms after.
- git `git.exe` pid 5464:
  ended 99 ms after.
- child `wc-standin.exe` pid 5752:
  ended 77 ms after.
- grandchild `wc-standin.exe` pid 6008:
  ended 77 ms after.
- descendant `conhost.exe` pid 4432:
  ended 99 ms after.
- descendant `git.exe` pid 5204,
  child of git pid 5464:
  ended 99 ms after.
- survivor list:
  none.
- PowerShell session exit recorded in 63 ms;
  its own `conhost.exe` child pid 1116 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823036591`,
  `git_spawned` at `1797823036596`,
  `child_spawned` at `1797823036601`,
  `grandchild_spawned` at `1797823036642`,
  `pipe_closed_eof` and `worker_exit` at `1797823036711`.

Run 2,
ending start 2026-12-21T03:17:17.405Z,
inner PowerShell pid 5816 killed:

- worker `wc-standin.exe` pid 2008:
  ended 67 ms after.
- git `git.exe` pid 5864:
  ended 67 ms after.
- child `wc-standin.exe` pid 668:
  ended 67 ms after.
- grandchild `wc-standin.exe` pid 5524:
  ended 67 ms after.
- descendant `conhost.exe` pid 4972:
  ended 68 ms after.
- descendant `git.exe` pid 4912,
  child of git pid 5864:
  ended 68 ms after.
- survivor list:
  none.
- PowerShell session exit recorded in 40 ms;
  its own `conhost.exe` child pid 2448 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823037318`,
  `git_spawned` at `1797823037322`,
  `child_spawned` at `1797823037325`,
  `grandchild_spawned` at `1797823037383`,
  `pipe_closed_eof` and `worker_exit` at `1797823037421`.

Run 3,
ending start 2026-12-21T03:17:18.096Z,
inner PowerShell pid 4104 killed:

- worker `wc-standin.exe` pid 2012:
  ended 27 ms after.
- git `git.exe` pid 1352:
  ended 27 ms after.
- child `wc-standin.exe` pid 2636:
  ended 27 ms after.
- grandchild `wc-standin.exe` pid 3852:
  ended 50 ms after.
- descendant `conhost.exe` pid 3528:
  ended 50 ms after.
- descendant `git.exe` pid 4740,
  child of git pid 1352:
  ended 27 ms after.
- survivor list:
  none.
- PowerShell session exit recorded in 26 ms;
  its own `conhost.exe` child pid 2384 was not tracked in the job.
- Worker log:
  `job_assigned` at `1797823038012`,
  `git_spawned` at `1797823038016`,
  `child_spawned` at `1797823038019`,
  `grandchild_spawned` at `1797823038053`,
  `pipe_closed_eof` and `worker_exit` at `1797823038104`.

### What the runs rest on

- Every run recorded `job_assigned` before `git_spawned` and `child_spawned` in `worker.log`.
- Every snapshot listed the worker,
  git,
  child,
  grandchild,
  and observed descendant processes alive at the trigger.
- Every run's worker logged `pipe_closed_eof` and `worker_exit` after the ending,
  including the external kill runs where the worker saw the closed pipe and exited normally.
- No worker-tree process survived any of the nine endings.
  The slowest observed end time in the nine runs was 130 ms.
- After the matrix,
  `Get-Process wc-standin,git,pwsh -ErrorAction SilentlyContinue` printed no process;
  output `keep/consumer-boundary/post-matrix-process-scan.out`.
- The worker is a made-up stand-in for this validation,
  not the shipped `async-prompt` worker;
  its pipe is a .NET `NamedPipeServerStream`,
  not the final PowerShell hook's pipe implementation.

### Survivors and cleanup

- Survivors:
  none in any of the nine runs.
- The guest was destroyed by name at 2026-12-21T06:32:01Z with
  `mvm --backend libvirt destroy validate-windows-job-object-win-custody-1`;
  it printed `VM validate-windows-job-object-win-custody-1 destroyed`.
- After destroy,
  `mvm --backend libvirt list` printed `no VMs found`,
  and `mvm --backend libvirt list --prefix validate-windows-job-object-win-custody`
  printed `no VM begins this round's prefix`.
  Host VM folder for the guest was absent.
- The private unit `validate-win-custody-virtqemud.service` was stopped earlier
  and `systemctl --user show` reported `LoadState=not-found`.
- The private runtime folder `/run/user/1000/wc1` was removed.
- The fresh `mvm-libvirt-session` unit started only for the final list check exited after its ten-second idle timeout,
  was collected,
  and `systemctl --user show` reported `LoadState=not-found`.
- No process of this run's stand-in,
  worker,
  git or PowerShell harness remained.

## Evidence limits and what was not done

- Only one finalist,
  `win-custody` `0.1.7`,
  was validated here.
  No scoring,
  weighting,
  sensitivity,
  ranking or recommendation ran,
  and no comparison with another finalist is made.
- The guest was Windows Server 2025 Standard Evaluation build 26100 x64,
  PowerShell 7.7.1,
  Git 2.56.1 and rustc 1.100.1 with MSVC 14.44.35207.
  The owner's workstation could use another Windows build,
  Git version or PowerShell build.
- The guest command token was `nt authority\system`,
  not the ordinary interactive user token of the owner's shell.
  That difference caused the two security-test failures,
  and no attempt was made to create a separate user or to run cargo under one.
- The candidate's two failing tests were diagnosed but not fixed;
  they are in the security module and not in the job-object path.
  The default CI-equivalent suite therefore exited 101 on Windows x64 in this guest.
- `setup-buildtools.ps1` was interrupted by the `mvm exec` 90-second status timeout;
  the Build Tools workload was installed and `link.exe` verified,
  but the planned `vc_redist.x64.exe` install step did not run.
- Setup command durations were not measured individually.
  The guest create attempts,
  upstream test run,
  stand-in build and consumer matrix durations are stated where observed.
- The start-to-assignment race was not probed:
  the stand-in calls `assign_current_process` before opening the pipe or starting any child.
- The external PowerShell kill was `Stop-Process -Id <pid> -Force`
  (`TerminateProcess`) from another PowerShell process,
  not a console control event or a terminal close.
  No real Windows Terminal or OVS console host was driven.
- The consumer test used a dirty submodule so `git status --porcelain=v2`
  could print a submodule line and start git's children.
  The individual git child command lines were not captured,
  but observed `git.exe` descendants were tracked and ended.
- The session's own `conhost.exe` child was listed in snapshots as not tracked in the worker job;
  its exact end time was not measured separately.
- The shared libvirt session memory cap changed from 10 GiB to 47 GiB between 21:56 and 21:59;
  this run did not change it and does not know which other run did.
- `mvm list` failed twice because no session daemon answered and the run guard refused `mvm`'s internal `systemd-run`;
  the final check succeeded through a capped transient `mvm-libvirt-session` unit that exited by itself.
- The owner's full upstream GitHub runner environment,
  cross-target checks and release workflow were not run;
  the omitted suites and their reasons are listed under `Execution manifest`.
- No second-vendor or second-agent reviewer checked this record.
  The record is unapproved and non-final.

## Terminal state of this record

- Finalist validation for `win-custody` `0.1.7` on Windows x64:
  source checksums verified;
  upstream `cargo test --all-targets` ran twice and failed two security tests
  that are unrelated to the job-object path and caused by the guest's SYSTEM token;
  all other CI checks passed;
  the stand-in built against the published crate;
  the nine consumer-boundary runs had no worker-tree survivor after pipe close,
  PowerShell normal exit or external PowerShell kill;
  the guest was destroyed and no process or unit of the run remained.
- Recommendation:
  none.
- Score:
  not applicable.
- The project declares completion (rule `SGO`).

[vet]: ../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
[design]: ../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[o]: ../../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md
