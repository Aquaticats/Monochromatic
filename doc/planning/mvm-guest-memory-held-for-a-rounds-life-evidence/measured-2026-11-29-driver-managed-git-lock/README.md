# What the `managed-git-lock` driver's round costs, its build inside, outside, and on a bigger machine

Unapproved and non-final.
An agent wrote this,
the round it reports is one of twenty-five started together on 2026-11-29,
and the owner decides.
It says what was run,
what each figure rests on,
what it could not measure,
and what is left open.

## What this round measured

The round of the `managed-git-lock` driver (`package/git-policy/cli/e2e/managed-git-lock-guest.ts`) on OVHcloud,
three ways,
two runs each,
one machine alive at a time,
in the order the brief names:

- `inside-standing`:
the driver's own steps on `b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB),
its build inside the machine at one job,
which is the route every driver runs today;
- `outside-standing`:
the driver's test binaries built in a container on this machine while a `b3-8-flex` machine was created and prepared,
pushed in,
and the driver's arms started from the pushed binary;
- `inside-b3-16-flex`:
the build inside a `b3-16-flex` machine (4 vCPUs,
16000 MiB,
50 GB) at four jobs.

The control is `inside-standing`.
Every other figure is stated as a ratio to the control run made nearest to it in time,
with the range across the runs.

## The commit and the tree

Measured from this branch's tree at commit `1c3aaff6c6`,
whose parent is `main`'s `a0c3186926`.
No driver,
helper,
`mvm` or package source is changed by this round:
the only commits are this folder.

The driver changed after the tree the proposal page read.
The page's list resolves against `main` at `9e13d87bbd`,
and `git diff 9e13d87bbd..a0c3186926 -- package/git-policy/cli/e2e/managed-git-lock-guest.ts` is 422 changed lines,
because the driver was rewritten onto the shared `package/git-policy/cli/bin/mvm-guest-*.ts` helpers,
after the page was written.
What the page states about this driver still holds and still has to be read off the file as it stands:

- the page:
"the managed-lock driver:
builds `--release --test native_binary` with `--jobs 1`,
and its arm is `cargo nextest run` on that target";
- the file as it stands,
line 255:
`cargo build --release --test native_binary --locked --features test-only-switches --jobs 1`,
so the page's words are right and leave out two flags the build carries:
`--locked` and `--features test-only-switches`;
- the file as it stands,
line 281:
the arm is `cargo nextest run` on that target,
with `--release`,
`--locked` and `--features test-only-switches`,
the target `native_binary`,
`--no-capture`,
`--status-level all`,
and the filterset `test(zfs_managed_lock_guest)`,
so the page's "`cargo nextest run` on that target" is right and leaves out the filterset,
which is what makes the arm run one test;
- the job cap:
the page's list says this driver's build words carry `--jobs 1`,
and they do.
The build is one job because one `rustc` of this crate's tests reaches about 7.0 GiB,
of a `b3-8-flex` machine's 7.75 GiB.

## The commands, as they were run

Every machine was made through the driver's own mise task,
with the backend,
the size and the region list in front,
and every `mvm` call of this round's own scripts went through the `mvm` package's task,
which mise hands the five OVHcloud names:

```sh
# package/git-policy/cli: one step of the driver, as every arm ran it
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 \
  mise run //package/git-policy/cli:e2e:managed-git-lock -- <step> --name <machine> --log-dir <run folder>/logs

# package/mvm/cli: one file into, or one command in, the machine
mise run //package/mvm/cli:run -- --backend ovh push <machine> <file> /mnt/shared/<file>
mise run //package/mvm/cli:run -- --backend ovh exec <machine> -- sudo --non-interactive -- sh /mnt/shared/<file>
mise run //package/mvm/cli:run -- --backend ovh pull <machine> /mnt/shared/<file> <host file>
```

