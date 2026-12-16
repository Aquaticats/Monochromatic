# What the `doctor-zfs-route` driver's guest round costs with its build inside, outside, and on a bigger machine

Unapproved and non-final.
This folder is one measurement round's evidence,
written by an agent,
and no reviewer from another vendor has read it:
the brief and this report share one vendor.
The owner declares the work complete.
It ranks nothing and recommends nothing;
a round that ranks the routes from every round's figures runs after this one.

This is round `yc-` of the twenty-five that started together on 2026-11-29 to answer the owner's correction (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where a guest round's test binaries are built:
not answered,
and corrected"):
bigger machines are measured,
every driver is measured at once and not in turn,
and the ways are ranked again on those measurements with a wait counted as a cost.

## What was measured

One driver,
`package/git-policy/cli/e2e/doctor-zfs-route-guest.ts` at commit `a0c3186926` of this branch,
in three arms,
each run twice,
with one machine alive at a time,
in the order the brief names them:
`inside-standing`,
`outside-standing`,
`inside-b3-16-flex`,
and the three again.

- `inside-standing` is today's route and this round's control:
  the driver's own steps on a `b3-8-flex` machine,
  from the create to the destroy,
  with the crate built inside the guest by the driver's own `build` step,
  at the job count that step leaves to cargo.
- `outside-standing` is the same three targets built in a container on this machine while a `b3-8-flex` machine is created and prepared,
  then the source tree and the artifacts pushed in,
  and the driver's arms started from the pushed test binaries.
- `inside-b3-16-flex` is the crate built inside a `b3-16-flex` machine (4 vCPUs,
  16000 MiB,
  50 GB of disk) at four jobs,
  by a script of the round's own that runs the driver's own build words with the job count changed and nothing else.

A figure in `summary.tsv` is stated as a ratio to the control run nearest to it in time,
with the range across this round's own repeated runs;
a figure in seconds stands beside the ratio as context.
Nothing smaller than the spread between this round's own repeated runs is called a difference.

## The driver's build and arms, against the proposal's list

The proposal's part "How many builds,
and with what job count" lists the doctor route as building "the bins,
the test binary and a debug library test",
with arms "one `cargo nextest run` on the test binary and two `cargo test --lib` runs in the debug profile",
and as one of the four drivers that leave cargo's own job count to cargo.
At this tree that is what the driver does,
word for word.
Its `build` step runs:

```sh
# package/git-policy/cli/e2e/doctor-zfs-route-guest.ts, the build function
cargo build --release --locked --features test-only-switches --bins
cargo build --release --locked --features test-only-switches --test native_binary
cargo test --locked --features test-only-switches --lib --no-run
```

and its `arm` step runs:

```sh
# package/git-policy/cli/e2e/doctor-zfs-route-guest.ts, the arm function
/root/.cargo/bin/cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level all --filterset "test(zfs_doctor_route_guest)"
/root/.cargo/bin/cargo test --locked --lib --no-fail-fast -- --nocapture zfs_doctor_removal_lines_guest
/root/.cargo/bin/cargo test --locked --lib --no-fail-fast -- --nocapture zfs_doctor_clone_facts_guest
```

So the proposal's list and the file agree,
and one thing the list's single line hides is worth stating:
the debug library test is a third target,
and it is the heaviest of the three,
because the whole crate's `#[cfg(test)]` code is compiled without optimisation.

## What the driver's arms start, and whether a binary built outside can be started that way

All three arms start cargo,
not a test binary.
The lines that stop an outside-built binary from being started "the way the arm starts it" are the arm step's own,
quoted whole above:
each is a `cargo nextest run` or a `cargo test --lib`.
Cargo in the guest would rebuild from the source tree it was handed,
so a compiler would run there again and the container's artifacts would be wasted.
The route the proposal's design takes therefore needs the driver's arm step to change;
this round measures what that start does where it can.

The `outside-standing` arm starts the same libtest harness each of those cargo invocations runs,
by its own path,
with libtest's own words in place of nextest's filterset,
and the driver's own six variables,
its `PATH`,
`LD_LIBRARY_PATH` and `HOME` around it:

