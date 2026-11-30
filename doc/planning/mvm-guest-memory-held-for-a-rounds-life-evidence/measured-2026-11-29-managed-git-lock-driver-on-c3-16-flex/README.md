# What the size `c3-16-flex` does to the managed-git-lock driver's round

This folder is one measurement round of 2026-11-29.
It reports what the size `c3-16-flex` (8 vCPUs,
16000 MiB,
50 GB of disk) does to the round of the managed-git-lock driver,
whose file is `package/git-policy/cli/e2e/managed-git-lock-guest.ts`,
measured beside a control on the size rounds name today,
`b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB of disk).

It is unapproved and non-final,
written by an agent,
and the owner declares it complete.
It states what was done and checked,
and what is open,
in the last part of this file.

## What the size is, as the provider's own list gave it

The size is `c3-16-flex`,
which `mvm` reported as
`c3-16-flex (8 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk), the flexible twin of c3-16, 0.307985 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`,
at `2026-11-30T02:39Z`.
It is the flexible twin of `c3-16`,
which is what this round takes,
and no GPU size was asked for.

## The job count the size gives, and the bound that decided it

The rule is the one the proposal sets out in its part on a larger size building inside at more jobs:
the one-job build's own peak,
a reserve of 2.0 GiB for the rest of the guest,
capped by the virtual CPUs.

The one-job peak this round measured is the control's own:
`AnonPages` 2,638,352 kB (2.516 GiB) of a `b3-8-flex` machine,
read from that machine's own `/proc/meminfo` every five seconds,
at 2026-11-30T02:31:29Z,
with the whole machine's life never reading higher.
The size's `MemTotal` is 15,989,964 kB (15.25 GiB),
which is what the proposal's own `b3-16-flex` figure is,
so 15.25 GiB less the 2.0 GiB reserve leaves 13.25 GiB,
and 13.25 divided by 2.516 is 5.27,
which is five jobs.

The virtual CPUs are 8,
so five is below them and **memory decides the job count,
not cores**.
The arm therefore builds at `--jobs 5`.
The proposal's one run above the standing size,
on `b3-16-flex` with 4 vCPUs,
was capped by its cores at four;
this size is not.

## What was run, and on which commit

Six arms,
two runs each,
one machine alive at a time:

- `control-inside-standing`:
  the driver's own steps on `b3-8-flex`,
  its build in the guest at the driver's own `--jobs 1`;
- `inside-c3-16-flex`:
  the same steps on `c3-16-flex`,
  its build in the guest at `--jobs 5`,
  which is the one change the driver's own build words take;
- `outside-c3-16-flex`:
  the same steps on `c3-16-flex`,
  its test binary built in a container on this machine while the machine was created and prepared,
  pushed in,
  and the arm started from it.

Every arm ran on commit `a0c3186926` of the branch
`docs/git-policy-cli-guest-build-measurement-the-managed-git-lock-driver-on-c3-16-flex-beside-the-standing-size`,
which is the `main` of 2026-11-29T19:34:16-05:00.
The driver did not change under the round.

Every machine was named with this round's prefix `yt-`,
was made by `mvm` under `MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR`,
and was destroyed by its own name when its arm had ended.

## The commands, as they were run

Each arm is one `node` program of this round's own,
run through `mise exec`,
because a mise task is what hands this worktree's five OVHcloud names to the `mvm` calls inside it,
and a bare `node` is not.

```sh
# the control, on the size rounds name, with the machine kept out of the first region
MVM_BACKEND=ovh mise exec -- node arm.ts --mode inside --arm control-inside-standing --run 1 \
  --size b3-8-flex --jobs 1 --name yt-control-1 --log-dir <logs> --steps-file <steps.tsv> \
  --regions DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1
# the size under test, built inside at the job count the size gives
MVM_BACKEND=ovh mise exec -- node arm.ts --mode inside --arm inside-c3-16-flex --run 1 \
  --size c3-16-flex --jobs 5 --name yt-big-1 --log-dir <logs> --steps-file <steps.tsv>
# the size under test, its test binary built outside and pushed in
MVM_BACKEND=ovh mise exec -- node arm.ts --mode outside --arm outside-c3-16-flex --run 1 \
  --size c3-16-flex --jobs 4 --name yt-out-1 --log-dir <logs> --steps-file <steps.tsv> \
  --slot-one <the coordinating session's slot one> --slot-two <the coordinating session's slot two>
