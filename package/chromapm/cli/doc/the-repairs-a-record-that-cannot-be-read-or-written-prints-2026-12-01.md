# The repairs printed when the record of locks cannot be read or written

Unapproved and non-final.
The owner declares completion.
What this round changed,
what it measured,
what it chose,
what it left open and what it did not run are in this file.
The round's task:
every repair the tool prints for this state can be carried out in this state,
and the README says what `install --global` does then.
The decision stands:
a record that cannot be written is one sentence and status 1.
The finding this round started from is `M3` of `doc/second-pass-read-of-0.2.7-alpha.32-of-2026-12-01.md`.
This round is a second pass too:
one agent of the coordinating session's own vendor,
never an independent review.

The work rests on `main` at `44ceb5511faf6c532a123b82f485c9446de7c8bd`,
and the branch merged `origin/main` three times,
the last of them `245e8d789e`.
Everything below ran in a worktree of this repository,
in throwaway accounts under this round's scratch folder,
with no `mpm`,
`mpm-shadow` or `mise` verb that installs,
upgrades,
prunes or removes anything on this workstation.

## What the three verbs do in each state

Every sentence and status below is from a run of this worktree's release build of `mpm-shadow`,
whose `--version` answered `mpm-shadow 0.2.7-alpha.32`,
in a throwaway account with `HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME` and `CARGO_HOME` pinned inside it,
`PATH=/usr/bin:/bin`,
and `DBUS_SESSION_BUS_ADDRESS` unset.
The account holds a machine-wide plan and lock of one pinned tool,
a finished copy no lock names in the shape a Go install leaves,
and the record line `install --global --lockfile-only` wrote when it published that lock.
`<account>` stands for that folder.
`<record>` stands for the file,
which is `<account>` with `/data/monochromatic-dev/mpm-shadow/read-locks` under it.

Two builds were run:
the one this branch started from,
and the one this branch leaves.
The behaviour is the same in both,
and only the sentences moved.

- `install --global` with a record this account may not read ends with status 1,
  and the whole output is one sentence.
  The lock step is where the run stops:
  that run installs nothing.
  With the plan one row ahead of the lock the lock is written first.
  That lock then names the new row,
  while the toolchain root holds no exposure folder and the run printed no `toolchain install:` line.
- `update --global` in the same state ends with status 1,
  prints the same sentence,
  and says nothing about the tools.
- `prune --global --toolchain` in the same state ends with status 0,
  prints the sentence as a notice,
  and goes on to delete the copy no lock names.
- `prune --global --managers` in the same state ends with status 0,
  prints the sentence as a notice,
  and says nothing else.
- A record of another shape,
  whose first line is not this tool's header,
  is the same state in all three verbs.
- A record whose folder this account may not write into,
  with one line still to write,
  ends the two writing verbs with status 1.
  The sentence names the temporary file it could not publish:
  `cannot write …/.read-locks.<pid>.tmp: Permission denied (os error 13)`.
  `prune --global --toolchain` ends 0 with that sentence as a notice.
- A record whose folder cannot be made is the same,
  with `cannot create <account>/data/monochromatic-dev/mpm-shadow for the record … (Permission denied (os error 13))`.
- With the record readable and writable the same runs install,
  update and delete as they always did,
  so the record is the only difference between the arms.

## The sentences after this round

An `install --global` whose record cannot be read prints one line,
and the sentence's end is what moved:

> `mpm-shadow: the record of the locks this tool has read or written does not name the machine-wide lock
> <the lock>:
> the record of the locks this tool has read or written could not be read
> (<record>: Permission denied (os error 13)),
> so this run could not record that a lock is at <the lock>,
> and a later
> run that cannot reach that lock will read it as a lock that is not there;
> make <record> readable as this tool's
> record,
> or delete it if this account has never read or written a lock,
> then run `mpm-shadow install -g` again`

