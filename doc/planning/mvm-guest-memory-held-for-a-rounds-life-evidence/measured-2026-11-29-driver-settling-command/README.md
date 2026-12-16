# The settling-command driver's guest round, measured three ways

**Unapproved and non-final.**
An agent wrote this folder and ran the measurements in it;
the owner declares the work complete.
What was done and checked is stated here,
and what is open stands under "What was not measured,
and why".

This folder holds one measurement round's readings,
and nothing outside it.
It belongs to `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
parts "Should the crate's test binaries be built outside the guest?"
and "The route with the fewest minutes",
and it answers the owner's correction of 2026-11-29 for one driver,
the settling command's
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where a guest round's test binaries are built:
not answered,
and corrected").

Three arms,
each run twice,
one rented machine alive at a time:

- `inside-standing`:
  the driver's own route today,
  the crate's test binaries built inside a `b3-8-flex` machine at the job count the driver fixes;
- `outside-standing`:
  the same binaries built in a container on this machine while a `b3-8-flex` machine is created and prepared,
  pushed in,
  and the driver's arm started from the pushed binary;
- `inside-b3-16-flex`:
  the same build inside a `b3-16-flex` machine,
  at the job count that size gives the build by the rule of the proposal's part "A larger size,
building inside at more jobs".

## The commit measured, and when

The tree measured is this branch's `a0c31869265f010c620bb4e33804e44109d1d5d0`
(2026-11-29T19:34:16-05:00),
a merge of `main` into
`docs/git-policy-cli-guest-build-measurement-the-settling-command-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`.

No source file of any package is changed by this round,
so every arm runs the driver exactly as that commit holds it.
The round's own scripts live in its scratch folder and reach no commit;
the commands each arm ran are written out below,
so a reader can repeat an arm without them.

## The driver as it stands

`package/git-policy/cli/e2e/settling-command-guest.ts` builds the crate's test binaries inside the guest and runs one arm.
What it compiles and what its arm starts,
checked against that file and not against the proposal's list:

- the build is `cargo build --release --tests --locked --features test-only-switches --jobs 1`,
  at `/opt/settling-command`,
  after the guest's own `swapon` of a 6 GiB swap file;
- the arm is
  `cargo nextest run --release --locked --features test-only-switches --lib --run-ignored all --no-capture --status-level fail --filterset "test(the_settling_command_guest_arms)"`;
- the arm prints four marker lines,
  `SETTLING stands=refused`,
  `SETTLING gone=settled`,
  `SETTLING checkout=records-only` and `SETTLING done`,
  and a line beginning `SKIPPED` is a failed run;
- the test binary the arm starts is the library's own,
  `--lib`,
  whose test lives in `src/native/worktree_clone_record_settling/settling_guest_arm_tests.rs`;
  the arm builds its own file-backed pool and destroys it;
- the driver hands the arm `CLI_GIT_ZFS_SETTLING_GUEST` as the backend's hostname form,
  which is `mvm-<name>` on a rented machine.

The proposal's part "How many builds,
and with what job count" and its list that begins "one line for each of the
eighteen drivers" say the settling driver builds `--release --tests` with `--jobs 1` and that its arm is
`cargo nextest run --lib` with `--run-ignored all`.
Both hold at this commit.
What the page's line does not say,
and the file does,
is the arm command's three further words,
`--no-capture`,
`--status-level fail` and `--filterset "test(the_settling_command_guest_arms)"`,
and that the arm prints four marker lines rather than the lock driver's fifteen.

## The guest

Every arm's machine,
as the create's own line printed it and as the machine answered about itself before its preparation was trusted.
The create read
`b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), 0.097985 CAD per
hour counting the instance, its public IPv4 address and its local storage, excluding tax`.
The machine answered `Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
`MemTotal` 7,937,936 kB and 2 vCPUs,
and its hostname is the `mvm-<name>` form the arm compares against.
Its OpenZFS userspace and module answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1` after its preparation.

The `b3-16-flex` machine answers the same facts for its own size,
4 vCPUs and 16000 MiB,
and its `MemTotal` is the number the job-count rule divides.

## The commands each arm ran

Every guest step of the driver goes through the driver's own mise task,
with the backend and the size in the environment and nothing else changed:

```sh
# package/git-policy/cli: the driver's create, prepare and destroy
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex \
  MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 \
  mise run //package/git-policy/cli:e2e:settling-command -- <create|prepare|destroy> --name yl-i1 --log-dir <folder>