```

A reader without this round's script can repeat the control and the inside arm through the driver's own task,
which is what those two arms' steps are:

```sh
# the control: the driver's own four steps, at its own one job
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- all --name <name>
# the inside arm: the same driver, if its build step's `--jobs 1` is changed to `--jobs 5`
MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex mise run //package/git-policy/cli:e2e:managed-git-lock -- all --name <name>
```

The outside arm has no helper on `main`,
so a reader repeats it from the proposal's part "The CachyOS build this revision made" and the design's own start:
one `podman run` in the tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
`cargo zigbuild --release --test native_binary --locked --features test-only-switches --jobs 4 --target x86_64-unknown-linux-gnu.2.39`
at `/opt/git-policy-cli-lock`,
then the two executables pushed and the test binary started directly with the driver's four variables and
`zfs_managed_lock_guest --nocapture`.

## What each step of an arm is

`steps.tsv` names a step in one of the twelve words the brief lists,
and four more that it does not,
each of which is one step of this round's own:

- `wait-for-room`:
  the time a create was refused by the provider's quota and tried again every two minutes;
- `snapshot`:
  this checkout's snapshot written as one tarball on this machine,
  which the outside arm's container build mounts and the guest's push sends;
- `guest-facts`:
  one guest script that prints the release,
  the kernel,
  the vCPU count,
  `MemTotal` and the OpenZFS version,
  read before the arm trusts the preparation;
- `pool`:
  the driver's own `pool` step,
  the file-backed pool the arm's clone lives in;
- `unpack`:
  the source tree's extraction at the crate path after its push,
  in the outside arm;
- `wait-for-build`:
  the time an outside arm waited for its container build after its source push had ended.

## What each file is

- `README.md`:
  this file.
- `steps.tsv`:
  one line a step,
  with this host's clock at each end,
  and a second line for each step the guest timed itself,
  marked `guest-log`.
- `summary.tsv`:
  one line an arm and run,
  with its billed and wall seconds,
  its build's seconds and peak,
  whether every marker line of its arm was read,
  and its two ratios to the control run made nearest to it in time.
Every log below is one file an arm and run,
named `<arm>-<run>-<what it holds>`,
so `control-inside-standing-1-mvm-create.log.txt` is the control's first run's create.

- `*-mvm-create.log.txt`,
  `*-mvm-destroy.log.txt`:
  `mvm`'s own lines for a machine's create and its destroy,
  which is where its billed window and the size's own create line are read.
- `*-list-before-create.log.txt`,
  `*-list-after-destroy.log.txt`:
  the project's listing before a create and after a destroy,
  with every machine's name,
  address and region masked.
- `*-guest-facts.log.txt`,
  `*-guest-kernel-release.log.txt`:
  what the machine answered about itself.
- `*-guest-crate-build.log.txt`:
  the in-guest build,
  as a detached script,
  with the guest's own `free` readings,
  its clock lines around the compiler,
  and the compiler's `Finished` line.
- `*-guest-pool.log.txt`,
  `*-guest-lock-arm.log.txt`,
  `*-pulled-lock-arm.log.txt`:
  the pool,
  the arm as the guest ran it,
  and the same log as this host pulled it,
  which is what the driver's own marker checks read.
- `*-host-package.log.txt`,
  `*-guest-push.log.txt`,
  `*-host-package-artifacts.log.txt`,
  `*-guest-push-artifacts.log.txt`,
  `*-guest-source-unpack.log.txt`,
  `*-guest-artifacts-unpack.log.txt`:
  the pushes and the unpackings of the outside arm.
- `*-container-build.log.txt`:
  the container build's own output,
  with `cargo`'s clock lines,
  the executables it reported,
  each one's size and glibc floor,
  and the container's own `memory.peak`.
- `*-container-out-executables.txt`:
  the paths `cargo` reported for the executables the container built.
- `outside-attempt-that-ran-no-arm-<n>-mvm-create.log.txt`:
  the create of an outside attempt that ended before its arm,
  with the provider's refusals in it where a create was refused.
- `outside-attempt-that-ran-no-arm-<n>-steps.tsv`:
  that attempt's own step table,
  from before its lines were taken out of the round's `steps.tsv`,
  with this host's clock at each end.
- `*-guest-memory.log.txt`:
  the machine's own `/proc/meminfo` every five seconds for its life,
  one sample a line.
- `*-host-load-before.txt`:
  this machine's load average and available memory when the arm started.

## What each arm measured

Every figure below is one run,
read from `steps.tsv` and from the logs beside it,
and every ratio is set beside the control run made nearest to it in time.
Two runs of each arm were asked for,
and each arm has two except the outside arm,
which is stated where it stands.
The arm's `wall-seconds` includes every wait the arm took,
the wait for room and the wait for a slot included,
so the two figures are stated apart.

### The control on `b3-8-flex`, runs 1 and 2

Both machines stood in `RBX-A`,
which the create's own line names:
`the size named outright, made as typed, is b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per hour`.
Both answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
2 vCPUs,
`zfs-2.4.4-1` with `zfs-kmod-2.4.4-1`,
and `MemTotal` 7,937,924 kB and 7,937,936 kB.

- create:
  76.7 s and 77.3 s;
- prepare:
  766.1 s and 787.9 s;
- the guest facts:
  10.7 s and 4.9 s;
- the source push:
  49.6 s and 11.3 s;
- the build at `--jobs 1`:
  1,085.8 s and 1,110.8 s by this host's clock,
  and 1,022 s and 1,061 s by the guest's,
  which are the compiler's own `Finished` lines at 17m 02s and 17m 41s;
- the pool:
  6.5 s and 7.6 s;
- the arm:
  7.3 s and 6.5 s by this host's clock,
  and 1.0 s both times by the test binary's own `finished in`;
- the pull:
  8.7 s and 8.0 s;
- the destroy:
  43.2 s and 24.4 s;
- the billed window:
  2,066.0 s and 2,041.2 s,
  which is 34.4 and 34.0 minutes,
  a spread of 24.8 s (1.2 percent);
- the build's peak:
  `AnonPages` 2,638,352 kB (2.516 GiB) and 2,649,560 kB (2.527 GiB),
  a spread of 0.011 GiB,
  with `MemAvailable` never below 4,756,396 kB and 4,825,684 kB;
- the machines' own swap files were never written to,
  and the arm passed with its fifteen `LOCK` marker lines both times.

The control's own two runs agree on their window to 1.2 percent and on their build's peak to 0.4 percent,
which is the spread every other arm's figures are held against.

### The size's inside arm, runs 1 and 2

Both machines stood in `BHS5`,
the only region whose quota has the cores for it,
and both creates printed:
`the size named outright, made as typed, is c3-16-flex (8 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk), 0.307985 CAD per hour`.
Both answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
8 vCPUs,
`zfs-2.4.4-1` with `zfs-kmod-2.4.4-1`,
and `MemTotal` 15,988,544 kB and 15,988,556 kB.

The first create was refused for room twice before it was made;
the second was made at once,
and that wait is its own step each time:

- the wait for room:
  302.6 s and none;
- create:
  68.3 s and 72.4 s;
- prepare:
  289.5 s and 339.9 s,
  against the control's 766.1 s and 787.9 s;
- the guest facts:
  12.0 s and 8.2 s;
- the source push:
  50.1 s and 9.8 s;
- the build at `--jobs 5`:
  267.0 s and 311.4 s by this host's clock,
  and 216 s and 268 s by the guest's,
  which are the compiler's own `Finished` lines at 3m 36s and 4m 27s;
- the pool:
  5.1 s and 5.1 s;
- the arm:
  6.0 s and 6.3 s by this host's clock,
  and 1.0 s both times by the test binary's own `finished in`;
- the pull:
  4.5 s and 7.6 s;
- the destroy:
  26.7 s and 30.3 s;
- the billed window:
  733.3 s and 903.8 s,
  which is 12.2 and 15.1 minutes,
  a spread of 170.5 s (23.3 percent);
- the arm's clock from its first wait to its last result:
  1,035.9 s and 903.8 s;
- the build's peak:
  `AnonPages` 3,654,736 kB (3.485 GiB) and 2,917,000 kB (2.782 GiB),
  a spread of 0.703 GiB (25.3 percent),
  with `MemAvailable` never below 11,638,196 kB (11.10 GiB) and 12,401,680 kB (11.83 GiB);
- neither machine's swap file was written to,
  and the arm passed with its fifteen `LOCK` marker lines both times.

Set beside the control run made nearest to it,
the size's inside arm bills **0.355** of the control's window in run 1
and **0.443** in run 2,
which is 0.355 to 0.443,
and takes **0.501** and **0.443** of its clock,
the first figure carrying a 302.6 s wait for room that the second does not.

Two things are worth saying about that range.
Its 170.5 s is seven times the control's own 24.8 s spread,
and the two runs' builds differ by 44.4 s of them,
so the size's own gain is 0.36 to 0.44 of the standing size's window and no narrower claim is made.
And the machine's memory was never the tight part:
the job count's arithmetic left 13.25 GiB for five `rustc` processes,
and the peak the five took was 3.49 and 2.78 GiB,
so **the virtual CPUs capped this build's speed and memory did not cap its jobs**.

### The size's outside arm, runs 1 and 2

Both machines stood in `BHS5`,
were named `yt-out-3` and `yt-out-4`,
and answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
8 vCPUs,
`zfs-2.4.4-1` with `zfs-kmod-2.4.4-1`,
and `MemTotal` 15,988,556 kB and 15,988,552 kB.

The test binaries were built in the tag `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
which stood before this round began,
so this round built no image and records no image build.
That tag was built by another round of the night,
and this round says so instead of building a second one.

