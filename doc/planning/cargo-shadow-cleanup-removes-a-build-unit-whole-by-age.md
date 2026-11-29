# A cleanup removes a build unit whole once it was not built for a day

Status:
unapproved and non-final.
The owner declares completion.
This page proposes;
it decides nothing.
No code was changed for it,
no build of any repository package was run,
and nothing in a build folder was deleted or written.

What followed the first text of this page:
a gate read at `main` `4453b51eb0`,
made on 2026-11-28 between about 21:15 and 21:40
by a reader of the same model vendor as the session that coordinated the work,
so a second pass and not an independent review.
It found **4 High**,
**11 Medium** and **10 Low** findings,
and its verdict was that the page was not ready to be put to the owner.
Its text is
`/home/user/temp/agent/gate-read-of-the-proposal-that-cargo-shadow-removes-a-build-unit-whole-by-age-2026-11-28/keep/review.md`,
which expires a day after its last change,
so what this text relies on from it is restated here in this page's own words.

What this text is:
the proposal revised against that read,
kept unapproved and non-final.
Its four High findings are answered where the text they concern sits:
what happens to a unit another unit still links against is now decision 3;
the tree this page calls its example is named for what it is,
and the sentence it contradicted is corrected;
the reader's field and the `mtime-on-use` write are two different files,
and decision 1 says so;
and the bar's decision is restated from the samples as they are,
with its ranking withdrawn where the samples cannot order it.

Another read follows this text.
No decision in this page has been taken,
by anyone,
at any point.