The same state read by `update --global` names `mpm-shadow update -g`,
and read by `prune --global --toolchain` as a notice it names `mpm-shadow prune -g --toolchain`.
A checkout's prune names `mpm-shadow prune --toolchain`.
The write arm names the record and the temporary it could not publish,
then says `check that this account may write that file and that the disk holding it has room`,
and then names the command.
The folder arm names the folder it could not make and says the same about the disk.

Before this round the same state printed,
in place of that end,
`make the record readable to keep this from happening again`,
which named no command at all,
or `check that this account may create that folder, then run the command again`,
or `check that this account may write that file and that the disk holding it has room, then run the command again`.
A person reading them had nothing to paste.

The empty-folder keep line,
which a prune prints for a machine-wide folder that holds no plan,
now reads:

> `mount the file system that holds it and run the command again, or write the machine-wide plan at
> <the folder>/toolchain.plan.jsonc and run `mpm-shadow install --global` to write the machine-wide lock there,
> or
> remove that empty folder if nothing will be mounted there`

## The mends

One sentence shape in every place the record's own failure is printed:
what is wrong with the record,
with its path and the operating system's own words,
then what a person does about it by hand,
and only then the command to run again.

- `src/toolchain/worktrees/the_locks_this_tool_has_read.rs` holds the three sentences `record` answers with,
  which are a record that cannot be read,
  a folder that cannot be made,
  and a write that failed.
- `src/toolchain/worktrees/the_records_a_machine_wide_run_leaves.rs` holds the sentence for a machine-wide lock this run could not read.
  Its three recorders take that run's command.
- `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there.rs` holds the keep line whose record cannot be read,
  and the plan a person writes first in the empty-folder and mounted-above mends,
  because `mpm-shadow install --global` refuses a folder that holds no plan.
- `src/toolchain/the_command_a_remedy_prints.rs` holds one builder for that last step,
  `the_steps_after_the_record_is_mended`.
  Every verb that reaches the record writes the machine-wide lock's line when its own step runs,
  so the command a person needs is the command they were running,
  and each caller passes its own:
  `install`,
  `update` and `lock` through their lock step,
  and the two prunes where they record the lock they read.
  A caller that is not a verb of this tool passes an empty text and keeps the older words `then run the command again`,
  so no command nobody ran is printed for a person to paste.
- `README.md` says what each verb does in this state,
  how the sentence is ordered,
  the three kinds of record failure a person can tell apart by it,
  that the printed command is the run's own in its plain form,
  and that the empty-folder keep line names the plan before the command that needs it.

What did not change:
the status,
the decision that the record is part of the lock step,
when a line is written,
and the record file's own text and header.

## Every printed repair that names a command, and whether it worked

The audit read the crate's own control `tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`,
which lists eleven sites,
and every call site of the two builders,
found by `rg 'the_command\(|the_command_in_a_checkout\('` over `src` without `*_tests.rs`.

- The keep line for a machine-wide folder that is empty,
  and the one for a folder hidden by a mount above it,
  named `mpm-shadow install --global` for a folder that holds no plan,
  and that command ends 2 with `the toolchain plan … does not exist` before it writes anything.
  **Neither could be carried out,
  in this state or any other**,
  and both are mended.
- The record's own sentences named no command at all,
  and two of them asked a question rather than naming what to do.
  **They could not be carried out for that reason**,
  and they are mended.
- `toolchain/launcher_current_link.rs`,
  which prints `mpm-shadow install -g` and `mpm install`,
  `toolchain/observe/what_a_rustup_components_row_holds.rs`,
  `toolchain/old_copy_remove.rs`,
  `toolchain/manager_installs/the_sentences.rs`,
  `toolchain/manager_installs/the_record/the_text_of_the_file.rs`,
  `toolchain/old_copy_places.rs` and `toolchain/tool_env.rs` each name an `install`,
  a `list` or an `update`.
  In the record state a machine-wide `install` or `update` ends at the record's own sentence and installs nothing,
  so each of these repairs is **carried out in two steps**:
  the record's sentence is what the named command answers with,
  it says what to mend and then names the same command again,
  and the second run does what the first repair promised.
  Run in a checkout,
  the same commands record nothing and work as they always did.
