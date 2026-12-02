# The note a pass prints for a record of mount points it cannot read

What it said,
why it was false of five kinds of state,
and what it says now,
written 2026-12-01 for issue 6866 on branch
`fix/cargo-shadow-cli-issue-6866-the-note-for-a-record-of-mount-points-that-cannot-be-read-says-what-a-person-can-do-about-that-kind-of-refusal`.

## What the note is

A pass reads three files and prints one line for each reading it could not make
(`MountTable::reading_notes`,
`src/lean_mounts.rs`):
`mount table` for `/proc/self/mountinfo`,
`mount register` for `/etc/fstab`,
and `mount record` for `lean-mount-points` in the state directory.
Each line is the reason the reading answered,
then what the pass did without it.

Until this round every one of the three ended with the same clause:
"run the pass again where that file can be read".
For the two machine files that clause is the whole repair,
because this tool reads them and never writes them.
For the record it was false of everything the reader refuses before reading.

## Every kind that reaches the note, and whether the old clause held

The reader of the record is `crate::lean_text::read_unlinked_regular_file`
(`src/lean_text.rs`),
which refuses a link at the name (the open is `O_NOFOLLOW`),
refuses every entry that is not a regular file,
and whose `read_to_string` refuses bytes that are not UTF-8.
`read_apart` (`src/lean_mounts/remembered_mount_points.rs`) turns each of those answers into the reason the note carries.

- A link at the name.
  Built from the open's `ELOOP`.
  The old clause was **false**:
  a person can read the file the link leads to,
  and the pass refuses the link for what it is.
  This is the state the issue filed.
- A folder,
  a pipe,
  a device or a socket at the name.
  Built from the reader's own refusal of an entry that is not a regular file.
  The old clause was **false**:
  nothing at the name is the record,
  and no later pass reads it while it stands.
- A regular file whose bytes are not UTF-8.
  Built from the read's `InvalidData`.
  The old clause was **false**:
  the file is read,
  and refused for what it holds.
- A regular file this user may not read.
  Built from `EACCES` or `EPERM`.
  The old clause named **nothing a person can do**:
  the record is this account's own inside this account's state directory,
  so "where that file can be read" is a place that does not exist for it,
  and the repair is a mode or a removal.
- A text a write cut short.
  Built by `why_not_whole`,
  which already names the repair.
  The old clause was **false**:
  no pass writes the file,
  so the clause contradicted the repair the same line gave.
- A read that failed for a moment:
  no descriptor left,
  no memory,
  an input error.
  Built from the error the open or the read answered.
  The old clause was **true**,
  and it is the only kind of the record's where running the pass again is the whole repair.
- Nothing at the name is not a refusal:
  it is a first pass,
  and it never reaches the note.
- A text that ends with a line feed and carries no mark is read as a whole record while
  `a_record_that_carries_no_mark_is_read_as_whole` answers `true`,
  which this version answers,
  so it never reaches the note either.

The mount table's kinds are a name nothing is at,
a mode that refuses the read,
something other than a file at the path,
and a failure of the moment,
and the register's are the same on a machine with no `/etc/fstab`.
The old clause held for each of them:
these are the machine's files,
so a pass that can read one of them is the repair,
and a failure of the moment is read again by the next pass that can.

## What the note says now

The reason the record's note carries is the reader's answer together with what a person can do about that answer,
and the note adds no clause of its own.
The entry at the name is asked of the kernel without following it,
so each sentence turns on the entry's kind rather than on the number the open answered,
and the sentence for a regular file turns on the read's own answer.

- A link:
  "`… is a symbolic link, and this tool reads its record from a regular file at that name and never through a link (the file the link leads to may be one you can read: if it holds a record this tool wrote, copy its text into a file at the name and take the link away; if it holds no record this tool wrote, take the link away, and a pass with no record there writes a new one from the mount table it reads)`"
- A folder:
  "`… is a folder, and this tool reads its record from a regular file at that name (if the folder is not the record this tool wrote, move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)`"
- A pipe,
  a device or a socket:
  "`… is not a regular file but a pipe, a device or a socket, and this tool reads its record from a regular file at that name (if what is at the name is not the record this tool wrote, move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)`"
- A mode this user may not read:
  "`… is a regular file this user may not read (make it readable by you if it is the record this tool wrote, or move it away, and a pass with no record there writes a new one from the mount table it reads)`"
- Bytes that are not text:
  "`… holds bytes that are not text, and every record this tool writes is text (move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)`"
- A failure of the moment:
  "`… could not be read (…), which is a failure of the read and not of the file (the next pass reads that file again, and this pass leaves it exactly as it was)`"
