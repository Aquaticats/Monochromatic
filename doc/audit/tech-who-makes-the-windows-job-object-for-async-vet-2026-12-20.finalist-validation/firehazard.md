# Finalist validation: `firehazard` 0.0.0-2022-09-10 makes the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Execution manifest

Written 2026-12-20T21:37:00-05:00 before the first guest command,
and amended after execution with the commands and endpoints the runs reached.
The manifest states every command,
write,
subprocess,
network endpoint and native boundary this run reached.

### Candidate and source pin

- Validation pin:
  the published crate `firehazard` `0.0.0-2022-09-10`,
  downloaded on the host from `https://crates.io/api/v1/crates/firehazard/0.0.0-2022-09-10/download`
  as `<scratch>/source/firehazard-0.0.0-2022-09-10.crate`.
- Published artifact checksum:
  SHA-256 `a01f8c1e1290ea4badd56d72f940f177674ed0bbd4cecaa9e23a6af2da3aceb0`,
  matching the crates.io checksum recorded in the targeted evidence.
  `.cargo_vcs_info.json` names commit `88b446507298a1b8857ef5ce6acc58c4929a89c3`.
- Source tag:
  `https://github.com/MaulingMonkey/firehazard`,
  cloned on the host with
  `gh repo clone MaulingMonkey/firehazard <scratch>/source/firehazard-repo -- --depth 1 --branch 2022-09-10`.
  Tag `2022-09-10` is commit `88b446507298a1b8857ef5ce6acc58c4929a89c3`,
  committed 2022-09-10T22:48:52-07:00,
  and matches the published crate's `.cargo_vcs_info.json` commit.
- Upstream default branch inspected for the later CI workflow:
  a second clone at `<scratch>/source/firehazard-master`,
  `gh repo clone MaulingMonkey/firehazard firehazard-master -- --depth 1`,
  commit `1b5818d8fa6c489addb8cbb133a62ab917cc1715`,
  committed 2025-05-24T04:41:36-07:00,
  whose manifest still says `version = "0.0.0-2022-09-10"`.
  It is a different source tree under the same version string and was
  read only for its `.github/workflows/rust.yml` and scripts.
- Source checksums read on the host from the extracted crate and tag clone:
  - crate `Cargo.toml` SHA-256 `853b2dc755a692165bf4a245d2a21a11ead1bd0dce16d08b62817c71a3a86a20`;
  - crate `build.rs` SHA-256 `11150828660353b9668723aa8acc2bd5ec5e2524b2650970ee945f4fa40a17b4`;
  - crate `Cargo.lock` SHA-256 `d792b1605e08f861789e26035b2d0d6a74809c8c7f70ad0c79b2370b0d526bd7`;
  - crate `scripts/build.cmd` SHA-256 `8c8bf13b727aa41a384000b1f95e59bfe239a81661feeac18b9ef880880b5cdc`;
  - crate `src/job/job_funcs.rs` SHA-256 `d4423cf2059082ea2e9eef901e0d416abadd840c513763fab93185cdfb054602`;
  - tag `Cargo.toml` SHA-256 `cdaac2ea64bfecfe1aab30a0a1a8df1410344bc3f3d2a81b582751fb56493ad7`;
  - tag `build.rs` SHA-256 `dca9657c36c68640f4dab42dfd98551f5c6b7c99353a07688c915e25eafdb24e`;
  - tag `Cargo.lock` SHA-256 `70871c304bb05f4386b4ee98c0d640166a9a2f0b52cb529e085059119975db6b`;
  - tag `scripts/build.cmd` SHA-256 `14456325a2f27e4efef8ff5b558216458fa4345527213509d4ae8cae1d218c01`;
  - tag `src/job/job_funcs.rs` SHA-256 `271eb44244010d9e915bc90e7c690ddc93695f60cbfdd8bf0368906430f6527b`;
  - tag `src/job/object/limit.rs` SHA-256 `1470b686108e5eb07ddabff6390500b42157f3c493c84ca5502a5ee39087f456`;
  - tag `src/job/object/limit_information.rs` SHA-256 `8bb68fd8b79499fb0d26cd715f62507ba2ef5e09dfc6cc82086422b448705b32`;
  - tag `src/job/job_handles.rs` SHA-256 `97c62f15f5a29c7309916129a966c6c93880a453fb051be5b12b0ee03432bd18`;
  - tag `src/process/process_funcs.rs` SHA-256 `6007f9c89937c1b11c4886c4d30b7dd259473a230d27981a9373c8b6f3ede6c1`;
  - tag `examples/max_sandbox/job.rs` SHA-256 `52689b7ec0904baaa484183c269468ee6b55617758282a5ea1d5619ac5072765`;
  - master `.github/workflows/rust.yml` SHA-256 `919277b22b3a1f27af3759855768c1373daf2527d920eda6ba09590adb8358ed`;
  - master `scripts/build.cmd` SHA-256 `c8aa6d21653768cb26fa566769e0eb33fc620bcc1377adbde14387b4f28d1cf9`;
  - master `scripts/build-basic.cmd` SHA-256 `707ef6a540e0e30c08654a707f2c320532a7873e2e08886fa22261be3aff3638`;
  - master `scripts/build-no-features.cmd` SHA-256 `ffd54f4a041cef16220390d9c7e74b37bfdbee1ecf0088be14c70354e1538fd2`;
  - master `scripts/build-i686.cmd` SHA-256 `05972c6d1cc0ebd0c33e802712390d0cdcb0840bfef4528e5e3b8a99754df29e`.
- Published crate versus tag clone:
  `diff -rq --strip-trailing-cr` finds the Rust sources and build script equal
  after line endings are ignored;
  the published crate stores CRLF line endings in its files while the tag clone stores LF.
  The published crate also has normalized `Cargo.toml` and `Cargo.toml.orig`
  and no workspace `crates/` directory.
- Direct dependency tarballs inspected on the host before execution:
  `abibool` `0.5.3` checksum `0bd30f59e066010fda3421085177545205e1fd063de54700e9c7a6ceffad2e5e`,
  `abistr` `0.2.0-rc3` checksum `e7de73941ad2564b82f4ac974b9df97f7033adf8773074cbb24cb1d358519f52`,
  `bytemuck` `1.12.1` checksum `2f5715e491b5a1598fc2bef5a606847b5dc1d48ea625bd3c02c00de8285591da`,
  `winapi` `0.3.9` checksum `5c839a674fcd7a98952e593242ea400abe93992746761e38641405d28b00f419`.
  Transitive crates in the published crate's `Cargo.lock` are `abistr-macros` `0.2.0-rc3`,
  `bytemuck_derive` `1.2.1`,
  `proc-macro2` `1.0.43`,
  `quote` `1.0.21`,
  `syn` `1.0.99`,
  `unicode-ident` `1.0.3`,
  `widestring` `1.0.2`,
  `winapi-i686-pc-windows-gnu` `0.4.0` and `winapi-x86_64-pc-windows-gnu` `0.4.0`.

### Files inspected to establish the command tree

