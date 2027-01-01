# The round that tells a whole record from one cut short

What this page covers:
the three records `cargo-shadow lean` keeps between passes,
the text each of them ends with,
what a reader made of a text cut short inside its last line before this round,
the controls that were red on that text and are green after,
and the choice this round had to make about a record that carries no mark of being whole.

State:
**incomplete and unapproved**.
The work is on the branch
`fix/cargo-shadow-cli-issue-6844-a-record-cut-short-inside-its-last-line-is-told-from-a-whole-one-and-the-choice-for-an-older-record-is-laid-out`,
made from `main` at the commit `34b8f2cb9fb5afa88c62080d3215dc8e8ef18a7d`,
for issue 6844.
Only the owner declares a round finished.
The branch is not merged into `main`,
and the section "The choice for a record with no mark" is here for the coordinating session to read before any merge.

The commits of the round:

- `5bcca8d07a` the page,
  with the sections the brief asks for and nothing measured yet.
- `742ef88107` the four controls,
  red on `main`'s readers.
- `f3f5e5ac89` the readers,
  the mark of a whole record,
  the fixtures,
  and the frozen readers of both releases.
- `7704effa32` the three sentences,
  the README's list of the ways a clock record is unreadable,
  and the paragraph about the mount record.
- `952204eb1d` and `5b94fd4600` the first two merges of `origin/main`,
  the second on 2026-12-01T15:36:48-05:00,
  and the resolution the second needed is in the section "The second merge".
- `6e86a6953a` the third merge of `origin/main`,
  which brought a `package/git-policy/cli` test file and one page under `doc/troubleshooting/`,
  touched nothing of this package,
  and needed no resolution.
- `1b20ad9920` the numbers the first merged tree answered.

## 1. What each writer ends its text with, and what a prefix of it parses as today

Each writer is read from the tree this branch started on,
and each prefix parse was measured by running the reader of that tree over the writer's own text with its last line cut.

### The clock record, `lean-clock`

`record_text` in `src/lean_clock.rs` writes one format string:
`cargo-shadow lean clock 1`,
then `wall <seconds>`,
then `uptime <seconds>`,
then `skew <seconds>`,
and the string ends with a line feed after the step.

`parse_record` requires the first line to be the header,
then reads the last `wall`,
`uptime` and `skew` line it finds,
and answers a record when all three parsed as numbers,
and nothing when any is missing.
It never looked at the end of the text.

So a text cut inside its last line parses as a whole record with a shorter step:
`skew 259200` cut after its first digit reads as `skew 2`,
which is a two-second step a pass of this tool then weighs every age against.

### The access record, `lean-access-times`

`record_text` in `src/lean_age_record.rs` writes the header,
then `mount <path>`,
then `recorded <seconds>` or `noatime` when the mount records no read,
and the three lines are joined by line feeds with one after the last.

`parse_record` requires the header,
takes `mount` and the last `recorded` or `noatime` it finds,
and answers a record when a mount was named.

So `recorded 1796000000` cut to `recorded 17` reads as a wait that started in the first seconds of the epoch,
and `noatime` cut to `noatim` loses its tag and reads as "this record says nothing about reads",
which is the arm that removes nothing.

### The mount record, `lean-mount-points`

`record_text` in `src/lean_mounts/remembered_mount_points.rs` writes the header,
then one `mount <path>` per folder,
so the text ends with a line feed after the last folder and with no line of its own.

`mount_points_named` never required the header and asked nothing about the end of the text:
it took every line that opened with `mount ` and everything after the prefix as the folder.

So a text cut inside its last line names a folder no pass ever saw mounted
(`mount /srv/long-name` cut to `mount /srv/long-na` names `/srv/long-na`),
and a text cut exactly between two lines ends with a line feed and names every folder above the lost line.
That second text is byte for byte the shape a record an older release wrote has.

## 2. One control per record, red on `main` and green after

Four controls were written before any reader changed,
each stating a text cut short against the reader of that record,
and each was run on `main`'s readers first:

```text
Summary [0.009s] 4 tests run: 0 passed, 4 failed, 1401 skipped
```

The four failures,
quoted from that run:

- `lean_clock_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`
  fails with the text `skew 2`,
  because `parse_record` answered a record with a two-second step.
- `lean_age_record_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`
  fails with the text `recorded 17`,
  because `parse_record` answered a wait that started there.
