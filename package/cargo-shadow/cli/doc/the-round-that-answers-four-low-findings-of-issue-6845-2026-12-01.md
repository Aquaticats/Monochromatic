# The round that answers the four Low findings of the read of `0.1.5-alpha.30`

Unapproved and non-final:
only the owner declares a round finished,
and nothing here says the issue's "Done means" holds until the owner reads it.

Issue 6845 of this repository.
The four findings are L-1 to L-4 of [the second-pass read of `0.1.5-alpha.30` of 2026-12-01](second-pass-read-of-0.1.5-alpha.30-of-2026-12-01.md),
whose every statement about the code is a reading of the source and not a run:
a failed or killed write leaves its staging file for ever;
the record of mount points follows a link where the other records refuse one,
and splits a mount point whose path holds a line feed;
`RunError::TheDeadlineWasRefused` has a message and no constructor;
and the line for a clock record that cannot be read tells a person to remove the file even when the read failed for a reason that passes.

The bar is the project's own,
"the cleanup timer's bar" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
which sends every finding to a fix round and a new alpha.
The round on issue 6844 (merge `c0ab766312`) merged before this one and changed the same files,
and what it left is built on here.

## 1. The four findings, shown before the mend

The base of this branch is `main` at `7d88ba79b5`,
committed at 2026-12-01T16:11:39-05:00.
Every control below was committed before the mend that turns it green,
so the history holds both,
and the whole output of the run that failed is in the round's `keep/` folder under the name beside it.

- L-1,
  a failed write's staging file:
  `lean_progress::lean_progress_tests::a_write_that_failed_leaves_no_staging_file_behind` read `["lean-progress", "lean-progress.1052630-0.new"]` where it asserts that the record's name is all the state directory holds.
  The failure is a real one:
  a folder at the record's name,
  which the rename onto it refuses.
  The output is in `keep/red-controls-before-the-mend/seven-controls-on-7d88ba79b5-six-red-one-green.log`.
- L-1,
  the staging files a killed pass leaves:
  `lean_progress::lean_progress_tests::a_staging_file_left_by_a_process_that_is_gone_is_removed_and_one_a_live_process_made_is_left` found `lean-clock.4194305-3.new` and `lean-progress.4194305-0.new` still there after a pass wrote its record,
  where the number is one more than `/proc/sys/kernel/pid_max` (4194304 on this machine) and so a process the kernel cannot have.
  Same file.
- L-2,
  the link:
  `lean_mounts::remembered_mount_points::remembered_mount_points_tests::a_link_at_the_records_name_is_refused_and_the_record_is_not_written_over` read `{"/data/w"}` out of a file of the fixture's own that a link at the record's name named.
  The output is in `keep/red-controls-before-the-mend/controls-of-steps-2-3-4-red-on-7d88ba79b5.log`.