```

The regions are every region but the first the provider's own `mvm --backend ovh update` order gives,
because the first is the one whose quota holds the 8 and 16 vCPU sizes the rounds beside this one measure.
A create that met a full region walked to the next,
which the machine's own create line names,
and no file here says which region a machine of this round stood in.

The driver's `run` step was not run as one command:
it pushes,
builds and arms in three commands,
so that each is timed on its own.
The three are the driver's own helper calls with the driver's own words:

```sh
# the driver's own snapshot push (bin/mvm-guest-host-command.ts, pushWorktreeSnapshot)
mise exec -- node <the round's own step program> source-push yl-i1 <folder>
# the driver's own build script (e2e/settling-command-guest.ts, the build array), at the job count this arm names
mise exec -- node <the round's own step program> build yl-i1 <folder> <jobs>
# the driver's own arm script (e2e/settling-command-guest.ts, the arm array), whole and unchanged
mise exec -- node <the round's own step program> arms yl-i1 <folder>
```

`mise exec --` is what puts the five OVHcloud names in the environment of a `node` the round starts itself;
a bare `node` does not receive them,
and the round's first attempt at a facts step failed on exactly that line
(`OVH_APPLICATION_KEY is required for the ovh backend`).

The build step's script is the driver's own lines with two additions:
the job count is a value rather than the driver's `--jobs 1`,
and `echo "BUILD-START $(date --iso-8601=seconds)"` stands before the compiler and `BUILD-END` after it,
so the build has a reading on the guest's own clock as well as on this host's.
Nothing else differs,
and `inside-standing`'s build is those lines at `--jobs 1`,
which is the driver's own count.

The guest's sampler is the one the proposal's evidence describes:
`AnonPages`,
`MemAvailable`,
`SwapFree` and `SwapTotal` from `/proc/meminfo` every five seconds,
started detached through the driver's own detached-script helper,
and stopped by removing the file its loop tests.

The container build is the proposal's CachyOS route:

```sh
# the round's own script: one podman run in its own capped scope, while it holds one of the two slot files
flock --exclusive --nonblocking --conflict-exit-code 200 <slot file> \
  systemd-run --user --scope --slice=agent-work.slice \
    -p MemoryMax=16G -p CPUQuota=400% -p TasksMax=2048 -p IOWeight=1 -p RuntimeMaxSec=10800 \
    podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
      --volume <snapshot>:/opt/settling-command:ro --volume <output>:/out:rw \
      --env CARGO_TARGET_DIR=/out/target --env CONTAINER_JOBS=4 \
      localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 sh /round/container-build-inner.sh
```

and the script inside it runs the driver's own words as a cross build:

```sh
# the round's own container script
cargo zigbuild --release --tests --locked --features test-only-switches \
  --jobs 4 --target x86_64-unknown-linux-gnu.2.39 --message-format=json-render-diagnostics
```

## How a binary built outside is started the way the arm starts it

The arm as the driver stands is a `cargo nextest run` on the library's test target,
so three things would have to hold for the pushed binaries to serve it:
`cargo` must judge the pushed target folder fresh,
nextest must find the binaries where it looks,
and the driver's `run` step must not wipe the crate path and rebuild before the arm.
This round measured which of them hold and which do not;
the readings stand in each `outside-standing` arm's section below and in `readings/outside-standing-run-*-arm.log.txt`,
which holds the three probes the arm ran before it started the test binary.

## The arms, one at a time

Each arm's steps are in `steps.tsv`,
one line a step;
the figures below are read from that table and from the logs beside it.

### `inside-standing`, run 1, `b3-8-flex`, one job

The machine `yl-i1`,
created 2026-11-29T20:53:22-05:00 and destroyed 2026-11-29T21:44:22-05:00.

- create:
127.0 s;
- the guest's own facts:
7.0 s;
- prepare:
784.0 s,
after which the machine answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`;
- the sampler's start:
42.0 s;
- the source push:
39.0 s;
- the crate's build:
1,938.0 s on this host's clock,
  and the guest's own clock reads 2026-11-30T02:11:03+00:00 to 2026-11-30T02:42:11+00:00,
  with `cargo`'s own line `Finished \`release\` profile [optimized] target(s) in 31m 06s`;
