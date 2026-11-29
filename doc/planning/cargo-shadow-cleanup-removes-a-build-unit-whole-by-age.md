# A cleanup removes a build unit whole once it was not built for a day

Status:
unapproved and non-final.
The owner declares completion.
This page proposes;
it decides nothing.
No code was changed for it,
no build of any repository package was run,
and nothing in a build folder was deleted or written.

What was done:
the machine's build folder was measured read-only over three bounded samples,
cargo's own source was read at the commit the installed cargo reports,
`cargo-sweep`'s source was read,
and four probes of a toy workspace in a scratch folder measured what a build writes,
what a fresh build writes,
and what a build does when another process holds its lock.
What is open is under "The questions for the owner" and "What was not measured".

Date of the measurements:
2026-11-28,
between 2026-11-28T20:18:31-05:00 and the times written beside each measurement.

## What was decided, and what this page decides

The owner suspended the account's 24-hour rule over the whole build folder
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The 24-hour rule is suspended,
and age-based removal is to be proposed inside the cleanup tool"),
and said what comes next:

> Then I write a proposal for cargo-shadow's cleanup to remove a build unit whole
> (fingerprint and outputs together) once it was not built for a day,
> under cargo's own lock,
> have it gate-read,
> and bring it to you.

That answer accepts no design.
The same section names what it leaves open:
what "not built for a day" reads,
which lock is taken and what a build that meets it does,
and what happens to a unit another unit still links against.
Those are this page's to lay out and the owner's to answer.
This page adds four more that the measurements raise:
what is removed together,
what the bar is,
what becomes of the mechanisms `lean` already has,
and what a person can read afterwards.

The gate read that follows this page is not this page's.

## What this machine's build folder holds today

Read on 2026-11-28 from the folder's own listing and from `df`:

- The build folder is `/home/user/.cargo/build`,
  its own ZFS dataset (`zpcachyos/nosnap/cargo-build`),
  4.6 TiB in size,
  3.2 TiB used,
  1.5 TiB free,
  mounted `rw,noatime,xattr,posixacl,casesensitive`,
  with 35,272,159 inodes in use.
  `~/.cargo/config.toml` sets `build-dir = "/home/user/.cargo/build/{workspace-path-hash}"`.
- **16,800 trees**,
  counted by listing each shard directory once.
  A tree is one workspace's build folder.
  Three shapes exist,
  and the shape decides what any rule can reach:

  - 4,233 trees in Cargo's own template shape,
    `<base>/<xx>/<key>`,
    every one of them holding at least one profile directory.
    These are the trees a build out of the shadow,
    or a build from before mechanism A,
    wrote into.
  - 12,486 trees under `toolchain/nightly-2026-11-16/`,
    the toolchain this machine pinned until 2026-11-28.
    479 of them hold a profile directory;
    12,007 hold nothing but the shadow's ledger file.
  - 79 trees under `toolchain/nightly-2026-11-28/`,
    the toolchain pinned today.
    38 hold a profile directory;
    41 hold only a ledger.
  - 2 trees under `toolchain/nightly-x86_64-unknown-linux-gnu/`.

The ledger-only trees are mechanism A's own shape:
the shadow sets `CARGO_BUILD_BUILD_DIR` and leaves `.cargo-shadow-workspace` in the folder
for every workspace a shadowed `cargo` runs in,
including the ones where nothing is built (a `cargo metadata`,
a `cargo --version`).
They cost a directory and a small file each,
and they cost the cleaner a listing and a judgement each time it passes.

Three samples were read for the numbers this page uses.
Each sample's rule is under "What a bar would remove,
measured".

## What a build unit is, here

On this machine cargo 1.102.0-nightly writes one directory per unit:

```text
<base>/[toolchain/<toolchain>/]<xx>/<key>/<profile>/build/<package>/<unit-hash>/{fingerprint,out}/
```

Measured,
in the toy workspace this round built
(see the two sections on the lock and on what a build writes),
the unit directory of a single binary holds:

```text
fingerprint/bin-toy-app        the fingerprint hash as sixteen hex digits
fingerprint/bin-toy-app.json   the fingerprint itself
fingerprint/bin-toy-app.timestamp  the time the build started
fingerprint/dep-bin-toy-app    the dep-info file, its mtime rewound to that start
fingerprint/output-bin-toy-app the record of which files the unit wrote
out/toy_app                    the executable
out/toy_app.d                  rustc's dep-info
```