What was done,
between the two texts:
the machine's build folder was measured read-only over three bounded samples (the earlier text's measurement,
2026-11-28);
cargo's own source was read and fetched again at the commit the installed cargo reports,
and `cargo-sweep`'s at the commit this page cites;
four probes of a toy workspace measured what a build writes,
what a fresh build writes,
and what a build does when another process holds its lock (the earlier text's probes);
two directories and a handful of files of one named tree were listed and `stat`ed,
read-only (this revision);
and one fixture of this revision's own measured what two age readings do to a file (this revision).
What is open is under "The questions for the owner" and "What was not measured".

Date of the revision:
2026-11-28T22:00:41-05:00,
the clock's reading when this text was assembled.

What followed this revision:
a second gate read,
whose verdict is that the page is still not ready to be put to the owner.
Its findings stand,
in the reader's words and not yet applied,
under the heading "What the second gate read found in this revision,
not yet applied".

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

> what "not built for a day" reads,
> which lock is taken and what a build that meets it does,
> and what happens to a unit another unit still links against are the proposal's to state and the owner's to accept.

Those three are this page's to lay out and the owner's to answer.
The first is decisions 1 and 2,
the second is decision 5,
and the third is decision 3.
This page adds seven more that the measurements and the read raise:
what is removed together (decision 4),
what the bar is and whether it is also a per-run option (decisions 6 and 7),
what becomes of the mechanisms `lean` already has (decision 8),
whether the bar reaches incremental state (decision 9),
what a person can read afterwards (decision 10),
and what the pass does about the trees that hold nothing but a ledger (decision 11).

## What this machine's build folder holds today

Read on 2026-11-28 from the folder's own listing and from `df`,
between 20:18:31-05:00 and 20:21:31-05:00:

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
and they cost the units pass one listing of the tree and one probe for a lock file,
which is not a judgement and removes nothing
(`profile_dirs_of` returns nothing for a tree without a lock file,
`lean_build_trees.rs:200-227`;
`unit_profiles` lists profile directories only,
`lean_run/unit_profile_listing.rs:44-65`).
What they cost the pass is measured nowhere,
and decision 11 is about them.

Three samples were read for the numbers this page uses.
Each sample's rule is under "A bar's removals,
measured".

## What a build unit is, here

On this machine cargo 1.102.0-nightly writes one directory per unit:

```text
<base>/[toolchain/<toolchain>/]<xx>/<key>/<profile>/build/<package>/<unit-hash>/{fingerprint,out}/
```

Measured,
in the toy workspace the earlier text built,
the unit directory of a single binary holds:

```text
fingerprint/bin-toy-app        the fingerprint hash as sixteen hex digits
fingerprint/bin-toy-app.json   the fingerprint itself
fingerprint/bin-toy-app.timestamp  the time the build started, in its mtime
fingerprint/dep-bin-toy-app    the dep-info file, its mtime rewound to that start
fingerprint/output-bin-toy-app the compiler's messages, replayed when the unit is fresh
out/toy_app                    the executable
out/toy_app.d                  rustc's dep-info
```

Each of those five fingerprint files has its place in cargo's source:
the hash and the JSON are what `write_fingerprint` writes
(`src/compiler/fingerprint/mod.rs:1970-1988`),
the timestamp file is the fingerprint name with `.timestamp` added
(`src/compiler/build_runner/compilation_files.rs:318-321`),
the dep-info's rewind is at `src/compiler/fingerprint/mod.rs:251-258`,
and `output-<kind>-<name>` is `message_cache_path`
(`src/compiler/build_runner/compilation_files.rs:362-365`),
not a record of which files the unit wrote.

`invoked.timestamp` exists too,
in the units a cargo of this machine's older nightlies wrote,
and this cargo names the file `<kind>-<name>.timestamp` instead.
The example tree is the copy this page's section on a copied tree stands on,
and it holds both shapes of name in one unit's fingerprint directory:
`invoked.timestamp` beside `lib-zerovec`,
`lib-zerovec.json` and `dep-lib-zerovec`.
`lean`'s reader looks for `invoked.timestamp`,
and falls back to the first `*.json` file in the fingerprint directory,
sorted by name,
when it is absent
(`compiler_in`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:147-163`),
which on a unit this cargo wrote is the fingerprint JSON,
written when the build finished.
So the age `lean` reads today is the finish of the last build that wrote the unit,
within a few milliseconds.

In Cargo's older layout the unit is not one directory:
it is `.fingerprint/<package>-<hash>/`,
`build/<package>-<hash>/`,
and every `deps/<name>-<hash>.*` file with the same hash.
`lean`'s reader already groups those into one unit
(`read_old_layout`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:222-259`),
which is what lets a cleaner express "remove a build unit whole" in both layouts today.
In the new layout the unit is one path,
`build/<package>/<hash>/`
(`read_new_layout`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:269-311`).

## What cargo does with a build directory's lock

From cargo's source at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)` reports:

- A build takes an exclusive lock on `<build-dir>/<profile>/.cargo-build-lock`
  when it builds its output layout,
  before it computes any fingerprint,
  and holds it until that layout is dropped,
  which is the end of the build
  (`src/compiler/layout.rs:261-296`,
  `open_rw_exclusive_create(".cargo-build-lock", ...)` at `:272-276`).
  The order is visible in the build's own code:
  `BuildRunner::compile` prepares the units,
  and so takes the lock,
  at `src/compiler/build_runner/mod.rs:179`,
  through `prepare_units` at `:417` and `Layout::new` at `:436`,
  and computes the fingerprints in the loop after it at `:192-195`.
  `compile` takes `mut self` (`:169`),
  so the layout,
  and with it the lock,
  drops when `compile` returns,
  before any test of the same run starts.
  The function's own doc says,
  "will block if the directory is already locked" (`src/compiler/layout.rs:225`).
- The lock is `flock`:
  the shim calls `File::lock` and `File::try_lock`
  (`src/util/flock.rs:494-506`),
  and a contended attempt prints `Blocking waiting for file lock on build directory`,
  and then blocks
  (`src/util/flock.rs:418-445`).
- `-Zfine-grain-locking` makes it a shared lock instead,
  and only where the caller does not demand it exclusively
  (`src/compiler/layout.rs:264-271`),
  and a directory on an NFS mount is not locked at all
  (`src/compiler/layout.rs:261-262`).
  Neither applies here:
  the unstable setting is not configured,
  and the folder is local ZFS.
- Two more locks belong to the target directory,
  not the build directory:
  `<target-dir>/<profile>/.cargo-lock`,
  taken shared,
  and `.cargo-artifact-lock`,
  taken exclusively and only when the caller asks for it
  (`src/compiler/layout.rs:284-305`).
  `.cargo-lock` is there to exclude an older cargo that does not take `.cargo-build-lock`
  (`src/compiler/layout.rs:284-286`).
  A full `cargo clean` takes no lock at all and removes both the artifact and build directories
  (`src/ops/cargo_clean.rs:126-139`);
  `cargo clean -p` asks for both locks and therefore waits for a running build
  (`src/ops/cargo_clean.rs:201`).
- The granularity is the profile directory,
  never the unit.
  A build of `debug` does not lock `release`,
  and two builds of the same profile serialize.
  A path for a per-unit lock exists in this version's source
  (`src/compiler/build_runner/compilation_files.rs:324-329`),
  and the earlier text's round found no build path that takes it in the sources it read;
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
  200 non-blocking `flock` attempts on the same file,
  taken 20 ms apart,
  were refused twice,
  and accepted in the other 198.
  What that shows is that the lock was held at some moment inside the four seconds the attempts cover,
  and that it was not held at every moment of them;
  the attempts say nothing about how long one unit's compile holds it,
  and this page uses no figure for that.
  The source reading under "What cargo does with a build directory's lock" is what says the lock is held for the whole of `compile`.

Consequence for this page:
a cleaner that takes this lock excludes every cooperating build of that profile directory,
and a build that meets the cleaner's lock waits and then builds against whatever the cleaner left.
Waiting breaks nothing;
the measurement record's arm 4 breaks a build because a deletion ran without the lock
(`doc/troubleshooting/cargo-and-a-build-folder-a-cleanup-by-age-has-partly-emptied.md`,
"Arm 4").

## What cargo writes when it builds, and when it finds a unit fresh

From the same source:

- When a unit is out of date,
  cargo truncates the fingerprint hash file first,
  then writes the hash and the JSON after the unit's work finishes
  (`src/compiler/fingerprint/mod.rs:1970-1988`,
  `write_fingerprint`;
  `src/compiler/fingerprint/mod.rs:549-556`,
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
  updates the mtime of the unit's fingerprint hash file every time the unit is used,
  and the documented purpose is "to make it easier for tools like cargo-sweep to detect which files are stale"
  (`doc/book/src/reference/unstable.md:174-183`;
  `src/compiler/fingerprint/mod.rs:2016-2028`).
  The touch is `paths::set_file_time_no_err(old_hash_path, t)` at `:2027`,
  and it happens before the comparison,
  so a dirty unit's hash file is touched and then truncated and rewritten.
  The file it touches is `<fingerprint>/<kind>-<name>`,
  the extensionless hash file,
  never the `.json`,
  the `.timestamp`,
  the dep-info or the message cache.
  The book also says the config flag "is ignored by stable" (`doc/book/src/reference/unstable.md:181-183`),
  so on a stable toolchain the configuration route writes nothing
  while `-Z mtime-on-use` on the command line is an error.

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
the same unit reads as an hour old,
and so does every dependency unit of the same build,
because cargo checks every unit of the dependency closure,
each through `fingerprint::prepare_target` (`src/compiler/mod.rs:243`)
before it recurses into that unit's own dependencies (`:286-291`).

## What a removed unit does to the units above it

This is the fact the owner's answer names and leaves open,
and it is not a broken build but a cost.

- A unit's fingerprint records its dependencies:
  `deps: Vec<DepFingerprint>` (`src/compiler/fingerprint/mod.rs:599-611`),
  each entry carrying the dependency's crate name and its whole fingerprint (`:1411-1437`),
  and the JSON is written with the rest of the fingerprint (`:1970-1988`).
  So the relation between a unit and the units above it is readable from the files a build leaves,
  per profile directory,
  without asking cargo anything.
- The dependant goes stale when a dependency's fingerprint differs
  (`DirtyReason::UnitDependencyInfoChanged`,
  `src/compiler/fingerprint/mod.rs:1225-1229`),
  when a dependency's own filesystem status is stale
  (`FsStatus::StaleDepFingerprint`,
  `:1294-1310`),
  and when a dependency was built after the dependant
  (`FsStatus::StaleDependency`,
  `:1316-1330`).
  A removed dependency unit is rebuilt,
  and its dep-info file's mtime is rewound to the start of that rebuild
  (`:251-258`),
  which is later than the dependant's own,
  so the dependant is rebuilt in turn.
- Measured,
  in the measurement record's arm 2:
  three dependency unit folders were deleted whole,
  the binary stayed,
  and the next build printed `Dirty bin-prints ...: info of dependency 'build-script-writes-a-constant' changed`,
  and compiled the binary again.
  Cost:
  279 ms against 30 to 60 ms warm,
  a factor of 5 to 9,
  and the build succeeded at exit 0.

What that means for a bar:
the units a bar reaches first are the ones nothing rewrites,
which on this machine are the registry crates,
and every unit above one of them in the same tree is rebuilt the next time that tree is built.
The cost is paid per tree and per bar,
not once for the folder:
a rebuilt unit is young for a bar and old again after it.

## What cargo's own cleanups remove, and what `cargo-sweep` reads

- Cargo's garbage collection removes only the global cache.
  `Gc::gc` runs the global cache tracker,
  and its comment says the rest is not built yet,
  "In the future,
  other gc operations go here,
  such as target cleaning" (`src/workspace/gc.rs:282-288`).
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
  (`src/main.rs:63-67`,
  `is_cargo_root`),
  which on this machine is the package's `target/`,
  and it judges a unit's age by the **access** time of the files in `.fingerprint/<package>-<hash>/`,
  taking the newest of them
  (`src/fingerprint.rs:109-123`,
  `last_used_time`,
  which calls `accessed()`).
  Two things follow.
  The base is mounted `noatime`,
  so a file that was created and never rewritten has an access time equal to its modification time;
  a file cargo rewrites in place keeps its creation time as its access time,
  which is older than its modification time,
  so the two times agree only for a file written once.
  And a tool judging by access time cannot tell a file read a minute ago from one never read at all.
  Its target directory holds only final artifacts under this machine's configuration,
  so an age bar there removes nothing that costs a rebuild.

## The four ways a deletion inside a build folder breaks something

Two are measured and recorded;
two come from the earlier text's reading of the sources.

1. **A build running while the deletion lands.**
   The measurement record's arm 4:
   a deletion that did not take the lock removed the unit folders of three dependencies
   that the running build had already judged `Fresh`,
   and the build failed with exit 101 and three lines of "extern location for `zmij` does not exist",
   naming files rather than sources.
   The next build succeeded.
   The deletion in that arm removed whole unit folders,
   so this failure is not one a unit-granular removal avoids;
   what avoids it is the lock of decision 5.
2. **A build script's output folder gone while its fingerprint stays.**
   Arm 3D:
   cargo does not re-run a build script whose fingerprint still matches,
   so every later build fails with "couldn't find file `<build-dir>/.../out/generated_constant.rs`"
   until that unit's `fingerprint/` folder is deleted.
   Removing a unit whole cannot produce this state,
   because the fingerprint and the outputs leave together:
   in the new layout the unit is one path,
   and in the old layout the fingerprint directory is the first path claimed,
   so a half-claimed unit leaves outputs without a fingerprint,
   which is the state arm 3B measured cargo to rebuild from (`DirtyReason::FreshBuild`).
3. **A tree the wrapper copied from another.**
   The wrapper clones a workspace's build state and keeps every file's time
   (`package/git-policy/cli/src/native/repair/package_repair_tree_clone.rs:1-20`,
   "modes and times kept",
   and its reason:
   "Cargo decides what is fresh from file times,
   so the clone keeps them").
   It sets mode and times on each file it places (`package_repair_tree_clone_placing.rs:91-100`),
   and only modes on directories (`package_repair_tree_clone_walk.rs:230-257`),
   so a copy's files carry the origin's modification times and the copy's status-change and birth times,
   and a copy's directories carry the copy's own times.
   The copy's units are usable in the new workspace as far as the wrapper's own record goes,
   which says the state "is reused by the new worktree's registry and git dependencies"
   and does not say that every unit of the origin validates in the copy;
   cargo hashes a path source relative to the workspace root
   (`src/workspace/source_id.rs:562-579`,
   called from `hash_metadata`,
   `src/compiler/build_runner/compilation_files.rs:974-980`),
   which is why a copy's unit hashes are the origin's.
   An age bar run over such a copy deletes exactly the units the copy was made to keep,
   at the first pass after the copy,
   and nothing tells the person who made it.
   The second-pass read of `0.1.5-alpha.20` found the neighbouring case for whole trees:
   a copy's lead can still name a file inside its origin.
4. **A test binary a runner is about to start.**
   `cargo nextest` lists the test executables and then starts them,
   holding no build lock between runs,
   and the cleaner's process scan sees only what is held now.
   The plan names this exposure and what protects it today:
   "Readers that do not take the lock (a test runner executing a binary from `deps/`,
   nextest) are protected only by the grace period and by sweeping older-compiler units"
   (`doc/planning/lean-build-dirs.md:1089-1094`),
   and both planners keep every unit invoked within the seven-day grace
   (`lean_sweep_plan.rs:81-85`,
   `lean_size_caps.rs:120-127`).
   The crate's README records the measured failure:
   26 of 30 tests passed and four failed,
   each with `[double-spawn] failed to exec ... No such file or directory`,
   when a build relinked the binaries under a run.

A removal of one unit,
under the profile's lock,
with a process scan,
answers 1 through the lock of decision 5 and 2 through the unit granularity of decision 4.
It answers 3 only if something else keeps a fresh copy's units (decisions 1,
2 and 4),
and 4 only by luck of timing,
unless the unit's hash file was touched by the build that listed the binaries (decision 1 B)
or the bar is longer than the gap between a test binary's last build and its next run (decision 6).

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
  (the earlier text's first attempt lost every unit to that,
  and reported 1,729 unreadable units in four trees).
- **A planner interface** with two implementations,
  the older-compiler sweep and the size caps
  (`lean_sweep_plan.rs`,
  `lean_size_caps.rs`),
  driven by one loop over the profile directories
  (`sweep_and_cap` in `lean_run_steps.rs:142-200`).
  An age bar is one more planner in that loop.
  Both existing planners read a unit's `invoked` time already,
  against the seven-day grace
  (`lean_sweep_plan.rs:81-85`,
  `lean_size_caps.rs:120-127`);
  what the tool lacks is a planner whose rule is an age alone.
- **A lock probe** that opens every one of `.cargo-build-lock`,
  `.cargo-artifact-lock` and `.cargo-lock` that exists in the profile directory,
  takes each exclusively and without waiting,
  and refuses a directory that is busy,
  has a waiter queued in `/proc/locks`,
  cannot be locked,
  or has none of the three
  (`lean_lock_probe.rs:48-53` and `:150-200`;
  `lean_guard.rs:103-142`).
  In a host build tree only `.cargo-build-lock` exists
  (the listing of the example tree's `debug/`,
  under the section on a copied tree),
  so what protects a host tree is the build lock,
  and the other two names protect a profile directory under a target directory.
- **A process scan** over `/proc`,
  by path,
  by resolved path,
  and by device and inode across mount namespaces
  (`lean_proc_scan.rs`).
- **A removal protocol** that classifies,
  takes the locks,
  classifies again under them,
  claims each path into a trash directory by an atomic rename that never replaces,
  re-checks device and inode,
  releases the locks,
  and only then deletes,
  with the trash swept at the start of the next pass
  (`lean_unit_removal.rs:320-415`,
  `lean_removal/`).
  The guard is held across the second read,
  the trash sweep and every claim,
  and dropped before the deletes (`lean_unit_removal.rs:349-379`).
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
  one line per removal to standard error,
  and therefore into the service's journal
  (`lean_unit_removal.rs`,
  `lean_run_report.rs`).
- **A recorded position** so a long pass continues where it stopped,
  and a skipped directory is part of what a pass judged,
  so it is retried only when the cycle comes round to it again
  (`lean_progress.rs`;
  `lean_run/mechanism_dispatch.rs:114-146`,
  where `judged` counts every profile directory the loop passed).
  A dry run never moves it.

What it does not have:
any planner that removes by an age alone,
any option that names a bar,
and any record of a pass that outlives the journal entry.

## A bar's removals, measured

Three samples,
each read with a script of the earlier text's round that enumerates trees,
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
one new-layout unit) the tool's own dry run printed `would remove 1 units and 1 incremental directories (0.07 GiB)`,
and the script reported 52,674,560 bytes of unit and 21,067,776 bytes of incremental state,
which is the same 0.07 GiB with the same two entries.
The tool was pointed at that base by a `CARGO_HOME` of the earlier round's own,
never at the real one.

Every scan ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
at `IOWeight=1`,
`CPUQuota` at most 100 percent,
under `nice` and `ionice --class=idle`,
with a wall-clock budget inside the script and `RuntimeMaxSec` around it.
No tree outside the named samples was read,
and nothing was deleted.

Two figures carry a caveat that applies wherever they appear in this page.

- **A tree "written to within a day"** is the script's own measure:
  the newest modification time of the tree directory,
  its profile directories,
  the directories inside a profile,
  and every unit's fingerprint directory,
  within a day of the scan
  (`read-units-and-ages.ts:341-381`).
  It reads directory times as well as file times,
  and a copied tree's directories are made by the copy,
  so **a copy counts as written today although its units may be a week old**.
  The measure says a directory was made or written,
  never that a build ran there.
  Every figure that names such a tree carries this caveat at the figure.
- **A GiB figure** is allocated bytes of the paths named,
  counted once per inode within a sample,
  not the disk a deletion frees.
  Where trees share extents (a snapshot or a reflink copy),
  deleting one tree's copy frees nothing,
  and the figure overstates the disk that comes back.
  The plan's own measurement of the host base found 247 GiB exclusive of 1,251 GiB in the first 770 trees
  (`doc/planning/lean-build-dirs.md`,
  the paragraph on what a pass frees).

### Sample 1: two shard buckets of the whole folder

The sample is every tree under the shard directories `00` and `01` of both layouts:
`/home/user/.cargo/build/00`,
`/home/user/.cargo/build/01`,
and the `00` and `01` shards of every toolchain folder.
A shard is the first two hex digits of the workspace key,
so a shard is a hash bucket over workspace paths and not a choice by size or age,
and the choice of the first two buckets is arbitrary.
147 trees of the folder's 16,800,
one bucket and nothing beside it to estimate a spread,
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
  removes 28,819 units,
  25.48 GiB.
  Keeps 1,212 units,
  1.51 GiB.
- **Three days:**
  removes 26,610 units,
  23.52 GiB.
  Keeps 3,421 units,
  3.48 GiB.
- **Seven days:**
  removes 23,560 units,
  20.58 GiB.
  Keeps 6,471 units,
  6.41 GiB.
- **Thirty days:**
  removes nothing,
  at this folder's ages.

23 of the 147 trees were written to within a day by the directory measure,
and a copy counts in that number.
Of the units a one-day bar removes,
5,861 units and 5.49 GiB sit in 6 of those 23 trees.
At three days the same 5,861 units and 5.49 GiB sit in the same 6 trees;
at seven days,
5,495 units and 5.23 GiB sit in 5 of them.
Which of those trees are copies was not measured,
and the tree this page's own example stands on,
`00/9f3e5b99417829`,
is one tree of this sample and is a copy (see "A copied tree,
and the tree this page stands on").

### Sample 2: every tree of the toolchain this machine pins today

All 79 trees under `toolchain/nightly-2026-11-28/`,
38 of them holding profile directories,
read in 20 s on 2026-11-28T20:33:02-05:00:
**13,086 units,
12.96 GiB of unit bytes**,
445 incremental directories of 26.92 GiB,
and 10 units whose fingerprint the round could not read.

A bar of one,
three,
seven or thirty days removes **nothing** here.
Every unit in this folder is younger than a day,
because mechanism A gave this toolchain a folder of its own when it was pinned on 2026-11-28.
That is a first-day fact and not a steady state:
once this toolchain has been pinned for longer than a bar,
this folder will hold units older than it,
and what the bar removes there has not been measured.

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
  removes 132,030 units,
  147.03 GiB.
  Keeps 23,274 units,
  28.39 GiB.
- **Three days:**
  removes 10,277 units,
  10.39 GiB.
  Keeps 145,027 units,
  165.03 GiB.
- **Seven days:**
  removes 6,705 units,
  7.27 GiB.
  Keeps 148,599 units,
  168.15 GiB.
- **Thirty days:**
  removes nothing.

82 of the 479 trees were written to within a day by the directory measure,
and a copy counts in that number.
Of the units a one-day bar removes,
7,377 units and 5.25 GiB sit in 39 of those 82 trees,
and at three days or beyond,
none of the removed units is in a tree written within a day.

### What the three samples are, and what they are not

- **Share of the folder's trees:**
  sample 1 is 147 of 16,800 trees (0.88 percent),
  sample 2 is 79 (0.47 percent),
  sample 3 is 479 (2.85 percent),
  and the three together are 705 (4.2 percent).
- **Share of the folder's bytes:**
  the three samples' unit bytes are 215.38 GiB,
  which is 6.6 percent of the 3,276.8 GiB the dataset reported used.
  That denominator also holds incremental state,
  final artifacts under target directories,
  and the lock files,
  so the share of the folder's *unit* bytes that the samples cover was not measured.
- **What cannot be said from them:**
  what a bar would remove from the folder.
  No scan covered the folder,
  sample 1 is one hash bucket with nothing beside it to estimate a spread,
  and scaling a single bucket up to 16,800 trees is arithmetic this page will not do,
  because one bucket says nothing about the other buckets' ages,
  their compilers,
  or their shares of copied trees.
  What the samples do say is what each bar removes inside each of three named sets of trees,
  and those are the figures every statement about the bars in this page uses.
- **What the samples do not say either:**
  what a removed unit costs to rebuild in the tree it left.
  The only rebuild figures are the measurement record's toy workspace (factors of 5 to 9,
  27 to 32 and 36 to 41 warm)
  and its 135-package crate (85 to 103 seconds cold against about a third of a second warm).
- **One comparison the samples make:**
  inside sample 3,
  a one-day bar removes 147.03 GiB,
  a three-day bar 10.39 GiB and a seven-day bar 7.27 GiB,
  and inside sample 1 they remove 25.48,
  23.52 and 20.58 GiB.
  Those are the yields of the bars in those two sets of trees.
  A yield is not a benefit:
  nothing measured says what the removed units would have been used for.
- **How `lean`'s own sweep compares:**
  the earlier round's script applies one sample-wide sweep rule:
  keep the newest compiler of the whole sample,
  remove every older-compiler unit invoked before the seven-day grace
  (`read-units-and-ages.ts:385-406`).
  That is not what the tool does.
  The tool applies the sweep per profile directory,
  keeps that directory's newest compiler group,
  and leaves a directory with one group alone
  (`lean_sweep_plan.rs:59-98`;
  `sweep_and_cap` calls it per profile,
  `lean_run_steps.rs:155-171`).
  The script's rule over sample 3 selects 6,705 units and 7.27 GiB,
  and over sample 1 23,560 units and 20.58 GiB,
  which is the seven-day bar's set in both.
  Nothing here establishes why the two rules coincide in this folder,
  and the tool's own sweep would select no more than the script's and can select less;
  the figure this page prints for "the sweep" is the script's rule applied sample-wide.
- **Incremental state** is not part of a unit and is left out of every bar figure in this page:
  20.52 GiB in sample 3,
  26.92 GiB in sample 2,
  2.51 GiB in sample 1.
  A fresh build never refreshes it,
  so a bar over units cannot bound it.

## A copied tree, and the tree this page stands on

The first text of this page said that "this round found no timestamp in a build tree that says when the tree was made",
and used tree `/home/user/.cargo/build/00/9f3e5b99417829` as its example of "a tree in daily use",
written to within 0.7 days,
with all of its 1,857 units older than a day.
The sentence is wrong,
and the example is failure 3 and not a tree in daily use.

What I listed and `stat`ed,
read-only,
inside that one tree,
on 2026-11-28 between 21:53:38-05:00 and 21:54:51-05:00,
with `ls -la --time-style=full-iso` and `stat`:

- The tree's own directory:
  modification time 2026-11-28 03:30:44.293614955,
  status-change time 03:30:47.468606265,
  birth time 03:30:44.099615486.
  The tree was made at 03:30:44 that morning.
- `CACHEDIR.TAG`:
  modification time 2026-11-17 17:02:45.396012001,
  status-change and birth times 2026-11-28 03:30:44.293614955.
  A file created that morning carrying a modification time eleven days older.
- `debug/`:
  directories `build`,
  `incremental`,
  and `.cargo-build-lock`,
  with `build` at 03:30:47.430606369 holding 355 package directories.
- `debug/build`'s newest entry is `i-slint-backend-selector` at 03:30:44.693613860,
  and its oldest is `ab_glyph` at 03:30:44.099615486:
  three tenths of a second span the 355 package directories.
- One unit,
  `debug/build/zerovec/3f903e32025e6326`:
  its `fingerprint/` directory at 03:30:45.628611300,
  holding `dep-lib-zerovec`,
  `invoked.timestamp`,
  `lib-zerovec`,
  `lib-zerovec.json` and `output-lib-zerovec`,
  every one of them with a modification time between 2026-11-19 12:18:19.380107068 and 12:18:19.869104241,
  and with status-change and birth times of 2026-11-28 03:30:45.628611300.

So the files carry the modification times of a build made on 2026-11-19,
and the copies' own status-change and birth times.
That is what the wrapper's clone produces:
it sets mode and times on each file it places (`package_repair_tree_clone_placing.rs:91-100`),
and only modes on directories (`package_repair_tree_clone_walk.rs:230-257`),
so the directories of a clone are as new as the clone.
The tree is a clone made about seventeen hours before the scan,
from an origin built on 2026-11-19.
Two consequences:

- **The tree this page uses as its example is a copy,
  and its units are nine days old at the scan.**
  A one-day,
  three-day and seven-day bar all remove its units at the first pass after the copy,
  which is failure 3 of the four,
  not a tree in daily use.
  Every example in this page that names that tree says what it is.
- **The directory measure of "written to within a day" counts copies**,
  because a copy's directories carry the copy's time.
  So sample 1's 23 trees and sample 3's 82 trees include copies,
  and the units such a figure attributes to "trees written to within a day" may be as old as the origin.

Is there a timestamp in a build tree that says when the tree was made?
Yes,
for a copied tree:
the status-change and birth times of its files are the copy's.
The modification times are the origin's,
and no tool can set a status-change time,
so the two read together tell a copy from a build that ran.
That is what decision 2 offers.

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
Where the measurements cannot order two options,
the ranking says so instead of ordering them.
A cost of building an option is stated where it belongs and is never the reason for a rank.

### 1. What does "not built for a day" read: the last write, or the last use

This decision fixes the timestamp every later decision measures.

#### A. The unit's own last write, as cargo leaves it

**How it works.**
Read the modification time of `invoked.timestamp` where cargo wrote one,
and of the first `*.json` file,
sorted by name,
where it did not,
which is exactly what `lean`'s reader does today
(`compiler_in`,
`package/cargo-shadow/cli/src/lean_unit_reader.rs:147-163`).
No change to cargo's configuration,
no new file written anywhere,
no change to the reader.
**What it changes for good.**
Nothing.
The timestamp means what it means today:
the finish of the last build that wrote the unit,
within a few milliseconds.
**What it gives up.**
"Not used" is not knowable,
so the bar cannot tell a unit a build used an hour ago from one nothing has touched since it was built.
On sample 3 that is 5.25 GiB of units sitting in the 39 trees written to within a day,
and 5.49 GiB in 6 such trees of sample 1,
with the caveat that a copied tree counts among those trees.
**Example from this machine.**
The `zerovec` unit of tree `00/9f3e5b99417829` has fingerprint files dated 2026-11-19,
so a one-day bar removes it,
and so does a seven-day bar,
although the tree is a copy made on 2026-11-28 and no build has run in it since.
**Pros.**
Reads correctly on every tree of this machine today,
including the 12,007 ledger-only ones,
against no configuration and no new file;
the tool already implements it.
**Cons.**
It measures `last built`,
and the owner's words name `not built`,
so in a tree in daily use it removes the units a build used this morning and the build pays for it every day.
It also cannot tell a copy from an untouched original.

#### B. The unit's last use, through cargo's `mtime-on-use` experiment

**How it works.**
Set `unstable.mtime_on_use = true` in the Cargo configuration the shadow's `cargo` reads,
and read the modification time of the unit's fingerprint hash file,
`<fingerprint>/<kind>-<name>`,
which is the one file cargo touches on a use
(`src/compiler/fingerprint/mod.rs:2023-2028`).
That is not the file `lean`'s reader reads today:
the reader reads `invoked.timestamp`,
or the first `*.json`,
and never the hash file
(`lean_unit_reader.rs:147-163`).
So this option changes the reader in one function,
and both layouts with it,
because both call that one function with the fingerprint directory
(`read_old_layout` at `package/cargo-shadow/cli/src/lean_unit_reader.rs:222-259` passes `.fingerprint/<package>-<hash>`,
`read_new_layout` at `package/cargo-shadow/cli/src/lean_unit_reader.rs:269-311` passes `build/<package>/<hash>/fingerprint`).
Either spelling reads the same directory:
take the newest modification time of the files in the fingerprint directory,
which under the experiment is the hash file a use touched and otherwise is the JSON the build wrote,
or name the hash file by its prefix,
`<kind>-<name>`,
the entry that is neither `.json`,
nor `.timestamp`,
nor `dep-`,
nor `output-`.
The reader keeps reading the `rustc` field from the JSON,
unchanged.
Measured:
a fresh build with the experiment on updates exactly one file,
the unit's fingerprint hash file,
and leaves everything else in the unit alone.
The bar then reads "not used for a day".
**What it changes for good.**
The hash file's modification time means "last used",
which makes the folder's own evidence answer the question a cleaner needs,
for `lean` and for any other tool,
and every dependency unit of a build is touched too,
because cargo checks every unit of the closure.
**What it gives up.**
The property that a build writes nothing when everything is fresh:
every build now writes one file for every fresh unit it checks,
which is one small write per unit per build.
It also leaves the nightly-only experiment's stability to cargo,
and `-Z mtime-on-use` on the command line is an error on a stable toolchain,
while the configuration flag is ignored there
(`doc/book/src/reference/unstable.md:181-183`),
so a build that reaches a stable toolchain through the shadow keeps writing nothing.
A build that does not read the shadow's configuration (an IDE launching cargo itself)
and a container build keep writing nothing too.
For those,
the age stays "last built",
which is the unsafe direction for the goal:
a unit such a build used can still be removed while in use.
**Example from this machine.**
In the toy workspace,
`cargo build` with the experiment off wrote nothing at all,
and with it on wrote `fingerprint/bin-toy-app` and nothing else.
The toolchain pinned today holds 13,086 units (sample 2);
under B every one of them gains one write every time a build uses it.
**Pros.**
It answers the question the owner's answer asked as the alternative ("whether not used can be known"),
with cargo's own mechanism,
at its own documented purpose;
it needs no new file from any repository tool;
and in a tree in daily use the units a build used are the units it keeps.
**Cons.**
It depends on an experiment being honoured by this machine's nightly cargo,
and configured for every build the shadow starts;
the reader changes;
and a person reading the folder can no longer tell "compiled" from "used" by a file's modification time.

**Ranking:
B > A**,
because:

- B over A:
  B measures the fact a cleaner needs and A measures a proxy that is wrong exactly where this machine's folder is used,
  at a measured cost on sample 3 of 5.25 GiB of units removed from trees written to within a day,
  and B's price is one small write per used unit per build;
  A costs nothing to build and nothing to configure,
  which is a cost stated,
  not a reason for the rank.

### 2. Does the fingerprint file's status-change time floor the age

This decision adds a floor to the timestamp decision 1 names,
so it follows decision 1 and applies to the file decision 1 reads.

#### A. No floor

**How it works.**
The age is the timestamp decision 1 names,
and nothing else.
**What it changes for good.**
Nothing.
**What it gives up.**
A copied tree is judged by its origin's times,
so the first pass after a copy removes the units the copy was made to keep.
**Example from this machine.**
Tree `00/9f3e5b99417829` is a copy made at 2026-11-28 03:30:44 from an origin built on 2026-11-19.
Every bar of one day or more removes its 1,857 units at the first pass after the copy.
**Pros.**
One number per file,
and the reading a person can check with `ls -l`.
**Cons.**
A copy is indistinguishable from an untouched original,
which is failure 3 in its cheapest form.

#### B. The newer of that timestamp and the file's status-change time

**How it works.**
Read the same file's status-change time as well,
and take the newer of the two as the unit's time.
Measured on a fixture of this revision's own,
on this machine's ZFS,
between 21:54:31-05:00 and 21:54:51-05:00 on 2026-11-28,
with a script of this revision's own that made each state with ordinary file operations:

- A file written a moment ago:
  modification and status-change times equal,
  so A and B both read 0.00 days,
  and a one-day bar keeps it.
- A file whose modification time was put nine days back with `utimes`:
  modification 9.00 days,
  status change 0.00 days,
  so A reads 9.00 days and removes it,
  and B reads 0.00 days and keeps it.
- A file copied with `cp --archive` from such a file:
  the same pair,
  9.00 days and 0.00 days,
  the same two answers,
  and a plain copy followed by `utimes` gave the same pair again,
  which is what the wrapper's clone does to the files it places.
- A `chmod` on a file whose modification time is nine days old:
  the modification time did not move,
  and the status-change time advanced by 9 ms.
  **A fixture cannot give a file an old status-change time**,
  because only the kernel writes it and no tool can set it,
  so what this arm measures is the direction a metadata change moves it:
  forward to now.
  On a real unit nine days old,
  one `chmod` or one new hard link therefore makes B read 0.00 days and A still read 9.00 days.
- A second name hardlinked to the same inode:
  both names report one inode,
  one status-change time and one modification time,
  and a `chmod` through either name moves the status-change time both report.
  That is the case B cannot help:
  a copy that keeps the origin's inodes has the origin's status-change time,
  so B reads the origin's age for it,
  exactly as A does.
  A dataset snapshot on this host is that kind of copy,
  and this page did not make one.
- Two whole trees copied,
  one with `cp --archive` and one the way the wrapper copies:
  the `--archive` copy's directory kept 9.00 days and its file 9.00 days,
  and the wrapper-style copy's directory read 0.00 days while its file read 9.00 days.
  That is the same split my `stat` of the example tree found,
  and it is why the directory measure of "written to within a day" counts a copy.

**What it changes for good.**
A copied tree's units are young for one bar after the copy,
because the copy's status-change times are the copy's,
and a build that runs in the copy then makes them young for the next bar by itself.
A person reading the folder gains a second time to look at,
which is the pair that tells a copy from a write.
**What it gives up.**
The plain reading that an old unit is old:
a unit whose files had a metadata change since their build reads young,
so the bar keeps it and the folder keeps its bytes for one more bar.
It costs one extra field of a `stat` the reader already makes
(the reader calls `fs::symlink_metadata` for the timestamp file,
`lean_unit_reader.rs:157-160`,
and the returned metadata holds both times),
and it changes what a person must know to read an age from the folder.
**Example from this machine.**
The example tree's `zerovec` unit:
under A its files read 2026-11-19 and every bar removes it;
under B its files read 2026-11-28 03:30:45,
seventeen hours before the scan,
and a one-day bar keeps it,
a three-day and seven-day bar keep it too.
**Pros.**
It protects the case this machine actually produces,
the copied tree,
at no extra system call,
and it is the only reading of the two that can tell a copy from an untouched original.
**Cons.**
It is blind to a snapshot,
which keeps the origin's inodes;
it makes any metadata change on a survivor look like a write;
and it cannot tell a person when the tree was made without also reading the birth time,
which is a third field.

**Ranking:
B > A**,
because:

- B over A:
  A removes a copy's units at the first pass after the copy,
  and this machine's folder holds copies
  (the example tree is one,
  and the tree it sits in is one of sample 1's 23 trees written to within a day),
  while B keeps them for one bar at a cost of one field of a `stat` already made and no policy change;
  A's advantage is that an old unit always reads old,
  which B's floor gives up deliberately.

### 3. What happens to a unit another unit still links against

The owner's answer asks this and states no design.
It needs decision 1 and 2 only for the numbers it reads.

The relation is in cargo's own files:
each unit's fingerprint JSON records its dependencies,
with each dependency's crate name and its whole fingerprint
(`src/compiler/fingerprint/mod.rs:599-611` and `:1411-1437`,
written by `write_fingerprint` at `:1970-1988`),
and each unit's own fingerprint hash is the sixteen hex digits in its hash file (`:1977`).
So a pass can build the relation for one profile directory from the files the build left:
every unit of a profile directory is in that directory and so is every dependency of every unit there.

#### A. Remove on the bar's evidence alone, and let the units above rebuild

**How it works.**
The bar removes a unit whose time is older than the bar,
whatever depends on it.
The next build in that tree finds the dependency gone,
rebuilds it,
and rebuilds the units above it because their dependency's information changed.
**What it changes for good.**
Nothing;
one rule,
read from one file per unit.
**What it gives up.**
The warm units above every removed unit,
every time a bar removes a unit they depend on.
The measurement record's arm 2 measured exactly this:
three dependency unit folders deleted whole,
the binary kept,
`Dirty bin-prints ...: info of dependency 'build-script-writes-a-constant' changed`,
and a build of 279 ms against 30 to 60 ms warm.
**Example from this machine.**
The `zerovec` unit of tree `00/9f3e5b99417829` is nine days old and nothing above it in that tree is younger,
so it goes under any bar,
and so do the units above it;
in a tree in daily use the same removal costs the closure above `zerovec` a recompile it would not otherwise have paid.
**Pros.**
Needs no index and no second read;
never leaves a half relation;
and the rebuild is what cargo does correctly by itself.
**Cons.**
It removes precisely the units that are most reused (the registry crates nothing rewrites),
and it charges their recompile to every tree the bar touches.

#### B. Remove a unit only when no younger unit depends on it

**How it works.**
Read every unit's fingerprint JSON in the profile directory,
index each unit by the fingerprint hash its hash file holds,
and resolve each recorded dependency to a unit of that directory.
A unit older than the bar is removed only if no unit that depends on it,
directly or through others,
is within the bar.
**What it changes for good.**
The units a build would reuse stay,
because the units that would be rebuilt because of their removal are exactly the ones that stay warm,
so the cascade of option A does not arise from a removal this rule allows.
**What it gives up.**
The bytes in a tree in daily use:
an old registry unit with a young dependant is kept until every dependant is older than the bar too,
which in a live tree is never.
**Example from this machine.**
In tree `00/9f3e5b99417829` every unit of the copy is nine days old,
so nothing above `zerovec` is within the bar and B removes it exactly as A does;
in a tree a build touched this morning,
`zerovec` is kept while the app's own unit is young.
**Pros.**
It answers the owner's question in the direction of not making builds cold,
and it is read from files that already exist.
**Cons.**
It is unbuilt,
and the mapping from a recorded dependency to a unit directory is not measured:
a recorded dependency carries a hashed package id and the crate name it is used under,
while a unit directory is named by the package and a metadata hash,
so a pass must match by crate name and check the match,
and this page did not implement or measure that match.
It also spends a read of every unit's JSON in the directory,
which no planner does today.

#### C. Remove a unit together with the units that depend on it

**How it works.**
The same relation as B,
used the other way:
when an old unit goes,
every unit that depends on it,
directly or through others,
goes in the same claim.
**What it changes for good.**
Nothing stale is left behind,
and the folder's byte count drops by the closure and not by one unit.
**What it gives up.**
The young units the bar exists to keep:
the dependants of an old unit are the units a recent build wrote,
and they are removed although their own times are within the bar.
The rebuild cost is the same as A's,
since those units are recompiled next time either way.
**Example from this machine.**
In tree `00/9f3e5b99417829` the closure above `zerovec` is the whole tree's unit set,
so C would empty the tree's units in one pass where A removes all of them anyway;
in a live tree,
C removes this morning's units because an old registry crate is under them.
**Pros.**
One pass leaves no stale dependant and no young dependant without its dependency.
**Cons.**
It removes units that are within the bar,
which is the one thing a bar is for keeping;
it makes the removal set depend on a graph read,
so a mistake in the graph removes more than the rule says.

**Ranking:
A > B > C**,
because:

- A over B:
  A bounds a live tree,
  which is where the folder grows and where sample 3's 175.42 GiB sit,
  while B's rule keeps every old unit that has a young dependant and so removes almost nothing in a tree in daily use;
  A's price is the rebuild arm 2 measured,
  5 to 9 times warm for a toy workspace,
  paid once per bar per tree.
- B over C:
  B keeps every unit within the bar and C removes them,
  and C's byte gain over A does not change the rebuild cost,
  which is the same recompile either way;
  so C trades warm units for bytes and B trades bytes for warm units,
  and this machine's folder has 1.5 TiB free against a bar's worth of cold builds.

### 4. What is removed together

This decision needs nothing from the ones before it,
and decision 3's options change nothing in it.

#### A. One unit, whole, in both layouts, and trees only on the tool's existing evidence

**How it works.**
A unit's fingerprint directory,
its `out/` directory and its `run/` directory leave together in the new layout;
in the old layout its `.fingerprint/<package>-<hash>/` directory,
its `build/<package>-<hash>/` directory and every `deps/<name>-<hash>.*` file with the same hash leave together.
A tree is removed only by the evidence `lean` already requires for a tree:
its workspace is gone,
or its toolchain is retired,
and the idle period has passed
(`qualifies`,
`package/cargo-shadow/cli/src/lean_idle_trees/tree_qualification.rs:42-97`).
`lean`'s reader already returns exactly those paths per unit,
and its removal already claims every path of a unit into the trash under one lock
(`claim_all`,
`lean_unit_removal.rs:189-308`;
the claim is one atomic rename per path that never replaces,
`lean_removal/claim_into_trash.rs:128-160`).
**What it changes for good.**
A unit is the smallest thing cargo can rebuild alone,
and its two halves never separate,
so failure 2 cannot be produced by a removal at all.
The tool's strongest property stays:
a tree whose workspace is alive is never removed.
**What it gives up.**
Nothing a rebuild cannot restore:
the cost of any wrong removal is one unit's compile and the units above it.
**Example from this machine.**
The 1,857 units of tree `00/9f3e5b99417829` are 1,857 removals of one path each in the new layout;
removing one takes one claim,
and a half-claimed unit is reported rather than silently split
(`Refusal::PartlyRemoved`,
`lean_unit_removal.rs:391-408`).
**Pros.**
It is what the owner asked for,
in both layouts the folder actually holds,
and the protocol already exists with its proof in its own log lines.
**Cons.**
A unit is smaller than most of the space:
in sample 3 the largest single unit is a fraction of the 175.42 GiB,
so a pass moves many thousands of entries,
each with a claim and a log line.

#### B. A whole tree, when the tree's newest entry is older than the bar

**How it works.**
Remove the tree directory when the tree,
not a unit,
is older than the bar.
An age bar could call the tree pass with a bar in place of its idle period.
**What it changes for good.**
The removal is one claim per tree and the report is one line per tree.
**What it gives up.**
The cache of every unit in that tree,
including the ones a build used this morning,
and the tool's own rule that a live workspace's tree is never removed.
**Example from this machine.**
Sample 1's 147 trees hold 27.00 GiB in units;
46 of them hold a unit older than a day,
so tree removal takes the whole of those 46 trees.
Their units are at least the 25.48 GiB an age bar justifies,
and at most 27.00 GiB,
the sample's total,
so what tree removal takes beyond what the age justifies is at most the 1.51 GiB a one-day bar keeps.
Which of the 46 have live workspaces is not in the sample,
and mechanism C is written never to remove a tree whose workspace exists.
**Pros.**
Cheap in claims and in log lines.
**Cons.**
It contradicts the owner's words,
removes units a build would have used,
and throws away the tree pass's evidence rules for a directory timestamp that a copy also moves.

**Ranking:
A > B**,
because:

- A over B:
  A removes what the owner named and keeps every unit a build still uses in a live tree,
  while B removes at least 25.48 GiB and at most 27.00 GiB of sample 1's 27.00 GiB,
  including units and possibly whole trees that nothing but an mtime condemns;
  B's saving is claims and log lines,
  a cost stated and not a reason for the rank.

### 5. Which lock is taken, and what a build that meets the cleanup does

This decision needs decision 4,
because what is claimed and the lock that guards it are one protocol.

#### A. The profile directory's lock files, taken without waiting, and a busy directory skipped

**How it works.**
Exactly what `lean` does today:
open every one of `.cargo-build-lock`,
`.cargo-lock` and `.cargo-artifact-lock` that exists in the profile directory,
try each exclusively with `flock` and no wait,
and skip the directory if any is held,
has a waiter in `/proc/locks`,
cannot be locked,
or none exists
(`lean_lock_probe.rs:48-53` and `:150-200`).
Then classify under the locks,
claim into the trash,
release,
delete
(`lean_unit_removal.rs:320-415`).
A dry run takes no lock at all,
because the removal returns before the guard is asked,
so a dry run's answer is an upper bound on what a real pass would remove.
**What it changes for good.**
Nothing;
it is the shipped protocol.
**What it gives up.**
A busy profile directory waits for the next cycle of the pass:
the position a pass records counts every directory it passed,
skipped ones included,
so a skipped directory is reached again only when the pass comes round to it
(`lean_run/mechanism_dispatch.rs:114-146`).
The length of one cycle is unknown today:
the only figure this page has is the plan's measurement of 2026-11-10,
9.9 hours over 68,755 profile directories,
and the units pass also lists the target directories of the checkouts,
which no sample counted.
A profile that builds continuously is therefore never cleaned.
**Example from this machine.**
The toy probe:
while a process held `flock` on `debug/.cargo-build-lock`,
a build printed `Blocking waiting for file lock on build directory` and finished after the release with nothing broken.
The reverse,
a build holding it while the cleaner tries,
is what `lean`'s guard answers with a reason naming the lock file,
which the pass reports as a directory to retry.
A build that meets the cleaner's lock waits for everything the guard covers,
which is the second read of the directory,
the sweep of an earlier run's trash,
and every claim,
and not only the last rename.
**Pros.**
It answers the record's arm 4 completely for cooperating builds,
needs no new protocol,
and a container's cargo is excluded through the same lock file,
probed on 2026-11-04.
**Cons.**
A profile that is always building is never cleaned;
a build that meets the lock waits for the whole claim loop;
and the loop runs once per planner per directory,
so two lock cycles per directory today (sweep,
then caps) and three if an age planner is added.

#### B. The same locks, taken with a bounded wait

**How it works.**
Try as A,
and when the lock is busy,
wait up to a stated bound for it,
then classify and remove.
**What it changes for good.**
No directory is skipped for being busy.
**What it gives up.**
The cleaner now queues behind builds,
and each queued cleaner is itself a waiter in `/proc/locks`,
which is the state the shipped probe refuses as a build about to start.
A cleaner that waits also holds the pass's deadline while it waits,
and a pass that waits is a pass that is not removing.
**Example from this machine.**
A build of a 135-package crate took 85 to 103 seconds from cold and 0.345 s warm
(the measurement record).
A bound shorter than a cold build turns every wait into a skip with extra delay;
a bound longer than it makes the service's five-hour pass wait behind other sessions' builds.
**Pros.**
Nothing is skipped for being busy.
**Cons.**
It buys a directory the next cycle would have reached anyway,
and it spends the pass's own bound on waiting,
which on this machine is a real loss:
a pass already needs 9.9 hours to judge every profile directory
(`doc/planning/lean-build-dirs.md`,
the units pass bound).

#### C. No lock, with the process scan alone as the proof

**How it works.**
Remove without taking the lock,
relying on the `/proc` scan and on checks before and after the claim.
**What it changes for good.**
Nothing.
**What it gives up.**
The record's arm 4 is exactly this,
and it failed a build:
the deletion ran while a build had already judged three units fresh,
and the build failed with exit 101.
The arm used a marker file and `find`,
with no process scan and no lock;
what it shows is that a deletion with no lock can strand a running build,
and that a process scan observes what is held now,
which is not what a build has already decided.
**Example from this machine.**
Same arm:
the running build printed `Fresh zmij`,
`Fresh itoa`,
`Fresh memchr`,
and then the build failed with three lines of "extern location for `zmij` does not exist".
**Pros.**
None on this machine:
the lock costs one `open` and one `flock` per lock file per directory.
**Cons.**
It reintroduces a failure already measured,
and the process scan cannot see a unit a build has judged and will link later.

#### D. No lock, and the lock table read immediately before each claim

**How it works.**
Do not lock;
instead read `/proc/locks` and the process table,
and remove only when no lock is held anywhere in the tree and no process names it,
re-reading both immediately before each claim.
**What it changes for good.**
The cleaner never queues and never blocks a build.
**What it gives up.**
The window between the last read and the claim,
which is microseconds wide and cannot be closed without the lock.
A build that starts inside it links against files the cleaner is moving.
**Example from this machine.**
The lock is a single `flock` on a file that already exists,
so D saves one system call per lock file per directory (70 profile directories in sample 1,
566 in sample 3),
and risks the exact state arm 4 measured.
**Pros.**
No effect on build latency at all.
**Cons.**
An unclosable race for a saving of one system call per lock file per directory.

**Ranking:
A > B > D > C**,
because:

- A over B:
  A and B take the same lock,
  and A spends no pass time waiting,
  which matters because the pass over this folder already costs more than its bound;
  a skipped directory is reached again in the same cycle as any other directory the pass has not got to,
  and one that is stale is not lost.
- B over D:
  B keeps the proof and pays only in time,
  where D gives up the proof for a saving of one system call per lock file per directory.
- D over C:
  D reads the lock table and re-checks before each claim,
  where C does neither,
  and both fail the same way if a build starts inside the window;
  D's window is smaller.

### 6. What is the bar

The bar is the number of days after which a unit is removed.
The measurements give four candidates on the same three samples,
and the samples cannot order them for this folder.
**The owner's words name a day** ("once it was not built for a day").
Recommending any bar other than a day is a departure from those words,
and the departure is what the question under "The questions for the owner" asks about.
A bar's cost on this machine has two parts:
the units it removes now (measured in the options that follow),
and what their recompile costs later (measured only for a toy workspace and one real crate:
5 to 9 times warm for a dependency cascade,
27 to 32 times warm for a whole unit's output,
36 to 41 times warm for the build of a small real crate,
and 85 to 103 seconds cold against about a third of a second warm for a 135-package crate).

#### A. One day

**How it works.**
Remove a unit whose time is more than 24 hours old.
**What it changes for good.**
The folder stays near one day's worth of builds per tree.
**What it gives up.**
The warm cache of the previous working day.
In sample 3 that is 147.03 GiB of the 175.42 GiB;
in sample 1 it is 25.48 GiB of the 27.00 GiB;
in sample 2 it is nothing.
Of sample 3's removals,
7,377 units and 5.25 GiB sit in 39 trees written to within a day,
and of sample 1's,
5,861 units and 5.49 GiB sit in 6 such trees,
with copies counted among those trees.
It is also below the seven-day grace that protects a test binary from being removed between its build and its run
(`doc/planning/lean-build-dirs.md:1089-1094`).
**Example from this machine.**
Tree `00/9f3e5b99417829`,
a copy made on 2026-11-28 from an origin built on 2026-11-19,
loses all 1,857 of its units at the first pass after the copy,
under this bar and under every longer one.
**Pros.**
The most space of any bar that keeps a build finished today warm;
it is the number the owner named;
and every unit a build wrote today stays.
**Cons.**
On sample 3 it removes 147.03 GiB where three days removes 10.39 GiB;
it removes units from trees written to within a day in both samples;
and it is the one bar that deletes the previous working day's builds from a live tree.

#### B. Three days

**How it works.**
The same rule with a 72-hour bar.
**What it changes for good.**
A tree compiled on Friday survives the weekend.
**What it gives up.**
136.64 GiB of sample 3's units and 1.96 GiB of sample 1's,
against a one-day bar.
**Example from this machine.**
Sample 3:
10.39 GiB removed instead of 147.03 GiB,
and no unit removed from a tree written within a day.
Sample 1:
23.52 GiB removed,
and 5.49 GiB of it in 6 trees written to within a day,
which the one-day bar also removes.
**Pros.**
It keeps every unit a build wrote in the last three days,
which covers a weekend,
and in sample 3 it removes no unit from a tree written within a day.
**Cons.**
It is a departure from the day the owner named;
it still leaves the folder at 165.03 GiB of units in sample 3;
and it is below the median idle gap of this machine's worktrees,
which the repository's grace period records as 342 worktrees idle a median of 5.4 days,
and 6.9 days at the 75th percentile
(`lean_policy.rs:27-36`),
so about half of live worktrees lose their units between two builds.

#### C. Seven days

**How it works.**
The same rule with a week's bar,
the grace period every other mechanism in `lean` already uses (`GRACE_SECONDS` in `lean_policy.rs:36`).
**What it changes for good.**
One number in the tool instead of two,
and the bar is the same period as the grace the sweep and the caps already apply.
**What it gives up.**
139.76 GiB of sample 3's units and 4.90 GiB of sample 1's,
against a one-day bar.
**Example from this machine.**
Sample 3:
7.27 GiB removed;
sample 1:
20.58 GiB removed;
sample 2:
nothing.
**Pros.**
It matches the tool's other periods,
so a person can predict it,
and it keeps a tree built once a week warm,
and a test binary built a week ago safe from removal between its build and its run.
**Cons.**
It leaves 168.15 GiB of units in sample 3,
so a folder of 3.2 TiB keeps the growth the owner suspended the 24-hour rule over.

#### D. No bar, size caps only

**How it works.**
Leave age out and let the existing size caps (12 GiB in a checkout,
24 GiB in a host tree) do the bounding.
**What it changes for good.**
Nothing new.
**What it gives up.**
Any bound on a folder of 16,800 trees:
a cap applies to one profile directory,
the plan set the caps at one and a half times the largest profile directory it measured,
and 12,007 ledger-only trees and 4,233 legacy trees have no unit rule at all.
**Example from this machine.**
The tool's own dry run over the earlier round's fixture base removed nothing under the caps,
and the plan's first pass over this machine reached about 700 of several thousand profile directories in 40 minutes,
which is the cap pass's own scale.
**Pros.**
No new rule at all.
**Cons.**
The folder grew to 3.2 TiB under exactly this arrangement.

**Ranking:
withdrawn.**
The samples order none of these four against the others for this folder,
and the ranking this page's first text gave is not carried by them:

- **A against B:**
  the samples give a yield (147.03 GiB against 10.39 GiB on sample 3) and no benefit,
  because nothing measured says what the removed units would have been used for;
  and the figure the first text leaned on,
  that three days "removes no unit from a tree written within a day on either sample",
  is false for sample 1,
  where 5,861 units and 5.49 GiB of the three-day removals sit in 6 such trees.
- **B against C:**
  the samples order their yields (10.39 GiB against 7.27 GiB on sample 3) and cannot order their costs,
  which are the recompiles of units between the bar and the seven-day grace,
  measured nowhere.
- **C against D:**
  C bounds something and D bounds nothing on this folder's shapes,
  which is a difference in what each delivers,
  and whether C's bound is enough for the folder is not measured.
- **A against the owner's day:**
  A *is* the owner's day,
  and every other option departs from it.

What the samples do order is what each bar removes and keeps inside each of the three samples,
and those are the figures in that decision.
What they cannot order is what any bar delivers for a folder whose unit-byte total was never measured.

### 7. Is the bar also an option a person can pass on one run

This decision follows decision 6.
It is a second decision because a bar and an override of it are two answers to two questions.

#### A. One number in the tool, and no per-run override

**How it works.**
The bar is a constant,
like `GRACE_SECONDS`,
and every pass uses it:
the service's,
a person's dry run,
and a person's real run.
**What it changes for good.**
One number,
and a pass's report and a dry run's report can be compared directly.
**What it gives up.**
The only way to see another bar's removals before a release is to change the constant and build again.
**Example from this machine.**
The service's pass and a hand-run dry run over sample 3 would print the same removals;
with a bar of three days in the tool,
a dry run of a one-day pass is not expressible.
**Pros.**
Nothing about a pass's evidence depends on remembering which number was passed.
**Cons.**
The owner answered a design with no measurement of the bars' costs,
and this option gives no way to gather that measurement without a release.

#### B. A stated number, and a per-run option that overrides it

**How it works.**
The constant is the service's number,
and `--age-days <n>` overrides it for one run,
for a dry run as for a real one.
The pass's report and its record name the number used.
**What it changes for good.**
A person can see what another bar would remove,
over the real folder,
before any release,
which is the measurement decision 6 lacks.
**What it gives up.**
Two numbers:
a report says which bar produced it,
and a person comparing a service pass with a hand run must read which number each used.
**Example from this machine.**
`cargo-shadow lean run --dry-run --only units --age-days 1` over the folder,
against the service's three-day pass,
would give the one-day figure for today's folder without a build.
**Pros.**
It is the only way to get a bar's folder-wide figure before the owner commits to a bar,
and it costs one option and one report field.
**Cons.**
It is a second place a number lives,
and a real run with an override is a deletion at a number the service does not use.

**Ranking:
B > A**,
because:

- B over A:
  B delivers the one measurement the bar's decision cannot be made without (a bar's removals over the whole folder),
  where A delivers only a number that cannot be examined before a release;
  A's advantage,
  one number for every pass,
  is a consistency B keeps by naming the number in the report.

### 8. What becomes of the mechanisms beside the bar

This decision needs decision 4,
because a planner's object is what decision 4 chose.

#### A. The age bar is a third planner in the units pass

**How it works.**
`OlderCompilerSweep` and `SizeCap` already run in one loop over the same profile directories
(`sweep_and_cap`,
`package/cargo-shadow/cli/src/lean_run_steps.rs:142-200`).
An age planner runs between them:
after the sweep,
before the cap,
so the cap sizes what the bar leaves.
**What it changes for good.**
One pass,
one protocol,
one recorded position,
and the bar and the sweep answer different questions on the same directory:
the sweep removes units of a compiler the directory no longer uses,
the bar removes units nothing has used for a bar.
**What it gives up.**
One more planner per profile directory,
and one more lock cycle with it,
because each planner calls the protocol of decision 5 for itself.
**Example from this machine.**
Sample 3:
the earlier round's script's sweep rule selects 6,705 units (7.27 GiB) and a seven-day bar selects the same 6,705;
a one-day bar selects 132,030,
of which the script's rule would keep 125,325.
Sample 2:
neither selects anything.
**Pros.**
The sweep keeps working where it is the only rule that does (after a toolchain change),
and the bar covers what the sweep cannot reach (a folder whose compiler has not changed in a month).
**Cons.**
The units pass grows by a planner and by a lock cycle,
and the pass already costs more than the service's bound:
9.9 hours for every profile directory on the plan's 2026-11-10 measurement.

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
the sweep removes the units that have no reuse value under the new compiler,
where an age bar keeps them for the whole bar or removes them early if the bar is short.
It also stops reading the `rustc` field of the fingerprint,
which is the one fact the sweep uses and the cap does not.
**Example from this machine.**
The 12,486 trees under `toolchain/nightly-2026-11-16/` hold 479 built ones;
the sweep is what removes the units of a compiler a profile directory no longer uses,
and an age bar over the same directories removes what is old instead,
which on sample 3 is a different and larger set at one day.
**Pros.**
Fewer rules.
**Cons.**
It gives up a rule that works when a bar does not,
and the `rustc` field it stops reading is already in the same fingerprint the bar reads.

#### C. The bar reaches only trees, and units keep their two rules

**How it works.**
The age bar becomes a third idle period in the tree pass:
a tree with nothing written for a bar goes.
**What it changes for good.**
Nothing.
**What it gives up.**
The unit granularity,
and the tree pass's evidence rule that a tree whose workspace is alive is never removed.
**Example from this machine.**
46 trees of sample 1 and 436 trees of sample 3 hold a unit older than a day,
and each of them may be a live workspace;
under C every one of them goes whole.
**Pros.**
One rule over one object.
**Cons.**
It removes live workspaces' caches whole and contradicts decision 4's ranking.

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
No new rule at all.
**Cons.**
The folder grows by every build of every live workspace,
which is what it did to 3.2 TiB.

**Ranking:
A > D > B > C**,
because:

- A over D:
  A answers growth inside live trees,
  where D leaves 175.42 GiB of sample 3 and 12.96 GiB of sample 2 with no rule at all;
  D's saving is a planner and a lock cycle,
  a cost stated and not a reason for the rank.
- D over B:
  D keeps the sweep,
  which removes what has no reuse value after a toolchain change,
  where B trades it for a number that must be re-chosen at every toolchain change,
  and reads less evidence than the tool reads today.
- B over C:
  B keeps the unit as the object,
  which decision 4 ranked first,
  where C removes live workspaces' caches whole and gives up the tree pass's evidence rule.

### 9. Does the bar reach incremental state

Incremental state is not part of a unit.
Cargo writes it per crate,
in `<profile>/incremental/<crate>-<hash>/<session>/`,
and a build that finds everything fresh does not touch it,
so no unit-level rule bounds it.
Measured:
2.51 GiB in sample 1,
26.92 GiB in sample 2,
20.52 GiB in sample 3.
The age of any one incremental directory was not measured,
so this page makes no claim about which of them a bar would reach.

#### A. Leave it, and say in the report what is kept

**How it works.**
The bar removes units;
incremental directories are reported as untouched for age,
and the sweep keeps removing the incremental directories written before the newest compiler group first ran.
**What it changes for good.**
Nothing.
**What it gives up.**
26.92 GiB of a folder the owner suspended a rule over,
which in sample 2 is more than the folder's units.
**Example from this machine.**
Sample 2:
12.96 GiB of units and 26.92 GiB of incremental state,
in 79 trees.
**Pros.**
No new rule,
and the record's arm 3C measured that losing an incremental folder costs nothing at that moment
(the next build printed `Fresh` for every unit and finished in 53 ms).
**Cons.**
The largest single category of bytes in the current toolchain's folder stays unbounded,
and its cost when it is lost is deferred to the next recompile,
which nothing measured.

#### B. Extend the bar to an incremental directory whose own write is older than the bar

**How it works.**
The same planner,
one more entry kind:
an incremental directory whose modification time is older than the bar is claimed with the units.
`lean`'s planner interface already returns incremental directories beside units (`Removals`),
and the sweep uses that field.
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
Sample 2's 26.92 GiB in 445 directories,
whose ages were not measured,
so what this rule would remove there today is unknown and is what a dry run would show.
**Pros.**
One number,
two categories,
and the biggest bytes in the newest folder.
**Cons.**
An incremental session is not a unit and has no fingerprint,
so age is its only evidence,
and its deletion cost is deferred rather than immediate,
which makes a wrong removal invisible until a later recompile.

**Ranking:
A > B**,
because:

- A over B:
  A names the gap and leaves it,
  which a person can act on and which needs no evidence this page has,
  where B spends a deferred cost the record measured only once and only as zero;
  A leaves 26.92 GiB unbounded,
  which is B's whole case,
  stated as a cost of A and not hidden.

### 10. What a person can read afterwards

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
(the rules here bound every journal read,
because one unbounded read took over eight minutes).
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
and can set a real pass's removals beside the dry run's over the same range.
**What it gives up.**
Disk in the state directory,
and one more file shape a later version must keep or migrate.
**Example from this machine.**
The decision record's dry run before the service was switched on was kept only as a terminal transcript:
1,382 of 16,646 trees judged and 37 removed (21.15 GiB).
A record per pass would have kept that comparison readable a day later.
**Pros.**
It is the smallest thing that answers "what went and why" after the fact,
and it makes a dry run comparable to the pass that follows it.
**Cons.**
A new file shape to keep,
and 132,030 lines per pass is a file a person still cannot read.

#### C. Both, with a per-tree summary a person reads first

**How it works.**
B's record,
whose first section is per tree and per rule (units,
bytes,
the bar,
the reason),
and whose second section holds the per-unit lines,
capped at a stated count per tree.
**What it changes for good.**
A single file per pass that a person can open,
and that a diff between two passes can be read in.
**What it gives up.**
The completeness of the per-unit lines when the cap is reached,
which the record must say it reached.
**Example from this machine.**
Sample 3's one-day pass would name 436 trees and 132,030 units;
per tree the summary is a line each,
which is a page,
and the per-unit lines are a sample with a stated cap.
**Pros.**
It answers both questions at a size a person can read.
**Cons.**
Two shapes in one file,
and a cap a reader must notice.

**Ranking:
C > B > A**,
because:

- C over B:
  C keeps B's coverage and adds the per-tree summary without which 132,030 lines answer nothing,
  and the price is one stated cap;
  B's advantage is one shape in the file,
  a cost stated and not a reason for the rank.
- B over A:
  B is the first thing that outlives the journal,
  and A cannot answer "which bar removed what" at any size.

### 11. What the pass does about the trees that hold nothing but a ledger

12,007 trees under `toolchain/nightly-2026-11-16/` hold nothing but the shadow's ledger file,
and so do 41 under the toolchain pinned today.
The units pass lists each tree once and judges no profile directory in it,
because a tree with no lock file has no profile directory
(`profile_dirs_of`,
`package/cargo-shadow/cli/src/lean_build_trees.rs:200-227`),
so what it costs is a listing and a lock-file probe per tree,
not a judgement.
The ledger is also the evidence the tree pass uses:
a tree whose ledger names a workspace is `Workspace::Known` (`lean_build_trees.rs:353-372`),
and `qualifies` keeps it while that workspace exists
(`lean_idle_trees/tree_qualification.rs:42-97`).

#### A. Leave both as they are, and report how many trees held no profile directory

**How it works.**
The shadow keeps leaving a ledger wherever a shadowed cargo runs,
the units pass keeps listing every tree,
and the report says how many trees it listed and how many profile directories it judged.
**What it changes for good.**
Nothing.
**What it gives up.**
A directory and a small file for every workspace a shadowed cargo ran in,
and one listing per tree per pass,
which is 16,800 listings and is not measured as a cost.
**Example from this machine.**
The 12,007 ledger-only trees of the retired toolchain,
and the 41 of the toolchain pinned today,
are kept by the tree pass while their workspaces exist,
and a `cargo metadata` in a workspace nothing builds in leaves one more.
**Pros.**
The tree pass keeps the property that a live workspace's tree is never removed.
**Cons.**
Nothing bounds them,
and they are the majority of the trees any pass walks.

#### B. Stop leaving a ledger where nothing was built

**How it works.**
The shadow writes the ledger only when the run built something in the tree.
A tree that holds nothing but a ledger then loses its identifying record and becomes a tree nothing identifies,
which the tree pass removes twenty-one days after its last write
(`UNIDENTIFIED_TREE_IDLE_SECONDS`,
`lean_policy.rs:48`).
**What it changes for good.**
A tree that was never built in stops being kept for as long as its workspace exists.
**What it gives up.**
The tree pass's evidence rule for exactly those trees:
a tree created by a `cargo metadata` in a live workspace would be removed three weeks after that run,
and re-created by the next one.
**Example from this machine.**
The 41 ledger-only trees under the toolchain pinned today belong to workspaces that exist;
under B they are removed twenty-one days after their last write and re-created on the next shadowed `cargo`.
**Pros.**
Fewer directories are kept,
and the pass walks fewer trees with a record in them.
**Cons.**
It trades the tool's strongest rule for 12,048 directories of a few KiB each,
and it makes the folder churn.

**Ranking:
A > B**,
because:

- A over B:
  A keeps a live workspace's tree,
  which is the one rule the tree pass was written around,
  while B gives that rule up for the ledger-only trees and re-creates the folder on the next run;
  A's cost is a directory and a small file each,
  stated and not a reason for the rank.

## How each option meets the four failures

Failure 1,
a build running while the deletion lands:

- Decision 5 A:
  met for every cooperating build,
  because the cleaner holds the same lock the build takes before it computes any fingerprint,
  and a build that meets it waits and then builds against what is left.
- Decision 5 B:
  met,
  at the cost of the pass waiting.
- Decision 5 D:
  met only down to the race between the last read and the claim.
- Decision 5 C:
  not met;
  it is the measured failure.
- Decision 4 A does **not** make a race harmless:
  the record's arm 4 deleted whole unit folders under a running build and the build failed with exit 101,
  so what protects the build is the lock and never the unit granularity.

Failure 2,
a build script's output gone while its fingerprint stays:

- Decision 4 A:
  cannot occur,
  because both halves leave under one lock,
  fingerprint first in the old layout,
  and a half-claimed unit leaves outputs without a fingerprint,
  which cargo rebuilds from.
- Decision 4 B:
  cannot occur either,
  since the whole tree goes.
- Any option that removed `out/` alone would reproduce it,
  and none here does.

Failure 3,
a tree copied from another:

- Every option of decision 4 removes that copy's units on the first pass after it is made,
  because the wrapper keeps the origin's modification times,
  so a copy's units are as old as the origin's.
  What differs is what can be done about it:
  - decision 2 B keeps the copy's units for one bar after the copy,
    because the copy's status-change times are the copy's;
  - decision 1 B makes them young again the first time a build uses them,
    so one build in the copy protects them,
    and a copy nobody builds in is the one nothing needs;
  - the tree this page stands on is such a copy,
    and its 1,857 units are removed by every bar of a day or more under decision 2 A.
  Whatever is chosen,
    the first pass after a copy is the pass that decides whether copies are warm,
  and the record of that pass (decision 10) is where a person would see it.

Failure 4,
a test binary a runner is about to start:

- No option here closes it.
  The process scan sees what is held,
  and `cargo nextest` holds nothing between starting tests.
  What the options change is how often it can happen:
  - a bar of a day removes the units of trees builds wrote to today (5.25 GiB in 39 trees of sample 3),
    which are the trees a runner is likeliest to run in,
    and it also removes a test binary built between one and seven days ago,
    which the seven-day grace protects today;
  - a bar of three days or seven days removes none of the units in sample 3's trees written to within a day,
    and a bar of seven days is the grace that protects today;
  - decision 1 B makes a binary the build just listed young for a whole bar,
    because listing the binaries is that build's use of their units;
  - the README's own remedy stands:
    run the tests before a second build of the same workspace,
    or give that build its own build folder.

## The questions for the owner, in the order they must be answered

Each question is one decision from "The decisions,
in the order they must be answered".
Each recommended option is the first of that decision's ranking,
where the ranking still stands,
and each says what a yes leaves undecided.

1. **What does "not built for a day" read:
   the unit's last write,
   or its last use?**
   Recommended:
   B,
   the unit's last use through cargo's `mtime-on-use` experiment.
   A yes leaves undecided:
   whether the shadow sets `unstable.mtime_on_use` in the Cargo configuration its `cargo` reads,
   or passes `-Z mtime-on-use` to the child only (which is an error on a stable child,
   so a shadow forwarding to a stable toolchain has one spelling only);
   what the reader reads instead of `invoked.timestamp` and the first `*.json`
   (the newest modification time of the files in the fingerprint directory,
   or the hash file named by its prefix);
   and whether depending on a nightly experiment is acceptable on a machine whose cargo is a nightly anyway.
   A no,
   with A,
   leaves the bar reading last build rather than last use.

2. **Does the fingerprint file's status-change time floor the age?**
   Recommended:
   B,
   the newer of the timestamp decision 1 reads and that file's status-change time.
   A yes leaves undecided:
   which file's status-change time is read (the one decision 1 reads,
   or every file of the unit),
   and whether the report prints both times so a person can tell a copy from a write.