- L-2,
  the line feed:
  `a_mount_point_whose_path_holds_a_line_feed_comes_back_whole_from_the_reader` (the control as it was written first,
  before this round chose the other of the issue's two answers) read `{"/…/a"}` from a record whose writer was given `"/…/a\nb"`.
  Same file.
- L-3,
  the unconstructed variant:
  `run_error_construction_tests::every_variant_of_the_runs_error_is_constructed_by_the_crates_own_code` answered `["TheDeadlineWasRefused"]`,
  read out of the enum's own declaration.
  The output is in `keep/red-controls-before-the-mend/seven-controls-on-7d88ba79b5-six-red-one-green.log`.
- L-4,
  the line for a passing read error:
  `lean_clock::lean_clock_tests::a_read_that_failed_for_a_reason_that_passes_says_a_later_pass_reads_it_again` made a real `EMFILE` by setting this process's working limit on open files to zero for the length of the read,
  and the line it read held `then remove that file` for a record that was whole.
  Same file.

The seventh control of that commit,
`lean_clock::lean_clock_tests::a_record_no_later_pass_reads_is_told_to_be_removed`,
passed on the base already:
a record cut short and a record a mode refuses are told to be removed,
which is right for those two kinds,
and the control is there so that the mend cannot make the two kinds one.

### The binary built from this branch, run under a home of its own

Four demonstrations ran `target/release/cargo-shadow` over a home,
a `CARGO_HOME`,
a `RUSTUP_HOME` and a `XDG_STATE_HOME` of the fixture's own,
inside a throwaway checkout of the fixture's own,
with a stand-in `systemctl` and a stand-in `systemd-run` first on `PATH` (neither was ever called) and `DBUS_SESSION_BUS_ADDRESS` unset.
The script that ran them is `keep/the-demonstrations-with-the-binary.sh`,
and it wrote these four files,
all under `keep/`:

- `the-binarys-pass-removes-the-staging-files-of-processes-that-are-gone.log`:
  a state directory holding `lean-progress.4194305-0.new`,
  `lean-clock.4194305-7.new`,
  a staging file named with the running shell's own process number,
  and `lean-progress.new`.
  One `lean run --dry-run --only records` left the two dead-process files gone and the live process's file and the retired name exactly where they were.
- `the-binary-refuses-a-link-at-the-record-of-mount-points.log`:
  a link at `lean-mount-points` to a record-shaped file of the fixture's,
  and the pass printed the mount record's own line about it,
  the one quoted in step 3,
  left the link a link,
  and left the file it names byte for byte as it was.
- `the-binary-prints-the-line-for-a-record-no-later-pass-reads.log`:
  a folder at `lean-clock`,
  and the pass printed the removal line (``could not be read (not a regular file) … then remove that file``),
  added `run records: nothing is judged and nothing is removed: …`,
  and left the folder standing.
- `the-binary-prints-the-line-for-a-clock-record-cut-short.log`:
  a record a write stopped inside its last line,
  and the pass printed the removal line (``could not be read (it was read and is not the record this version of the tool writes) … then remove that file``) and left the bytes as they were.

The line for a passing read error is not shown through the binary,
and why is measured rather than guessed:
`keep/the-binary-cannot-be-given-a-descriptor-limit-low-enough-to-fail-its-own-open.log` records that
(the attempts before that measurement are in
`keep/the-attempts-that-could-not-stage-the-may-pass-line-through-the-binary.log`) `ulimit -n 3` ends the binary in the loader (`error while loading shared libraries: libgcc_s.so.1: cannot open shared object file: Error 24`) and `ulimit -n 4` leaves the program one spare descriptor,
so its own first open succeeds.
The state that line is for is held end to end by the control above instead,
which makes the real `EMFILE` from inside the running process,
and by `lean_clock_record_reading_tests::a_read_that_failed_for_a_moment_may_pass`,
which reads the same failure through the kernel's own answer.

## 2. The staging files a write or a kill leaves

### A failed write removes its own staging file

`save_staged` in `src/lean_progress.rs` now removes the file it created when the write or the sync of its bytes fails,
and when the rename that publishes the record fails.
It removes only that file:
the name was made for this process and opened with `O_EXCL`,
so no other name of a file can be at it,
and the removal happens after the descriptor is closed.

### A killed pass's staging file is removed by a later pass

What a later pass could do,
and what each way risks:

- Remove every file that looks like a staging name,
  on every pass.
  Risks:
  it deletes the staging file of a copy of the tool,
  or of another pass of this one,
  that is writing it at that moment.
  That writer's rename then finds no file and the record it meant to publish is not written,
  which for the mount record is a mount point this pass learned and did not keep.
- Remove only files whose process number the kernel no longer has.
  Risks:
  it leaves for ever a staging file whose number a live process took after the writer died,
  because nothing in the name says which process made it.
  It never removes a file a live process is writing,
  because a writer's own staging file exists only while its process runs.
- Leave them and say so.
  Risks:
  nothing is removed,
  and on a full disk every failed pass is one more file on the disk that is full,
  which is the state the finding names.

The way built is the second:
`lean_progress::remove_the_staging_files_of_processes_that_are_gone` reads every name in the state directory that is one of this tool's four record names followed by `.<number>-<count>.new`,
and removes it only when `/proc/<number>` is not there.
`save_staged` calls it before it stages its own record,
so every write of any of the four records sweeps the directory.

What it leaves,
and why that is the safe direction:
a staging file whose number a live process has taken since its writer died (a rule that cannot tell a number that was taken from one that was kept leaves it,
and leaving a file is not a removal);
the retired `lean-progress.new`,
which an older version staged the record under and which this version neither opens nor removes;
and a staging file whose removal fails,
which is not reported,
because the state directory that denies a removal is the one where the record's own write fails and says so.
It says nothing in a pass's own output when it works:
it is housekeeping of the tool's own state directory,
and the README says what it does.

The controls are the two named in step 1,
and the binary run above holds the wiring from `run_lean` to the sweep.

## 3. The record of mount points refuses a link

`src/lean_mounts/remembered_mount_points.rs` read the record with `std::fs::read_to_string`,
which follows a symbolic link.
It now calls `lean_text::read_unlinked_regular_file`,
which opens the name with `O_NOFOLLOW` and answers only when the entry it reached is a regular file,
which is what the clock,
progress and access records are read with.

`lean_text::read_unlinked_regular_file` is new,
and it is the one reader in the crate with no bound:
the record grows with the mount points a machine meets,
so no number a reader could stop at is a number a measurement or the owner stands behind,
and a record refused for outgrowing a typed bound would withhold every absence it qualifies.
A link,
a pipe,
a folder and a device at the name are refused before anything is read,
as the bounded readers refuse them.

The line,
from the binary run above:

```text
mount record:
<state>/lean-mount-points:
Too many levels of symbolic links (os error 40),
so no folder is
read as one a file system was mounted at,
and nothing is removed or retired on an absence this pass could
not qualify
```

A link that names nothing is refused the same way,
which is the case that used to read as "no record" and be replaced by the next write.

## 4. A mount point whose path holds a line feed

The issue allows either answer:
the folder comes back whole from the reader,
or it is left out of the record with a line that says so.
This round took the second,
and here is why.

The record is shared state between the copy of the tool a person has installed and the copy this branch installs,
and both `0.1.5-alpha.29` and `0.1.5-alpha.30` were written with the same one-line-per-folder reader,
which has never seen an escape.
A line holding an escaped folder would be read by those releases as a folder whose name holds the escape,
which is a folder no pass saw a file system mounted at;
and the record exists to keep exactly such folders out of the rule's reading.
So `record_text` leaves out a folder that cannot stand on one line,
and `remember` returns one line naming the folder,
the reason,
and what the record not holding it costs:

```text
mount record:
<folder> holds a line feed,
so it is not written into the record;
a file system unmounted
from it later is a folder this tool will not know,
and what lies under it will read as gone
```

The same rule leaves out a folder whose own last character is a carriage return,
because the reader of a line takes that character for part of the line's end (`str::lines`),
so that folder would lose its last character silently.

The frozen parser is held to the writer in `the_parser_of_the_last_published_alpha_reads_every_folder_this_writer_wrote`,
which is the control the round on issue 6844 added,
and the control for this finding (`a_mount_point_whose_path_holds_a_line_feed_is_left_out_of_the_record_and_said`) runs that same frozen parser over the text the line-feed control's writer wrote:
it answers the one folder the record holds and nothing for the folder left out,
which is what "every other line" means here.

What this answer gives up:
a file system mounted at a folder whose path holds a line feed is not remembered,
so when it is away the folder below it reads as gone and a tree below it can be removed at its seven idle days.
The pass says so in its own output,
which is what the issue asks for in this branch of the choice.

## 5. `RunError::TheDeadlineWasRefused`

Removed,
with its message,
rather than constructed.
Where the source says a refused deadline is found today:
`bounded_run_fallback::run_bounded` reads the refusal out of the launcher's own standard error (`bounded_run_deadline_refusal::the_deadlines_refusal`),
keeps it for the rest of the process,
and runs the command once more in a process group of its own.
`bounded_run_containment::contain` asks the kept refusal before it discovers anything,
so every later command takes the weaker path without a second refused start.
No caller can see a refusal as an error,
and the one arm that would have reached such a value (the retry with no span left) answers `TimedOut`,
whose message names the whole call's bound and is the truth a person needs there.
"None of the command ran in it" is a fact only the start's mark can show,
and that mark is read in `run_bounded`'s own arms rather than reported as an error.

`run_error_construction_tests::every_variant_of_the_runs_error_is_constructed_by_the_crates_own_code` is the guard that keeps such a variant from returning:
it reads the enum's declaration out of `src/bounded_run/bound_and_error.rs` and fails on every variant that no shipped line below `src/` writes.
It was red on the base with `["TheDeadlineWasRefused"]` and is green now.

## 6. The two lines for a clock record that cannot be read

From the source,
the read errors the record can meet fall into two kinds,
and the code now says which is which in `lean_clock_record_reading::whether_a_later_pass_can_read_it`:

- cannot pass:
  the text was read and is not this record (a record cut short,
  another version's,
  a missing or unparsable line);
  the entry at the name is not a regular file,
  which the reader refuses itself;
  and the kernel's own `EACCES`,
  `EPERM`,
  `EISDIR`,
  `ELOOP` and `ENOTDIR`,
  which is a mode or a name that stays as it is.
- can pass:
  every other failure,
  among them `EMFILE` (the process had no descriptor to give),
  `ENFILE`,
  `ENOMEM`,
  `EIO` (an input error),
  `EINTR` and `EAGAIN`.

The first line,
printed for a record no later pass reads:

```text
the clock:
`<state>/lean-clock` could not be read (<why>),
so whether the wall clock is ahead of the clock
these ages were written on cannot be told,
and this pass weighs no age and removes nothing;
nothing repairs
this file,
so every pass after it keeps the same until the file is gone:
check the machine's date against a
clock you trust,
put the clock right if it is wrong,
then remove that file;
the pass after that finds no
record,
and a pass with no record trusts the clock the machine reports,
so a step the file held is not
recovered
```

The second line,
printed for a read that failed for a reason that passes:

```text
the clock:
`<state>/lean-clock` could not be read (<why>),
so whether the wall clock is ahead of the clock
these ages were written on cannot be told,
and this pass weighs no age and removes nothing;
the read failed
and the record did not,
so the next pass reads that file again,
and this pass leaves it exactly as it was
```

The pass withholds in both (`keeps_everything`,
so no mechanism weighs an age),
and neither line writes over the file.
The words the release used for a cut record are unchanged in the first line but for the clause that said nothing repairs a record cut short,
which was false for a mode and is now "nothing repairs this file".

The controls:
`a_record_no_later_pass_reads_is_told_to_be_removed` holds the first line for a record cut short and for a record a mode refuses,
and the pass's withhold in both;
`a_read_that_failed_for_a_reason_that_passes_says_a_later_pass_reads_it_again` holds the second for a real `EMFILE`,
and asserts the line does not say `remove that file`;
`a_read_a_mode_or_a_kind_refuses_cannot_pass` holds the four refusals a real system call answers (a mode,
a folder and a pipe the reader refuses by kind,
and a link opened with `O_NOFOLLOW`);
`a_read_that_failed_for_a_moment_may_pass` holds a real `EMFILE` in the kernel's own words;
and `the_two_lines_name_the_file_and_ask_for_what_each_kind_allows` holds both texts.
The two lines are also shown through the binary in step 1.

The reading moved to `src/lean_clock_record_reading.rs`,
with `ClockReading` and `read_record`,
because `src/lean_clock.rs` was at its 300 code lines;
`lean_clock` re-exports both,
so every caller still names them there.

## 7. An older record of mount points a power loss cut between two lines

What the code does with such a record is unchanged:
the pass reads it whole and writes the mark of a whole record into it,
which is the choice the round on issue 6844 built and the owner accepted on 2026-12-01.
This round added the acceptance where the project states such things:

- `README.md`,
  in the paragraph that describes the record of mount points and its last line:
  the state is named,
  the owner's acceptance and the decision's own section title and time are cited,
  the cost is quoted in that section's words ("on an account whose older record a power loss cut between two lines,
  trees below the lost folder can be removed while its file system is away,
  and no line says so"),
  the section's example is quoted,
  and the bar is said to read with one more exception.
- `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
  in "What this does not cover",
  in the form its first bullet uses for the accepted mount-point state,
  with the same citation,
  the same cost and the same example.
- `doc/the-round-that-tells-a-whole-record-from-one-cut-short-2026-12-01.md`,
  the "What stays open" bullet that named the state,
  now says the owner accepted it.

The quotations are copied from the decision record and were checked against it by a script before the commit.

## 8. The tasks this round ran

Every run below was a `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`,
its own `RuntimeMaxSec`,
and a `cd` into the worktree.

- `mise run lint` (the package's own `cargo check`):
  exit 0,
  `Finished dev profile`.
- `mise run lint:clippy` (`cargo clippy --release --all-targets -- --deny warnings`):
  exit 0.
- `mise run test`,
  which is the package's own `cargo nextest run --release` through the task's own script:
  exit 0,
  `1407 tests run: 1407 passed, 29 skipped`,
  and the whole output is kept in `keep/the-packages-own-test-task-on-the-merged-final-tree.log`.
  Two whole runs came before it on earlier trees of the branch,
  `1392 tests run: 1392 passed, 28 skipped` before the first merge of `main`
  and `1405 tests run: 1405 passed, 29 skipped` after it,
  each kept in `keep/` under a name of its own.
  The tests this round wrote,
  with the suite's own line for each read from that output:
  `a_write_that_failed_leaves_no_staging_file_behind`,
  `a_staging_file_left_by_a_process_that_is_gone_is_removed_and_one_a_live_process_made_is_left`,
  `a_staging_file_a_killed_pass_left_is_removed_by_a_later_pass`,
  `a_name_is_a_staging_name_only_when_this_tool_would_have_made_it`,
  `a_state_directory_that_is_not_there_has_no_staging_file_to_remove`,
  `a_link_at_the_records_name_is_refused_and_the_record_is_not_written_over`,
  `a_mount_point_whose_path_holds_a_line_feed_is_left_out_of_the_record_and_said`,
  `a_folder_whose_name_is_not_text_is_a_reason_of_its_own`,
  `a_record_no_later_pass_reads_is_told_to_be_removed`,
  `a_read_that_failed_for_a_reason_that_passes_says_a_later_pass_reads_it_again`,
  `a_read_a_mode_or_a_kind_refuses_cannot_pass`,
  `a_read_that_failed_for_a_moment_may_pass`,
  `the_two_lines_name_the_file_and_ask_for_what_each_kind_allows`,
  `every_variant_of_the_runs_error_is_constructed_by_the_crates_own_code`,
  `a_spelling_inside_a_comment_or_a_literal_is_no_constructor`,
  and the nine controls of the record of mount points that the round before this one wrote,
  which still pass.
  The `PASS` line of every one of them is in that output.
- `mise exec -- cargo fmt --check` (`format:rust -- --check`):
  nonzero,
  and the report of it is about the crate,
  not about this round:
  it names 599 places,
  among them files this branch does not touch (`src/scope_start_mark.rs`,
  `src/shim.rs`,
  `tests/lean.rs`,
  and others:
  `git status --short` names none of them).
  This round's two new source files are not among them;
  the check's whole output is in `keep/cargo-fmt-check-after-the-mends.txt`.
- `mise exec -- monochromatic-lint <file>` on every Markdown file this round touched,
  with no finding on a line it wrote.
  The whole files still report findings on lines this round did not write,
  and the one place where a line this round wrote was found
  (`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
  a list whose comma had to end a line) was mended until it reported none.

