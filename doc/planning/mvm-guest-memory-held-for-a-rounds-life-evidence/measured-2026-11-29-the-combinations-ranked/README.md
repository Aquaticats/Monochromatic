# The combinations the twenty-five rounds' figures rank

Unapproved and non-final.
An agent of this project read the twenty-five measurement rounds' committed folders and wrote this page;
the owner declares the work complete.
It ranks the ways the measured parts make of getting all eighteen drivers' results from one commit,
by the owner's rule alone,
which is the fewest total minutes;
it recommends nothing as decided,
because the question the figures answer has not been put to the owner again.

Nothing here was measured end to end.
Every line of `combinations.tsv` is computed from parts that a round measured,
and each part is named with its round,
its arm and its run.
The runs' own windows,
builds and waits are in the folders this page read,
which stand beside this one.

## What was read

Twenty-five branches were named by the batch file,
`/home/user/temp/agent/pi-runs/batch-of-2026-11-29-twenty-five-rounds-that-measure-guest-builds.json`,
which names each round and its branch.
Each was fetched from `origin` with `git fetch origin <branch>`,
and its folder under this evidence directory was read with `git show origin/<branch>:<path>`:
its `README.md`,
its `steps.tsv` and its `summary.tsv`.
Two rounds' folders were not on `origin` when this round began,
and reached `main` while it ran;
those two were read from the tree `origin/main` holds,
at the commit that last wrote each folder.

Every table was read back by a script of this round's own,
which checked each line against its header and each `seconds` against its own `end` less its `start`;
it found 0 findings over 21 folders.

The commits the figures belong to,
as each tree stood when this round read it:

- the cancel-and-settle-commands driver:
  `c584e90e1f`,
  folder `measured-2026-11-29-driver-cancel-and-settle-commands`;
- the deferred-origin-check driver:
  `b7e9e6a461`,
  folder `measured-2026-11-29-driver-deferred-origin-check`;
- the doctor-zfs-route driver:
  `0e447f179a`,
  folder `measured-2026-11-29-driver-doctor-zfs-route`;
- the forced-act driver:
  `a119fe8f4a`,
  folder `measured-2026-11-29-driver-forced-act`;
- the lost-event-triggers driver:
  `dcadd6e6b4`,
  folder `measured-2026-11-29-driver-lost-event-triggers`;
- the managed-git-lock driver:
  `c6d521344a`,
  folder `measured-2026-11-29-driver-managed-git-lock`;
- the mount-git-worktree-clone-datasets driver:
  `fb3fcfc0d1`,
  folder `measured-2026-11-29-driver-mount-git-worktree-clone-datasets`;
- the removal-force driver:
  `5911128b66`,
  folder `measured-2026-11-29-driver-removal-force`;
- the removal-lineage-proof driver:
  `5a1318a22e`,
  folder `measured-2026-11-29-driver-removal-lineage-proof`;
- the sanoid-coverage driver:
  `b55705df02`,
  folder `measured-2026-11-29-driver-sanoid-coverage`;
- the settling-command driver,
  read from `main`'s tree at `a072ec2db4`,
  folder `measured-2026-11-29-driver-settling-command`;
- the shutdown-unmount driver:
  `c057aeab74`,
  folder `measured-2026-11-29-driver-shutdown-unmount`;
- the slot-state-and-move-refusal driver:
  `8a190d5c23`,
  folder `measured-2026-11-29-driver-slot-state-and-move-refusal`;
- the start-probe driver:
  `87addd2c08`,
  folder `measured-2026-11-29-driver-start-probe`;
- the zfs-step-19 driver,
  read from `main`'s tree at `636d9f5ec5`,
  folder `measured-2026-11-29-driver-zfs-step-19`;
- the zfs-step-21 driver:
  `688cdeb8e6`,
  folder `measured-2026-11-29-driver-zfs-step-21`;
- the zfs-step-22-measurements driver:
  `daa6e9ebfd`,
  folder `measured-2026-11-29-driver-zfs-step-22-measurements`;
- the managed-git-lock driver on `c3-8-flex`:
  `3e12d779a9`,
  folder `measured-2026-11-29-managed-git-lock-driver-on-c3-8-flex`;
- the same driver on `c3-16-flex`:
  `1707e9bee2`,
  folder `measured-2026-11-29-managed-git-lock-driver-on-c3-16-flex`;
- the same driver on `c3-32-flex`:
  `d1634d4a2c`,
  folder `measured-2026-11-29-managed-git-lock-driver-on-c3-32-flex`;
- one rented build machine that builds every driver's test binaries once:
  `ed725d8472`,
  folder `measured-2026-11-29-one-rented-build-machine`.

Each round ran three arms,
two runs of each where a second could be made,
one machine alive at a time:
`inside-standing`,
the driver's own build inside a `b3-8-flex` machine;
`outside-standing`,
the same targets built in a container on this machine while a `b3-8-flex` machine is created and prepared;
and `inside-b3-16-flex`,
the same in-guest build on the next flexible size up.
Each round names its own spread,
and this page calls no difference smaller than a round's own spread.

