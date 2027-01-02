# What `mvm --backend podman create` asks and leaves

Status:
unapproved and non-final.
**Written by Claude** on 2027-01-01 from the TypeScript source
(`package/mvm/cli/src/cli.ts`,
`backend/podman/create.ts`,
`default-image.ts`,
`runner.ts`),
a real invocation over a stand-in,
and the crate's comparison tests.

The plain Rust answer is `mvm --backend podman create <name>` with `--vcpus` and `--memory`
when the default image has no `chromapm.lock.json` above the working folder
(or `--image ubuntu-plain`,
or `--image ubuntu` with no lock).

## Questions to Podman, in order

- `podman ps --all --filter label=mvm=true --format json`,
  300-second deadline.
- On status zero and a listing omitting `mvm-<name>`,
  `podman create --name mvm-<name> --label mvm=true --label mvm-name=<name> --cpus <vcpus> --memory <mib>m <disk-weight options> <image> sleep infinity`,
  300-second deadline.
  Defaults:
  4 vCPUs and 8 GiB (8192m) when omitted;
  each option stands alone when the other is omitted.
  The disk-weight options are `--blkio-weight=10 --cgroup-conf=io.weight=10` where the cgroup hierarchy supports `io.weight` and `CONTAINER_LIMIT_DISK_WEIGHT` is not `off`;
  otherwise none (with the shared note on standard error when absent).
- On status zero,
  `podman start mvm-<name>`,
  300-second deadline.
- On a failed start,
  `podman rm --force mvm-<name>`,
  300-second deadline,
  result ignored.
- On a stopped create (SIGINT,
  SIGTERM,
  SIGHUP),
  `podman rm --force --time 0 mvm-<name>`,
  300-second deadline,
  result ignored,
  then the signal is raised again.

## Files left

No files:
no provider record (plain create has no `--end-with-process`) and no host folder.
The machine exists only in Podman.

## Lines printed

- With no lock file,
  standard output gets one logger info line tagged `[ensureDefaultPodmanImage]`:
  `mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools`.
- On success,
  standard error gets `mvm: mvm-<name> is a container on this workstation (podman) at 0.0000 USD per hour`,
  exit 0.
- A failed listing:
  `mvm: podman ps failed before creating mvm-<name>: <excerpt>`,
  exit 1,
  no create.
- A taken name:
  `mvm: a container named mvm-<name> already exists on this workstation`,
  exit 1.
- A failed create:
  `mvm: podman create mvm-<name> exited <status|without a status>: <excerpt>`,
  exit 1,
  no cleanup call (as today).
- A failed start:
  `mvm: podman start mvm-<name> exited <status|without a status>: <excerpt>`,
  exit 1,
  after `rm --force`.
- A broken name:
  today's name-rule sentence,
  exit 1,
  before any Podman call.

## Halfway failures and stops

- A failed listing or create call leaves no container and no record.
- A failed start removes the container with `podman rm --force`.
- Ctrl-C,
  SIGTERM or SIGHUP at any step stops the running Podman call,
  removes any container created,
  and ends the program with the same signal;
  it leaves no container and no record.
- SIGKILL cannot be caught:
  it leaves the same or fewer containers than today's TypeScript program.
- A non-JSON `podman ps` answer prints `mvm: podman ps printed no JSON: <excerpt>` here,
  where Node prints its `JSON.parse` message (the same documented difference as `podman list` and `podman destroy`).

## Handed over whole before Podman is asked

- Any `--image` other than absent,
  empty,
  `ubuntu`,
  or `ubuntu-plain`.
- A `chromapm.lock.json` found at or above the lock root for the default image or `--image ubuntu` (dev-tools image or bake decision).
- `--from`,
  `--server-type`,
  `--delete-after`,
  `--end-with-process`,
  `--location`,
  `--needs-vm`,
  `--network`,
  `--quota-wait-seconds`,
  `--rental`,
  `--screen`,
  `--disk-gib`.
- `--verbose`,
  `--host`,
  another logger level or destination,
  a malformed `MVM_PODMAN_COMMAND`.
- A pending sweep line,
  an unreadable provider-record read,
  an ended run-owned owner on this computer,
  or no computer mark.
- A platform other than Unix (the crate answers only under `cfg(unix)`).