### The tree the checks ran on

The branch was made from `main` at `7d88ba79b5`,
and it merged `origin/main` twice while it worked:
`5cdc4d4273` merged `a4dd4e9509`,
and `9dd7f24267` merged `3fdc8359a6`.
Every check below ran on the tree of the second merge,
and the whole suite's numbers are that tree's.

## 9. What this round did not verify

- The line for a passing read error,
  through the binary.
  It is held end to end by a control that makes a real `EMFILE` inside the running process,
  and by a control that reads the same failure through the kernel's answer,
  but no shell can stage it for the binary:
  a descriptor limit low enough to fail the program's own first open fails the loader instead,
  which is measured in `keep/the-binary-cannot-be-given-a-descriptor-limit-low-enough-to-fail-its-own-open.log`.
- The arm that removes a staging file when the write of its bytes or the sync fails.
  No control makes `write` or `fsync` fail on this file system,
  and a full disk is not a state this round made;
  the rename's failure is held,
  and the write's and the sync's failures reach the same removal through one call.
- A real power loss,
  and a real full disk.
  No control on this workstation makes either,
  and the record's own guarantees rest on `fsync` before the rename,
  which is not exercised here beyond the control the round before this one wrote (`the_staged_record_is_on_the_disk_before_it_takes_its_name`).