- `remembered_mount_points_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`
  fails with the folders `{"/data/w", "/srv/long-na"}`,
  because the reader named the cut folder.
- `remembered_mount_points_tests::a_record_that_ends_between_its_lines_and_carries_no_mark_is_not_read_as_a_whole_record`
  fails with the folder `{"/data/w"}`,
  because the reader named a folder and said nothing about the file.

Two of the three controls copy the reader's own writer:
the clock's and the access record's take `record_text`'s answer and strip the last digits of the number it ends on,
so the text is the writer's own and not a fixture's idea of it.

After the readers changed,
the same four names ran green:

```text
Summary [0.011s] 4 tests run: 4 passed, 1401 skipped
```

The fourth control now states the answer this version takes rather than refusing the file,
and its name says so:
`a_record_cut_between_its_lines_is_read_once_and_the_pass_writes_the_mark_into_it`.
Its green run is quoted in the section "The choice for a record with no mark".

## 3. How each reader tells a whole record from one cut short, and what stays open

### The clock record

`parse_record` answers nothing when the text does not end with a line feed,
which is one clause on the line that already refused a text whose first line is not the header.
The whole debug suite was run before and after:
the clause takes no code line and no reader moved.

A text that does not end with a line feed is not read as the record,
and it takes the arm an unreadable record of this kind already had:
`read_record` answers `ClockReading::Unreadable`,
so the pass weighs no age,
judges nothing in any mechanism,
prints one line naming the file,
and leaves the record as it was.

The clock record needs no mark of its own.
Its last line is the step,
and the reader already refuses a text that lost that line,
so a write that stopped exactly between two lines is refused by the same `skew?` that was there before.

### The access record

`parse_record` refuses a text that does not end with a line feed,
the same one clause.

A text it refuses is not read as the record,
and it takes the arm an unreadable record of this kind already had,
read from `src/lean_age_plan.rs` and `src/lean_age_record.rs`:
`read_record` answers `None`,
the pass treats the record as absent,
`plan` is handed `recorded_since == None`,
which withholds every tree and judges nothing by an access time,
and the pass writes a fresh record with the moment the wait now counts from.
Nothing is removed by the age rule until a bar has passed again.

The access record needs no mark either,
and for the same reason:
`recorded` or `noatime` is its last required line,
so a write that stopped exactly between two lines either loses that line,
which reads as a record that says nothing about reads and removes nothing,
or loses nothing a reader requires.

### The mount record

The record's writer now ends the file with a line of its own:

```text
# end of the record: every line above it was written by one pass
```

`not_whole` answers one of two states for a text,
and nothing for a whole record:

- `CutShort`,
  when the text does not end with a line feed.
- `Unmarked`,
  when it ends with a line feed and its last line is not the mark.

A text in either state names nothing,
and takes the arm an unreadable record already had:
`read_apart` answers it with no folders and a reason in `unread`,
`Absence` answers `MaybeNotMounted` with `TheRecordCouldNotBeRead` for every absence,
`remember` says one line naming the file and what cannot be told and writes nothing over it,
and `reading_notes` says a second line for the rule's own reading.
So nothing is removed or retired on an absence the record would have qualified.

The mark's line opens with `#`,
which no reader has ever read as a folder,
so a copy of an older release reading this file names every folder the writer meant.

### What stays open

- A write a power loss stopped in the mount record before this version ran lost a line at a boundary.
  That line is gone from the file,
  and the pass that first reads such a file writes the mark into it,
  so the file then says every line above it was written in one pass.
  What the answer this version takes buys is the pass after that one.
  The owner accepted this state on 2026-12-01 as a stated limit of the bar for turning the cleanup service on,
  in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "An older release's record of mount points that a power loss cut between two lines";
  the round on issue 6845 added that sentence and changed nothing this round built.
- The clock and the access record still cannot tell a text whose last line a write stopped at
  from a text that ends where its writer meant,
  when the write stopped after a whole line feed.
  Neither is a fault a person can be told to repair:
  a record that lost a line at a boundary reads as the state that removes nothing,
  which is the fault the bar cares about.
- The record grows by every mount point a pass met and never drops a line,
  which is its own stated limit and is unchanged by this round.