The region list leaves out the first region in the order a create tries,
which is the only region whose quota holds the 8- and 16-vCPU sizes six rounds beside this one measure.
The machine a create's own line named is in each run's create log,
masked as `<region>`.

The steps of one arm,
as its own script ran them,
each with this host's clock before and after:

1. `wait-for-slot` (outside arms only):
the container-build slot,
before anything is rented;
2. `image-build` (the first outside run only):
the CachyOS image,
built once and left standing;
3. `create`:
the driver's own `create` step,
retried only while OVHcloud refuses it for room;
4. `facts`:
what the machine answers about itself,
before its preparation is trusted;
5. `prepare`:
the driver's own `prepare` step,
the ZFS recipe's OpenZFS 2.4.4 build and its Rust and nextest install;
6. `source-snapshot` and `source-push` (outside arms):
the repository snapshot the container builds from and the guest unpacks.
(inside arms:
the snapshot,
the tarball and the push are one `source-push` step)
7. `container-build` (outside arms):
one `podman run` in this round's own scope,
in the shared image;
8. `build` (inside arms):
the driver's own build words,
started detached,
with the guest's own log;
9. `sampler-start`,
`sampler-stop` (inside arms):
`/proc/meminfo` every five seconds inside the machine,
for the peak;
10. `wait-for-build` (outside arms):
the wait for the container build the machine's preparation overlapped;
11. `artifacts-push`,
`place` (outside arms):
the two binaries pushed and unpacked at the crate path the driver bakes,
    `/opt/git-policy-cli-lock`;