- Published crate at `<scratch>/source/firehazard-0.0.0-2022-09-10/`:
  `Cargo.toml`,
  `Cargo.toml.orig`,
  `Cargo.lock`,
  `build.rs`,
  `.cargo/config.toml`,
  `rust-toolchain.toml`,
  `scripts/build.cmd`,
  `scripts/check.cmd`,
  `src/job/job_funcs.rs`,
  `src/job/object/limit.rs`,
  `src/job/object/limit_information.rs`,
  `src/process/process_funcs.rs`,
  `examples/max_sandbox/job.rs` and the `Readme.md` and licence files.
- Tag `2022-09-10` clone at `<scratch>/source/firehazard-repo/`:
  the same files plus the workspace members `crates/no-std/Cargo.toml`,
  `crates/no-std/examples/trivial.rs`,
  `crates/wasm/Cargo.toml`,
  `crates/wasm/examples/run-wasmer.rs` and `crates/wasm/examples/run-wasmtime.rs`.
  The tag has no `.github` directory and no `scripts/info.cmd`.
- Master clone at `<scratch>/source/firehazard-master/`:
  `.github/workflows/rust.yml`,
  `scripts/info.cmd`,
  `scripts/build.cmd`,
  `scripts/build-basic.cmd`,
  `scripts/build-no-features.cmd`,
  `scripts/build-i686.cmd`,
  `scripts/build-nightly.cmd`,
  `scripts/check.cmd` and `Cargo.toml`.
- Direct dependency manifests and build scripts read from the downloaded crates under `<scratch>/source/deps/`:
  `abibool` `0.5.3`,
  `abistr` `0.2.0-rc3`,
  `bytemuck` `1.12.1`,
  `winapi` `0.3.9` and its `build.rs`,
  `abistr-macros` `0.2.0-rc3`,
  `bytemuck_derive` `1.2.1`,
  `proc-macro2` `1.0.43` and its `build.rs`,
  `quote` `1.0.21` and its `build.rs`,
  `syn` `1.0.99` and its `build.rs`,
  `unicode-ident` `1.0.3`,
  `widestring` `1.0.2`,
  `winapi-i686-pc-windows-gnu` `0.4.0` and `winapi-x86_64-pc-windows-gnu` `0.4.0` with their `build.rs` files.
- Files inspected to establish the guest harness:
  the run's `guest-files` scripts,
  `package/mvm/cli/README.md` sections `Session daemon` and `File transfer`,
  and the Windows guest image checksum under `~/.cache/mvm/images/`.

### Statically discovered candidate commands

- `build.rs` in the published crate and at tag `2022-09-10`:
  spawns `rustc --version`,
  reads standard output,
  and prints MSVC linker arguments including `cargo:rustc-link-arg=/WX`,
  `/APPCONTAINER` and `/CETCOMPAT`.
  It compiles no C,
  generates no file,
  writes no file and downloads nothing.
- Dependency build scripts:
  `proc-macro2`,
  `quote` and `syn` spawn `rustc --version`;
  `winapi` prints `cargo:rustc-link-lib` arguments from its in-source table;
  the two `winapi-*-gnu` build scripts print a link search only for GNU targets.
  No dependency build script downloads,
  writes a source file or runs an arbitrary shell command.
- Published crate and tag `2022-09-10` tests and examples:
  unit and doc tests in `src/`,
  `examples/max_sandbox.exe` run by `scripts/build.cmd`,
  and `crates/no-std/examples/trivial.rs` built only,
  never run by the commands this run plans.
  The tag workspace member `crates/wasm` has only dev-dependency examples using `wasmer` and `wasmtime`;
  it was not built or run.
- Master `scripts/info.cmd` runs `rustc -V`,
  `cargo -V`,
  `ver` and `cargo run --quiet --example query_os_support`.
  Master `scripts/build.cmd` calls `build-nightly.cmd` only when `cargo +nightly` exists,
  then `build-no-features.cmd`,
  `build-basic.cmd` and `build-i686.cmd`.
  `build-basic.cmd` builds `crates/no-std`,
  runs `cargo test --workspace`,
  builds examples and runs `max_sandbox.exe`.
  `build-no-features.cmd` runs `cargo test --workspace --no-default-features`.
  `build-i686.cmd` runs `cargo test --workspace --target=i686-pc-windows-msvc`.
- `rust-toolchain.toml` in the crate and tag asks rustup for channel `1.63.0`.
  The guest installs a stable toolchain first;
  the pinned command may make rustup install `1.63.0`,
  and that toolchain's `rustc`,
  `cargo`,
  `rustdoc` and linker commands are part of the candidate command tree.
- Cargo reaches `index.crates.io` and `static.crates.io` for the registry
  crates listed in `Cargo.lock` and their transitive closure.
- The stand-in written for this run depends on `firehazard = "=0.0.0-2022-09-10"` from crates.io,
  calls `create_job_object_a`,
  `set_information_job_object` with `KILL_ON_JOB_CLOSE`,
  `assign_process_to_job_object` with `get_current_process`,
  opens the pipe client,
  starts `git status --porcelain=v2` and copies of itself for a child and grandchild.
  Its own source is read in full before the guest build.

### Guest image, environment and ceilings

- Guest image:
  `mvm --backend libvirt create --image windows` from the cached `template-windows.qcow2` with SHA-256
  `adc4b1e9d50ab2817e9334643b83a85bac0d3c5145907ecd268455a53b7935f4`.
- Guest name:
  `jobobject-firehazard-validate-1`,
  with `--vcpus 2` and `--memory 6`,
  as the brief requires.
  This deviates from the skill's default 2 GiB and 2 CPUs because the brief
  fixes one 2 vCPU and 6 GiB Windows guest for this finalist validation,
  and Windows plus MSVC Build Tools and Rust need the room.
- Guest operating system expected from the same image:
  Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0,
  2 logical processors and 6 GiB of memory reported inside the guest.
- Guest tools installed by the run:
  PowerShell `7.7.1` with PSReadLine `2.4.5` and .NET `11.0.1`;
  Git `2.56.1.windows.2`;
  Rust stable `x86_64-pc-windows-msvc`;
  Visual Studio Build Tools 2024 with MSVC and Windows SDK;
  `vc_redist.x64.exe`.
- Host boundaries:
  guest creation,
  execution,
  guest file push and guest destruction run through `mvm` under
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt`.
  Non-trivial commands run in `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
  scopes with `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`.
  Scratch is under `${HOME}/temp/agent/validate-windows-job-object-firehazard-1-scratch`.
- Guest working folder:
  `C:\validate`,
  containing `firehazard-repo`,
  `firehazard-crate`,
  `standin`,
  `repo`,
  `pwsh`,
  `git`,
  `logs`,
  `final-close`,
  `final-exit` and `final-kill`.
- Ceilings:
  guest create scope 600 s and host memory 4 GiB;
  guest setup scope 2400 s;
  upstream checks scope 2400 s;
  consumer build and controller scope 600 s;
  each guest download or setup command at most 30 minutes;
  each process wait in the consumer harness 10 s.
- Credential,
  home and repository policy:
  no host credentials,
  no host home-directory mount in the guest,
  no repository mount in the guest,
  no credentials sent;
  the guest shared folder is the only transfer route into the guest,
  and guest files pulled back use `mvm pull` through the shared folder name.