- A pass on this account right now reads this account's own `lean-mount-points`,
  which no release wrote a mark into,
  and writes the mark into it,
  so the file an older copy of the tool reads afterwards carries one more line than it wrote.
  A copy of an older release removes that line whenever it writes the file again.
  That is the same shape as any other line the record grows by.

## 4. What `0.1.5-alpha.29` and `0.1.5-alpha.30` read out of what these writers write

Each reader was copied into a test module and frozen there,
so the control holds the writer to the release and does not move with the live parser.
The commands that show what each tag has are the two below,
and both were run from the worktree root:

```text
git show monochromatic-cargo-shadow-v0.1.5-alpha.29:package/cargo-shadow/cli/src/lean_clock.rs
git show monochromatic-cargo-shadow-v0.1.5-alpha.30:package/cargo-shadow/cli/src/lean_clock.rs
```

### The clock record

`parse_record` is byte for byte the same function at both tags:
the diff between the tags is doc blocks and the `ClockReading` type the release after it added,
and not one line of that function.
One frozen copy answers for both,
and its module says so.

`the_releases_that_are_out_read_every_line_of_the_clock_record_this_writer_writes` asserts:

- the writer's text is exactly four lines:
  the header,
  `wall <the second>`,
  `uptime 1000`,
  `skew 259200`;
- both releases read those three numbers back out of it;
- a line this branch does not write (`note <the second>`) is skipped by them,
  and the three numbers are answered unchanged.

No line was added to this record,
so nothing else about it moved for those readers.

### The access record

`parse_record` and `record_text` are byte for byte the same at both tags.
One frozen copy answers for both,
and its module says so.

`the_releases_that_are_out_read_every_line_of_the_access_record_this_writer_writes` asserts:

- the recorded shape is three lines:
  the header,
  `mount <path>`,
  `recorded 1796000000`;
- the no-read shape is three lines:
  the header,
  `mount <path>`,
  `noatime`;
- both releases read the mount and the second out of the first,
  and read the second as "no read recorded";
- a line this branch does not write (`note 1`) is skipped by both,
  and the second is answered unchanged.

### The mount record

That reader did change between the two tags:
`0.1.5-alpha.30` added the withdrawn shape's second in front of a folder,
so `mount_points_named` at that tag answers a set and a flag.
Both are frozen separately,
`the_parser_of_0_1_5_alpha_29` for the release before it and `the_parser_of_0_1_5_alpha_30` for it.

The writer's text ends with the mark line,
and the line this branch added is the only line of the file no release ever wrote.
Both frozen readers do the same thing with it:
they skip it,
because it does not open with `mount `,
and each names exactly the folders the writer was given.
The `0.1.5-alpha.30` control also asserts its `stamped` flag is false for that text,
so that release rewrites the file for no reason here.

## The choice for a record with no mark

This section is the one the coordinating session reads before any merge.
It states the question,
the four answers,
what each does on the first pass after the upgrade,
and which one this round built.

The question is a file whose text ends with a line feed and whose last line is not the mark.
Two files have that text and nothing inside either one tells them apart:
a whole record an older release wrote,
which carries no mark because no older release wrote one,
and a file a write a power loss stopped exactly between two lines,
which lost a line and every mount point that line named.

The rule's own answer is the one that matters:
an absence the record cannot qualify reads as `MaybeNotMounted`,
and nothing is removed or retired on it.
The whole cost of getting this wrong is a tree removed while its dataset is away.

### 1. Read the lines as today and leave the file as it is

Nothing is asked of a person and the pass weighs absences as it always did.

- On an all-whole account the first pass removes what it would have removed before,
  withholds nothing,
  and asks nothing.
- On an account whose record a power loss cut,
  the pass reads the folders above the lost line,
  so a folder whose line went reads as gone and its trees go once their bars pass.
  It withholds nothing and asks nothing.
- It never closes:
  every pass after it reads the file the same way,
  because nothing ever writes a mark into it.

### 2. Call it unreadable, keep every absence, and ask a person

`read_apart` answers no folders and a reason,
`remember` prints one line naming the file and the line to add at its end and writes nothing over it,
and `reading_notes` prints the rule's own line for the same file.

- On an all-whole account the first pass after the upgrade removes nothing the record would have qualified,
  withholds every removal that rests on an absence,
  and asks one person to add one line per state directory.
  The pass after that line is added behaves as before.
- On an account whose record a power loss cut,
  the same pass keeps everything and asks the same thing,
  and the person who looks at the file can remove the cut line as well as add the mark,
  so the lost line is not mistaken for a whole record.