## What could not be used

Four of the twenty-five branches are not on `origin`,
and no folder of theirs reached `main` while this round ran:

- the propagation-step driver's round;
- the forced act's round on `c3-16-flex`;
- the forced act's round on `b3-32-flex`;
- the forced act's round on `c3-32-flex`.

That leaves one driver of the eighteen with no reading of any kind,
the propagation-step driver,
and it leaves the heavy end of the bigger sizes unmeasured:
the lock driver is the lightest build,
the forced act the heaviest,
and only the light one has a size round.

One folder holds a `README.md` and no tables:
the shutdown-unmount driver's round.
Its page states six machines and six arms in prose,
with one billed window of 2,478 s for its control,
and it says the run ended after those first readings.
No line of any table of its is in this page's arithmetic,
and where its chain is needed it is that 2,478 s of its `README.md`,
marked as a figure from prose and not from a table.

One table holds a blank line between two runs' steps.
A blank line carries no row,
so nothing is lost,
and it is the only place in the 21 folders where a line is not a line of its table.

Runs that a round's own reason left out of the arithmetic,
each quoted from that round:

- the lost-event driver's `inside-standing` run 1,
  whose build stopped at the driver's own `find` and took 0 s;
- the doctor driver's `outside-standing` runs 1,
  1b and 1c,
  where the first two never reached an arm and the third's window carries a sixteen-minute poll of the round's own;
- the zfs-step-19 driver's `inside-standing` run 1,
  whose 3,807 s window the round's own page asks a reader not to take,
  because two faults of the round's own are the whole of the gap to its second run;
- the zfs-step-21 driver's two `outside-standing` attempts,
  which never completed an arm,
  leaving that driver with no outside reading at all;
- every run whose billed window is 0 s and every run whose build is 0 s,
  which is the same rule stated once.

Two rounds' arms never passed,
and their windows are the cost of a route and not a passing arm's figure:
the forced act's arm fails at its eleventh phase on this project's guests,
and the zfs-step-22 driver refuses on this backend at every step,
and the zfs-step-19 driver's own steps stop where its page says.
Their windows are used,
each marked where it is used,
because what this page ranks is the minutes a round costs and not a verdict.

No file read here holds an address,
a provider's identifier,
a project or account name,
a key or a key's name,
or the label of a machine that is alive.
Each round's page names the mask its logs passed through,
and the values are not in the kept text;
this page copies none of them and names no machine label of its own.

## How a combination's minutes are counted

One figure a combination,
the minutes from the commit to the last driver's result.
It is the longest chain of steps and waits,
never a sum over drivers:

- a driver's chain is the wait it took before its machine plus that machine's own billed window,
  both read from the round's `steps.tsv` and `summary.tsv`;
- the two waits a chain can hold are the wait for a region's room,
  which only a bigger-size arm recorded,
  and the wait for one of the two container-build slot files on this machine,
  which only an outside arm recorded;
- the wait for a build is inside the billed window already where it happened at all,
  and every round measured it at 0 to 1 s for its own target set,
  because the create and the preparation outlast the container build.
  The two exceptions are the doctor driver's first counted outside run and the forced act's,
  whose builds outlasted their preparation and are the reason those two rounds record a build wait at all;
- the drivers that want a machine at once are dispatched onto the places the provider's quota holds,
  the longest chain first,
  which is the best case for the last result;
  the dispatch is also run the other way round,
  shortest first,
  and both ends are in the range a line states.

The places are the counts the three size rounds computed from the provider's own reading,
and they are the same numbers in this page:

- `b3-8-flex`,
  2 vCPUs and 8000 MiB:
  29 places,
  five in the first region and three in each of the other eight;
- `b3-16-flex`,
  4 vCPUs and 16000 MiB:
  10 places,
  two and one;
- `c3-8-flex`,
  4 vCPUs and 8000 MiB:
  13 places,
  five and one,
  because a 6-core region holds one 4-vCPU machine where it holds three 2-vCPU ones;
- `c3-16-flex`,
  8 vCPUs and 16000 MiB:
  2 places,
  both in the first region,
  because no other region's 6 cores hold 8 vCPUs;
- `c3-32-flex`,
  16 vCPUs and 32000 MiB:
  1 place,
  in the first region,
  because 44000 MB hold one of 32000 and no other region's cores hold 16.

A driver a route was not measured for is carried at the longest chain that route measured,
and each line names the drivers it carries.
That is a bound and not a reading:
it assumes the unmeasured driver is no faster and no slower than the slowest one measured,
and it is the reason several lines below hold one figure for eighteen drivers,
and a smaller one for the drivers with a reading.

## The parts, as the rounds measured them

Every figure here is one round's own,
and `combinations.tsv` names the round,
the arm and the run each line rests on.
The chains are seconds of the round's own clock,
and the page quotes them as the rounds do.

