# A cleanup removes a build unit whole when nothing read it for a day

Status:
unapproved and non-final.
The owner declares completion.
Written by the round that built the rule;
what it checked and what it could not check are stated here.

This file records the rule the units pass of `cargo-shadow lean run` now carries,
what it rests on,
and each thing it cannot see.
It is not a proposal:
the owner asked for the removal
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Suspend,
propose it in lean (Recommended)"),
chose what the day reads,
and chose what floors that reading
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Which time the cleanup's \"day\" reads:
access time,
with `relatime` on the build folder's dataset",
and "Whether a copied tree's units count as fresh:
the newer of the two times").
The page that proposed the design,
`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`,
is left as it stood,
and the sentences this build made untrue are named at the end of this file.

## The rule

- The object is a build unit,
  whole:
  in the new layout its directory,
  `build/<package>/<hash>/`,
  with `fingerprint/` and `out/` inside it;
  in the old layout its `.fingerprint/<package>-<hash>/`,
  its `build/<package>-<hash>/`,
  and every `deps/<name>-<hash>.*` file with the same hash.
  Nothing smaller is ever claimed,
  so a removal does not decide to leave a unit half gone.
  A removal that is interrupted part of the way,
  or whose `deps` folder cannot be listed,
  can still leave one half gone:
  a claim that fails after the first path of a unit has moved leaves that path in the trash and the unit's other paths
  in place,
  and a unit whose `deps` folder cannot be listed is claimed without its artifacts
  (`src/lean_removal_claiming.rs` and `src/lean_unit_reader.rs`).
  A build repairs both by rebuilding the unit,
  and this account's Cargo writes the newer layout,
  where a unit's hash file is the one thing the rule reads
  (Low 8 of the second-pass read of `0.1.5-alpha.26`).
- The rule runs in the units pass,
  between the older-compiler sweep and the size caps,
  and only over the profile directories of the shared build folder.
  A checkout's own `target/` keeps the sweep and its cap,
  and nothing else.
- The time it reads is the newer of two times of one file of the unit:
  the file's access time and its status-change time.
- The bar is `UNIT_AGE_BAR_SECONDS` in `src/lean_policy.rs`:
  the day the owner named plus the window in which the file system may hold a read unrecorded.
  A unit is removed when the time it reads is older than the bar,
  and kept otherwise,
  whatever depends on it;
  the units above it rebuild,
  which is what cargo does correctly by itself.
- Nothing at all is removed by age until the bar has passed since this tool first saw the build folder's file system record reads,
  and nothing is removed by age on a mount that records no read.
- The locks are the shipped protocol:
  the profile directory's own build lock files,
  taken exclusively and without waiting,
  a directory with a build in it skipped and retried by a later pass,
  the plan made again under the locks,
  each path claimed into the trash by an atomic rename,
  and the deletion after the locks are released.

## The file the rule reads

The file is the unit's fingerprint hash file:
the extensionless file beside the fingerprint JSON,
`lib-zerovec` beside `lib-zerovec.json`,
`bin-toy-app` beside `bin-toy-app.json`.

Why that file,
and not the JSON the tool already reads:

- A build that finds a unit fresh reads it.
  Measured with real `cargo` on a fixture workspace under a scratch folder,
  from the open and read calls of a second build that found every unit fresh
  (`strace -f -e trace=openat,read`;
  the fixture had one registry dependency,
  one path dependency,
  one path dependency with a build script,
  and one proc-macro):
  each of the seven units of the fixture was opened at exactly four or five files of its own,
  and the fingerprint hash file is one of them in every one:
  the dep-info file (`dep-lib-path_dep`),
  the hash file (`lib-path_dep`),
  the message cache (`output-lib-path_dep`),
  and the fingerprint JSON.
  The run's own units:
  `cfg-if` (a registry dependency) `dep-lib-cfg_if`,
  `lib-cfg_if`,
  `output-lib-cfg_if`;
  `path-dep` (a path dependency) `dep-lib-path_dep`,
  `lib-path_dep`,
  `output-lib-path_dep`,
  `lib-path_dep.json`;
  `build-scripted`'s compile unit `dep-build-script-build-script-build`,
  `build-script-build-script-build`,
  `output-build-script-build-script-build`,
  `build-script-build-script-build.json`;
  its run unit `run-build-script-build-script-build` and the two files of `run/`;
  `macros` (a proc-macro) `dep-lib-macros`,
  `lib-macros`,
  `output-lib-macros`,
  `lib-macros.json`;
  `app` (the binary) `dep-bin-app`,
  `bin-app`,
  `output-bin-app`,
  `bin-app.json`.
  The log is `trace-reuse-new.log` in that round's scratch,
  which expires a day after its last change,
  so what stands here is the count and the file names,
  and no later reader is asked to trust a path that is gone.