3. **What happens to a unit another unit still links against?**
   Recommended:
   A,
   remove on the bar's evidence alone and let the units above rebuild.
   A yes leaves undecided:
   whether the dependency relation is read for any purpose at all
   (a report line naming the units a removal will make rebuild,
   or option B later),
   and what the report says when a removal is followed by a cascade in the next build.

4. **What is removed together?**
   Recommended:
   A,
   one unit whole in both layouts,
   and a tree only on the evidence the tree pass already requires.
   A yes leaves undecided:
   what the report must say when a unit's paths are partly gone already (a killed earlier pass),
   and whether a partly removed unit is retried or reported (today it is reported,
   and the summary names what stayed).

5. **Which lock is taken,
   and what does a build that meets the cleanup do?**
   Recommended:
   A,
   every lock file of the profile directory that exists,
   taken without waiting,
   and a busy directory skipped.
   A yes leaves undecided:
   whether a skip counts against the pass's bound,
   and whether a directory skipped in several cycles is named in the report.

6. **What is the bar?**
   **No recommendation.**
   The owner's words name a day ("once it was not built for a day"),
   and the samples cannot order the four options against each other for this folder:
   they give each bar's removals inside each of three sets of trees,
   and nothing about what the removed units would have been used for.
   Recommending a bar other than a day would depart from the owner's words,
   and that departure is what this question asks the owner to weigh:
   a day removes 147.03 GiB of sample 3's 175.42 GiB and 25.48 GiB of sample 1's 27.00 GiB,
   three days removes 10.39 GiB and 23.52 GiB,
   seven days removes 7.27 GiB and 20.58 GiB,
   and thirty days removes nothing in either.
   Each bar's recompile cost is measured only for a toy workspace and one real crate,
   and in a live tree it is paid once per bar per tree.
   A yes leaves undecided:
   what any bar would remove from the whole folder (nothing measured it),
   and whether the bar's yields in sample 3's retired-toolchain trees are what the owner is trying to bound at all.