```sh
# inside the guest, from /mnt/shared/outside-arm.sh
<.../target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash>> \
  --nocapture zfs_doctor_route_guest_three_groups_and_each_finding
<.../target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/git_policy_cli-<hash>> \
  --nocapture zfs_doctor_removal_lines_guest
<.../target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/git_policy_cli-<hash>> \
  --nocapture zfs_doctor_clone_facts_guest
```

Three paths the arms read are fixed at compile time,
and they decide where the artifacts have to stand in the guest:

- `install_the_handlers` in `binary_zfs_doctor_route_guest_tests.rs` copies `{CARGO_MANIFEST_DIR}/target/release/monochromatic-git-policy-cli`,
  which is a `target/release` path and not the target-triple path a `--target` build writes;
- `env!("CARGO_BIN_EXE_monochromatic-git-policy-cli")` is the container's own target-triple path,
  which the same crate path makes identical in the guest;
- `env!("CARGO_MANIFEST_DIR")` is `/opt/git-policy-cli-doctor-route/package/git-policy/cli` in both places,
  which is why the container mounts the snapshot at the driver's own crate path and the guest unpacks at it.

So the round places the wrapper at both target paths,
one `cp` and no source change,
and the arm finds the one it reads.
What this start gives up is nextest's filterset language and `--status-level all`:
libtest takes a substring of the test name and prints its own per-test lines,
and the driver's marker checks read those the same way.

The two debug arms' harness is a third binary the driver's own build makes,
and it is not where the proposal's part says a test binary of this crate is written:
the release `native_binary` sits under `target/<triple>/release/build/<package>/<hash>/out/`,
and the library's unit-test harness sits under `target/<triple>/debug/build/<package>/<hash>/out/git_policy_cli-<hash>`,
and neither sits under `debug/deps/`.
That path is what a round that packs the artifacts has to look for.

## What the container builds, and the one word it cannot say

`cargo zigbuild` is `cargo build` under zig's linker,
and it takes `cargo build`'s words,
checked inside the image with `cargo zigbuild --help`:
it has no `--no-run`,
so the driver's third word,
`cargo test --locked --features test-only-switches --lib --no-run`,
has no zigbuild spelling at all.
The container builds that third target with

```sh
cargo zigbuild --locked --features test-only-switches --tests --jobs 4 --target x86_64-unknown-linux-gnu.2.39
```

the selection that builds every target with `test = true` set,
which is the library's unit-test harness plus the crate's two `[[test]]` targets in the debug profile.
So the container compiles `native_binary` twice,
once for release and once for the debug selection,
and the driver's own in-guest build never does.
That is a cost this arm carries and the inside arms do not,
and it is the reason the container build is not simply the in-guest build moved off the guest.

## The commands as they were run

Each was run from the round's worktree,
`/home/user/Monochromatic/.claude/worktrees/pi-guest-build-measurement-the-doctor-zfs-route-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
with `<dir>` standing for that run's own log folder under the round's scratch folder,
which is where the files of this folder were read from.
`<regions>` stands for the eight region names the create was allowed to use,
written in the order `mise run //package/mvm/cli:run -- --backend ovh update` printed them and without the first,
which is the only region whose quota holds the sizes six rounds beside this one measure.

`inside-standing`,
the driver's own steps,
one command each:

```sh
MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex MVM_OVH_REGIONS=<regions> \
  mise run //package/git-policy/cli:e2e:doctor-zfs-route -- create --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise run //package/git-policy/cli:e2e:doctor-zfs-route -- prepare --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise run //package/git-policy/cli:e2e:doctor-zfs-route -- build   --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise run //package/git-policy/cli:e2e:doctor-zfs-route -- arm     --name <guest> --log-dir <dir>
MVM_BACKEND=ovh mise run //package/git-policy/cli:e2e:doctor-zfs-route -- destroy --name <guest> --log-dir <dir>
```

