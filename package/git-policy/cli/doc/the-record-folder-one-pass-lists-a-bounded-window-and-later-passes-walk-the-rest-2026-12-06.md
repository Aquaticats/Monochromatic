# The record folder: one pass lists a bounded window, and later passes walk the rest

What this page holds:
what one reading of a repository's lock-holder record folder costs now,
how successive passes walk a folder larger than one reading,
the measurements that sized the bound,
and what the change gives up.
It sits beside the reading itself
(`src/native/lock/lock_holder_record_reads.rs`,
`every_holder` and `MOST_ENTRIES_READ`),
the sweep that moves the reading on
(`RecordedHolders`'s `sweep`,
reached from `src/native/lock/abandoned_locks.rs`,
`clear_abandoned_locks`),
and the controls in
`src/native/binary/binary_a_start_that_takes_no_lock_reads_no_record_tests.rs`
and
`src/native/lock/lock_holder_records_tests.rs`.

Unapproved and non-final:
the work is described and checked;
the owner declares completion.

## What one reading cost, and what it costs now

The wrapper writes one record per process it starts into
`<common git dir>/cli-git-lock-holders/`,
and every command that takes a lock reads that folder once
(`SPEC.md`,
section "The lock files a killed command left, and the record that proves its holder gone").
Until this change the reading listed every name in the folder,
sorted all of them,
and read the first 512 (`MOST_RECORDS`).
In this repository's main checkout the folder held 1,756,015 records on 2026-12-05T01:08-05:00,
so one `git --version` made 3,432 listing calls of it and opened 514 record files,
about 1.2 s of every Git command (issue 6923).

The reading now stops the folder's own listing at `MOST_ENTRIES_READ` (512) entries,
sorts those names in file-name order as before,
and reads the records among them.
A pass therefore costs the bound's listing calls and never the folder's,
whatever the folder holds.

## How successive passes walk the whole folder

A directory's entries come back in the file system's own order,
which for the trees this repository runs on (btrfs, ext4) is the hash of the name and not the order anything was written in.
The reading takes the first window of that order;
the pass's sweep removes the records of gone holders in that window;
and the next pass's listing therefore begins with the names that stood behind the removed ones.
A folder of 1,756,015 records of finished commands loses one window per pass,
which is 3,431 passes at this bound,
and a folder a healthy repository holds (a record per command, every pass sweeping it) is read whole in one.

Nothing is written down to remember where a pass stopped:
there is no cursor file, no lock over the folder,
and nothing that a command killed mid-pass can leave half-written
(`AGENTS.md` rule `NLK`).
Two commands sweeping at once remove the same litter and neither fails.

What the window gives up is a lock explained by a record outside it:
that lock keeps the bounded wait and the report it always had,
which is the safe side of the proof
(`SPEC.md`,
"What cannot be proven, and is therefore kept").
The same was true before this change of every record past the 512th name.

## The bound, and what sized it

`MOST_ENTRIES_READ` is 512, and three measurements put it there.
All of them are on fixtures of records whose holders judge unknown,
so no pass of any arm sweeps them and the counts and times are the reading's alone.

The first is the count of listing calls one lock-taking start makes of the folder,
counted the way this crate's budget controls count a start:
`strace --trace=getdents64,openat,openat2` around the real wrapped binary
(`binary_a_start_that_takes_no_lock_reads_no_record_tests.rs`).

The second is the time of one such start at the two folder sizes,
taken as pairs in turn,
because a single time on a shared host is noise
(`AGENTS.md` rules `NQB` and `TVC`).

The third is a probe of the C library's own directory stream,
which is the one `std::fs::read_dir` reads,
on each file system's directory buffer:
a listing call returns as many entries as the buffer holds,
which was 512 entries of these names on a 32 KiB buffer and 60 on a 4 KiB one.

Measured figures:
TBD after the rented machine's run.

## What a start costs at this bound

TBD after the rented machine's run.

## The controls

TBD after the rented machine's run.

## What this change does not decide

Whether a command should drain a folder of millions of records on its own,
and whether removing that many records in a person's repository needs the person's word first,
are the owner's questions
(`doc/handover/questions-for-the-owner.md`) and not this change's:
one pass no longer costs what the folder holds,
and a folder of records of finished commands now shrinks by one window per command that takes a lock.
No command, management verb or flag that drains the folder was added.