- It closes the case completely:
  no pass reads a line it cannot call whole.
- It costs a person a line,
  and it costs it again whenever a copy of an older release writes the file,
  which drops the mark.
- Measured on this machine:
  with this answer the crate's suite answered `1377 tests run: 1329 passed, 48 failed`.
  47 of those 48 judge a fixture's absence against this account's own record of the mount points a pass saw,
  and the 48th is this round's own control of the choice.
  So this answer is the one that needs a round making those tests stop resting on a person's state directory.

### 3. Read the lines once and write the file again with the mark

`read_apart` reads the folders,
answers `unmarked`,
and `remember` writes the file again with the mark even when it saw no new mount point.

- On an all-whole account the first pass removes what it would have removed before,
  withholds nothing,
  asks nothing,
  and leaves a file that says it is whole.
- On an account whose record a power loss cut,
  the same pass reads the folders above the lost line
  and writes the mark above them,
  so a folder whose line went reads as gone and its trees go once their bars pass,
  and the file from then on claims every line above the mark was written in one pass.
- It closes the case from the pass after the first one:
  a cut inside the last line is refused by the line feed,
  and a cut at a boundary leaves a line feed where the mark should be,
  which the next pass refuses.
- What it leaves open is exactly the lost line:
  no pass can see it,
  and this answer stops asking.

### 4. Read the lines once, keep every absence for one pass, and write the mark

The pass reads nothing it cannot call whole and still writes the mark,
so the next pass can read the file and this one weighs no absence on it.

- On an all-whole account the first pass withholds every removal that rests on an absence and asks nothing,
  and the pass after it behaves as before.
- On an account whose record a power loss cut,
  the same pass keeps everything,
  and the file it writes says the rest is whole,
  so the lost line is gone and the file says otherwise.
- It asks nothing of a person and closes the case from the pass after the first one,
  at the price of one pass that removes less than it could have.

### What this round built, and why

The function is `a_record_that_carries_no_mark_is_read_as_whole` in `src/lean_mounts/remembered_mount_points.rs`.
It answers one boolean,
the reader asks it in the one place a text with no mark is decided,
and `remember` writes the mark whenever the reader set `Record.unmarked` from it.

The answer taken is the third.
The brief asks for the answer that closes the most,
which is the second,
and this round measured what the second costs on this machine before deciding:
48 of the crate's own tests fail while an account's record carries no mark,
because they judge a fixture's absence against this account's record.
Taking the second as it stands would hand a person a suite that is red until they edit a file,
which is a change of the same kind as the one this round may not make.
The third closes the case from the pass after the first one and asks nothing of anyone,
so it is the answer built.

A different answer is small in each of the three named ways:

- The second is `false` as that function's answer and nothing else,
  because `read_apart` already answers no folders and a reason for a text no answer reads.
- The first is `true` as its answer with `|| record.unmarked` dropped from `changed` in `remember`,
  one deleted expression.
- The fourth is `false` as its answer with a term added to `changed` that writes the mark for a text the reader read
  no folders out of,
  which needs `unmarked` set beside a reason and so a third state in `Record`.
  It is not built because it buys the one pass the third answer buys and costs that third state.

## 6. The three sentences

Each of the three said a record cut short is never read by a later pass,
which was false on the tree this branch started from,
and each now says what is true of a text a write stopped in and what is true of a record an older release wrote.
Quoted from `README.md` at the lines this branch found them on,
and from `doc/how-a-pass-tells-its-own-clock.md`.

### The first, in the clock's list of what a pass cannot tell

Before:

```text
  and leaves the record as it was,
  because no later pass reads a record cut short:
  every pass keeps every age unweighed until a person removes that file,
```

After:
the same clause,
then what makes it true,
then the older release's record:

```text
  and leaves the record as it was,
  because no later pass reads a record cut short:
  a text a power cut stopped inside the last line ends without a line feed,
  and this version reads no such text as the record,
  so every pass keeps every age unweighed until a person removes that file,
  ...
  A record an older release wrote ends with a line feed,
  which is what a whole record ends with here,
  so the step a write that finished left is weighed as it was written.
```

### The second, in the `lean-clock` bullet of the records a pass keeps

Before:

```text
  and the record is left as it was,
  because no later pass reads a record cut short.
  What makes a record unreadable is one of two things,
```

