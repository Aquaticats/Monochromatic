# The record folder: one pass lists a bounded window, and later passes walk the rest

What this page holds:
what one reading of a repository's lock-holder record folder costs now;
how successive passes walk a folder larger than one reading;
the measurements that sized the bound and what they say a start costs;
and what the change gives up.
It sits beside the reading itself,
which is `every_holder` and `MOST_ENTRIES_READ` in `src/native/lock/lock_holder_record_reads.rs`;
beside the sweep that moves the reading on,
which is `RecordedHolders`'s `sweep`,
reached from `clear_abandoned_locks` in `src/native/lock/abandoned_locks.rs`;
and beside the controls,
which are `src/native/binary/binary_a_start_that_takes_no_lock_reads_no_record_tests.rs`
and `src/native/lock/lock_holder_records_tests.rs`.

Recorded 2026-12-06.

Unapproved and non-final:
the work is described and checked;
the owner declares completion.

## What one reading cost, and what it costs now

The wrapper writes one record per process it starts into the common Git directory's record folder,
whose path is `<common git dir>/cli-git-lock-holders/`,
and every command that takes a lock reads that folder once
(`SPEC.md`,
section "The lock files a killed command left").
Until this change the reading listed every name in the folder;
sorted all of them;
and read the first 512 of them,
which `MOST_RECORDS` named.
In this repository's main checkout the folder held 1,756,015 records on 2026-12-05T01:08-05:00.
One `git --version` there made 3,432 listing calls of it and opened 514 record files,
which was about 1.2 s of every Git command (issue 6923).

The reading now stops the folder's own listing at `MOST_ENTRIES_READ` (512) entries;
sorts those names in file-name order as before;
and reads the records among them.
A pass therefore costs the bound's listing calls and never the folder's,
whatever the folder holds.

## Progress with records the sweep must keep at 2026-12-13T02:30:02+00:00

Codex checked [retained records][held-window] on the released wrapper.
The estimate in this measurement assumes every listed record can go.
An entire group from a different machine reproduced the missing case.
The wrapper reread the same group on every pass.
The source repair at `16024d92ff` saves a position on the directory for cleanup alone on 64-bit Linux.
A pass judging a Git lock starts at the beginning,
and every pass uses the existing rule for removing a record.
See the [specification](../SPEC.md) for limits on progress.
This correction remains unapproved.

[held-window]: ../../../../doc/troubleshooting/git-lock-record-cleanup-stays-on-the-same-files.md

## How successive passes walked a folder of ended local holders during the measurement

A directory's entries come back in the file system's own order,
which for the trees this repository runs on is the hash of the name and not the order anything was written in.
The reading takes the first window of that order.
The pass's sweep removes the records of gone holders in that window,
and the next pass's listing therefore begins with the names that stood behind the removed ones.
A folder of 1,756,015 records of finished commands loses one window per pass,
which is 3,430 passes at this bound,
since 3,430 windows of 512 entries cover 1,756,160.
A folder a healthy repository holds is read whole in one pass,
because such a folder holds a record per command and every pass sweeps what it lists.

Nothing is written down to remember where a pass stopped:
there is no cursor file and no lock over the folder;
and nothing a command killed mid-pass can leave half-written
(`AGENTS.md` rule `NLK`).
Two commands sweeping at once remove the same litter,
and neither of them fails.

What the window gives up is a lock explained by a record outside it.
That lock keeps the bounded wait and the report it always had,
which is the safe side of the proof
(`SPEC.md`,
"What cannot be proven").
The same was true before this change of every record past the 512th name.