Today's route,
`inside-standing` on `b3-8-flex`,
was measured for sixteen drivers,
and its chains run 23.0 to 57.4 minutes:

- the mount-git-worktree driver:
  3,445.3 s and 3,243.8 s,
  the longest of any control;
- the zfs-step-21 driver:
  3,301 s,
  one run;
- the zfs-step-22 driver:
  3,156 s and 2,655 s,
  its arms not run;
- the cancel-and-settle driver:
  2,626.5 s and 3,193.9 s;
- the settling-command driver:
  3,060 s and 2,633 s;
- the zfs-step-19 driver:
  2,746 s,
  after the run its own page sets aside;
- the removal-lineage driver:
  2,441 s and 2,560 s;
- the lost-event driver:
  2,525 s,
  2,541 s and 2,575 s,
  its arms not passing;
- the forced act:
  2,740 s,
  2,421 s and 2,353 s,
  its arms not passing;
- the deferred-origin driver:
  2,289.7 s and 2,061.5 s;
- the doctor driver:
  2,066 s and 2,127 s;
- the removal-force driver:
  1,947 s and 1,860 s;
- the start-probe driver:
  1,927 s and 1,894 s;
- the managed-git-lock driver:
  1,895.2 s and 1,783.5 s;
- the sanoid driver:
  1,673 s and 1,471 s;
- the slot-state driver:
  1,382 s and 1,430 s.

The outside route on `b3-8-flex` was measured for fifteen drivers,
each with its own wait for a slot:

- the windows run 848 s to 1,861 s,
  and the waits run 0 s to 2,361 s;
- the longest slot wait is the forced act's 2,361 s,
  and the same round waited 1,951 s on a launch it ended itself;
- the shortest is 0 s,
  which five runs recorded when a slot was free at the first attempt;
- every build of a driver's own target set took 196 s to 1,577 s,
  and the same build moved by 3.1 times between two runs of one round.

The bigger size,
`inside-b3-16-flex`,
was measured for fifteen drivers,
and its chains run 16.0 to 50.2 minutes:

- the mount-git-worktree driver:
  3,011.9 s and 2,893.9 s,
  the longest;
- the zfs-step-19 driver:
  2,450 s,
  its arms not passing;
- the zfs-step-22 driver:
  2,227 s and 2,156 s;
- the removal-lineage driver:
  2,093 s and 2,218 s;
- the lost-event driver:
  2,144 s and 2,561 s,
  the second window holding a provider error at its destroy;
- the cancel-and-settle driver:
  2,406.5 s and 2,350.0 s;
- the settling-command driver:
  2,235 s and 2,229 s;
- the forced act:
  1,862 s,
  one run,
  after 768 s of waiting for room;
- the doctor driver:
  1,481 s and 1,625 s;
- the removal-force driver:
  1,164 s and 1,062 s;
- the start-probe driver:
  1,306 s and 1,119 s;
- the managed-git-lock driver:
  1,005.5 s and 961.9 s;
- the sanoid driver:
  927 s and 954 s;
- the slot-state driver:
  1,035 s and 950 s;
- the deferred-origin driver:
  1,393.4 s and 1,252.8 s.

The light build on the three `c3` sizes was measured for the managed-git-lock driver alone,
two runs each:

- `c3-8-flex`,
  inside at two jobs:
  1,218.5 s and 1,306.9 s,
  and its build 438.0 s and 562.0 s;
- `c3-16-flex`,
  inside at five jobs:
  733.3 s and 903.8 s,
  its build 267.0 s and 311.4 s;
- `c3-32-flex`,
  inside at eleven jobs:
  609.3 s and 598.6 s,
  its build 194.2 s and 174.0 s;
- the same driver outside on each size:
  796.3 s and 682.7 s on `c3-8-flex`,
  468.7 s and 523.6 s on `c3-16-flex`,
  440.8 s and 467.9 s on `c3-32-flex`.

The heavy end is bounded and not measured:
the forced act's in-guest build peaked at 7.09 GiB of anonymous memory and took 1,220 s at one job,
and its one window on a bigger machine is 1,862 s on `b3-16-flex`.
No round measured it on a `c3` size,
because three of the four branches `origin` does not hold are that driver's size rounds.

The one rented build machine was measured twice,
with one `c3-16-flex` build machine and one `b3-8-flex` test machine alive together:

- the wide target set,
  `--release --tests --bins --features test-only-switches` and a debug `--tests` build,
  took 2,010 s and 2,075 s at one job,
  peaked at 7.17 and 7.14 GiB,
  and made twelve executables of 897,208,696 bytes into one archive of 220,680,240 and 220,682,957 bytes;
- the hand-over is 220.7 MB each way through this host,
  12.3 s and 10.1 s to pull and 36.7 s and 35.8 s to push;
- one job is what the page's own job-count rule gives that build on the largest machine this project's quota can hold.