- the sampler's stop and pull:
32.0 s;
- the arm:
44.0 s;
- the pull of the arm's own log:
10.0 s;
- destroy:
29.0 s.

The build's peak,
from the sampler's 374 samples inside that window,
is `AnonPages` 7,240,300 kB (6.90 GiB) at 2026-11-30T02:34:31+00:00,
with `MemAvailable` down to 216,052 kB (0.21 GiB) at 2026-11-30T02:33:16+00:00,
and the 6 GiB swap file written to by 210,644 kB at its low point.

The arm passed:
all four marker lines were read in the pulled log,
no `SKIPPED` line stands there,
and the test binary's own summary reads
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11636 filtered out; finished in 0.61s`.

The billed window is 3,060.0 s (51.0 minutes),
and it is also the arm's wall clock,
because the machine is created first and destroyed last.

### `inside-standing`, run 2, `b3-8-flex`, one job

The machine `yl-i2`,
created 2026-11-30T03:47:52-05:00 and destroyed inside the destroy step's own bound at 2026-11-30T04:31:45-05:00.

- create:
97.7 s;
- the guest's own facts:
11.4 s;
- prepare:
640.8 s,
against run 1's 784.0 s,
on the same size and the same words;
- the sampler's start:
48.1 s;
- the source push:
14.4 s;
- the crate's build:
1,597.0 s on this host's clock,
  with the guest's own clock reading 2026-11-30T09:02:05+00:00 to 2026-11-30T09:27:36+00:00
  and `cargo`'s line `Finished \`release\` profile [optimized] target(s) in 25m 29s`;
- the sampler's stop and pull:
29.6 s;
- the arm:
56.4 s;
- the pull:
9.4 s;
- destroy:
122.0 s,
which is the step's own span and not a clean delete:
the provider answered 500 to a read of the instance,
the recipe's 120 s bound killed `mvm destroy` (`spawnSync mvm ETIMEDOUT`),
  the arm's own trap asked again,
and the listing that came back then was empty of the project's machines.
  The machine had left the listing by 2026-11-30T04:34:19-05:00,
so the window's last two and a half minutes are uncertain and the figure here is the step's own end.

The build's peak,
from the sampler inside that window,
is `AnonPages` 7,269,576 kB (6.93 GiB).

The arm passed with all four marker lines and no `SKIPPED` line.

The billed window is 2,633.0 s (43.9 minutes) and it is also the arm's wall clock.
Against run 1's 3,060.0 s it is 427.0 s shorter,
which is 14 percent:
this host was quieter in run 2,
and both the preparation (784.0 s against 640.8 s) and the guest's build
(1,938.0 s against 1,597.0 s) moved with it.
That 427.0 s is the spread the control itself carries,
and no difference between arms smaller than it is called a difference here.

### `outside-standing`, run 1, `b3-8-flex`, four jobs in the container

The machine `yl-o1`,
created 2026-11-30T02:28:50-05:00 and destroyed 2026-11-30T02:42:58-05:00.

The container build was issued at 2026-11-30T02:28:39-05:00 after a wait for a slot of 1,240.7 s (20.7 minutes),
which is the wall clock this route pays and no billed second;
the two slot files were held by other rounds' builds for that whole time,
and this machine's own load average was 12.91 with 19.7 GiB of its memory available when the build started.

- wait for a slot:
1,240.7 s,
on the wall clock and not in any machine's window;
- the container build:
447.0 s whole,
  with `cargo`'s own line `Finished \`release\` profile [optimized] target(s) in 6m 28s`;
- create:
70.6 s,
issued 10 s after the container's first `Compiling` line,
  so the build and the machine's preparation ran at the same time;
- the guest's own facts:
12.3 s;
- prepare:
648.4 s,
after which the machine answered `zfs-2.4.4-1` and `zfs-kmod-2.4.4-1`;
- the source push:
13.6 s;
- the artifacts push:
16.5 s,
of a 75,906,481-byte tarball;
- the place step:
8.4 s,
which unpacked the pushed binaries at the crate path;
- the arm:
37.2 s on this host's clock,
  of which the test binary's own summary reads `finished in 0.49s`,
  and the guest's clock reads 2026-11-30T07:42:13+00:00 to 2026-11-30T07:42:14+00:00;
- the pull of the arm's own log:
8.1 s;
- destroy:
24.2 s.