A record that names nobody is left out of the pass altogether,
which is the state a writer leaves:
`note` in `src/native/lock/lock_holder_records.rs` creates a record with one exclusive create
and writes its first line afterwards,
so a start in another process reads a zero-length file there,
and a start that wrote its header and no line leaves one that still names nobody.
The sweep removes what the reading put in its picture and has no explainable holder,
so a record kept there with nobody in it would be unlinked,
and the record of a holder that still runs would go:
that holder's lock could never be cleared by a later pass,
and its proof would wait for a person.
The control `binary::killed_holder_lock::a_record_no_writer_has_written_a_holder_into_yet_survives_a_pass`
stages both states and requires them to stand after a lock-taking start.

## The bound, and what sized it

`MOST_ENTRIES_READ` is 512,
and what sized it is the number of these names one listing call returns.
The reading reads the folder through the C library's directory stream,
which is the one `std::fs::read_dir` uses,
and that stream asks the kernel for as many entries as its buffer holds.
A probe of the same stream measured the two file systems this work met on 2026-12-06:

- this workstation's scratch folder,
  which is on a ZFS volume:
  20,000 entries came back in 40 calls,
  which is about 500 a call;
  and a listing stopped at 512 entries took one call;
- the rented machine's btrfs fixture filesystem:
  4,000 entries came back in 9 calls and 20,000 in 41,
  which is also about 500 a call;
  and a listing stopped at 512 entries took two calls.

So 512 entries is what one call returns,
or two at that call's own rounding,
and that is why the reading costs a fixed and small number of calls rather than one per 500 entries of the folder.
A bound below 512 would make a healthy folder's pass cost more calls than one window needs.
A bound above it would buy nothing a pass does not already get,
because a repository's folder holds a record per command that took a lock,
and every pass sweeps what it lists.

The same figures through the shipped control
(`binary_a_start_that_takes_no_lock_reads_no_record_tests.rs`,
`one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one`)
on a `c3-16-flex` machine of OVHcloud on 2026-12-06.
Its two disposable fixtures hold records that name a boot which has ended and no machine,
which the proof reads as unknown,
so that no pass of any arm sweeps them:

- 4,000 records:
  the walk made 9 calls;
  the reading made 2 calls;
  and 518 record files were opened;
- 20,000 records:
  the walk made 16 calls;
  the reading made 2 calls;
  and 518 record files were opened.

The walk's run is the pass's other listing of the same folder,
bounded by its own entry bound,
which is `MOST_ENTRIES` in `abandoned_locks.rs` and stands at 8,192 entries.
That reading is another round of this chain's subject.
The reading's run is two calls at both sizes,
because it stops at 512 entries whatever the folder holds.

The same control with the reading's bound taken out for one run made 9 calls at 4,000 records and 41 at 20,000.
It read every record of the folder as well,
which was 4,007 and 20,007 files opened,
where this branch reads 512.

## What a start costs at this bound, before this change and after it

This was measured on the same `c3-16-flex` machine on 2026-12-06,
in pushed scripts of the round's own,
because a folder of the issue's size costs a minute to write and the crate's suite would pay that on every run.
Two arms ran there in the same hour:
`main`'s reading,
which lists every name and sorts them and reads 512 of them;
and this branch's reading,
which lists a window of 512 entries and reads them.
The two folders hold the same records with the same identity,
which the proof reads as unknown,
so that no arm sweeps and every arm meets one state.
The pairs are taken in turn,
which is one pass over the big folder and then one over the small.

The counts are exact and repeat exactly.
They are `strace -c -f --trace=getdents64,openat` around the whole pass,
which is the walk and the reading together:

- `main`'s reading at 1,756,015 records:
  3,488 listing calls;
  814 opens;
- this branch's reading at 1,756,015 records:
  60 listing calls;
  814 opens;
- `main`'s reading at 4,000 records:
  65 listing calls;
  817 opens;
- this branch's reading at 4,000 records:
  59 listing calls;
  816 opens.

The listing calls that went are the reading's own.
About 3,430 of `main`'s 3,488 at the big folder were its listing of that folder's 1,756,015 names at about 500 a call.
This branch's reading makes 2 of them at either size,
counted by the trace's own run in the control above (`reading_listings`).
The opens are nearly the same at both sizes,
and they are the records the reading read and the wrapper's own files.