7. **Is the bar also an option a person can pass on one run?**
   Recommended:
   B,
   a stated number and a per-run override that names itself in the report.
   A yes leaves undecided:
   whether a real run may use an override at all,
   or only a dry run,
   and which number a pass's record keeps when the two differ.

8. **What becomes of the mechanisms beside the bar?**
   Recommended:
   A,
   the age bar as a third planner in the units pass,
   between the older-compiler sweep and the size caps.
   A yes leaves undecided:
   whether the sweep keeps its seven-day grace while the bar is shorter,
   and whether a profile directory's report sums the rules or keeps them apart.

9. **Does the bar reach incremental state?**
   Recommended:
   A,
   leave it,
   and report what is kept.
   A yes leaves undecided:
   what bounds 26.92 GiB of incremental state in the folder the tool measures as the live one,
   and whether a later release takes option B on the record's arm 3C and arm 5 as its evidence.

10. **What can a person read afterwards?**
    Recommended:
    C,
    a per-pass record with a per-tree summary first and per-unit lines under a stated cap.
    A yes leaves undecided:
    how many passes are kept,
    where the record lives,
    and whether a dry run's record is written at all.

11. **What does the pass do about the trees that hold nothing but a ledger?**
    Recommended:
    A,
    leave them to the tree pass's existing evidence,
    and report how many trees held no profile directory.
    A yes leaves undecided:
    whether the shadow should stop leaving a ledger where it built nothing (option B),
    and whether the report gives the counts per tree shape.

