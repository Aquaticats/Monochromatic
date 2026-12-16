# What building the mount table costs when many of its lines are binds of one file system

**Unapproved and non-final.**
The owner declares completion.
Measured on 2026-12-02 on this workstation,
on the tree of commit `1e7b3756120c4712cdedc93ae04e8eef80cc07d5`
(`git log --format=%cI -1` answers `2026-12-02T01:16:06-05:00`),
by the round whose branch is
`fix/cargo-shadow-cli-issue-6881-four-lows-one-carry-over-and-one-sentence-of-the-read-of-0-1-5-alpha-31-are-mended-or-stated`.
Every row is in `the-cost-of-building-the-mount-table-2026-12-02.tsv`.

## The finding this answers

L-5 of the second-pass read of `0.1.5-alpha.31`
(`second-pass-read-of-0.1.5-alpha.31-of-2026-12-01.md`):

> where a bind mount leads is worked out by comparing every mount line with every other,
> twice per pass,
> and the cost was measured only on a table with no bind

The read reasoned from the source and timed nothing.
The page of the earlier measurement,
`the-cost-of-the-mount-match-measured-2026-12-01.md`,
timed a dry pass over 4,001 trees on this machine's own table,
which has 41 lines and at most two sharing a device,
so it measured the lookups a question makes and not the build of the table.

## What was timed

One call of `MountTable::from_the_text_of_the_mount_table`
(`src/lean_mounts.rs`),
which is the one public door the build has:
it reads the text into the mount points the table names
and into the folders each mount of a subtree leads to
(`where_the_binds_lead` in `src/lean_mounts/where_a_bind_mount_leads.rs`).
Nothing else of the crate ran,
no mount was made or read,
and the mount table of this machine was not read.

Two arms of one text size,
each handed to the same function in the same process:

- `binds`:
  the first line mounts a whole file system on device `8:1` at `/`,
  and every other line mounts a subfolder of that same file system at a folder of its own
  (`<id> 1 8:1 /s/<i> /mnt/b<i> rw - ext4 /dev/sda1 rw`).
  This is the shape a host reaches with many bind mounts of one root file system,
  and in it every pair of lines shares the device,
  so the inner walk does the whole of its work:
  a prefix test,
  a join,
  and a lookup in the list of folders already found for that mount point.
- `no-binds`:
  the same number of lines,
  each a mount of a device of its own,
  so every pair of lines is turned away by the device comparison alone.

The two texts differ in that one field and in nothing else:
same number of lines,
same lengths,
same options.

## How it was run

One process,
one harness,
one build of each arm of each size before any round is timed.
The arms alternate in one round,
and the order swaps on every round,
so a host whose load grows over the round costs both arms the same.
Seven rounds an arm at each size,
three sizes:

- 250 lines,
  which is about six times this account's own table;
- 1,000 lines;
- 4,000 lines,
  the projection the earlier page used.

The harness is `src/bin/mount-table-with-and-without-many-binds.rs`,
copied into the crate,
built with `cargo build --release --bin mount-table-with-and-without-many-binds`,
and taken out again:
it is not part of the crate and is not committed,
and a round that wants these numbers again writes that file again.
It prints one row per build,
`size`,
`round`,
`arm` and `nanos`,
and the program was started in its own scope,
`systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax=8G`,
`CPUQuota=800%`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec=1800`.

## The numbers

Milliseconds one build of the table took.
Every value is in the table beside this page,
where each round is a row.

### 250 lines

- `binds`:
  2.648 / 2.637 / 2.632 / 2.641 / 2.621 / 2.626 / 2.679 ms a round
  (median 2.637,
  spread 2.621 to 2.679)
- `no-binds`:
  0.175 / 0.169 / 0.170 / 0.167 / 0.173 / 0.180 / 0.180 ms a round
  (median 0.173,
  spread 0.167 to 0.180)
- ratio round by round:
  14.60 to 15.79,
  15.19 as the median

### 1,000 lines

- `binds`:
  42.969 / 41.494 / 38.323 / 38.964 / 39.188 / 39.231 / 39.265 ms a round
  (median 39.231,
  spread 38.323 to 42.969)
- `no-binds`:
  2.270 / 2.273 / 2.033 / 2.279 / 2.126 / 2.228 / 2.048 ms a round
  (median 2.228,
  spread 2.033 to 2.279)
- ratio round by round:
  17.09 to 19.17,
  18.43 as the median

### 4,000 lines

- `binds`:
  606.821 / 610.865 / 605.578 / 600.281 / 598.186 / 605.030 / 609.424 ms a round
  (median 605.578,
  spread 598.186 to 610.865)
- `no-binds`:
  25.192 / 27.561 / 24.330 / 24.161 / 24.606 / 23.435 / 23.849 ms a round
  (median 24.330,
  spread 23.435 to 27.561)
- ratio round by round:
  22.16 to 25.82,
  24.84 as the median

So at 4,000 mount lines,
a table of binds of one file system costs 24.8 times a table of the same size in which no line is a bind,
which is 606 ms against 24 ms,
and 15 times at 250 lines.
The ratio rises with the size because both sides of it grow with the square of the line count,
while the bind side's inner body is the expensive one.

The build grows with the square of the line count,
which is what the read says:
four times the lines costs 15.4 times the build on the bind arm,
which is 605.578 ms at 4,000 against 39.231 ms at 1,000,
and 14.9 times from 250 to 1,000,
against the 16 times a square predicts.
The no-bind arm grows the same way from a smaller base,
10.9 times from 1,000 to 4,000 and 12.9 times from 250 to 1,000,
because its own double walk still visits every pair of lines.

This machine's own table has 41 lines,
so a pass here pays about a thirteenth of a millisecond for the build,
which is the 250-line number scaled by the square of the ratio of the two line counts:
what this page measures is a cost a host with thousands of mounts of one file system pays and this one does not.

## What changed, and what did not

The second call the read names is gone.
`remember_what_is_mounted` (`src/lean_mounts.rs`) asks for the mount points alone,
through `read_mounted_points`,
and the folders each bind leads to are worked out for the table a pass asks its questions of,
which is `read_mounted`,
and for nothing else.
The file is opened once per caller in `mount_table_text`,
so removing the answer that pass threw away removed the work and not a read of the table.

Nothing else about the build changed:
the comparison of every line with every other is still there,
and this page measures it rather than mending it.
Whether it should be made cheaper is the owner's to weigh:
a table of 4,000 binds costs 606 ms once a pass,
and this account's own table is 41 lines.

## What this measurement does not say

- The two texts are made by the harness and are not a real host's mount table:
  what a real table holds between its lines is irrelevant to the walk,
  and the walk is what was timed.
- The host was busy with other rounds throughout,
  which is why both arms ran in the same round,
  in alternation,
  and the ratio is given with each arm's own spread rather than as an absolute time.
- The measured cost of the discarded call was not timed on its own:
  what is established is that the call is not made,
  which is read from the arm of `remember_what_is_mounted` in `src/lean_mounts.rs`.
- The 4,000-line table is a size this account does not hold,
  as the earlier page says of its own projection.
