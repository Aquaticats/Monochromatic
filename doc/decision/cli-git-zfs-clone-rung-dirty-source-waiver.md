# cli-git ZFS clone rung: the dirty-source waiver

## Status

Accepted 2026-11-20 in the question tool,
recorded 2026-11-20T05:45:48-05:00.
It waives the project's merge bar for one measured cost of ZFS plan step 3
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
"Step 3"),
and it ends when the partial-clone proposal named in "When it ends" lands or is rejected.
The question and its context:
`doc/handover/questions-for-the-owner.md`,
section "ZFS step 3 makes a worktree add from a dirty checkout slower;
what then?".

## Decision

ZFS step 3 merges with the clone rung (rung 2 of the worktree add ladder) taking ZFS,
answering "A:
merge with cloning on".
The project's merge bar says a branch may not make anything `main` does well worse;
this record waives it for one cost only:
a `git worktree add` from a source checkout that is not clean takes about 0.2 s longer than on `main`.

## Why the cost exists

The clone rung makes the new worktree by cloning the files in the source checkout and installing the source's index,
so it first proves the source matches its commit
(`package/git-policy/cli/SPEC.md`,
"Rung 2 needs a clean source").
On `main` the wrapper does not take rung 2 on ZFS,
so it never runs that proof on this host.
With step 3 it does,
and a source with any uncommitted change fails the proof and ends in Git's checkout,
having spent the proof's time.
Other sessions keep this machine's main checkout dirty,
so that path is the common one here.

## The measurements it rests on

These come from step 3's rounds on this host,
with the branch against `main` built the same way,
arms alternating,
over 24,313 tracked files:
`~/temp/agent/zfs-step-3-integration-pass-findings-fixed-2026-11-19/keep/report-from-summary.md`
and `~/temp/agent/zfs-step-3-short-review-findings-after-guest-arm-2026-11-20/keep/report-from-summary.md`.
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).

- Dirty source:
  0.80 to 1.59 times `main`'s time over 20 rounds in four runs,
  with medians 1.25,
  0.93,
  1.24 and 1.17.
  The proof's steps:
  `git ls-files` 79 to 133 ms against the control's 45 to 50,
  `git check-ignore` 36 to 47 ms,
  `git status` 36 to 57 ms,
  and an in-process stat walk of about 34 ms.
- Clean source:
  0.51 to 1.57 times `main`'s time over 23 rounds in five runs,
  median 0.69.
- Disk,
  from step 3's guest arm:
  a clean add of the crate's `src` (2,456 files of 34,719,432 bytes) saved 22,979,072 bytes against Git's checkout.

## The small-file clean-add cost, waived the same day

Step 3's integration pass
(`~/temp/agent/integration-pass-zfs-step-3-with-the-dirty-source-waiver-2026-11-20/keep/review.md`,
finding H1)
measured a second cost on ZFS:
a clean add of a tree of many small files is slower than on `main`,
because cloning a small file costs more than Git's write of it.
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).
Release builds,
rounds in rotating order with a same-binary control:
10,001 files of about 2.6 KB took a median 1.33 times `main`'s time
(about 190 ms against 145 ms,
every one of 30 rounds slower);
about 8.8 KB per file,
1.18 times;
about 26 KB,
parity;
this repository's own tree,
about 32 KB per file,
0.64 times.
Asked on 2026-11-20 whether step 3 merges with a size gate,
with cloning off on ZFS,
held,
or with this cost waived too,
the project answered "C:
widen the waiver".
So this record also waives,
until the partial clone named in "When it ends" lands or is rejected,
the slower clean add of a tree whose files are small enough that cloning loses:
about 40 ms on a 140 ms add at 10,001 files of 2.6 KB,
about 16 ms at 5,001,
less below that.
The partial-clone proposal was asked the same day to design and measure a per-file rule,
cloning only the unchanged files large enough to win.

## When it ends

The project also chose,
the same day,
"Yes,
design and measure it" for a different clone path:
clone every tracked file the proof shows unchanged and let Git write only the changed ones,
so a dirty source still clones nearly every file.
That proposal goes to `doc/planning/` with measurements and comes back for acceptance before any code changes.
If it is accepted and lands with a dirty add no slower than `main`'s,
this waiver ends with it;
if it is rejected,
the waiver is put back to the project.

Amended 2026-11-21T22:04:07-05:00:
the project accepted the proposal with two provisional limits that send an add to Git's own checkout
(`doc/decision/cli-git-clone-rung-partial-clone-of-a-dirty-source.md`).
The baseline "no slower than `main`'s" names is Git's own checkout,
the way `main` made a ZFS add when this record was written.
The waiver ends when that build lands.

## The miss behind it

The clean-source requirement came from the btrfs clone rung.
The designs,
the plan,
the step 3 rounds,
their reviews and the coordinator all measured and reported the clean source as the main case,
on a machine whose main checkout is rarely clean.
The project read that as the same mistake as waiting for a quiet host,
and tightened rule `NQH` in `AGENTS.md` to name the dirty checkout beside the loaded host.

