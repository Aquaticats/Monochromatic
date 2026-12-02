# What an unreadable clock record tells a person, and how the record reaches its name

Status:
**unapproved and non-final**,
written by the round on branch
`fix/cargo-shadow-cli-an-unreadable-clock-record-tells-a-person-what-to-do-and-the-record-is-synced-to-disk-before-it-takes-its-name`.
The owner declares completion.
The worktree was made from `main` at `4ecdb362c1`,
the round merged `origin/main` at `483083e2d6` before it started,
and it merged `origin/main` again before it ended,
at `7052521042`,
`ec8ee8b054`,
`5d21619171`
and `135fe9db3d`,
in merge commits `cf991352a6`,
`e8b35a5183`,
`60daf0d576`,
`d7796bd12a`
and `922cbcbf76`.
The package's own test task ran on the tree of the last of those,
and it reported `1365 tests run: 1365 passed, 28 skipped`.
`main` kept moving while the round worked,
so a later `main` is newer than every check the round ran.

## The state this page is about

`lean-clock` in this tool's state directory keeps the wall second and the boot second of the last pass,
so a wall clock set forward can be told from ordinary time.
Merge `4d2dc18664` made a record that is there and cannot be read withhold every mechanism of a pass and the `records` command,
which the owner's bar requires:
a wrong removal in any state counts.
What was left over was words that sent a person to a repair that cannot happen,
three sentences that no longer matched the code,
and a record write that a crash could cut short between the bytes and the name.

## The three records that are not readable, and what each pass printed

Three records of the same name were put under a `HOME` and an `XDG_STATE_HOME` of the fixture's own,
and `cargo-shadow lean records` was run over an empty directory with the binary built from this worktree.
A stand-in `systemctl` and `systemd-run` stood first on `PATH` and were never called.

- A record cut short,
  `cargo-shadow lean clock 1` and `wall 1` and nothing more:
  the pass printed the clock line and `run records: nothing is judged and nothing is removed`,
  and left the two bytes it found at the name.
- A record whose first line is another tool's,
  `cargo-shadow lean progress 1`:
  the same two lines,
  and the same file left at the name.
- A record of this version with a fourth line `watched 7`,
  whose tag this version does not know:
  the pass weighed the clock the record states,
  printed `run records: 1 verification directories read; removed 0 records`,
  and wrote the record again with the unknown line gone.

So the tool calls the first two unreadable and withholds on them,
and it reads the third as its own record.
The first line of a file is what decides whether it is this record,
and a missing or unparsable line of the three the rule reads makes it unreadable too;
a tag this version does not know is skipped (`_ => continue` in `parse_record`).

## The line before and after, and the remedy a person can carry out

Before:

```text
the clock: `<state>/lean-clock` could not be read (it was read and is not the record this version of the tool writes), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing: read that file, or remove it if it is not this tool's, and run the pass again where it can be read
```

After:

```text
the clock: `<state>/lean-clock` could not be read (it was read and is not the record this version of the tool writes), so whether the wall clock is ahead of the clock these ages were written on cannot be told, and this pass weighs no age and removes nothing; every pass after it keeps the same until the file is gone, because nothing repairs a record cut short: check the machine's date against a clock you trust, put the clock right if it is wrong, then remove that file; the pass after that finds no record, and a pass with no record trusts the clock the machine reports, so a step the file held is not recovered
```

A record cut short holds no step a person could repair or a later pass could read,
so the old remedy named two things nothing can do.
The new line says what the withhold is for,
what a person does about it,
and what the next pass does once the file is gone.

What the round on issue 6845 changed on 2026-12-01:
the line quoted above is the one a pass prints for a record no later pass reads:
a record cut short,
a file whose mode or kind refuses the read,
and a file read whole that is not this record.
A read that failed because the process was out of descriptors,
or because the file system answered an input error,
is no longer answered with it:
that line says what happened and that the next pass reads the record again,
and asks nothing of a person,
because removing a good record for a failure of the moment forgets a counted step (L-4 of the second-pass read of
`0.1.5-alpha.30`).
Both kinds withhold every age,
and both leave the record as it was.
The two lines and the rule that tells the kinds apart are in `src/lean_clock_record_reading.rs`.