`inside-b3-16-flex` is the same five commands with `MVM_OVH_FLAVOR=b3-16-flex`,
except that `build` is a detached guest script of the round's own that runs the driver's own three build words with `--jobs 4` added to each,
and one `date --iso-8601=seconds` line before and after each,
so the guest's own clock times them:

```sh
# inside the guest, from /mnt/shared/inside-build.sh
set -eu
if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile && chmod 600 /swapfile && mkswap --quiet /swapfile && swapon /swapfile; fi
if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi
rm --recursive --force /opt/git-policy-cli-doctor-route
mkdir --parents /opt/git-policy-cli-doctor-route
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-doctor-route
cd /opt/git-policy-cli-doctor-route/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
echo "bins-started $(date --iso-8601=seconds)"
cargo build --release --locked --features test-only-switches --bins --jobs 4 > /root/doctor-route-build.log 2>&1
echo "bins-ended $(date --iso-8601=seconds)"
cargo build --release --locked --features test-only-switches --test native_binary --jobs 4 >> /root/doctor-route-build.log 2>&1
echo "binary-ended $(date --iso-8601=seconds)"
cargo test --locked --features test-only-switches --lib --no-run --jobs 4 >> /root/doctor-route-build.log 2>&1
echo "build-ended $(date --iso-8601=seconds)"
```

`outside-standing`,
the container build,
held under one of the round's two slot files:

```sh
flock --exclusive --conflict-exit-code 200 <slot file> \
  systemd-run --user --scope --slice=agent-work.slice \
    --property MemoryMax=12G --property CPUQuota=500% --property TasksMax=4096 \
    --property IOWeight=1 --property RuntimeMaxSec=5400 --expand-environment=no -- \
    podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10 \
      --volume <the run's subject.tar.gz>:/srv/snapshot/subject.tar.gz:ro \
      --volume <the run's container output folder>:/srv/out:rw \
      --volume <the round's container build script>:/srv/container-build-doctor-route.sh:ro \
      --env ROUND_JOBS=4 \
      localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29 \
      sh /srv/container-build-doctor-route.sh
```

and then,
in the guest,
`/mnt/shared/outside-arm.sh`,
which unpacks the source tree and the artifacts at the driver's crate path,
copies the wrapper to `target/release/monochromatic-git-policy-cli`,
and runs the three harnesses as shown above.
The image was built once by this round,
before the first machine was made,
from this Containerfile:

```dockerfile
# the round's own image, under the tag the twenty-five rounds share
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest
FROM ${CACHYOS_IMAGE}
RUN sed --in-place '/^\[options\]/a DisableSandbox' /etc/pacman.conf
RUN pacman -Sy --noconfirm --needed base-devel binutils file jq zig cargo-zigbuild tar gzip curl \
 && pacman -Scc --noconfirm
ENV RUSTUP_INIT_SHA256=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
RUN curl --fail --location --retry 5 --max-time 900 \
      --output /root/rustup-init \
      https://static.rust-lang.org/rustup/archive/1.29.3/x86_64-unknown-linux-gnu/rustup-init \
 && printf '%s  %s\n' "$RUSTUP_INIT_SHA256" /root/rustup-init | sha256sum --check --strict - \
 && chmod +x /root/rustup-init \
 && RUSTUP_INIT_SKIP_PATH_CHECK=yes /root/rustup-init --yes --profile minimal --default-toolchain 1.100.0 \
 && rm --force /root/rustup-init
ENV PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
```

`pkg-config` is not in that list and nothing needed it.
`DisableSandbox` is written into `[options]`,
where pacman reads it,
because a rootless build cannot isolate the network and every sandboxed hook then refuses,
which is what the proposal's own CachyOS log shows.

## The job count the bigger size gives this driver

The proposal's rule ("A larger size,
building inside at more jobs") derives the count from the one-job build's own peak,
a reserve for the rest of the guest,
and the size's virtual CPUs.
This driver has no one-job build measured,
so the rule is applied to its own measured peak at the job count its step leaves to cargo,
which on two virtual CPUs is two jobs.