From lines 42163 to 42168 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

  it).
  Whole gate 9265 of 9267,
  the cause-H pair;
  touched modules 181 of 181;
  package list without `uses`.
  THE OWNER
  ANSWERED (2026-11-20):
  asked why the clone path runs checks at all,
  then "Then this was an even worse decision made and
  implies multiple agents missed the rule about the machine never being quiet."
  (the clean-source fast path was designed
  and measured as the main case on a machine whose main checkout other sessions keep dirty),
  then "A:
  merge with cloning
  on",
  recorded as the waiver `doc/decision/cli-git-zfs-clone-rung-dirty-source-waiver.md`;
  "Tighten NQH" (committed);
  and "Yes,
  design and measure it" for cloning the unchanged files of a dirty source.
  GOING:
  the integration pass

## Carried from the questions file on 2026-11-30: why the clone path checks the source

The heading `Why the clone path checks the source` left the questions file,
`doc/handover/questions-for-the-owner.md`,
on 2026-11-30,
because the answer recorded here is what it set out at length,
and step 3 has merged.

The entry's own statement of the cause,
which this record's "Why the cost exists" says in shorter form:

Git's `worktree add` writes each file from the commit,
while the clone path clones the files sitting in the source checkout,
an `FICLONE` of every tracked file,
and installs the source's own index with the clones' stat data,
because a reflink needs a file on disk with the same bytes,
and the commit's bytes live compressed in Git's object store.
So the clone path gives the right worktree only when the source's files are exactly the commit's,
and before it clones it proves that,
(`package/git-policy/cli/SPEC.md`),
with no merge,
rebase or other operation in progress,
the index equal to `HEAD`'s tree,
every tracked file matching its index entry,
and no untracked file.
Without the proof an uncommitted edit would be cloned into the new worktree,
and the copied index would make its `git status` call the file clean.

Two things the entry named that this record does not:

- The refusal kinds live in `src/native/worktree/worktree_clean_stat_verdicts.rs`,
  which the entry named by path,
  and the index installation is `install_index_in` in `worktree_clone.rs`,
  named there as well.
- On `main` the wrapper does not know ZFS can clone,
  so on this host it goes straight to Git's checkout and never runs the proof;
  step 3 teaches it ZFS,
  so the proof now runs.

## Carried from the questions file on 2026-11-30: the options the dirty-source question put

The heading `Answered: ZFS step 3 makes a worktree add from a dirty checkout slower; what then?`
left `doc/handover/questions-for-the-owner.md` on 2026-11-30,
because the answer recorded here is the one it waited on.

The first asking,
and what came back.
Through the question tool on 2026-11-20,
the owner replied "What?
Why are we running checks?".
The coordinator answered that in the session and asked again,
adding a question about cloning only the unchanged files.
To "Should a writer design and measure a different clone path?",
which offered cloning every tracked file the proof shows unchanged and letting Git write only the changed ones,
the owner answered "Yes,
design and measure it (Recommended)",
and that proposal went to `doc/planning/` with measurements and came back to the owner before any code changed.
The same round chose "Tighten NQH" for `AGENTS.md`,
committed the same day.

What the entry measured on this machine over 24,313 tracked files,
the branch against `main` built the same way and alternating,
which this record does not hold in these words:

- Seven of the ten numbers are in "The measurements it rests on" above.
  The two that are not:
  the clean source's median was 0.66 in the entry's reading of that day's runs,
  after the round that cloned the files in parallel slices,
  where the record states 0.69 over the later runs;
  and a source written in the last few seconds can add at most about 0.7 s once,
  because OpenZFS waits for its write-out before cloning freshly written blocks.
- The dirty path is about 1.2 times `main`'s time,
  about +0.2 s,
  and `main` skipped the clone rung's checks on ZFS at once while the branch now runs them before it falls back to Git's checkout.
  The round tried two ways to make those checks cheaper and neither reached parity.
- The main checkout here usually carries uncommitted files,
  and it held four that day,
  so adds from it take the dirty path.
- Step 3's guest arm measured what the clone saves on disk on 2026-11-20,
  on an encrypted test pool with the crate's own `src` as the tree,
  2,456 files of 34.7 MB,
  Git's add and the wrapper's add alternated over two rounds with the pool's allocation read after a sync:
  a clean add saved 22,979,072 bytes,
  about two thirds of the tree.

The four options,
and the ranking C > A > B > D:

- C.
  Do not take the clone rung on ZFS until the dirty-source checks cost no more than `main`'s,
  then turn it on,
  which was recommended:
  both paths behave exactly as `main` did,
  and the recognition,
  its tests and the guest arm stayed;
  it postponed a part of the accepted design,
  the clone rung on ZFS,
  which is why it was the owner's to choose.
- A.
  Keep the clone rung on ZFS and waive the merge bar for this +0.2 s on a dirty-source add:
  clean adds get faster at once and save about two thirds of the tree's disk,
  while most adds here,
  from a dirty checkout,
  get slower by about 1 per cent of a real add,
  which also copies the ignored files,
  and save nothing.
- B.
  Run the tracked-file check first and the untracked scan only if it passes:
  the dirty path about 50 ms cheaper and the clean path about 34 ms dearer on every host whose snapshot rung is refused,
  still short of parity,
  so the bar is still missed.
- D.
  Choose the clone rung by a measured size threshold:
  departs from the ladder's design and rests on a guess.

The ranking's reasons:
C over A because the dirty path is the common one here,
so A's cost lands on most adds and its saving on few,
and C needs no waiver;
A over B because B still misses the bar and moves cost onto other hosts;
B over D because D leaves the design for a guessed threshold.