12. `pool`:
the driver's own file-backed pool;
13. `arms`:
the driver's own arm words (inside) or the pushed test binary started directly (outside);
14. `pull`:
the arm's log pulled back,
which is what the driver's own marker checks read;
15. `clocks` (inside arms,
and outside for the arm's own clock):
the guest's `stat` times on the files its steps wrote;
16. `destroy`:
the driver's own `destroy` step,
by the machine's name.

## What was built for the outside arm, and why it is not on the branch

No helper for an outside build stands on `main` or on any branch,
so this round wrote its own,
kept them in its scratch folder,
and commits none of them.
They are the experiment of this round,
and a reader repeats an arm from the commands above and the words below.

- the image:
`docker.io/cachyos/cachyos-v4:latest`,
the newest CachyOS image the repository's own resolver picks for this host's CPU,
`x86-64-v4`),
plus `base-devel`,
`binutils`,
`file`,
`git`,
`jq`,
`zig` and `cargo-zigbuild` from the image's own packages,
plus the recipe's pinned Rust 1.100.0,
from the same `rustup-init` archive and the same sha256 the guest recipe uses,
which `package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts` names as `RUSTUP_INIT_SHA256`,
`RUSTUP_INIT_SHA256`).
Tag:
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`.
Image identifier:
`763fe5f7af9e`,
built 2026-11-30T01:43:38Z by another of the twenty-five rounds,
which this round found standing and used without building it again;
- the container:
`podman run --rm --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10`,
inside `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=11G`,
`CPUQuota=400%`,
`TasksMax=4096`,
`IOWeight=1` and `RuntimeMaxSec=2400`;
- the build:
the driver's own words with `cargo zigbuild` in place of `cargo build`,
aimed at the machine's glibc,
`--target x86_64-unknown-linux-gnu.2.39`,
at `--jobs 4`,
at the crate path `/opt/git-policy-cli-lock`;
- the two executables are taken from cargo's own JSON messages,
`--message-format=json`,
and not from a guessed path:
this crate's test target is written under `release/build/<package>/<hash>/out/`,
which a `release/deps/native_binary-*` guess does not find;
- the arm from the pushed binary:
the test binary,
at `/opt/git-policy-cli-lock/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/`,
started with libtest's own filter and `--nocapture`:
`native_binary zfs_managed_lock_guest --nocapture --test-threads=1`,
with the driver's four variables (`CLI_GIT_ZFS_LOCK_GUEST`,
`CLI_GIT_ZFS_SWEEP_POOL`,
`CLI_GIT_ZFS_SWEEP_SBIN`,
`CLI_GIT_ZFS_SWEEP_CHECKOUT`) and the driver's own fifteen `LOCK` marker checks afterwards.

## What the driver's arms start, and what stops a binary built outside

The driver's arm step is line 281:
`cargo nextest run ... --test native_binary --filterset "test(zfs_managed_lock_guest)"`.
That command compiles:
nextest asks cargo for the target's binary,
and cargo builds it from the sources at the crate path,
before nextest starts it.
So the arm as the driver stands cannot start a binary built outside.
What stops it is that word,
`cargo nextest run`,
and not a path:
nextest has no option to run an executable a caller names,
and cargo would put its own build at `target/release/`,
which is not the container's target directory,
`target/x86_64-unknown-linux-gnu/release/`,
and not a file the guest holds.
The route nextest does offer for prebuilt binaries is its archive (`--archive-file`,
`--extract-to`,
`--workspace-remap`,
`--target-dir-remap`),
and the round that priced it says an archive must be built by the same toolchain,
and that cargo's build options are refused beside it,
as `nextest-archive-shape-2026-11-29.txt` in this folder records;
this round did not run it.
So the outside arm this round measured starts the test binary directly,
as the proposal page's `gb-o7` and `gb-r1` did,
and the driver's own marker checks are kept by the same fifteen `grep --fixed-strings` lines on the pulled log,
which the driver's own arm script runs too (lines 288 to 303).

Two further differences a driver change would have to carry,
both visible in the driver's own file:

- the arm's log must hold `--nocapture`,
or the fifteen `LOCK` lines are not printed at all,
which is what the round `fm-o5` of 2026-11-29 showed when it passed one test and held none of them;
- the binary's path follows the target triple when the build aims at the machine's glibc,
so a driver that named `target/release/<binary>` would need that path changed.

## What each route would store for good, and give up

### `inside-standing`, which is today's route

Kept for good:
nothing new.
The driver's file,
its mise task,
its build words and `b3-8-flex` are what stand on `main`.

Given up:
the machine's two vCPUs idle through a build that runs at one job,
and its billed window carries the whole compile.
The job count is one because one `rustc` of this crate's tests reaches about 7.0 GiB of the machine's 7.75 GiB,
and the driver's own comment records that four jobs were killed,
at 7,701,208 kB of anonymous memory,
in a guest of this size.

### `outside-standing`

Kept for good:
an image in the account's podman store (3.6 GiB for this one);
a build script that names the crate path the driver bakes;
the driver's arm step changed,
because `cargo nextest run` compiles rather than starts a pushed binary;
two more steps,
a push of the artifacts and an unpack at the crate path;
and a coordinating mechanism for this machine's container builds,
because twenty-two rounds ask for them in the same hours.

Given up:
a round waits for one of two slot files before it rents anything,
and that wait is not bounded by anything a round controls;
the machine's window carries the wait for the build that outlasts the create and the preparation;
and the container's memory,
about 4 to 5 GiB at four jobs,
is taken from this machine while it runs.

### `inside-b3-16-flex`

Kept for good:
a size named in the round's command,
`MVM_OVH_FLAVOR=b3-16-flex`,
and a job count the driver's own build line does not have,
which says `--jobs 1`,
so a round needs a script of its own or a driver change before it can build at four.

Given up:
CA$0.179685 an hour against CA$0.097985,
and the extra cores buy nothing in the preparation,
whose OpenZFS build runs `make --jobs=4` on either size.

## What the tables hold, and what each file in this folder is

`steps.tsv`,
one line a step:
`arm`,
`run`,
`size`,
`jobs`,
`step`,
`start`,
`end`,
`seconds`,
`read-from`.
`start` and `end` are this host's clock with its offset,
`seconds` is their difference,
and `read-from` says whether the host clocked the step or the machine did.
A wait is one line however many times it asked:
the slot is asked for every twenty seconds and the room every two minutes,
and consecutive asks are joined.
A step the guest timed itself has a line of each.
The step `facts`,
and the `sampler-start`,
`sampler-stop` and `clocks` steps,
are this round's own and are not a driver's:
`facts` reads the release,
the kernel,
the CPU count and the memory;
the two sampler steps start and stop the `/proc/meminfo` sampler;
`clocks` reads the machine's own `stat` times.

`summary.tsv`,
one line an arm and run:
`arm`,
`run`,
`size`,
`jobs`,
`billed-seconds`,
`wall-seconds`,
`build-seconds`,
`build-peak-kib`,
`arms-passed`,
`billed-ratio-to-control`,
`wall-ratio-to-control`.
`billed-seconds` runs from the create being issued to the destroy returning,
which is that machine's window and not the provider's invoice;
`wall-seconds` runs from the first thing the arm waited for,
a wait for a slot included,
to its last result.
`build-peak-kib` is the machine's own `AnonPages` at its highest inside the build window,
and the container's own `memory.peak` for the outside arm,
which counts page cache as well;
the two are set beside each other as what each held,
not as one quantity.

The logs,
each named for what it holds:

- `guest-facts-<arm>-<run>.log.txt`:
what the machine answered about itself before its preparation was trusted;
- `machine-create-and-destroy-<arm>-<run>.log.txt`:
`mvm`'s own lines for the create and the destroy,
and the counts of the listing after the destroy.
The listing itself is not copied,
because it names every machine alive at that moment and most of them are another round's;
- `steps-host-<arm>-<run>.log.txt`:
the arm's raw marks,
from which its lines of `steps.tsv` are read;
- `host-load-before-<arm>-<run>.log.txt`:
this machine's load average and its available memory when the arm began;
- `guest-build-<arm>-<run>.log.txt`:
the machine's own crate build,
the tail of its log,
with the compiler's own `Finished` line;
- `build-window-samples-<arm>-<run>.log.txt`:
the machine's `/proc/meminfo` every five seconds through the build window,
which is where its peak is read from;
- `guest-clocks-<arm>-<run>.log.txt`:
the machine's own clock on the files its steps wrote;
- `container-build-<arm>-<run>.log.txt`:
the container's whole log,
its toolchain,
its compile,
its two artifacts with their sha256 and glibc floor,
its `memory.peak` and its `memory.events`;
- `arm-<arm>-<run>.log.txt`:
the arm's verdict lines,
the fifteen `LOCK` lines and the test binary's own summary;
- `guest-place-<arm>-<run>.log.txt`:
what the guest held at the crate path after the artifacts were unpacked.

The failed attempts are kept as evidence of what they cost,
and outside the two tables:
`steps.tsv` and `summary.tsv` hold measured arms only.
Their marks are in the round's scratch folder,
which expires;
what each one stopped at is named in this file's "What this round could not finish,
and what it cost" section.

One row of the image build's wait is the round's own and is not an arm:
`outside-standing` run `image`,
which holds the 1,560.5 s wait for a slot and the 0.98 s that found the image standing,
built by another round.

## The results

Every arm is two runs,
all six in the same hours of 2026-11-29T20:35-05:00 to 2026-11-30T03:18-05:00,
one machine alive at a time,
and every one of the six arms passed:
fifteen `LOCK` lines and no `SKIP` line,
read from the pulled log.
A figure is a ratio to the control run made nearest to it in time;
the seconds beside it are context.

### The control: `inside-standing` on `b3-8-flex` at one job

Its own two runs are the spread this round's figures are read against:

- run 1:
billed 1,895.2 s,
wall 1,864.6 s (`summary.tsv`);
- run 2:
billed 1,783.5 s,
wall 1,729.7 s;
- the two differ by 111.7 s,
which is 6.3 percent of the smaller,
so nothing below that is a difference this round can claim.

The steps of each run,
from `steps.tsv` (host clock):
create 76.8 and 71.7 s,
prepare 658.8 and 649.8 s,
the crate build 902.7 and 883.4 s,
the arm 26.3 and 21.9 s,
the pull 34.7 and 11.3 s,
the destroy 30.6 and 26.4 s.
The machine's own clock on the build file is 846.5 s in run 1 and 828.5 s in run 2,
and `cargo`'s own line reads `Finished ... in 14m 06s` and `13m 48s`.
The build's peak,
from the sampler inside the machine,
is `AnonPages` 2,663,376 KiB (2.54 GiB) and 2,650,228 KiB (2.53 GiB),
of a machine whose `MemTotal` is 7,937,936 kB (7.57 GiB).
The driver's own build step makes a 6 GiB swap file,
and the sampler shows `SwapFree` equal to `SwapTotal` at every sample of both builds,
so no swap was written to.

### `outside-standing` on `b3-8-flex`, the binaries built in a container here

- run 1:
billed 910.8 s,
which is 0.51 of its control (run 2 of the control,
1,783.5 s);
wall 1,239.0 s,
0.72;
- run 2:
billed 884.1 s,
0.50;
wall 1,691.7 s,
0.98;
- the billed ratio spans 0.50 to 0.51,
and the two billed windows differ by 26.7 s,
so the ratio is read as about a half and not as a trend;
- the wall ratio spans 0.72 to 0.98,
and its range is the wait for a container-build slot and nothing else:
380.2 s in run 1 and 860.4 s in run 2.
The billed windows are the same shape in both,
the wall clocks are not.

The container build itself:
242.8 s and 232.2 s whole,
`cargo`'s own `Finished ... in 3m 55s` and `3m 45s`,
and its own `memory.peak` 3,904,614,400 bytes (3.64 GiB) and 4,880,220,160 bytes (4.54 GiB),
with `oom_kill 0` in both.
The machine waited for the build 0.002 s and 0.003 s:
the create and the preparation outlasted it by 400 s and more,
so the outside route charges the rented machine nothing for the compile.
The two binaries are 32,770,344 bytes (wrapper) and about 18 MB (test binary),
floor `GLIBC_2.39`,
packed into 20.6 MB.

### `inside-b3-16-flex` at four jobs

- run 1:
billed 1,005.5 s,
0.56 of its control (the same control run);
wall 948.9 s,
0.55;
- run 2:
billed 961.9 s,
0.54;
wall 898.6 s,
0.52;
- the billed ratio spans 0.54 to 0.56 and the two windows differ by 43.6 s;
- the build:
341.9 s and 318.3 s by this host's clock,
301.5 s and 268.0 s by the machine's own,
`cargo`'s `Finished ... in 5m 01s` and `4m 28s`;
- the build's peak:
`AnonPages` 3,034,420 KiB (2.89 GiB) and 3,007,368 KiB (2.87 GiB) of a machine whose `MemTotal` is 15,989,964 kB,
which is 15.25 GiB,
so the job count was capped by the four vCPUs and not by memory,
as the proposal page's part "A larger size,
building inside at more jobs" found for the same build on the same size.

The preparation took 409.7 s and 364.0 s here against 658.8 and 649.8 s on two vCPUs,
which is the second thing the size buys:
the recipe's OpenZFS build runs `make --jobs=4` on either size,
and it is the number of cores that was short.

### What the three arms come to, as ranges

- billed window,
as a ratio to the control:
outside 0.50 to 0.51;
the bigger inside machine 0.54 to 0.56;
- wall clock,
as a ratio to the control:
outside 0.72 to 0.98;
the bigger inside machine 0.52 to 0.55;
- the control's own two runs:
1,895.2 s and 1,783.5 s of billed window.

So both routes that leave the one-job build on the named size take about half of the control's billed window,
and the difference between them is smaller than the spread the control's own two runs show:
no ordering is claimed here.
The proposal page put today's inside route at 29.3 to 32.3 minutes for this driver;
this round's two control runs read 31.6 and 29.7 minutes.

## The four facts of every machine

The size is quoted as the create's own line printed it,
with the region masked.
Every machine booted the same release and kernel,
and every one ran the same OpenZFS.

- `inside-standing` run 1 (`yf-i1`):
`Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
OpenZFS `2.4.4-1`,
`b3-8-flex (2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk)`,
its `MemTotal` 7,937,936 kB;
- `inside-standing` run 2 (`yf-i2`):
the same four,
`MemTotal` 7,937,936 kB;
- `outside-standing` run 1 (`yf-o1`):
the same four,
`MemTotal` 7,937,936 kB;
- `outside-standing` run 2 (`yf-o2`):
the same four,
`MemTotal` 7,937,936 kB;
- `inside-b3-16-flex` run 1 (`yf-l1`):
`Ubuntu 24.04.4 LTS`,
kernel `6.8.0-136-generic`,
OpenZFS `2.4.4-1`,
`b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory, which OVHcloud lists as 16 GiB, 50 GB of disk)`,
its `MemTotal` 15,989,964 kB,
processor `AMD EPYC-Milan Processor`;
- `inside-b3-16-flex` run 2 (`yf-l2`):
the same four,
`MemTotal` 15,989,964 kB.