What the round on issue 6881 changed on 2026-12-02:
a read whose error number is neither of those two kinds is no longer answered as one a later pass makes.
A socket at the name (`ENXIO`),
a stale network file handle (`ESTALE`),
and a file system's input error (`EIO`),
each took the line that says the next pass reads the record again,
and every pass printed it for good while nothing read the file.
That read is now the third kind,
`NotKnown`,
and its line says what this pass does,
that a later pass printing the same line is the sign to look at the file,
and what to do in each of the two states a look at it finds.
The three kinds,
their numbers and their lines are in `src/lean_clock_record_reading.rs`;
L-2 of the second-pass read of `0.1.5-alpha.31` is the finding.

The control is `the_line_an_unreadable_clock_record_prints_names_the_remedy_and_the_pass_after_it` in `tests/lean.rs`.
It runs the built binary on a fixture whose state directory holds a record cut short and whose verification directory holds one run record thirty days idle,
holds the line's words (`check the machine's date`,
`then remove that file`,
`trusts the clock the machine reports`,
and neither of the old two),
and then carries the remedy out:
it removes the file the line names and runs the same command again.
That pass prints `run records: 1 verification directories read; removed 1 records` and the record is gone,
which is the line's claim about the next pass,
held by running it.

## The three sentences, each against what the passes showed

- The README said a record "that is there and cannot be read or holds lines this version does not read" is unreadable.
  The third record above shows the second clause is false:
  a line whose tag this version does not know is skipped,
  and the pass weighs the clock the record states.
  The README now names what actually makes a record unreadable:
  the file could not be read at all (a folder,
  a link,
  a pipe,
  a file this user may not read),
  or it was read whole and is not this record (another tool's first line,
  or a line of the three missing or not a number).
- The doc comment of `parse_record` said "A record that cannot be read is treated as a first pass",
  which is the opposite of what `judge_this_pass` does with it.
  It now says the file is told apart from a first pass by its caller,
  and what makes a file not this record.
- The README said the record is left "for the pass that can read it".
  No later pass reads a record cut short:
  every pass withholds and says so until a person removes the file,
  and the first two records above were left byte for byte as they were,
  under a pass that read them.
  The README now says no later pass reads a record cut short,
  and the line says so in its own words.

Two more sentences the round found on the same subject say the same false thing and are corrected,
the one in `judge_this_pass`'s comment ("so a step it holds survives to the pass that can read it")
and the one in `doc/how-a-pass-tells-its-own-clock.md` ("until a person reads that record or removes it").

## How the record reaches its name, and what the sync costs

At `4ecdb362c1`,
`save_staged` (`src/lean_progress.rs` lines 345 to 388) does this:

1. makes the state directory;
2. makes a staging name of this run's own,
`<name>.<pid>-<count>.new`;
3. `write_staging` (`src/lean_progress.rs` lines 417 to 442) opens it `WRONLY | CREATE | EXCL | CLOEXEC` with mode `0600`,
writes the record with `write_all`,
and returns,
which closes it;
4. `fs::rename` (line 378) gives it the record's name.

Nothing asks the kernel to put the bytes on the disk before the rename,
so a power loss between the two can leave the record's name over a line the disk received partly or not at all,
which is the state in which every pass withholds everything until a person removes the file.

Now `write_staging` calls `file.sync_all()` after `write_all` and before it returns (`src/lean_progress.rs` line 461),
so the bytes are on the disk before the rename gives them the name.
The mount record,
the progress record and the clock record all go through this one write,
so each record a pass writes pays one sync.
`save_staged` still reports a failed sync as a failed save,
and the record is then left as it was.

The control is `the_staged_record_is_on_the_disk_before_it_takes_its_name` in `src/lean_progress_tests.rs`,
which is the shape `bounded_run_tests.rs` uses:
a helper process writes one record through the production write under `strace -f -y`,
and the test reads the calls the kernel was given,
in order:
`write` of the record's text,
`fsync` of the staging file answered with zero,
and the rename of the staging name onto the record's name.
Shown red without the `fsync`,
it fails with the calls that stop at the rename.

Cost,
measured on 2026-12-01 on this host in `systemd-run --user --scope --slice=agent-work.slice`.
The tables are `the-record-write-before-and-after-the-sync-timed-2026-12-01.tsv` and
`a-pass-before-and-after-the-sync-timed-2026-12-01.tsv` beside this file.

- One record's staging write,
  200 rounds,
  each round running the four arms in the same order on the same disk:
  create and write and close and rename took 52.4 us at the median,
  the same with the sync took 115.9 us,
  and the ratio of the two is 2.211 (per-round median 2.175,
  5th percentile 1.753,
  95th 2.616).
  The change therefore adds 63.5 us to one record's write.
- The positive control the harness needs:
  a second record of its own written the same way took 233.5 us,
  1.99 times the synced write (per-round median 1.987,
  5th percentile 1.575,
  95th 2.486),
  so the harness resolves the cost of one more sync of one more file at this size.
- A second `fsync` of the same file,
  after the first one returned,
  added nothing (ratio to the synced arm 1.005,
  per-round median 0.994):
  the first call returns only when the bytes are on the disk.
- A whole pass,
  `cargo-shadow lean records` over an empty directory with the clock record absent so each pass writes one,
  30 rounds alternating the unchanged build and this one:
  median 124.5 ms unchanged against 124.1 ms changed,
  per-round ratio median 0.997 (5th percentile 0.918,
  95th 1.126).
  The sync is 63.5 us of a pass of about 124 ms,
  which is 0.05 per cent,
  below what this harness resolves.
  Its positive control:
  two unchanged passes in one sample cost 1.995 times one,
  so the harness does resolve a difference the size of a whole pass.

## The two sentences that did not wait for the owner's answer, and the answer the owner gave

- `doc/how-a-pass-tells-its-own-clock.md` said "Nothing a process without privilege reads says which of the two is right".
  That is too strong.
  The kernel keeps a flag for whether the wall clock is synchronized to a time server,
  and a process without privilege may read it:
  `adjtimex(2)` reports `TIME_ERROR` when `STA_UNSYNC` or `STA_CLOCKERR` is set,
  and an ordinary user may pass `modes` as 0 or `ADJ_OFFSET_SS_READ` to read the state (`man 2 adjtimex`,
  read on this host).
  What the flag cannot say is what the clock read before a step,
  so it does not tell a pass what to weigh an age against,
  and no source of this crate reads it.
  Whether a pass that found the clock unsynchronized should keep everything is not measured here,
  and this page does not answer it.
- The README now says what a first pass cannot tell and why keeping everything on it would not help:
  a first pass has no earlier reading to compare with,
  and a withheld first pass would still write its record with the wall second and the boot second it read,
  so the pass after it compares the same already-moved clock,
  trusts it,
  and the removal only comes one pass later.
- The three clock states are stated limits of the bar for turning the cleanup service on:
  a first pass,
  the first pass after a reboot,
  and a machine with no state directory to keep the record in.
  The owner accepted them on 2026-12-01,
  and the README says so in the place and the form it uses for the mount-point state,
  citing `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "One answer of 2026-12-01T09:11:48-05:00",
  recorded at 2026-12-01T09:12:32-05:00.
  The clock page says the same in its own words.
  An unreadable record is not among those states:
  it still withholds the pass.
  The tool's behaviour does not change by that answer.

## What this round did not verify

- It did not cut a record short with a real power loss.
  The control reads the calls the kernel was given,
  which is what shows the order of the write and the sync;
  that the bytes survive a power cut is what the sync is for,
  not a thing this host can show without one.
- It did not read `adjtimex(2)`'s flag from the crate,
  because the crate does not read it.
  Whether reading it closes the three states is a measurement on a rented machine and is not this round's.
- The full suite's own totals are in the round's report rather than here.

## The commits of this round

- `3b0717c70e`:
  the staging write is synced to disk before the rename,
  with its syscall control.
- `db138f61cc`:
  the line's remedy,
  the three sentences,
  the owner's stated limits,
  and the two sentences that did not wait for the owner's answer.
- `c1bc40b521`:
  this page and the two timing tables.
- `4d6d3b41fb`:
  the README's clause about the synced write stands as its own sentence.
- `cf991352a6`,
  `e8b35a5183`,
  `60daf0d576`,
  `d7796bd12a`
  and `922cbcbf76`:
  the five merges of `origin/main`.

The round's own report,
with its logs,
says what each pass printed.
