# Which TypeScript unit tests reach the internet, 2026-12-31

**Written by Claude**.
Unapproved and non-final.
No owner acceptance,
edit or rejection yet.
The run was stopped before the remaining packages were measured.

## How it was measured

Every TypeScript unit test file of the packages listed under "Measured packages" ran on a rented Beam machine,
4 vCPUs and 8 GiB,
at commit `e10f92e7904`,
in its own harness home,
as `node --import=<refuse-a-test-file-that-ran-no-test.ts> <file>` under
`strace -ff -q -ttt -s 512 -xx -e trace=execve,clone,clone3,fork,vfork,connect,sendto,sendmsg`.
Loopback,
link-local and Unix-socket addresses were ignored,
private addresses were kept only as an address class and never printed,
and every file with an outward connection ran a second time under
`unshare --net` with loopback up and no route off the machine.
A connection is marked **needed** only when the file passed with it and failed without it.

The measurement script and the positive control stand in commits `e18464ca200` and `e10f92e7904`
at `doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/measure-connections.ts`
and `doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/positive-control.unit.test.ts.fixture`;
they are not in this branch's final tree.
The positive control ran as a copy named `.unit.test.ts` inside
`package/monorepo-task/core-exec/src` and was removed after the run.

## Files that opened connections off the machine

- `doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/positive-control.unit.test.ts.fixture`:
  - program `curl`,
    destination `example.com`
    (measured as public IPv4 and public IPv6,
    and named at line 34 of the fixture),
    needed:
    **yes**,
    because it passed with the connection and failed with curl status 7 when it was refused.
- `package/mvm/cli/src/backend/beam/beam-stored-image.unit.test.ts`:
  - program `node`,
    destinations public IPv4 on port 53,
    public IPv4 without a port,
    and public IPv4 on port 443,
    needed:
    **no**,
    because the file also passed when the connections were refused.
  - The source line that reads the network is `package/mvm/cli/src/backend/price-lists/beam-price-list.ts:298`,
    fetching `https://www.beam.cloud/pricing.md` named at line 27 of the same file,
    called from `package/mvm/cli/src/backend/beam/create-setup.ts:169`.
  - The test injects `readBeamPriceList` at `package/mvm/cli/src/backend/beam/beam-stored-image.unit.test.ts:928`,
    but its virtual provider is built at line 897 and calls the real Beam backend's `create` at line 955,
    which reads the default price list.
  - Shortest repair:
    give the test's process `MVM_PRICE_LISTS_DIR` pointing at the sandbox's fixture price lists
    (written at `package/mvm/cli/src/fixture.cli-harness.ts:306`),
    or let the virtual provider pass its `readBeamPriceList` into the Beam backend's create path.
  - This file no longer opens a connection:
    the mend is commit `a8ff71fd628`,
    being merged now.
- `package/mvm/cli/src/backend/hyper-v/guest-ssh-streams.unit.test.ts`:
  - program `node`,
    destination public IPv4 on port 53,
    needed:
    **no**,
    because the file also passed with the query refused.
  - Its helper gives `HYPER_V_GUEST_SSH_COMMAND_ENV` a Node stand-in at lines 62 to 76
    and calls `runGuestSsh` at line 77,
    but `runGuestSsh` calls `hostReach` at `package/mvm/cli/src/backend/hyper-v/guest-ssh.ts:218`,
    which runs the real `ssh -G` from `hostSshCommand` at
    `package/mvm/cli/src/backend/hosts/host-address-that-answers.ts:387`
    and then resolves the alias with `lookupHostAddresses` at line 262.
  - Shortest repair:
    give the test's environment `MVM_HOST_SSH_COMMAND`
    (named at `package/mvm/cli/src/backend/hosts/ssh-command.ts:19`) a stand-in whose `ssh -G` answers nonzero,
    so `hostReach` returns before any name lookup.
  - This file no longer opens a connection:
    the mend is commit `a8ff71fd628`,
    being merged now.

## Measured packages

- `package/monorepo-task/core-exec`
- `package/pi-shared/subagent-driver`
- `package/test-harness/core`
- `package/mvm/cli`
- `package/terminal-recording/recorder`
- `package/ssg/aquati.cat`
- `package/file-enforcer/cli` has no `.unit.test.ts` files;
  its `test` target is the Rust suite,
  which this audit did not run.

## Packages not reached

The packages of that list were measured by the second run below.
Its 211 packages are listed one per line in
`doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/unreached-packages.txt`.
The file stays as the list of that run.

## Programs missing on the rented machine

`chromapm` and `uv` were missing when the run started,
and `ip` was missing so the offline pass brought loopback up through Python instead.
Programs whose absence made a test fail there were `dprint`,
`age-keygen`,
`jar`,
`pwsh` and `zstd`.
The second run installed those and `sops` and the repository toolchain;
`magick` stayed away.

## Files that use a service of the person outside the trace

These test files set `XDG_RUNTIME_DIR` to the real runtime folder and ask the real
user manager or the account's Podman:

- `package/pi-shared/subagent-driver/src/a-podman-hand-over-answers-version-with-no-search-path.unit.test.ts`
- `package/pi-shared/subagent-driver/src/a-scope-starts-inside-the-runs-unit-against-a-real-manager.unit.test.ts`
- `package/pi-shared/subagent-driver/src/an-agent-container-ends-when-its-run-ends.unit.test.ts`
- `package/pi-shared/subagent-driver/src/path-in-a-unit-property-against-a-real-manager.unit.test.ts`
- `package/pi-shared/subagent-driver/src/the-git-folders-a-unit-may-write.unit.test.ts`

## What the measurement cannot see

- A program started through a service of the person
  (`systemd-run --user`,
  `podman`) runs outside the traced process tree;
  the files above are named instead.
- When a program resolved a name on a connected UDP socket,
  the DNS query's host name was not decoded and the row carries the resolver's address class instead.
- The rented machine had no user service manager and no Podman image store,
  so the files above failed there before reaching a real service.
- Tests that timed out or failed early for a missing program could have stopped before a later connection.

## Second run: the other packages

**Written by Claude**.
Unapproved and non-final.
The run was stopped by its wall clock at 2026-12-31T20:52:47Z,
after the rented machine `tq-audit` was destroyed.

A second run measured the 211 packages listed in
`doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/unreached-packages.txt` at commit `f3a40556b5c`
on a rented Beam machine,
8 vCPUs and 16 GiB,
with the script `doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/measure-connections.ts`,
which now appends each file's result and its offline rerun as each one ends
and skips files that already have a result on a later run.
It measured 1,853 of the 1,857 `.unit.test.ts` files of those packages
(`measure-connections.ts` summary line,
`files: 1854` with the positive control);
the four `.local.unit.test.ts` files of `package/upstream-fork/deepmerge-ts.fuzz`
are ignored by Git (`*.local.*`) and were not in the checkout.
The positive control ran on the same machine and showed its connection
(curl,
public IPv4 and IPv6,
needed:
yes).

The machine had the dev-tools template.
Installed beside it before measuring:
`iproute2`,
`zstd`,
`unzip`,
`age` (with `age-keygen`),
`default-jdk-headless` (with `jar`),
`qml-qt6` and `qt6-declarative-dev-tools`,
`dprint` 0.67.2,
`pwsh` 7.7.1 and `sops` 3.13.3 from their recorded release archives,
and the repository's locked tools through `pants --no-pantsd run //:chromapm.install`.
The Rust native libraries of `package/desktop-notification/core` and `package/fs-id/core`
were built with their `bin/build-rust-library.ts` scripts.
What stayed away:
`magick` of ImageMagick (`package/music-player/desktop-e2e/src/image.unit.test.ts`),
the Podman image of `package/terminal-recording/readme-images`,
`/sys/class/hwmon` (`package/claude-cpu-cap/daemon`),
and a non-root login together with `SUDO_UID` (`package/wg/cli-quicker`).

### Files that opened connections off the machine

- `package/config/pnpr/src/smoke-packed-tarball.unit.test.ts`:
  - program `node`,
    public IPv4 on port 53,
    public IPv4 and IPv6 without a port,
    and public IPv4 on port 443;
    needed:
    **no** (the offline rerun passed).
  - The call is `npm install` of local tarballs at `package/config/pnpr/src/smoke-packed-tarball.ts:198`,
    reached from `smokeTestPackedTarballs` at line 396 of the same file
    (test line 186);
    npm still asks DNS for the registry before installing the local files.
  - Shortest mend:
    pass `--offline` to that `npm install`.
  - Mended by commit `4471ffc1751`,
    which also passes `--no-update-notifier`.
- `package/oxlint-plugin/prefer-readonly-parameter-type/src/external-consumer.unit.test.ts`:
  - program `pnpm`,
    public IPv4 and IPv6 on ports 53 and 443;
    needed:
    yes
    (passed with the network,
    failed when it was refused).
  - `pnpm install --ignore-workspace` at line 110 of that test fetches
    `@oxlint/plugins` and `tsrs` from the registry into the disposable consumer.
  - Shortest mend:
    seed the consumer's install from the workspace store
    (`pnpm install --offline` with the store the checkout already holds).
  - Mended by commits `e6eaf76e431` and `0d485f834e9`,
    which link the consumer's dependencies from the checkout's `node_modules` instead.
- `package/typeface/aquaticat/src/build-font-woff2.unit.test.ts`:
  - program `uv`,
    public IPv4 on port 53,
    public IPv4 and IPv6 without a port,
    and public IPv4 on port 443;
    needed:
    **yes** (failed when refused).
  - The call is `uv run --with fonttools --with brotli` at `package/typeface/aquaticat/src/build-font-woff2.ts:84`
    (test lines 73 and 139);
    `uv` fetches its packages on each fresh cache.
  - Shortest mend:
    run the conversion with `UV_OFFLINE=1` against a prepared cache,
    or let the test's fixture carry the fonttools environment.