## The combinations, one by one

Eight ways,
each stated with how it works,
its minutes,
its ratio to today's route,
its waits,
its billed minutes over its machines,
and the quota it asks for at once.
Every one is computed;
the parts are the rounds' own arms.

### Every driver built inside on `b3-8-flex`, all at once

How:
each driver's own `all` step on a machine of the size rounds name,
one machine a driver,
eighteen started at the commit.
This is today's route.

Minutes to the last result:
55.7,
which is the mount-git-worktree driver's mean window,
and the range the runs give is 55.0 to 57.4.
Ratio to today's route:
1.00.

Waits:
none for room,
because 29 places hold all eighteen,
and the only wait any round recorded before a `b3-8-flex` create is the zfs-step-21 driver's 8 s.
No slot is held,
because every machine compiles its own crate.

Billed minutes:
641.8 over the sixteen machines measured,
which is 10.7 machine-hours.
The billed total is a floor and not a whole:
no round measured three of the eighteen machines,
and the two whose chain is carried are the propagation-step driver and the shutdown-unmount driver,
whose own page gives one window and no window of a route.

Quota at once:
eighteen machines of 8000 MiB are 144,000 MiB,
36 of the project's 82 cores,
and eighteen of the 29 places.

### Every driver built inside on `b3-16-flex`

How:
the same eighteen rounds,
each naming `b3-16-flex`,
the build inside at the job count the page's rule derives for each driver.
Most drivers get one job or two,
and the size buys its preparation time,
not a wider compiler,
because a `rustc` of this crate's tests is 2.5 to 7.1 GiB.

Minutes to the last result:
67.0 over eighteen,
with the range 65.9 to 68.0.
Over the fifteen drivers measured it is 52.3,
which is the mount-git-worktree driver's mean chain,
and the two drivers without a reading are carried at that chain,
and so is the zfs-step-21 driver,
which has no bigger-size arm.
Ratio to today's route:
1.20.

Waits:
the region's room is what binds,
and the forced act's own bigger machine waited 768 s for it,
which is 12.8 minutes,
because a 16,000 MiB request loses to another round's 8,000 MiB machine already standing.
No slot is held on this machine.

Billed minutes:
444.9 over the fifteen machines measured.

Quota at once:
ten places hold 160,000 MiB and 40 cores,
so eight of the eighteen rounds wait for a place,
and the last of them starts when the first wave's shortest round frees one.

### The light and the heavy build inside on `c3-8-flex`

How:
eighteen rounds naming `c3-8-flex`,
whose four cores halve the preparation and the build against the two of `b3-8-flex` in the same megabytes of quota.

Minutes to the last result:
42.1,
which is two waves of the light build's 21.0-minute window across 13 places,
with the range 40.6 to 43.6.
Ratio to today's route:
0.76.
What bounds the heavy end is 62.1,
which is two waves of the forced act's 31.0-minute `b3-16-flex` window,
because no round measured the forced act on a `c3` size.
So the light build is faster here and the heavy build is not shown to be.

Waits:
none for room in either run,
and the outside variant of the same size waited 3,106.7 s for a slot,
which is the route's cost and not the size's.

Billed minutes:
378.8 over eighteen equal machines of the light build.

Quota at once:
thirteen places hold 104,000 MiB and 52 cores,
so five rounds wait for a place.

### The light and the heavy build inside on `c3-16-flex`

How:
eighteen rounds naming `c3-16-flex`,
eight vCPUs and 16,000 MiB,
the build inside at five jobs for the light driver.

Minutes to the last result:
122.8,
which is nine rounds of two machines,
with the range 110.0 to 135.6.
Ratio to today's route:
2.20.
The heavy end is bounded at 279.3,
which is nine waves of the forced act's 31.0-minute window.

Waits:
5.0 minutes for room before the light driver's first create,
read as 302.6 s.

Billed minutes:
220.4 over eighteen equal machines of the light build.

Quota at once:
two places hold 32,000 MiB and 16 cores,
so sixteen of the eighteen rounds wait for a place,
and that queue is what costs the minutes.

### The light and the heavy build inside on `c3-32-flex`

How:
eighteen rounds naming `c3-32-flex`,
sixteen vCPUs and 32,000 MiB,
the build inside at eleven jobs for the light driver.

Minutes to the last result:
181.2,
which is eighteen rounds of one machine,
with the range 179.6 to 182.8.
Ratio to today's route:
3.25.
The heavy end is bounded at 558.6,
which is eighteen waves of the forced act's 31.0-minute window,
and the round that measured this size computed the same 183 minutes for eighteen equal rounds itself.

Waits:
21.1 minutes for room,
read as 1,267.7 s before the second inside run,
which is the whole first region's memory spoken for.

Billed minutes:
180.6 over eighteen equal machines of the light build.

Quota at once:
one place holds 32,000 MiB and 16 cores,
so seventeen of the eighteen rounds wait.