- The JSON is what a build reads last,
  and what this tool already reads,
  so its access time would carry this tool's own mark.
  The hash file is read by no pass:
  the units pass reads the `*.json` head,
  and the idle-trees pass reads dependency-information files (`.d`) and the units' own listing.
  So the rule needs no `O_NOATIME` trick and no second file:
  it reads the one file whose only reader is a build.
- A unit with no such file is kept.
  It is a unit no reusing build reads anything of,
  so its access time would be whatever wrote it last,
  and the line says it was kept for that reason.

The old layout could not be measured with this machine's cargo:
`build.build-dir` was stabilised in the 1.91 release
(the toolchain says so itself:
`flag '-Z build-dir' has been stabilized in the 1.91 release`),
so every cargo here writes the new layout and no fixture of this round could produce a directory tree that an old cargo writes.
The rule reads the file of the same name in both layouts,
because the reader already groups both layouts and the file beside a fingerprint carries the same name in each.
What rests on that is the old-layout half of the read test,
and it rests on the reader's own code rather than on a capture.

## The bar, and the sentence it comes from

The installed manual (`man zfsprops`,
the entry `relatime`) says:

> Access time is only updated if the previous access time was earlier than the current modify or change time or if the
> existing access time hasn't been updated within the past 24 hours.

So a read is recorded at most once a day,
and a unit whose access time reads between one and two days old may have been read an hour ago.
Only an access time older than two days proves that nothing read the unit within the last day,
which is the bar the record takes as the owner's day plus that window,
open to the owner's veto.
The two numbers are named constants,
and the bar is derived from them,
so nothing restates it as a bare number.

## The two facts about this machine's dataset

- The build folder's dataset is `zpcachyos/nosnap/cargo-build`,
  mounted at `~/.cargo/build`,
  and its mount reads `rw,relatime,xattr,posixacl,casesensitive` on 2026-11-29
  (`findmnt --target ~/.cargo/build`).
  The home dataset above it still reads `rw,noatime,...`,
  so a file outside `~/.cargo/build` records no read at all.
- Access times were off there until 2026-11-29T19:31:16-05:00,
  when the coordinating session set `atime=on relatime=on` on that one dataset on the owner's words
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Access times are on for the build folder's dataset since 2026-11-29T19:31:16-05:00").
  Every access time written before that moment is a leftover of a mount that recorded none,
  so it says nothing about what was read.
  That is why the rule waits.
