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
  --steps-file <scratch>/steps.tsv --regions <the eight regions other than the first, in the order `mvm --backend ovh update` printed them>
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

## The job count the size gives, and which bound decided it

The proposal page's rule is written in its part "A larger size,
building inside at more jobs":
the one-job build's own peak,
a reserve of 2.0 GiB for the rest of the guest and the page cache,
and the machine's `MemTotal`,
capped by the virtual CPUs.

- the one-job build's peak,
  from this round's own control:
  `AnonPages` 2,665,272 kB,
  or 2.5418 GiB;
- the page's one-job reading:
  2,646,952 kB,
  or 2.5244 GiB;
- a `c3-32-flex` guest's `MemTotal`,
  read from two machines of that size:
  32,089,152 kB and 32,089,144 kB,
  or 30.6035 GiB;
- `(30.6035 - 2.0) / 2.5418` is 11.25,
  and `(30.6035 - 2.0) / 2.5244` is 11.33,
  so the rule gives eleven `rustc` processes either way;
- the size holds 16 vCPUs,
  which caps at sixteen and does not bind.

So the arm builds at `--jobs 11`,
and the bound that decided it is memory and not cores.

## The probe of the size

`yu-probe-1`,
one `c3-32-flex` machine made and destroyed with nothing built in it,
so that the job count rests on the size's own `MemTotal` and not on an estimate.
Its steps are the arm `probe-c3-32-flex` in `steps.tsv`:

- the wait for room:
  642.7 s,
  the provider's,
  before the create;
- create:
  76.3 s;
- the machine's facts:
  6.2 s;
- destroy:
  34.8 s.

What it answered:

- `Ubuntu 24.04.4 LTS`,
  kernel `6.8.0-136-generic`;
- `nproc` 16,
  `MemTotal` 32,089,152 kB,
  `MemAvailable` 31,256,452 kB;
- no swap at all,
  `SwapTotal` 0;
- 48 GB of disk,
  46 GB of it available.

Its create's own line,
with the region masked (`yu-probe-1-mvm-create.log.txt`):

```text
the size named outright, made as typed, is c3-32-flex (16 vCPUs, 32000 MiB (31.25 GiB) of memory, which OVHcloud lists as 32 GiB, 50 GB of disk), 0.599985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax; the first region whose quota holds it is <masked-region>
```

## `inside-c3-32-flex`, run 1

`yu-ins-1`,
a `c3-32-flex` machine,
the driver's own steps with its build at eleven jobs.
Its four facts:

- `Ubuntu 24.04.4 LTS`,
  `VERSION_ID=24.04`;
- kernel `6.8.0-136-generic`;
- OpenZFS `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1` after the preparation;
- `MemTotal` 32,089,144 kB,
  `nproc` 16.

Its steps:

- create:
  75.9 s;
- the machine's facts:
  4.2 s;
- the preparation:
  251.6 s,
  against the control's 654.1 s on two cores;
- its OpenZFS:
  7.9 s;
- the source push:
  8.4 s;
- the build,
  as a detached script:
  194.2 s,
  of which the compiler's own two clock lines read 139 s and cargo's `Finished` line reads `2m 18s`;
- the pool:
  7.7 s;
- the arm:
  9.8 s,
  and 1.0 s by the harness's own line;
- the arm log pulled:
  8.2 s;
- destroy:
  29.6 s;
- the billed window:
  609.3 s,
  or 10.2 minutes,
  against the control's 1,790.8 s.

The arm passed with its fifteen `LOCK` lines and no `SKIP` line,
and its harness's own summary line reads `1 passed; 0 failed; 1397 filtered out; finished in 0.50s`.
The machine's own memory peaked at `AnonPages` 4,991,836 kB (4.76 GiB) inside the build window,
with `MemAvailable` never below 25,806,044 kB (24.61 GiB),
and its 6 GiB swap file was never written to.

## `outside-c3-32-flex`, run 1: a machine that ran no arm

`yu-out-1` was made for the outside arm and stopped inside its preparation,
so its line in `summary.tsv` carries `arms-passed` `no` and its billed window holds no arm.

What ran before the stop:

- the slot wait:
  860.6 s,
  the two slot files both held by other rounds' builds;
- the image:
  the tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` already stood,
  so this round used it and built nothing,
  and its `image-build` line is 0.036 s;
- the container build at four jobs:
  224.2 s by this host's clock,
  of which the container's own two clock lines read 221 s;
- its container's `memory.peak`:
  4,722,368,512 bytes,
  or 4.40 GiB,
  with `memory.events` reading `max 0`,
  `oom 0` and `oom_kill 0`;
- its two artifacts:
  the test binary 18,369,456 bytes and the wrapper 32,560,528 bytes,
  each `GLIBC_2.39`;
- this host while the build ran:
  a one-minute load average of 9.1 to 13.6,
  and `MemAvailable` 13.0 to 20.3 GiB;
- create:
  84.5 s;
  the machine's facts:
  8.1 s;
- then the recipe's preparation stopped:
  `mvm exec exited 1`,
  and the log holds `mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`;
- the destroy:
  `mvm` accepted the delete at `2026-11-30T05:30:27Z`,
  and the listing let the machine go at `2026-11-30T05:30:50Z`,
  and the recipe's own destroy step then reported failure,
  because its listing read met a second `500`.

Its billed window,
from the create's issue to `mvm`'s own line that the machine was gone,
is 177.3 s.
The stop is the provider's answer and not the size:
the same size prepared in 251.6 s in `inside-c3-32-flex` run 1.
The two instants of its `destroy` line are read from the arm's own `destroy starting` line and from `mvm`'s last line,
because the step threw before the script could time it.

## What this round did not measure, and why

- The second run of each arm,
  the two `c3-32-flex` arms and the quota arithmetic are recorded below as they land,
  and this section names any of them that could not be made.
- No arm ran twice at once and no machine of this round stood beside another of its own:
  one machine alive at a time.
- No wrapper executable and no wrapper test ran on the measuring host:
  every arm ran in the rented machine.
