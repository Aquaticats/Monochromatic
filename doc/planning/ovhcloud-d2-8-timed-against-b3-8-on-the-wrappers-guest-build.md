# An OVHcloud shared-core size timed against a size with cores of its own, on the wrapper's guest build

This page is a measurement,
unapproved and non-final.
It is one day's measurement,
2026-11-28,
and one region's,
`BHS5`,
the only Canadian region the project holds.
It answers a question that
`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`
left to a run rather than to a person,
in its fifth decision,
"May the cheapest size be a Discovery one?":
what a guest round's own work costs in minutes on OVHcloud's cheapest shared-resource size,
against a size whose cores are its own.
The owner declares completion.
This page records what was run,
what was read,
and what each figure rests on,
and it names what it does not settle.

## The two sizes

Both sizes were made from the catalogue's `Ubuntu 24.04` image through the same guest driver,
with no release code and no driver code changed.

- `d2-8`,
  the Discovery family,
  which OVHcloud's own documentation calls "Entry-level instances with shared resources":
  4 vCPUs,
  8 GB of memory,
  50 GB of disk,
  whole CA$0.06392 an hour.
- `b3-8`,
  a general-purpose family whose vCPUs are the machine's own:
  2 vCPUs,
  8 GB of memory,
  50 GB of disk,
  whole CA$0.09799 an hour.

The pair differs in two things at once,
and a reader should hold both:
the cores are shared on `d2-8` and the machine's own on `b3-8`,
and `d2-8` publishes twice the vCPUs.
So this page measures the two sizes as OVHcloud sells them,
and it does not measure sharing alone:
a ratio it reports is the ratio of these two machines,
never the cost of sharing with the vCPU count held equal.
What keeps the build step a comparison of one core against one core is the driver's own build line,
which passes `--jobs 1`.

A guest round is told to name `b3-16` today,
4 vCPUs of its own and 16 GB for whole CA$0.19135 an hour,
which is 2.99 times the `d2-8` hour.

## What was timed

The workload is what a guest round pays for on one driver's own path,
from an empty machine to a finished arm,
and it is the lock driver's own path,
whose steps and bounds `package/git-policy/cli/e2e/README.md` lists
("Guest work that runs longer than the agent's safe length"):

1. the recipe's `create`,
   which makes the machine and the guest's `/mnt/shared`;
2. the recipe's `prepare`,
   which masks the image's unattended upgrades,
   installs the build packages,
   builds OpenZFS 2.4.4 against the guest's own kernel headers,
   loads the module,
   and installs Rust 1.100.0 and `cargo-nextest` 0.9.152;
3. the driver's own build of the crate's test binary,
   `cargo build --release --test native_binary --locked --features test-only-switches --jobs 1`,
   behind a 6 GiB swap file the driver adds;
4. the driver's arm,
   one `cargo nextest run` of the managed-lock guest test.

The driver's `run` step carries the last two together with the push of the checkout's snapshot and the making of the
guest's file-backed pool.
This page reports the step's whole wall time,
and inside it the two figures the guest's own programs print:
`cargo`'s `Finished ... in` line and `nextest`'s `Summary [ ... ]` line.

## How each round was made

Three rounds.
In each round one machine of each size was asked for at the same moment,
so whatever the provider's own load was at that hour fell on both,
and each machine was destroyed once its arm had ended.
Six machines in all,
two alive at a time.

Every step ran as its own `mise` task of this worktree,
with `MVM_BACKEND=ovh` and `MVM_OVH_FLAVOR` naming the arm's size.
That is how a driver takes its backend from the one place guest drivers read it
(`package/git-policy/cli/bin/mvm-guest-backend.ts`),
and it is what hands the five OVHcloud names to every `mvm` the recipe starts.
No key,
address,
machine identifier or project name is written on this page,
and none is written into the records beside it.

A step's wall time is this host's clock at the step's own start and end,
`date --iso-8601=seconds` for the two stamps and the millisecond clock around them.
The guest's own lines are the second reading of the same work.

## What was recorded from the guest

- `nproc`,
  `MemTotal`,
  the guest's `PRETTY_NAME` and the release its kernel answers,
  read after `prepare` and before the build;