- The driver's peak,
  from the control run's own sampler,
  is `AnonPages` 6,245,760 kB,
  which is 5.96 GiB,
  or about 2.98 GiB for each of two compiling jobs.
- The reserve the proposal names is 2.0 GiB.
- The machine's `MemTotal` is 15,989,964 kB,
  which is 15.25 GiB.
- So 15.25 minus 2.0 GiB is 13.25 GiB of room,
  which holds four jobs at about 3.0 GiB each and not five,
  and the machine's four virtual CPUs cap it at four anyway.

So this arm builds at `--jobs 4`.
The control's own build swapped a little:
its swap file of 6 GiB stood at 6,291,452 kB and `SwapFree` fell to 6,243,292 kB,
so the two-job build on 7.57 GiB of memory needed about 48 MB of swap at its widest.
That is the measurement which says this driver's build is heavier than the lock driver's,
whose two-job peak the proposal records at 2.52 GiB.

## What was measured, arm by arm

Every line below is one run,
and each run's own files are in this folder.
The ratios are to the control run nearest to it in time,
and the control's own lines say 1.

The control,
`inside-standing`,
two runs:

- run `1`,
  machine `yc-is1`:
  a billed window of 2,066 s (34.4 minutes),
  the driver's build 977 s of it by this host's clock,
  the build's peak `AnonPages` 6,245,760 kB (5.96 GiB),
  and every marker line the driver's arms print was read.
  This is the control the first outside and bigger-size runs are compared with.
- run `2`,
  machine `yc-is2`:
  a billed window of 2,127 s (35.5 minutes),
  the driver's build 901 s,
  its peak 6,356,548 kB (6.06 GiB),
  and every marker line was read.
  This is the control the second outside and bigger-size runs are compared with.
  Its window also holds a create that failed and a retry:
  the first attempt made a machine whose pushed folder could not be made,
  the recipe destroyed what it had made,
  and the round waited 120 s before asking again,
  which is the `wait-for-room` line in `steps.tsv`.
  That wait was the round's own retry and not a provider refusal,
  and the round's script mistook a room line for another region in the log for its reason.

So the control's own spread is 61 s of billed window,
or 2.9 percent,
and 76 s of build,
or 8.4 percent.

`outside-standing`,
two runs that counted,
and three that did not:

- run `1d`,
  machine `yc-os1d`:
  a billed window of 1,861 s (31.0 minutes),
  which is 0.87 of the control nearest to it,
  its wall clock 1,988 s,
  which is 0.93,
  the container build 1,577 s and its own peak 8,648,652 KiB (8.25 GiB),
  and every marker line was read from the pushed binaries.
- run `2`,
  machine `yc-os2`:
  a billed window of 933 s (15.6 minutes),
  which is 0.44 of the control nearest to it,
  its wall clock 2,036 s,
  which is 0.96,
  the container build 503 s and its own peak 10,485,760 KiB (10.00 GiB),
  and every marker line was read.
  This run waited 1,101 s for one of the two slot files before it issued its create,
  and that wait is in its wall clock and not in its billed window.
  Its peak is exactly the container's own `--memory 10g`,
  so the four-job build wanted at least ten gibibytes and the bound,
  not the compiler,
  is what the figure names.

The two runs that counted spread 0.43 of the control in billed window,
from 0.44 to 0.87,
and that spread is this host's own load and not the route:
the build that took 1,577 s took 503 s on the same input when the machine was quiet.
Their wall clocks spread only 0.03 of the control,
from 0.93 to 0.96,
because the wait for a slot is in the wall clock and not in a machine's window.

The runs that did not count,
each kept because it names where a round stops:

- run `1`,
  machine `yc-os1`:
  the container build finished,
  and then failed at packing the artifacts,
  because the round's own script looked for the library harness under `debug/deps/` and this crate writes it under `debug/build/<package>/<hash>/out/`.
  Its billed window,
  1,335 s,
  is what a machine costs when a round stops after its preparation,
  and no arm ran.