- `package/wg/cli-allowedips/src/cli.unit.test.ts`:
  - program `node`,
    public IPv4 on port 53;
    needed:
    **yes** (the offline rerun failed with exit code 1 where it expects 0).
  - The call is `lookup(hostname, { all: true })` at `package/wg/core-allowedips/src/generate.ts:71`,
    run by the built CLI for the test at line 95 (`first.invalid`,
    `second.invalid`);
    with the resolver refused the lookup fails with a code other than `ENOTFOUND`.
  - Shortest mend:
    point the CLI at a resolver that answers NXDOMAIN for `.invalid`,
    or let this case call the exported `generateAllowedIpsWithLookup` seam with a stand-in resolver.
  - Mended by commits `e6eaf76e431` and `100d7a1fe2f`,
    which gives the started command a preload whose lookup answers `ENOTFOUND`.
- `package/config/sudo-request-notice/src/how-long-the-login-step-holds-sudo-up.unit.test.ts`:
  - program `cargo`,
    public IPv4 on port 53,
    public IPv6 and public IPv4 on port 443;
    needed:
    **no** (the offline rerun passed).
  - `buildRecordingService()` at line 149 builds the Rust recording-service fixture,
    whose `cargo build` at `package/desktop-notification/core/src/rust-programs-fixture.ts:58`
    fetched crates into an empty cargo home on the first run.
  - Shortest mend:
    give the fixture the checkout's cargo cache or `--offline` with vendored crates.
- `package/claude-code-plugin/stop-reminder/src/missing-key-notification.unit.test.ts`:
  - program `cargo`,
    public IPv4 on port 53,
    public IPv4 and IPv6 on port 443;
    needed:
    **no**:
    its first run failed for the missing native library and showed the cold
    cargo fetch of `buildRustPrograms()` at line 94;
    after the same machine built that library,
    its rerun passed with no connection.
  - Shortest mend:
    same as the row before (warm cargo cache or vendored crates).
- `package/gradle/switch-library-sites/src/switch-library-sites.unit.test.ts`
  and `package/gradle/switch-library-sites/src/how-long-a-build-with-the-script-takes.unit.test.ts`:
  - program `java`,
    public IPv4 and IPv6 on ports 53 and 443;
    needed:
    no
    (both offline reruns passed,
    the downloaded Gradle being cached in the real home's `.gradle`).
  - Each file sets `GRADLE_USER_HOME` to `realHomePath('.gradle')` at its line 29 (or 37),
    so the build's wrapper downloads Gradle into the machine's tool folder
    (`package/gradle/switch-library-sites/src/stand-in-build-stage.ts:294`).
  - Shortest mend:
    point `GRADLE_USER_HOME` at a fixture home that already holds the Gradle of each build.

### Files that could not be measured

Twelve files run their own `strace` of disk work,
which the audit's outer `strace` blocks
(`strace: test_ptrace_get_syscall_info: PTRACE_TRACEME: Operation not permitted`):

- `package/backup-path/cli/src/how-much-disk-a-backup-of-one-file-takes.unit.test.ts`
- `package/claude-code-plugin/statusline/src/how-much-disk-the-statusline-takes.unit.test.ts`
- `package/claude-code-plugin/stop-reminder/src/how-much-disk-a-stop-takes.unit.test.ts`
- `package/config/rolldown/src/moving-in-costs-one-rename-a-file.unit.test.ts`
- `package/dependency-catalog/cli-tighten/src/how-much-disk-a-tighten-run-takes.unit.test.ts`
- `package/fy/cli/src/how-much-disk-a-call-takes.unit.test.ts`
- `package/mcp/mvm/src/how-much-disk-the-server-takes-to-start.unit.test.ts`
- `package/monorepo-task/pants-build/src/sandbox-setup.unit.test.ts`
- `package/page-weight/cli/src/how-much-disk-weighing-a-small-site-takes.unit.test.ts`
- `package/repository-link/check/src/how-much-disk-a-repository-link-check-takes.unit.test.ts`
- `package/terminal-exec/cli/src/how-much-disk-opening-a-terminal-takes.unit.test.ts`
- `package/wg/cli-allowedips/src/how-much-disk-a-generation-takes.unit.test.ts`

A renamed or failed-before-a-test file whose failure names an absent tool of this machine:
`package/music-player/desktop-e2e/src/image.unit.test.ts` (no `magick`),
`package/terminal-recording/readme-images/src/asg-render.unit.test.ts` (no Podman image),
`package/claude-cpu-cap/daemon/src/install.unit.test.ts` and
`package/claude-cpu-cap/daemon/src/cpu-watch.unit.test.ts` (no `/sys/class/hwmon`),
`package/wg/cli-quicker/src/application-exemption.unit.test.ts`,
`package/wg/cli-quicker/src/tunnel-up.unit.test.ts` and
`package/wg/cli-quicker/src/tunnel-bypass-watch-service.unit.test.ts`
(refuse to run as root without `SUDO_UID`),
and `package/config/opensnitch-ebpf-module-rebuild/src/rebuild.unit.test.ts`
(refuses to build as root).
The full JSONL of both passes stays in the run's scratch and is not committed;
the table above is what the measurements showed.