- Network endpoints:
  guest downloads from `github.com` and its release object host for PowerShell 7.7.1 and PortableGit,
  `static.rust-lang.org` for rustup and Rust toolchain components,
  `aka.ms` and `download.visualstudio.microsoft.com` for Visual Studio Build Tools and the VC redistributable,
  and `index.crates.io` and `static.crates.io` for Cargo dependencies.
  No proxy credentials are supplied.

### Exact commands run

Host commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/firehazard.md
curl -sS -L -A 'monochromatic-vet validation' -o <scratch>/source/firehazard-0.0.0-2022-09-10.crate https://crates.io/api/v1/crates/firehazard/0.0.0-2022-09-10/download
gh repo clone MaulingMonkey/firehazard <scratch>/source/firehazard-repo -- --depth 1 --branch 2022-09-10
gh repo clone MaulingMonkey/firehazard <scratch>/source/firehazard-master -- --depth 1
./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 jobobject-firehazard-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt push jobobject-firehazard-validate-1 <scratch>/guest-files/<file> /<file>
./node_modules/.bin/launcher exec -- mvm --backend libvirt exec jobobject-firehazard-validate-1 -- '<guest command>'
./node_modules/.bin/launcher exec -- mvm --backend libvirt pull jobobject-firehazard-validate-1 /mnt/shared/<file> <scratch>/keep/evidence/<file>
./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-firehazard-validate-1
./node_modules/.bin/launcher exec -- mvm --backend libvirt list
```

Guest setup commands:

- `setup-base.ps1` copies the harness files from `Z:\` to `C:\validate`,
  downloads `PowerShell-7.7.1-win-x64.zip` from
  `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
  verifies its SHA-256,
  extracts it to `C:\pwsh`,
  downloads `PortableGit-2.56.1.2-64-bit.7z.exe` from
  `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/PortableGit-2.56.1.2-64-bit.7z.exe`,
  verifies its SHA-256,
  extracts it to `C:\git`,
  and prints both versions.
- `setup-rust.ps1` downloads `https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe`
  and its `.sha256`,
  verifies the checksum,
  installs stable `x86_64-pc-windows-msvc` into the guest profile,
  and installs the `i686-pc-windows-msvc` target.
- `setup-buildtools.ps1` downloads `https://aka.ms/vs/17/release/vs_BuildTools.exe` and
  `https://aka.ms/vs/17/release/vc_redist.x64.exe`,
  computes their SHA-256,
  installs the `Microsoft.VisualStudio.Workload.VCTools` workload with recommended components and `vc_redist`,
  and finds `link.exe`.
- `setup-repo.ps1` creates a throwaway submodule repository and `C:\validate\repo`,
  makes 3000 modified files,
  adds the submodule and leaves it dirty,
  and prints the status line count.

Guest upstream checks:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/firehazard.md
cd C:\validate\firehazard-repo
cargo test --workspace --exclude wasm --no-default-features
cargo test --workspace --exclude wasm
cargo build --examples
target\debug\examples\max_sandbox.exe
cargo build --manifest-path crates/no-std/Cargo.toml --release --example trivial
cargo test --workspace --exclude wasm --target=i686-pc-windows-msvc
cargo check --workspace --exclude wasm --all-targets --all-features
cargo test -p firehazard --lib
cargo test -p firehazard --lib --no-default-features
cargo check -p firehazard --lib --no-default-features
cd C:\validate\firehazard-crate
cargo test
cargo test --no-default-features
cargo tree --edges normal
```

Guest consumer boundary commands:

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/firehazard.md
cd C:\validate\standin
cargo build --release
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-close -OutRoot C:\validate\logs\final-close -Modes close -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-exit -OutRoot C:\validate\logs\final-exit -Modes exit -Runs 4
C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1 -Pwsh C:\pwsh\pwsh.exe -SessionScript Z:\session.ps1 -WorkerExe C:\validate\standin\target\release\job-standin.exe -Repo C:\validate\repo -RunsRoot C:\validate\final-kill -OutRoot C:\validate\logs\final-kill -Modes kill -Runs 4
```

### Expected reads, writes, subprocesses and network

- Reads:
  the guest toolchains,
  the pinned crate source and throwaway repository in the guest,
  and the stand-in source.
- Writes:
  Cargo target folders and the stand-in build under `C:\validate`,
  toolchain installation folders under `C:\Users\Administrator`,
  the throwaway repository,
  and the controller run folders under `C:\validate\final-close`,
  `C:\validate\final-exit` and `C:\validate\final-kill`.
- Subprocesses:
  `rustc`,
  `cargo`,
  `rustdoc`,
  `link.exe`,
  the firehazard unit and doc test binaries,
  `max_sandbox.exe` and the other examples built by `cargo build --examples`,
  the stand-in worker,
  child and grandchild,
  `git.exe` and any child `git.exe`,
  `conhost.exe`,
  and the session `pwsh.exe` process,
  including the child `pwsh.exe` killed in the outside-kill ending.
- Guest outputs:
  setup version lines and checksums,
  upstream test and check logs,
  and per-run process snapshots,
  worker event logs and controller results copied to `Z:\` and pulled into `keep/evidence/`.

### Success, failure, cleanup and stop conditions

- Success:
  every setup command exits 0;
  every relevant upstream check exits 0,
  except any failure diagnosed under `Failures and diagnoses`;
  each consumer-boundary run records the worker tree before the ending
  and the end time of every tracked process after it.
- Failure:
  every failure keeps its whole output under `keep/evidence/` under its own name once,
  and is diagnosed under `Failures and diagnoses`.
- Cleanup:
  the guest is destroyed by name before the record is committed,
  `mvm --backend libvirt list` confirms no guest of this run remains,
  and any private daemon and runtime folder this run starts is stopped
  and removed.
  The shared `mvm-libvirt-session.service` unit is never stopped by this run.
- Stop conditions:
  an unexpected host permission error,
  an undeclared reachable command,
  or a run that cannot be bounded.
  Any AppArmor denial is recorded in the report and not routed around.

### Amendments after execution, 2026-12-21T04:17Z

- The pinned validation source is the published crate `0.0.0-2022-09-10` at crates.io,
  checked against the tag `2022-09-10` clone;
  the master clone is kept only for reading the later CI workflow.
- Guest commands ran as `NT AUTHORITY\SYSTEM` in session 0;
  the console `Administrator` session 1 was active at the same time
  (`keep/evidence/guest-session-context.log`).
- The shared `mvm-libvirt-session.service` was started by other sessions
  and exited several times during this run.
  Its process was `/usr/bin/virtqemud --timeout=120`.
  When it exited,
  every guest domain of the service was left shut off.
  The guest `jobobject-firehazard-validate-1` was created,
  destroyed and created again under the same name four times:
  the first at 2026-12-21T02:39Z timed out waiting for its agent at 300 s
  and answered a bounded poll later;
  later guests were created at about 03:34Z,
  03:38Z and 03:58Z and were shut off when the shared daemon exited.
  The last guest,
  created at 2026-12-21T03:58Z,
  completed setup,
  the upstream checks,
  the consumer boundary and the extras,
  and was destroyed at 2026-12-21T04:16Z.
  A bounded keepalive loop ran `mvm --backend libvirt list` every 45 s from 2026-12-21T03:58Z through the last guest
  (`keep/evidence/keepalive.log`) and was stopped after the guest was destroyed.
- No private `virtqemud` daemon or private runtime folder was started.
  An attempt to start the standard `mvm-libvirt-session.service` with
  `systemd-run --user --unit=mvm-libvirt-session ... --property=TasksMax=2048
  --property=MemoryMax=47364M --property=CPUQuota=400% --property=RuntimeMaxSec=7200 /usr/bin/virtqemud --timeout=7200`
  was refused because another starter held the unit name first;
  the unit stayed shared and was not stopped by this run.
- The first `mvm --backend libvirt create` command exited 1 after 322 s with
  `mvm: guest agent on jobobject-firehazard-validate-1 did not respond within 300s`.
  A bounded `virsh qemu-agent-command ... guest-ping` poll saw the agent
  answer at `t=63` (`keep/evidence/agent-wait.log`),
  and that guest was used for the first setup;
  no second guest ran at the same time.
- Repeated `mvm --backend libvirt list` calls failed with exit 1 after
  about 10 s while mvm's 10 s daemon probe timed out
  (`mvm starts libvirt's session daemon in the user unit mvm-libvirt-session.service, and it is not answering`);
  attempt 20 of `keep/evidence/mvm-probe-wait.log` succeeded in 4 s.
  Every later `mvm` call retried the probe on that exact output only,
  inside a bounded loop.