The time of one pass,
five pairs in turn:

- `main`'s reading took these at the big folder:
  3.070 s,
  3.084 s,
  3.098 s,
  3.089 s,
  and 3.127 s;
  and these at the small one:
  0.0345 s,
  0.0313 s,
  0.0342 s,
  0.0363 s,
  and 0.0351 s.
  The medians are 3.089 s and 0.0345 s,
  so a pass over the folder of the issue's size cost 89.5 times one over a small folder;
  the pairs' own ratios lie between 85.0 and 98.6.
- this branch's reading took these at the big folder:
  29.94 ms,
  31.93 ms,
  29.02 ms,
  32.48 ms,
  and 28.04 ms;
  and these at the small one:
  26.21 ms,
  26.13 ms,
  31.15 ms,
  30.99 ms,
  and 30.22 ms.
  The medians are 29.94 ms and 30.22 ms,
  so the ratio is 0.99;
  the pairs' own ratios lie between 0.93 and 1.22;
  which is to say the folder's size no longer moves the pass.

So one start over a folder of 1,756,015 records cost 3.089 seconds before this change,
and it costs 29.94 milliseconds after it,
which is 0.0097 of the former.
What is left does not grow with the folder,
and the reading's own share of it is 2 listing calls and 512 record reads at any size.

What the folder still costs is the walk of the Git directory,
which reads the record folder's entries up to its own bound (`MOST_ENTRIES` in `abandoned_locks.rs`).
That reading is another round of this chain's subject:
of the 60 listing calls this branch's pass made at 1,756,015 records,
2 were the reading's,
and the rest were the walk's own listings of that folder and of the Git directories it visits.

A third arm was taken and is kept for its own sake only.
With the bound taken out of the reading's listing and out of its reading together,
one pass took 24.75 s and opened every record of the folder (1,756,315 opens).
That is no state any released build has,
since `main`'s reading lists every name and reads 512 of them,
and it is named here so that a reader who meets the log knows what it measured.

## The controls

- `binary::a_start_that_takes_no_lock::one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one`
  requires the reading's listing calls at 20,000 records to be no more than at 4,000;
  and the records it opened to be no more either.
  Its red is the reading's bound taken out for one run,
  which made 9 calls at the small folder and 41 at the large one,
  and opened every record.
- `lock::lock_holder_records_tests::a_folder_one_reading_cannot_empty_shrinks_with_each_pass_and_keeps_the_live_holders_record`
  requires a folder of one record more than one reading lists to shrink with each pass,
  down to the record of a helper the control keeps alive.
  Its red is the sweep made to remove nothing for one run,
  which left the folder at 514 records through four passes.
- `binary::killed_holder_lock::a_record_no_writer_has_written_a_holder_into_yet_survives_a_pass`
  requires a zero-length record and a header-only one to stand after a lock-taking start.
  Its red is the reading that kept a record naming nobody in the pass's picture,
  which the sweep unlinked.
- `binary::a_start_that_takes_no_lock::a_start_that_takes_a_lock_still_runs_the_pass`
  is the positive control of the trace:
  the same reader must see the record folder listed and a record opened for a command that takes a lock.
  Its fixture now holds no filler record at all,
  where it held 20,000,
  because a reading lists a bounded window of the folder and the record a kill left is that control's whole question:
  a folder of 20,000 gives the window a set this record need not be in,
  and the control would then fail for the folder's order rather than for the proof.

## What this change does not decide

Whether a command should drain a folder of millions of records on its own,
and whether removing that many records in a person's repository needs the person's word first,
are the owner's questions and not this change's,
and they stand where they stood
(`doc/handover/questions-for-the-owner.md`).
One pass no longer costs what the folder holds,
and a folder of records of finished commands shrinks by one window per command that takes a lock.
No command was added that drains the folder,
and neither was a management verb nor a flag.