Every one of the six machines is destroyed:
each run's `machine-create-and-destroy` log ends with the provider's own line,
that the machine is gone from the project's listing,
and with the counts of the listing after it,
which read no line beginning `yf-`.

## What this round could not finish, and what it cost

Eight attempts at the outside arm before one passed,
and one attempt at an inside run before one passed.
Their logs are in the round's scratch folder,
which expires;
what each stopped at is here,
because a reader of the outside route should know what its first day costs.

- a `create` step that exited 1 six seconds after its machine was ready,
with the round's own first arm's step log overwritten by the retry that followed it (2026-11-29T20:24-05:00).
The machine was destroyed by name at 20:29:01-05:00.
A second,
lone `create` of the same name then succeeded in 72 s,
and a third in 77 s,
so the failure was not the size,
the image or the name;
- the container build's `cargo zigbuild --version`,
which that tool does not take (2026-11-29T21:12-05:00,
9 s,
`error: unexpected argument '--version' found`);
- the artifacts tarball never packed,
because the test executable is written under `release/build/<package>/<hash>/out/` and not under `release/deps/`,
as the round guessed (2026-11-29T21:33-05:00).
The probe build that settled it is `probe-artifact-path`,
and it named both executables from cargo's own JSON messages;
- a step that wrote its own log over the log its step runner was writing,
so `cat` refused with `input file is output file` (2026-11-29T23:25-05:00);
- one hour of waiting for a container-build slot with none free (2026-11-29T22:23-05:00 to 23:23-05:00,
3,600 s),
which is the bound the round set itself;
- an unpack that looked for the tarball at `/root/artifacts.tar.gz` where a cloud push puts it,
at `/mnt/shared/artifacts.tar.gz` (2026-11-29T23:50-05:00);
- a provider 500 on the listing the create step reads first,
which said (`OVHcloud GET .../instance answered 500: Internal server error`,
2026-11-30T00:27-05:00),
which made no machine;
- a machine of each attempt destroyed by name within half a minute of the failure,
except the first,
whose destroy is recorded above.

