# The reads of one wrapper start, split by the reader that makes them

What this page holds:
 the reads one `git` start makes in this checkout,
 split by the reader whose call carries them,
 in bytes,
 in calls and in the time they waited;
 the largest share,
 and whether the wrapper's own process can shorten it;
 the same split for many starts at once on a rented machine,
 one of them the arm that skips the pass;
 what each record of this host can and cannot split;
 and each difference between the fixture and this checkout that could move a share.

It sits beside the rule it measures,
`wrapper_invocation::the_answer_takes_no_lock`
and the pass it skips,
and beside `package/git-policy/cli/doc/which-forwarded-commands-take-no-lock.md`,
which holds which commands skip that pass and why.

Unapproved and non-final:
 the owner declares completion.

It rests on:

- issue 6923,
  whose measurement of 2026-12-05 found the wrapper answering `git rev-parse HEAD` in 1,218.3 ms and
  `git status --short --untracked-files=no` in 1,227.8 ms by median in this checkout,
  against real Git's own 4.6 ms and 18.1 ms,
  seven pairs of commands taken in turn at a load average of about 12.
  The issue took four commands and not four spellings of one:
  `git --version`,
  `git rev-parse HEAD`,
  `git rev-list --count HEAD..HEAD` and `git status --short --untracked-files=no`;
- `doc/handover/cli-git-rust-implementation.md`,
  lines 4878 to 4901,
  which split this account's reads at 2026-11-30T09:10 by program and left the wrapper's 656 MiB unsplit;
- `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`,
  lines 749 to 770,
  whose `strace -f -y -e trace=getdents64` of one start counted 5,093 directory reads of 604,712 bytes
  and 2,814 opens;
- `package/git-policy/cli/README.md`,
  "Splitting a slow commit",
  for the fields of the commit timing line this page compares against,
  and "The commit service",
  for the journal lines.

## The pass, and where its lines stand

`run_an_invocation` meets the locks of the working directory before the invocation is planned,
for every answer that takes a lock
(`package/git-policy/cli/src/native/invocation/entry.rs:997-998`).
Nine read-only words,
Git's own global queries and the namespace's help question skip it
(`package/git-policy/cli/src/native/invocation/wrapper_invocation.rs`,
`the_answer_takes_no_lock` at line 751,
the nine words at line 699).

The pass walks every Git directory of the worktree and its common directory to a depth of eight,
skipping `objects` and `logs`,
and stops after `MOST_ENTRIES` entries,
8,192
(`package/git-policy/cli/src/native/lock/abandoned_locks.rs`,
`walked` at line 185,
`MOST_DEPTH` at line 78,
`MOST_ENTRIES` at line 82).
Then one read of the record folder serves the whole pass
(`abandoned_locks.rs:296`),
and that read lists names of `<common git dir>/cli-git-lock-holders`,
sorts them,
and opens at most 512 of them
(`package/git-policy/cli/src/native/lock/lock_holder_record_reads.rs`,
`every_holder` at line 134,
`names.sort()` at line 148).
How many names it lists is the one thing that moved on `main` after the readings below were taken:
the release this host runs lists every name of the folder and sorts all of them,
which is what every figure here measures,
and `main` bounds that listing at `MOST_ENTRIES_READ`,
512 entries,
and the bound falls on the reading rather than on the taking
(`lock_holder_record_reads.rs:67` and line 142,
and `doc/the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md`).

In this checkout on 2026-12-06 the folder held 1,799,361 records at 10:57:46,
counted by `ls -U /home/user/Monochromatic/.git/cli-git-lock-holders | wc --lines`
(the brief's figure of 1,796,441 was counted at 10:38:11;
the folder gains a record from every command of every session and gains about 800 every four minutes).
The rest of the shape the fixture below reproduces,
counted the same day:
2,051 `rr-cache` entries,
48 registered worktrees,
31 reference files,
214 entries at the top of `.git`,
293,319 bytes of `.git/config`,
and an index of 5,390,181 bytes.
The same counts two hours later,
each with its command in `keep/step3-retake/facts.md`,
are 2,056 `rr-cache` entries,
45 registered worktrees,
15 reference files and 1,810,551 records:
other rounds of this repository added and removed worktrees between the two readings.