The owner's answer of 2026-11-28 said the proposal should come "under cargo's own lock".
Decisions 1 to 7 are that lock's neighbours,
and decision 5 is the lock itself.

## What was not measured

- No unit was removed on the real folder,
  so the pass's cost in a real removal is not measured;
  the plan's figures (0.71 s per tree,
  0.52 s per profile directory) are the only ones.
- The cost of a rebuild a bar causes was not measured for any real crate:
  the record's factors (5 to 9 times warm for a dependency cascade,
  29 to 35 for a whole toy unit,
  36 to 41 for a small real crate,
  and roughly 250 to 300 for a 135-package crate) are the whole of it,
  and none of them was taken on a tree a bar had emptied.
- No scan covered the whole folder:
  the three samples are 147,
  79 and 479 trees of 16,800,
  and the folder-wide figures this page quotes (16,800 trees,
  3.2 TiB used,
  35,272,159 inodes) are listings and `df`,
  not measurements of units.
  So what any bar would remove from the folder is unknown.
- Which trees of the samples are copies of another tree was not measured,
  so the share of "trees written to within a day" that is copies is unknown.
  One tree was read and is a copy (the example),
  and that is the whole of the evidence.
- The GiB figures are allocated bytes,
  not freed disk;
  where trees share extents,
  deleting one copy frees nothing,
  and that was not measured.