The arm passed:
all four marker lines were read,
no `SKIPPED` line,
and the test binary's summary reads
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11636 filtered out; finished in 0.49s`.

The billed window is 848.0 s (14.1 minutes),
which is 0.28 of the control's 3,060.0 s.
The arm's wall clock is 2,099.0 s (35.0 minutes),
which is 0.69 of the control's,
because the 20.7-minute wait for a slot stands in it.

The container build's own memory peak is not readable for this run:
the figure this round first read was the systemd scope's,
which held only the `podman run` client (65,124 KiB) and not the container,
because podman's systemd cgroup manager puts the container in a cgroup of its own.
The round then read the container's own `/sys/fs/cgroup/memory.peak` from inside the container,
which is what every later run of this arm states.

### `outside-standing`, run 2, `b3-8-flex`, four jobs in the container

The machine `yl-o2`,
created 2026-11-30T03:32:23-05:00 and destroyed 2026-11-30T03:46:56-05:00.

This run found a slot free at once,
so its wait for a slot is 2.0 s against run 1's 1,240.7 s,
and its wall clock is 881.0 s (14.8 minutes) against run 1's 2,099.0 s.
What did not move is the billed window:
873.0 s (14.6 minutes) against run 1's 848.0 s,
a spread of 25.0 s (3.0 percent) between the two runs.

The container build is 391.0 s whole against run 1's 447.0 s,
with `cargo`'s line `Finished ... in 6m 21s` and the load average at 7.48 with 34,768,952 kB of this machine's memory
available when it started;
its own `/sys/fs/cgroup/memory.peak`,
read from inside the container,
is 10,037,391,360 bytes (9.35 GiB),
while the systemd scope that held the `podman run` client peaked at 83,210,240 bytes.
The create is 70.0 s,
the facts 4.7 s,
prepare 659.3 s,
the source push 11.8 s,
the artifacts push 25.1 s,
the place step 12.2 s,
the arm 46.6 s,
the pull 5.4 s and destroy 31.1 s.
The arm passed with all four marker lines and no `SKIPPED` line.

Run 2's peak is the container's own and run 1's is the scope's,
which is why the two peaks in `summary.tsv` are not one quantity:
65,124 KiB for run 1's client-only scope and 9,802,140 KiB for run 2's container.

### What the arm's probes found

The act of starting the pushed binary is not the driver's own,
and this arm's log holds the three readings that say why
(`readings/outside-standing-1-arm-shell.log.txt`):

- the driver's own arm words,
asked to skip the build,
are refused by the guest's own nextest:
  `error: unexpected argument '--no-build' found`,
  and `cargo-nextest 0.9.152` prints a usage line without such an option.
  So the driver's `cargo nextest run` cannot be told to run the pushed binaries instead of building;
- the pushed binaries are not where nextest looks.
  With this target cargo reports each test executable under
  `target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/9d17e34430992a93/out/`,
  and the driver's `run` step unpacks its own snapshot over the crate path and builds before its arm,
  so nothing nextest reads from a `deps` folder is there;
- the binary itself starts and runs the arm when it is started directly,
  with the driver's four variables,
its test name as libtest's one filter and `--include-ignored`,
  which is what this arm did.

So the driver's arms cannot run from a binary built outside as the driver stands,
and what stops them is the driver's own arm command:
`cargo nextest run --release --locked --features test-only-switches --lib` both builds and reads a target folder
its build wrote,
and the flag that would stop it is not in the nextest this guest carries.

### `inside-b3-16-flex`, the job count the rule gives

The rule of the proposal's part "A larger size,
building inside at more jobs" takes the one-job build's own peak,
leaves a 2.0 GiB reserve for the rest of the guest,
and caps the count by the machine's virtual CPUs.
Run 1's peak is 7,240,300 kB,
so 15,989,964 kB of `MemTotal` holds one job under that rule,
and the four vCPUs do not raise it.
The arm therefore builds at `--jobs 1`,
and what the size buys this driver is the preparation's four cores and not a second compiler.

### `inside-b3-16-flex`, run 1, four vCPUs, one job

The machine `yl-l1`,
created 2026-11-30T02:50:00-05:00 and destroyed 2026-11-30T03:26:53-05:00,
a `b3-16-flex` of 4 vCPUs and 16000 MiB whose create read `0.179685 CAD per hour`,
and whose own `MemTotal` is 15,989,964 kB.

- create:
74.8 s;
- the guest's own facts:
6.2 s;
- prepare:
386.0 s,
against the control's 784.0 s on two cores,
and the machine answered `zfs-2.4.4-1` after it;
- the sampler's start:
32.3 s;
- the source push:
12.3 s;
- the crate's build:
1,638.0 s on this host's clock,
  with the guest's own clock reading 2026-11-30T07:59:02+00:00 to 2026-11-30T08:25:30+00:00
  and `cargo`'s line `Finished \`release\` profile [optimized] target(s) in 26m 28s`;