- A real mount point whose path holds a line feed.
  No fixture of this crate mounts anything,
  so the folder the control hands the writer is a folder the control made,
  and not one `/proc/self/mountinfo` reported with `\012` in it.
- The reader of `0.1.5-alpha.29` is the frozen copy in the test module,
  as it was for the round on issue 6844,
  and not the published binary.
- The sentence `run the pass again where that file can be read` in `src/lean_mounts.rs`,
  which a pass prints about the mount record it could not read.
  It is true of a mode that a person puts right and false of a link,
  which no second pass reads through,
  and `tests/lean.rs` pins the words with a record at mode `0000`.
  The file is the mount table's read,
  which the round on issue 6842 rewrote and merged into this branch today,
  so this round names the sentence and does not change it.
- A review by another model of the same vendor,
  which named the three defects this round mended in its last commit
  (the note that held a line feed of its own,
  the name that was not text and was left out without a word,
  and a guard that counted a spelling inside a comment);
  no review from a vendor other than the author's was made,
  and the owner's process puts one at the merge.

## 10. Choices this brief did not decide

### Leave a folder a line cannot hold out of the record, rather than escape it

The issue allows both.
Escaping would keep the folder,
and the cost is that `0.1.5-alpha.29` and `0.1.5-alpha.30` read an escaped line as a folder whose name holds the escape,
which is a folder no pass saw mounted,
so the record would gain a name the rule could act on and lose nothing it knows.
Leaving it out loses the folder:
a file system mounted there is not remembered,
and a tree below it can be removed while that file system is away.
The round took the second because the record is shared with the releases a person has installed,
and a line those releases misread is worse than a line they never see;
the pass says so in one line,
which is what the issue asks for in this branch of its choice.