## How the split was measured, and what the instrument cannot see

Each start ran under the trace this page's figures come from:

```sh
# the trace of one start, from this worktree
strace --follow-forks -y -s 0 -tt -T -e trace=openat,getdents64,read,pread64,statx,execve -o trace.log git status --short
```

A helper read `/proc/<pid>/io` of every process of the start's tree every 5 ms.
Each call is attributed to a reader by the path its descriptor names,
and the start is cut at the `execve` of `/usr/bin/git`,
which is where the wrapper replaces itself with real Git
(`src/native/lock/lock_holder_records.rs`,
the doc of `record_this_process` at line 300,
says a forwarded command keeps the number and takes the lock).

Three additions to the brief's trace set,
each for a fact the set alone cannot give:

- `-T`,
  the time each call spent,
  which is the time it waited;
- `-tt`,
  the time each call started,
  which is how a stretch with no call in it is seen,
  and the sort of the record names is such a stretch;
- `execve`,
  the one line that marks the wrapper's replacement by real Git.

What the instrument cannot see,
and therefore what this page does not claim:

- **the bytes of a directory entry are in no `rchar`.**
  Listed in one process on this checkout's record folder,
  115,261,880 bytes of `getdents64` moved `rchar` by 103 bytes,
  and the same listing of 104 bytes in `.git/info` moved it by the same 103.
  So the `/proc/<pid>/io` sample of 2026-11-30 counts none of the wrapper's directory reads,
  which is the share this page finds largest.
- **a file mapped into memory is in no call and in no `rchar`.**
  Real Git maps this worktree's index,
  5,390,181 bytes,
  so the rows for real Git below are what its calls carried and not what its mapping touched.
- **one process's figures cannot be divided between the wrapper and real Git.**
  The wrapper keeps its number across the replacement,
  so only the traced calls,
  cut at the `execve`,
  can say which of the two made a read.
- **the measuring process has a cost of its own.**
  Its own `rchar` was 344,406 bytes to 363,197 bytes over a `--version` start
  and 7,118,293 bytes to 7,132,962 bytes over a `status --short` start,
  which is the reading of `/proc` itself and is in none of the figures below.
- **`strace` makes a start slower.**
  The wall times below are the untraced ones;
  the traced starts' own spans carry the tracer's cost and are not quoted as the answer's cost.

## One start in this checkout: the split

Four starts,
in turn,
`git status --short` (whose answer takes a lock) and `git --version`,
each twice.
Both arms run the pass here,
because the installed release is older than the commit that added the skip,
which the section "The arm that skips the pass" says.

The figures are the traced calls' own,
in the order the trace printed them.
Each line is one reader:
the bytes its calls returned,
the calls it made,
and the time those calls spent inside the kernel,
first in round 1 and then in round 2.

First the arm whose answer takes a lock,
`git status --short`:

- the record folder,
  listed:
  115,258,728 bytes in 3,522 calls,
  793.7 ms;
  the second start 115,264,040 bytes in 3,522 calls,
  848.1 ms.
- the wrapper in the common Git directory before Git runs:
  6,043,822 bytes in 17,192 calls,
  146.0 ms;
  the second start 6,043,822 bytes in 17,192 calls,
  161.4 ms.
- real Git,
  after the replacement:
  the common Git directory:
  882,027 bytes in 153 calls,
  1.4 ms;
  the second start 882,027 bytes in 153 calls,
  3.5 ms.
- the walk of `.git/monochromatic-git-policy-cli-worktree-copy`:
  491,336 bytes in 60 calls,
  1.7 ms;
  the second start 491,336 bytes in 60 calls,
  2.0 ms.
