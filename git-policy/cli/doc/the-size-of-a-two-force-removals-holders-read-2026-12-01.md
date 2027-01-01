# The size of a two-force removal's read of this account's holders, measured 2026-12-01

Status:
written by an agent round (round A1 of
`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`),
unapproved and non-final.
The owner declares completion.
The fourth point the owner's answer of 2026-12-01 left open is answered here as a fact and no more:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4698-4699 -->
```text
- the size of the read,
  which is not measured.
```

That point,
and nothing beside it,
is what this record answers:
nothing on this page decides what a bound is,
whether the read ships as it stands,
or how big a read a removal may pay.

What it holds:
one pass of the read the design page names,
measured over this account's processes at rest,
with its parts told apart,
and the counts of processes,
threads,
descriptors and mapping paths one pass reads,
every figure as a ratio to a control arm measured beside it.
What it does not hold:
a measurement of the shipped read.
The program measured here is a stand-in,
nothing of the crate imports it,
and its text is kept beside this page
(`the-size-of-a-two-force-removals-holders-read-2026-12-01-evidence/the-holders-read-arms.ts.txt`),
so the release's own read is measured later,
by the controls of the round that builds it.

No path,
no command line and no name of a file,
folder or program of this account is written here:
the parts are named by the entry names the kernel gives them,
which the plan names too,
and a count is all that is said of the processes.

## The read this record is about

The design page names one read of this account's holders:

<!-- quote-block: doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md:2569-2576 -->
```text
- the account's path-holder read:
  working directories,
  open files,
  `exe`,
  `map_files`,
  roots,
  thread working directories and bound sockets of this account's processes in this command's own namespace,
  which no release code makes today;
```

Round A1's own text fixes the parts this round measures:
"the enumeration,
`cwd`,
`root`,
`fd`,
`exe`,
`maps`,
the thread directories".
So the read measured here is those,
and three entry names are left out of it on purpose:
`environ`,
which nobody reads at all,
`fdinfo`,
which nobody reads for a process they did not start,
and `map_files`,
which round A1's list does not name and which no release file of this tree opens
(the word appears only as one a journal line's `found-by` field may carry,
`the_acts_journal_lines.rs`).
Bound sockets are left out too,
because the plan's own reading of the source has no round reading them until a guest shows a bound socket
refuses an unmount.

A pass has two halves,
kept apart here because a person choosing what to bound needs to know which half grows:

- the walk,
  which lists the process records,
  keeps this account's,
  lists each process's thread folders,
  reads each thread's mount-namespace link,
  and answers the processes that hold a thread in the command's own mount namespace;
- the pass,
  which reads,
  for each of those processes,
  its working-folder link,
  its root link,
  the folder of its open descriptors and one link per descriptor,
  its executable link,
  its mappings,
  and one working-folder link per thread.