What those attempts cost in machines:
four creates that ran no arm,
about 12,
15,
28 and 26 minutes of billed window,
and one create killed by nothing (the provider's 500 made no machine).
Every one is destroyed.

## The checks this round ran, and the search of its branch

Every check below was run once,
on this folder as it stands in the last commit.

**The tables read back**,
by a script of this round's own,
kept in its scratch folder:
`node check.ts <this folder> <runs folder>` answered

```text
steps.tsv: 91 lines read
summary.tsv: 6 lines read
inside-b3-16-flex-run-1: 15 of 15 markers, 0 SKIP lines, 1427 lines
inside-b3-16-flex-run-2: 15 of 15 markers, 0 SKIP lines, 1427 lines
inside-standing-run-1: 15 of 15 markers, 0 SKIP lines, 1427 lines
inside-standing-run-2: 15 of 15 markers, 0 SKIP lines, 1427 lines
outside-standing-run-1: 15 of 15 markers, 0 SKIP lines, 22 lines
outside-standing-run-2: 15 of 15 markers, 0 SKIP lines, 22 lines
every line has every column, every length is its two instants, and every arm log holds its markers
```

So every line of both tables has every column,
every `seconds` is its `end` less its `start`,
every arm and run in `summary.tsv` has its step lines,
and every measured arm's pulled log holds the fifteen markers with no `SKIP` line.

**This file,
by the repository's linter**:
`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint <this folder>/README.md`,
run from the worktree's root,
answered nothing:
no finding on any line.

**This file,
rendered**:
`pandoc --from=gfm --to=html5 <this folder>/README.md` exited 0 and wrote 249 block and inline elements,
with no literal `**` and no stray backtick in the output,
so every emphasis and code span this file writes is read as one.

**What the branch holds**:
`git status --short` showed nothing outside this folder,
and `git diff --name-only origin/main...HEAD` lists this folder's files and nothing else.

**The search for a billed run's traces**,
over the lines this branch adds,
the names of its files,
and its commit messages,
each class counted:

```sh
# this branch's added lines
git -C <worktree> diff origin/main...HEAD --unified=0 | rg '^\+' | wc --lines            # 2394 lines searched
# an IPv4 address outside the private and documentation ranges
git diff origin/main...HEAD --unified=0 | rg '^\+' \
  | rg -c -P '(?<![\d.])(?!10\.)(?!127\.)(?!192\.168\.)(?!172\.(?:1[6-9]|2\d|3[01])\.)(?!192\.0\.2\.)(?!198\.51\.100\.)(?!203\.0\.113\.)(?:\d{1,3}\.){3}\d{1,3}(?![\d.])'
# an IPv6 address, a UUID, a string of 32 hexadecimal digits, a host name with `.ovh` in it, `SHA256:`,
# SSH key material, and `ephemeral-` followed by eight hexadecimal digits
git diff origin/main...HEAD --unified=0 | rg '^\+' \
  | rg -c -P '(?:(?:[0-9a-fA-F]{1,4}:){2,}:[0-9a-fA-F]{0,4}|(?:[0-9a-fA-F]{1,4}:){3,7}[0-9a-fA-F]{1,4}|[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}|[0-9a-f]{32}|\.ovh|SHA256:|ssh-(rsa|ed25519)|ephemeral-[0-9a-f]{8})'
# the names of the files this branch adds, and its commit messages, with the same classes
git diff --name-only origin/main...HEAD | rg -c -P '<the same>'
git log --format=%B origin/main..HEAD | rg -c -P '<the same>'
```

The counts:
2,394 added lines searched,
no IPv4 address,
no IPv6 address,
no UUID,
no string of 32 hexadecimal digits,
no host name with `.ovh` in it,
no `SHA256:`,
no SSH key material and no `ephemeral-` name in any of them;
and none of those classes in a file name or in a commit message.

The search found three lines on its first pass,
and they were a file's own digest:
the `sha256sum` output of the two binaries the container built and of the test binary in the guest,
whose 64 hexadecimal digits hold a 32-digit run.
The mask this folder's copies are written with replaces each 64-digit digest with one phrase,
`<file digest, 64 hexadecimal digits>`,
and the search was made again and found nothing,
which the counts above state.
The digests themselves are not lost to a reader:
the page's own evidence states them as an eight-digit prefix,
and this folder's copies name the bytes and the floor of each binary without them.
