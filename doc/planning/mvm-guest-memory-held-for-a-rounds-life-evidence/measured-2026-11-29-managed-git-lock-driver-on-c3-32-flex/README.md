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

## The commit measured, and when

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

## The control, run 1: `b3-8-flex`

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

## The four facts of every machine

- every machine booted `Ubuntu 24.04.4 LTS`,
  `VERSION_ID=24.04`,
  kernel `6.8.0-136-generic`,
  and every prepared one ran OpenZFS `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`,
  module `2.4.4-1`;
- the two `b3-8-flex` machines printed the create's line
  `made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`;
- the seven `c3-32-flex` machines printed
  `made as typed, is c3-32-flex (16 vCPUs, 32000 MiB (31.25 GiB) of memory, which OVHcloud lists as 32 GiB, 50 GB of disk), 0.599985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`.

Each machine's own file holds its own reading:
`<label>-guest-facts.log.txt` for the release,
kernel,
`nproc` and `MemTotal`,
`<label>-guest-openzfs.log.txt` for its OpenZFS,
and `<label>-mvm-create.log.txt` for the create's line.
The three machines whose create never reached their facts,
`yu-out-1`,
`yu-out-1b` and `yu-out-2`,
hold what they reached:
the first two their release and kernel,
the third only its create's line.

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

## `outside-c3-32-flex`: three attempts that ran no arm, and run 1

Four attempts were needed before one ran the arm.
The three that ran no arm stand in `steps.tsv` under the run labels `stopped-1`,
`stopped-2` and `stopped-3`,
and the measured run is `1`.
Each attempt waited for a container-build slot,
and that wait is the outside route's own cost here:
860.6 s,
2,741.8 s,
0.076 s and 0.074 s,
in that order,
while twenty-two rounds asked this machine for builds in the same hours.

`stopped-1`,
machine `yu-out-1`:

- the container build 224.2 s,
  of which the container's own lines read 221 s;
- its `memory.peak` 4,722,368,512 bytes,
  or 4.40 GiB,
  with `memory.events` all zero;
- its two artifacts 18,369,456 and 32,560,528 bytes,
  each `GLIBC_2.39`;
- create 84.5 s,
  the machine's facts 8.1 s;
- then the recipe's preparation stopped with `mvm exec exited 1`,
  and the log holds `OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`;
- destroy 34.1 s,
  and a billed window of 177.3 s.

`stopped-2`,
machine `yu-out-1b`:

- the container build 245.2 s,
  of which the container's own lines read 241 s,
  at a one-minute load average of 13.6 to 34.5 and `MemAvailable` down to 14.4 GiB;
- its `memory.peak` 4,331,339,776 bytes,
  or 4.03 GiB;
- create 76.1 s,
  the machine's facts 5.0 s,
  the preparation 253.8 s,
  its OpenZFS 5.1 s;
- the source push 11.2 s,
  the artifacts push 8.5 s,
  the unpack 5.0 s;
- then this round's own script stopped it:
  `cargo zigbuild` writes this crate's test target under
  `target/x86_64-unknown-linux-gnu/release/build/<package>/<hash>/out/native_binary-<hash>`,
  and the script looked for the binary under `release/deps/`;
  the fix is one line of the script and no package's source;
- destroy 27.9 s,
  and a billed window of 392.6 s.
  This stop is this round's defect and not the route's.

`stopped-3`,
machine `yu-out-2`:

- the container build 226.3 s,
  of which the container's own lines read 223 s,
  and its `memory.peak` is not kept because the next attempt's build wrote over that log;
- create 69.2 s;
- then the recipe's shared-folder step met the same `500` from OVHcloud,
  and the recipe's own removal of what a failed create left met it too,
  so the machine stood and this round destroyed it by its name at `2026-11-30T08:41:33Z`,
  eleven minutes after it was ready;
- a billed window of 737.4 s.
  It is the one machine of this round that a provider answer left standing,
  and the listing this round read after it showed no machine of this round's prefix.

`run 1`,
machine `yu-out-3`,
the whole arm:

- the slot wait 0.074 s,
  the first slot free at the first try;
- the container build 211.6 s,
  of which the container's own lines read 208 s;
- its `memory.peak` 4,279,365,632 bytes,
  or 3.99 GiB,
  with `memory.events` all zero;
- its two artifacts 18,369,456 and 32,560,528 bytes,
  each `GLIBC_2.39`;