- the processor's `steal` field of `/proc/stat`,
  read by a sampler inside the guest every 5 s across the whole `run` step,
  beside one `cpu` line read before the build and one after it;
- `MemAvailable` from `/proc/meminfo` in the same samples,
  whose lowest figure inside the build's window this page reports;
- the birth and modification times of the guest's own `/root/lock-build.log`,
  which are the build's window on the guest's clock,
  because `cargo` creates that file when it starts and its last write is the build's end;
- `cargo`'s own `Finished` line and `nextest`'s own `Summary` line;
- the `df` and `free` lines the driver's build step prints,
  which hold the guest's own memory total before and after its swap file.

The sampler is one `sh` loop that appends `date`'s answer,
the `cpu` line and four `/proc/meminfo` fields to a file under the guest's `/mnt/shared`,
once every 5 s.
It costs the guest three file reads and one `sleep` per interval,
and the identical script ran on both machines of every round.
It was started through `mvm exec` on the machine the driver had made,
never by a driver step,
because no driver records these facts:
no release code and no driver code was changed for this measurement.
That choice and its costs are under "What this page chose".

## The rounds

Each round's records are in the folder beside this page,
one file per arm per kind.
A file named `...-steps.txt` holds the step record of one arm in one round,
a file named `...-guest-lines.txt` holds the guest's own lines,
a file named `...-proc-stat-samples.txt` holds the sampler's whole series,
and a file named `...-step-failure.txt` holds the driver's own words where a step failed.

## Results

Every figure below is in the records beside this page.
The two hourly prices are the proposal's own,
from its section "The prices,
whole",
which this page checked against its own copies of those two figures,
and the two sizes' vCPU and memory numbers are the catalogue's,
as the driver's own create log printed them.

### The spread within one size, step by step

Seconds,
the three rounds in order,
each with its least,
its greatest and how many times the greatest is of the least.

- `create`:
  `d2-8` 104,
  94 and 126,
  least 94,
  greatest 126,
  1.35 times;
  `b3-8` 92,
  98 and 85,
  least 85,
  greatest 98,
  1.15 times.
- `prepare`:
  `d2-8` 739,
  1025 and 1160,
  least 739,
  greatest 1160,
  1.57 times;
  `b3-8` 661,
  641 and 761,
  least 641,
  greatest 761,
  1.19 times.
- `run`,
  the step that carries the build and the arm:
  `d2-8` 1885,
  2353 and 2357,
  least 1885,
  greatest 2357,
  1.25 times;
  `b3-8` 879,
  852 and 1038,
  least 852,
  greatest 1038,
  1.22 times.
  The last two shared-core values are the driver's own bound,
  not completions,
  for the reason under "The driver's own bound".
- `destroy`:
  `d2-8` 34,
  39 and 34,
  least 34,
  greatest 39,
  1.17 times;
  `b3-8` 27,
  36 and 32,
  least 27,
  greatest 36,
  1.31 times.
- The build's own reported time,
  from `cargo`'s line where its step finished and from the hand-started measurement where the bound stopped it:
  `d2-8` 1848,
  2499 and 2310,
  least 1848,
  greatest 2499,
  1.35 times;
  `b3-8` 843,
  823 and 1005,
  least 823,
  greatest 1005,
  1.22 times.
- The arm's own reported time:
  `d2-8` 0.792,
  1.108 and 1.113;
  `b3-8` 0.522,
  0.503 and 0.584.

So an hour can move one round of this workload on the shared-core size by a third,
and its preparation by more than half,
while the own-core size's own rounds move by a fifth at most.

### Each step's ratio of the shared-core size to the other, with its range

Two decimals,
which is what the records' own tenths of a second support.

- `create`:
  1.14,
  0.95 and 1.48,
  a range of 0.95 to 1.48 that crosses one,
  and as wide as either size's own spread,
  so this page shows no difference in making a machine.
- `prepare`:
  1.12,
  1.60 and 1.52,
  a range of 1.12 to 1.60.
  Every round put the shared-core machine's preparation behind,
  but the shared-core size's own spread is 1.57 times its least round,
  which is as large as that step's difference in its first round,
  so the preparation alone is not a difference this page shows beyond the host's own variation.