- run `1b`,
  machine `yc-os1b`:
  the container build finished and the machine waited for it,
  and then the guest script failed at its first `tar`,
  because it read the source archive from `/root` while the push had put it in the shared folder.
  No arm ran,
  and the machine was destroyed by hand,
  which is why its billed window has no destroy step.
- run `1c`,
  machine `yc-os1c`:
  the arms ran and every marker line was read,
  and then the round's own wait for the arm's status line asked `mise` from a folder with no `mise` configuration,
  so it polled for sixteen minutes and the machine's window carries that stall.
  Its arm log is kept as the evidence that a pushed binary starts and passes,
  and its 1,850 s window is not a measurement of the route.

`inside-b3-16-flex`,
two runs:

- run `1`,
  machine `yc-ib1`:
  a billed window of 1,481 s (24.7 minutes),
  which is 0.70 of the control nearest to it,
  its wall clock 1,481 s,
  which is 0.70,
  the guest's build 512 s and its peak `AnonPages` 6,398,368 kB (6.10 GiB),
  and every marker line was read.
- run `2`,
  machine `yc-ib2`:
  a billed window of 1,625 s (27.1 minutes),
  which is 0.76 of the control nearest to it,
  its wall clock 1,625 s,
  which is 0.76,
  the guest's build 560 s and its peak `AnonPages` 6,369,716 kB (6.07 GiB),
  and every marker line was read.
  Its window also holds a create that failed and a retry,
  as the control's run 2 does.

So the bigger-size arm's own spread is 144 s of billed window,
9.7 percent,
and 48 s of build,
9.4 percent.

### What the steps were made of, on the two sizes and the two routes

The preparation,
which every route pays on the machine it rents:

- 664 s and 634 s on `b3-8-flex` in the control's two runs;
- 651 s,
  678 s and 820 s on `b3-8-flex` in the outside runs;
- 417 s on `b3-16-flex`,
  which is what the two extra virtual CPUs buy.

The driver's own build:

- 977 s and 901 s by this host's clock on two vCPUs at cargo's own job count;
- 512 s by the guest's own clock on four vCPUs at four jobs.

The arms themselves:

- 185 s and 193 s inside,
  because the driver's arm step runs three `cargo` invocations and each one checks its own target before it runs anything;
- 3 s outside,
  because the three harnesses are started by their own paths and cargo never runs;
- 163 s and 28 s of host clock around the outside arm's launch,
  which is what two pushes and one `mvm exec` cost.


## The container build

Five container builds of the same three targets from the same commit ran under this round's slots,
each in its own `podman run` at four jobs and `--memory 10g`,
and each in its own `systemd-run --user --scope` under `agent-work.slice`:

- run `1`'s:
  1,268 s,
  and it failed at packing,
  so it printed no peak;
- run `1b`'s:
  1,400 s,
  peak 7,607,520 KiB (7.26 GiB);
- run `1c`'s:
  815 s,
  peak 9,194,112 KiB (8.77 GiB);
- run `1d`'s:
  1,577 s,
  peak 8,648,652 KiB (8.25 GiB);
- run `2`'s:
  503 s,
  peak 10,485,760 KiB (10.00 GiB),
  which is the container's own bound.

The same input therefore took 503 s to 1,577 s on this machine,
a spread of 1,074 s,
or 3.1 times the shortest,
and no difference between two container builds smaller than that is a difference this round can call.

The image was built once,
before the first machine was made,
and its own build is the `image-build` line of `steps.tsv`:
1,630 s,
holding the CachyOS base image's pull check,
the package install,
the pinned Rust 1.100.0,
and the three `--help` lines that prove the toolchain.
`pkg-config` is not in the package list and nothing needed it.