- this host while that build ran:
  a one-minute load average of 12.0 to 16.2,
  and `MemAvailable` down to 10.8 GiB;
- create 81.0 s,
  the machine's facts 5.7 s,
  the preparation 261.6 s,
  its OpenZFS 4.0 s;
- the source push 9.8 s,
  the artifacts push 7.5 s,
  the unpack 5.9 s,
  the pool 7.6 s;
- the arm 7.0 s by this host's clock and 1.0 s by the harness's own line,
  which reads `1 passed; 0 failed; 1397 filtered out; finished in 0.53s`;
- the arm log pulled 8.4 s,
  destroy 32.3 s;
- the billed window 440.8 s,
  or 7.3 minutes,
  which is 0.254 of the control run 2 beside it.

The arm passed with its fifteen `LOCK` lines and no `SKIP` line.
The machine's own memory is in `yu-out-3-guest-memory.log.txt`,
and its four facts are the same as the other `c3-32-flex` machines':
`Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
`MemTotal` 32,089,144 kB,
`nproc` 16,
with OpenZFS `zfs-2.4.4-1` after the preparation.

## The control, run 2, and what the two runs of the control say between them

`yu-ctl-2`,
the second `b3-8-flex` machine,
the same arm as run 1.

- create 65.0 s,
  the machine's facts 7.2 s,
  the preparation 658.2 s,
  its OpenZFS 11.3 s,
  the source push 17.3 s;
- the build 910.4 s by this host's clock,
  of which the compiler's own lines read 855 s,
  and cargo's `Finished` line reads `14m 15s`;
- the pool 6.8 s,
  the arm 5.9 s,
  the arm log pulled 10.2 s,
  destroy 35.5 s;
- the billed window 1,737.8 s,
  or 29.0 minutes;
- `AnonPages` 2,706,848 kB (2.58 GiB) at the build's peak,
  `MemAvailable` never below 4,731,404 kB (4.51 GiB),
  the swap file never written to;
- the fifteen `LOCK` lines and no `SKIP`,
  with the harness reading `1 passed; 0 failed; 1397 filtered out; finished in 0.56s`.

The two control runs are 1,790.8 s and 1,737.8 s,
a spread of 53.0 s,
or 3.0 percent,
and their builds are 926.4 s and 910.4 s beside peaks of 2,665,272 and 2,706,848 kB.
So a difference between two arms below 3.0 percent of a control's window is inside this round's own spread,
and the page's yardstick for this route is wider still,
3.0 minutes over three committed windows.

## What the quota holds of this size at once, and what that means for eighteen drivers

Computed from the provider's own numbers,
read by this round:

- the quota read at `2026-11-30T04:02:16Z` by `mise run //package/mvm/cli:run -- --backend ovh update`,
  which reports each region's used of its maximum:
  the first region in the order a create tries holds 2 of 8 instances,
  4 of 34 cores and 16000 of 44000 MB,
  and each of the other eight regions holds 3 instances,
  6 cores and 25000 MB in all;
- the size asks 1 instance,
  16 cores and 32000 MB.

By instances alone the first region holds 8 machines and each other region 3.
By cores the first region holds two,
`floor(34 / 16)`,
and each other region none,
`floor(6 / 16) == 0`.
By memory the first region holds one,
`floor(44000 / 32000)`,
and each other region none.
So the whole project holds one `c3-32-flex` machine at a time,
and the bound that decides it is memory in the first region,
and cores everywhere else.

What that means for eighteen equal drivers:
one of them runs and the other seventeen wait,
and with this round's measured inside window of 609.3 s the eighteen take eighteen waves,
about 183 minutes,
or three hours,
end to end.
A `b3-8-flex` machine of 8000 MB packs three times a region of 25000 MB and five times the first region's 44000 MB,
so the same eighteen drivers fit twenty-nine places and all start at once:
that size's committed windows are 13.0 to 32.3 minutes and every one of the eighteen runs inside a window of its own.
This is arithmetic on figures read and windows measured,
marked as computed,
and the owner's to weigh.

## `outside-c3-32-flex`, run 2

`yu-out-4`,
the same arm as run 1,
and the second measured run of it.

- the slot wait 0.077 s;
- the container build 227.2 s,
  of which the container's own lines read 222 s;
- its `memory.peak` 4,156,473,344 bytes,
  or 3.87 GiB,
  with `memory.events` all zero;