### The carriage return, folded into the same rule

The finding names a line feed.
A path whose own last character is a carriage return is the same defect one character over:
`str::lines` takes that character for part of the line's end,
so the folder would lose its last character silently.
It is left out by the same predicate and named in its own line.

### The mount record's reader has no bound

The three other records are read with a byte limit.
This one grows with the mount points a machine meets and never drops a line,
so no bound this round could type is a bound a measurement or the owner stands behind,
and a record refused for outgrowing a typed bound would withhold every absence it qualifies.
The new reader therefore stops at the file's own end,
which is what the record's old plain read did,
and it refuses a link,
a pipe,
a folder and a device before reading anything.

### The sweep runs inside the write of a record, not once per pass

`save_staged` sweeps the state directory before it stages its own record,
so a command that writes a record but is not `lean run` (the `lean records` sweep of run records writes the access record) sweeps too.
The cost is one listing of the state directory per record written,
which is at most four per pass,
and nothing measurable was found in it.
The alternative,
one sweep in `run_lean`,
would have left every other command's leftovers alone.

### The sweep says nothing when it removes a file

A line would be printed on the pass that removed a leftover and never again,
which tells a person about a state that is already gone.
What the removal does,
and what it leaves,
is in the README and in the function's own doc.
A staging file that could not be removed is left and not reported,
because the state directory that denies a removal is the one where the record's own write fails and says so.

