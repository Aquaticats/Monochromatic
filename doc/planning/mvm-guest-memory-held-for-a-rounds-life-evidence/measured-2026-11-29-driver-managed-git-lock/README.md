# What the `managed-git-lock` driver's round costs, its build inside, outside, and on a bigger machine

Unapproved and non-final.
An agent wrote this, the round it reports is one of twenty-five started together on 2026-11-29, and the owner decides.
It says what was run, what each figure rests on, what it could not measure, and what is left open.

## What this round measured

The round of the `managed-git-lock` driver (`package/git-policy/cli/e2e/managed-git-lock-guest.ts`) on OVHcloud,
three ways, two runs each, one machine alive at a time, in the order the brief names:

- `inside-standing`: the driver's own steps on `b3-8-flex` (2 vCPUs, 8000 MiB, 50 GB), its build inside the machine at
  one job, which is the route every driver runs today;
- `outside-standing`: the driver's test binaries built in a container on this machine while a `b3-8-flex` machine was
  created and prepared, pushed in, and the driver's arms started from the pushed binary;
- `inside-b3-16-flex`: the build inside a `b3-16-flex` machine (4 vCPUs, 16000 MiB, 50 GB) at four jobs.

The control is `inside-standing`.
Every other figure is stated as a ratio to the control run made nearest to it in time, with the range across the runs.

## The commit and the tree

Measured from this branch's tree at commit `1c3aaff6c6`, whose parent is `main`'s `a0c3186926`.
No driver, helper, `mvm` or package source is changed by this round: the only commits are this folder.

The driver changed after the tree the proposal page read.
The page's list resolves against `main` at `9e13d87bbd`, and
`git diff 9e13d87bbd..a0c3186926 -- package/git-policy/cli/e2e/managed-git-lock-guest.ts` is 422 changed lines,
because the driver was rewritten onto the shared `package/git-policy/cli/bin/mvm-guest-*.ts` helpers after the page was
written.
What the page states about this driver still holds and still has to be read off the file as it stands:

- the page: "the managed-lock driver: builds `--release --test native_binary` with `--jobs 1`,
  and its arm is `cargo nextest run` on that target";
- the file as it stands, line 255:
  `cargo build --release --test native_binary --locked --features test-only-switches --jobs 1`, so the page's words are
  right and leave out two flags the build carries: `--locked` and `--features test-only-switches`;
- the file as it stands, line 281: the arm is `cargo nextest run --release --locked --features test-only-switches
  --test native_binary --no-capture --status-level all --filterset "test(zfs_managed_lock_guest)"`, so the page's
  "`cargo nextest run` on that target" is right and leaves out the filterset, which is what makes the arm run one test;
- the job cap: the page's list says this driver's build words carry `--jobs 1`, and they do. The build is one job because
  one `rustc` of this crate's tests reaches about 7.0 GiB of a `b3-8-flex` machine's 7.75 GiB.

## The commands, as they were run

Every machine was made through the driver's own mise task, with the backend, the size and the region list in front, and
every `mvm` call of this round's own scripts went through the `mvm` package's task, which mise hands the five OVHcloud
names:

```sh
# package/git-policy/cli: one step of the driver, as every arm ran it
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=DE1,EU-SOUTH-MIL,EU-WEST-PAR,GRA11,RBX-A,SBG5,UK1,WAW1 \
  mise run //package/git-policy/cli:e2e:managed-git-lock -- <step> --name <machine> --log-dir <run folder>/logs

# package/mvm/cli: one file into, or one command in, the machine
mise run //package/mvm/cli:run -- --backend ovh push <machine> <file> /mnt/shared/<file>
mise run //package/mvm/cli:run -- --backend ovh exec <machine> -- sudo --non-interactive -- sh /mnt/shared/<file>
mise run //package/mvm/cli:run -- --backend ovh pull <machine> /mnt/shared/<file> <host file>
```

The region list leaves out the first region in the order a create tries, which is the only region whose quota holds the
8- and 16-vCPU sizes six rounds beside this one measure.
The machine a create's own line named is in each run's create log, masked as `<region>`.

The steps of one arm, as its own script ran them, each with this host's clock before and after:

1. `wait-for-slot` (outside arms only): the container-build slot, before anything is rented;
2. `image-build` (the first outside run only): the CachyOS image, built once and left standing;
3. `create`: the driver's own `create` step, retried only while OVHcloud refuses it for room;
4. `facts`: what the machine answers about itself, before its preparation is trusted;
5. `prepare`: the driver's own `prepare` step, the ZFS recipe's OpenZFS 2.4.4 build and its Rust and nextest install;
6. `source-snapshot` and `source-push` (outside arms): the repository snapshot the container builds from and the guest
   unpacks. (inside arms: the snapshot, the tarball and the push are one `source-push` step)