- this host while that build ran:
  a one-minute load average of 3.1 to 11.6,
  and `MemAvailable` down to 18.6 GiB;
- create 79.3 s,
  the machine's facts 7.9 s,
  the preparation 256.0 s,
  its OpenZFS 9.4 s;
- the source push 20.9 s,
  the artifacts push 10.9 s,
  the unpack 9.0 s,
  the pool 7.4 s;
- the arm 7.3 s by this host's clock and 1.0 s by the harness's own line;
- the arm log pulled 9.1 s,
  destroy 29.5 s;
- the billed window 467.9 s,
  or 7.8 minutes,
  which is 0.269 of the control run 2 beside it.

The arm passed with its fifteen `LOCK` lines and no `SKIP` line,
and its machine is a `c3-32-flex` of the same four facts as the others.

## What the three arms say

Two runs of each arm,
each beside the control run nearest to it in time:

- the control on `b3-8-flex` at one job:
  1,790.8 s and 1,737.8 s,
  which is 29.9 and 29.0 minutes,
  and its own two runs are 53.0 s apart,
  or 3.0 percent;
- the inside build on `c3-32-flex` at eleven jobs:
  609.3 s and 598.6 s,
  which is 10.2 and 10.0 minutes,
  and 0.351 and 0.344 of the control;
- the outside build on `c3-32-flex` at four jobs:
  440.8 s and 467.9 s,
  which is 7.3 and 7.8 minutes,
  and 0.254 and 0.269 of the control.

So the size alone,
with the build still inside the machine,
divides a round's billed window by about 2.9,
and the size with the build in a container divides it by about 3.8,
and both gaps are twenty times the control's own spread.
What the size does to the two parts a round is made of:

- the preparation,
  654.1 and 658.2 s on two cores,
  becomes 251.6 and 254.2 s on sixteen,
  which is about 2.6 times faster,
  and it is the same work with the same packages;
- the build,
  926.4 and 910.4 s at one job on two cores,
  becomes 194.2 and 174.0 s at eleven jobs on sixteen,
  which is 4.8 to 5.2 times faster inside the machine;
  in the container at four jobs it is 211.6 and 227.2 s,
  and it hides inside the create and the preparation,
  which take 335 to 350 s together;
- the build's peak,
  2,665,272 and 2,706,848 kB of `AnonPages` at one job,
  becomes 4,991,836 and 4,946,912 kB at eleven,
  and no machine's swap file was ever written to;
- the container's peak,
  a cgroup figure that counts page cache,
  is 4,279,365,632 and 4,156,473,344 bytes,
  which is 3.99 and 3.87 GiB,
  and no container met its memory bound.

The waits this round paid,
each its own line in `steps.tsv`:

- for room,
  642.7 s before the probe's create and 1,267.7 s before `inside-c3-32-flex` run 2's,
  and an attempt that never got room waited 1,999.6 s;
- for a container-build slot,
  860.6 s and 2,741.8 s in two of the outside attempts,
  and 0.074 s,
  0.076 s,
  0.077 s and 0.077 s in the four that found one free.

The waits are the figure the owner's correction asks for:
on this size a round waits for the whole first region's memory,
and on the outside route it also waits for one of the two build slots.

## What this round did not measure, and why

- Nothing else on this size.
  The round measures one driver's one arm,
  the lock driver's `zfs_managed_lock_guest`,
  which is one test of 1,397,
  so what it says about a size is what that one arm costs.
  The two heavier drivers' builds,
  whose one-job peaks the proposal page puts at 6.6 to 7.0 GiB,
  are not measured here at any job count.
- No arm ran twice at once and no machine of this round stood beside another of its own:
  one machine alive at a time,
  as the brief asks,
  and the waits in `steps.tsv` are what that costs.
- No wrapper executable and no wrapper test ran on the measuring host:
  every arm ran in the rented machine,
  and the only compile on this machine was the outside arm's container build.
- A fifth job count is not measured:
  eleven is what the rule gives,
  and whether twelve would help on sixteen virtual CPUs is not shown.
- The outside route's container build was not re-run at two jobs,
  because no container met its memory bound and the brief asks for that second run only then.
- The quota arithmetic is computed from the provider's own numbers read once,
  at `2026-11-30T04:02:16Z`;
  this round did not read each region's quota again before each create,
  because a create reads them itself and reports the region it took.
- This record is unapproved and non-final,
  and the owner declares it complete.