- `destroy`:
  1.24,
  1.10 and 1.07,
  a range of 1.07 to 1.24 inside both sizes' own spreads,
  so no difference shown.
- The build:
  2.19,
  3.04 and 2.30,
  a range of 2.19 to 3.04 times as long on the shared-core size.
  Both sizes' own spreads,
  1.35 and 1.22 times,
  are far smaller than this,
  so a difference is shown here in every round.
- The arm:
  1.52,
  2.20 and 1.91,
  a range of 1.52 to 2.20 on a step that lasts about a second.
  The figures are real and the step is nothing beside the build.
- `run`,
  which carries both:
  2.14,
  2.76 and 2.27,
  a range of 2.14 to 2.76,
  the last two shared-core values being its bound rather than a completion.

### What the guest itself shows about why

- Both sizes booted the same image and kernel,
  `Ubuntu 24.04.4 LTS` and `6.8.0-136-generic`,
  in all six machines.
- `nproc` reads 4 on `d2-8` and 2 on `b3-8`;
  `MemTotal` reads 7,751 and 7,752 MiB.
- The processor the guest reports differs in every round:
  `Intel Core Processor (Haswell,
  no TSX)` on `d2-8`,
  which is QEMU's own masked name for a virtual processor,
  and `AMD EPYC-Milan Processor` on `b3-8`,
  which names the host's own processor.
  So the shared-core size hides which physical processor runs it,
  and this page cannot say from the guest what that processor was.
- The build used one core all the way on both:
  1.12,
  1.15 and 1.18 cores of the guest's own processor time on `d2-8`,
  and 1.07,
  1.08 and 1.08 on `b3-8`,
  with no 5 s interval of the build's window below a fifth of a core.
  Nothing waited;
  the same work was done at a lower rate.
- The processor's own `steal` did not carry that cost:
  0.01,
  0.42 and 0.04 per cent of the guest's processor time on `d2-8`,
  and 0.01,
  0.02 and 0.01 on `b3-8`.
  A guest whose vCPU is not scheduled shows it in that field,
  and neither size's guest did.
- Memory was never the limit:
  the lowest `MemAvailable` inside the build's window was 4,332,
  4,348 and 4,364 MiB on `d2-8`,
  and 4,654,
  4,693 and 4,672 MiB on `b3-8`,
  and the driver's 6 GiB swap file stayed untouched on both.
- Both sizes compiled the same work:
  272 crates in the guest's own build log in rounds two and three,
  from the same pushed tree.

So on this workload the shared-resource size pays with a slower core under a vCPU that is running,
not with a guest that is starved of processor time and not with a guest short of memory.
What makes that core slower is not something these readings distinguish:
an older or slower physical processor,
a physical core whose other thread belongs to another customer,
and cache contention all fit the same numbers,
and the masked model name is exactly what keeps the guest from telling them apart.

### The driver's own bound stopped two of the three shared-core builds

The driver's build step bounds its guest at `CRATE_BUILD_TIMEOUT_MS`,
2,400 s,
less `GUEST_TIMEOUT_MARGIN_SECONDS`,
60 (`bin/mvm-guest-command-line.ts`),
so the guest's own `timeout` stops the build at 2,340 s.

- Round one's shared-core build finished inside that bound,
  at 1,848 s.
- Round two's did not:
  its step exited `mvm exec exited 124` at 2,353 s,
  the guest's build log's last line was `Compiling monochromatic-git-policy-cli`,
  and its last write was 825 s before the stop.
  The same build from the same tarball,
  restarted by hand in that guest with the driver's own cargo line,
  took 2,499 s.
- Round three's did not either:
  the same `124` at 2,357 s,
  the same last line,
  and a last write 882 s before the stop.
  The hand-started build took 2,310 s.

The arm ran in both of those guests after the hand-started build and passed,
with 15 `LOCK` lines and no `SKIP` line,
in 1.108 s and 1.113 s.
Both hand-started runs are recorded in the folder beside this page,
with the driver's own words in the step-failure record.

So the driver,
as it stands,
does not finish this workload on `d2-8` in an ordinary hour:
two of three shared-core builds met its bound,
and the build alone needs about 40 minutes there,
against 14 to 17 minutes on `b3-8`.
A round that placed a guest on a shared-core size would have to raise that bound or shorten the build.