- the snapshot on this machine:
  2.6 s and 2.4 s;
- the wait for one of the two slot files:
  1,080.7 s and 580.4 s (18.0 and 9.7 minutes);
- create:
  89.9 s and 83.9 s;
- prepare:
  284.6 s and 353.6 s;
- the guest facts:
  7.4 s and 5.1 s;
- the source push and its unpacking:
  12.6 s and 12.8 s;
- the container build,
  from the slot being held to the build's end on this host:
  401.0 s and 462.8 s,
  of which `cargo zigbuild` at `--jobs 4` and `--target x86_64-unknown-linux-gnu.2.39` is 234 s and 230 s,
  the compiler's own `Finished` lines reading 3m 53s and 3m 49s;
- the container's own `memory.peak`:
  4,148,449,280 bytes (3.86 GiB) and 4,269,072,384 bytes (3.98 GiB);
- the two executables it reported,
  the same bytes both times:
  the test binary 18,367,424 bytes and the wrapper 32,770,344 bytes,
  each `GLIBC_2.39`;
- the artifacts push and the extraction into the guest:
  15.1 s and 14.4 s;
- the pool:
  6.4 s and 5.3 s;
- the arm:
  9.3 s and 8.4 s by this host's clock,
  and 0.49 s and 0.63 s from the test binary itself;
