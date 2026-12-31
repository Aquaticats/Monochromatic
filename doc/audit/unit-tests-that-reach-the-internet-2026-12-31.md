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

The second run was stopped after 427 of 1,854 files of the remaining 211 packages.
Its log had shown four connections from `package/config/pnpr/src/smoke-packed-tarball.unit.test.ts`
before it was stopped;
no offline rerun or pulled trace exists for it,
so it is not in the table.
The 211 packages are listed one per line in
`doc/audit/unit-tests-that-reach-the-internet-2026-12-31-evidence/unreached-packages.txt`.

## Programs missing on the rented machine

`chromapm` and `uv` were missing when the run started,
and `ip` was missing so the offline pass brought loopback up through Python instead.
Programs whose absence made a test fail there were `dprint`,
`age-keygen`,
`jar`,
`pwsh` and `zstd`.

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