The image the round then used is not the one its own build tagged:
`localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` named that round's image when the two rounds' builds raced,
and by the time this round's first outside arm ran,
another round's build had written the tag.
The round used the standing tag and read its tools before trusting it:
`CachyOS 20261122.0.629543`,
`ldd (GNU libc) 2.44`,
`zig 0.17.1`,
`cargo 1.100.0 (3acc79c0c 2026-11-05)`,
`rustc 1.100.0 (0ef1bc386 2026-11-09)`,
and `cargo-zigbuild` at `/usr/sbin/cargo-zigbuild`.
That is the same set of tools the round's own build installed,
byte for byte by version,
and the round left the image in place.

What each container build compiled,
from its own log:

- release bins,
  335 s,
  401 s and 10m 27s over the runs,
  the last one under this host's worst load;
- release `native_binary`,
  38 s to 98 s;
- the debug library test harness by `--tests`,
  the longest of the three,
  417 s to 724 s.

The three paths cargo reported,
and what a reader needs to place them in a guest:

- `.../target/x86_64-unknown-linux-gnu/release/monochromatic-git-policy-cli`
- `.../target/x86_64-unknown-linux-gnu/release/build/monochromatic-git-policy-cli/<hash>/out/native_binary-<hash>`
- `.../target/x86_64-unknown-linux-gnu/debug/build/monochromatic-git-policy-cli/<hash>/out/git_policy_cli-<hash>`

and every one of them bakes the driver's own crate path,
which is why the container mounts the snapshot at `/opt/git-policy-cli-doctor-route`.


## What this host's load and available memory were

This machine holds 32 processors and 61.7 GiB of memory.
The round's own cgroup saw four processors,
which is what `nproc` answers inside its scope.

The readings the round took beside its builds,
each this host's own `/proc/loadavg` and `/proc/meminfo`:

- 2026-11-29T20:03:50-05:00,
  before the image build:
  load average 89.82,
  102.25,
  72.43,
  and `MemAvailable` 12,247,604 kB;
- 2026-11-29T20:45Z-05:00,
  while the image build ran:
  load average 71.33,
  80.11,
  94.57,
  and `MemAvailable` 12,798,660 kB;
- 2026-11-29T23:30:12-05:00,
  between the control's two runs:
  load average 28.04,
  35.72,
  62.33,
  and `MemAvailable` 21,553,360 kB;
- 2026-11-30T00:19:55-05:00,
  while the second outside run waited for a slot:
  load average 12.23,
  18.28,
  20.78,
  and `MemAvailable` 26,874,684 kB;
- 2026-11-30T00:27:54-05:00,
  when the second outside run's own `host-load` step ran:
  load average 8.98,
  11.22,
  16.14,
  and `MemAvailable` 18,673,928 kB.

Only the last two arms' runs have a `host-load` line of their own,
because the round added that step after it noticed it had not recorded one for the first four,
and that is a gap in this folder rather than a figure.
What the readings beside the container builds say is enough to order them:
the 1,577 s build ran while the load average was between 28 and 90,
and the 503 s build ran at a load average of 9.
The two-slot discipline and the four-job cap are the coordinating session's picks and not a measurement of this machine;
what this round measured is that both bounds held,
that no container build was killed,
and that one of them peaked exactly at its memory bound.


## What each route stores for good, and what it gives up

No recommendation:
this is what a reader needs to weigh the three,
stated as the driver would run it every day.

### `inside-standing`

Stores nothing new.
It is the driver's own steps,
its own build words,
and the size a guest round already names,
`b3-8-flex`.
Gives up the ten to sixteen minutes the build costs on the rented machine's two virtual CPUs,
and holds one of a region's places for that whole time.
It keeps the guest's own toolchain,
which the recipe's preparation installs whatever the route,
so nothing about the preparation changes.

### `outside-standing`

Stores:

- the image `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` in this account's `podman` store,
  which is the CachyOS base,
  its packages,
  and the pinned Rust 1.100.0 with `cargo-zigbuild`;
- a helper the driver's `build` step calls,
  and a change to the driver's `arm` step,
  because all three arms start cargo today and a pushed binary cannot be started by them;
- one artifacts tarball per build,
  if a second arm of the same run is to reuse it;