### The kind a read failure belongs to, and what happens to a failure nobody named

The kernel's own numbers are matched for the failures a mode or a name refuses (`EACCES`,
`EPERM`,
`EISDIR`,
`ELOOP`,
`ENOTDIR`),
and every other failure is the kind a later pass need not meet.
The direction is deliberate:
a failure this round did not name is answered with the line that asks nothing of a person,
so a person is never told to remove a good record for a fault the round did not foresee,
and the cost is that an unnamed permanent failure keeps every age unweighed and says the same line on every pass.

### The clock's reading moved to a module of its own

`src/lean_clock.rs` was at its 300 code lines,
so `ClockReading`,
`read_record`,
the two kinds and the two lines live in `src/lean_clock_record_reading.rs`,
and `lean_clock` re-exports the two names its callers use,
so no caller's path changed.

### A guard for the unconstructed variant

The variant was removed,
and a guard reads the enum's own declaration and fails on any variant no shipped line constructs,
so the state the finding names cannot come back quietly.
The alternative was to leave no guard and rely on a reader noticing again,
which is how this finding came to exist.

## 11. What this round did not run, and what it left

- No guest and no container:
  nothing in this task needs one,
  and the crate's own suite runs its scopes on this host,
  as the package's test task requires.
  No `mvm`,
  no `virsh`,
  no provider call of any kind,
  and no machine rented.