- The age of an incremental directory was not measured,
  and neither was the cost of losing one beyond arm 3C's 53 ms and arm 5's 18 files.
- Whether a copied tree's units actually validate in their new workspace was not run;
  it rests on cargo's source (a path source hashes relative to the workspace root)
  and on the wrapper's own record that it reuses the state for registry and git dependencies.
- Whether `-Z mtime-on-use` writes anything outside the fingerprint hash file in a larger workspace,
  and what it costs on a build of 155,304 units,
  was not measured;
  the probe was one unit in a toy workspace.
- How long one unit's compile holds the build lock was not measured;
  the 200-attempt probe shows only that the lock was held at some moment in four seconds.
- The dependency relation was not resolved:
  which unit directory a recorded dependency names was neither implemented nor measured,
  so decision 3's option B is unbuilt and its cost in reads is an estimate.
- The reader change decision 1 option B needs was not written or tried.
- The fixture of this revision cannot give a file an old status-change time,
  because only the kernel writes it;
  what it measures is the direction a metadata change moves it.
  No snapshot was made on this host,
  so what a dataset snapshot keeps is stated from the kernel's rules and not measured here.
- The 624 unreadable units of sample 3 and the 10 of sample 2 were counted,
  not diagnosed.
- No probe ran a container's cargo against a lock the host holds;
  that rests on the plan's probe of 2026-11-04.
- The service's own journal was not read,
  and no unit of the service was started.
- No pass was run beside a concurrent build,
  so what a skipped directory costs across a series of passes is not measured,
  and today's length of one cycle of the units pass is unknown.
- Of the folder,
  only one tree was listed at all (the example),
  read-only,
  and only the directories and files this page names.

## The outside sources, with their links

Cargo at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
the commit the installed `cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)` reports.
Each link is to the passage this page cites,
and each line range was fetched again at that commit while this text was written.