A removal that nothing holds pays both halves,
because the answered order reads before it asks for the first unmount
(the wrapper record,
section "When a two-force removal looks for the processes that stop the clone's own unmount:
the owner's answer").

## How it was taken

### The program

One program,
written for this round in the run's own scratch folder,
kept beside this page as `the-holders-read-arms.ts.txt`.
It is TypeScript run by `node`,
it imports nothing of the crate,
and it is a stand-in:
its only paths are the kernel's process-records folder and two invented mount points,
and it holds no path of this account.

Per pass it reads:

- the process-records folder,
  for the numeric entries a process is listed under;
- each entry's owner,
  one `stat` per entry,
  so this account's processes are told from every other account's;
- each of this account's processes' thread folders,
  one listing each;
- each thread's mount-namespace link,
  one link read each;
- per process of the command's own namespace:
  the working-folder link,
  the root link,
  the descriptor folder (one listing) and one link read per descriptor,
  the executable link,
  the mappings (whole,
  inside the crate's own bound of 1 MiB,
  one byte past it read so a table over the bound is counted rather than truncated),
  and one working-folder link per thread.

Every path read is compared with the mount points of the slot,
component by component,
as the crate's `is_under` compares them,
and the count of paths under a mount point is kept.
The two mount points are invented,
so no process of this account stands in them and every process is read to its last entry.
That is the case the answered order makes every two-force removal pay,
and it is also the case a read stopping at its first proof would not show.

Three things make the figures comparable:

- one `node` process runs every arm,
  so process start and module load are outside every figure;
- one buffer of the mappings bound is allocated when the program loads and reused,
  so no arm pays a megabyte of allocation per process;
- two untimed passes run before anything is kept,
  so the first arm of the first round does not pay for a cold page cache:
  in the first run their walks read 44.68 and 37.42 milliseconds and their passes 117.79 and 110.39,
  against a kept spread of 109.28 to 129.52 for the pass,
  so a first reading is a few per cent slower and is not what this record quotes.

### The two clocks

Each arm is timed twice around the same work:

- the wall clock,
  which is what a removal pays,
  and which carries every other session of the host in it;
- the process's own CPU clock,
  which is the same work with the scheduler's delays taken out.

A ratio that moves in the wall clock and holds in the CPU clock would be the host's other sessions,
and not this read.
None of this record's does:
over the five rounds,
the wall clock over the CPU clock was 1.023 and 1.002 at the median for the walk,
1.003 and 1.000 for the pass,
and 1.022 and 1.003 for the pass without the mappings step,
inside ranges of 0.964 to 1.076.
So no arm was descheduled or throttled,
and the wall figures below are the work itself.
That holds only because the scope carried a CPU quota of two processors.
An earlier pair of runs,
taken before the quota was widened,
carried 0.95 of one processor,
and their pass read 1.050 and 1.065 of its own CPU clock at the median:
that gap is the quota and not the read,
and no figure of those runs is quoted here.

### The arms

- `enumerate`:
  the walk alone.
- `read`:
  the pass alone,
  in one loop over the processes the walk answered.
- `readWithParts`:
  the same loop with one clock pair around each of the six parts,
  so its parts add up to it and the residual is the clock.
- `readWithoutMappings`:
  the same loop with the mappings step taken out,
  which is the plan's positive control:
  it must be measurably cheaper,
  or the harness could not see a difference at all.
- `fixtureSmallWalk`,
  `fixtureSmallRead`,
  `fixtureSmallReadWithParts`:
  the walk and the pass over 32 processes of a known kind.
- `fixtureLargeWalk`,
  `fixtureLargeRead`,
  `fixtureLargeReadWithParts`:
  the same over 128 of them.
- `enumerateAtTheEnd`:
  the walk read again at the end of every round,
  which is the round's own drift control.

The fixture is the program's own sleeping children,
started inside the capped `systemd-run --user --scope --slice=agent-work.slice` run that carried the whole pass,
under a memory limit,
a CPU quota,
a process limit,
an IO weight and a runtime limit,
and stopped by the program itself before it printed anything:
128 started and 128 stopped on both runs.
The small fixture is the first 32 of them,
so both sizes are read in the same round and no figure waits on another phase.
A round that carries the fixture takes those 128 processes out of the account's population in its walk,
so the account's arms stay the population the untouched-input readings measured.

### The phases, in the order they ran

1. Two untimed passes,
   not kept.
2. Seven readings in one unchanged order,
   with no fixture on the machine:
   the spread on unchanged input,
   taken before any arm is compared with another.
3. Five rounds,
   each carrying the account's arms and both fixture sizes,
   alternating which comes first,
   and swapping the two whole passes and the three fixture pairs between rounds.

Two whole runs were kept,
the second six seconds after the first,
taken at 2026-12-01T13:04:36Z and 2026-12-01T13:04:42Z,
and every figure below is quoted for both.
The machine reported 32 processors and a load average of 8.79 and 9.13 when the two runs started,
so it was carrying other sessions' work while these were taken.
The program counted the run's own census once,
outside every arm,
so that a refused namespace link can be told from a blind spot.

### The ratios

Every ratio below is one arm over another arm read in the same round,
so no ratio carries the host's drift between two phases.
The control arm is the pass,
and the arms measured against it are the pass without the mappings step,
the pass with the part clock,
and the fixture's passes.
The one comparison not taken in one round is between the two runs,
and it is quoted as the run-to-run difference it is.

## The spread on unchanged input

Seven readings of each arm over one unchanged population,
in one unchanged order,
with no fixture on the machine.
Milliseconds,
each as a median and the smallest-to-largest range of the seven readings,
first run and then second.

The walk:

- 38.37,
  from 35.11 to 40.45;
- 34.77,
  from 32.99 to 37.69.

The pass:

- 114.54,
  from 109.28 to 129.52;
- 101.17,
  from 98.96 to 110.92.

The pass with the part clock:

- 114.75,
  from 109.19 to 126.78;
- 100.00,
  from 97.65 to 105.88.

The pass without the mappings step:

- 81.65,
  from 76.22 to 84.35;
- 72.98,
  from 70.53 to 77.14.

The walk read again at the round's end:

- 38.34,
  from 34.92 to 44.25;
- 33.72,
  from 32.35 to 35.93.

The largest reading over the smallest,
which is the difference an arm has to beat before it is a difference:

- the pass:
  1.185 and 1.121;
- the walk:
  1.152 and 1.142;
- the pass without the mappings step:
  1.107 and 1.094;
- the pass with the part clock:
  1.161 and 1.084;
- the walk read again at the round's end:
  1.267 and 1.111.

So one pass of one arm over one population moves by about a sixth,
and the walk,
which is about a third of the pass's size,
moves by about a seventh.
Every difference below is weighed against that,
and every ratio carries the range it was read in.

## The rounds, and every number as a ratio

Five rounds,
each carrying the account's arms and both fixture sizes,
alternating which comes first.
Milliseconds as a median and a range over the five rounds,
then the ratios taken inside each round.

The walk:

- 39.40,
  from 35.01 to 40.53;
- 35.41,
  from 34.44 to 40.55.

The pass:

- 107.21,
  from 101.93 to 117.81;
- 102.36,
  from 99.75 to 106.95.

The walk's median over the pass's median:

- 0.368;
- 0.346.

So the half of the read that only lists costs a little over a third of the half that reads,
and the whole read a removal pays is the walk and the pass together:
1.368 times the pass in the first run and 1.346 in the second.
In milliseconds that round was 146.60 at the median in the first run (136.94 to 158.33) and
136.80 in the second (135.43 to 147.50).
Those absolute times are context:
the machine carried other sessions,
and another machine's load would land on the wall clock.

The pass without the mappings step,
the plan's positive control:

- 77.35,
  from 73.45 to 86.24;
- 73.09,
  from 72.44 to 73.97.

As a ratio to the pass in the same round:

- 0.726,
  from 0.675 to 0.759;
- 0.719,
  from 0.677 to 0.735.

So the mappings step costs between 0.241 and 0.325 of the pass,
and the cheaper arm was never closer than a quarter of the pass below the pass it was read beside:
the harness sees a difference,
and the difference is several times the spread measured on unchanged input.

The pass with the part clock,
which is what the attribution costs:

- 109.09,
  from 102.96 to 119.00;
- 101.67,
  from 100.58 to 110.75.

As a ratio to the pass in the same round:

- 1.010,
  from 0.955 to 1.046;
- 1.008,
  from 0.945 to 1.037.

So the part clock is inside the spread,
and the parts below are read with it in place.

### The parts inside one pass

Each part's share of the pass that carried it,
as a median with the range over the five rounds,
so the shares add up to one within the round they were taken from.

- the descriptor folder and its links:
  0.460 (0.444 to 0.461),
  and 0.461 (0.443 to 0.463);
- the mappings:
  0.274 (0.273 to 0.304),
  and 0.273 (0.269 to 0.298);
- the threads' working folders:
  0.192 (0.179 to 0.193),
  and 0.190 (0.187 to 0.194);
- the working folder:
  0.029 (0.028 to 0.033),
  and 0.029 (0.029 to 0.030);
- the executable:
  0.023 (0.021 to 0.023),
  and 0.023 (0.022 to 0.023);
- the root:
  0.019 (0.018 to 0.021),
  and 0.019 (0.018 to 0.019).

The same parts in milliseconds,
median over the rounds:

- the descriptor folder and its links:
  50.22 and 47.03;
- the mappings:
  29.90 and 27.80;
- the threads' working folders:
  20.95 and 19.54;
- the working folder:
  3.26 and 3.02;
- the executable:
  2.44 and 2.31;
- the root:
  2.05 and 1.94.

One round in full,
the first round of the first run,
taken at 2026-12-01T13:04:35Z,
so a reader can add the parts up:
the working folder 3.118,
the root 1.943,
the descriptors 47.940,
the executable 2.344,
the mappings 28.372,
the threads' working folders 19.928,
the parts' sum 103.645 against the pass's 103.965,
and a residual of 0.320.
The residual is the clock and the loop and nothing else,
and over the rounds it was 0.348 in the first run and 0.305 in the second,
which is about 0.3 per cent of the pass.

Two things follow,
and neither was expected before the measurement:

- the descriptor folder is the largest part,
  at a bit over two fifths of the pass,
  and the mappings are second at about a quarter,
  while the three link reads that look like the read's core
  (the working folder,
  the root and the executable) together cost about a fourteenth of it.
- the threads' working folders cost getting on for a fifth,
  because this account's processes hold about 6.7 threads each and 6.65 on the second run
  (5,057 over 757,
  and 5,038 over 758),
  and every thread costs one link read.

## The counts

What one pass reads,
as a median over the five rounds,
first run and then second.

The table of process records:

- entries in it:
  1,472 and 1,470;
- its entries owned by this account:
  765 and 766;
- of those,
  the processes holding a thread in the command's own mount namespace:
  757 and 758;
- the threads those processes hold:
  5,057 and 5,038;
- mount-namespace links the walk read:
  5,233 and 5,214;
- those reads refused:
  173 and 173,
  every one `EACCES`.

The pass over those processes:

- processes read:
  629 and 630,
  which is the count of descriptor folders listed and is smaller than the walk's count because a process that
  ended between the walk and the pass is churn;
- descriptors read:
  11,542 and 11,492;
- link reads in all:
  18,357 and 18,301;
- mapping paths read:
  10,151 and 10,202;
- tables past the 1 MiB bound:
  none,
  on either run;
- reads refused:
  14 and 31,
  every one `ENOENT`,
  which is a process that ended between two reads of it.

The largest single process,
which is what a bound on one process would have to cover:

- descriptors:
  453 and 451;
- mapping paths:
  40 and 40.

Per process,
which is what a bound on the population would multiply:

- about 18.3 descriptors,
  and 18.2 on the second run;
- about 16.1 mapping paths,
  and 16.2;
- and about 29.2 links,
  and 29.0,
  which is the working folder,
  the root,
  the executable,
  one per descriptor and one per thread.

### The five processes this read cannot place

The census the program took outside the arms,
after the fixture was stopped,
when this account held 628 and 640 processes
(the rounds' walk saw 765 and 766 while the fixture stood and other sessions of the machine came and went):

- 620 and 632 held a thread in the command's own mount namespace;
- 3 and 3 held their threads in another mount namespace;
- 5 and 5 could not be placed in any namespace at all,
  because every one of their threads' links answered `EACCES`;
- 32 and 32 were in a user namespace this account does not own,
  and the 173 refused thread links of the walk are theirs,
  five of their own namespace links being refused as well.

So a read of this shape cannot say whether those five stand in the command's own namespace,
and it leaves them out of the population.
That is a blind spot and not an absence of holders,
which is why the crate's `TaskHolds::Unreadable` keeps the two apart.
The five hold 173 threads between them:
about 35 threads each,
against 6.7 for a process of this account as a whole,
so a bound on threads alone would be met by a handful of such processes.

## The fixture at two known counts

The fixture's processes are sleeping children of the program,
each holding three descriptors and a mappings table of eighteen paths
(384 descriptors and 2,304 paths over 128 processes).
They stand for a population whose size is known before the round reads it,
and they are the cheapest per-process case the read can meet.

The walk:

- 32 processes:
  0.241,
  from 0.233 to 0.318;
  and 0.236,
  from 0.227 to 0.331;
- 128 processes:
  0.904,
  from 0.884 to 0.937;
  and 0.915,
  from 0.854 to 0.928.

The pass:

- 32 processes:
  1.901,
  from 1.870 to 2.179;
  and 1.898,
  from 1.870 to 2.272;
- 128 processes:
  7.369,
  from 7.247 to 8.185;
  and 7.324,
  from 7.276 to 8.232.

The small fixture's pass over the large fixture's pass,
taken in the same round:

- 0.258,
  from 0.256 to 0.270;
- 0.259,
  from 0.249 to 0.276.

Four times the processes cost about four times the pass,
so the pass is per process and not per pass:
the difference between the two sizes is 57.0 microseconds a process in the first run,
and 56.5 in the second,
and the same arithmetic on the walks is 6.9 and 7.1 microseconds a process.
The walk's per-process figure agrees with the 6.7 microseconds for one more task that the holder scan of
2026-11-22 measured on fixture trees
(`holder-scan-across-mount-namespaces-2026-11-22.md`,
"What one scan costs").

The large fixture's pass over this account's pass,
taken in the same round:

- 0.069,
  from 0.062 to 0.077;
- 0.073,
  from 0.068 to 0.077.

So this account's 757 processes,
with the descriptors and mapping tables a working desktop and its agents hold,
cost fourteen and a half times what 128 sleeping children cost on the first run,
and fourteen times on the second:
the population's shape matters more than its count,
which is also what makes a bound on processes the wrong bound.

The fixture's parts are told apart the other way round from the account's:

- the mappings:
  0.472 (0.437 to 0.486) of the fixture's pass,
  3.702 milliseconds;
- the descriptors:
  0.263 (0.259 to 0.325),
  1.986;
- the working folder:
  0.071 (0.066 to 0.079),
  0.559;
- the threads' working folders:
  0.069 (0.063 to 0.074),
  0.539;
- the executable:
  0.055 (0.055 to 0.057),
  0.423;
- the root:
  0.050 (0.045 to 0.051),
  0.383.

A sleeping process has eighteen mapping lines and three descriptors,
so its mappings cost it more than its descriptors;
a process of this account has about 18.3 descriptors and 16.1 mapping paths,
and there the descriptors cost more.

## Two parts no release code reads today

The executable link and the threads' working folders are parts the design page names and no release code makes:
no release file of this tree reads an `exe` link,
and the thread folders are listed only for their mount-namespace links (`the_live_process_table.rs`).
They are 0.023 and 0.192 to 0.190 of the pass,
so the pass measured here is about a quarter larger than the half of the read a release makes today,
and the release's own read has also a different walk and a weighing this program does not make.
How large the release's own read is,
no figure here says;
the round that builds it measures it in its own controls.

## What this measurement does not show

- Another account's size.
  Every figure is this account's at one moment of one afternoon,
  and its 757 processes and 11,542 descriptors are not a number another account would see.
- A machine under other load than this one met.
  The host carried other sessions' work while the runs were taken,
  and a host under more would push the wall clock.
  No reading was taken while this machine was quiet,
  because the project's rule is to measure as found rather than to wait,
  so what a read costs on a busy machine is not measured here.
- The shipped read's own cost.
  The program measured here is a stand-in:
  its paths are the kernel's and two invented mount points,
  and the release's read walks other namespaces,
  keeps records and weighs rows this program does not.
- A read that stops at its first proof.
  The mount points are invented,
  so no process is shown to hold the slot and every process is read to its last entry.
  A read that stopped at the first proof would be cheaper for a removal that has a holder.
- A table past the 1 MiB bound.
  None was met on either run,
  so what the read does with one is the crate's refusal and not this measurement's.
- Bound sockets and `map_files`.
  The design page names them;
  this pass neither reads them nor prices them.
- A process that hides its own folder.
  This account's non-dumpable processes are answered as refusals and counted,
  and their cost is the refusal and not a read.
- A guest,
  a container,
  a pool.
  Nothing of the round ran in a guest,
  opened a ZFS device or touched a pool:
  it read this machine's process records and nothing else.

## Where each number came from, and how to check it

The program's two runs were kept in the run's own scratch folder,
which this machine expires a day after its last change,
so no path there is cited here.
What makes each figure checkable inside this page:

- the program's text,
  beside this page,
  which prints every count and duration it read;
- the phases and their order,
  above,
  which are the program's own constants:
  two untimed passes,
  seven readings,
  five rounds,
  32 and 128 fixture processes,
  a 1 MiB bound on the mappings;
- the two clocks and how each arm is timed,
  above;
- the ratios,
  each taken inside one round;
- the transcription check beside this page
  (`check-the-records-numbers.ts.txt`),
  which holds every figure above as a pair of a name and a value,
  and recomputes each from the two runs' kept output,
  and its output,
  `check-the-records-numbers-output.txt`,
  whose last line says how many figures agreed;
- the quotation check beside this page (`check-quotation.ts.txt`) and its output,
  which compare every quotation above with the file it names.

Each run was taken under its own `systemd-run --user --scope --slice=agent-work.slice` with a memory limit,
a CPU quota of two processors,
a process limit,
an IO weight and a runtime limit,
and each scope ended with its command.

## What this record decides, and what it does not

It decides nothing.
The fourth point is answered here as a fact and no more:
one pass of this read over this account costs 102.36 to 107.21 milliseconds at the median over two runs,
with the walk's 35.41 to 39.40 on top of it.
What such a fact is for,
the decision record of 2026-12-01 already says:

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5114-5120 -->
```text
- The size of the read is no question yet.
  The measurement that answers it is taken once the read is placed,
  against the build before it;
  the first measurement,
  which runs now,
  is of a program written for the measurement.
  A question follows only if the read needs a ceiling.
```

So the measurement of the placed read is still owed,
by the round that places it,
against these figures,
and a question follows only if that read needs a ceiling.
Nothing on this page says whether it does.

What a ceiling would be built on,
if one is asked for later,
and what these figures say about each way of drawing one:

- a ceiling on processes would bound the wrong thing:
  this account's 757 processes cost fourteen to fourteen and a half times what 128 sleeping children cost,
  so the population's shape carries the cost and not its count;
- a ceiling on descriptors or on mapping paths would track the cost,
  at 18.3 descriptors and 16.1 mapping paths a process,
  and the descriptor folder and the mappings are the two parts a cheaper read would have to touch
  (0.460 to 0.461 and 0.273 to 0.274 of the pass);
- a ceiling on threads alone would be met by the five processes this read cannot place,
  which hold 173 threads between them.