### Every driver's binaries built in a container on this machine, through the two slots

How:
each round's container build on this machine while its machine is created and prepared,
the artifacts pushed in,
and each arm started from the pushed binary.
The two slot files on this machine are the bound the coordinating session set,
and every round of the twenty-five held one build at a time.

Minutes to the last result:
130.7 over eighteen,
with the range 111.1 to 157.6,
and 74.4 over the sixteen drivers with a reading,
with the range 62.8 to 84.3.
Ratio to today's route:
2.35 over eighteen and 1.34 over the sixteen.

Waits:
the slot queue,
which is the cost the owner's correction asks to have counted.
It is not the machine's bill:
a round takes the slot before it creates anything,
so the wait is on the round's clock and not on the rented minute.
The last build ends 100.4 minutes after the first slot is taken over eighteen drivers,
and 61.1 over the sixteen,
and the longest single slot wait a round recorded is 2,361 s,
which is 39.4 minutes.
The wait for a build inside the machine is 0 to 1 s for every round but two,
whose builds outlasted their preparation.

Billed minutes:
267.5 over the fifteen machines measured,
and 329.5 over eighteen with the three uncovered drivers carried at the longest measured window.

Quota at once:
eighteen places of 8000 MiB,
144,000 MiB and 36 cores,
plus two slots on this machine,
each four host cores and up to 10 GiB,
so eight of this host's 32 processors and up to 20 GiB of its 61.7 GiB.

### One rented build machine with eighteen test machines

How:
one rented machine builds the wide target set once,
and every test machine runs its arm from the pushed executables.
The build machine is prepared with the packages the crate's build needs and the pinned Rust only,
43 s of preparation measured,
and the test machines keep the recipe's whole preparation.

Minutes to the last result:
44.9,
with the range 38.6 to 51.2,
which is the round's own computation from its parts:
the build machine's artifacts are ready 2,244.4 s after its create is issued,
a test machine is ready at 812.5 s or at 2,388.8 s,
and the last arms end 2,314.9 s to 3,074.7 s after the first create.
Ratio to today's route:
0.81.

Waits:
the build machine waited 388.7 s for room,
which is 6.5 minutes,
and no machine waits for a place otherwise,
because nineteen machines of 160,000 MiB and 44 cores fit the project's 244,000 MiB and 82 cores.
The wide build itself is one job,
because two of its 7.17 GiB jobs need a 32 GiB machine and no region can hold one.

Billed minutes:
302 over the nineteen machines at the low end,
and 775 at the high end,
where the test machines' preparation took the 2,295.5 s the round measured twice,
rather than the 719.2 s the controls measured.

Quota at once:
one machine of 16,000 MiB and eighteen of 8000 MiB,
which is 160,000 MiB,
44 of 82 cores,
and nineteen of 29 places.

### Each driver on its own fastest route

How:
one route a driver,
chosen by the mean of the chains its own arms measured:
seven drivers outside,
eight on a bigger machine,
and one inside on the size rounds name.

Minutes to the last result:
70.5 over eighteen,
and 55.0 over the sixteen drivers whose own arms chose the route.
Ratio to today's route:
1.27 over eighteen and 0.99 over the sixteen.

The 70.5 is what the carry does and not what a mix delivers:
the two drivers with no reading at all join the mix's outside half,
where each is carried at the longest measured build,
and that queue is what pushes the last result out.
Over the sixteen drivers a route was measured for,
the mix buys 0.7 minutes against today's route,
which is inside every spread this page holds,
and its longest chain is not its own outside half's 44.2 minutes but the zfs-step-21 driver's inside window of 55.0,
because that driver has no outside arm at all.

Waits:
the outside half's slot queue,
whose last build ends 59.6 minutes in over eighteen and 33.4 minutes in over the sixteen,
and no wait for room,
because the mix asks eight bigger places of the ten and one small one.

Billed minutes:
366.5 over the sixteen machines the mix uses.

Quota at once:
eight of the ten `b3-16-flex` places,
one `b3-8-flex` place,
and two slots on this machine.

## The ranking, fewest total minutes first

1.  the light and the heavy build inside on `c3-8-flex`:
    42.1 minutes,
    0.76 of today's route,
    range 40.6 to 62.1.
2.  one rented build machine with eighteen test machines:
    44.9 minutes,
    0.81,
    range 38.6 to 51.2.
3.  every driver built inside on `b3-8-flex`,
    all at once:
    55.7 minutes,
    1.00,
    range 55.0 to 57.4.
4.  every driver built inside on `b3-16-flex`:
    67.0 minutes,
    1.20,
    range 65.9 to 68.0.
5.  each driver on its own fastest route:
    70.5 minutes,
    1.27,
    range 70.5 to 70.5 over eighteen and 55.0 over the sixteen measured.
6.  the light and the heavy build inside on `c3-16-flex`:
    122.8 minutes,
    2.20,
    range 110.0 to 279.3.