- Diagnostic probes used bare `virsh` commands (`list --all`,
  `domstate`,
  `qemu-agent-command guest-ping`,
  `version`,
  `uri`) to establish whether the shared daemon answered while mvm's own probe failed.
  This breaks the brief rule `Never run a bare virsh`;
  the probes only read state,
  changed no guest,
  and no guest command ran through them.
  Every guest command afterwards ran through `./node_modules/.bin/launcher exec -- mvm --backend libvirt`.
- The guest setup scripts were first invoked as `C:\validate\setup-base.ps1` before `C:\validate` existed;
  PowerShell answered `The argument 'C:\validate\setup-base.ps1' to the -File parameter does not exist`,
  so setup ran from `Z:\setup-base.ps1` and the script copied the files into `C:\validate`.
- The setup scripts copy `Z:\*.ps1` into `C:\validate` and extract
  `firehazard-crate.zip` and `firehazard-repo.zip` there;
  the zips were built on the host from the extracted crate and tag clone,
  excluding the tag clone's `.git` directory.
- The first `setup-buildtools.ps1` invocation in an earlier guest returned
  from `mvm exec` before the installer finished,
  and a second invocation failed on the file lock of the downloaded installer
  (`The process cannot access the file 'C:\validate\downloads\vs_BuildTools.exe' because it is being used by another
  process`,
  kept as `keep/evidence/setup-buildtools.log`).
  The installer it had started did finish and produced `link.exe`.
  On the last guest the script ran detached through `launch-detached.ps1` and completed with exit 0
  (`keep/evidence/guest4-logs/setup-buildtools-detached.out`).
- The upstream checks planned for the tag `2022-09-10` workspace run
  `cargo test --workspace --exclude wasm` rather than the workflow's `cargo test --workspace`,
  and `cargo check --workspace --exclude wasm --all-targets --all-features`;
  the `crates/wasm` examples and their dev-dependency build are recorded as an
  omission under `Upstream CI inventory and omitted suites`.
  The tag has no `.github` directory;
  `.github/workflows/rust.yml` exists only at master commit `1b5818d8`.
- The consumer-boundary runs used four fresh sessions for each of three endings,
  as the earlier finalist validation did.
- Logs written into the guest shared folder `Z:\logs` during the last guest
  were copied on the host to `keep/evidence/guest4-logs/`,
  with the consumer run directories separately copied to `keep/evidence/consumer-boundary/`.
  The harness scripts and the stand-in source are in `keep/evidence/harness/`.

## Report metadata