- the sampler's stop and pull:
19.9 s;
- the arm:
33.5 s;
- the pull:
5.4 s;
- destroy:
22.3 s.

The build's peak,
from the sampler's 318 samples inside that window,
is `AnonPages` 7,433,188 kB (7.09 GiB) at 2026-11-30T08:19:15+00:00,
with `MemAvailable` never below 8,006,956 kB (7.64 GiB) and the 6 GiB swap file never written to.

The arm passed with all four marker lines and no `SKIPPED` line.

The billed window is 2,235.0 s (37.3 minutes),
0.73 of the control's window,
and it is also the arm's wall clock.
The build is 1,638.0 s against the control's 1,938.0 s,
which is 0.85 of it and 5.0 minutes fewer;
the preparation is 386.0 s against 784.0 s,
which is 6.6 minutes fewer.
What the size did not do is raise the job count:
the rule's division gives one job,
so the whole gain is the preparation's four cores,
and the load average on this host when the build ran was the same order as the control's.

### `inside-b3-16-flex`, run 2, four vCPUs, one job

The machine `yl-l2`,
created 2026-11-30T04:35:00-05:00 and destroyed 2026-11-30T05:12:09-05:00,
with the same size line and the same `MemTotal` of 15,989,956 kB.

- create:
90.6 s;
- the guest's own facts:
8.3 s;
- prepare:
383.7 s,
against run 1's 386.0 s;
- the sampler's start:
43.3 s;
- the source push:
15.4 s;
- the crate's build:
1,559.6 s on this host's clock,
  with the guest's own clock reading 2026-11-30T09:44:45+00:00 to 2026-11-30T10:09:57+00:00
  and `cargo`'s line `Finished ... in 25m 11s`;
- the sampler's stop and pull:
28.6 s;
- the arm:
54.7 s;
- the pull:
7.0 s;
- destroy:
30.1 s.

The build's peak is `AnonPages` 7,437,960 kB (7.09 GiB).

The arm passed with all four marker lines and no `SKIPPED` line.
The billed window is 2,229.0 s (37.2 minutes),
which is 6.0 s from run 1's 2,235.0 s:
this arm's two runs agree to 0.3 percent.

## The three arms beside each other

`summary.tsv` holds one line an arm and run,
and each line's two ratios are taken against the control run made nearest to it in time.
Read from it:

- the control,
`inside-standing`:
run 1 bills 3,060.0 s and run 2 bills 2,633.0 s,
  so the control's own two runs spread by 427.0 s,
which is 14 percent;
- `outside-standing`:
run 1 bills 848.0 s,
which is 0.28 of control run 1 and 0.32 of control run 2,
  and run 2 bills 873.0 s,
which is 0.29 and 0.33.
  The route's own two runs spread by 25.0 s,
which is 3 percent;
- `inside-b3-16-flex`:
run 1 bills 2,235.0 s and run 2 bills 2,229.0 s,
a spread of 6.0 s or 0.3 percent,
  and they are 0.73 and 0.73 of control run 1 and 0.85 and 0.85 of control run 2.

What each comparison carries:

- the outside route is faster than the control in every pairing,
by 71 to 72 percent,
  and its own spread is 3 percent,
so that difference is far outside this round's noise;
- the bigger size is faster than the control in every pairing too,
by 15 to 27 percent,
  and its own two runs agree to 0.3 percent,
  but the control's own spread is 14 percent,
so 15 percent is at the margin of it:
  the parts that moved are the preparation,
halved (383.7 and 386.0 s against 784.0 and 640.8 s),
and the build,
  3.6 to 6.3 minutes shorter (1,560 and 1,638 s against 1,597 and 1,938 s),
while the job count the rule gives stayed one.

The wall clock follows the bill for every arm except the outside route's run 1,
whose 1,240.7 s wait for a slot stands in it and in no machine's window.