- An entry the kernel would not answer about:
  "`… could not be read (…), and what is at that name could not be looked at either (look at the file and at the folders that lead to it: a record is a regular file of text at that name, and a pass with nothing there writes a new one from the mount table it reads)`"
- A text a write cut short keeps the repair it named before.

The line a person reads is that reason and the cost of the pass going on without the record.
For a link the binary printed this,
in the state directory of the control's own fixture
(`the_note_of_a_record_that_is_a_link_names_the_remedy_and_the_pass_after_it`):

```text
mount record: /home/user/.cargo/build/18/39fdcac4151afa/tmp/.tmppw8JOs/state/cargo-shadow/lean-mount-points is a symbolic link, and this tool reads its record from a regular file at that name and never through a link (the file the link leads to may be one you can read: if it holds a record this tool wrote, copy its text into a file at the name and take the link away; if it holds no record this tool wrote, take the link away, and a pass with no record there writes a new one from the mount table it reads), so no folder is read as one a file system was mounted at, and nothing is removed or retired on an absence this pass could not qualify
```

The mount table's and the register's lines keep their clause,
and `MountTable::reading_notes` states why in one comment:
one clause is true of every failure those two files answer,
because this tool reads them and never writes them.

## The control

`src/lean_mounts/remembered_mount_points_tests.rs` holds the reader's kinds,
building each state with a real system call under the crate's scratch folder,
and composing the note the way a pass composes it:

- `a_link_a_folder_and_a_pipe_each_say_what_a_person_can_do_about_it`
- `a_mode_a_text_that_is_not_text_and_a_moment_each_say_what_a_person_can_do_about_it`

`tests/lean.rs` holds the link end to end,
through the binary,
and the remedy the line names carried out afterwards:

- `the_note_of_a_record_that_is_a_link_names_the_remedy_and_the_pass_after_it`

and the control that already pinned the note,
now at the mode's sentence,
asserts the same way:

- `a_pass_keeps_the_mount_points_it_reads_and_prints_the_note_of_a_record_it_could_not_read`

The controls were committed before the mend (`c2273c7d4f`) and ran red on that commit:
4 tests run,
0 passed,
4 failed.
They are green on the mend's commit (`010e3d6038`):
4 tests run,
4 passed,
and every other test of the crate passes on the tree that carries this record after the merge of `origin/main`
(1438 tests run,
1438 passed,
29 skipped).
A socket is not part of the first control:
it cannot be bound at a name as long as the record's path here
(`path must be shorter than SUN_LEN`),
and a device node needs privilege,
so the sentence that names a pipe,
a device and a socket is held by the pipe.

## The README's words

The README's page on the record (`README.md`,
the third record) now says that the one line about a record that cannot be
read says what a person can do about the state the pass met
(lines 3438 to 3455 of that page on this branch,
after the merge of `origin/main`),
and lists the states with their repairs:
a link whose text is copied into a file at the record's name,
a folder,
a pipe,
a device,
a socket or a file whose bytes are not text to move away or remove,
a mode to make readable or to move away,
a failure of the moment that the next pass reads again,
and a text a write cut short,
whose repair the line has always named.

## What this round did not change, and why

- The mount table's and the register's line.
  Both keep "run the pass again where that file can be read",
  which holds for every failure they answer,
  because this tool reads those two files and never writes them.
  A machine whose `/etc/fstab` is a folder or a link that loops is the one state where no pass reads the file until
  someone repairs the machine,
  and no clause of this tool's makes that read possible.
- The absence line that a mount record's refusal reaches
  (`src/lean_mounts/absence.rs`,
  the remedy
  `the next pass reads the record again, and nothing is removed or retired on an absence this pass could not qualify`).
  It is false of the same five kinds:
  for a link,
  no later pass reads the record.
  That file is one of the mount question's other files,
  which rounds run on today,
  so this round names it and does not change it (issue 6872).
- The reader itself (`src/lean_text.rs`).
  A link,
  a pipe,
  a folder and a device were already refused there,
  and the kind each refusal answers is read from the kernel in the record's own module.

## What was not verified

- The mount table's and the register's line,
  through a real failure.
  No control can make `/proc/self/mountinfo` or `/etc/fstab` unreadable for the running pass,
  so their clause is held by reading the code that adds it and by the control that composes the line from a reason.
- A device node at the record's name,
  which needs privilege to make,
  and a socket,
  which cannot be bound at a name as long as this path.
  Both are the reader's one refusal of an entry that is not a regular file,
  and the pipe holds that sentence.
- The `ENOTDIR` kind,
  a folder on the way that is a file.
  The sentence for an entry the kernel would not answer about is written for it,
  and no control makes that path here.