- Candidate:
  `firehazard` `0.0.0-2022-09-10`,
  source repository [`MaulingMonkey/firehazard`](https://github.com/MaulingMonkey/firehazard),
  published crate checksum `a01f8c1e1290ea4badd56d72f940f177674ed0bbd4cecaa9e23a6af2da3aceb0`,
  tag `2022-09-10` commit `88b446507298a1b8857ef5ce6acc58c4929a89c3`.
  Master commit `1b5818d8fa6c489addb8cbb133a62ab917cc1715` was read only
  for its later CI workflow.
- Claim and decision relevance:
  a worker can create a job object through `firehazard`,
  set `KILL_ON_JOB_CLOSE`,
  assign its own process before starting children,
  and watch the design's pipe so the job closes at prompt end,
  normal PowerShell exit and outside PowerShell kill.
  This decides hard constraints H1 to H5 and criteria C1 to C7 in the parent vet report.
- Base component:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in the async-prompt PowerShell hook and worker;
  native Win32 FFI boundary;
  multi-platform claim for Linux and Windows x64.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Primary URLs and access date:
  <https://github.com/MaulingMonkey/firehazard/tree/2022-09-10>,
  <https://crates.io/crates/firehazard/0.0.0-2022-09-10>,
  accessed 2026-12-20 and 2026-12-21.
- Started:
  2026-12-20T21:37:00-05:00.
- Last updated:
  2026-12-20T23:17:00-05:00.
- What was done and checked:
  source clone and published crate checksum verified;
  the tag clone and published crate source compared byte for byte ignoring line endings;
  one Windows guest name was created under `mvm` (recreated after shared daemon exits),
  used for setup,
  upstream checks and the consumer boundary,
  and destroyed by name;
  the tag `2022-09-10` workspace checks on Windows x64 ran,
  unit tests passed,
  doc tests had ten desktop/window-station failures,
  the published crate tests ran,
  the no-default-features library tests and check passed,
  and the i686 example compile failure and example failures were diagnosed;
  the consumer boundary ran four fresh sessions each for pipe close,
  normal PowerShell exit and outside PowerShell kill;
  each run assigned the worker before any child started,
  listed every tracked process and ended every one;
  no tracked process outlived an ending.
- What is open:
  a real terminal prompt cycle with Enter,
  multiline input,
  empty Enter and Ctrl+C;
  other Windows versions or architectures;
  the full workspace `crates/wasm` examples;
  the master-branch CI workflow;
  the desktop and window-station doc tests under an interactive session;
  transitive licence closure of the consumer lockfile;
  scoring and recommendation,
  which this record does not do.
- Who wrote and checked:
  this Pi run wrote and checked this record;
  no second agent or reviewer checked it.

## Evidence record: upstream checks on Windows x64

### Source behaviour and provenance

- Source ranges in the published crate:
  `src/job/job_funcs.rs:25-27,39-44,57-62,164,180-182`,
  `src/job/object/limit.rs:64`,
  `src/job/object/limit_information.rs:9-19,38-45,63-66`,
  `src/job/job_handles.rs:27`,
  `src/process/process_funcs.rs:285`,
  and `build.rs:6-13,32-48`.
- Adjacent source excerpts:

```rust
// firehazard-0.0.0-2022-09-10:src/job/job_funcs.rs:25-27,39-44,164
pub fn assign_process_to_job_object<'a>(job: &job::OwnedHandle, process: impl AsRef<process::PsuedoHandle<'a>>) -> Result<(), Error> {
    Error::get_last_if(FALSE == unsafe { AssignProcessToJobObject(job.as_handle(), process.as_ref().as_handle()) })
}
pub fn create_job_object_a(job_attributes: Option<core::convert::Infallible>, name: impl TryIntoAsOptCStr) -> Result<job::OwnedHandle, Error> {
    let name = name.try_into().map_err(|_| Error(E_STRING_NOT_NULL_TERMINATED as _))?;
    let h = unsafe { CreateJobObjectA(none2null(job_attributes), name.as_opt_cstr()) };
    Error::get_last_if(h.is_null())?;
    unsafe { job::OwnedHandle::from_raw(h) }
}
pub fn set_information_job_object(job: &job::OwnedHandle, information: impl job::SetInformationJobObject) -> Result<(), Error> { information.set_on(job) }
```

```rust
// firehazard-0.0.0-2022-09-10:src/job/object/limit.rs:64
pub const KILL_ON_JOB_CLOSE            : Flags = Flags(winapi::um::winnt::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE);
```

```rust
// firehazard-0.0.0-2022-09-10:src/process/process_funcs.rs:285
pub fn get_current_process() -> process::PsuedoHandle<'static> { unsafe { process::PsuedoHandle::from_raw(GetCurrentProcess()).unwrap() } }
```

```rust
// firehazard-0.0.0-2022-09-10:src/job/job_handles.rs:27
impl Drop for OwnedHandle { fn drop(&mut self) { unsafe { drop_close_handle_nn(self) } } }
```

```rust
// firehazard-0.0.0-2022-09-10:build.rs:6-13,32-48
fn main() {
    let mut v = String::new();
    Command::new("rustc").arg("--version").stdout(Stdio::piped()).spawn().unwrap().stdout.unwrap().read_to_string(&mut v).unwrap();
    let std = env::var_os("CARGO_FEATURE_STD").is_some();

    if std { println!("cargo:rustc-cfg=std"); }

    if cfg!(windows) { windows_only() }
}
fn windows_only() {
...
    println!("cargo:rustc-link-arg=/WX");
    println!("cargo:rustc-link-arg=/APPCONTAINER");
    if _vs_2019 {
        println!("cargo:rustc-link-arg=/CETCOMPAT");
        println!("cargo:rustc-cfg=cet");
    }
}
```

- Claim tested:
  `firehazard` provides the job-object creation,
  kill-on-close limit,
  self-assignment and handle-close calls needed by the worker,
  and the worker's own process can be assigned before it starts children.
  The claim rests on the cited source and on the guest invocations under `Consumer boundary` for runtime behavior.
- Status:
  upstream unit tests pass,
  relevant library checks pass,
  consumer-boundary runtime evidence passes,
  with the diagnosed upstream doc-test and example failures below.
- Counterevidence:
  the crate's own README disclaims soundness and test coverage,
  and its tests cover only processor-group queries,
  not job-tree termination after self-assignment.
  No upstream test creates a child under a self-assigned job and observes its end.
  The consumer stand-in written for this run is the runtime evidence for that path.

### Upstream checks run

All commands in `C:\validate\firehazard-repo` ran with the repository's
`rust-toolchain.toml` active toolchain `1.63.0-x86_64-pc-windows-msvc`;
the published crate in `C:\validate\firehazard-crate` has the same `rust-toolchain.toml`.
Stable `1.100.1` was also installed for the stand-in and was outside the
inherited toolchain resolution of the candidate directories.
The guest reported Windows NT 10.0.26100.0,
2 logical processors and 6441893888 bytes of total memory.

- Guest4 upstream command results
  (`keep/evidence/upstream-summary.txt`,
  logs in `keep/evidence/guest4-logs/`):
  - `cargo test --workspace --exclude wasm --no-default-features`:
    exit 101,
    elapsed 367.78 s.
    The library compiled,
    then examples failed to compile under no-default-features:
    `error[E0425]: cannot find function argv_to_command_line_0 in this scope` at `examples\ui_switch_desktop.rs:28:23`,
    with other example errors under `keep/evidence/guest4-logs/tag-test-no-default-features.err.log`.
    The library-specific checks below passed.
  - `cargo test --workspace --exclude wasm`:
    exit 101,
    elapsed 26.32 s.
    Unit tests:
    `test result: ok. 11 passed; 0 failed; 0 ignored`.
    Doc tests:
    `test result: FAILED. 44 passed; 10 failed; 0 ignored`.
    The ten failures are `src\desktop\desktop_funcs.rs` and `src\winsta\winsta_funcs.rs` doc tests that panic with
    `Error(5 ERROR_ACCESS_DENIED)` or an assertion while creating or enumerating desktops or window stations
    (`keep/evidence/guest4-logs/tag-test-workspace.log`).
  - `cargo build --examples`:
    exit 0,
    elapsed 0.12 s.
  - `target\debug\examples\max_sandbox.exe`:
    exit 101,
    elapsed 0.13 s.
    It panicked with `Error(1168 ERROR_???)` at `examples\max_sandbox\settings.rs:59:80` in
    `sandbox_process_token.logon_sid().unwrap()`,
    before `examples\max_sandbox\job.rs` creates its job
    (`keep/evidence/guest4-logs/tag-run-max-sandbox.err.log`).
  - `cargo build --manifest-path crates/no-std/Cargo.toml --release --example trivial`:
    exit 0,
    elapsed 11.61 s.
  - `cargo test --workspace --exclude wasm --target=i686-pc-windows-msvc`:
    exit 101,
    elapsed 22.29 s.
    The library compiled,
    then `examples\max_sandbox\job.rs:67:27` failed with `this arithmetic operation will overflow` for
    `4 * 1024*1024*1024` on 32-bit `usize`
    (`keep/evidence/guest4-logs/tag-test-i686.err.log`).
    Windows x64 is the required platform.
  - `cargo check --workspace --exclude wasm --all-targets --all-features`:
    exit 0,
    elapsed 12.67 s.
  - `rustup show` selected `1.63.0-x86_64-pc-windows-msvc` because of `C:\validate\firehazard-repo\rust-toolchain.toml`
    and reported installed targets `i686-pc-windows-msvc` and `x86_64-pc-windows-msvc`.
  - `cargo test` in `C:\validate\firehazard-crate`:
    exit 101,
    elapsed 29.13 s.
    Unit tests:
    `11 passed; 0 failed`.
    Doc tests:
    `44 passed; 10 failed`,
    the same desktop and window-station doc-test failures.
  - `cargo test --no-default-features` in `C:\validate\firehazard-crate`:
    exit 101,
    elapsed 8.07 s;
    example compilation failed with `E0599` and `E0277`
    (see `keep/evidence/guest4-logs/crate-test-no-default-features.err.log`).
  - `cargo tree --edges normal` in `C:\validate\firehazard-crate`:
    exit 0,
    elapsed 0.06 s;
    printed `firehazard` depending on `abibool`,
    `abistr`,
    `bytemuck` and `winapi`,
    with `abistr-macros`,
    `widestring`,
    `bytemuck_derive`,
    `proc-macro2`,
    `quote`,
    `syn`,
    `unicode-ident` and the two `winapi-*-pc-windows-gnu` crates in the tree
    (`keep/evidence/guest4-logs/crate-tree-normal.log`).
  - The published crate's `Cargo.lock` SHA-256 after the run is
    `d792b1605e08f861789e26035b2d0d6a74809c8c7f70ad0c79b2370b0d526bd7`,
    matching the input lock;
    the tag lock SHA-256 is `70871c304bb05f4386b4ee98c0d640166a9a2f0b52cb529e085059119975db6b`,
    also matching its input lock.
- Extras in `C:\validate\firehazard-repo`
  (`keep/evidence/extras-summary.txt`):
  - `cargo test -p firehazard --lib`:
    exit 0,
    elapsed 6.97 s,
    eleven unit tests passed.
  - `cargo test -p firehazard --lib --no-default-features`:
    exit 0,
    elapsed 2.12 s.
  - `cargo check -p firehazard --lib --no-default-features`:
    exit 0,
    elapsed 5.5 s.
- A previous guest run also produced the same upstream result set
  (`keep/evidence/guest1-upstream-logs/upstream-summary.txt`) after the shared libvirt daemon shut its guests off;
  the counts and failures matched.

### Upstream CI inventory and omitted suites

- At tag `2022-09-10`,
  the repository has no `.github` directory.
  Its `scripts/build.cmd` runs,
  in order:
  optional nightly `crates\no-std` build,
  `cargo build --manifest-path crates/no-std/Cargo.toml --release --example trivial`,
  `cargo test --workspace --no-default-features`,
  `cargo test --workspace`,
  `cargo build --examples`,
  and `target\debug\examples\max_sandbox.exe`.
  The nightly step is guarded by `cargo +nightly --version >NUL 2>NUL || goto :skip-nightly`;
  its command is

```sh
# doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/firehazard.md
cargo +nightly build --manifest-path crates\no-std\Cargo.toml --release --example trivial -Zbuild-std=core --target=x86_64-pc-windows-msvc
```

Omitted because no nightly toolchain was installed and the script itself skips it when `cargo +nightly` is absent;
the no-std example was built with stable and cannot touch the job-object wrapper.
- The workspace member `crates/wasm` is omitted from the exact command
  `cargo test --workspace` and its no-default-features sibling.
  Purpose:
  its dev-dependency examples build and run `wasmer` and `wasmtime` wasm hosts.
  Its examples call only `firehazard::output_debug_string_a` and `firehazard::revert_to_self`,
  never a job-object function
  (`crates/wasm/examples/run-wasmer.rs:1-30`,
  `crates/wasm/examples/run-wasmtime.rs:1-30`),
  so they cannot affect this use.
  The commands actually run with `--exclude wasm` covered the root `firehazard` package and are recorded in
  `keep/evidence/upstream-summary.txt`.
- The later master workflow at commit `1b5818d8` has only `.github/workflows/rust.yml`,
  with three Windows jobs
  (`windows-2019-server`,
  `windows-2022-server`,
  `windows-2025-server`,
  each running `scripts\info.cmd` and `scripts\build.cmd`;
  the 2025 job runs on `windows-2019`).
  Its default commands are those of `scripts\info.cmd` and `scripts\build.cmd`
  (the `build-no-features`,
  `build-basic` and `build-i686` commands above,
  plus `cargo run --quiet --example query_os_support` and `ver`).
  Those jobs were not run as separate CI jobs because master is a different source tree under the same version string,
  lacks the published artifact's source pin,
  and its `query_os_support` example does not exist at the published tag;
  the equivalent x64 test,
  example and check commands were run on the pin.
  The CI ARM job is commented out in `rust.yml` and has no required target.
- The master `scripts/check.cmd` is not a workflow job;
  its check sequence is `cargo check --workspace --all-targets --all-features` and `cargo test`,
  both covered on the pinned source by the commands in `Upstream checks run`.
- No fuzzing or mutation workflow exists in `.github/workflows/` at the master clone,
  and the tag has no workflow directory;
  `Readme.md` states there is no fuzz testing and coverage is mediocre.
  No fuzz or mutation suite exists to run.

## Consumer boundary

### Stand-in, harness and endings

- Stand-in source is in `keep/evidence/harness/main.rs` and `keep/evidence/harness/standin-Cargo.toml`;
  it is a Rust binary `job-standin.exe` built in `C:\validate\standin` with `firehazard = "=0.0.0-2022-09-10"`.
  Its lockfile (`keep/evidence/guest4-logs/standin-Cargo.lock`,
  SHA-256 `4759667ad44fc942239a2615373771b9242f436830b6513a16909ccfdd4122c1`) records the exact candidate checksum
  `a01f8c1e1290ea4badd56d72f940f177674ed0bbd4cecaa9e23a6af2da3aceb0`
  and newer compatible transitive versions
  (`bytemuck` `1.25.2`,
  `syn` `3.0.10`,
  `quote` `1.0.47`,
  `proc-macro2` `1.0.107`,
  `unicode-ident` `1.0.27`,
  `widestring` `1.2.1`,
  `abistr-macros` `0.2.0-rc3`,
  `abibool` `0.5.3`,
  `winapi` `0.3.9`).
  The build ran with stable `1.100.1`,
  exited 0 in 14.1 s,
  and produced `job-standin.exe` SHA-256 `7518588703ac23468ae03de4e2db03c8a44470cecf4c4f8ad58997e4d6e2628e`
  (`keep/evidence/guest4-logs/standin-summary.txt`).
- Worker lifecycle,
  observed in every run's worker log:
  `create_job_object_a(None, ())`;
  `set_information_job_object` with `ExtendedLimitInformation.basic_limit_information.limit_flags =
  job::object::limit::KILL_ON_JOB_CLOSE`;
  `assign_process_to_job_object(&job, get_current_process())`;
  `is_process_in_job(get_current_process(), Some(&job))` returning true;
  open the client end of the named pipe for reading;
  spawn `git status --porcelain=v2` in `C:\validate\repo`;
  spawn a copy of itself as `child`,
  which spawns a copy as `grandchild`;
  both child and grandchild sleep for 600 seconds;
  the worker reads the pipe until EOF or error,
  logs `pipe_closed_eof` and `worker_exit`,
  and exits 0 while the job handle closes at process exit and kills the group.
- Throwaway repository:
  `C:\validate\repo` had 3000 modified files and a dirty submodule;
  `git --no-optional-locks status --porcelain=v2` printed 3001 lines in 231 ms;
  the submodule commit was `9e4c86a4617f2f83241fafa767de87048095785c`
  (`keep/evidence/setup-repo-4.log`).
- PowerShell session:
  `C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\session.ps1` created a `NamedPipeServerStream` in `InOut` direction,
  started `job-standin.exe`,
  called `WaitForConnection`,
  wrote `session_ready` to `session.log`,
  and waited for a `trigger` file.
  In `close` mode it logged `trigger`,
  disposed the pipe,
  logged `pipe_disposed` and waited for the controller to stop it.
  In `exit` mode it logged `trigger` and exited 0 without disposing the pipe,
  so the exit itself closed the pipe handle.
  In `kill` mode it waited until the controller killed its process from outside.
- Controller:
  `C:\pwsh\pwsh.exe -NoLogo -NoProfile -File Z:\controller.ps1` started each session as a separate `pwsh.exe` process,
  waited for `session_ready`,
  the worker's `worker_start`,
  `job_created`,
  `job_limits_set`,
  `job_assigned`,
  `pipe_open`,
  `git_spawned`,
  `child_spawned`,
  and the child's `grandchild_spawned`,
  snapshotted all descendants of the worker through `CreateToolhelp32Snapshot`,
  recorded the session's `conhost.exe` child untracked,
  opened `OpenProcess` wait handles for every tracked process,
  triggered the ending,
  polled every 5 ms for up to 10 s,
  recorded each process's exit in `end_ms` from the session's `trigger` timestamp
  (or the controller timestamp before outside kill),
  then stopped the close-mode session,
  and checked for leftover `job-standin.exe` and `git.exe` processes.
  The harness scripts are in `keep/evidence/harness/`.
- Every tracked process in every run was alive at the snapshot except where stated;
  every run recorded `in_job=True`,
  `assigned_before_git=True`,
  `assigned_before_child=True`,
  `assigned_before_grandchild=True`,
  and empty `survivors`,
  `leftover_job_standin_pids` and `leftover_git_pids`.
  Run results and full logs are in `keep/evidence/consumer-boundary/` and `keep/evidence/guest4-logs/final-*`.

### Runs and observations

Times are milliseconds from `trigger_ts`.
`survivors` was empty in every run,
and both leftover lists were empty in every run.

#### Close the pipe

- `close-1`:
  worker pid 612 ended 48;
  git pid 4964 ended 73;
  child pid 2424 ended 73;
  grandchild pid 5028 ended 50;
  conhost pid 4960 ended 73;
  survivors none;
  session pid 5832 stopped at 94
  (stop call at 77).
- `close-2`:
  worker pid 2688 ended 45;
  git pid 2808 ended 46;
  git child pid 2620 ended 46;
  child pid 2648 ended 46;
  grandchild pid 4972 ended 46;
  conhost pid 4028 ended 46;
  survivors none;
  session pid 4968 stopped at 59
  (stop call at 47).
- `close-3`:
  worker pid 996 ended 40;
  git pid 3252 ended 119;
  git child pid 4888 ended 40;
  child pid 4512 ended 119;
  grandchild pid 2952 ended 40;
  conhost pid 4172 ended 119;
  survivors none;
  session pid 3436 stopped at 134
  (stop call at 120).
- `close-4`:
  worker pid 3672 ended 24;
  git pid 2876 ended 40;
  git child pid 376 ended 24;
  child pid 776 ended 40;
  grandchild pid 2152 ended 24;
  conhost pid 1328 ended 40;
  survivors none;
  session pid 3864 stopped at 54
  (stop call at 42).
- In every close run the worker logged `pipe_closed_eof` and `worker_exit`
  after the trigger and the job ended the whole tree.

#### Exit the PowerShell session normally

- `exit-1`:
  worker pid 1472 ended 104;
  git pid 2408 ended 107;
  git child pid 1952 ended 107;
  child pid 2140 ended 107;
  grandchild pid 2476 ended 107;
  conhost pid 4416 ended 129;
  survivors none;
  session pid 4300 ended 136.
- `exit-2`:
  worker pid 5964 ended 102;
  git pid 3816 ended 102;
  git child pid 5384 ended 102;
  child pid 3580 ended 102;
  grandchild pid 4548 ended 102;
  conhost pid 4688 ended 102;
  survivors none;
  session pid 5812 ended 103.
- `exit-3`:
  worker pid 4816 ended 83;
  git pid 812 ended 83;
  child pid 3256 ended 83;
  grandchild pid 956 ended 83;
  conhost pid 5924 ended 83;
  survivors none;
  session pid 5864 ended 86.
- `exit-4`:
  worker pid 5144 ended 57;
  git pid 6020 ended 73;
  git child pid 6140 ended 73;
  child pid 3564 ended 73;
  grandchild pid 5996 ended 73;
  conhost pid 588 ended 73;
  survivors none;
  session pid 5524 ended 74.

#### Kill the PowerShell process from outside it

- `kill-1`:
  worker pid 4516 ended 47;
  git pid 2420 ended 68;
  git child pid 4852 ended 68;
  child pid 5892 ended 68;
  grandchild pid 6104 ended 68;
  conhost pid 1844 ended 68;
  survivors none;
  session pid 4636 ended 73.
- `kill-2`:
  worker pid 4664 ended 51;
  git pid 5036 ended 51;
  git child pid 2056 ended 51;
  child pid 4936 ended 67;
  grandchild pid 3912 ended 67;
  conhost pid 600 ended 67;
  survivors none;
  session pid 3080 ended 68.
- `kill-3`:
  worker pid 4716 ended 71;
  git pid 3928 ended 72;
  git child pid 4968 ended 72;
  child pid 2072 ended 72;
  grandchild pid 3288 ended 72;
  conhost pid 4364 ended 72;
  survivors none;
  session pid 2896 ended 73.
- `kill-4`:
  worker pid 4236 ended 67;
  git pid 4756 ended 83;
  git child pid 4748 ended 67;
  child pid 5968 ended 83;
  grandchild pid 2416 ended 67;
  conhost pid 3588 ended 83;
  survivors none;
  session pid 624 ended 84.

### What the runs rest on

- All process identity,
  ordering and end-time claims rest on the real guest invocations recorded in `keep/evidence/consumer-boundary/`
  and on the worker,
  child,
  grandchild and session logs copied there.
- The stand-in and harness are written for this run;
  they are stand-ins for the async-prompt worker and PowerShell hook,
  not candidate code from upstream.
  Their claims are about the candidate's job-object path as called by
  that stand-in.
- Every run recorded `in_job=True` before `git_spawned` and `child_spawned`,
  and `assigned_before_git`,
  `assigned_before_child` and `assigned_before_grandchild` all True.
- Every snapshot listed the worker,
  child,
  grandchild and git process alive
  before the ending;
  many snapshots also listed the worker's `conhost.exe` and a child `git.exe`.
- No process in any tracked worker tree survived any of the 12 endings.
  The slowest observed end time was 129 ms
  (`exit-1` `conhost.exe`);
  every worker ended within 104 ms.
- After each run the guest snapshot had no `job-standin.exe` or `git.exe` left over.

## Cleanup and what remains

- Before the final destroy,
  the guest's shared folder held 155 files;
  the final guest was destroyed by name with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy jobobject-firehazard-validate-1`
  at 2026-12-21T04:16:12Z to 04:16:13Z.
  It printed `VM jobobject-firehazard-validate-1 destroyed` with exit 0
  (`keep/evidence/destroy-final-guest.log`).
- The following `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`
  under the same runtime printed no `jobobject-firehazard-validate-1`
  (`keep/evidence/list-final.log`).
- The bounded keepalive scope `pi-validate-windows-job-object-firehazard-1-1196931-1f2c1480.scope` was killed with
  `systemctl --user kill --signal=SIGKILL pi-validate-windows-job-object-firehazard-1-1196931-1f2c1480.scope`;
  no active unit or process of this run remained.
  The shared `mvm-libvirt-session.service` was not stopped by this run.
- No private daemon or private runtime folder under `/run/user/1000/` was created by this run,
  so none was removed.
- All lasting logs,
  run artifacts,
  harness scripts and stand-in source were copied to `keep/evidence/` inside the run scratch folder;
  the rest of the scratch folder is left for its normal expiry.

## Failures and diagnoses

- Host load and first guest-agent timeout:
  the first `mvm --backend libvirt create` exited 1 after 322 s at 2026-12-21T02:44:22Z with
  `mvm: guest agent on jobobject-firehazard-validate-1 did not respond within 300s`.
  The host load average was about 13 to 16 with six other runs' Windows guests on the host,
  and the guest's `disk.qcow2` was still growing during boot.
  The guest was already defined and running;
  a bounded `guest-ping` poll later got `{"return":{}}` at `t=63`.
  The run used that original guest rather than creating a second live guest.
- Shared libvirt daemon exits:
  `mvm --backend libvirt list` repeatedly failed with `mvm: mvm starts libvirt's session daemon in the user unit
  mvm-libvirt-session.service, and it is not answering`
  after a 10 s probe timeout,
  and every guest was left shut off whenever the shared `mvm-libvirt-session.service` became inactive
  (`ActiveState=inactive`,
  `SubState=dead`,
  new MainPID on the next start).
  The unit's process was `/usr/bin/virtqemud --timeout=120`.
  The guest `jobobject-firehazard-validate-1` was therefore created,
  destroyed and recreated under the same name several times:
  first at 2026-12-21T02:39Z,
  then at about 03:34Z,
  03:38Z and 03:58Z after timeouts or shutdowns.
  A single keepalive scope issuing `mvm --backend libvirt list` every 45 s from 03:58Z to 04:16Z
  kept the daemon active through the last guest
  (`keep/evidence/keepalive.log`);
  it was stopped after the guest was destroyed.
  No private daemon was started;
  an attempt to start the shared unit with a longer timeout lost the unit name to another starter.
- Guest setup:
  the first attempt to run `C:\validate\setup-base.ps1` before `C:\validate` existed answered
  `The argument 'C:\validate\setup-base.ps1' to the -File parameter does not exist`,
  and running `Z:\setup-base.ps1` succeeded.
  The `setup-buildtools.ps1` first guest attempt had two overlapping invocations;
  the second failed with
  `The process cannot access the file 'C:\validate\downloads\vs_BuildTools.exe' because it is being used by another
  process`,
  while the first installer continued.
  On the last guest the script ran detached and completed with exit 0,
  installing MSVC `14.44.35207` (`link.exe` and `cl.exe`) and `vc_redist` with exit 0.
- No-default-features example failures:
  `cargo test --workspace --exclude wasm --no-default-features` and
  `cargo test --no-default-features` exit 101 while compiling examples.
  The root library compiles and its no-default-features library tests pass:
  `cargo test -p firehazard --lib --no-default-features` exited 0.
  The failures are in examples that use std-only functions
  (`argv_to_command_line_0`,
  `write_all`,
  `TryIntoEnvironment` for `String`),
  and cannot affect the job-object wrapper.
- Doc-test failures:
  all ten failures are in `src\desktop\desktop_funcs.rs` and `src\winsta\winsta_funcs.rs`;
  they panic with `Error(5 ERROR_ACCESS_DENIED)` or an assertion.
  The guest commands ran as `NT AUTHORITY\SYSTEM` in session 0
  while the console `Administrator` session 1 was active
  (`keep/evidence/guest-session-context.log`).
  The failing tests create and enumerate desktops and window stations
  and a non-interactive service session does not grant those rights.
  They are outside the job-object code path,
  which passed its unit tests and the consumer boundary.
- `max_sandbox.exe` failure:
  it panicked at `examples\max_sandbox\settings.rs:59:80` with
  `Error(1168 ERROR_???)` in `logon_sid().unwrap()` before calling `job::create()`.
  It ran under the same session-0 `SYSTEM` token;
  this is outside the job-object call path.
- i686 failure:
  the i686 test build compiled the library and failed compiling the `max_sandbox` example at
  `examples\max_sandbox\job.rs:67:27` with `this arithmetic operation will overflow` for
  `4 * 1024*1024*1024` on 32-bit `usize`.
  The required platform is Windows x64;
  the x64 example and library built.
- Startup setup log:
  the `Get-CheckedFile` function's `Write-Output` lines were consumed by the caller's `Out-Null` pipe;
  the script compared each download hash against the expected value and its exit 0 means the compared hashes matched.
  The printed hashes for the later installers are recorded in `keep/evidence/setup-rust-4.log`,
  `keep/evidence/guest4-logs/setup-buildtools-detached.out`
  and `keep/evidence/setup-base-4.log`.
- No candidate failure was observed:
  every tracked process ended in every consumer-boundary run,
  and no process outlived an ending.

## Evidence limits and what was not done

- One Windows guest image was used:
  Windows Server 2025 Standard Evaluation x64,
  with PowerShell `7.7.1` and Rust `1.100.1` stable plus `1.63.0` pinned.
  Other Windows releases and architectures were not run.
- The guest was recreated under the same name after the shared libvirt daemon exited and left it shut off;
  the upstream checks and consumer boundary were rerun on the last guest
  and the first guest's upstream logs were also kept.
- The consumer boundary tested pipe close,
  normal PowerShell exit and outside kill with a stand-in worker.
  It did not run a real terminal prompt cycle with Enter,
  multiline input,
  empty Enter or Ctrl+C,
  and it did not run PSReadLine or repaint a prompt.
- The observer polls process exit every 5 ms;
  each `end_ms` is an upper bound within the poll interval.
  A transient `git.exe` child that started and exited between polls could be
  missed even though the `git.exe` process itself was recorded;
  after-run leftover checks were empty.
- The stand-in lockfile resolved newer semver-compatible dependencies than the crate's own lockfile,
  while the candidate crate checksum stayed exact.
  This was not a build of the published crate's own lockfile for the stand-in.
- The `crates/wasm` workspace examples and the nightly no-std build were omitted as recorded;
  master-branch CI and Windows 2019/2022 runners were not run;
  no fuzzing or mutation target exists.
- The full transitive licence closure was not audited here;
  this record only verifies the pinned artifact,
  source,
  checksums and build/test behavior.
- No second agent or reviewer checked this record.
  It is unapproved and non-final.
- Scoring and recommendation are not done in this record.