### What a round costs

Minutes are the step records added up,
a round being `create`,
`prepare`,
`run` and `destroy`,
and each figure is those minutes over sixty times the whole-hour price.
Where the bound stopped a shared-core build,
the round carries the hand-started build and the step's own few seconds around it.

- `d2-8`:
  46.0 minutes,
  CA$0.0490,
  in round one;
  61.3 minutes,
  CA$0.0653,
  in round two;
  60.8 minutes,
  CA$0.0648,
  in round three.
  Median 60.8 minutes,
  CA$0.0648.
- `b3-8`:
  27.7 minutes,
  CA$0.0452,
  in round one;
  27.1 minutes,
  CA$0.0443,
  in round two;
  31.9 minutes,
  CA$0.0522,
  in round three.
  Median 27.7 minutes,
  CA$0.0452.

The same three rounds without the destruction,
which is what a guest round pays for its own work:
`d2-8` 44.9,
60.3 and 60.0 minutes,
CA$0.0478,
CA$0.0643 and CA$0.0639;
`b3-8` 26.6,
26.1 and 30.9 minutes,
CA$0.0434,
CA$0.0425 and CA$0.0504.

The two hours stand in the ratio 1.5331,
so the own-core size is the cheaper round whenever its minutes fall below 65.2 per cent of the other's.
They did,
in every round:
60.2,
44.2 and 52.5 per cent.
The money gap was 8.4,
47.4 and 24.1 per cent,
`d2-8` dearer every time.
Against the spread within one size,
`d2-8`'s own round cost moved 33 per cent across the three rounds and `b3-8`'s 18 per cent,
so round one's 8.4 per cent is smaller than either and is reported as no difference shown;
round two's 47.4 per cent is larger than both and shows the own-core size cheaper;
round three's 24.1 per cent is larger than the own-core size's spread and smaller than the shared-core size's.

What the money says,
then,
is one direction and no stable size:
the shared-core size was never the cheaper round,
and most of its 1.53 times cheaper hour it gave back in minutes,
so the two land within a few per cent to a quarter of each other,
by an amount an hour of the shared host's own load can account for.

## What this page chose, and what each choice costs

- The guest's own figures come from a sampler started through `mvm exec` on the driver's own machine,
  because no driver step records them and this round changes no driver code.
  Way not taken:
  a driver step that records them,
  which the brief's first line forbids.
  Cost:
  three file reads and one `sleep` every 5 s on each machine,
  identical on both arms,
  and a second command in the guest beside each step.
- Where the driver's bound stopped a shared-core build,
  the same build was restarted by hand in the same guest,
  from the same pushed tarball and with the driver's own cargo line,
  and the driver's own pool and arm commands then ran there.
  Way not taken:
  report those rounds as failures with no build figure.
  Cost:
  about 40 minutes of guest time in each of two rounds,
  and a build figure that is a hand-started measurement rather than a step's own completion.
- Round three's shared-core `create` refused its own folder command at the recipe's 120 s bound,
  and the recipe's own command was then run by hand on that machine and counted into the step.
  Way not taken:
  destroy the machine and create another.
  Cost:
  9.5 s,
  and a create figure that includes it;
  the way not taken would have spent another two minutes and thrown away a prepared machine.
- The two sizes the brief named were the only two timed.
  `b3-16`,
  the size rounds name today,
  was not:
  the page cannot say what a guest round costs there,
  and nothing here says whether its four own cores would shorten this build below `b3-8`'s.
- The prices are the proposal's,
  not read again from OVHcloud's page by this round.
  This run's own `mvm create` read 195 hourly prices in CAD from the catalogue and chose by them,
  which shows the catalogue answered but not what it answered.

## What this does not settle

- Whether a shared-resource size is the one a guest round should name.
  That is the proposal's fifth decision,
  and the coordinating session records it from this page.
- What a shared vCPU costs with the vCPU count held equal:
  no size whose only difference from `d2-8` is shared against own cores was timed.
- Any size but these two,
  and any image but `Ubuntu 24.04`.
- Any hour but these rounds' own,
  and any region but `BHS5`.
- Why the shared-core core is slower.
  No reading here tells a slower processor from a shared physical core from cache contention.