- a slot discipline on this machine,
  since a container build that runs beside twenty-one others is what the night of 2026-11-27's `oom-kill` began with.

Gives up:

- the driver's arm words as they stand,
  so libtest's words replace nextest's filterset and status levels,
  and the arms' own logs change shape;
- the guarantee that the container build is hidden behind the create and the preparation.
  For this driver it is not:
  the container build outlasts the create and the preparation together,
  so the machine waits,
  and that wait is in its billed window;
- one compile of `native_binary` in the debug profile that the driver's own build never does,
  because `cargo zigbuild` has no `--no-run`;
- this machine's four processors and ten gigabytes for the length of the build,
  under a slot,
  so a round's build waits when another round holds both.

### `inside-b3-16-flex`

Stores:

- the size each round's command names,
  `b3-16-flex`;
- the job count in the build step,
  which the driver's own file does not carry,
  so either the driver gains the word or the round's own script keeps it.

Gives up:

- two of a region's small places per machine:
  a `b3-16-flex` machine is 16000 MiB of a 25000 MB region quota,
  so one such machine and one `b3-8-flex` is what a region holds where three `b3-8-flex` do;
- about 1.8 times the money an hour,
  which no figure in this round weighs;
- the guarantee that a round fits the size guest rounds name;
- and,
  where the quota is full,
  rounds a minute,
  which this round did not measure.

## What was not measured, and why

- The driver's build at one job.
  The proposal's job-count rule is written for a one-job build's peak,
  and this driver's build step leaves the count to cargo,
  so the round applied the rule to the two-job peak its own control measured.
  One job would be slower and lighter,
  and no arm of this round ran it.
- Whether a pushed `target` folder would let the driver's own arm words run unchanged.
  The proposal lists it as an option and says nothing showed cargo judges such a folder fresh in a guest,
  and this round did not try it either:
  every outside arm starts the harness directly instead.
- A container build on the `b3-8-flex` machine's own pair of processors,
  which the proposal measured once at 754 s in its Ubuntu image.
  This round's container builds all ran here.
- The one-build-for-every-driver route.
  That is round `yz-`'s measurement,
  and this round's container build is the doctor driver's three targets only.
- Keeping a prepared machine between rounds,
  and starting one from a kept snapshot.
  The proposal records that no `mvm` command can boot a kept snapshot today,
  and no arm of this round tried.
- The money.
  Every figure here is minutes and seconds;
  the prices the proposal quotes for these two sizes are not multiplied by anything in this round.
- The preparation's own cost without the Rust toolchain.
  The recipe installs Rust and `cargo-nextest` inside every guest whatever the route,
  and the outside route does not need them for the arms,
  but removing them is a change to the ZFS binding's recipe,
  which no arm here made.
- Windows and macOS,
  and any GPU size:
  the round named only `b3-8-flex` and `b3-16-flex`,
  and the owner's words refuse a GPU size.


## The search of this branch for a billed run's traces

The search is one script of the round's own,
run from this worktree,
over the three surfaces the brief names:
the added lines of `git diff origin/main...HEAD`,
the names of the files the branch adds,
and the messages of `git log origin/main..HEAD`.
It is `node search-branch.ts <a file the round did not mask>`,
and the file it is given is its own positive control,
so that a count of zero means the branch is clean and not that the search cannot see.

```sh
# in the round's scratch folder
node search-branch.ts logs/outside-standing-run1d/mvm-create.log
```

The counts on this branch,
at commit `075131ce7b` plus the files of the last three runs:

- the added lines:
  ipv4-outside-private-and-documentation 0,
  ipv6 0,
  uuid 0,
  hex32 0,
  host-name-with-dot-ovh 0,
  sha256-label 0,
  ssh-key-material 0,
  ephemeral-eight-hex 0;
- the names of the files the branch adds:
  the same eight counts,
  all 0;
- the messages of its commits:
  the same eight counts,
  all 0;
- the positive control,
  the round's own unmasked create log:
  ipv4-outside-private-and-documentation 2,
  and the other seven 0.