7. `container-build` (outside arms): one `podman run` in this round's own scope, in the shared image;
8. `build` (inside arms): the driver's own build words, started detached, with the guest's own log;
9. `sampler-start`, `sampler-stop` (inside arms): `/proc/meminfo` every five seconds inside the machine, for the peak;
10. `wait-for-build` (outside arms): the wait for the container build the machine's preparation overlapped;
11. `artifacts-push`, `place` (outside arms): the two binaries pushed and unpacked at the crate path the driver bakes,
    `/opt/git-policy-cli-lock`;
12. `pool`: the driver's own file-backed pool;
13. `arms`: the driver's own arm words (inside) or the pushed test binary started directly (outside);
14. `pull`: the arm's log pulled back, which is what the driver's own marker checks read;
15. `clocks` (inside arms, and outside for the arm's own clock): the guest's `stat` times on the files its steps wrote;
16. `destroy`: the driver's own `destroy` step, by the machine's name.

## What was built for the outside arm, and why it is not on the branch

No helper for an outside build stands on `main` or on any branch, so this round wrote its own, kept them in its scratch
folder, and commits none of them.
They are the experiment of this round, and a reader repeats an arm from the commands above and the words below.

- the image: `docker.io/cachyos/cachyos-v4:latest` (the newest CachyOS image the repository's own resolver picks for
  this host's CPU, `x86-64-v4`), plus `base-devel`, `binutils`, `file`, `git`, `jq`, `zig` and `cargo-zigbuild` from the
  image's own packages, plus the recipe's pinned Rust 1.100.0 from the same `rustup-init` archive and sha256 the guest
  recipe uses (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`, `RUSTUP_INIT_SHA256`).
  Tag: `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`.
  Image identifier: `763fe5f7af9e`, built 2026-11-30T01:43:38Z by another of the twenty-five rounds, which this round
  found standing and used without building it again;
- the container: `podman run --rm --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10`, inside
  `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=11G`, `CPUQuota=400%`, `TasksMax=4096`,
  `IOWeight=1` and `RuntimeMaxSec=2400`;
- the build: the driver's own words with `cargo zigbuild` in place of `cargo build`, aimed at the machine's glibc,
  `--target x86_64-unknown-linux-gnu.2.39`, at `--jobs 4`, at the crate path `/opt/git-policy-cli-lock`;
- the two executables are taken from cargo's own JSON messages, `--message-format=json`, and not from a guessed path:
  this crate's test target is written under `release/build/<package>/<hash>/out/`, which a `release/deps/native_binary-*`
  guess does not find;
- the arm from the pushed binary: the test binary at
  `/opt/git-policy-cli-lock/package/git-policy/cli/target/x86_64-unknown-linux-gnu/release/native_binary`,
  started with libtest's own filter and `--nocapture`:
  `native_binary zfs_managed_lock_guest --nocapture --test-threads=1`, with the driver's four variables
  (`CLI_GIT_ZFS_LOCK_GUEST`, `CLI_GIT_ZFS_SWEEP_POOL`, `CLI_GIT_ZFS_SWEEP_SBIN`, `CLI_GIT_ZFS_SWEEP_CHECKOUT`)
  and the driver's own fifteen `LOCK` marker checks afterwards.

## What the driver's arms start, and what stops a binary built outside

The driver's arm step is line 281: `cargo nextest run ... --test native_binary --filterset "test(zfs_managed_lock_guest)"`.
That command compiles: nextest asks cargo for the target's binary and cargo builds it from the sources at the crate path
before nextest starts it.
So the arm as the driver stands cannot start a binary built outside.
What stops it is that word, `cargo nextest run`, and not a path: nextest has no option to run an executable a caller
names, and cargo would put its own build at `target/release/`, which is neither the container's target directory
(`target/x86_64-unknown-linux-gnu/release/`) nor a file the guest holds.
The route nextest does offer for prebuilt binaries is its archive (`--archive-file`, `--extract-to`,
`--workspace-remap`, `--target-dir-remap`), and the round that priced it says an archive must be built by the same
toolchain and that cargo's build options are refused beside it
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/nextest-archive-shape-2026-11-29.txt`); this round did
not run it.
So the outside arm this round measured starts the test binary directly, as the proposal page's `gb-o7` and `gb-r1` did,
and the driver's own marker checks are kept by running the same fifteen `grep --fixed-strings` lines on the pulled log
that the driver's arm script runs (lines 288 to 303).

Two further differences a driver change would have to carry, both visible in the driver's own file:

- the arm's log must hold `--nocapture`, or the fifteen `LOCK` lines are not printed at all (the round `fm-o5` of
  2026-11-29 passed one test and held none of them);
- the binary's path follows the target triple when the build aims at the machine's glibc, so a driver that named
  `target/release/<binary>` would need that path changed.

## What each route would store for good, and give up

### `inside-standing`, which is today's route

Kept for good: nothing new.
The driver's file, its mise task, its build words and `b3-8-flex` are what stand on `main`.

Given up: the machine's two vCPUs idle through a build that runs at one job, and its billed window carries the whole
compile.
The job count is one because one `rustc` of this crate's tests reaches about 7.0 GiB of the machine's 7.75 GiB, and the
driver's own comment records that four jobs were killed at 7,701,208 kB of anonymous memory in a guest of this size.

### `outside-standing`

Kept for good: an image in the account's podman store (3.6 GiB for this one); a build script that names the crate path
the driver bakes; the driver's arm step changed, because `cargo nextest run` compiles rather than starts a pushed
binary; two more steps, a push of the artifacts and an unpack at the crate path; and a coordinating mechanism for this
machine's container builds, because twenty-two rounds ask for them in the same hours.

Given up: a round waits for one of two slot files before it rents anything, and that wait is not bounded by anything a
round controls; the machine's window carries the wait for the build that outlasts the create and the preparation; and
the container's memory, about 4 to 5 GiB at four jobs, is taken from this machine while it runs.

### `inside-b3-16-flex`

Kept for good: a size named in the round's command (`MVM_OVH_FLAVOR=b3-16-flex`) and a job count the driver's own build
line does not have (it says `--jobs 1`), so a round needs a script of its own or a driver change before it can build at
four.

Given up: CA$0.179685 an hour against CA$0.097985, and the extra cores buy nothing in the preparation, whose OpenZFS
build runs `make --jobs=4` on either size.

## What the tables hold, and what each file in this folder is

`steps.tsv`, one line a step:
`arm`, `run`, `size`, `jobs`, `step`, `start`, `end`, `seconds`, `read-from`.
`start` and `end` are this host's clock with its offset, `seconds` is their difference, and `read-from` says whether the
host clocked the step or the machine did.
A wait is one line however many times it asked: the slot is asked for every twenty seconds and the room every two
minutes, and consecutive asks are joined.
A step the guest timed itself has a line of each.
The step `facts`, and the `sampler-start`, `sampler-stop` and `clocks` steps, are this round's own and are not a
driver's: `facts` reads the release, the kernel, the CPU count and the memory; the two sampler steps start and stop the
`/proc/meminfo` sampler; `clocks` reads the machine's own `stat` times.

`summary.tsv`, one line an arm and run:
`arm`, `run`, `size`, `jobs`, `billed-seconds`, `wall-seconds`, `build-seconds`, `build-peak-kib`, `arms-passed`,
`billed-ratio-to-control`, `wall-ratio-to-control`.
`billed-seconds` runs from the create being issued to the destroy returning, which is that machine's window and not the
provider's invoice; `wall-seconds` runs from the first thing the arm waited for, a wait for a slot included, to its last
result.
`build-peak-kib` is the machine's own `AnonPages` at its highest inside the build window, and the container's own
`memory.peak` for the outside arm, which counts page cache as well; the two are set beside each other as what each held,
not as one quantity.

The logs, each named for what it holds:

- `guest-facts-<arm>-<run>.log.txt`: what the machine answered about itself before its preparation was trusted;
- `machine-create-and-destroy-<arm>-<run>.log.txt`: `mvm`'s own lines for the create and the destroy, and the counts of
  the listing after the destroy. The listing itself is not copied, because it names every machine alive at that moment
  and most of them are another round's;
- `steps-host-<arm>-<run>.log.txt`: the arm's raw marks, from which its lines of `steps.tsv` are read;
- `host-load-before-<arm>-<run>.log.txt`: this machine's load average and its available memory when the arm began;
- `guest-build-<arm>-<run>.log.txt`: the machine's own crate build, the tail of its log, with the compiler's own
  `Finished` line;
- `build-window-samples-<arm>-<run>.log.txt`: the machine's `/proc/meminfo` every five seconds through the build window,
  which is where its peak is read from;
- `guest-clocks-<arm>-<run>.log.txt`: the machine's own clock on the files its steps wrote;
- `container-build-<arm>-<run>.log.txt`: the container's whole log, its toolchain, its compile, its two artifacts with
  their sha256 and glibc floor, its `memory.peak` and its `memory.events`;
- `arm-<arm>-<run>.log.txt`: the arm's verdict lines, the fifteen `LOCK` lines and the test binary's own summary;
- `guest-place-<arm>-<run>.log.txt`: what the guest held at the crate path after the artifacts were unpacked.

The failed attempts are kept as evidence of what they cost, and outside the two tables:
`steps.tsv` and `summary.tsv` hold measured arms only.
Their marks are in the round's scratch folder, which expires; what each one stopped at is named in this file's
"What this round could not finish" section.

## The four facts of every machine

Filled in from each run's `guest-facts` and `guest-clocks` logs; the size is quoted as the create's own line printed it,
with the region masked.

(to be completed with the six runs)