- the pull:
  7.9 s and 6.1 s;
- the destroy:
  29.0 s and 25.1 s;
- the billed window:
  468.7 s and 523.6 s,
  which is 7.8 and 8.7 minutes,
  a spread of 54.9 s (11.7 percent);
- the arm's clock from its first step to its last:
  1,558.5 s and 1,113.7 s,
  of which the slot waits are 1,080.7 s and 580.4 s and the waits for room are none;
- the machines' own peak over their lives:
  `AnonPages` 78,096 kB and 53,228 kB (0.074 and 0.051 GiB),
  because neither arm started a compiler;
- the arm passed with its fifteen `LOCK` marker lines both times.

Set beside the control run made nearest to it in time,
the size's outside arm bills **0.230** and **0.257** of the control's window,
468.7 s and 523.6 s against 2,041.2 s,
and takes **0.764** and **0.546** of its clock,
1,558.5 s and 1,113.7 s against 2,041.2 s,
the slot wait dominating the second figure and none of the first.

The preparation is what the outside route keeps of the machine's own work,
and on this size it is 284.6 s and 353.6 s of the 468.7 s and 523.6 s windows,
which is 0.61 and 0.68 of them.

### The machines that ran no arm

Five attempts at the outside arm ended before their arm,
each a cost a round pays for a defect of its own script or for the provider's quota:

- attempt 1:
  it took a slot after 700.6 s and the provider refused four creates for `BHS5`'s memory over the next twelve minutes,
  so no machine was made,
  and its build ran while no machine existed;
- attempt 2:
  it took a slot after 1,269.4 s and its create was refused with `BHS5` at 32000 of 44000 MB,
  so no machine was made,
  and its build exited 1 at once because the script's own command words began at `run` instead of `podman`;
- attempt 3:
  it took a slot after 420.5 s,
  made a machine in `BHS5`,
  prepared it in 286.1 s,
  and ended when its container build never started,
  for the same missing `podman` word;
  the machine billed 813.4 s (13.6 minutes) and ran no arm;