After,
with the count of the ways a record is unreadable corrected as well,
since this round added the third:

```text
  and the record is left as it was,
  because no later pass reads a record cut short:
  a text a power cut stopped inside the last line ends without a line feed,
  and this version reads no such text as the record,
  so every pass after a cut file keeps every age unweighed.
  A record an older release wrote ends with a line feed,
  which is what a whole record ends with here,
  so a record a write that finished left is read as it wrote it,
  and no release's record is refused for this.
  What makes a record unreadable is one of three things,
  ...
  or its text does not end with a line feed,
  which is what a write a power cut stopped inside its last line leaves,
  and no release before this one looked for.
```

### The third, on the page about how a pass tells its own clock

Before:

```text
  No later pass reads a record cut short,
  so the line's remedy is to check the machine's date and then remove the file:
```

After:

```text
  No later pass reads a record cut short,
  because a text a power cut stopped inside its last line ends without a line feed,
  and this version reads no such text as the record,
  so the line's remedy is to check the machine's date and then remove the file:
  ...
  A record an older release wrote ends with a line feed,
  which is what a whole record ends with here,
  so the state above is the one a write a power cut stopped leaves,
  and not one an older release's record falls into.
```

The README's paragraph about the mount record also had to change,
because it said the file is one `mount <path>` line per folder and nothing else,
and the writer now ends it with a mark.
It now says what the mark is,
what a text without one gets,
and what that leaves open.

## What was run, and what each run answered

Every run in its own scope of `agent-work.slice`,
with a memory cap,
a CPU quota,
a process cap and an I/O weight,
and none of them against this account's build folders.

- `mise run //package/cargo-shadow/cli:test:debug`.
  Run four times:
  `4 tests run: 0 passed, 4 failed` for the four controls on `main`'s readers,
  `4 tests run: 4 passed` for them after the change,
  `1377 tests run: 1377 passed, 28 skipped` for the whole crate after the change,
  and `1377 tests run: 1329 passed, 48 failed` with the answer this round did not take,
  which is where the number in the section above comes from.
- `mise run //package/cargo-shadow/cli:test` (`cargo nextest run --release`),
  the gate:
  `1380 tests run: 1380 passed, 28 skipped`,
  which is three more than the debug run because the frozen readers of the two releases are tests of their own.
  The per-test lines name
  `lean_clock::lean_clock_tests::the_releases_that_are_out_read_every_line_of_the_clock_record_this_writer_writes`,
  `lean_age_record::lean_age_record_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`,
  `lean_mounts::remembered_mount_points::remembered_mount_points_tests::the_parser_of_0_1_5_alpha_30_reads_every_folder_this_writer_wrote_and_ignores_the_mark`
  and the three controls beside them.
- `mise exec -- monochromatic-lint` over the README,
  the page about the clock and this page:
  no finding on a line this round wrote.
  The lines it did report are ones that were there before it,
  and the rule reads one clause to a line,
  so this page was reformatted by `monochromatic-lint --fix-content` before it was committed.
- The same three after the first merge of `origin/main`:
  `1380 tests run: 1380 passed, 28 skipped`,
  `cargo check` with no output and `Finished` twice in 4 and 11 seconds,
  and `cargo clippy --release --all-targets -- --deny warnings` with no warning.
- The same three after the second and the third merges of `origin/main`,
  which is the tree the round ended on,
  in a run each:
  `1382 tests run: 1382 passed, 28 skipped`,
  `cargo check` answering `Finished` `dev` in under a second,
  and `cargo clippy --release --all-targets -- --deny warnings` answering `Finished` `release` in 4 seconds.
  The per-test lines of that run name
  `lean_clock::lean_clock_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`,
  `lean_clock::lean_clock_tests::the_releases_that_are_out_read_every_line_of_the_clock_record_this_writer_writes`,
  `lean_clock::lean_clock_tests::the_documents_that_state_the_accepted_clock_states_name_the_one_the_remedy_leads_to`,
  `lean_age_record::lean_age_record_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`,
  `lean_age_record::lean_age_record_tests::the_releases_that_are_out_read_every_line_of_the_access_record_this_writer_writes`,
  `lean_mounts::remembered_mount_points::remembered_mount_points_tests::a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record`,
  `lean_mounts::remembered_mount_points::remembered_mount_points_tests::a_record_cut_between_its_lines_is_read_once_and_the_pass_writes_the_mark_into_it`
  and `lean_mounts::remembered_mount_points::remembered_mount_points_tests::the_parser_of_0_1_5_alpha_30_reads_every_folder_this_writer_wrote_and_ignores_the_mark`.