- A control of the rule that needs reads recorded cannot use this machine's home dataset,
  which records none,
  so `src/test_scratch/a_folder_whose_mount_records_reads.rs` makes the fixture's build folder a tmpfs
  inside a user and mount namespace of its own,
  and it does so only after the rule's own reading of that folder's mount found no read recorded there.
  Four controls of the age pass run on that folder:
  the three that read a record of when reads were first seen recorded,
  and the one that shows the rule does not reach a checkout's own `target/` directory.
  A host that lets no unprivileged user namespace prints `cargo-shadow tests: not run [<name>]: ...`
  instead of failing for its mount
  (issue 6738,
  README's "Which host each check runs on").

## How the tool knows since when reads are recorded

- It reads `/proc/self/mountinfo` and takes the mount whose mount point is the longest prefix of the build folder.
  A mount with `noatime` among its own options records no read.
  It asks no ZFS command and opens `/dev/zfs` never.
- It keeps the moment in `lean-access-times` under `$XDG_STATE_HOME/cargo-shadow`,
  or `$HOME/.local/state/cargo-shadow` when that variable is unset,
  beside `lean-progress`.
  The file names the mount and the moment,
  and one atomic rename replaces it,
  so a killed pass leaves either the old record or the new one.
- The moment is written by the first pass that sees reads recorded.
  A mount that stops recording drops it,
  a mount that records again starts it again,
  and a build folder that moves to another mount starts over,
  because access times from before either moment prove nothing.
- A record that cannot be read,
  a state directory that cannot be written,
  and a build folder no mount in the table holds are each said in one line,
  and each removes nothing by age.
- It removes nothing by age while the bar has not passed since the moment,
  and prints what is left of it.

## What a pass prints

One line per unit,
on the real pass and on a dry run,
and one summary line per pass.

- The real pass writes its removal line with the note:
  `removed unit <label> (<n> paths, compiler <c>, last invoked <t>): <reason>; nothing read <path of the judged file> for <age>: its <name of the deciding time> reads <age> old and its <name of the other time> <age> old, so the <name> decided against the bar of <bar>; a read inside the bar, or a metadata change inside it, would have kept unit <label>; proof: <locks, waiter check, process scan>`.
- The dry run writes `would remove unit <label>: <the same note>`,
  and names what it kept with a reason where a planner has one.
- The summary line is
  `age by access time: <removed|would remove> <n> units (<size>) in the shared build folder; <standing>; kept <n> units that no reusing build reads a file of, and <n> this pass left unjudged`,
  and `<standing>` is one of:
  every unit was judged by the newer of its access time and its status-change time;
  nothing was judged by age yet,
  because the bar has so much left to run since this tool first saw reads recorded here;
  nothing was judged by age,
  because the mount records no read at all and an old access time there proves nothing;
  no shared build folder was found,
  so nothing was judged by age.

## What the floor does to the two rules that already read a time

The older-compiler sweep and the size caps keep the time they read,
and the floor is added:
each reads the later of that time and the file's status-change time.

On a copied tree that is the copy's own moment,
because `cp --archive` and the wrapper's clone keep a file's modification time and the status-change time belongs to the copy.
So a copied profile directory's units read as fresh for the grace period,
seven days (`GRACE_SECONDS`),
to both rules:
the sweep keeps units of an older compiler that it removes at the first pass today,
and a copied directory over its cap loses nothing until that period passes.
The floor cannot see a snapshot or a clone that keeps the origin's inodes,
which carries the origin's status-change time with it.

## What the rule cannot see

- **A read on a mount that records none.**
  Under `noatime` no read is recorded at all,
  and an old access time there cannot tell a file read a minute ago from one never read.
  The rule removes nothing by age on such a mount.
- **A read written before access times came on.**
  Every access time from before 2026-11-29T19:31:16-05:00 on that dataset is a leftover.
  The wait exists so that no unit is judged on one.
- **A read in the window the manual names.**
  A read is recorded at most once a day,
  so an access time a day and a half old may hide a read an hour ago.
  That is why the bar is two days and not one.
- **A read of a snapshot,
  or of a clone that keeps the origin's inodes.**
  A ZFS snapshot or clone keeps the origin's status-change time,
  so the floor does not make such a copy read fresh.
- **A read by anything with the file's permissions opened without recording it.**
  A process that opens a file with `O_NOATIME` reads it and leaves the access time as it was.
  This tool itself never does so;
  another one may.
- **A read of a unit whose fingerprint directory holds no hash file.**
  Such a unit is kept and the pass says so.
- **A unit that a build reads only partly.**
  The rule judges the whole unit by one file.
  A build that reads one file of a unit and not the hash file leaves no mark at all,
  which is why the hash file was chosen for the mark a reuse leaves.
- **The unit's own age as a person means it.**
  Nothing reads a build's own notion of freshness;
  the times are the file system's,
  and a metadata change such as a `chmod` moves the status-change time and keeps the unit for a bar longer.

## What rests on what

- The file a reusing build reads:
  a real `cargo` invocation on a fixture workspace,
  traced by `strace`,
  for the new layout only.
- The manual's sentence:
  copied from `man zfsprops` and checked against it.
- The mount's options and the moment access times came on:
  `findmnt` and the record cited above.
- Every unit case the rule has to answer:
  a control that states the three times of the judged file,
  because no fixture can give a file an old status-change time.
  One arm reads real files to show the reader takes the file system's own status-change time.
- The mount reading,
  the record and the wait:
  a mount table written in the test,
  the record written to a scratch directory,
  and the pass run over no profile directory.

## What this build made untrue in the planning page

`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md` is left as it stood.
These of its sentences no longer describe the tool or this machine's dataset:

- "What it does not have:
  any planner that removes by an age alone,
  any option that names a bar,
  and any record of a pass that outlives the journal entry" (section "What the cleaner already has"):
  the first two are false now,
  and the third is still true.
- Decision 3's option A:
  "The two calls it would sit beside are in the loop's body,
  the sweep first and the cap second":
  the loop now makes three calls,
  the age rule between them.
- Decisions 5 and 6 ("Does the age read a unit's last build or its last use",
  "Does a file's status-change time floor
  that age"):
  the two decision records of 2026-11-29 answer both,
  and this build reads the access time with the status-change floor,
  which is neither of decision 5's options and all of decision 6's option B.
- "The base is mounted `noatime`,
  so a file that was created and never rewritten has an access time equal to its
  modification time ... And a tool judging by access time cannot tell a file read a minute ago from one never read at all"
  (the page's own reading of the dataset,
  and its section on what the folder holds,
  which also records "mounted `rw,noatime,xattr,posixacl,casesensitive`").
  That was true when the page was written and stopped being true at 2026-11-29T19:31:16-05:00,
  when the coordinating session set `atime=on relatime=on` on that one dataset on the owner's words.
  It is not this build that made it untrue,
  and a reader of the page who does not also read that record would take the wrong state for this machine's.
- Decision 4's option A says the checkouts' own `target/` directories keep the sweep and their cap "as today";
  that holds,
  and the listing now carries where a profile directory sits so the pass can tell them apart.
- Decision 10's option A describes the lock protocol as shipped;
  the age planner uses it unchanged,
  and its removal lines carry a longer note than the sweep's.
- The README's own sentence "Age-based removal is a proposal under decision ...,
  not behaviour,
  and this tool builds none of it" is corrected in the README by the same build;
  the page quotes the decision record that says the proposal was not written,
  which is still the record's own words.
- The page's figures ("What a bar's removals,
  measured",
  "A copied tree,
  and the tree this page stands on") were not re-measured by this build:
  nothing here contradicts them and nothing here confirms them.