- `toolchain/agree.rs`,
  `toolchain/sync/the_frozen_policy.rs`,
  `toolchain/sync/preparing_the_lock.rs`,
  `toolchain/update_select.rs`,
  `toolchain/load.rs`,
  `toolchain/segment.rs`,
  `toolchain/binstall_no_archive.rs`,
  `toolchain/install_argument/the_words_a_refusal_says.rs`,
  `toolchain/install_support/the_artifact_row_of_this_host.rs`,
  `toolchain/cargo_installs/the_older_lock_sentence.rs` and `toolchain/old_copies.rs` are the same two steps,
  and each of them ends at the record's sentence while the record is bad.
- `start_failure/cause_and_remedy.rs`,
  which prints `mpm install`,
  belongs to the shim,
  which reads no scope and writes no record,
  so the record state does not touch it.
- `cli.rs`,
  `shadow_notice.rs` and `verb_grammar.rs` print `mpm i -g`,
  `mpm-shadow install --global` and `mpm-shadow update <ids>` as `--help` text,
  which promises nothing about a state.
- `toolchain/manager_installs/the_sentences.rs` also prints `mpm-shadow list`,
  and a read-only verb writes no record,
  so it works in this state as it does in any other.

## The controls, red first

- The first control is `tests/printed_remedy/the_record_repairs_run_as_printed_where_they_are_pasted.rs`.
  It builds a disposable home whose record is `chmod 000` and reads the sentence the real binary prints there,
  which must carry the record's path and `Permission denied (os error 13)`,
  and whose mend must stand before the command it names.
  It then reads the command out of the sentence and **runs** it:
  the command stops at the same record before the mend,
  which is the red,
  and after `chmod 600` the same command ends 0,
  prints `toolchain install:` and leaves the record naming the lock,
  which is the green.
- The second control is in the same file.
  It builds a checkout whose machine-wide folder is empty and whose record names no lock below it,
  reads the keep line that `mpm-shadow prune --toolchain` prints there,
  runs `mpm-shadow install --global` as printed and sees it stop with `does not exist`,
  which is the red.
  It then writes the plan by hand as the sentence says,
  and the same command ends 0 and writes the lock,
  which is the green.
- Both controls failed on the sources this round started from:
  `red-before-the-mend-of-2026-12-01T07-00.log` holds 2 tests run,
  0 passed and 2 failed,
  the first with `the sentence names no command a person can run`,
  and the second with `the sentence names no mend of "write the machine-wide plan at …"`.
- `src/toolchain/worktrees/the_locks_this_tool_has_read_tests.rs` reads the three sentences `record` answers with,
  and asserts that each names its file and then the command.
- `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there_tests.rs` reads the record-unreadable keep line,
  the empty-folder line and the mounted-above line,
  asserts that each names its mend before the command it prints,
  and reads the sentence for a lock this run could not read.
- `src/toolchain/the_command_a_remedy_prints_tests.rs` holds both arms of the last step,
  a caller with no command line and one that passes `mpm-shadow install -g`.
- The red of the whole build was measured before any test was written:
  the release build of this branch's start printed the sentences quoted above in their old form,
  in the five record states,
  and each of those runs is a log under `keep/logs-of-the-three-verbs/`.

## What was run, and what it printed

- `mise run //package/mpm-shadow/cli:lint` and `mise run //package/mpm-shadow/cli:lint:types`,
  which run `cargo check` and then `cargo clippy --release --all-targets -- --deny warnings`,
  both exit 0 on the tree after the merge of `origin/main`,
  with no warning.
- `mise run //package/mpm-shadow/cli:test` runs `cargo nextest run --release`,
  and its own output reads `Summary [46.367s] 1350 tests run: 1350 passed, 6 skipped`,
  on the tree after the last merge of `origin/main`.
  That run's log is `green-the-whole-suite-after-the-second-merge-of-2026-12-01T07-55.log`.
  An earlier run of the same suite,
  before that merge,
  read `Summary [46.444s] 1350 tests run: 1350 passed, 6 skipped`.