7.  every driver's binaries built in a container on this machine,
    through the two slots:
    130.7 minutes,
    2.35,
    range 111.1 to 157.6 over eighteen and 62.8 to 84.3 over the sixteen measured.
8.  the light and the heavy build inside on `c3-32-flex`:
    181.2 minutes,
    3.25,
    range 179.6 to 558.6.

The reason for every adjacent pair,
in minutes delivered:

1.  over 2:
    `c3-8-flex` is 2.8 minutes ahead on its centre,
    and the two ranges overlap between 40.6 and 51.2,
    so no difference is claimed between them.
    `c3-8-flex` ranks first on its centre alone,
    and only for the light build,
    because its heavy end of 62.1 is above today's 57.4.
2.  over 3:
    the build machine is 10.8 minutes ahead on its centre,
    and its range's high end of 51.2 is below today's low end of 55.0,
    so this pair is a clear gain:
    one rented machine that builds once,
    and eighteen test machines that take its archive,
    finish no later than 51.2 minutes,
    where today's slowest driver finishes no earlier than 55.0.
3.  over 4:
    today's route is 11.3 minutes ahead of `b3-16-flex`,
    whose own range starts at 65.9 and is above today's 57.4,
    so the bigger machine is the slower route once the places it costs are counted:
    ten places against twenty-nine.
4.  over 5:
    `b3-16-flex` is 3.5 minutes ahead of the mix on the eighteen-driver figures,
    and 2.7 minutes ahead over the sixteen drivers both cover,
    where the bigger size is 52.3 and the mix is 55.0.
    Both gaps are about today's own 2.4-minute control spread,
    and each figure rests on how many drivers it carries,
    so no difference is claimed:
    the pair is listed in this order because 52.3 is below 55.0 on the like-for-like basis.
5.  over 6:
    the mix is 52.3 minutes ahead of `c3-16-flex`,
    whose two places are the whole of the difference:
    nine rounds of two machines against one round of eighteen.
6.  over 7:
    `c3-16-flex` is 7.9 minutes ahead of the two-slot route on the centre,
    and its own range of 110.0 to 279.3 overlaps the other's 111.1 to 157.6,
    so no difference is claimed between them either:
    two places and two slots are two different queues,
    and the figures do not separate them.
7.  over 8:
    the two-slot route is 50.5 minutes ahead of `c3-32-flex`,
    whose single place makes eighteen rounds run one after another,
    and whose every round is only 10.0 to 10.2 minutes long.

Two things the ranking is not.
It is not a recommendation,
and it is not a statement that every pair is separated.
Three pairs are not separated by these figures:
`c3-8-flex` over the build machine,
`b3-16-flex` over the mix,
and `c3-16-flex` over the two-slot route.
Three figures carry a bound this page has not measured,
62.1,
279.3 and 558.6 minutes for the heavy build,
so their high ends are bounds and not readings.
The pairs that are separated are 10.8,
11.3,
52.3 and 50.5 minutes apart,
each wider than every spread a round here measured,
and the reason is the two bounds the next part names.

## What each combination stores for good, and what it gives up

Every line below is a round's own statement of its route,
gathered here for a reader's weighing.

`b3-8-flex` inside,
today's route,
stores nothing:
the driver,
its build words and its arm words stand as they are,
and no file changes.
It gives up the machine's billed minutes while its own compiler runs,
which is 25 to 34 minutes of a 23 to 57 minute window,
and the machine's memory,
because its build is what the machine's peak is:
7.0 to 7.1 GiB of anonymous memory of a 7.75 GiB machine,
with 0.16 to 0.19 GiB available at the peak and the 6 GiB swap file in use.

The outside route on `b3-8-flex` stores the shared CachyOS image under its tag,
which is 3.6 to 3.8 GB of this account's `podman` store;
one artifacts tarball a build in the round's log folder,
57 MB for a `--tests` build and 220.7 MB for the wide set;
a helper that no branch has yet,
which builds a driver's target set in the container and packs the executables `cargo` reported;
one line per arm changed in every driver,
because `cargo nextest run` compiles rather than starts a pushed binary;
and the two slot files and their discipline,
which is one round's promise to twenty others and not something a driver can hold.
It gives up nextest's filterset language,
its one process a test,
its status levels and its slow-timeout,
and it puts a compile of every driver's target set on this machine,
4 host cores and up to 10 GiB for 196 to 1,577 s a round.

`b3-16-flex` inside stores the size named in each round's command,
which is one value in a brief or a task command,
and a job count decided somewhere other than the driver,
because most drivers' build steps fix their own count.
It gives up the places:
16,000 MiB of a 25,000 MB region is one machine where 8000 MiB is three,
so the project holds ten against twenty-nine,
and about 1.8 times the money an hour,
which the owner's rule does not weigh.