- the walk of `.git/rr-cache`:
  367,360 bytes in 6,154 calls,
  51.9 ms;
  the second start 367,360 bytes in 6,154 calls,
  64.4 ms.
- a record,
  opened and read:
  103,712 bytes in 3,784 calls,
  25.6 ms;
  the second start 103,712 bytes in 3,784 calls,
  28.6 ms.
- the walk of `.git/worktrees`,
  the other worktrees:
  87,478 bytes in 1,019 calls,
  8.0 ms;
  the second start 87,478 bytes in 1,019 calls,
  8.9 ms.
- the loader and the wrapper's own release:
  84,479 bytes in 120 calls,
  2.6 ms;
  the second start 84,478 bytes in 120 calls,
  1.2 ms.
- the wrapper,
  everything else:
  37,118 bytes in 214 calls,
  2.7 ms;
  the second start 37,118 bytes in 215 calls,
  2.5 ms.
- real Git,
  after the replacement:
  this worktree's own files:
  12,518 bytes in 52 calls,
  5.2 ms;
  the second start 12,518 bytes in 52 calls,
  11.6 ms.
- real Git,
  after the replacement:
  everything else:
  5,010 bytes in 25 calls,
  0.3 ms;
  the second start 5,010 bytes in 24 calls,
  0.2 ms.
- the walk of this worktree's Git directory:
  992 bytes in 72 calls,
  0.5 ms;
  the second start 992 bytes in 72 calls,
  2.6 ms.
- real Git,
  after the replacement:
  this worktree's Git directory:
  624 bytes in 32 calls,
  0.3 ms;
  the second start 624 bytes in 32 calls,
  1.5 ms.
- the wrapper,
  this worktree's own files:
  300 bytes in 20 calls,
  0.1 ms;
  the second start 300 bytes in 20 calls,
  0.2 ms.

The whole start:
123,375,504 bytes in 32,419 calls,
1040.1 ms of call time;
the second start 123,380,815 bytes in 32,419 calls,
1136.7 ms.

Then the arm that queries the program,
`git --version`,
which on this host runs the pass too:

- the record folder,
  listed:
  115,260,712 bytes in 3,522 calls,
  946.9 ms;
  the second start 115,262,632 bytes in 3,522 calls,
  684.5 ms.
- the wrapper in the common Git directory before Git runs:
  66,120 bytes in 135 calls,
  2.7 ms;
  the second start 66,120 bytes in 135 calls,
  1.2 ms.
- the walk of `.git/monochromatic-git-policy-cli-worktree-copy`:
  72 bytes in 2 calls,
  0.0 ms;
  the second start 72 bytes in 2 calls,
  0.0 ms.
- the walk of `.git/rr-cache`:
  367,360 bytes in 6,154 calls,
  58.0 ms;
  the second start 367,360 bytes in 6,154 calls,
  51.5 ms.
- a record,
  opened and read:
  103,712 bytes in 3,784 calls,
  25.6 ms;
  the second start 103,712 bytes in 3,784 calls,
  29.4 ms.
- the walk of `.git/worktrees`,
  the other worktrees:
  81,072 bytes in 939 calls,
  9.0 ms;
  the second start 81,072 bytes in 939 calls,
  10.3 ms.
- the loader and the wrapper's own release:
  83,794 bytes in 106 calls,
  1.3 ms;
  the second start 83,792 bytes in 106 calls,
  0.8 ms.
- the wrapper,
  everything else:
  34,714 bytes in 78 calls,
  2.9 ms;
  the second start 34,714 bytes in 78 calls,
  0.5 ms.
- real Git,
  after the replacement:
  everything else:
  669 bytes in 6 calls,
  0.1 ms;
  the second start 669 bytes in 6 calls,
  0.0 ms.
- the walk of this worktree's Git directory:
  866 bytes in 24 calls,
  0.2 ms;
  the second start 866 bytes in 24 calls,
  0.2 ms.