- attempt 4:
  it took a slot after 280.2 s,
  made a machine in `BHS5`,
  prepared it in 286.7 s,
  built the two binaries in 384.2 s,
  and ended at the extraction of them,
  because the script's own `ls --long` is no option `ls` has;
  that machine billed 787.4 s (13.1 minutes) and ran no arm;
- attempt 5:
  it took a slot after 1,681.0 s,
  made a machine in `BHS5`,
  prepared it in 345.9 s,
  built the two binaries in 468.5 s,
  and ended at the same `ls --long`;
  that machine billed 963.7 s (16.1 minutes) and ran no arm.

Three machines therefore ran no arm and billed 2,564.5 s (42.7 minutes) between them,
which is 2.7 times the 15.5 minutes the two arms that counted billed,
and each of the three was destroyed by its own name inside the command that made it.
The two attempts that made no machine have no destroy line because they had nothing to destroy.


## What the provider's quota holds of this size

Every figure here was read from `mvm --backend ovh update` at `2026-11-30T01:37:27Z`,
which makes nothing,
and every count after the read is arithmetic on those numbers and marked as computed.

In the order a create tries them,
with instances,
cores and megabytes of memory used of what may be used:

- `BHS5`:
  3 of 8,
  6 of 34,
  24000 of 44000;
- `DE1`:
  3 of 3,
  6 of 6,
  24000 of 25000;
- `EU-SOUTH-MIL`:
  3 of 3,
  6 of 6,
  24000 of 25000;
- `EU-WEST-PAR`:
  1 of 3,
  2 of 6,
  8000 of 25000;
- `GRA11`:
  2 of 3,
  4 of 6,
  16000 of 25000;
- `RBX-A`,
  `SBG5`,
  `UK1` and `WAW1`:
  0 of 3,
  0 of 6,
  0 of 25000 each.

`c3-16-flex` asks 8 vCPUs and 16000 MB,
and **computed** from those numbers:

- it can stand in `BHS5` alone,
  because every other region's core quota is 6 and 8 does not fit it;
- inside `BHS5` the memory binds first:
  44000 divided by 16000 is two machines,
  where the cores would hold four (34 divided by 8) and the instances eight;
- at the read,
  with 24000 MB of `BHS5` in use,
  one machine of this size fits and not two,
  so every other round wanting one waited;
- across all nine regions the project holds **two** machines of this size at once
  (two in `BHS5` and none elsewhere),
  against **29** of `b3-8-flex`
  (five in `BHS5` and three in each of the other eight,
  because 8000 MB packs five times into 44000 and three times into 25000).

So **computed**,
eighteen drivers on this size run two at a time and sixteen of them wait,
which is nine rounds of two machines,
where the standing size holds all eighteen at once with eleven places to spare.
That is the size's own bound on the owner's correction,
which counts a wait as a cost:
the size halves a round's minutes and quarters the number of rounds the project can run beside each other.

## Choices this brief did not decide

Each of these was this round's own,
with the way not taken and what each costs.

- **When the outside arm's build starts.**
  The build starts when the arm writes a second marker file,
  which it does once its machine's create has been issued,
  so the slot is still taken first and the create is still issued while the slot is held,
  and the build begins a few seconds after the create rather than before it.
  Way not taken:
  start the build the moment the slot is held,
  which is what this round's first two attempts did.
  Cost of the way taken:
  a build that starts about 90 s into the machine's billed window instead of a moment before it,
  which is 90 s of a 469 s window;
  cost of the way not taken:
  two builds spent on machines no create could be made for,
  813.4 s and 938.6 s of machine time with no arm.
- **The job count of the inside arm.**
  Five jobs,
  from this round's own one-job control at 2.516 GiB with the proposal's 2.0 GiB reserve and the size's 15.25 GiB of `MemTotal`.
  Way not taken:
  the proposal's own 2.52 GiB figure,
  which gives the same five;
  a peak higher than 2.65 GiB would have given four,
  and four is what the proposal's `b3-16-flex` arm took,
  because that size has 4 vCPUs where this one has 8.
- **The container's four jobs.**
  Four,
  as the brief fixes it,
  not a count derived from this machine.
  What it means here:
  the container was given 4 of this machine's 32 processors and 10 of its 62 GiB of memory,
  and the machine's load average was 39 to 76 with 8.8 to 11.8 GiB available while it ran.
- **The control's regions.**
  `MVM_OVH_REGIONS` named the eight regions after `BHS5`,
  in the order `mvm --backend ovh update` printed them,
  so the control never took the memory the size under test needs.
  Way not taken:
  the default list,
  which tries `BHS5` first and would have made the control compete with the size under test.