The three `c3` sizes store the same size word and the same job count.
`c3-8-flex` gives up nothing in memory and twelve places to its extra cores:
one 4-vCPU machine where the region held three 2-vCPU ones.
`c3-16-flex` and `c3-32-flex` give up almost everything on the quota side,
two places and one,
which is what their minutes above are made of.
No driver's build was measured on any `c3` size but the light one.

The one rented build machine stores one archive a commit in a round's log folder,
220.7 MB measured,
and a machine of 16,000 MiB alive for the length of a build.
It gives up each driver's narrowed target,
which is two executables and a 20.5 MB archive for the light driver,
against twelve executables and 220.7 MB for the wide set;
the memory bound the drivers' own one job rests on,
since the wide build peaks at 7.17 GiB;
and the isolation of eighteen arms from one build,
so a wide build that fails stops every arm that waits for it.

The mix stores whatever the routes it picks store,
which is the image and the helper for its seven outside drivers,
the size word for its eight bigger ones,
and nothing for the one driver that stays inside.

## The bounds that keep a faster combination out of reach

Two bounds do the work,
and neither is a minute a round could save by trying harder.

The provider's quota is what keeps every bigger size's minutes up,
and it is the owner's to weigh and not a round's to change.
One `c3-32-flex` place makes eighteen rounds take eighteen turns,
which is 181.2 minutes,
where one turn is 10.0,
and the 171.2 minutes between them are a place the project does not have.
Two `c3-16-flex` places make nine turns,
and ten `b3-16-flex` places make one wave of ten and eight rounds behind it.
The same quota holds 29 of the small size,
which is what lets eighteen rounds start together on today's route.
No budget on OVH Cloud buys a place,
which is why the owner's "budget is no constraint" cannot reach it.

The two host slots are what keeps the outside route's minutes up,
and the machine that would deliver more is this one.
The queue halves every few slots,
counted over the eighteen drivers with the uncovered ones carried:
one slot is 228.1 minutes,
two are 130.7,
three are 96.5,
four are 82.1,
five are 71.3,
six are 63.9,
and eight are 55.8.
This host has 32 processors and 61.7 GiB,
so eighteen slots at four cores and 10 GiB each ask 72 cores and about 180 GiB,
which it does not have,
and the night of 2026-11-27,
when fourteen rounds started together and 23 build scopes ended `oom-kill`,
is what a host asked for more than it holds does.
So the slot bound keeps 74.9 minutes out of reach between two slots and eight,
and 59.4 between two and five,
and the machine's own capacity is the reason.

A third bound keeps a faster route out of reach and is not a minute of any round here:
the standing yes's "each deleted by the run that made it".
A prepared machine kept between rounds is 4.3 minutes of a round's clock in the page's own computation,
against the 8.2-minute fastest measured round,
and what keeps it out is that bound and the pool,
clone and lock state one round would hand the next.

## What this round chose that the brief did not decide

Each with the way not taken and what it costs.

- **The chains are counted as the wait before the machine plus its billed window,
  and not as a round's own wall clock.**
  How:
  `wait-for-slot` and `wait-for-room` are the only two waits a chain adds,
  because they are the two that stand before a machine exists.
  Way not taken:
  each round's `wall-seconds` as it stands.
  What that costs:
  one round's wall clock ran past its own destroy by 5,629 s in a harness of its own,
  and another's holds a wait for a provider listing it kept asking;
  the billed window and the two named waits are the two columns every round read the same way.
- **Every uncovered driver is carried at its route's longest measured chain.**
  How:
  the two drivers a bigger size was not measured for,
  and the one with no reading at all,
  are carried at the longest chain of the route they join.
  Way not taken:
  carrying them at the median chain of that route,
  or naming them and stopping.
  What that costs:
  the outside route's eighteen-driver figure is 130.7 where its sixteen-driver figure is 74.4,
  and the difference is the carry.
  The line names the drivers it carries,
  so a reader can weigh it.
- **The zfs-step-19 driver's first inside window is set aside.**
  How:
  its 2,746 s run stands and its 3,807 s run does not,
  on its own page's word that two faults of the round's own are the whole of the gap.
  Way not taken:
  taking both,
  which makes that driver the slowest control at 63.5 minutes.
  What that costs:
  the round's own page says a reader should not take it,
  and taking it would raise today's route's high end from 57.4 to 63.5 minutes without changing its centre.
- **A size's places are the counts the three size rounds computed from one reading of the provider's quota.**
  How:
  29,
  10,
  13,
  2 and 1,
  each with the dimension that binds named.
  Way not taken:
  reading the quota again.
  What that costs:
  a reading is a call to the provider,
  which this round does not make,
  and the figures are the ones the rounds read between 2026-11-29T21:12 and 2026-11-30T04:02,
  which other rounds were changing while they ran.