- No release published,
  no workflow dispatched,
  nothing written under `doc/decision/`.
- No command that needed `sudo`,
  no clock set or stepped,
  and no service or timer of the cleanup started,
  stopped or enabled.
- `cargo-shadow lean run` never ran against this account's own build folders:
  the three binary runs had a `HOME`,
  a `CARGO_HOME`,
  a `RUSTUP_HOME` and an `XDG_STATE_HOME` of the fixture's own,
  a checkout of the fixture's own,
  a stand-in `systemctl` and a stand-in `systemd-run` first on `PATH`,
  no session bus in the environment,
  and `--only records` or `lean records` as the command.
  The account's own state directory was neither read nor written by this round.
- The environment was never printed,
  no `/proc/<pid>/environ` was read,
  no credential file and no Git configuration listing was read.
- Every deletion path this round wrote into a command was written literally,
  and the demonstrations moved a state aside by renaming it rather than by removing it.
- What is left running:
nothing.
`ps` names no `cargo-shadow` and no `nextest` process,
and no process whose working directory is this worktree but the Pi session that is writing this.
`systemctl --user list-units 'run-p*'` names no scope of this round.
Three scopes of this round ended in a signal or in their runtime limit:
two were ended by the tool call at status 143,
and one held a control that hung for thirty minutes.
All three were inactive,
and this round cleared their failed records with `reset-failed` on its own three units.
The other `run-p*` units that listing shows belong to other rounds' worktrees,
and this round touched none of them.
No container and no guest of this round exists.

## 12. The issue's "Done means", sentence by sentence

What the issue asks for,
and where each part of it holds on this branch.

- Each of the four is shown first,
  with a control or with a run of a binary built from the branch.
  Held in step 1:
  six controls red on `7d88ba79b5` before any mend,
  and the binary's own runs kept in `keep/`.
- A staging file a failed write made is not left behind.
  Held by `a_write_that_failed_leaves_no_staging_file_behind`,
  which is red on the base and green on this tree,
  and by the removal in `save_staged` for the write's failure and for the rename's.
- What a pass does about the staging files a killed pass left is said,
  and built without removing anything a running pass of another copy is writing.
  Said in the README and in `remove_the_staging_files_of_processes_that_are_gone`'s own doc;
  built in that function,
  which removes a file only when the kernel has no process by the number in its name,
  and which names the one window it cannot close and why that window reaches no file a writer is writing.
  Held by the two sweep controls,
  one of which makes the state with a real process killed by `SIGKILL` after it staged a record,
  and by the binary run in step 1.
- The record of mount points refuses a link as the other records do.
  Held by `a_link_at_the_records_name_is_refused_and_the_record_is_not_written_over`,
  for a link to a file and for a link that names nothing,
  and shown by the binary run in step 1.
- A mount point whose path holds a line feed either comes back whole from the reader,
  or is left out of the record with a line that says so,
  in a shape `0.1.5-alpha.29` still reads.
  It is left out,
  which `a_mount_point_whose_path_holds_a_line_feed_is_left_out_of_the_record_and_said` holds,
  and that control also runs the frozen parser of that release over the text the writer wrote,
  and gets the one folder the record holds and nothing for the one it leaves out.
- The unconstructed error is either constructed where the source says it belongs,
  or removed with its message.
  It is removed,
  because the source's one place for a refused deadline runs the command in a weaker containment instead,
  which `every_variant_of_the_runs_error_is_constructed_by_the_crates_own_code` holds:
  red on the base with that variant's name,
  and green on this tree.
- The unreadable-record line tells a person to remove the file only for a record that no later pass reads,
  and says something true for an error that can pass.
  Held by `a_record_no_later_pass_reads_is_told_to_be_removed`,
  by `a_read_that_failed_for_a_reason_that_passes_says_a_later_pass_reads_it_again`,
  and by `the_two_lines_name_the_file_and_ask_for_what_each_kind_allows`,
  which asserts that the second line never says `remove that file`.
  Both kinds withhold every age.
- The waiting on the round that changes the same files is over:
  that round merged as `c0ab766312` before this one started,
  and what that round wrote is kept.
  The clock record's parser and the access record's parser are untouched,
  and the mount record's mark,
  its reader and its writer,
  are built on rather than replaced.