- The suite names that run include `monochromatic-mpm-shadow::printed_remedy` with both new controls:
  `the_record_repair_runs_as_printed_once_the_record_is_mended_and_not_before` and `the_keep_line_names_the_plan_before_the_command_that_needs_it`.
  They also include `toolchain::worktrees::the_locks_this_tool_has_read` with `the_locks_this_tool_has_read_tests`,
  and `toolchain::worktrees::the_machine_wide_lock_that_is_not_there_tests`.
- `mise exec -- monochromatic-lint` was run on both Markdown files this round touched.
  `package/mpm-shadow/cli/README.md` carries 53 warnings,
  every one of them on a line this round did not write,
  which the same file on `main` carries too,
  and no finding anywhere in the ranges this round wrote.
  This file has none.
- Each Markdown file was rendered once with `pandoc --from=gfm --to=html5` and read.

## What was not verified, and why

- The mounted-above arm of the keep line needs a mount above the machine-wide folder,
  and this round may not mount anything.
  Its mend is the same words as the empty-folder arm,
  and the same command that needs the plan.
- `prune --global --managers` was run in the record states with no manager install to judge,
  so its notice is measured and its deletion is not.
- A record on a full disk was not produced.
  The sentence's own words for that come from the write's error,
  and the error this round measured was `Permission denied`.
- A checkout's own record sentence,
  which a prune prints when its line for the machine-wide lock cannot be written,
  was read from the code and the tests rather than from a run.
- Whether a record path holding a newline or a terminal escape reaches a printed line unescaped was not measured,
  and is not mended.
  The paths in these sentences come from the scope and the environment.

## What this round chose, the way not taken, and what each costs

- The printed command is the run's own in its plain form,
  `mpm-shadow install -g` and never `install -g --lockfile-only --offline`.
  The way not taken is to print the command line as typed,
  which needs the arguments a run was given,
  and those are consumed by the parsers.
  That way costs a change to every verb's grammar and prints a flag that may not be valid where the sentence is pasted.
  A person who ran the longer form runs the shorter one again,
  which does the same work and more,
  since it installs where `--lockfile-only` did not.
- The command travels as a `&str` from the six places that know what the run is,
  rather than being read from the process's argument list inside the record module.
  The way not taken is one `std::env::args_os()` read inside that module,
  which costs no signature and makes a library function read a process-wide input a test cannot set,
  so the sentence a control reads would be about the test binary.
- The record's sentence names the mend of the record only,
  and not the other files a verb may have been about,
  because the record's failure is the one that stopped the run.
  The way not taken is a sentence that repeats every state of every file the verb touched,
  which buries the mend a person acts on.

## What was not run, and why

- No release,
  no publish and no workflow dispatch,
  which are not this round's to run.
- No `mise run toolchain:install` and no `pnpm install` in the worktree.
- No container and no rented machine:
  the crate's own check,
  clippy and tests ran on the workstation,
  as the project's decision allows for this crate.
- No command of this round carried `sudo`,
  `systemctl`,
  or a `systemd-run --user` without `--slice=agent-work.slice`.
  Every build,
  test and fixture run was a `systemd-run --user --scope` with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`.
- No `mpm`,
  `mpm-shadow` or `mise` verb that installs,
  upgrades,
  prunes or removes anything on this workstation.
  Every `mpm-shadow` this round ran was the worktree's own build,
  in a throwaway `HOME` under the scratch folder.

## Left running

No process,
`systemd-run` unit,
container or guest of this round is left:
`ps` shows no process of it,
and `systemctl --user list-units` shows no unit of it.
The scratch folder holds the throwaway accounts and the fixture scripts,
which expire a day after their last change.
Its `keep/` holds this report,
the logs of every run above,
and the red-first control logs.