- **A driver's own fastest route is chosen by the mean of its measured chains.**
  How:
  the mean of the two or three counted runs of each arm,
  the shortest winning.
  Way not taken:
  choosing by the shortest single run,
  which picks a route on one hour's luck,
  or by the billed window alone,
  which picks the outside route for drivers whose slot wait was 39 minutes.
  What that costs:
  seven of the sixteen drivers keep the outside route in the mix,
  and the round that waited longest for a slot is not one of them.
- **The mixture is the driver's whole round,
  not the driver's driver file.**
  How:
  a driver on the outside route changes its arm's start,
  and this page counts that change as part of the mix's price.
  Way not taken:
  counting a route that needs no driver change,
  which is today's route for every driver and no mix at all.
  What that costs:
  the mix is the only combination here that needs a different change per driver,
  and the change is the one the owner has not accepted.

## The checks

Each run once,
from the worktree's root.

- The rounds' tables:
  a script of this round's own read every `steps.tsv` and `summary.tsv` back,
  held every line to its header's column count,
  checked each `seconds` against its own `end` less its `start`,
  and printed one line a file and one line a finding.
  Its answer:
  21 folders,
  0 findings,
  and one folder with no table:
  the shutdown-unmount driver's,
  whose absence is stated above.
  The same script's three earlier findings were its own defects and are corrected:
  one round writes the fraction of its stamps with a comma,
  which ISO 8601 allows;
  one folder's tables are absent rather than empty;
  and one table holds a blank line,
  which is no row.
- The repository's linter over this page,
  from the worktree's root:
  `.cache/toolchain-bin/monochromatic-lint README.md`.
  Its answer is quoted in this round's report to the coordinating session.
- `pandoc --from=gfm --to=html5 README.md`,
  read as rendered,
  for the headings,
  the lists and the absence of a table.
- `git status --short` and `git diff --name-only origin/main...HEAD`,
  which name this folder and nothing outside it.
- The search of this branch for a value that must never be committed,
  over the added lines,
  the new files' names and the commit messages:
  an IPv4 address,
  an IPv6 address,
  a UUID,
  a string of 32 hexadecimal digits,
  a host name under the provider's domain,
  a `SHA256:` digest,
  SSH key material,
  an `ephemeral-` name,
  and any of the nine region names the rounds masked.
  Each match is counted by where it was found and no value is printed.
  Its answer:
  0 matches.
- The branch scan this repository asks for before a push,
  `mise run //package/mvm/cli:scan:branch`,
  was not run:
  it reads the provider's live listing,
  and this round calls no provider.
  What stands in its place is the search above over the same text.

## What was not run, and why

- No machine was rented and no guest was made:
  this round's one task is arithmetic over figures other rounds committed.
- No build,
  lint or test of any package was run,
  so no package's source is exercised by this round at all.
- No wrapper executable and no wrapper test ran on this machine.
- The four branches `origin` does not hold were not created:
  they are other rounds' to push,
  and this page names what their absence leaves out.
- No provider call was made,
  so the quota figures are the rounds' own readings and not this round's.
- A driver's own fastest route on a `c3` size for the heavy build:
  three of the four branches `origin` does not hold are that driver's size rounds.
- A kept prepared machine,
  a kept snapshot at the provider,
  and a container build at more than four jobs:
  no round here measured the first two,
  and the third is outside every round's brief.

## What the owner has to decide

Four things,
none of them decided here,
each with what it costs and the way not taken.

1.  **Whether a round's minutes are counted the way this page counts them.**
    How:
    the wait before the machine plus its billed window,
    dispatched onto the places the quota holds.
    Way not taken:
    a round's own wall clock.
    What each costs:
    the first is the same reading for every round and leaves one round's harness stall out;
    the second is what a person waits for and holds waits that are not a resource's.
2.  **Whether the wait for a place is a cost a round pays.**
    How:
    it is,
    and it is why the bigger sizes rank where they do.
    Way not taken:
    counting only the minutes a machine bills.
    What each costs:
    counting the wait puts `c3-32-flex` at 181.2 minutes;
    not counting it puts it at 10.0,
    and no round would be waiting at all in a project nobody else uses.
3.  **Whether the host's two slots stand.**
    How:
    two builds at a time,
    4 host cores and up to 10 GiB each,
    which is what the twenty-five rounds held.
    Way not taken:
    as many slots as the host can carry,
    which is five at 4 cores each,
    or a build machine that is not this host.
    What each costs:
    the two slots make the outside route 130.7 minutes over eighteen;
    five make it 71.3;
    a rented build machine makes it 44.9.
4.  **Whether the heavy build is measured on the bigger sizes.**
    How:
    the forced act's round on `c3-16-flex`,
    `c3-32-flex` and `b3-32-flex`,
    which are three of the four branches `origin` does not hold.
    Way not taken:
    ranking on the light build's figures,
    which is what this page does,
    and which is why `c3-8-flex` leads on a bound of 62.1 minutes it has not measured.
    What each costs:
    the light build's figures are 42.1 to 181.2 minutes across the sizes;
    the heavy build's bound is 62.1 to 558.6,
    and only the round can narrow it.