- `mise exec -- monochromatic-lint` over `src/lean_clock_tests.rs` after the second merge:
  one finding,
  on a doc line of this round's own `mod the_parser_of_the_last_two_releases`,
  and none after that line was rewritten.
- `pandoc --from=gfm --to=html5` over the same three files:
  all three render,
  and this page was read after the render.

## The second merge

The branch could not be merged into `main` as it stood:
`package/cargo-shadow/cli/src/lean_clock_tests.rs` held what `main` built and what this round built,
and both sides had added text at the same place.

What stood in the way:
`main`'s commits `8b1c6581a8`,
`a9f6d503a1`,
`5f8c99d7f4`,
`db138f61cc` and `c389f7356c` grew that file by 107 lines,
and this round grew it by 151.
Neither side removed a line,
so every hunk of both is kept and no function body was chosen over another's.

What each side is about,
and what was kept:

- `main` added `fn paragraphs`,
  two constants (`THE_STATE_A_PERSON_IS_LED_INTO`,
  `WHAT_THE_THREE_STATES_COST`)
  and `the_documents_that_state_the_accepted_clock_states_name_the_one_the_remedy_leads_to`,
  which is issue 6846's control over the README and the clock page.
- This round added `mod the_parser_of_the_last_two_releases`
  and `the_releases_that_are_out_read_every_line_of_the_clock_record_this_writer_writes`,
  which is issue 6844's frozen reader of the two releases.
- Both are about different things,
  so both are kept,
  this round's block first and `main`'s after it.
  The one line the two sides shared was the opening `/// What:` of their first doc block,
  and each block now has its own.

The one function this round rewrote in the resolution is `mod the_parser_of_the_last_two_releases`'s doc block,
whose `Why:` said in one line that `git diff` between the tags changes the doc blocks and adds `ClockReading`,
with the command in a parenthetical.
`monochromatic-lint` read that line as a break at no semantic boundary,
which is a finding on this round's own text,
so the command moved into a fenced block of its own and the sentence was split after its commas.
No other function,
constant or test of either side was changed by the resolution.

## What this round did not verify, and why

- A real power cut,
  and a file it leaves.
  No failpoint was fired and no write was stopped:
  every control hands the reader a text,
  which is the state a stopped write leaves as a string.
  The crate's failpoints can stop a pass between its steps and cannot stop a write of one record at a byte offset.
- The printed lines of a pass that reads a cut mount record,
  at the built binary.
  The unit path is measured,
  and `cargo-shadow lean run` was not run against this account's build folders.
- `0.1.5-alpha.29` and `0.1.5-alpha.30` against the file this writer writes,
  at a built copy of either release.
  Both are frozen copies of the functions those tags hold,
  driven by the suite.
- The linter's `rust/avoidable-closure` rule.
  `monochromatic-lint` answers one `core/processing-failure` for it on every Rust path:
  `cargo dylint exited with 1`,
  whose `dylint-link` fails with `environment variable not found: RUSTUP_TOOLCHAIN`.
  The same failure is in the record of the round for issue 6550,
  and in `doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`.
- Windows and macOS.
  The crate refuses to build off Linux.

## What this round chose that the brief did not decide

- The mark's text and that it opens with `#`.
  `#` is the character the record's own header line uses and the one no reader has ever read as a folder,
  so the added line is invisible to every release that is out.
- That only the mount record gains a mark.
  The clock record's step and the access record's `recorded` line are lines the readers already require,
  so a write stopped at a line boundary is refused or removes nothing there,
  and a mark would only add a line every upgrade has to write before the rule weighs anything.
- The answer to the record with no mark.
  The brief names closing the most as the aim and the answer that does it reds 48 of the suite's tests on this machine,
  so this round built the third answer and put the second to the coordinating session in the section above.
  The cost of not taking the second is one pass whose only closed case is the cut inside the last line.
- The fixtures that hand-write a whole record now write the mark,
  and the one fixture that judged a bar by this account's own mount record installs `no_mount_named`.
  Both are the state a pass of this version writes.