- the wrapper,
  this worktree's own files:
  150 bytes in 8 calls,
  0.1 ms;
  the second start 150 bytes in 8 calls,
  0.1 ms.

The whole start:
115,999,241 bytes in 14,758 calls,
1046.6 ms of call time;
the second start 116,001,159 bytes in 14,758 calls,
778.4 ms.

The same figures as shares of each start's own bytes,
round 1's:

- the record folder,
  listed:
  93.42 percent of the lock-taking start and 99.36 percent of the querying start.
- the wrapper in the common Git directory before Git runs:
  4.90 percent of the lock-taking start and 0.06 percent of the querying start.
- the walk of `.git/monochromatic-git-policy-cli-worktree-copy`:
  0.40 percent of the lock-taking start and 0.00 percent of the querying start.
- the walk of `.git/rr-cache`:
  0.30 percent of the lock-taking start and 0.32 percent of the querying start.
- a record,
  opened and read:
  0.08 percent of the lock-taking start and 0.09 percent of the querying start.
- the walk of `.git/worktrees`,
  the other worktrees:
  0.07 percent of the lock-taking start and 0.07 percent of the querying start.
- the loader and the wrapper's own release:
  0.07 percent of the lock-taking start and 0.07 percent of the querying start.
- the wrapper,
  everything else:
  0.03 percent of the lock-taking start and 0.03 percent of the querying start.
- real Git,
  after the replacement:
  everything else:
  0.00 percent of the lock-taking start and 0.00 percent of the querying start.
- the walk of this worktree's Git directory:
  0.00 percent of the lock-taking start and 0.00 percent of the querying start.
- the wrapper,
  this worktree's own files:
  0.00 percent of the lock-taking start and 0.00 percent of the querying start.

### The record folder's own listing

The whole listing is one reader's:
in the release this host runs,
`every_holder` lists all 1,799,361 names,
sorts them,
and opens 512.
A release built from `main` lists 512 names and no more,
so this share is the shipped release's and not a release made from `main`'s.
Its 3,522 calls carried 115,258,728 bytes in round 1 and 115,264,040 bytes in round 2,
which is 93.42 percent of a lock-taking start's bytes and 99.36 percent of the `--version` start's.

Two stretches of that share carry no call at all:

- the sort,
  between the folder's last `getdents64` and the first record's `openat`:
  696.6 ms in round 1 and 685.1 ms in round 2 for the lock-taking arm,
  721.8 ms and 673.1 ms for the other;
- the reading of the 512 records,
  which is 3,784 calls of 103,712 bytes and 25.6 to 28.6 ms of call time,
  and the reading kept in `keep/step3-retake/facts.md` shows a further silence of 176.2 and 177.8 ms inside it,
  between one record's read and the next record's open,
  which is this pool's page faults and not a syscall.

The walk reads the folder too,
and its share is one batch:
one `getdents64` of 513 entries and 32,752 bytes,
because its entry budget was spent before it reached the folder.
The group's 3,519 `getdents64` calls are that one batch and `every_holder`'s 3,518,
and the group's 115,258,728 bytes are 32,752 from the walk and 115,225,976 from `every_holder`.

### The walk's folders

Besides the record folder's single batch,
the walk lists:

- `.git/rr-cache`:
  367,360 bytes in 6,154 calls,
  51.9 and 64.4 ms;
  the reading kept in `keep/step3-retake/facts.md` opens and lists each of the 2,056 entries of the cache
  (`ls -U <common git dir>/rr-cache | wc --lines`),
  which is 2,057 `openat`s and 4,118 `getdents64` calls for 368,592 bytes;
- `.git/worktrees`,
  the registered worktrees,
  48 when the page's first reading was taken and 45 when `keep/step3-retake/facts.md` counted them:
  87,478 bytes in 1,019 calls,
  8.0 and 8.9 ms;
