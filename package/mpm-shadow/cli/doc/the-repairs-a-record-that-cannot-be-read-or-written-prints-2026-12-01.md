# The repairs printed when the record of locks cannot be read or written

Unapproved and non-final.
The owner declares completion.
What this round changed,
what it measured,
what it left open and what it did not run are in this file.

The round's task:
every repair the tool prints for this state can be carried out in this state,
and the README says what `install --global` does then.
The decision stands:
a record that cannot be written is one sentence and status 1.
The finding this round started from is `M3` of `doc/second-pass-read-of-0.2.7-alpha.32-of-2026-12-01.md`.

## What the three verbs do in each state

Every sentence and status below is from a run of the release build of this worktree's `mpm-shadow`
(`--version` answered `mpm-shadow 0.2.7-alpha.32`),
in a throwaway account with `HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME` and `CARGO_HOME` pinned inside it,
`PATH=/usr/bin:/bin`,
and `DBUS_SESSION_BUS_ADDRESS` unset.
The account holds a machine-wide plan and lock of one pinned tool,
a finished copy no lock names (in the shape a Go install leaves),
and the record line `install --global --lockfile-only` wrote when it published that lock.
`<account>` stands for that folder and `<record>` for `<account>/data/monochromatic-dev/mpm-shadow/read-locks`;
the paths a run printed are the real ones.

- `install --global` with a record this account may not read:
  status 1,
  and the whole output is one sentence.
  **The lock step is where the run stops,
  so no tool is installed by that run.**
  With the plan one row ahead of the lock the lock is written first,
  and the lock then names the new row while the toolchain root holds no exposure folder and the run printed no
  `toolchain install:` line.
- `update --global` in the same state:
  status 1,
  the same sentence,
  and nothing about the tools.
- `prune --global --toolchain` in the same state:
  status 0.
  The sentence is a notice,
  and the run goes on to delete the copy no lock names.
- `prune --global --managers` in the same state:
  status 0,
  the sentence as a notice,
  nothing else.
- A record of another shape (a first line that is not this tool's header) is the same state in all three verbs,
  with `a text another program wrote` at the place the kernel's words stand.
- A record whose folder this account may not write into,
  with one line still to write:
  `install --global` and `update --global` end 1 with the sentence that names the temporary file
  (`cannot write …/.read-locks.<pid>.tmp: Permission denied (os error 13)`);
  `prune --global --toolchain` ends 0 with the same sentence as a notice.
- A record whose folder cannot be made:
  the same,
  with `cannot create <account>/data/monochromatic-dev/mpm-shadow for the record … (Permission denied (os error 13))`.
- With the record readable and writable the same runs install,
  update and delete as they always do,
  so the record is the only difference between the arms.

## What changed

One sentence shape,
in every place the record's own failure is printed:
what is wrong with the record,
with its path and the operating system's own words,
then what a person does about it by hand,
and only then the command to run again.

- `src/toolchain/worktrees/the_locks_this_tool_has_read.rs`:
  the three sentences `record` answers with
  (the record cannot be read,
  its folder cannot be made,
  it cannot be written).
  The unreadable arm now says the file has to be this tool's record,
  or may be deleted by an account that never read
  or wrote a lock,
  and names the command;
  the other two say what to check and then name the command.
- `src/toolchain/worktrees/the_records_a_machine_wide_run_leaves.rs`:
  the sentence for a machine-wide lock this run could not read,
  and the three recorders take the command that run was.
- `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there.rs`:
  the keep line whose record cannot be read,
  and two mends for the commands that could not be carried out:
  the empty-folder line and the mounted-above line now name the machine-wide plan a person writes before
  `mpm-shadow install --global`,
  because that command refuses a folder that holds no plan
  (measured:
  exit 2,
  `the toolchain plan … does not exist`).
- `src/toolchain/the_command_a_remedy_prints.rs`:
  one builder for that last step,
  `the_steps_after_the_record_is_mended(command)`.
  Every verb that reaches the record writes the machine-wide lock's line when its own step runs,
  so the command a person needs is the command they were running,
  and each caller passes its own:
  `install` and `update` and `lock` through their lock step,
  the two prunes where they record the lock they read.
  A caller that is not a verb of this tool passes an empty text and keeps the older words `then run the command again`.
- `README.md`:
  the passage on the record now says what each verb does in this state
  (status 1 and no install,
  or status 0 and a notice),
  how the sentence is ordered,
  the three kinds of record failure a person can tell apart by it,
  and that the empty-folder keep line names the plan before the command.

What did not change:
the status,
the decision that the record is part of the lock step,
when a line is written,
and the text of the record file itself.

## The controls

Each control was run red on the sources before the mend and green after it.

- `tests/printed_remedy/the_record_repairs_run_as_printed_where_they_are_pasted.rs`,
  first control:
  a disposable home whose record is `chmod 000`,
  `mpm-shadow install --global --lockfile-only` read for its sentence,
  the sentence asserted to carry the record's path and `Permission denied (os error 13)`,
  the mend asserted to stand before the command it names,
  the command read out of the sentence and **run**:
  it stops at the same record before the mend,
  and after `chmod 600` it ends 0,
  prints `toolchain install:`,
  and the record then names the lock.
- The second control:
  a checkout whose machine-wide folder is empty and whose record names no lock there,
  `mpm-shadow prune --toolchain` read for the keep line,
  `mpm-shadow install --global` run as printed and shown to stop with `does not exist`,
  the plan written by hand as the sentence says,
  and the same command then ending 0 and writing the lock.
- `src/toolchain/worktrees/the_locks_this_tool_has_read_tests.rs`:
  the three sentences `record` answers with are read,
  each asserted to name its file and then the command
  (`every_sentence_about_the_record_names_the_locks_a_run_read_or_wrote`).
- `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there_tests.rs`:
  the record-unreadable keep line,
  the empty-folder line and the mounted-above line,
  each asserted to name its mend before the command it prints;
  and the sentence for a lock this run could not read.
- `src/toolchain/the_command_a_remedy_prints_tests.rs`:
  the two arms of the last step,
  a caller with no command line and one that passes `mpm-shadow install -g`.

## What was not verified, and why

- The mounted-above arm of the keep line:
  it needs a mount above the machine-wide folder,
  and this run may not mount anything.
  Its mend is the same words as the empty-folder arm and the same command that needs the plan,
  so it takes the same mend,
  and no run of it was made.
- `prune --global --managers` was run in the record states but with no manager install to judge,
  so its notice is measured and its deletion is not.
- A record whose disk is full was not produced;
  the sentence's own words for it come from the write's error,
  which was measured as `Permission denied` instead.
- The `--lockfile-only` flag's absence from the printed command's plain form:
  the sentence prints the run's command without the optional flags it carried,
  so a person who ran `install --global --lockfile-only` reads `mpm-shadow install -g` and runs it again,
  which does the lock step and the installs.
  That second run is what the first control's green arm measured.
- Whether a sentence printed under a name with a backtick in it could be pasted:
  not measured,
  and not mended.