Every log in this folder was masked on the way in,
and the masker counted what it replaced:
the create and destroy logs are where an address and a machine identifier stood,
and the arm logs are where a fixture's own identifier stood.


## Each file in this folder

One file per reading,
each named for the guest it belongs to and what it holds,
and each copied through a masker that replaces a public address,
a provider identifier,
a provider host name,
key material,
and the region name a machine stood in.

- `steps.tsv` is the round's step table:
  one line a step,
  with this host's clock before and after it,
  the length as their difference,
  and whether the time was read from this host's clock or from a guest's own log.
  A step this round named itself,
  and what it is:
  `guest-facts` reads the machine's release,
  kernel,
  vCPU count and `MemTotal` after its create;
  `openzfs-version` reads the OpenZFS the preparation installed;
  `sampler-push`,
  `sampler-start`,
  `sampler-stop` and `sampler-pull` start and stop the guest's own `/proc/meminfo` sampler and bring its log back;
  `source-snapshot` packs this worktree the way the driver's build step packs it;
  `build-script-push` and `build-pull` push the bigger-size arm's build script and bring its log back;
  `arm-script-push` pushes the outside arm's script;
  `host-load` writes this host's load average and available memory into the run's folder;
  `container-build` is the container's own run,
  and `image-build` the image's one build;
  `list` counts the project's machines without printing one of their names.
- `summary.tsv` is one line an arm and run:
  the billed window,
  the round's own wall clock,
  the build's seconds and peak,
  whether every marker line the driver's arms print was read,
  and the two ratios to the control run nearest to it in time.
- `<guest>-steps.txt` is that run's own lines of `steps.tsv`.
- `<guest>-mvm-create.log.txt` and `<guest>-mvm-destroy.log.txt` are `mvm`'s own lines for the machine's create and its destroy,
  which is where its billed window is read from,
  masked.
- `<guest>-list-before-create.log.txt`,
  `<guest>-list-after-destroy.log.txt` and `<guest>-list-count.txt` are the listing before the create and after the destroy,
  and the two counts the round printed instead of the listing itself.
- `<guest>-guest-facts.log.txt` is what the machine answered about itself.
- `<guest>-guest-kernel-release.log.txt`,
  `<guest>-guest-prepare.log.txt` and `<guest>-guest-toolchain.log.txt` are the kernel the recipe checked,
  the package installation,
  and the Rust and `cargo-nextest` install.
- `<guest>-guest-build.log.txt` is the recipe's own build log,
  which names the OpenZFS it built.
- `<guest>-guest-crate-build.log.txt` and `<guest>-guest-arm.log.txt` are the inside arms' crate build and the driver's own arm step,
  as the driver pulled them back.
- `<guest>-guest-memory.log.txt` is the guest's own `/proc/meminfo` every five seconds for its life,
  with `AnonPages`,
  `MemAvailable`,
  `SwapFree`,
  `SwapTotal`,
  `Committed_AS`,
  `MemTotal` and the number of compiler processes it was running.
- `<guest>-inside-build.log.txt` is the bigger-size arm's build,
  with the guest's own clock around each of the driver's three words.
- `<guest>-outside-arm.log.txt` is the outside arm's whole log:
  the two unpacks,
  the three harnesses,
  their mark lines and their `test result` lines.
- `<guest>-container-build.log.txt` is the container's own run,
  with each target's `build-started` and `build-ended`,
  the executables cargo reported,
  and the container's own `memory.peak`.
- `<guest>-container-peak.txt` is that peak on its own,
  in bytes and in KiB.
- `<guest>-container-executables.txt` is the three paths cargo reported.
- `<guest>-container-release-bins.log.txt`,
  `<guest>-container-release-native-binary.log.txt` and `<guest>-container-debug-library-test.log.txt` are each cargo invocation's own compiler output.
- `<guest>-host-load-before.txt` is this host's load average and available memory when the arm started.
- `<guest>-missing-markers.txt` is the line the round's own check printed:
  `missing markers: none` where every marker line was read.