`invoked.timestamp` exists too,
in the units an older cargo wrote,
and this cargo names the file `<kind>-<name>.timestamp` instead
(`src/compiler/build_runner/compilation_files.rs:318-321`,
where `timestamp_file` is the unit's fingerprint name with `.timestamp` added).
`lean`'s reader looks for `invoked.timestamp`,
and falls back to the first `*.json` file in the fingerprint directory when it is absent
(`package/cargo-shadow/cli/src/lean_unit_reader.rs`,
`compiler_in`),
which on a unit this cargo wrote is the fingerprint JSON,
written when the build finished.
So the age `lean` reads today is the finish of the last build that wrote the unit,
within a few milliseconds.

In Cargo's older layout the unit is not one directory:
it is `.fingerprint/<package>-<hash>/`,
`build/<package>-<hash>/`,
and every `deps/<name>-<hash>.*` file with the same hash.
`lean`'s reader already groups those into one unit
(`read_old_layout` in the same file),
which is what lets a cleaner express "remove a build unit whole" in both layouts today.

## What cargo does with a build directory's lock

From cargo's source at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)` reports:

- A build takes an exclusive lock on `<build-dir>/<profile>/.cargo-build-lock`
  when it builds its output layout,
  before it computes any fingerprint,
  and holds it until that layout is dropped,
  which is the end of the build
  (`src/compiler/layout.rs:261-290`,
  `open_rw_exclusive_create(".cargo-build-lock", ...)`).
  The order is visible in the build's own code:
  `BuildRunner::compile` prepares the units,
  and so takes the lock,
  at `src/compiler/build_runner/mod.rs:179`,
  through `prepare_units` at `:436`,
  and computes the fingerprints in the loop after it at `:192-195`.
  The function's own doc says,
  "will block if the directory is already locked" (`src/compiler/layout.rs:225`).
- The lock is `flock`:
  the shim calls `File::lock` and `File::try_lock`
  (`src/util/flock.rs:494-506`),
  and a contended attempt prints `Blocking waiting for file lock on build directory`,
  and then blocks
  (`src/util/flock.rs:418-445`).
- `-Zfine-grain-locking` makes it a shared lock instead
  (`src/compiler/layout.rs:264-271`),
  and a directory on an NFS mount is not locked at all
  (`src/compiler/layout.rs:261`).
  Neither applies here:
  the unstable setting is not configured,
  and the folder is local ZFS.
- A second lock lives beside it:
  `<target-dir>/<profile>/.cargo-lock`,
  which is taken shared,
  and `.cargo-artifact-lock`,
  which is taken exclusively and only when the caller asks for it
  (`src/compiler/layout.rs:286-306`).
  A full `cargo clean` takes no lock at all and removes both the artifact and build directories
  (`src/ops/cargo_clean.rs:128-139`);
  `cargo clean -p` takes the build directory's lock and therefore waits for a running build
  (`src/ops/cargo_clean.rs:201`).
- The granularity is the profile directory,
  never the unit.
  A build of `debug` does not lock `release`,
  and two builds of the same profile serialize.
  A file for a per-unit lock path exists in this version's source
  (`src/compiler/build_runner/compilation_files.rs:324-329`),
  and this round found no build path that takes it in the sources it read;
  nothing here rests on it either way.

Measured on this machine,
in a systemd scope,
over the toy workspace built into a scratch build folder:

- While a process held `flock` on `<build>/debug/.cargo-build-lock`,
  `cargo build` printed `Blocking waiting for file lock on build directory`
  and waited 6.96 s for a lock released after about 11 s,
  then exited 0 with a `Finished` line whose profile reported 6.93 s,
  and nothing broken.
- While `cargo build` compiled a unit,
  a non-blocking `flock` on the same file was refused in 2 of 200 attempts taken 20 ms apart,
  and accepted in the other 198,
  so the lock is held for the compile and released after it.

Consequence for this page:
a cleaner that takes this lock excludes every cooperating build of that profile directory,
and a build that meets the cleaner's lock waits and then builds against whatever the cleaner left.
Waiting breaks nothing;
the measurement record's arm 4 breaks a build because a deletion ran without the lock
(`doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`).

## What cargo writes when it builds, and when it finds a unit fresh

From the same source:

- When a unit is out of date,
  cargo truncates the fingerprint file first,
  then writes the hash,
  the JSON and the dep-info after the unit's work finishes
  (`src/compiler/fingerprint/mod.rs:1970-1988`,
  `write_fingerprint`;
  `src/compiler/fingerprint/mod.rs:531-540`,
  the truncation).
  The `.timestamp` file's mtime is the start of the build,
  and the dep-info file's mtime is rewound to it
  (`src/compiler/fingerprint/mod.rs:140-144` and `:251-258`).
- When a unit is fresh,
  the fingerprint check returns a no-op job and **nothing is written**
  (`src/compiler/fingerprint/mod.rs:503`,
  `Job::new_fresh`).
- The one exception is an opt-in experiment:
  `-Z mtime-on-use`,
  or `unstable.mtime_on_use` in the Cargo configuration,
  updates the mtime of the unit's fingerprint file every time the unit is used,
  and the documented purpose is "to make it easier for tools like cargo-sweep to detect which files are stale"
  (`doc/book/src/reference/unstable.md:174-183`;
  `src/compiler/fingerprint/mod.rs:2020-2028`).

Measured,
in the same toy workspace:

- A build that found every unit fresh wrote **no file at all** inside the build folder:
  `find <build> -newer <marker> -type f` printed nothing and counted 0,
  and not even `<build>/.rustc_info.json` moved.
  So in this machine's folder `not built` and `not used` are the same timestamp,
  and the timestamp is the last build,
  not the last use.
- With `-Z mtime-on-use`,
  a build that found the unit fresh updated exactly one file,
  `fingerprint/bin-toy-app`,
  and left the other four files and `out/` untouched.

That is the whole difference between "not built" and "not used":
with `mtime-on-use` off,
a unit that a build used an hour ago,
and last compiled a week ago,
reads as a week old,
which is the unit an age bar deletes first.
With it on,
the same unit reads as an hour old.

## What cargo's own cleanups remove, and what `cargo-sweep` reads

- Cargo's garbage collection removes only the global cache.
  `Gc::gc` runs the global cache tracker,
  and its comment says the rest is not built yet,
  "In the future,
  other gc operations go here,
  such as target cleaning" (`src/workspace/gc.rs:282-286`).
  On this machine `cargo clean gc --help` offers one option per global cache
  (source,
  crate,
  index,
  git checkout,
  git clone,
  downloads),
  and no target or build directory option at all.
  So nothing cargo ships today reaches a build directory,
  and `cache.auto-clean-frequency` has nothing to clean there.
- `cargo-sweep` reads the `target_directory` that `cargo metadata` reports
  (`src/main.rs:63`),
  which on this machine is the package's `target/`,
  and it judges a unit's age by the **access** time of the files in `.fingerprint/<package>-<hash>/`,
  taking the newest of them
  (`src/fingerprint.rs:109-122`,
  `last_used_time`,
  which calls `accessed()`).
  Two things follow,
  both measured here:
  the base is mounted `noatime`,
  so a file written today has an access time equal to its modification time
  (checked on `lib-adler2.json` in the current toolchain's tree:
  all three times are 2026-11-28 19:34:34),
  and a tool judging by access time cannot tell a file read a minute ago from one never read;
  and its target directory holds only final artifacts under this machine's configuration,
  so an age bar there removes nothing that costs a rebuild.

## The four ways a deletion inside a build folder breaks something

Two are measured and recorded;
two come from this round's reading.

1. **A build running while the deletion lands.**
   The measurement record's arm 4:
   a deletion that did not take the lock removed the units of three dependencies
   that the running build had already judged `Fresh`,
   and the build failed with `extern location for ... does not exist`,
   naming files rather than sources.
   The next build succeeded.
2. **A build script's output folder gone while its fingerprint stays.**
   Arm 3D:
   cargo does not re-run a build script whose fingerprint still matches,
   so every later build fails with `couldn't find file .../generated_constant.rs`
   until that unit's `fingerprint/` folder is deleted.
   Removing a unit whole cannot produce this state,
   because the fingerprint and the outputs leave together.
3. **A tree the wrapper copied from another.**
   The wrapper clones a workspace's build state and keeps every file's time
   (`package/git-policy/cli/src/native/repair/package_repair_tree_clone.rs`,
   "modes and times kept",
   and its reason:
   "Cargo decides what is fresh from file times,
   so the clone keeps them").
   The copy validates in its new workspace,
   because cargo hashes a path source relative to the workspace root
   (`src/workspace/source_id.rs:567-579`,
   called from `hash_metadata`,
   `src/compiler/build_runner/compilation_files.rs:975-980`),
   so the copy's unit hashes are the origin's and its units are usable.
   An age bar run over such a copy deletes exactly the units the copy was made to keep,
   at the first pass after the copy,
   and nothing tells the person who made it.
   The second-pass read of `0.1.5-alpha.20` found the neighbouring case for whole trees:
   a copy's lead can still name a file inside its origin
   (`Medium 1` of that read).
4. **A test binary a runner is about to start.**
   `cargo nextest` lists the test executables and then starts them,
   holding no build lock between runs,
   and the cleaner's process scan sees only what is held now.
   The crate's README records the measured failure:
   26 of 30 tests passed and four failed,
   each with `[double-spawn] failed to exec ... No such file or directory`,
   when a build relinked the binaries under a run.

A removal of one unit,
under the profile's lock,
with a process scan,
answers 1 and 2 in the strongest way available:
1 cannot happen for a cooperating build,
because the lock excludes it,
and 2 needs a split between a unit's fingerprint and its output,
which the unit granularity never makes.
It answers 3 only if something else keeps a fresh copy's units,
and 4 only by luck of timing.

## What the cleaner already has

`cargo-shadow lean` is the tool,
and it already holds most of what this proposal needs:

- **A reader of units** in both layouts,
  which yields each unit's paths,
  the compiler recorded in its fingerprint,
  and the time of its last write
  (`package/cargo-shadow/cli/src/lean_unit_reader.rs`).
  The `rustc` field is a 64-bit hash;
  a reader must keep it as text,
  because `15734891128331254522` does not survive a JavaScript number
  (this round's own first attempt lost every unit to that,
  and reported 1,729 unreadable units in four trees).
- **A planner interface** with two implementations,
  the older-compiler sweep and the size caps
  (`lean_sweep_plan.rs`,
  `lean_size_caps.rs`),
  driven by one loop over the profile directories
  (`sweep_and_cap` in `lean_run_steps.rs`).
  An age bar is one more planner in that loop.
- **A lock probe** that takes `.cargo-build-lock`,
  `.cargo-lock` and `.cargo-artifact-lock`,
  all exclusively and without waiting,
  refuses a directory that is busy,
  has a waiter queued in `/proc/locks`,
  cannot be locked,
  or has no lock file
  (`lean_lock_probe.rs`,
  `lean_guard.rs`).
- **A process scan** over `/proc`,
  by path,
  by resolved path,
  and by device and inode across mount namespaces
  (`lean_proc_scan.rs`).
- **A removal protocol** that classifies,
  takes the locks,
  classifies again under them,
  claims each path into a trash directory by atomic rename that never replaces,
  re-checks device and inode,
  releases the locks,
  and only then deletes,
  with the trash swept at the start of the next pass
  (`lean_unit_removal.rs`,
  `lean_removal/`).
- **A report** that says,
  per removal,
  which unit,
  how many paths,
  which compiler,
  the time of its last invocation,
  the rule that removed it,
  and the proof
  (the locks taken,
  the waiter check,
  the process scan),
  written one line per removal to standard error and therefore into the service's journal
  (`lean_unit_removal.rs`,
  `lean_run_report.rs`).
- **A recorded position** so a long pass continues where it stopped
  (`lean_progress.rs`).
  A dry run never moves it.

What it does not have:
any planner that reads an age,
any option that names a bar,
and any record of a pass that outlives the journal entry.

## What a bar would remove, measured

Three samples,
each read with a script of this round that enumerates trees,
profile directories and units,
exactly as `lean_unit_reader.rs` and `lean_build_trees.rs` do,
reads the `rustc` field from the first JSON file of each unit's fingerprint directory,
takes the unit's time from `invoked.timestamp` when it exists and from that JSON otherwise,
and sums each path's allocated blocks (`st_blocks` times 512),
counting a hardlinked inode once per scan.
The script was checked against the tool itself before it was used:
over one hand-made build base (two compiler groups,
one unit of each,
a hardlinked pair of files,
an old incremental directory,
one new-layout unit) the tool's own dry run prints,
in its own words,
`would remove 1 units and 1 incremental directories (0.07 GiB)`,
and the script reports 52,674,560 bytes of unit and 21,067,776 bytes of incremental state,
which is the same 0.07 GiB with the same two entries.
The tool was pointed at that base by a `CARGO_HOME` of this round's own,
never at the real one.

Every scan ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
at `IOWeight=1`,
`CPUQuota` at most 100 percent,
under `nice` and `ionice --class=idle`,
with a wall-clock budget inside the script and `RuntimeMaxSec` around it.
No tree outside the named samples was read,
and nothing was deleted.

### Sample 1: two shard buckets of the whole folder

The sample is every tree under the shard directories `00` and `01` of both layouts:
`/home/user/.cargo/build/00`,
`/home/user/.cargo/build/01`,
and the `00` and `01` shards of every toolchain folder.
A shard is the first two hex digits of the workspace key,
so a shard is a hash bucket over workspace paths and not a choice by size or age,
and the choice of the first two buckets is arbitrary.
147 trees of the folder's 16,800,
holding 70 profile directories,
read in 34 s on 2026-11-28T20:32:06-05:00.
That sample holds **30,031 units and 27.00 GiB of unit bytes**,
and 225 incremental directories of 2.51 GiB.
By layout:
29,665 units and 26.80 GiB of them are in the trees of Cargo's own template,
257 units and 0.12 GiB under `toolchain/nightly-2026-11-16/`,
and 109 units and 0.07 GiB under `toolchain/nightly-2026-11-28/`.

What a bar removes over those units:

- **One day:**
  28,819 units,
  25.48 GiB.
  Kept:
  1,212 units,
  1.51 GiB.
- **Three days:**
  26,610 units,
  23.52 GiB.
  Kept:
  3,421 units,
  3.48 GiB.
- **Seven days:**
  23,560 units,
  20.58 GiB.
  Kept:
  6,471 units,
  6.41 GiB.
- **Thirty days:**
  nothing,
  at this folder's ages.

23 of the 147 trees were written to within a day.
Of the units a one-day bar removes,
**5,861 units and 5.49 GiB sit in 6 of those 23 trees**:
they are the units a build in a tree in daily use compiles again from cold.
At seven days the same figure is 5,495 units and 5.23 GiB.

### Sample 2: every tree of the toolchain this machine pins today

All 79 trees under `toolchain/nightly-2026-11-28/`,
38 of them holding profile directories,
read in 20 s on 2026-11-28T20:33:02-05:00:
**13,086 units,
12.96 GiB of unit bytes**,
445 incremental directories of 26.92 GiB,
and 10 units whose fingerprint this round could not read.

A bar of one,
three,
seven or thirty days removes **nothing** here.
Every unit in this folder is younger than a day,
because mechanism A gave this toolchain a folder of its own when it was pinned on 2026-11-28.

This is the sample that says what a bar buys on the trees builds are writing today:
nothing,
and it costs nothing there either.

### Sample 3: the trees the previous toolchain was actually built into

The 479 trees under `toolchain/nightly-2026-11-16/` that hold a profile directory,
out of the 12,486 in that folder,
read in 5 min 20 s on 2026-11-28T20:34:14-05:00:
566 profile directories,
**155,304 units,
175.42 GiB of unit bytes**,
2,480 incremental directories of 20.52 GiB,
and 624 units whose fingerprint could not be read
(a JSON whose first field is not the `rustc` number this reader looks for,
or a directory it could not open).

What a bar removes over those units:

- **One day:**
  132,030 units,
  147.03 GiB.
  Kept:
  23,274 units,
  28.39 GiB.
- **Three days:**
  10,277 units,
  10.39 GiB.
  Kept:
  145,027 units,
  165.03 GiB.
- **Seven days:**
  6,705 units,
  7.27 GiB.
  Kept:
  148,599 units,
  168.15 GiB.
- **Thirty days:**
  nothing.

82 of the 479 trees were written to within a day.
Of the units a one-day bar removes,
**7,377 units and 5.25 GiB sit in 39 of those 82 trees**,
and at three days or beyond,
none of the removed units is in a tree written within a day.

### What the three samples say together

- A one-day bar is not a small step past a week:
  on sample 3 it removes 147.03 GiB where a three-day bar removes 10.39 GiB,
  a factor of fourteen,
  and the difference is almost exactly the working day before.
  It buys the space of yesterday's builds by making them today's cold builds.
- The same bar on the trees builds are writing today (sample 2) removes nothing at all,
  because mechanism A keys a folder by toolchain and today's folder is a day old.
  So the bar's yield and the bar's cost fall on different trees,
  which is the reason a tree in daily use can lose a week of units it never stopped needing.
- What `lean` removes today is a different set:
  its older-compiler sweep over sample 3 would remove 6,705 units and 7.27 GiB,
  which is what a seven-day bar removes there too,
  and over sample 1 it would remove 23,560 units and 20.58 GiB,
  which is the seven-day figure again.
  That is not a coincidence of the rules but of this folder's history:
  the compiler changed on 2026-11-28,
  so the units of the older compiler are also the units that are at least a day old.
  On a folder where the compiler changed a month ago,
  the two rules part company,
  and the sweep keeps everything the newest compiler wrote.
- None of these figures covers incremental state,
  which a units pass leaves alone:
  20.52 GiB in sample 3,
  26.92 GiB in sample 2.
  A fresh build never refreshes it,
  so a bar over units cannot bound it.
- The GiB figures are allocated bytes of the removed paths,
  counted once per inode within a sample.
  Where trees hold shared extents (a snapshot or a reflink copy),
  deleting one tree's copy frees nothing,
  and the figure overstates the disk that comes back.
  The plan's own measurement of the host base found 247 GiB exclusive of 1,251 GiB in the first 770 trees
  (`doc/planning/lean-build-dirs.md`,
  option C).

## The decisions, in the order they must be answered

Each decision states what it needs from the ones before it,
its options with how each works,
what each changes for good,
what each gives up,
a concrete example from this machine,
pros and cons,
and a ranking whose every adjacent pair says why.
Ranking is by what an option delivers for this machine's workload:
a dozen rounds building at once in worktrees of their own,
many trees copied from another,
and a folder of 3.2 TiB that a person commits inside.

### 1. What does "not built for a day" read

This decision fixes the timestamp every later decision measures,
so nothing else can be answered before it.

#### A. The unit's own last write, as cargo leaves it

**How it works.**
Read the newest mtime in the unit's fingerprint directory:
`invoked.timestamp` where cargo wrote one,
the fingerprint JSON otherwise,
which is what `lean`'s reader already does.
No change to cargo's configuration,
no new file written anywhere.
**What it changes for good.**
Nothing.
The timestamp means what it means today.
**What it gives up.**
"Not used" is not knowable,
so the bar cannot tell a unit a build used an hour ago from one nothing has touched since it was built.
On sample 3 that costs 5.25 GiB of units in 39 trees that builds wrote to today.
**Example from this machine.**
Tree `/home/user/.cargo/build/00/9f3e5b99417829` was written 0.7 days ago,
and all of its 1,857 units are older than a day;
a one-day bar removes 2.08 GiB of them and the next build in that tree compiles from cold.
**Pros.**
Nothing to configure;
reads correctly on every tree of this machine today,
including the 12,007 ledger-only ones;
the tool already implements it.
**Cons.**
It is the timestamp the owner's own words name ("not built"),
so it deliberately measures the wrong thing for a folder in daily use,
and the cost is paid every day,
at the first build after each pass.

#### B. The unit's last use, through cargo's `mtime-on-use` experiment

**How it works.**
Set `unstable.mtime_on_use = true` in the Cargo configuration the shadow's `cargo` reads,
or pass `-Z mtime-on-use` from the shadow's shim,
and read the same field as A.
Measured:
a fresh build then updates exactly one file,
the unit's fingerprint hash file,
and leaves everything else in the unit alone.
The bar then reads "not used for a day".
**What it changes for good.**
Every mtime in the fingerprint directory of a used unit means "used",
which makes the folder's own evidence answer the question a cleaner needs,
for `lean` and for any other tool.
**What it gives up.**
The property that a build writes nothing when everything is fresh:
every build now writes one file per fresh unit,
which is one small write per unit,
and it leaves the nightly-only experiment's stability to cargo.
A build that does not go through the shadow (an IDE launching cargo itself),
and a container build (which does not read the host's configuration),
keep writing nothing,
so their units' ages stay "last built",
which is the conservative direction:
they are kept longer,
never removed sooner.
**Example from this machine.**
In the toy workspace,
`cargo build` with the experiment off wrote nothing at all,
and with it on wrote `fingerprint/bin-toy-app` and nothing else.
The current toolchain's trees hold 13,086 units;
under B each of them gains one write the first time a build uses it.
**Pros.**
It answers the question the owner's answer asked as the alternative ("whether not used can be known"),
with cargo's own supported mechanism,
at its own documented purpose;
it needs no new file from any repository tool;
it makes the daily cost disappear for trees in daily use,
because the units those trees use are the units it keeps.
**Cons.**
It depends on an unstable flag being honoured on this machine's nightly cargo,
and it is silently absent wherever a build does not read that configuration
(a build that bypasses the shadow,
a container build),
where its answer falls back to last build.
A person reading the folder can no longer tell "compiled" from "used" from the file's mtime,
which is a loss of evidence for anyone debugging a rebuild.

#### C. The tree's own last write

**How it works.**
Judge at the tree,
not the unit:
the newest mtime anywhere in the tree is the age of everything in it.
**What it changes for good.**
Nothing,
if the decision removes whole trees instead of units;
that is mechanism C's job and it already does it on stronger evidence than an mtime.
**What it gives up.**
The difference between the unit a build used today and the unit it wrote nine days ago,
so one write keeps a whole tree alive and one snapshot copy defeats the age of all of it.
**Example from this machine.**
Sample 3's 479 trees hold 175.42 GiB in units;
under C the age of each is one number,
and the 82 trees written to within a day would be kept whole,
so 147.03 GiB of units a one-day bar removes would become 28.39 GiB of "tree is fresh,
keep it all".
**Pros.**
One number per tree,
cheap to read,
and impossible to get half right.
**Cons.**
It is strictly coarser than the owner's own words ("remove a build unit whole"),
and it cannot keep a warm unit in a tree that some other unit of the same workspace refreshed.

#### D. The unit's newest output file

**How it works.**
Read the newest mtime under `out/` instead of under `fingerprint/`.
**What it changes for good.**
Nothing.
**What it gives up.**
Nothing.
**Example from this machine.**
A unit's `out/` files and its fingerprint JSON are written in the same build,
within milliseconds of each other
(the toy unit's five fingerprint files and its two `out/` files all carry 2026-11-28 20:25:41).
**Pros.**
Nothing over A.
**Cons.**
A build-script unit's `out/` is the file a later unit's `include!` reads,
and a build that re-runs a script rewrites `out/` while its dependants stay fresh,
so this reading moves for reasons that have nothing to do with the unit's own reuse.
Nothing on this machine would measure differently from A today,
so it is a second name for the same number at a higher risk.

**Ranking:
B > A > D > C**,
because:

- B over A:
  B measures the thing a cleaner needs to know and A measures a proxy that is wrong exactly where it matters,
  at a measured cost of 5.25 GiB of daily cold rebuilds in 39 trees,
  and the price is one small write per used unit.
- A over D:
  A and D read the same instant today,
  and D chooses the file whose meaning changes for reasons unrelated to the unit,
  so D is A with a worse failure mode and no gain.
- D over C:
  D keeps the unit as the unit and C does not,
  and the owner's words are about units;
  C's coarseness loses 118 GiB of removable bytes in sample 3 alone.

### 2. What is removed together

#### A. One unit, whole, in both layouts

**How it works.**
A unit's fingerprint directory,
its `out/` directory and its `run/` directory leave together in the new layout;
in the old layout its `.fingerprint/<package>-<hash>/` directory,
its `build/<package>-<hash>/` directory and every `deps/<name>-<hash>.*` file with the same hash leave together.
`lean`'s reader already returns exactly those paths per unit,
and its removal already moves every path of a unit into the trash under one lock
(`claim_all` in `lean_unit_removal.rs`).
**What it changes for good.**
A unit is the smallest thing cargo can rebuild alone,
and its two halves never separate,
so the failure the record measured in arm 3D cannot be produced by a removal at all.
**What it gives up.**
Nothing that a rebuild cannot restore:
the cost of any wrong removal is one unit's compile,
plus the units above it.
**Example from this machine.**
The 1,857 units of tree `00/9f3e5b99417829` are 1,857 such trios;
removing one takes its fingerprint and its output in one rename pair.
**Pros.**
It is what the owner asked for,
in both layouts the folder actually holds;
the protocol already exists and is already proved by its own log lines;
a partly removed unit is reported,
not silently split.
**Cons.**
A unit is smaller than most of the space:
in sample 3 the largest single unit is a fraction of the 175.42 GiB,
so a pass has to move many thousands of entries,
and each one costs a rename pair and a log line.

#### B. A whole tree

**How it works.**
Remove the tree directory when the tree,
not a unit,
is old.
That is mechanism C today,
with its own evidence (a workspace that is gone,
a retired toolchain,
nothing identifiable).
An age bar could simply call it with a one-day idle period.
**What it changes for good.**
The removal is one rename per tree,
and the report is one line per tree.
**What it gives up.**
The cache of every unit in that tree,
including the ones a build used this morning,
and every unit a test runner in the tree would execute.
**Example from this machine.**
Sample 1's 147 trees hold 27.00 GiB in units;
under B a bar that removes the 46 trees holding any unit older than a day,
removes all of their bytes,
not the 25.48 GiB their old units measure,
and it does so to trees whose workspace is alive,
which mechanism C is carefully written never to do.
**Pros.**
Cheap in renames and in log lines.
**Cons.**
It contradicts the owner's words,
it removes what a reuse of one unit would have kept,
and it throws away mechanism C's evidence rules for an mtime.

#### C. Units by age, trees only by mechanism C's evidence

**How it works.**
Two rules in one tool:
units by the age decision,
and trees only by the evidence mechanism C already requires (workspace gone,
toolchain retired,
nothing identifiable).
Neither rule can do the other's work,
and the logs say which rule removed what.
**What it changes for good.**
The tool keeps its strongest property,
that a tree whose workspace is alive is never removed,
while units inside it become removable on their own evidence.
**What it gives up.**
Nothing;
the two rules already have separate planners and separate reasons in the report.
**Example from this machine.**
Sample 2's trees (alive workspaces,
toolchain pinned today) keep their trees under C
and lose no unit under a one-day bar either,
because every unit there is younger than a day.
Sample 1's 4,233 legacy trees are the ones mechanism C reaches when their workspaces are gone,
and the units rule reaches inside them when their workspaces are alive.
**Pros.**
It is A and C as they already are,
and it needs no new rule at all beyond the age planner.
**Cons.**
Two rules in one tool are two chances to misread a log line,
and a person who sees a tree removed still has to know which rule did it.

**Ranking:
C > A > B**,
because:

- C over A:
  C is A plus the tree rule that already exists,
  and it costs nothing;
  the only reason to consider B at all is the cost of many renames,
  which is the next paragraph.
- A over B:
  A removes exactly what the owner named and keeps every unit a build still uses in a live tree,
  where B removes 27.00 GiB in sample 1 to reach the 25.48 GiB an age bar actually justifies,
  and risks a live workspace's tree in a way mechanism C was written to prevent.

On the cost that B would avoid:
a pass over sample 3's 155,304 units can remove at most 132,030 of them,
which is at least 132,030 renames and as many log lines,
against 479 renames for the trees.
The plan records a real pass removing 511.49 GiB of trees in 10,475 s
(`doc/planning/lean-build-dirs.md`,
what a pass costs),
so a unit pass of this size is hours of a pass that already has a five-hour bound.

### 3. Which lock, and what a build that meets the cleanup does

#### A. The profile's own build locks, taken without waiting, and a busy directory skipped

**How it works.**
Exactly what `lean` does today:
open `.cargo-build-lock`,
`.cargo-lock` and `.cargo-artifact-lock`,
try each exclusively with `flock` and no wait,
and skip the directory if any is held,
has a waiter in `/proc/locks`,
cannot be locked,
or does not exist.
Then classify under the locks,
claim into the trash,
release,
delete.
**What it changes for good.**
Nothing;
it is the shipped protocol.
A dry run takes no lock at all,
because the removal returns before the guard is asked,
so a dry run's answer is an upper bound on what a real pass would remove.
**What it gives up.**
A busy profile directory waits for the next pass,
which the progress record and the service's minute-long pause make cheap,
but which means a profile that builds continuously is never cleaned.
**Example from this machine.**
The toy probe:
while a process held `flock` on `debug/.cargo-build-lock`,
a build printed `Blocking waiting for file lock on build directory` and finished after the release with nothing broken.
The reverse,
a build holding it while the cleaner tries,
is what `lean`'s guard answers with `busy`
and a reason naming the lock file,
which the pass reports as a directory to retry.
**Pros.**
It answers the record's arm 4 completely for cooperating builds;
it never makes a build wait more than the short time between the last rename and the unlock;
it needs no new protocol,
and a container's cargo is excluded through the same lock file,
probed on 2026-11-04.
**Cons.**
A profile that is always building is never cleaned,
so a machine whose rounds build continuously keeps its units until a quiet minute.

#### B. The same locks, taken with a bounded wait

**How it works.**
Try as A,
and when the lock is busy,
wait up to a stated bound for it,
then classify and remove.
**What it changes for good.**
No busy directory is skipped.
**What it gives up.**
The cleaner now queues behind builds,
and each queued cleaner is itself a waiter in `/proc/locks`,
which is the state the shipped probe refuses as "a build is about to start".
A cleaner that waits also holds the pass's deadline while it waits,
and a pass that is waiting is a pass that is not removing.
**Example from this machine.**
A build of a 135-package crate took 85 to 103 seconds from cold and 0.345 s warm
(the measurement record).
A bound shorter than a cold build turns every wait into a skip with extra delay;
a bound longer than it makes the service's five-hour pass wait behind other sessions' builds.
**Pros.**
Nothing skipped for being busy.
**Cons.**
It buys a directory the next pass would have reached anyway,
and it spends the pass's own bound on waiting,
which on this machine is a real loss:
a pass already needs 9.9 hours to judge every profile directory
(`doc/planning/lean-build-dirs.md`,
the units pass bound).

#### C. No lock, with the process scan alone as the proof

**How it works.**
Remove without taking the lock,
relying on the `/proc` scan and on checks before and after the rename.
**What it changes for good.**
Nothing.
**What it gives up.**
The record's arm 4 is exactly this,
and it failed a build:
the sweep judged the folder quiescent because no process held those files at that instant,
then deleted units a running build had already judged fresh.
**Example from this machine.**
Same arm:
the running build printed `Fresh zmij`,
`Fresh itoa`,
`Fresh memchr`,
and then the build failed with `extern location for ... does not exist`.
**Pros.**
None on this machine:
the lock costs one `open` and one `flock` per profile directory.
**Cons.**
It reintroduces a failure already measured,
and the process scan cannot see a unit a build has judged and will link later.

#### D. No lock, and the deletion only between builds, by a rule that reads the lock table

**How it works.**
Do not lock;
instead read `/proc/locks` and the process table,
and remove only when no lock is held anywhere in the tree and no process names it,
re-reading both immediately before each rename pair.
**What it changes for good.**
The cleaner never queues and never blocks a build.
**What it gives up.**
The window between the last read and the rename,
which is microseconds wide and cannot be closed without the lock.
A build that starts inside it links against files the cleaner is moving.
**Example from this machine.**
The lock is a single `flock` on a file that already exists,
so D saves one system call per profile directory (70 in sample 1,
566 in sample 3),
and risks the exact state arm 4 measured.
**Pros.**
No effect on build latency at all.
**Cons.**
An unclosable race for a saving of one system call per directory.

**Ranking:
A > B > D > C**,
because:

- A over B:
  A and B take the same lock,
  and A spends no pass time waiting,
  which matters because the pass over this folder already costs more than its bound;
  a skipped directory is retried a minute later,
  and a stale one is not lost.
- B over D:
  B keeps the proof and pays only in time,
  where D gives up the proof for a saving of one system call per profile directory.
- D over C:
  D reads the lock table and re-checks between renames,
  where C does neither,
  and both fail the same way if a build starts inside the window;
  D's window is smaller and its failure rarer.

### 4. The bar

The bar is the number of days after which a unit is removed.
The measurements above give four candidates on the same samples.

#### A. One day

**How it works.**
Remove a unit whose timestamp is more than 24 hours old.
**What it changes for good.**
The folder stays near one day's worth of builds,
which is the smallest it can be without making every build cold.
**What it gives up.**
The warm cache of the previous working day,
which is what most of this folder is:
147.03 GiB of sample 3's 175.42 GiB,
and 25.48 GiB of sample 1's 27.00 GiB.
**Example from this machine.**
Tree `00/9f3e5b99417829`,
written 0.7 days ago,
loses all 1,857 of its units (2.08 GiB),
and its next build is a cold build of that workspace.
**Pros.**
The most space of any bar that still lets a build finished today stay warm;
it is the bar the owner named.
**Cons.**
It is 14 times a three-day bar's yield on sample 3 and 4 times its daily cold-rebuild cost,
and on sample 2 it removes nothing while still costing the writes decision 1 chooses.

#### B. Three days

**How it works.**
The same rule with a 72-hour bar.
**What it changes for good.**
A tree compiled on Friday survives the weekend.
**What it gives up.**
134 GiB of sample 3's removable units,
and 2 GiB of sample 1's.
**Example from this machine.**
Sample 3:
10.39 GiB removed instead of 147.03 GiB,
and no unit removed from a tree written within a day.
**Pros.**
It keeps every unit a build wrote in the last three days,
which covers a weekend and a tree a person builds in every few days;
the daily cold-rebuild cost drops to nothing on the trees measured here,
where a one-day bar removed 5.25 GiB of units from trees builds wrote to that same day.
**Cons.**
The folder remains several days of builds per tree,
and on this machine that is most of the 3.2 TiB.

#### C. Seven days

**How it works.**
The same rule with a week's bar,
the grace period every other mechanism in `lean` already uses (`GRACE_SECONDS` in `lean_policy.rs`).
**What it changes for good.**
One number in the tool instead of two,
and consistency with the sweep,
the caps,
the toolchains and the images.
**What it gives up.**
140 GiB of sample 3's removable units against a one-day bar.
**Example from this machine.**
Sample 3:
7.27 GiB removed;
sample 1:
20.58 GiB removed.
**Pros.**
A person can predict it from the tool's other numbers,
and it keeps a tree that was built once a week warm.
**Cons.**
It removes so little of the folder that the folder keeps growing,
which is the state the owner suspended the 24-hour rule into.

#### D. No bar, and size only

**How it works.**
Leave age out and let the existing size caps (12 GiB in a checkout,
24 GiB in a host tree) do the bounding.
**What it changes for good.**
Nothing new.
**What it gives up.**
Any bound on a folder of 16,800 trees:
the caps are per profile directory,
and mechanism E evicts oldest-first only over a cap,
so 12,007 ledger-only trees and 4,233 legacy trees of a few GiB each are untouched.
**Example from this machine.**
The tool's own dry run over the fixture base removed nothing under the caps,
and the plan's first pass over this machine reached about 700 of several thousand profile directories in 40 minutes,
which is the cap pass's own scale.
**Pros.**
No new rule at all.
**Cons.**
The folder grew to 3.2 TiB under exactly this arrangement.

**Ranking:
B > A > C > D**,
because:

- B over A:
  B keeps the previous two working days,
  which is where this folder's bytes and a working week's reuse actually are,
  and it removes no unit from a tree written within a day on either sample,
  at the cost of 134 GiB of sample 3's bytes that a one-day bar would take back.
  A one-day bar is not a smaller step than a week,
  it is the one bar that deletes yesterday's work.
- A over C:
  A is what the owner named and it bounds the folder,
  where C removes 7.27 GiB of sample 3 and leaves 168 GiB,
  so the growth the owner suspended the rule over continues.
- C over D:
  C bounds each tree's units by age,
  where D bounds nothing on this folder's shapes.

If the owner wants the day kept as a number the tool prints and a person reads,
B with the day available as `--age-days 1` is expressible and answers both;
that is a combination the questions below ask for separately rather than as one option.

### 5. What becomes of the mechanisms beside it

#### A. The age bar is a third planner in the units pass

**How it works.**
`OlderCompilerSweep` and `SizeCap` already run in one loop over the same profile directories
(`sweep_and_cap` in `lean_run_steps.rs`).
An `AgeBar` planner runs between them:
after the sweep,
before the cap,
so the cap sizes what the bar leaves.
**What it changes for good.**
One pass,
one protocol,
one lock,
one set of log lines,
one recorded position.
**What it gives up.**
Nothing the other two do:
the sweep keeps removing units of an older compiler,
and the caps keep bounding a profile directory.
A folder where the compiler has not changed in a month still has its old units removed,
which is the case the sweep cannot reach and the bar can.
**Example from this machine.**
Sample 3:
the sweep removes 6,705 units (7.27 GiB) and a seven-day bar removes the same 6,705;
a one-day bar removes 132,030 units (147.03 GiB),
of which the sweep would keep 125,325.
Sample 2:
neither removes anything.
**Pros.**
The cheapest change on this page:
one planner and one option,
in a loop that already has five mechanisms and their proofs.
**Cons.**
The units pass grows,
and the pass already costs more than the service's bound:
9.9 hours for every profile directory,
judged at 0.52 s each.

#### B. The bar replaces the older-compiler sweep

**How it works.**
One rule:
remove by age,
whatever compiler wrote the unit.
**What it changes for good.**
One rule to read in the log,
and one number to explain.
**What it gives up.**
The property the sweep has that age does not:
after a toolchain change,
the sweep removes what has no reuse value under the new compiler,
where an age bar keeps it for the whole bar,
or removes it early if the bar is short.
**Example from this machine.**
The 12,486 trees under `toolchain/nightly-2026-11-16/` hold 12,007 empty folders and 479 built ones.
Retiring that toolchain is mechanism A plus the toolchain rotation (`lean_rustup_toolchains.rs`),
and the sweep is what bounded those 479 trees before the pin moved.
**Pros.**
Fewer rules,
and no dependence on parsing the fingerprint's `rustc` field.
**Cons.**
It gives up a rule that works when the bar does not,
and the `rustc` field is already read by the same reader the bar needs.

#### C. The bar reaches only trees, and units keep their two rules

**How it works.**
The age bar is a third idle period in mechanism C:
a tree with nothing written for a day goes.
**What it changes for good.**
Nothing.
**What it gives up.**
The unit granularity,
and mechanism C's evidence rule (a tree with a live workspace is never removed),
which is the rule that cost the second-pass read a Medium finding to get right (`Medium 1`).
**Example from this machine.**
46 trees of sample 1 and 436 trees of sample 3 hold a unit older than a day,
and each of them may be a live workspace.
**Pros.**
One rule over one object.
**Cons.**
It removes live workspaces' caches and contradicts decision 2's ranking.

#### D. Leave the units pass alone and clean only what does not recur

**How it works.**
Retire toolchains,
remove idle trees and records,
keep every unit until its tree goes.
**What it changes for good.**
Nothing;
the units pass keeps its two rules.
**What it gives up.**
Any bound inside a tree whose workspace is alive,
which on sample 3 is 175.42 GiB in 479 trees whose workspaces may all be alive.
**Example from this machine.**
Sample 2's folder,
keyed by the toolchain pinned today,
is exactly this case:
12.96 GiB of units and 26.92 GiB of incremental state that no rule may touch while the toolchain is pinned.
**Pros.**
The smallest change of all:
none.
**Cons.**
The folder grows by every build of every live workspace,
which is what it did to 3.2 TiB.

**Ranking:
A > D > B > C**,
because:

- A over D:
  A answers growth inside live trees at the cost of one planner,
  where D leaves 175.42 GiB of sample 3 and 12.96 GiB of sample 2 with no rule at all.
- D over B:
  D keeps the sweep,
  which removes what has no reuse value after a toolchain change,
  where B trades that for a number that has to be re-chosen at every toolchain change.
- B over C:
  B keeps units as the object,
  which decision 2 ranked first,
  and C gives up mechanism C's evidence rule and removes live workspaces' caches.

### 6. Incremental state: inside the bar or beside it

Incremental state is not part of a unit.
Cargo writes it per crate,
in `<profile>/incremental/<crate>-<hash>/<session>/`,
and a build that finds everything fresh does not touch it,
so no unit-level rule bounds it.
Measured:
2.51 GiB in sample 1,
26.92 GiB in sample 2,
20.52 GiB in sample 3.

#### A. Leave it, and say so in the report

**How it works.**
The bar removes units;
incremental directories are reported as unmeasured for age and untouched.
The existing sweep already removes the incremental directories written before the newest compiler group first ran.
**What it changes for good.**
Nothing.
**What it gives up.**
26.92 GiB of a folder the owner suspended a rule over,
and in sample 2 that is more than the units.
**Example from this machine.**
Sample 2:
12.96 GiB of units and 26.92 GiB of incremental state,
in 79 trees whose every unit is younger than a day.
**Pros.**
It needs no new rule,
and the record's arm 3C measured that losing an incremental folder costs nothing at that moment
(the next build printed `Fresh` for every unit and finished in 53 ms).
**Cons.**
The largest single category of bytes in the current toolchain's folder stays unbounded.

#### B. Extend the bar to an incremental directory whose own write is older than the bar

**How it works.**
The same planner,
one more entry kind:
an incremental directory whose mtime is older than the bar is claimed with the units.
`lean`'s planner interface already returns incremental directories beside units (`Removals`),
and the sweep already uses that field.
**What it changes for good.**
The bar bounds both categories with one number.
**What it gives up.**
The next recompile of a crate in a tree that is otherwise used is slower,
which is the cost arm 3C could not see at the moment of deletion.
It also risks arm 3C's neighbours:
the record's arm 5 deleted 18 files inside incremental sessions that were newer than its marker,
and nothing observable changed,
but that is one tree's evidence.
**Example from this machine.**
Sample 2:
26.92 GiB in 445 directories,
none of them older than a day today,
so the rule would remove nothing there today and would bound it tomorrow.
**Pros.**
One number,
two categories,
and the biggest bytes in the newest folder.
**Cons.**
An incremental session is not a unit and has no fingerprint,
so age is its only evidence,
and it is the one kind whose deletion cost is deferred rather than immediate,
which makes a wrong removal invisible until a later recompile.

#### C. Give incremental state the size cap alone

**How it works.**
Leave age out of it and let mechanism E's cap evict it oldest-first when a profile directory is over its cap.
**What it changes for good.**
Nothing new;
the cap already evicts incremental state.
**What it gives up.**
Any bound below 24 GiB per host profile directory:
sample 2's 26.92 GiB is spread over 38 trees and 43 profile directories,
so no profile directory here is over its cap.
**Example from this machine.**
The tool's own cap pass over the fixture removed nothing,
and over the real folder the caps have never bound here
(the plan's measured picks set them at one and a half times the largest measured profile directory).
**Pros.**
No new rule.
**Cons.**
The category grows until one profile directory crosses 24 GiB,
and then the cap evicts the newest-compiler state the tree needs.

**Ranking:
A > C > B**,
because:

- A over C:
  A names the gap and leaves it,
  which a person can act on,
  where C implies the caps bound it and on this folder they do not.
- C over B:
  C removes nothing and reports what it keeps,
  where B spends a deferred cost that the record measured only once and only as zero.

If the owner takes B,
the measurement record's arm 3C and arm 5 are the whole evidence for its safety,
and a first pass at a bar with a dry run beside it would be the check.

### 7. What a person can read afterwards

#### A. The journal line only, as today

**How it works.**
Each removal writes one line to standard error,
which under the service lands in `journalctl --user --unit=cargo-shadow-lean.service`:
the unit or directory,
its paths,
its compiler,
its last invocation,
the rule and its reason,
and the proof.
**What it changes for good.**
Nothing.
**What it gives up.**
A record that outlives the journal's retention and that a person can read without a `journalctl` bound
(the rules here bound every journal read because one unbounded read took over eight minutes).
**Example from this machine.**
The lines the tool writes today are built from this format string in `lean_unit_removal.rs`:
`removed unit {} ({} paths, compiler {}, last invoked {}): {}; proof: {}`,
filled with the unit's label,
its path count,
its compiler,
its last invocation time,
the rule that removed it,
and the proof.
**Pros.**
It exists,
and it carries the proof.
**Cons.**
A pass that removes 132,030 units writes 132,030 lines,
which is not something a person reads,
and nothing says which bar removed what across passes.

#### B. A per-pass record in the tool's state directory

**How it works.**
Write one file per pass under the state directory `lean` already uses for its progress,
with the pass's start and end,
the bar,
the rules,
and one line per removal,
at 0600,
and a retention of the last few passes.
A dry run writes a record too,
marked as one.
**What it changes for good.**
A person can answer "what went,
when,
and why" without the journal,
and can set a real pass's removals beside the dry run's over the same range,
which is what the decision record's own note plans to do before switching the service on.
**What it gives up.**
Disk in the state directory,
and one more file whose shape a later version must keep or migrate.
**Example from this machine.**
The decision record's dry run before the service was switched on was kept only as a terminal transcript:
1,382 of 16,646 trees judged and 37 removed (21.15 GiB).
A record per pass would have kept that comparison readable a day later.
**Pros.**
It is the smallest thing that answers "what went and why" after the fact,
and it makes a dry run comparable to the pass that follows it.
**Cons.**
A new file shape to keep,
and 132,030 lines per pass is a file a person still cannot read;
so a record must summarise per tree and per rule,
and keep the per-unit lines only for a bounded sample.

#### C. Both, with a summary a person reads first

**How it works.**
B's record,
whose first section is per tree and per rule (units,
bytes,
the bar,
the reason),
and whose second section holds the per-unit lines,
capped at a stated count per tree.
**What it changes for good.**
A single file per pass that a person can open and that a diff between two passes can be read in.
**What it gives up.**
The completeness of the per-unit lines when the cap is reached,
which the record must say it reached.
**Example from this machine.**
Sample 3's one-day pass would name 436 trees and 132,030 units;
per tree the summary is a line each,
which is a page,
and the per-unit lines are a sample with a stated cap.
**Pros.**
Answers both questions at a size a person can read.
**Cons.**
Two shapes in one file,
and a cap a reader must notice.

**Ranking:
C > B > A**,
because:

- C over B:
  C keeps B's coverage and adds the per-tree summary without which 132,030 lines answer nothing,
  and the cost is one stated cap.
- B over A:
  B is the first thing that outlives the journal,
  and A cannot answer "which bar removed what" at any size.

## How each option meets the four failures

Failure 1,
a build running while the deletion lands:

- Decision 3 A:
  met for every cooperating build,
  because the cleaner holds the same lock the build takes before it computes any fingerprint,
  and a build that meets it waits and then builds against what is left.
- Decision 3 B:
  met,
  at the cost of the pass waiting.
- Decision 3 D:
  met only down to the race between the last check and the rename.
- Decision 3 C:
  not met;
  it is the measured failure.
- Decision 2 A:
  makes the window harmless as well,
  because a unit's fingerprint and outputs leave together,
  so a build that raced would find the unit absent and rebuild it,
  never link against half of it.

Failure 2,
a build script's output gone while its fingerprint stays:

- Decision 2 A:
  cannot occur,
  because both halves leave in one rename pair under one lock.
- Decision 2 B:
  cannot occur either,
  since the whole tree goes.
- Any option that removed `out/` alone would reproduce it,
  and none here does.

Failure 3,
a tree copied from another:

- Every option of decision 2 removes that copy's units on the pass after it is made,
  because the wrapper keeps the origin's file times,
  so the copy's units are as old as the origin's.
  What differs is what can be done about it:
  - decision 1 B makes the copy's units young again the first time a build uses them,
    so one build in the copy protects them,
    and a copy nobody builds in is exactly the one nothing needs;
  - a rule that exempts a tree whose own ledger was written within the bar would protect the copy at its creation,
    and nothing in this proposal provides it:
    the wrapper keeps every file's time,
    so a copy's ledger is as old as its origin's,
    and this round found no timestamp in a build tree that says when the tree was made.
  Whatever is chosen,
  the first pass after a copy is the pass that decides whether copies are warm,
  and the record of that pass (decision 7) is where a person would see it.

Failure 4,
a test binary a runner is about to start:

- No option here closes it.
  The process scan sees what is held,
  and `cargo nextest` holds nothing between starting tests.
  What the options change is how often it can happen:
  a bar of a day removes the units of trees builds wrote to today (5.25 GiB in 39 trees of sample 3),
  which are the trees a runner is likeliest to run in;
  a bar of three days removes none of those.
  The README's own remedy stands:
  run the tests before a second build of the same workspace,
  or give that build its own build folder.

## The questions for the owner, in the order they must be answered

Each question's recommended option is the ranking's first,
and each says what a yes leaves undecided.

1. **What does "not built for a day" read?**
   Recommended:
   B,
   the unit's last use through cargo's `mtime-on-use` experiment,
   falling back to A wherever a build does not set it.
   A yes leaves undecided:
   whether the shadow sets `unstable.mtime_on_use` in the Cargo configuration it causes to be read,
   or passes `-Z mtime-on-use` to the child cargo only,
   and whether the experiment's stability is acceptable on a machine that is on nightly anyway.
   A no,
   with A,
   leaves undecided nothing here,
   and makes every later bar a bar over last build rather than last use.

2. **What is removed together?**
   Recommended:
   C,
   one unit whole by age,
   and whole trees only by mechanism C's existing evidence.
   A yes leaves undecided:
   what the report must say when a unit's paths are partly gone already (a killed earlier pass),
   and whether a partly removed unit is retried or reported.

3. **Which lock,
   and what does a build that meets the cleanup do?**
   Recommended:
   A,
   the three lock files of the profile directory taken without waiting,
   and a busy directory skipped and retried.
   A yes leaves undecided:
   how many passes a directory may be skipped before the report says so,
   and whether a skip counts against the pass's bound.

4. **What is the bar?**
   Recommended:
   B,
   three days,
   with the day available as an option a person can pass on one run.
   A yes leaves undecided:
   which number the service's own invocation uses,
   and whether a change of the bar is a release note or a configuration value.

5. **What becomes of the mechanisms beside it?**
   Recommended:
   A,
   the age bar as a third planner in the units pass,
   between the older-compiler sweep and the size caps.
   A yes leaves undecided:
   whether the sweep should stay at its seven-day grace while the bar is three days,
   and whether a profile directory's report sums the two rules or keeps them apart.

6. **Does the bar reach incremental state?**
   Recommended:
   A,
   leave it,
   and report what is kept.
   A yes leaves undecided:
   what bounds 26.92 GiB of incremental state in the folder the tool measures as the live one,
   and whether a later release takes option B on the record's arm 3C and arm 5 as its evidence.

7. **What can a person read afterwards?**
   Recommended:
   C,
   a per-pass record with a per-tree summary first and per-unit lines under a stated cap.
   A yes leaves undecided:
   how many passes are kept,
   where the record lives,
   and whether a dry run's record is written at all.

8. **What happens to the 12,007 ledger-only trees?**
   Not asked above,
   and it needs an answer before the first pass is read,
   because a pass that judges them spends its bound on 12,007 directories that hold nothing to remove.
   Recommended:
   leave them to mechanism C's twenty-one-day unidentified rule,
   and say in the report how many were judged.
   A yes leaves undecided:
   whether the shadow should stop leaving a ledger in a folder it has built nothing into.

The owner's answer of 2026-11-28 said the proposal should come "under cargo's own lock".
Decisions 1 to 7 are that lock's neighbours,
and decision 3 is the lock itself.

## What was not measured

- No unit was removed on the real folder,
  so the pass's cost in a real removal is not measured;
  the plan's figures (0.71 s per tree,
  0.52 s per profile directory) are the only ones.
- The cost of a rebuild a bar causes was not measured for any real crate:
  the measurement record's factors (29 to 35 times warm for a toy workspace,
  roughly 250 to 300 for a 135-package crate) are the whole of it,
  and none of them was taken on a tree a bar had emptied.
- Whether a copied tree's units actually validate in their new workspace was not run;
  it rests on cargo's source (a path source hashes relative to the workspace root)
  and on the wrapper's own record that it keeps times so that cargo will reuse the copy.
- Whether `-Z mtime-on-use` writes anything outside the fingerprint hash file in a larger workspace,
  and what it costs on a build of 155,304 units,
  was not measured;
  the probe was one unit in a toy workspace.
- The 624 unreadable units of sample 3 and the 10 of sample 2 were counted,
  not diagnosed.
- Incremental state's own age was not measured per directory,
  only its bytes;
  the bar in decision 6 would read a mtime whose meaning (creation or last session) was not established.
- No scan covered the whole folder:
  the three samples are 147,
  79 and 479 trees of 16,800,
  and the folder-wide figures this page quotes (16,800 trees,
  3.2 TiB,
  35,272,159 inodes) are listings and `df`,
  not measurements of units.
- The GiB figures are allocated bytes,
  not freed disk;
  where trees share extents,
  deleting one copy frees nothing and was not measured.
- No probe ran a container's cargo against a lock the host holds;
  that rests on the plan's probe of 2026-11-04.
- The service's own journal was not read,
  and no unit of the service was started.
- No pass was run beside a concurrent build,
  so what a skipped directory costs across a series of passes is not measured;
  the plan's 0.52 s per profile directory and its five-hour bound are the only figures.
- Whether the wrapper's copy of a host build tree reuses its units was not observed in a copy this round read;
  it rests on cargo's source and on the wrapper's own stated reason for keeping times.

## The outside sources, with their links

Cargo at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)` reports.
Each link is to the passage this page cites.

- The build directory's lock,
  and the words about blocking:
  [src/compiler/layout.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L261-L290)
  and [its doc comment](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L225).
- `flock`,
  the message a contended attempt prints,
  and the shim over `File::lock`:
  [src/util/flock.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/util/flock.rs#L418-L445)
  and [the shim](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/util/flock.rs#L499-L506).
- The order a build takes the lock and then computes fingerprints:
  [src/compiler/build_runner/mod.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/mod.rs#L169-L195)
  and [the layout it prepares](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/mod.rs#L436).
- What a build writes,
  the timestamp file,
  the rewind,
  the truncation,
  and the fresh no-op:
  [the fingerprint files](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L140-L144),
  [the rewind](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L251-L258),
  [the truncation](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L549-L556),
  [the write](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1970-L1988)
  and [the fresh arm](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L503).
- `mtime-on-use` in the code and in the book:
  [the mtime write](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L2020-L2028)
  and [the unstable reference](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/doc/book/src/reference/unstable.md#L174-L183).
- The unit directory's file names and the per-unit lock path:
  [src/compiler/build_runner/compilation_files.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L318-L329),
  and the package-id hash a copied tree relies on at
  [the same file](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L975-L980)
  and [src/workspace/source_id.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/workspace/source_id.rs#L567-L579).
- Garbage collection reaching only the global cache:
  [src/workspace/gc.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/workspace/gc.rs#L282-L286).
- `cargo clean` without a spec taking no lock,
  and `cargo clean -p` taking one:
  [src/ops/cargo_clean.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/ops/cargo_clean.rs#L128-L139)
  and [the package clean](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/ops/cargo_clean.rs#L201).

`cargo-sweep` at `94a7cf012d40d314896c0fa6986132b0a1e931ba`,
the head of its `master` branch on 2026-11-28:

- The age judgement by access time:
  [src/fingerprint.rs](https://github.com/holmgr/cargo-sweep/blob/94a7cf012d40d314896c0fa6986132b0a1e931ba/src/fingerprint.rs#L109-L122).
- The directory it reads,
  which is `cargo metadata`'s target directory:
  [src/main.rs](https://github.com/holmgr/cargo-sweep/blob/94a7cf012d40d314896c0fa6986132b0a1e931ba/src/main.rs#L63).

## What this page's figures rest on

- Cargo's behaviour rests on its source at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
  the commit the installed `cargo 1.102.0-nightly` reports,
  and on the four probes of a toy workspace in a scratch folder of this round:
  the lock's name and blocking behaviour,
  the empty write of a fresh build,
  the single write of `mtime-on-use`,
  and the unit directory's file names.
- The unit and tree counts,
  the GiB figures and the bar results rest on three read-only scans of
  `/home/user/.cargo/build` and on one hand-made build base,
  each with the script and the command recorded in this round's report.
  The script's rules are stated under "What a bar would remove,
  measured" so that a reader can re-implement them.
- The tool's own numbers rest on two dry runs of the installed `cargo-shadow lean run --dry-run --only units`
  against a `CARGO_HOME` of this round's own,
  one over a mixed base of this machine's checkouts and the hand-made base,
  and one over that base alone.
- The wrapper's copy behaviour rests on its own module documentation and on the plan's measurement of three identical-looking trees.
- Nothing here rests on a stand-in for another program's output.