## Files in this folder

- `README.md`:
this file.
- `steps.tsv`:
one line a step,
with this host's clock at each end and a second line where the guest timed the step itself.
- `summary.tsv`:
one line an arm and run,
with its billed window,
its wall clock,
its build and its ratios to the control.
- `readings/`:
the logs behind every line,
masked.
  The folder is named `readings` and not `logs` because this repository's `.gitignore` ignores any folder called `logs`.

## Nothing here names a machine that is alive

Every machine this round made was destroyed by its name before the next was created,
and the last listing taken names none of them.
The labels of destroyed machines stand here,
and no address,
provider identifier,
project,
account or region.

No listing of the project's machines is kept as evidence.
Each arm's `listing-counts.txt` opens with the sentence that the listing was filtered to this round's prefix,
`yl-`,
and holds two numbers and no machine line;
the listing taken after the last destroy reads no line of that prefix,
and five lines in all.

## What each route stores for good, and what it gives up

This section is about the three routes as the driver would run them every day,
and it makes no recommendation:
the round that ranks the routes from every round's figures runs after this one.

`inside-standing` stores nothing new.
The driver's file stays as it is,
with `--jobs 1` a literal in it and the crate built at `/opt/settling-command`;
the round names the size in its own command;
the guest's 6 GiB swap file is one the driver already makes.
It gives up the billed minutes the build adds inside the machine,
which run 1 measured at 1,938 s on this host's clock,
and the room a second compiler would need:
the build peaked at 6.90 GiB inside a guest that holds 7.57 GiB,
`MemAvailable` fell to 0.21 GiB and the swap file was written to,
so a second job has nowhere to go on this size.
It spends nothing on this machine.

`outside-standing` stores an image under a tag,
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`,
3.83 GB,
and the Containerfile that builds it:
the newest CachyOS image this machine's CPU runs,
`base-devel`,
`binutils`,
`file`,
`jq`,
`zig` and `cargo-zigbuild` from that image's own packages,
and the recipe's pinned `rustup` 1.29.3 and Rust 1.100.0 checked against the recipe's own sha256.
It stores a container build step at four jobs and a target of glibc 2.39,
an artifacts push,
a place step that unpacks the pushed binaries at the crate path,
and a changed arm step in the driver,
because the driver's arm as it stands is a `cargo nextest run` and a pushed binary is started by libtest instead.
It stores the two slot files wherever more than one round builds at once,
and it stores the wait for a slot whenever both are held.
It gives up the driver's own arm words:
nextest's one process per test,
its status levels and its filterset language are not in play for an arm started from the pushed binary,
and the binary must be started with `--include-ignored` where the driver runs an ignored test.
It spends four processors and up to 10 GiB of this machine's memory for the length of the build,
holds one of two build slots while it does,
and keeps an image current as the resolver's CachyOS tag moves.
The crate path must be the same in the image and in the guest,
because the binary bakes it,
and the target triple reaches the artifact's path,
so the guest holds `target/x86_64-unknown-linux-gnu/...` and not `target/release/...`.

`inside-b3-16-flex` stores the size in the round's command and,
wherever the rule gives a job count other than the driver's literal,
a way to run the driver's own build words at that count.
This round used a script of its own and changed no driver;
a driver change would store one value,
a job-count option,
in the driver's file.
It gives up 16000 MiB of a region's quota for each machine where three `b3-8-flex` machines fit,
and about 1.8 times the money an hour,
which the owner's rule does not weigh against minutes.
For this driver the job count does not rise,
because the rule divides the machine's memory by the one-job peak and this build's peak leaves room for one job.

## What was not measured, and why

- The outside route's container peak for run 1:
that run's figure is the systemd scope's own,
which held only the `podman run` client,
and the container's own `/sys/fs/cgroup/memory.peak` was read from run 2 onward.
  Run 2's 9,802,140 KiB is the container's own.
- A third run of any arm:
two exist for each,
and the spreads they give are stated above.
- Any canonical build,
lint or test of a package:
this round changes no source file of any package.
- A guest of any kind on this machine,
and any command that opens `/dev/zfs` here:
no local guest was made.
- The money any route costs:
the owner's rule counts minutes,
and no figure here weighs money against them.
- A container build at a job count other than four:
the brief fixes four,
and the round started no second build to compare.
