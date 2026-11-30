# The managed-git-lock driver's round on `c3-32-flex`,
beside the standing size

Unapproved and non-final.
An agent of the project ran this round and wrote this record;
the owner declares it complete.

## What this round asked

One driver's guest round measured on the size `c3-32-flex` (16 vCPUs,
32000 MB,
50 GB of disk),
beside a control on the size guest rounds name today,
`b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB),
in the same hours.
The driver is `managed-git-lock` (`package/git-policy/cli/e2e/managed-git-lock-guest.ts`),
and its one arm is `zfs_managed_lock_guest`.
Three arms:

- `control-inside-standing`:
  the driver as it runs today,
  its crate built inside a `b3-8-flex` machine at the driver's own one job.
- `inside-c3-32-flex`:
  the same driver on a `c3-32-flex` machine,
  its crate built inside that machine at the job count the size gives by the proposal page's rule.
- `outside-c3-32-flex`:
  the driver's test binary built in a container on the measuring host while the machine is created and prepared,
  pushed into a `c3-32-flex` machine,
  and the arm started from the pushed binary.

The round builds nothing for good:
no helper,
no change to the driver,
to `mvm` or to any package's source is committed.
The scripts that ran the arms are an experiment of this round and stayed in its scratch folder.

## The commit measured,
and when

Every machine was made from the tree of commit `af5673fa8d`,
whose own commit time is `2026-11-29T22:10:35-05:00`.
No driver,
`mvm` or crate file changed under this round while it measured.

The times here are this host's clock,
read with `date --iso-8601=seconds`:

- this round's first command:
  `2026-11-29T22:39:00-05:00`;
- `control-inside-standing` run 1:
  created at `2026-11-29T23:08:22-05:00`,
  destroyed at `2026-11-29T23:38:13-05:00`.

## The commands as they were run

One arm is one command,
inside its own cgroup and started through `mise exec`,
so that the five OVHcloud names the worktree's encrypted file holds reach `mvm`:

```sh
# this round's scratch: one inside arm, the driver's own steps, its build at the job count named
systemd-run --user --scope --slice=agent-work.slice -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=4096 \
  -p IOWeight=1 -p RuntimeMaxSec=21600 -- env MVM_BACKEND=ovh mise exec -- \
  node <scratch>/scripts/arm.ts --mode inside --arm control-inside-standing --run 1 \
  --size b3-8-flex --jobs 1 --name yu-ctl-1 --log-dir <scratch>/step-logs/control-inside-standing-1 \
  --steps-file <scratch>/steps.tsv --regions DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1
```

The arm script runs the driver's own step words:
the ZFS recipe's `create`,
`prepare` and `destroy`,
its `pool` step's script,
and the arm's own `cargo nextest` words with its four variables and its fifteen marker checks.
All of them are the words `package/git-policy/cli/e2e/managed-git-lock-guest.ts` writes.
The one thing the script changes is the `--jobs` word of the driver's build step.

The same steps can be run by hand,
without this round's scripts:

```sh
# package/git-policy/cli: the ZFS recipe's steps and the driver's own arm, as the driver runs them
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- create --name <name> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- prepare --name <name> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- run --name <name> --log-dir <dir>
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- destroy --name <name> --log-dir <dir>
```

## The control,
run 1:
`b3-8-flex`

`yu-ctl-1`,
a `b3-8-flex` machine,
made and destroyed inside its own arm.
Its four facts,
read from the machine:

- the image's release:
  `Ubuntu 24.04.4 LTS`,
  `VERSION_ID=24.04`;
- the kernel it booted:
  `6.8.0-136-generic`;
- its OpenZFS,
  after the recipe's preparation:
  `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`;
- the size as the create's own line printed it:

```text
# yu-ctl-1-mvm-create.log.txt: the create's own line, with the region masked
the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax; the first region whose quota holds it is <masked-region>
```

Its guest read `MemTotal` 7,937,936 kB and `nproc` 2.

Its steps,
each timed on this host's clock,
and,
for the build and the arm,
on the machine's own clock too:

- create:
  122.8 s;
- the machine's facts:
  8.6 s;
- the preparation:
  654.1 s;
- its OpenZFS:
  5.3 s;
- the source push:
  13.1 s;
- the build,
  as a detached script:
  926.4 s,
  of which the compiler's own two clock lines read 879 s;
- the pool:
  9.0 s;
- the arm:
  6.3 s,
  and 1.0 s by the harness's own line;
- the arm log pulled:
  7.4 s;
- destroy:
  26.8 s;
- the billed window,
  from the create's issue to the destroy's return:
  1,790.8 s,
  or 29.9 minutes.

The arm passed:
all fifteen `LOCK` lines and no `SKIP` line,
as `yu-ctl-1-lock-arm.log.txt` holds.
The machine's own memory,
sampled every five seconds for its whole life,
peaked at `AnonPages` 2,665,272 kB (2.54 GiB) inside the build window,
with `MemAvailable` never below 4,781,140 kB (4.56 GiB).
Its 6 GiB swap file was never written to.

## What each file is

- `steps.tsv`:
  one line a step,
  with this host's clock at each end,
  its length in seconds,
  and whether the host or the guest read it.
  A step the guest timed itself has a line of each.
- `summary.tsv`:
  one line an arm and run,
  with its billed and wall seconds,
  its build's seconds and peak,
  whether every marker line came back,
  and the two ratios to the control run nearest to it in time.
- `<label>-mvm-create.log.txt`,
  `<label>-mvm-destroy.log.txt`:
  `mvm`'s own lines for the create and the destroy,
  with the region and the address masked.
- `<label>-machine-counts-before-create.log.txt`,
  `<label>-machine-counts-after-destroy.log.txt`:
  the project's listing before the create and after the destroy,
  counted and not kept,
  because a listing names every machine another round made.
  The count is the lines that hold `vCPUs`,
  and the lines that begin with this round's prefix `yu-`.
- `<label>-guest-facts.log.txt`:
  what the machine answered about itself before its preparation was trusted.
- `<label>-guest-openzfs.log.txt`:
  the OpenZFS the recipe's preparation installed.
- `<label>-guest-prepare.log.txt`,
  `<label>-guest-kernel-release.log.txt`:
  the recipe's preparation,
  and the kernel it loaded.
- `<label>-guest-crate-build.log.txt`:
  the crate's build inside the machine,
  as a detached script,
  with its two `free` readings and the compiler's two clock lines.
- `<label>-guest-lock-arm.log.txt`:
  the arm's own output as the machine gave it back.
- `<label>-lock-arm.log.txt`:
  the same arm log as this host pulled it,
  which is what the driver's marker checks read.
- `<label>-guest-pool.log.txt`:
  the pool the arm's clone lives in.
- `<label>-guest-memory.log.txt`:
  the machine's own `/proc/meminfo` every five seconds for its life.
- `<label>-host-package-source.log.txt`,
  `<label>-host-push-source.log.txt`:
  the source tree packed on this host,
  and the push that put it in the machine.

The masking is the same in every file:
an address,
a region,
a provider identifier,
a UUID and a checksum wider than eight digits are replaced by a `<masked-...>` marker,
and a checksum keeps its first eight digits,
as the proposal page's prose writes them.

## What this round did not measure, and why

- The second run of each arm,
  the two `c3-32-flex` arms and the quota arithmetic are recorded below as they land,
  and this section names any of them that could not be made.
- No arm ran twice at once and no machine of this round stood beside another of its own:
  one machine alive at a time.
- No wrapper executable and no wrapper test ran on the measuring host:
  every arm ran in the rented machine.