- The build directory's lock,
  its fine-grain variant,
  the NFS case,
  the target directory's two lock files and their purpose,
  and the words about blocking:
  [src/compiler/layout.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L261-L305)
  and [its doc comment](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/layout.rs#L225).
- `flock`,
  the message a contended attempt prints,
  and the shim over `File::lock`:
  [src/util/flock.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/util/flock.rs#L418-L445)
  and [the shim](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/util/flock.rs#L494-L506).
- The order a build takes the lock and then computes fingerprints,
  and the runner that consumes itself so the lock drops:
  [src/compiler/build_runner/mod.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/mod.rs#L169-L195)
  and [the layout it prepares](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/mod.rs#L417-L445).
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
  [the comparison and the touch](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L2016-L2028)
  and [the unstable reference](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/doc/book/src/reference/unstable.md#L174-L183).
- The dependency graph a fingerprint records,
  and the three ways a dependant goes stale:
  [the dependency record](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L599-L611),
  [its constructor](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1411-L1437),
  [a dependency's changed information](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1225-L1229),
  [a stale dependency's files](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1294-L1310)
  and [a dependency built after the dependant](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/fingerprint/mod.rs#L1316-L1330).
- Every unit of the closure checked,
  and the recursion into dependencies:
  [src/compiler/mod.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/mod.rs#L243-L291).
- The unit directory's file names,
  the per-unit lock path,
  the message cache and the metadata hash:
  [src/compiler/build_runner/compilation_files.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L318-L329),
  [the message cache](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L362-L365)
  and [the metadata hash](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/compiler/build_runner/compilation_files.rs#L974-L980),
  with [src/workspace/source_id.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/workspace/source_id.rs#L562-L579).
- Garbage collection reaching only the global cache:
  [src/workspace/gc.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/workspace/gc.rs#L282-L288).
- `cargo clean` without a spec taking no lock,
  and `cargo clean -p` asking for both:
  [src/ops/cargo_clean.rs](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/ops/cargo_clean.rs#L126-L139)
  and [the package clean](https://github.com/rust-lang/cargo/blob/ae8f06eb41b8c4a534d0f280f1b9d287f45ead73/src/ops/cargo_clean.rs#L201).

`cargo-sweep` at `94a7cf012d40d314896c0fa6986132b0a1e931ba`,
the head of its `master` branch on 2026-11-28:

- The age judgement by access time:
  [src/fingerprint.rs](https://github.com/holmgr/cargo-sweep/blob/94a7cf012d40d314896c0fa6986132b0a1e931ba/src/fingerprint.rs#L109-L123).
- The directory it reads,
  which is `cargo metadata`'s target directory:
  [src/main.rs](https://github.com/holmgr/cargo-sweep/blob/94a7cf012d40d314896c0fa6986132b0a1e931ba/src/main.rs#L63-L67).

## What this page's figures rest on

- Cargo's behaviour rests on its source at `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
  the commit the installed `cargo 1.102.0-nightly` reports,
  fetched again while this text was written and checked line by line against the citations in this page,
  and on the four probes of a toy workspace in the earlier round's scratch folder:
  the lock's name and blocking behaviour,
  the empty write of a fresh build,
  the single write of `mtime-on-use`,
  and the unit directory's file names.
- The unit and tree counts,
  the GiB figures and the bar results rest on three read-only scans of `/home/user/.cargo/build`
  and on one hand-made build base,
  each with the script and the command recorded in the earlier round's report.
  The script's rules are stated under "A bar's removals,
  measured" so that a reader can re-implement them.
- The tool's own numbers rest on two dry runs of the installed `cargo-shadow lean run --dry-run --only units`
  against a `CARGO_HOME` of the earlier round's own,
  one over a mixed base of this machine's checkouts and the hand-made base,
  and one over that base alone.
- What a copied tree's times look like rests on one tree listed and `stat`ed read-only (the example),
  and on the wrapper's own source at the lines cited beside it.
- What a status-change time does rests on one fixture of this revision's own,
  whose script is `measure-age-fields.ts` and whose output is `measure-age-fields-output.txt`,
  both in this round's scratch folder,
  and on the kernel's rule that only it writes a status-change time.
- Nothing here rests on a stand-in for another program's output.
  The two copies in the fixture stand in for the wrapper's clone and say so where they are made.

## What the second gate read found in this revision, not yet applied

Lifted 2026-11-28T23:16:29-05:00 by the coordinating session's script from the read's own text,
which stood in scratch that expires.
The words under this heading are the reader's and not this page's,
so "I" in them is the reader.
The read was made at `main` `df4efcf731`,
by a reader of the same model vendor as the session that coordinated the work,
so it is a second pass and not an independent review,
and its text was written at 2026-11-28T23:08:59-05:00.
Its counts are **7 High**,
**11 Medium** and **14 Low**.
No revision has applied these findings,
and the questions of this page have not been put to the owner.

### Verdict


**The page is not ready to be put to the owner.**
The structure is sound,
what it says about cargo is right (thirty-eight cited ranges fetched and held),
and the four earlier High findings are closed.
But seven things would make a decision rest on a false,
missing or bundled statement,
and eleven ranking reasons need repair.

Counts:
**High 7,
Medium 11,
Low 14.**
I graded by the brief's own rule:
High is a false,
missing or bundled statement,
or a mechanism an option would need that the page does not say.
By that rule High 3 to 7 are High although each is a bounded edit and the recommended answer survives in most of them;
High 1 and 2 are the two I would block on whatever else were fixed.

Must change before the owner is asked:

1. **Correct what the page says the tree pass does,
   and what state `nightly-2026-11-16` is in** (High 1).
2. **Make the questions in the last section stand alone** (High 2).
3. **State what decision 1 B does for the first bar after it is switched on** (High 3).
4. **Fix decision 3's premise that every dependency is in the same profile directory** (High 4).
5. **Say what a folder-wide dry run needs,
   and stop calling it the only way** (High 5).
6. **Separate the fate of the tree rule from question 4,
   and remove or reorder the duplicate options** (High 6).
7. **Ask whether the bar covers the checkouts' `target/` directories** (High 7).
8. Repair the ranking reasons the page's own data or the tool's code contradict (Medium 1 to 11).

The four earlier High findings:
**all four closed**,
with residue noted under each.

### The four earlier High findings


**(a) The units another unit links against:
closed.**
Decision 3 exists,
has three options with how each works,
what it stores,
what it gives up,
an example and a ranking,
and its consequences come from cargo's source that I fetched
(`DepFingerprint` 599-611,
the three ways a dependant goes stale 1225-1229,
1294-1310,
1316-1330,
the rebuild's dep-info rewind 251-258).
The recorded measurement (arm 2,
279 ms against 30 to 60 ms,
`Dirty bin-prints ...: info of dependency ... changed`) is in the record.
Residue,
not a reopening:
its premise about profile directories is false for builds that name a target (High 4),
and its A-over-B reason assumes the other answer to decision 1 (Medium 2).

**(b) The example tree,
the withdrawn sentence,
the status-change rule:
closed.**
The section "A copied tree,
and the tree this page stands on" is accurate against my `stat`;
the withdrawn sentence is quoted and corrected;
decision 2 B weighs the rule with what it cannot protect (a snapshot-kept copy,
any metadata change on a survivor)
and with a fixture whose output (`measure-age-fields-output.txt`) matches the page's text.
Residue:
"is there a timestamp that says when a tree was made" is answered "for a copied tree",
but the tree directory's birth time says that for any tree (Low 8);
the rate of metadata changes on organically built units was not looked at (Low 14).

**(c) Reading a unit's last use:
closed.**
Decision 1 B now says what the reader reads today (`invoked.timestamp`,
else the first `*.json` by name,
`lean_unit_reader.rs:147-163`,
verified),
what `mtime-on-use` touches (the extensionless hash file,
`fingerprint/mod.rs:2023-2028`),
and that the change is one function called from both layouts (`read_old_layout` 222-259,
`read_new_layout` 269-311,
verified).
Residue:
the first bar after switch-on still reads last build (High 3),
and the reader's `invoked` also feeds the sweep and the caps (Medium 1).

**(d) The bar:
closed.**
Question 6 has no recommendation,
restates each bar's removals and keeps from the samples,
and says in plain words that any bar
other than a day departs from the owner's words and that the departure is what the owner is asked to weigh (2321-2326).
Residue:
two examples still presume a three-day service bar (Low 6),
and question 6 does not stand alone (High 2).

### High


#### High 1: the tree pass is said to keep every live workspace's tree, and `qualifies` does not; and the page calls a pinned toolchain retired

Page lines 1340-1341,
1373,
1383,
1867,
1887-1888,
1893,
1906,
2117-2120,
2135-2143,
2174-2178, 2335.
Quotes:
"The tool's strongest property stays:
a tree whose workspace is alive is never removed."
(1340-1341);
"`qualifies` keeps it while that workspace exists" (2119-2120);
"The 12,007 ledger-only trees of the retired toolchain,
and the 41 of the toolchain pinned today,
are kept by the tree pass while their workspaces exist" (2135-2138);
"Nothing bounds them,
and they are the majority of the trees any pass walks."
(2142-2143);
"Any bound inside a tree whose workspace is alive,
which on sample 3 is 175.42 GiB in 479 trees whose workspaces may all be alive" (1887-1888);
"where D leaves 175.42 GiB of sample 3 and 12.96 GiB of sample 2 with no rule at all" (1906).

Expected,
from the code.
`qualifies` (`lean_idle_trees/tree_qualification.rs:42-143`) has `_ if toolchain_retired => (policy.idle_seconds, "its toolchain is retired")`
as its **first** arm,
before `Workspace::Known(root) if !missing(root)`,
the arm that keeps a tree whose workspace exists.
`toolchain_retired` is true for a `Keyed` tree whose dated nightly no checkout pins and no rustup setting names
(`lean_run/retired_toolchains.rs:36-52`,
`pins_in` and `pinned_by`,
`lean_rustup_toolchains.rs:135-294`).
So every tree under a retired toolchain,
ledger or not,
workspace alive or not,
is removed once idle seven days (`lean_policy.rs:41`).
The code comment says so:
"a tree under a toolchain nothing pins cannot be built again whatever its leads name".
This order is not new:
`git diff 1b34064291 HEAD` (the page's base against `main`) shows the retired arm as unchanged context.
The earlier review's Medium 6 said the same ("go seven days after that toolchain is retired,
whatever its workspaces do"),
the revising report marks it held,
and the page still states the opposite for the trees of that toolchain.
The page states the rule correctly once,
at 1325-1326,
and contradicts it elsewhere.

What I read today (`keep/evidence-worktree-pins.txt`,
23:06):
seven of the nineteen registered worktrees still pin `nightly-2026-11-16` in the files `pins_in` reads;
the main checkout and eleven worktrees pin `nightly-2026-11-28`;
rustup's `settings.toml` names no nightly.
So by the tool's own definition `nightly-2026-11-16` is **not retired today**,
and builds in those seven checkouts can still write into its folders.
Then:

- The page's repeated label "retired" ("the retired toolchain",
  "sample 3's retired-toolchain trees",
  2135, 2335) is wrong today.
  Its sentences about those trees are true today only because seven checkouts have not yet rebased.
- The moment the last of the seven is rebased or removed,
  the tool starts a seven-day clock on all 12,486 trees under that toolchain,
  ledger-only or built,
  and removes each after seven idle days whatever its workspace does,
  including the 479 built trees of sample 3 and their 175.42 GiB of units.
  That is a mass removal by an existing rule,
  and the page nowhere says it is coming.
  What a one-day bar adds in sample 3 is then at most those days.
- Decision 11's premise ("Nothing bounds them"),
  its ranking reason (A over B:
  "A keeps a live workspace's tree"),
  decision 4 A's "strongest property" sentence,
  decisions 4 B and 8 C's "contradicts the rule that a live workspace's tree is never removed",
  and decision 8 D's "no rule at all" for sample 3 (and "no rule may touch" for sample 2, 1893) and the A-over-D reason built on them,
  all describe the tree rule as keeping a live workspace's tree whatever the toolchain.
  Sample 3 has rules:
  the tree rule once its toolchain is retired,
  and the sweep (the page's own 7.27 GiB).
- The "live tree" reading of sample 3 in decisions 6 and 8 holds today only through those seven worktrees.
  Sample 1's template-shape trees are never retired and may be live;
  sample 2 has nothing older than a day.

How checked:
read `tree_qualification.rs`,
`retired_toolchains.rs`,
`pins_in`,
`pinned_by`,
the tree loop at `lean_idle_trees.rs:230-300`;
`git diff 1b34064291 HEAD` for the three files;
grepped the page for "retired",
"workspace is alive",
"workspace exists";
read the pin files of each worktree with `rg` over named files.
Caveat:
my pin read matched the date in any of the four files per worktree,
and did not say which file carried it.
I did not run `lean` (a `--only trees` dry run would answer which trees are idle and under which toolchain).

#### High 2: the questions do not stand alone

Page lines 2253-2384.
The section gives,
for each decision,
only the recommended option,
named in the page's own labels,
plus what a yes leaves undecided.
It lists no other option,
no mechanism,
and no cost.
The owner "will be asked those questions",
and the answer is built into a tool that deletes unattended.
Eight of eleven questions use terms the question never defines.
Per question,
what it lacks:

- **1** ("What does "not built for a day" read:
  the unit's last write,
  or its last use?"):
  what the last write is (the finish of the last build),
  what `mtime-on-use` is and that it is a nightly-only cargo experiment,
  what B costs (one write per unit per build,
  a reader change,
  nothing for builds that bypass the shadow),
  and the reason for B (units a build used reading old).
  "The shadow" and "a stable child" are internal.
- **2** ("Does the fingerprint file's status-change time floor the age?"):
  what a status-change time is,
  why a floor (copied trees),
  and what the floor gives up (any metadata change reads as a write).
- **3** ("What happens to a unit another unit still links against?"):
  what "rebuild" costs (the page's 5 to 9 times warm,
  on a toy),
  and the two options not recommended.
- **4** ("What is removed together?"):
  "both layouts" and "the tree pass" are undefined;
  the alternative (a whole tree by age) is not named.
- **5** ("Which lock is taken,
  and what does a build that meets the cleanup do?"):
  "lock file of the profile directory",
  the three other options,
  and the consequence that a directory that is always building is never cleaned.
- **6** ("What is the bar?"):
  "sample 1/2/3" and "retired-toolchain trees" are not defined anywhere in the section;
  it lists thirty days (not an option) and omits D,
  no bar (Low 10);
  it omits what a bar under seven days adds for a test binary built one to seven days ago (Medium 11) and the idle statistic.
- **7** ("Is the bar also an option a person can pass on one run?")
  is nearly standalone;
  it lacks what the override costs ("a real run with an override is a deletion at a number the service does not use",
  1777).
- **8** ("What becomes of the mechanisms beside the bar?"):
  "the older-compiler sweep",
  "size caps",
  "units pass" are undefined;
  the three other options are not named.
- **9** ("Does the bar reach incremental state?"):
  "incremental state" and "the record's arm 3C and arm 5" are undefined.
- **10** ("What can a person read afterwards?")
  is nearly standalone;
  the alternatives (journal only;
  a record without a summary) and the "stated cap" are not stated.
- **11** ("What does the pass do about the trees that hold nothing but a ledger?"):
  "ledger" and "tree pass" are undefined;
  option B changes another program (the shadow).

Expected:
each question with every option in one or two plain sentences (how it works,
what it costs,
why it ranks where it does),
and every term defined where it is used,
as the project's own rules on asking for decisions require.
How checked:
read the section as the only text,
term by term.

#### High 3: decision 1 B reads last build, not last use, for a whole bar after switch-on

Lines 1006 ("The bar then reads "not used for a day""),
1039 ("in a tree in daily use the units a build used are the units it keeps"),
question 1 (2267-2275).
Expected:
cargo touches the hash file only when a build runs with the experiment on (`fingerprint/mod.rs:2023-2028`);
every existing hash file carries its build time until a touching build runs.
A unit built a week ago and used yesterday reads a week old,
and a one-day bar removes it at the first pass,
exactly as under A,
before any build has refreshed it.
For a bar's length after the experiment is enabled (and for good for builds that bypass the shadow),
B is A.
The recommendation,
and the figure that ranks B over A (5.25 GiB),
describe the steady state only,
and the owner is shown "reads not used" with no transition.
What a builder must decide alone:
when the bar may start deleting after the experiment is on (a delay of one bar,
or a dry-run-only first period).
Question 1's list of what a yes leaves undecided omits it.
How checked:
cargo source above;
`lean_unit_reader.rs:147-163`.

#### High 4: decision 3's premise about profile directories fails for builds that name a target

Lines 1192-1193 ("every unit of a profile directory is in that directory and so is every dependency of every unit there"),
1231-1233,
1255-1259.
Expected:
`prepare_units` makes a host layout and one layout per target kind (`build_runner/mod.rs:435-448`),
each its own `<build>/[<triple>/]<profile>` directory with its own `.cargo-build-lock` (`layout.rs:239-243,272`).
With a target,
build scripts and proc macros live in the host profile directory and their dependants in `<triple>/debug`.
The tool's own `profile_dirs_of` doc names `<triple>/debug` and `dylint/debug` as shapes it finds.
Options B and C would need to read,
and lock,
two profile directories at once,
and the tool's loop judges one profile directory at a time (`apply_removals` takes one).
That is a mechanism the option would need and the page does not say.
The recommended A does not depend on it.
Related,
inside option B:
"How it works" resolves a dependency by the hash in its hash file (1231-1233),
which works because the JSON's dependency tuple is `(pkg_id, name, public, dependency fingerprint hash)` (`fingerprint/mod.rs:761-773`),
the value a unit's hash file holds (`:1977`);
the Cons say "a pass must match by crate name" (1256-1259),
which omits the field the "How it works" uses,
and "What was not measured" (2426-2428) then calls the relation unresolved.
How checked:
cargo source (fetched);
`lean_build_trees.rs:230-253`.

#### High 5: decision 7 B's only claimed benefit is not deliverable as described, and its order is circular

Lines 1773 ("It is the only way to get a bar's folder-wide figure before the owner commits to a bar"),
1784-1785,
1725,
1769-1771, 601.
Expected:
(a) not the only way:
the first round's script computed all four bars read-only over three sets of trees and could be pointed at more.
(b) a dry run has the same five-hour default deadline as a real run (`lean_command.rs:205-208`,
`RUN_DEADLINE_SECONDS`),
a pass over every profile directory is,
on the page's own dated figure (1829,
the plan's 2026-11-10 measurement;
today's length is unknown,
1436),
longer than that,
a dry run also sizes every unit it would remove (`bytes_of_removals`,
`lean_unit_removal.rs:145-160`),
and "a dry run never moves" the recorded position (`lean_run.rs:127-130, 232-233`;
page 601),
so each dry run starts where the last real run stopped and ends at its deadline.
A folder-wide figure needs a long `--deadline-minutes` and hours of reads,
which the page does not say.
(c) each planner's dry-run line is computed against the unremoved folder,
so lines for several planners overlap and cannot be summed.
(d) decision 7 "follows decision 6" (1725),
yet its stated value is to inform decision 6:
the owner is asked the number before the option that would let him measure it.
How checked:
read `lean_run.rs`,
`lean_command.rs`,
`sweep_and_cap`.

#### High 6: question 4 bundles the unit rule with the fate of the tree rule, which the owner named as open

Lines 74-91 and 2298-2306;
the owner's record (1922-1924 at the merge):
"Whether the cleanup service keeps its other rule for build trees,
a worktree gone and seven idle days,
beside removal by age."
The page's account of what is open (74-91) quotes only the middle bullet and never mentions this one.
The question is carried inside decision 4 A ("one unit whole in both layouts,
and a tree only on the evidence the tree pass already requires"),
so the owner cannot say "unit whole,
and drop the tree rule" or "unit whole,
and also a tree bar".
The tree rule and the bar also interact in a way the page does not show (High 1:
for a retired toolchain the tree rule removes trees).
Related,
and in the same repair:
8 C is 4 B again ("The age bar becomes a third idle period in the tree pass",
1861,
against 1367);
8 D is 6 D again ("Leave the units pass alone",
1877,
against "No bar,
size caps only",
1674);
the number of the bar (6) and its override (7) are asked before whether the bar exists as a planner of the units pass (8),
so 6 A with 8 D,
and 4 A with 8 C,
are answers that contradict each other,
and the page itself says 8 C "contradicts decision 4's ranking" (1875).
How checked:
the owner's section;
the question list.

#### High 7: scope over the checkouts' `target/` directories is never asked

Lines 1439-1440 ("the units pass also lists the target directories of the checkouts,
which no sample counted"),
1022-1027,
1795-1815,
question 8.
Expected:
`unit_profiles(base, checkouts)` returns the host base's profile directories and every checkout's
(`lean_run/unit_profile_listing.rs:44-65`;
the in-tree cap is 12 GiB,
`lean_policy.rs:79`).
A third planner in `sweep_and_cap` (decision 8 A) reaches all of them,
container-built `target/` directories included,
where decision 1 B writes nothing and the age stays "last built" (the page's own "unsafe direction",
1026-1027).
The owner's words are about "cargo's build folder";
whether the bar covers the checkouts' directories is a decision the page leaves to the builder,
and question 8's "A yes leaves undecided" does not list it.
How checked:
read the listing and the page's 1022-1027.

### Medium


#### Medium 1: the reader change also changes the sweep and the caps

Lines 986-991 ("So this option changes the reader in one function,
and both layouts with it"),
1144-1148 ("It costs one extra field of a `stat` the reader already makes"),
questions 1 and 2.
Expected:
`Unit.invoked` is the one time the reader produces,
and the sweep and the caps judge it against the seven-day grace
(`lean_sweep_plan.rs:83`,
`lean_size_caps.rs:107,123`).
Changing `compiler_in` (decision 1 B) or flooring it with the status-change time (decision 2 B) makes the grace of the shipped planners mean
last use or the floored time too,
not only the new bar.
That keeps more units,
which is safe,
but it is a change to shipped behaviour the page does not state,
and a builder would choose between one reader and two.
How checked:
read the three files.

#### Medium 2: decision 3's A-over-B reason assumes the other answer to decision 1

Lines 1184 ("It needs decision 1 and 2 only for the numbers it reads."),
1243-1244 ("which in a live tree is never"),
1300-1301
("B's rule keeps every old unit that has a young dependant and so removes almost nothing in a tree in daily use");
against 358-361 and 2225-2227.
Expected:
under the recommended 1 B,
a build that uses a unit touches the hash file of every unit in its dependency closure
(`compiler/mod.rs:243` and 286-291;
the page says so itself).
An old dependency then has no young dependant that a shadowed build used,
so B and A remove nearly the same set in shadow-built trees,
and "almost nothing in a live tree" is true only under 1 A.
It is also unmeasured:
the relation was never resolved (2426-2428).
The recommended A is still defensible,
but the reason given is not one the page's other recommendation supports,
and the page says decision 3 does not depend on decision 1 when its ranking does.
How checked:
cargo source;
the page's own failure-3 passage.

#### Medium 3: decision 4 B's figures contradict its own rule

Lines 1361-1367 (rule:
"Remove the tree directory when the tree,
not a unit,
is older than the bar"),
1375-1383 ("46 of them hold a unit older than a day,
so tree removal takes the whole of those 46 trees ... at least the 25.48 GiB ...
at most 27.00 GiB"),
1396-1398 ("B removes at least 25.48 GiB and at most 27.00 GiB"),
and the same criterion at 1869-1871
(8 C:
"46 trees of sample 1 and 436 trees of sample 3 hold a unit older than a day ... under C every one of them goes whole").
Expected:
a tree is removed under the rule only if its newest entry is older than a day.
The tool's own measure of that (`last_activity`,
`lean_build_trees.rs:285-324`) reads the modification time of each unit's fingerprint directory and of the files one level below it,
so a tree holding a unit younger than the bar is not idle,
and the rule can take no unit younger than the bar.
By the first round's measure (a close cousin,
which also reads file times),
6 of sample 1's 23 trees written to within a day hold 5,861 removed units and 5.49 GiB of the 25.48 GiB,
and the rule spares them:
at most 25.48 - 5.49 = 19.99 GiB of sample 1's units,
not "at least 25.48",
and not the 1.51 GiB beyond the age that line 1381 says it can take.
(The criterion "holds a unit older than a day" is the set the earlier round's script counted,
46 and 436,
and is not the rule.
The two measures were not compared tree by tree,
so 19.99 is an upper bound from the page's own figures,
not a measurement of the tool.)
Option A still ranks first on other grounds (the unit is the object;
the tree rule's evidence is not used);
the byte comparison in the ranking sentence is wrong,
and the owner is told B takes more than A when under its stated rule it takes less.
How checked:
the JSON of sample 1 (`hash-sample-00-01-summary.json`),
the rule text,
`last_activity`.

#### Medium 4: decision 5's reasons for A over B misdescribe the tool and use a stale figure as current

Lines 1556-1559 ("which matters because the pass over this folder already costs more than its bound;
a skipped directory is reached again in
the same cycle as any other directory the pass has not got to,
and one that is stale is not lost"),
1493-1495 ("a pass already needs 9.9 hours").
Expected:
(a) a skipped directory is not reached again in the same cycle:
`sweep_and_cap` counts it as judged (`judged += 1`,
`lean_run_steps.rs:184`),
the recorded position is the last judged directory (`lean_run/mechanism_dispatch.rs:125-134`),
and the page says so itself at 1431-1435 and 1441 ("A profile that builds continuously is therefore never cleaned").
A directory not yet reached this cycle is reached on the next pass;
a skipped one waits a whole cycle.
(b) "already costs more than its bound" is the plan's 2026-11-10 measurement:
33,804 trees and 68,755 profile directories (`lean_policy.rs:114-145`).
The folder now has 16,800 trees (page line 106),
the page says today's cycle length is "unknown" (1436,
2443),
and the units pass reaches only the trees that hold a profile directory.
The undated present tense in the ranking sentence and in 5 B's Cons (1493-1495) is not supported;
8 A (1828-1829) dates it correctly.
(c) 5 D over C (1563-1567) says C "does neither" (read the lock table and re-check before each claim),
while C's own text says it relies on "the `/proc` scan and on checks before and after the claim" (1501);
D's window "microseconds wide" (1538) was not measured.
How checked:
read the loop and the dispatch;
read `lean_policy.rs`.

#### Medium 5: "two lock cycles per directory today" is an upper bound written as the count

Lines 1463-1465 ("so two lock cycles per directory today (sweep,
then caps) and three if an age planner is added"),
1813-1815.
Expected:
`apply_removals` reads the profile and plans **before** the guard and returns when the plan is empty
(`lean_unit_removal.rs:333-342`);
the lock is taken only for a planner that has something to remove in that directory.
What each planner always costs is one more lock-free read of every unit's fingerprint head (`read_profile`),
and the cap also sizes every unit's bytes.
The page prices the extra planner in lock cycles and omits the read.
How checked:
read `apply_removals` and `SizeCap::plan`.

#### Medium 6: decision 6 D says legacy trees "have no unit rule at all"

Line 1685 ("12,007 ledger-only trees and 4,233 legacy trees have no unit rule at all").
Expected:
`unit_profiles` lists the profile directories of every tree `list_trees` returns,
and `list_trees` returns both layouts
(`lean_run/unit_profile_listing.rs:49-64`,
`lean_build_trees.rs:166-190`),
`TreeKind::Legacy` included.
The sweep and the host cap (24 GiB) judge those directories.
Sample 1 holds 29,665 of its 30,031 units in such trees.
What is true is that the tree rule never calls a `Legacy` tree retired (`tree_qualification.rs`,
`TreeKind::Legacy => false`)
and that the cap is far above what a profile directory holds.
The sentence overstates what D gives up.
How checked:
read the two files.

#### Medium 7: the idle statistic is read as a gap between builds, and applied to one bar only

Lines 1641-1645 ("below the median idle gap of this machine's worktrees ... so about half of live worktrees lose their units between two builds").
Expected:
`lean_policy.rs:31-33` records that 342 worktrees were idle (newest write among their top-level entries) a median of 5.4 days and 6.9 days at the 75th percentile,
measured once,
on 2026-11-07.
That is how long each worktree had been idle at one moment,
not the gap between two builds,
and it is a proxy for use of the build folder.
Read consistently,
a one-day bar is below the median by more than four days,
and a seven-day bar is above the 75th percentile by only a tenth of a day
(a quarter of those worktrees had been idle for longer than 6.9 days).
The page puts the figure in option B's Cons and nowhere else.
How checked:
read the policy comment.

#### Medium 8: decision 8's reasons for D over B, and A's pros, say what the sweep's own grace forbids

Lines 1841-1846 (B:
"where an age bar keeps them for the whole bar or removes them early if the bar is short"),
1824-1825 (A:
"the sweep keeps working where it is the only rule that does"),
1909-1913 (D over B),
question 8 (2352-2353).
Expected:
the sweep removes a unit of an older compiler only when `unit.invoked < now - GRACE_SECONDS` (`lean_sweep_plan.rs:81-86`),
seven days.
A bar of one,
three or seven days removes every such unit too,
at the same time or earlier,
provided the bar and the sweep read the same time (one reader,
Medium 1;
if the bar read a status-change floor or a last-use time that the sweep did not,
a copy's units would be in the sweep's set and not the bar's).
On one reader,
the sweep's unit set is inside the bar's for every bar the page offers (the page's own figures show it:
sample 3's seven-day bar selects the same 6,705 units),
so B gives up nothing on units,
and A's "only rule that does" is never true of units.
The sweep's real remaining role is the incremental directories it removes (`lean_sweep_plan.rs:87-92`),
which the bar does not touch (decision 9 A);
that cost of B is not stated,
and 9 A's "the sweep keeps removing" would be false under 8 B.
D over B also puts D above an option that bounds live growth,
in the same ranking whose first pair prefers A over D for exactly that reason.
The page half-saw this ("whether the sweep keeps its seven-day grace while the bar is shorter" is listed as undecided).
How checked:
read `OlderCompilerSweep::plan`;
the page's sample 3 figures.

#### Medium 9: decision 9 calls incremental state "unbounded", and ranks on a standard decision 6 withdrew

Lines 1925 ("so no unit-level rule bounds it"),
1953 ("stays unbounded"),
1996-1998,
question 9 (2361),
1957-1964 ("the sweep uses that field").
Expected:
`SizeCap` evicts incremental directories oldest first,
beyond the seven-day grace,
when a profile directory is over its cap
(`lean_size_caps.rs:109-114,126-130`),
24 GiB for a host profile directory (`lean_policy.rs:90`),
and the sweep removes older-compiler incremental directories.
The bound exists and is large;
the page should state its value against sample 2's figures.
The A-over-B reason ("B spends a deferred cost the record measured only once and only as zero",
"needs no evidence this page has") ranks by caution,
while decision 6 withdraws its ranking because costs are unmeasured;
the two decisions use different standards for the same gap.
How checked:
read `SizeCap::plan`.

#### Medium 10: "a measured cost" of 5.25 GiB, and a runner's likeliest trees, rest on a figure the page says counts copies

Lines 1050-1056 ("a proxy that is wrong exactly where this machine's folder is used,
at a measured cost on sample 3 of 5.25 GiB"),
2241-2243 ("the units of trees builds wrote to today (5.25 GiB in 39 trees of sample 3),
which are the trees a runner is likeliest to run in"),
against 637-651,
710,
2406-2409.
Expected:
the page says the directory measure counts copies,
says it never measured which trees are copies,
and says one tree was read and is one.
Calling the figure a measured cost of A,
and its trees ones builds wrote to today,
is the earlier review's Medium 10 again at the one place the ranking uses it.
B's price (one write per used unit per build) is also unmeasured (2420-2423).
The ranking may well stand;
the sentence that carries it should say "at most" and "trees whose directories were written".
How checked:
read the caveat block and the ranking sentences.

#### Medium 11: the withdrawn ranking leaves out the axis the record does order, and question 6 omits it

Lines 1601-1602 ("It is also below the seven-day grace that protects a test binary from being removed between its build and its run"),
2237 ("No option here closes it."),
2243-2246,
2319-2335.
Expected:
withdrawing a total order is right.
But the page's own record orders two things in opposite directions:
yield (a day removes most,
seven days least) and exposure of a test binary built one to seven days ago,
which the seven-day grace protects today
(`lean-build-dirs.md:1089-1094`;
the README's measured four failures of thirty tests)
and which any bar under seven days removes.
Question 6 gives only the yield figures;
the exposure,
and the idle statistic read correctly (Medium 7),
are the trade the owner is being asked to weigh.
How checked:
the failure 4 passage and the plan's lines.

### Low


#### Low 1: line citations to three files no longer fit `main`

`main` has moved since the page's base (`1b34064291`).
`lean_build_trees.rs:200-227` for `profile_dirs_of` is now 218-253;
`lean_build_trees.rs:353-372` for `Workspace::Known` is now `ledger_of` 348-380 and the `Known` return at 403-411;
`lean_idle_trees/tree_qualification.rs:42-97` is now 42-143.
At the base `profile_dirs_of` took only lock-file directories;
on `main` a directory holding `build`,
`deps`,
`incremental`,
`.fingerprint` or `examples` also counts.
So 136-137 ("returns nothing for a tree without a lock file") and 2111-2113 ("a tree with no lock file has no profile directory") are inexact on `main`
(true for a ledger-only tree,
which holds none of those either).
How checked:
`git show 1b34064291:package/cargo-shadow/cli/src/lean_build_trees.rs` against the working tree.

#### Low 2: "A yes leaves undecided" lists what the option text already decides, or is the option

Question 7 (2342-2343:
"whether a real run may use an override at all") against 1757 ("for a dry run as for a real one") and 1777;
question 10 (2369-2371:
"where the record lives",
"whether a dry run's record is written at all") against 2039 ("the state directory `lean` already uses") and 2046-2047 ("A dry run writes a record too");
question 11's first item ("whether the shadow should stop leaving a ledger where it built nothing (option B)") is option B;
question 1's third item ("whether depending on a nightly experiment is acceptable") is what a yes to B is;
question 3's second item ("what the report says when a removal is followed by a cascade in the next build") asks the cleaner to report on a build it cannot see.
Question 6 says "A yes leaves undecided" (2333) with no option to say yes to.

#### Low 3: "29 to 35 for a whole toy unit" mislabels a figure

Line 2394 ("29 to 35 for a whole toy unit") against 803 and 1581 ("27 to 32 times warm for a whole unit's output").
The record has both:
arm 1's whole cold build of four crates is 29 to 35 times warm (831 ms against 24 to 29),
arm 3A's outputs-gone build is 27 to 32 (1,012 ms against 32 to 37).
The page uses 27 to 32 as "a whole unit's output" in two places and "29 to 35 ... a whole toy unit" in the third.
How checked:
the measurement record,
arms 1 and 3A.

#### Low 4: the samples overlap and the 3.2 TiB is rounded

Lines 778-789 ("the three together are 705 (4.2 percent)",
"6.6 percent of the 3,276.8 GiB the dataset reported used").
Sample 1 reads the `00` and `01` shards of both toolchain folders,
which samples 2 and 3 also read
(the page's layout split puts 257 + 109 units there).
The unit-byte overlap is at most 0.19 GiB,
so 215.38 GiB is nearly right;
the tree overlap is not stated,
and sample 1's 147 trees probably include many ledger-only keyed trees,
which also makes the per-tree shares of sample 1 harder to read.
3,276.8 GiB is 3.2 TiB times 1024,
with 3.2 TiB a rounded `df` reading,
so 6.6 percent is good to a tenth of a point at best.
How checked:
the page's own layout split;
arithmetic.

#### Low 5: the `mtime-on-use` spellings leave out the one the shadow already uses

Question 1 (2268-2270:
"sets `unstable.mtime_on_use` in the Cargo configuration its `cargo` reads,
or passes `-Z mtime-on-use` to the child only")
offers the Cargo configuration or `-Z` on the child.
The cited book passage (`unstable.md:181-183`) also names "the corresponding ENV variable",
and `lean_keyed_folder.rs:3-5` shows the shadow already sets `CARGO_BUILD_BUILD_DIR` for the child only.
A user-config edit would also reach every other cargo run on the machine (`~/.cargo/config.toml` has only a `[build]` table,
no `[unstable]`).
The probe (1002-1006) used the `-Z` form,
not the configuration key.
How checked:
the fetched book,
`lean_keyed_folder.rs`,
`rg` over the named config file.

#### Low 6: two examples still presume the withdrawn three-day bar

Lines 1743-1745 ("with a bar of three days in the tool,
a dry run of a one-day pass is not expressible") and
1769-1771 ("against the service's three-day pass,
would give the one-day figure for today's folder without a build").
How checked:
`rg` for "three-day" and "three days" over the page.

#### Low 7: smaller tool statements

- 9 A's sweep rule ("the incremental directories written before the newest compiler group first ran", 1938) omits the grace clause
  `first_of_newest.min(grace_start)` (`lean_sweep_plan.rs:87-92`).
- 4 A's example calls `Refusal::PartlyRemoved` "half-claimed" (1348-1350:
  "a half-claimed unit is reported rather than silently split");
  it is raised by the deletion step after the claim (`lean_unit_removal.rs:388-409`),
  and a new-layout unit is one path,
  so it cannot be half-claimed.
- 10 B's example says "37 removed (21.15 GiB)" (2058);
  the record says "would be removed" for a dry run (the owner's record,
  1758 at the merge).
- 10 A's "(the rules here bound every journal read,
  because one unbounded read took over eight minutes)" (2017-2018) cites no rule;
  a grep of `AGENTS.md`,
  `CLAUDE.md` and `doc/troubleshooting` finds none.
- The tool's own summary line says busy directories are "retried by the next run" (`lean_run_steps.rs:217-219`),
  which the page correctly contradicts and does not flag as a wording defect of the tool.

#### Low 8: "Is there a timestamp in a build tree that says when the tree was made? Yes, for a copied tree"

Lines 903-910.
The tree directory's birth time says when any tree was made (the example's is 03:30:44.099615486),
copied or not;
what is special about a copy is that its files' modification times are older than their status-change and birth times.
How checked:
my `stat` of the example tree.

#### Low 9: the plan's exclusive-bytes figure is from the btrfs era

Lines 657-660 ("247 GiB exclusive of 1,251 GiB in the first 770 trees") cite a figure the plan took on btrfs (`lean-build-dirs.md:100-106`),
before the base was a ZFS dataset.
Whether ZFS block cloning shares the same way was not measured.
The page also does not say whether snapshots of the build dataset exist (decision 2 B's snapshot case,
1125-1126);
its name carries `nosnap`.
How checked:
the plan's lines.

#### Low 10: question 6 and decision 6 do not list the same options

Question 6 ("and thirty days removes nothing in either", 2330) gives yields for one,
three,
seven and thirty days;
decision 6 offers one,
three,
seven days and "#### D.
No bar,
size caps only" (1674).
Thirty days is only a sample row,
and "no bar" is missing from the question.
How checked:
read both.

#### Low 11: the label "Both" in decision 10 C

"#### C.
Both,
with a per-tree summary a person reads first" (2067) is B plus a summary section;
it does not say both of what.
Whether the journal line stays under B and C is not stated.
How checked:
read 2000-2105.

#### Low 12: decisions 9 A and 11 A each bundle a no-op with a report line

"#### A.
Leave it,
and say in the report what is kept" (1933) and "#### A.
Leave both as they are,
and report how many trees held no profile directory" (2122)
are two choices each (do nothing;
add a report line).
Cheap to separate;
no answer is lost.
How checked:
read both.

#### Low 13: unreadable units stay under any bar

The reader refuses a unit whose first JSON field is not the `rustc` number (`compiler_in`,
`compiler_of`;
`ProfileUnits.unreadable` is "reported and never removed"),
so an age-only planner built on this reader never removes the 624 and 10 unreadable units of samples 3 and 2.
The page counts them "not diagnosed" (2435-2436:
"The 624 unreadable units of sample 3 and the 10 of sample 2 were counted,
not diagnosed") and does not say they stay.
How checked:
read `lean_unit_reader.rs:42-117`.

#### Low 14: decision 2 B's price beyond one `chmod` was not measured

Lines 1142-1148 ("a unit whose files had a metadata change since their build reads young,
so the bar keeps it and the folder keeps its bytes for one more bar",
"It costs one extra field of a `stat` the reader already makes").
The ranking B over A rests on one copied tree and a fixture that moves ctime with `chmod`.
No organically built unit's ctime was read against its mtime on any tree (the one tree the page has is a copy),
so how often metadata changes on a real unit is a stated possibility,
not a rate.
How checked:
the fixture output,
the page's section;
I did not look at other writers on the machine and did not run a build.

### What I did not review, and why


- The folder's figures were not re-measured (not allowed);
  I checked the page against the first round's saved JSON.
  The 1,857 units of the example tree need a walk,
  so I did not check that count.
- Which file of the four per worktree carried the `nightly-2026-11-16` pin was not distinguished (High 1).
- I did not run `cargo-shadow lean`,
  cargo,
  any build,
  or any test,
  so:
  whether a fresh build moves the status-change time of any file
  (cargo's `link_targets` calls `link_or_copy` for root units on fresh builds too,
  `compiler/mod.rs:704-729`;
  I did not read what that does to a status-change time),
  whether `unstable.mtime_on_use` in a configuration file (not the `-Z` form) behaves as the book says on this cargo,
  and what a bar costs a real build were not measured.
- The README and the other crates' sources were read only where the page cites them.
- The quote check,
  the line-break lint and the rendering of the page were not re-run.
- `lean_proc_scan.rs` and `lean_removal/deletion_walk.rs` were read only in outline;
  the page's statements about them are doc-level and agree with the module docs.
- No call to a hosting provider,
  no container,
  no guest,
  no service command.