- **The mask.**
  Every address is masked,
  the private and documentation ranges included,
  and so is every UUID and every string of 32 hexadecimal digits.
  Way not taken:
  masking only what the brief's ranges leave out,
  which would have kept an address that names nobody and gained nothing.
- **The wait for room before a create.**
  The inside arm lets the create be refused and tries again every two minutes;
  the outside arm reads the provider's own `sizes` answer once its slot is held and gives the slot back when there is no room,
  because a build spent on a machine that cannot exist measures nothing.
  Cost:
  the outside arm's wait for room is read from a listing rather than from a refused create,
  so a create can still be refused after a room read,
  which happened in the first attempt and not in the run that counted.

## What was not measured, and why

- The size's outside arm on a machine whose container build outlasts the create and the preparation.
  Here the build was hidden.
  `cargo` ended 3m 53s and 3m 49s after the slot was held,
  and the create,
  the preparation and the source push took 392.6 s and 443.6 s of that window,
  so the arm waited for its build only in the second run and only for 6.0 s.
  A driver whose build is longer than that window would wait for it inside its rented minutes,
  and nothing here measures that.
- The container build at any job count but four,
  and any peak but the two the container read,
  3.86 and 3.98 GiB.
- The image build.
  The tag stood and this round reused it,
  so the 2026-11-29 image build's own seconds are not this round's to state.
- A third run of either arm.
  Two runs each were asked for and two were made;
  the spread of the two is stated wherever a figure is compared,
  and no claim rests on a difference smaller than that spread.
- What the size does to the other seventeen drivers.
  This round measured the managed-git-lock driver's one arm alone.
- The job count above five on this size.
  Memory's arithmetic allows five and the virtual CPUs allow eight,
  and the peak the five took,
  3.49 and 2.78 GiB against the 13.25 GiB the rule leaves,
  says nothing about what six or eight would hold.
- Any region other than `BHS5` for the size under test,
  because no other region's core quota holds 8 vCPUs at all.
- Whether a `c3-16-flex` create lands in `BHS5` when the any-region walk of the coordinator's round merges.
  At the two creates this round made,
  `mvm`'s own line named `BHS5` as the only region that could hold the size.

## The search of this branch for a billed run's traces

Three sets of text were read at commit `cb553997ee` of this branch,
which is the one commit it held at the search:

```sh
# the added lines of everything this branch adds against origin/main
git diff origin/main...HEAD | grep '^+' | grep -v '^+++'
# the names of its new files
git diff --name-only --diff-filter=A origin/main...HEAD
# its commit messages
git log --format=%B origin/main..HEAD
```

That is 7,534 added lines,
123 new file names and 17 lines of commit message.
Each of these was asked of all three,
with `rg --count-matches` over the saved text:

- an IPv4 address written as four decimal groups between dots:
  **0**;
- an IPv6 address written as groups between colons:
  **0**;
- a UUID in its five hyphenated groups:
  **0**;
- a string of 32 hexadecimal digits:
  **0**;
- a host name ending in `.ovh`:
  **0**;
- an `SHA256` marker with its colon or an `AAAA`-leading run of key material:
  **0**;
- `ephemeral-` followed by eight hexadecimal digits:
  **0**.

Nothing was masked after the search,
because the round's own mask had already taken each of them out of the logs before they were committed:
the four masks the earlier rounds' copies carry,
and one more for the project's own 32-character identifier.
The logs were masked by one script of the round's own,
run once per arm and run and once per outside attempt,
and it reports its own counts of what it replaced:
2 addresses and 3 UUIDs and 2 round-folder paths for the control's first run,
2 addresses and 3 UUIDs and 2 round-folder paths for its second,
2 addresses and 3 UUIDs and 2 round-folder paths for the size's inside arm's first run,
and so on for each,
which is the same count the search then finds of none.

The commit `cb553997ee` was the round's first commit,
and a second commit carries this section.
After that second commit the same three sets were read again,
at commit `632eaebd60`,
and they were 7,580 added lines and 123 new file names and 21 lines of commit message,
with the same seven counts of none,
but for one hit the first search could not have had:
this section's own naming of the `SHA256` marker.
That naming was reworded and committed,
so that the branch the coordinating session merges names the marker and holds none of it,
and that rewording is the round's third commit.