- `.git/monochromatic-git-policy-cli-worktree-copy`:
  491,336 bytes in 60 calls,
  1.7 and 2.0 ms;
- this worktree's own Git directory:
  992 bytes in 72 calls.

### The rest of the wrapper's reading

The lock-taking arm reads 6,043,822 bytes in the common Git directory before Git runs,
in 17,192 calls,
and the `--version` arm reads 66,120 bytes there.
The difference is the repository resolution a forwarded command does and a query does not:
`.git/config` read whole four times over (293,319 bytes each,
in 127 calls of a doubling read),
and the commit service's work records below `.git/monochromatic-git-policy-cli/work`,
which the start reads whole one at a time
(1,431 entries under `work/failed` alone).
None of that is the lock pass,
and it is 4.90 percent of the lock-taking start's bytes.

### The loader, the release, and real Git

The loader and the wrapper's own release carry 84,479 bytes in 120 calls,
2.6 ms,
which is 0.07 percent of the start.
Real Git's own calls after the replacement carry 900,179 bytes in 262 calls
(882,027 in the common Git directory,
12,518 in the working tree,
5,010 elsewhere,
624 in this worktree's Git directory),
which is 0.73 percent.
Neither share can be shortened by a change to the wrapper's own process:
the one is the dynamic loader reading a 32,999,440 byte release it must read
  (`stat --format=%s --dereference` of it,
in `keep/step3-retake/facts.md`),
the other is real Git reading the repository it was asked about.

### The whole start

For the untraced arm,
five rounds of each in turn:

- `git status --short` in this worktree:
  1,560.5 ms by median,
  1,402.4 to 1,704.8;
- `git --version` in this worktree:
  1,427.7 ms by median,
  1,355.7 to 1,653.5;
- `git status --short` outside any repository,
  which is the control:
  8.6 ms by median,
  7.9 to 13.1,
  exit status 128.

So 1,551.9 ms of the 1,560.5 ms answer is what this repository and the pass cost it,
and the traced starts say where it went:
793.7 to 848.1 ms inside the record folder's listing calls,
696.6 to 685.1 ms in the sort with no call in it,
25.6 to 28.6 ms in the record reads,
62.1 to 77.9 ms in the walk's other folders,
1.2 to 2.6 ms in the loader and the release,
and 7.2 to 16.8 ms in real Git.

## The largest share, and whether the wrapper's own process can shorten it

The largest share,
by every measure this page takes,
is the record folder's whole listing:
the listing,
the sort and the opens are one function's,
and the sort carries no call at all.

- 115,258,728 bytes of a start's 123,375,504,
  which is 93.42 percent of the bytes of a start whose answer takes a lock;
- 3,522 of the start's 32,419 calls;
- 793.7 ms of call time and 696.6 ms with no call in it in the first round,
  and 848.1 ms and 685.1 ms in the second,
  against the untraced arm's 1,560.5 ms median answer of the same round.
  The traced start's own span carries the tracer's cost,
  so those two stretches are compared to that median
  and not added into it.

The wrapper's own process can shorten it,
and nothing else can:
the listing,
the sort and the opens are one function of the wrapper's own,
`every_holder`,
and none of the bytes comes from the loader,
the release or real Git.
The bound that stops at 512 records in the release this host runs bounds the opens and not the listing or the sort:
the folder is listed whole and every name is sorted before the first 512 are opened,
which is what this page measures.
`main`'s `MOST_ENTRIES_READ` bounds the listing itself,
and a release built from it pays the reading's 512 entries and not the folder's 1,799,361.

What this page does not decide is what a shorter shape should be.
Three things a change would have to answer are on record and none is answered here:

- whether a bound on the names read can be taken without a whole-folder listing,
  which the sort's silence and the 115 MB both come from;
- what the pass loses when it does not see every record,
  which `package/git-policy/cli/doc/which-forwarded-commands-take-no-lock.md`,
  "What the walk's bound does to the sweep",
  states for `MOST_ENTRIES`;
- whether the folder should hold this many records at all,
  which is the sweep's question and not this round's.

Three names belonged to the round after this one,
`MOST_ENTRIES`,
`MOST_RECORDS` and `SUBCOMMANDS_THAT_TAKE_NO_LOCK`,
and that round has since changed the middle one:
`MOST_RECORDS` named the taking's bound,
`MOST_ENTRIES_READ` names the reading's now
(`lock_holder_record_reads.rs:67`).

## The arm that skips the pass

The brief takes `git --version` for the arm that skips the pass.
On this host it does not skip it,
because the installed wrapper is older than the commit that added the skip:

- `git --version` in this worktree prints `monochromatic-git-policy-cli 0.6.1-alpha.61, shadowing git at /usr/bin/git`,
  and the tag `monochromatic-git-policy-cli-v0.6.1-alpha.61` is commit `7ef41e4e31`,
  2026-12-04T06:16:05Z;
- `the_answer_takes_no_lock` came with `6d46d94f01`,
  2026-12-05T01:55:34-05:00;
- `git merge-base --is-ancestor 6d46d94f01` against that tag fails,
  and the tag's `abandoned_locks.rs` still sweeps only `if searched.complete`.

So both arms above run the pass,
and the split above is what every command of every session on this host pays today.
The skip is measured on a build of this branch,
on a rented machine,
in the next section.

## Many starts at once, at a machine's processor count

One rented `c3-16-flex` machine (`ds-r2`,
destroyed before this reading ended),
eight processors,
a build of this branch,
and one fixture repository carrying this checkout's shape:
1,800,000 records in the record folder,
2,051 `rr-cache` entries,
48 registered worktrees,
14 references and one commit
(`keep/rented/retake-run-b.log`,
the call's own log,
holds those counts and every start of the six rounds).
Eight starts at once,
four `git status --short` and four `git --version`,
six rounds,
with the arm that goes first alternating by round,
and every start timed by a waiter thread of its own.

An earlier run of this measurement,
on 2026-12-06 before 11:38:22,
was cleared with its logs before they were kept,
so none of its figures stands;
every figure of this section is the retake's.
Each figure of this section is read out of `keep/step4-retake-figures.md`,
which names its own sources:
`keep/step4-retake/figures.json` for the rounds and the starts,
`keep/step4-retake/traces/trace-status.log` and `trace-version.log` for the two traced starts,
and `keep/split-trace.ts` with `keep/step4-retake/split-status.json` and `split-version.json` for their split.

The untraced wall times,
from that file's "The wall times,
arm by arm,
round by round":

- the four lock-taking starts:
  3,278.0 to 3,554.4 ms across the six rounds;
- the four querying starts,
  whose answers skip the pass:
  6.3 to 14.4 ms;
- the ratio of the arms' medians by round:
  442,
  398,
  430,
  306,
  457 and 303 times,
  so the range is 303 to 457 times.

One start of each kind,
traced on its own after the rounds,
from that file's "The two traced starts,
by the reader that makes the call":

- the record folder,
  listed:
  115,725,920 bytes in 3,536 calls and 835.1 ms for the lock-taking start,
  and nothing at all for the querying one;
- a record,
  opened and read:
  79,360 bytes in 3,586 calls and 47.4 ms;
- the walk's `.git/rr-cache`:
  32,752 bytes in 2 calls;
- the walk's this worktree's Git directory:
  16,709 bytes in 388 calls and 6.8 ms;
- the loader and the release:
  13,850 bytes in 96 calls and 1.6 ms,
  against 12,266 bytes in 61 calls and 1.1 ms for the querying one;
- everything else the wrapper reads:
  3,969 bytes in 104 calls;
- real Git's own calls after the replacement:
  4,529 bytes in 69 calls,
  against 2,996 bytes in 4 calls for `--version`;
- the whole start:
  115,877,089 bytes in 7,782 calls and 893.6 ms of call time,
  against 17,806 bytes in 117 calls and 2.2 ms.

Two silences with no call in them,
from the same file's "The silences",
which reads them out of the two kept traces:

- 2,004.9 ms between the folder's last listing call and the first record's open,
  which is the sort;
- 211.9 ms and 145.3 ms as the next two.

The directory reads alone,
from the same two traces:
3,748 `getdents64` calls of 115,775,584 bytes for the lock-taking start,
and 2 calls of 144 bytes for the querying one.

The kernel's own `rchar` for the same lock-taking starts is 94,299 to 104,844 bytes
(the same file's "The kernel's own figure for the same starts"),
which is the directory-entry figure again:
the traced start carried 115,877,089 bytes.

The build is the development profile,
which is unoptimized,
and its sort is the one figure the profile moves:
this host's release sorted a folder of the same count in 696.6 ms where the machine's development build took
2,004.9 ms.
The bytes,
the calls and the calls' time are the same instrument's in both,
and the ratio between the arms is the one this page reports.

## The controls of one start

Three readings hold this page's instrument.

The positive control is the pair of arms `main` already holds in
`package/git-policy/cli/src/native/binary/binary_a_start_that_takes_no_lock_reads_no_record_tests.rs`:
`a_start_that_takes_a_lock_still_runs_the_pass` plants a lock a killed command left and reads that the pass meets it,
and `a_start_that_takes_no_lock_reads_no_record_and_lists_no_rerere_entry` reads that a start whose answer takes no
lock lists no record folder and no rerere entry.
Both ran against the built release of this branch on the rented machine and each passed;
their own logs are `keep/rented/binary_controls.log`,
`binary_controls-merged-tip.log` and `binary_controls-final.log`,
whose `Summary` line and the three test names are quoted in the round's report.
The two traced starts of the section above are the same contrast as a reading:
the record folder's group is 115,725,920 bytes for the start whose answer takes a lock and 0 bytes for the one that
takes none,
in `keep/step4-retake-figures.md`.

The movement control is one instrument over three counts of the record folder,
the same `git status --short` through the installed release in a throwaway repository of the run's own:

- 1,001 records:
  128,352 bytes in 9 calls,
  0.35 ms,
  and 1.7 ms of sort with no call in it;
- 100,000 records:
  6,924,384 bytes in 216 calls,
  32.16 ms,
  and 10.2 ms of sort;
- 1,800,185 records:
  115,258,728 bytes in 3,522 calls,
  793.7 ms,
  and 696.6 ms of sort.

The group rises with the count and falls with it in bytes,
in calls,
in the calls' time and in the sort's silence,
and the record opens stay at 3,586 calls in both fixtures,
which is the 512-record bound and not the folder.

The spread control is the same reading twice on unchanged input:
the folder's listing moved by 5,312 bytes between the two readings of round 1 and round 2 (0.005 percent of it),
and its calls' time moved by 262.4 ms (684.5 ms against 946.9 ms).
Those are the smallest differences this page calls differences,
and every difference it reports is far beyond them.

## What the records of this host can and cannot split

- The commit timing line holds the landing's residual reads by name in `landing.reads`
  and every sync it asked for in `landing.syncs`,
  with `landing.readsMs` their sum
  (`package/git-policy/cli/README.md`,
  "Splitting a slow commit").
  Its clock starts inside the commit command
  (`package/git-policy/cli/src/native/commit/commit_command.rs:166`),
  after the pass,
  so no field of it holds the pass's own read.
- The commit service's journal lines see each batch,
  landing and push of the service,
  and each names the repository it is about
  (`README.md`,
  "The commit service";
  the `answered` line carries `request="<id>"`,
  which joins the timing line's `requestId`).
  They see no client's start:
  the wrapper has answered before the service is reached.
- The record folder's names say how many records stand and which process number each names,
  without opening one:
  a name is the process number and a digest of its identity
  (`lock_holder_records.rs`,
  `record_file_of_this_process` at line 290).
  They say nothing about what any start read.
- Each process's own `/proc/<pid>/io` sees every byte a `read` or `pread` carried,
  which is the loader,
  the config,
  the records' contents and real Git's own reads,
  and the 2026-11-30 sample is one such reading.
  It sees no directory entry and no mapped file,
  and it cannot divide one number between the wrapper and real Git.
- The trace of 2026-11-29
  (`doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md:758`)
  saw the walk's directory reads by folder and the opens behind them,
  for one start at a time:
  5,093 reads of 604,712 bytes and 2,814 opens.
  Its filter was `getdents64`,
  so it saw none of the record reads' bytes and none of the time a call waited.
  The two starts of today's `git status --short` that `keep/step3-retake/facts.md` holds make
  8,800 and 8,644 `getdents64` calls of 117,368,792 and 117,074,960 bytes,
  and 5,223 and 4,721 `openat` calls.
  That is the same kind of figure as the 5,093 reads of 604,712 bytes,
  and it says the growth is the folder's and the cache's:
  the folder held 1,810,551 records when those two traces were taken
  (`ls -U <common git dir>/cli-git-lock-holders | wc --lines`),
  and 604,712 bytes against 117,368,792 is the folder holding far fewer records then.
- Issue 6923's measurement saw the answer's whole cost and its difference from real Git's.
  It did not see which reader inside the answer makes it.

## What the fixture and this checkout differ in

- The machine's file system is its own btrfs and this checkout's is ZFS.
  The count of names decides the listing,
  so both make 3,522 or 3,536 `getdents64` calls for a folder of about 1.8 million records,
  and the time inside those calls is not comparable:
  this host answered 684.5 to 946.9 ms across four starts,
  the machine 835.1 ms for one (`keep/step4-retake-figures.md`).
- The fixture's records name another machine,
  so the reader answers `unknown` for them and the sweep keeps them.
  This checkout's records name this machine,
  its boot and its pid namespace,
  so a record of a finished command answers `gone` and the sweep may remove it.
  The difference decides what a sweep removes,
  which is in none of the figures,
  and it changes one record read by one identity compare.
- The fixture's records were written by a script with one identity text,
  so they are all the same length.
  This checkout's are the writer's own,
  with a process number and a birth identity each.
- The fixture's object store,
  index,
  references and worktrees are its own and small:
  one commit,
  14 references,
  48 registrations and one tracked file of 9 bytes.
  This checkout's index alone is 5,390,181 bytes and its references are 31 files.
  The walk skips `objects` and `logs`,
  so the object store is in neither split,
  but real Git's own reads are much larger here,
  and this checkout's index is mapped rather than read.
- The fixture's `rr-cache` holds 2,051 entries as this checkout's does,
  and each holds one file where Git keeps three.
  That makes the cache's walk 32,752 bytes in 2 calls on the machine against 367,360 bytes in 6,154 calls here.
- The machine's binary is the development profile and this checkout's is a release.
  The listing's bytes and calls are the same in both,
  and the sort's silence is not:
  2,004.9 ms on the machine and 696.6 ms here for a folder of the same order of count,
  each named in `keep/step4-retake-figures.md` and `keep/step3-tables.md`.
- The machine runs one round's work and this host runs sixty or more,
  so this host's waits carry other sessions' load and the machine's do not.
  The two arms' ratio is what this page compares across that difference,
  and no absolute time is.

## What this page does not settle

- The record folder's count is this checkout's and it moves by the minute;
  every figure here is the folder's count at the time the reading was taken,
  named beside it.
- No reading here says what a record of *this* machine's own writing costs to read against one of another machine's,
  which the fixture's records are.
- No reading here divides the walk's listing of the common Git directory from the wrapper's own reading of the
  service's work records in the same directory;
  the group's 6,043,822 bytes holds both,
  and the paths that carry them are named above.
- A change that shortens the pass is not measured here,
  and this page states no target for one.
