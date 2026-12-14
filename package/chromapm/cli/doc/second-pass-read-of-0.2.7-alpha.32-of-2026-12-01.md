# The second-pass read of `mpm-shadow` `0.2.7-alpha.32`

Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-01 as the reader wrote it,
with its own line breaks;
what was done about each finding is recorded by the rounds that mend them.

Second pass (same vendor),
not an independent review

## Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.32, read on 2026-12-01

Unapproved and non-final.
One Claude Sonnet reader wrote this for the session that released the version.
The reader is of the same vendor as the code's writers,
so this is a second pass,
and the owner declares completion.
Every finding says whether I read it (the source or the text says so) or reasoned it (a consequence I drew and did not
see happen).
Nothing was built,
tested or started,
and no release binary was run.

## The two tags and how I read

- Older:
  `monochromatic-mpm-shadow-v0.2.7-alpha.31`,
  commit `562e4277df567a4feaf5552767ed85afcd0599c6`.
- Newer:
  `monochromatic-mpm-shadow-v0.2.7-alpha.32`,
  commit `4672011e244594a449d6a430b2ea8475e287274d`.
- `git diff <older>..<newer> -- package/mpm-shadow/cli` is 86 files,
  12,129 insertions and 3,362 deletions.
  The crate at `HEAD` is byte-identical to the newer tag (`git diff <newer>..HEAD` names only `search-shadow` version
  lines),
  so every path and line below is the newer tag,
  read from the working tree.
- The crate has no `SPEC.md` (`ls` and `git ls-tree` of the tag).
  Its `doc/` folder holds ten files;
  I read the alpha.31 read whole (1,134 lines,
  with each round's answers in it),
  and the bounds record at the sections named under "Limits and waits".
- `AGENTS.md` was read whole (2,060 lines).
- The README was read at its first 190 lines (what the tool is),
  at every hunk the release changed (the full diff of
  574 lines),
  and at the passages:
  940 to 1010,
  2702 to 3033,
  3770 to 3805.
  It was not read end to end (4,303 lines);
  see "Not verified".
- The runner split (`48aa903362`,
  `2460565f8b`) is a pure move at the level of lines:
  the sorted unique lines of the older
  `runner.rs` against the sorted unique lines of the newer `runner.rs` and `runner/*.rs` (tests excluded) differ only in
  four `use` and `fn` declaration lines (`say_on_standard_error`,
  `the_deadline_passed`,
  two `use` openings).
  That comparison cannot see a reordering of statements,
  and the alpha.31 L-11 mend is exactly a reorder (the bound is
  read before the ask),
  so I read `runner/ending_a_program_at_its_deadline.rs` whole and the two rewritten controls
  (`waiting_for_a_program_tests.rs:403-478`,
  `ending_a_program_at_its_deadline_tests.rs:41-139`).
- Source files read whole at the newer tag:
  `prune_cargo/the_version_directories_under_the_toolchain_root.rs`,
  `prune_cargo/the_prune_itself.rs` (lines 100 to 487),
  `prune_cargo/the_prune_itself/the_hidden_installs_it_names.rs`,
  `prune_cargo/what_a_failed_run_says_it_removed.rs`,
  `prune_cargo/the_rule_that_decides_what_goes.rs`,
  `prune_cargo/the_versions_on_disk.rs`,
  `worktrees/the_records_a_machine_wide_run_leaves.rs`,
  `repository_link_cause.rs`,
  `the_command_a_remedy_prints.rs`,
  `install_rust_android.rs`,
  `archive_staging/the_completion_marker.rs`,
  `shadow_identity/arrival_stops.rs`,
  `shadow_identity/start_name_directory.rs`,
  `tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`,
  `tests/printed_remedy/the_commands_of_a_machine_wide_sentence_run_outside_every_checkout.rs`,
  `tests/the_lock_a_global_install_wrote_keeps_its_installs.rs`,
  `the_android_marker_an_install_writes_last_tests.rs`,
  `the_limits_this_crate_ships_tests.rs`.
  Others were read at the functions named.

## Summary

High 0,
medium 3,
low 14.

I traced every path by which `prune --toolchain` deletes a directory (cargo versions,
release archives of this
repository,
the walk over the other routes' versions,
hidden names,
empty crate folders) and found none that removes a
copy a known lock names,
other than two exceptions:
the snapshot window the README concedes,
and a complete copy a prune
moved aside and was killed before unlinking,
which the next prune removes even if a lock names its version by then
(a decided-against rule of the README at `:2884-2886`;
the cost is one install).
The other deleting paths of the crate are manager retirement (`manager_installs/the_removal.rs`),
old copies (`old_copies.rs`,
`old_copy_remove.rs`,
`old_copy_apply.rs`),
exposure and postinstall links (`exposure.rs`,
`postinstall_links.rs`),
the shim's registry cleanup (`prune.rs`) and an install's recovery of hidden names
(`archive_staging/leftovers_of_a_killed_install.rs`,
which I read).
This release's diff touches only message words in `old_copies.rs`;
the others are unchanged by the diff stat and I did not
re-trace them (the recovery file I read for how it treats a `removing` name).
The one state that removes what only another repository's lock names is unchanged and still the owner's question
(see "A copy only another repository's lock names" under "What the code does in each state of a removal").

The alpha.31 findings:
of 14 counted (2 medium,
12 low),
12 are mended (M-1,
M-2,
L-2,
L-3 and L-11 with a residual
named here),
L-9 is mended as labelling only (ten values still have no measurement or decision beside them and say so),
and L-7 stands as the owner's question.
Of its 4 uncounted nits,
1 is mended by the runner split and 3 stand.
Each is judged by commit in "The alpha.31 findings,
one by one".

The three medium findings are all words that promise what the code cannot do:

- M1:
  mended by `6fb476efa2`.
  The line printed for a name a prune moved aside promised that a later prune removes it,
  and for two states the code
  never does;
  each state now names the run that removes its copy,
  or says no run does,
  and each state has a control.
- M2:
  the README says an Android copy that predates the marker "stays until an install of that version runs again",
  which is literally true,
  and nothing a person runs makes that install happen for a copy `list` reads as installed.
- M3:
  an unreadable or unwritable record of locks stops `install --global` before it installs anything,
  and the README
  says only that the run "ends non-zero".

## Medium

### M1: the line for a copy a prune moved aside promises a removal no run makes in two states

Where:
`prune_cargo/what_a_failed_run_says_it_removed.rs:144` (`WHAT_A_LATER_PRUNE_DOES_WITH_A_COPY_IT_MOVED_ASIDE`,
"the next `prune --toolchain` in this process namespace,
or after a reboot,
removes it"),
printed by
`the_hidden_installs_it_names.rs:248-252` and `:347-384` and `the_version_directories_under_the_toolchain_root.rs:601-610`;
the judge is `archive_staging/the_owner_of_a_hidden_sibling.rs:730-763` (`Owner::liveness`);
the name's writer is `archive_staging.rs:287-303` (`hidden_sibling`) and its reader
`archive_staging/leftovers_of_a_killed_install.rs:215-268` (`parse_name`).

What the code does:
`liveness` answers `Unknown` at once when the name carries no boot or no namespace (`:735-737`),
and answers `Unknown`
for a name of another process namespace (`:750-752`).
Only a name of another boot is `Gone` whatever the rest says (`:741-743`).
So (a) a name written by a prune that could not read its own boot or namespace
(`hidden_sibling` then writes `.<version>.removing.<pid>.<start>`,
`archive_staging.rs:300`),
and (b) a name another
process namespace wrote,
are never removed by any prune in the namespace that prints the line.
(a) is not removed after a reboot either:
the boot is absent from the name,
so the boot test never runs.

What a person sees:
`prune --toolchain` prints "left <path>:
the run that moved it aside to remove it cannot be judged,
so it is not
removed;
the next `prune --toolchain` in this process namespace,
or after a reboot,
removes it,
and deleting it by hand
loses whatever that name holds",
on every run,
for ever.
For (a) the promise is false in both halves;
for (b) the first half is false (a prune in the namespace that wrote it
removes it) and the second is true.
The last clause misleads in both:
the copy was decided against,
so deleting it by hand loses nothing a prune
would not have taken.
The alpha.31 round's own note on L-2 said such a copy "waits under the `removing` name for a person,
which its line
says";
the line does not say that.

The control that holds the sentence is the control that shows it:
`tests/toolchain.rs:1115-1147` plants `.0.13.10.removing.42.100` (this parses as owner pid 42,
start 100,
no boot,
no namespace) and asserts the promise.
Its doc comment calls that name "the shape an earlier release wrote",
but the purpose `removing` is new in this release
(`archive_staging.rs:220`),
so no earlier release wrote it;
the real producer is a prune in a process that cannot read
`/proc/sys/kernel/random/boot_id` or `/proc/self/ns/pid`.

Mended by `6fb476efa2`:
`Owner::liveness` answers `Liveness::Unknown(WhyItCannotBeJudged::...)` with the reason it concluded nothing,
`what_a_later_prune_does_with_a_copy_it_moved_aside` gives one sentence per reason and each names the run that removes
that copy or says no run does,
and the last clause now says the copy was decided against,
so deleting it by hand loses
nothing a prune keeps.
The sentence the line prints is held per state:
three end-to-end over the built binary
(`the_prune_says_no_run_removes_a_copy_it_moved_aside_whose_name_carries_no_place`,
`the_prune_says_only_a_run_after_a_reboot_removes_a_copy_whose_name_carries_no_start_time`,
`the_prune_says_a_run_in_that_namespace_removes_a_copy_another_namespace_wrote`),
the failure path's two states
(`a_removal_this_run_cannot_finish_leaves_the_copy_under_a_name_the_next_run_judges`,
`a_removal_a_run_that_cannot_read_its_boot_cannot_finish_says_no_run_removes_the_copy`),
one sentence per reason
(`prune_cargo_tests/the_words_about_a_copy_moved_aside_tests.rs`),
and one reason per state
(`the_liveness_of_a_hidden_name_tests.rs`,
which now names the reason it expects).
All seven failed against the sentence that stood.
A cross-vendor review of that commit found two clauses of the new sentences still promising too much,
and both are
mended at `2fd54893f5`:
a run removes such a copy only when its reads answer (the copy can be left by a `hidepid` record this reader cannot
read),
and a run that cannot read its own boot or process namespace concludes nothing about that name,
because the facts it
lacks are its own and not the name's,
so its sentence promises no removal at all.
The same review found that "no run in this process namespace judges it" was false after a reboot,
because the boot is
compared before the namespace;
that clause is now limited to the runs of the boot that wrote the name.
Each of the three is held by `the_words_about_a_copy_moved_aside_tests.rs`,
shown red against the sentence that lacked
it.
A second cross-vendor round on `2fd54893f5` found that control too weak (a clause could be dropped while it stayed
green) and the README's umbrella clause still overstating two states;
`130e3698da` holds each of the seven answers as
its exact sentence and says "which run judges it,
or that no run does" (the umbrella clause a third round found still
narrower than the seven answers,
since one of them names a run that judges the name and promises no removal).
The control above is now three,
and each writes the name a state really produces:
the no-place state no longer claims
to be an earlier release's shape.

How a round could show it red:
run `prune --toolchain` twice in a disposable root over that name and assert the second run still prints the line and
the name is still there;
or make the sentence a function of the owner's shape and hold both sentences.

Read (the three functions and the control),
not run.

### M2: nothing a person runs marks an Android copy that predates the marker, and the README implies something will

Where:
`README.md:2924-2926` ("A copy installed before this marker existed carries none,
so it stays until an install of that
version runs again;
that is every Android copy on a machine whose SDK predates the release that writes it") and the
hunk at `README.md:912-915`;
the code:
`observe/what_the_file_system_holds.rs:87-106` (`observe_android_sdk` reads the tool as installed when
`cmdline-tools/<version>` exists and every declared program is found,
and never reads the marker),
and
`sync/the_sync_itself.rs:405-441` (a tool observed at its locked version is `current`,
so the loop `continue`s before
`install_tool`).
The marker is written in only one place,
`install_rust_android.rs:274`,
inside `install_android_sdk`.

What happens:
on a machine with an Android SDK from an older release,
`install` observes it as installed and does not run
`install_android_sdk`,
so the marker is never written.
`prune --toolchain` then keeps that copy for ever,
when no lock names its version too,
which is the whole point of the
marker.
Nothing runs the install of that version again unless the copy's `cmdline-tools/<version>` or a declared program goes
away.
The same state arises for a copy whose install was killed after the tools were published and before the marker:
`list` reads it as installed (the README says so at `:1516-1518`) and nothing re-runs it.
It is a safe direction (nothing is removed),
so this is words and reach,
not a wrong removal.

What a person sees:
the Cleanup bullet says the copy goes once the install runs again;
it does not go,
and no line tells them why.

How a round could show it red:
a sync test over a rig that has `cmdline-tools/23.0` and the declared programs and no marker,
asserting that the
marker exists afterwards (it will not),
or the README sentence reworded to "stays until the copy is removed by hand or
the install is forced".

Read (two code paths and the README),
not run.

### M3: a record that cannot be read or written stops `install --global` before any tool is installed

Where:
`sync/preparing_the_lock.rs:260` (`record_the_machine_wide_lock_a_writing_run_left(scope)?` at the end of
`prepare_lock`),
`sync/the_install_entry_points.rs:111` (`prepare_lock(...)?` then `sync_tools` at `:121`),
`publish.rs:279-281` (the record failure is returned after the lock is published),
`worktrees/the_records_a_machine_wide_run_leaves.rs:127-191`,
`worktrees/the_locks_this_tool_has_read.rs` (`record`).
The README sentence is `README.md:2810-2815` ("A run whose lock step ends with a lock the record does not name ...
says so in one sentence ... and ends non-zero").

What the code does:
for the machine-wide scope,
a record whose text this tool cannot read (a header it does not know,
a file the account
cannot read),
or a folder or file the account cannot write,
makes `prepare_lock` return an error,
and `run_sync_with_named` returns it before `sync_tools` runs.
The lock may stand and be current;
the tools are not installed in that run,
and `retire_after_install` does not run.
The same record failure ends `update --global` after the lock is published.

What a person sees:
`mpm-shadow install -g` exits non-zero with the record sentence and installs nothing.
Several printed repairs name exactly that command (`launcher_current_link.rs:266`,
the host-tuple and rustup-components
sentences),
so while the record is bad the printed repair fails with a refusal about a different file.
The sentence does say what to mend ("make the record readable",
"check that this account may write that file ... then
run the command again").
The README names the exit status and not that the install step is skipped.
It is the owner's choice to treat the record as part of the lock step (the decision cited at
`the_records_a_machine_wide_run_leaves.rs:52`),
so the finding is that the README and the printed sentence do not say
the install did not happen.

How a round could show it red:
a rig with an unreadable record and a machine-wide plan with one uninstalled tool:
assert that the report names the
tool as not installed,
or that the README says so.

Read,
not run.

## Low

### L1: the walk's rename arm and the release archive pass's `NotFound` arm have no control

Where:
`the_version_directories_under_the_toolchain_root.rs:580-592` (rename:
`NotFound` continues,
any other error ends the run);
`the_prune_itself.rs:199-201` (`prune_archives`,
through `remove_a_version_directory`).
The L-1 control `a_version_another_prune_removed_before_this_one_reached_it_is_no_failure`
(`prune_cargo_tests.rs`,
added by this release) reaches the cargo pass only;
the alpha.31 round says so.
Taking the walk's `Err(error) if error.kind() == NotFound => continue` arm out would fail no test I could find
(I did not find a test of that arm by name).
Reasoned from the test names added by this release (`git diff` of the three prune test files),
not run.

### L2: the hidden pass counts a copy another run took as this run's deletion

`the_hidden_installs_it_names.rs:405-424`:
`Err(NotFound) => {}` and then `removed.push(sibling.path)`,
so the report says
"deleted <path>" for a name another prune removed first.
The version-directory helper was written to avoid exactly that (`what_a_failed_run_says_it_removed.rs:108-121`,
"not
counted as this run's deletion");
the alpha.31 read named the hidden pass's tolerance as the model but not its count.
Read.
Red:
two prunes,
the second told by a hook that the hidden name is gone after its listing;
assert the second does not
print "deleted" for it.

### L3: the start-name folder's limits cite a measurement of another use, and one cites a README passage this crate does not have

Where:
`shadow_identity/start_name_directory.rs:80-96` (`START_FOLDER_ATTEMPTS` 100,
`ABANDONED_AFTER` 60 s,
`ABANDONED_REMOVED_PER_START` 4),
a file this crate shares byte for byte.
`ABANDONED_AFTER` rests on "the folder's own life is the few lines of `command()` before the start:
measured at 24
microseconds";
I found no record of that figure in the four crates' docs (the only 0.024 ms in the repository's docs
is an unrelated pipe-write control in `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md:1475`).
In this crate the `Vetted`,
and its `StartName`,
lives through the whole wait for the real `mpm`
(`shim.rs:291-337`,
the child is spawned and waited for,
then `vetted` drops),
so its life is the run of `mpm install`,
not 24 microseconds;
any other shadow start in the account after 60 s sweeps a live start's folder
(`sweep_abandoned`,
`:477`),
which removes a link the running child has already used,
so nothing breaks.
`ABANDONED_REMOVED_PER_START` says the sweep's cost "is bounded and measured (see `README.md`)";
this crate's README has
no such passage (`rg -i 'sweep|abandoned' README.md` returns nothing),
and the new README section only points at
`package/search-shadow/cli/doc/start-names/`,
where I found no sweep measurement either.
None of the three is in the list of `the_limits_this_crate_ships_tests.rs`.
If the real `mpm` is a script (my assumption:
it is a Python entry point on the machines I know of,
not checked here),
`looks_compiled` is false and no folder is made (`vetted_program.rs:217-224`);
the finding is about a limit that ships
in this crate's binary with a rationale that does not describe it.
The code of the wait and the sweep I read;
that a live folder is swept after 60 s is reasoned from `sweep_abandoned`,
not seen.
The 24 microsecond figure may sit in a record I did not find.

### L4: the README says a checkout's repairs go "through `mpm`", and two of the three do not

`README.md:1003-1004`:
"A run in a checkout names the same repairs through `mpm`,
because only a worktree's own install
links that name".
`the_sentences.rs:608-611` and `observe/what_a_rustup_components_row_holds.rs:274-279` build their install with
`the_command(scope, "install", "")`,
which is `mpm-shadow install` in a checkout (`the_command_a_remedy_prints.rs:65-103`).
Only the launcher's repair (`launcher_current_link.rs:255-262`) and the older-lock sentence (`old_copies.rs:260`) use
`the_command_in_a_checkout`,
which is `mpm install`.
Both spellings run in a checkout whose farm is on `PATH`,
so nothing breaks;
the sentence is wrong about two of three.
Read.
Red:
a control reading the checkout arm of the three sentences and asserting the README's claim (none exists:
`tests/printed_remedy/` holds the machine-wide arms as run,
and the checkout arm only as text).

### L5: the root-owned-account controls fail on a correct build when run as root

`the_version_directories_under_the_toolchain_root_tests.rs:1163-1185` (`a_removal_this_run_cannot_finish...` takes the
write bit off a directory and expects the removal to fail) and
`worktrees/the_machine_wide_lock_that_is_not_there_tests.rs:808-839` (takes every permission off the lock and expects
`fs::read` to fail).
A process running as root reads and removes both,
so both controls fail,
red on a correct build,
in a container that
runs the suite as root (the repository builds containers,
`BXD`).
Reasoned (no root run available),
not run.

### L6: the control named for "the copy only the machine-wide lock names" uses a route the walk does not judge

`tests/the_lock_a_global_install_wrote_keeps_its_installs.rs:1-418`:
the machine-wide row is `mpm-pnpm`
(`a_plan_naming`,
`a_lock_naming`),
but the copy it protects is a Go-shaped directory under the toolchain root.
The walk judges only `archive`,
`cargo-git`,
`go-install` and `android-sdk` rows
(`what_the_known_locks_name.rs:241-250`,
`ROUTES_THAT_MAKE_A_VERSION_DIRECTORY`),
so with the lock present and readable
this same prune would delete that copy too (`copies` is `None` for it).
What the test holds is that the prune refuses when the record names a lock (the copy stays because the run stops),
and it does fail with the record write taken out.
Its name and sentence say the lock names the copy,
which the fixture does not make true.
Read.

### L7: the link check's bound is a measurement of stand-ins, the last ask is skipped, and one control uses the real clock

`repository_link_cause.rs:84-121` (the doc says in its last sentence that the measurement "was taken of `sh` and `sleep`
stand-ins and not of this check program,
whose stop no run here timed":
honest,
and the limit is in the control's list),
`:357-400` (`the_wait_after_the_stop`:
the bound is read before each ask,
so after the last 10 ms sleep the wait returns
"still there" without asking once more;
the sentence "still there 100 ms after this command stopped it" then rests on
an ask made at about 90 ms),
`repository_link_cause_tests.rs:294-315` (`a_check_the_stop_ends_is_reported_as_a_check_that_did_not_answer` uses the
real clock and a real `sleep`;
on a host so loaded that reaping takes over 100 ms it fails on a correct build,
the shape of alpha.31 L-11 that the round mended for the runner and not for this control).
The check program's own stop,
a Node process,
was not timed (the record times `node --eval ''` start,
16.907 ms median,
not its stop).
What is at stake is one clause in the sentence;
the verdict is `NotReady` either way.
Read.

### L8: a version directory whose name is nearly the longest the file system allows cannot be moved aside

`the_version_directories_under_the_toolchain_root.rs:571-592`:
the hidden name adds `.`,
`.removing.`,
the pid,
the
start,
the namespace and a 36-character boot id to the version's name (about 70 bytes more,
and one byte more than the
`.staging.` name an install writes),
so a version directory of a length an install could make (staging fits) can fail
`rename` with `ENAMETOOLONG`,
and any rename error other than `NotFound` ends the run with "cannot move ... aside",
leaving every later tool unpruned on every run.
The refusal is learned from the file system,
which `OLR` allows;
the cost is that one such copy blocks the walk.
Reasoned from the name builder,
not run.

### L9: a hidden name that merely ends in `.removing.<number>` is printed as a prune's copy

`leftovers_of_a_killed_install.rs:258-266` (oldest shape:
purpose then pid) and `:239-257` (purpose,
pid,
start) accept any hidden entry of a tool directory ending `.removing.<digits>` or `.removing.<digits>.<digits>`.
Such a name is never removed (its owner cannot be judged),
but each run prints "the run that moved it aside to remove
it cannot be judged",
which is false for a name a person chose.
A name a person chose can be taken for a removable one only in the five-field shape
(`.<version>.removing.<pid>.<start>.<namespace>.<boot id>`,
boot id a UUID,
`is_boot_id`),
and then only when the
process it names is gone;
I could not find a plausible way to write that by accident.
Read.

### L10: `argv[0]` of the real `mpm` is now the bare name for every start, including scripts

`vetted_program.rs:318-335`:
the descriptor branch sets `arg0(&self.named)`,
and the other branch now does too
(`:333-334`),
where it passed the path as found on `PATH` before.
`shim.rs:291` passes the constant `SHADOWED_NAME`,
not the name the caller used (the README's new section says "argv[0]
is the name the caller used",
`README.md:3792`).
A script is started by its interpreter with the script path from the exec path,
so a script `mpm` is unaffected;
a compiled `mpm` that finds its own files through `argv[0]` would see `mpm`.
Reasoned,
not run.

### L11: a record path that is not valid text is dropped and the run reports success

`worktrees/the_locks_this_tool_has_read.rs:348-358` (`the_record_text` writes a lock only `if let Some(named) =
lock.to_str()`),
reached after `record` has inserted the path and written the file (`:300-330`).
For a configuration folder whose path is not UTF-8 the run writes a record without the line and answers "recorded".
The same applies to a path with a newline (it splits into two lines).
Reasoned,
not run.

### L12: the shared test's count of the folder is stale

`tests/shadow_identity_copies.rs:249` says the folder holds "six today";
it holds eight files
(`arrival_marker.rs`,
`arrival_stops.rs`,
`elf_section.rs`,
`identity_text.rs`,
`launcher_chain.rs`,
`same_file.rs`,
`start_name_directory.rs`,
`vetted_program.rs`).
The check enumerates the folder,
so nothing is held wrongly;
the four copies share the stale count.
Read (blob hashes of all eleven shared files are equal in the four crates at `HEAD`).

### L13: the three alpha.31 nits that stand, and a control that checks words

- `start_retry.rs:624-625` still says a cause's wait "is never inside" the other's (alpha.31 nit 1;
  the pauses of
  alternating causes sit inside the other's wait).
- `tests/toolchain.rs:814` `an_empty_prune_result_names_the_copies_it_may_not_judge` is unchanged (nit 3).
- The empty-result line still does not say a version some known lock names is kept (`the_prune_command.rs`,
  unchanged by this release;
  nit 4).
- `the_limits_this_crate_ships_tests.rs:140-154` passes a limit whose doc block contains `doc/`,
  `owner's rule` or the
  sentence that says it has neither;
  it checks that a sentence is there,
  not that the record exists or holds the figure,
  and its list is written by hand (the three constants of L3 are not in it).
  That is the admitted `LQM` gap,
  not a mend of one.

### L14: the shared test reads a file of another package, and a control's comment says the opposite of the code

- `shadow_identity_tests.rs:936-938` (`include_str!("../../../mpm-shadow/cli/doc/...")`) is the same text in the four
  crates,
  so in `pnpm-shadow`,
  `search-shadow` and `cargo-shadow` it compiles only inside this repository's tree,
  with `mpm-shadow`'s record at that path;
  a crate tested from its own package would not build the test.
  Reasoned from the path,
  not run.
- `ending_a_program_at_its_deadline_tests.rs:75-79`:
  see L-11 in "The alpha.31 findings,
  one by one".

## What the code does in each state of a removal

Order of a real run (`prune_cargo/the_prune_itself.rs:220-414`):
the cargo versions are listed (`:229`),
then every tool
directory and each version's finish (`:243`),
then the locks are read (`:248`);
the record of the machine-wide lock is
written (`:259`);
an unreadable known lock refuses (`:271`);
a missing own lock refuses (`:284`);
the cargo plan and its
`current` links (`:293-369`) and deletions (`:370-384`);
empty crate folders (`:385-409`);
release archives of this
repository (`:410`);
the walk (`:411`);
the hidden pass (`:412`).

- A copy a lock names under another spelling of the tool's id.
  The walk keys copies by `install_dir_name(id)` (`what_the_known_locks_name.rs:285-345`);
  one id that rewrites to the
  directory is that tool's,
  and its versions stay;
  two different ids that become one name make the directory
  unjudged (`the_version_directories...rs:510-513`);
  a directory name the build would spell differently is unjudged
  (`:521-523`).
  The hidden pass is keyed by directory name since `83bdf672bd` (`:511` of `what_the_known_locks_name.rs`),
  and prints the id a lock spells (`the_hidden_installs_it_names.rs:324-327`).
  A `route` that is present and not text keeps the directory and the crate version (`what_the_known_locks_name.rs:106-127`,
  `:333-345`);
  the archive read for hidden copies still reads it as no row (alpha.31 L-6 residual,
  README says so).
- A hidden copy.
  `Running` is left;
  `Unknown` is printed and left (with M1's line for a prune's own name);
  `Gone` is removed unless
  the version is named by a lock,
  the copy is finished and its marker carries a digest,
  and the name is not a prune's
  (`the_hidden_installs_it_names.rs:344-425`).
  `NotFound` is tolerated (and counted,
  L2).
  An install's recovery never publishes a `removing` name (`may_be_published`,
  `what_a_recovery_answers.rs:595-596`),
  and leaves a finished one of another version where it is (`leftovers_of_a_killed_install.rs:630-633`);
  a later prune
  removes it.
  A prune that moved a finished copy aside,
  and was killed before it unlinked anything,
  leaves a complete copy that the
  next prune removes even if a lock now names its version,
  which costs one install;
  this is the decided-against rule of
  the README (`:2884-2886`),
  not a defect.
- A copy only another repository's lock names (the owner's open question,
  alpha.31 L-7;
  this release did not change it).
  For a third-party cargo crate the plan removes every version no known lock names,
  finished or not
  (`the_rule_that_decides_what_goes.rs:44-54`);
  for this repository's own crates it keeps the versions from the newest
  finished up,
  and nothing when no lock names the crate (`:25-43`).
  For the other routes,
  a tool directory no known lock names has every finished version moved aside and removed:
  a marker,
  or the Go shape;
  an Android copy needs its marker (`the_version_directories...rs:378-429`,
  `:524-613`).
  A real run prints `deleted <path>` for each and warns about nothing;
  a dry run prints `would delete <path>` for the
  same paths and exits 0 (`the_prune_command.rs`).
  Nothing in either says the directory is named by no known lock,
  and only a `--lock` file protects a tree git does not
  list (`README.md:2982`).
  What this release changed:
  Android copies join the judged routes (so another repository's marked Android copy is
  removed too).
- A machine-wide lock on a mounted folder that is away.
  Covered,
  after this release:
  any account on which `install --global`,
  `install --global --lockfile-only`,
  `update --global`,
  `install -g <tool>` or any other run that publishes the machine-wide lock,
  or finds it current,
  has
  run (`publish.rs:279`,
  `lock_cmd.rs:121`,
  `preparing_the_lock.rs:260`,
  `the_update_itself.rs:205`);
  and a removal step
  of either scope that read the lock (`the_prune_itself.rs:259`,
  `manager_installs/the_removal.rs:248`;
  the machine-wide scope now records its own lock,
  `the_records_a_machine_wide_run_leaves.rs:59-68`).
  Not covered:
  a lock an earlier release wrote and no run has touched since;
  a lock put there by hand;
  an `update --global` that ended on a failed lookup or with `outdated`/`--check` (they return before the record,
  `the_update_itself.rs:172-174`);
  a `--lock` file;
  and an account whose runs use different data homes (the record is
  one file under `<data home>/monochromatic-dev/mpm-shadow/`,
  `scope.rs:253`).
  What a prune does when the record cannot be read or written,
  by state:
  the lock is away and the record cannot be read (the rule reaches its record question):
  `prune --toolchain` refuses and
  deletes nothing (`the_prune_itself.rs:271`),
  and the line names the record;
  the lock is there and the record cannot be read or written:
  a notice (`:259-261`),
  and the prune goes on as it would
  have,
  because it read the lock;
  the lock is away and the record is readable but holds no line for it (a failed write leaves exactly this,
  as do a lock
  an earlier release wrote and one put there by hand):
  the rule falls to the mount table and the empty-folder question,
  and a folder that holds entries answers "the lock names nothing",
  so the run deletes what only that lock names;
  `prune --managers` is said by the README to keep what it cannot read instead of refusing (`README.md:2954-2957`),
  which I took from the README and did not read in `manager_installs/the_removal.rs`.
  An installing run fails after the lock is published (M3).
- An Android copy with its marker,
  and without it.
  With the marker,
  no known lock naming its version,
  and (when a lock names the tool's directory) the lock's first
  program present at the listing and at the judging:
  moved aside and removed.
  Without the marker:
  kept,
  silently.
  The marker is `fs::write`,
  not atomic,
  and `has_complete_marker` accepts any regular file,
  so a kill in the write
  leaves an empty marker that reads as finished;
  the write comes after the package step exited 0 (`:274`),
  so that is the
  truth (`the_completion_marker.rs:20-60`).
  A re-install removes the marker first (`install_rust_android.rs:209-217`),
  so a kill at any instruction of it leaves
  an unmarked copy.
  M2 is the reach of all this.
- Two prunes at once.
  The second's rename meets `NotFound` and continues,
  uncounted (`:580-583`);
  its second finish read already fails for a
  copy the first took.
  The first's moved-aside name is `Running` to the second's hidden pass,
  so it is left (`the_hidden_installs_it_names.rs:346`).
  The cargo pass and the archive pass tolerate `NotFound` (`what_a_failed_run_says_it_removed.rs:108-121`).
- A prune killed between its steps.
  Between the rename and the end of the unlink:
  a `.<version>.removing.<pid>.<start>.<ns>.<boot>` name;
  the next prune in
  that namespace sees `Gone` (the pid is gone,
  or its start differs) and removes it whatever the locks say.
  Before the rename nothing changed.
  A cargo version or a release archive is still removed in place (`remove_dir_all`),
  and a half-removed one is judged
  again by name alone,
  not by its finish (`the_rule_that_decides_what_goes.rs`),
  so the next run retries it.
- A name a person chose,
  taken for a prune's.
  Never removed in the shapes with fewer than five fields (their owner cannot be judged);
  removed only in the
  five-field shape with a UUID in the boot position and a gone process (L9).

## Words against code

Checked sentence by sentence:
the 574-line README diff,
the printed lines of `the_hidden_installs_it_names.rs`,
`the_version_directories_under_the_toolchain_root.rs`,
`repository_link_cause.rs`,
`the_records_a_machine_wide_run_leaves.rs`,
`the_command_a_remedy_prints.rs` and the launcher's chain refusal.

- Match:
  the Android passage at `README.md:1504-1530` (marker last,
  taken away first,
  `remove_dir_all` of
  `cmdline-tools/<version>`,
  packages not removed,
  `list` reads programs not the marker);
  the removal bullets at
  `:2897-2936` and `:2977-3015`,
  except the sentence at `:2924-2926` (M2);
  the record passages at `:2789-2866`,
  except
  the omission in M3;
  the shadow-started-shadow passage at `README.md:3912-3971` against `arrival_stops.rs:190-210` and
  `shim.rs:487-498` (four states;
  the count is carried through `mark_start`,
  `arrival_marker.rs:574-600`;
  the nesting line "refusing to start",
  status 126,
  `start_failure.rs:296-321`,
  `constants.rs:66`).
- Do not match:
  M1 (the line and the README's "next `prune --toolchain` in that process namespace,
  or after a reboot"),
  M2,
  L4.
  The M1 sentence and the README's own words are rewritten at `6fb476efa2`,
  so what matched at the tag this read is
  what stood before that commit.
- Printed commands,
  pasted:
  the launcher's repair prints `mpm install` in the tree for a repository launcher
  (`launcher_current_link.rs:255-262`) and `mpm-shadow install -g` for a machine-wide one,
  and the chain refusal takes
  that sentence from its caller (`launcher_chain.rs:54-101`,
  `starting_it.rs:302-310`);
  the host-tuple and components
  sentences take `ctx.scope.kind`;
  `old_copies::precondition_reason` takes the scope.
  Every call site of the two builders in `src` (listed by `rg`) passes the scope of its run.
  A command a sentence prints that carries a placeholder (`mpm-shadow update -g <id>`,
  `<ids>`) is usage,
  not a paste.
- The scan's reach (`every_command_the_source_prints_is_a_listed_site.rs`):
  it reads only backticked spans that start
  with `mpm-shadow ` or `mpm ` in non-comment lines of non-`*_tests.rs` files,
  joined across `\` continuations.
  It cannot see a command written without backticks,
  one preceded by anything inside the span (`cd x && mpm-shadow
  install`,
  an environment assignment),
  one assembled by `format!` from a name held in a constant other than the two
  builders,
  or text outside `src`.
  The README names four limits (pieces,
  split raw strings,
  `clap` help,
  outside `src`) and not these three;
  none occurs in `src` today (I read the 10 lines of ``rg '`(mpm-shadow|mpm) [a-zA-Z{]'``,
  all listed).
  Its own sample proves the reader sees a sentence,
  and its stale-entry arm fails when a listed command disappears.
  Its counts (`> 100` files,
  `> 10` test modules) are magic numbers (`MGN`).
- `README.md:997`:
  "Three more controls run a sentence's command where a person pastes it" and then four items
  (the three earlier ones,
  then three new ones,
  six commands);
  the count is ambiguous,
  not wrong in effect.

## Controls that could not fail

I took each added test's central assertion and asked which line removed leaves it true.

- Holds when the behaviour is removed:
  none of the runner,
  link check,
  Android marker or walk controls I read
  (`a_check_the_system_does_not_report_gone_is_not_waited_for` fails with the released `child.wait()` because the
  sentence would lack "still there";
  the Android marker controls fail with the marker written before the package step or
  not removed first;
  the walk's `a_copy_a_prune_moved_aside_is_removed_by_the_next_run_whatever_the_locks_name` fails if
  `keep` ignores the purpose,
  since the finished vouched copy would stay;
  the scan fails on a new unlisted sentence).
- Holds only because of a fixture:
  L6 (the route),
  the M1 control (asserts the promise,
  not the removal),
  L7's real-clock control (can fail on a correct build),
  L5 (fails as root).
- A sentence control,
  not a behaviour control,
  by design:
  `the_limits_this_crate_ships_tests.rs` (L13).
- Not reached:
  L1 (two arms);
  `ENAMETOOLONG` (L8);
  a prune's name with `started` 0.
- The alpha.31 round's red and green logs under `~/temp/agent/<round>-scratch/keep/` were not opened.

## Limits and waits

- No new wait without a bound.
  The link check waits `CHECK_DEADLINE` (10 s) and then at most 100 ms (`repository_link_cause.rs:298-400`);
  its read of the
  check's stderr after a non-zero exit (`:535-536`,
  `read_to_string`) has no bound of its own,
  but the check starts no
  child of its own in production (`package/repository-link/check/src`:
  `spawn`,
  `exec` appear only in tests),
  so the pipe closes with its exit;
  reasoned from that grep.
- Waits that stay unbounded by the owner's choice and are named in the README (`:873-876`):
  the shim's wait for the real
  `mpm` (`shim.rs:337-370`,
  the child is waited for while `vetted` and its start-name folder stay),
  the launcher's start,
  and every runner request with no deadline.
- Bounds without a measurement or decision beside the value,
  found by ``rg 'Neither a measurement nor an owner decision' src --glob '!*_tests.rs'``:
  ten doc blocks say so.
  Seven values have nothing beside them:
  `START_RETRY_BUDGET` (`start_retry.rs:76`),
  `MAX_NESTING` (`nesting.rs:22`),
  and the five HTTP figures (`toolchain/http.rs:71`,
  `:91`,
  `:114`,
  `:134`,
  `:155`).
  Three name only what the grain costs and how far a pause overshoots,
  not a decision:
  `CHECK_POLL`
  (`repository_link_cause.rs:67`),
  `FIRST_PAUSE` (`start_retry.rs:133`),
  `LONGEST_PAUSE` (`start_retry.rs:161`).
  The repository's rule (`LQM`) asks for a measurement or an owner decision beside each;
  labelling the gap is what the
  alpha.31 round did,
  and this read counts it as open,
  not mended.
  Older than this release and moved by the runner split,
  not added:
  `THE_NUMBER_OF_SIGKILL` (9,
  the platform's number
  typed as a literal,
  `OLR`;
  `ExitStatus::from_raw(9)` is "ended by signal 9"),
  `A_WAIT_LONGER_THAN_ORDINARY`.
  New in this release and outside the control's list:
  the three start-name constants of L3.
- The 100 ms after a stop (`the_bounds_on_a_wait.rs`,
  record section "The wait after a stop,
  1,200 waits"):
  17 times the
  slowest of 1,200 stops of `sh -c 'exec sleep 30'` stand-ins;
  the link check borrows the figure and says so (L7).
- A limit someone else owns typed as a number:
  the 100 ms,
  0.5 s and 10 s are this crate's own;
  no provider's or tool's
  maximum is typed in this release's diff (`rg` of the added `const` lines with a numeric type).

## The rule against a shadow starting a shadow

What this release changed in the shared folder (`src/shadow_identity/`,
eight files in each of the four crates;
all 11
shared files have equal blob hashes in `mpm-shadow`,
`pnpm-shadow`,
`search-shadow` and `cargo-shadow` at `HEAD`):

- The stops moved out of `arrival_marker.rs` into `arrival_stops.rs`;
  `ArrivalStop` gained
  `TooManyHopsThroughAnotherProcess`;
  `arrival_handed_on_at_its_cap` stops a start that inherited a marker it is not
  the subject of when the chain count is at its cap (`arrival_stops.rs:262-290`).
- `mark_start` reads the inherited count whoever the marker names (`arrival_marker.rs:574-600`),
  so the count survives a
  program in between.
- `Vetted` carries the name and a `StartName` (`start_name_directory.rs`,
  new):
  a link named after the tool in a 0700
  folder,
  pointing at `/proc/self/fd/<n>`.

This crate's use is right for the stops:
`shim.rs:487-498` takes the three stops for a marker meant for this process
(`NoToolName`,
`SameTool`,
`TooManyHops`),
then the fourth for a handed-on marker at its cap;
`mark_start` continues the
count;
the nesting count (4) stops first for the ring the README measured.
Two points of care,
neither a defect:
the unreadable-field marker reads as `NoToolName` only when meant for the process
(so a handed-on unreadable marker restarts the count at one,
`arrival_marker.rs:574-600`;
the nesting bound still ends
the ring);
and the start-name constants of L3.
The change of `argv[0]` is L10.
One thing I could not do:
the other three crates' own tags were not compared,
only `HEAD`.

## What a kill leaves, file by file

- `.<version>.removing.<...>` (a rename,
  then unlinks):
  the name stays;
  the next prune in the namespace removes it
  (M1 for the two states it does not).
- `read-locks` (`write_atomically`,
  `util.rs:325-410`):
  a temporary `.read-locks.<pid>.tmp`;
  the next write removes the
  temporaries of gone processes (`util.rs:285-309`).
  A kill between the lock's write and the record leaves a lock the record does not name:
  documented
  (`README.md:2851-2855`),
  and the next `install --global` or `update --global` records it (including when nothing
  moved,
  `preparing_the_lock.rs:260`).
  Two writers at once can lose a line (read,
  add,
  write),
  as alpha.31 noted;
  same path in practice.
- The Android marker:
  absent before the package step ends,
  written after it exits 0,
  removed first by a re-install;
  a kill leaves no marked half copy.
  An empty marker from a kill inside `fs::write` reads as finished and is true.
- The start-name folder and link:
  left by a killed shadow;
  swept after 60 s by later starts,
  four per start
  (`start_name_directory.rs:477-520`);
  the root is 0700 and checked for mode but not owner (the name carries the uid,
  a folder another account pre-made cannot be entered,
  so a start falls back to `/proc/self/fd/<n>`).
- The link check's child:
  killed at the deadline;
  if the system does not report it gone in 100 ms,
  the handle is dropped
  unreaped (a zombie until this process ends);
  nothing on disk.
- `.cmdline-tools-staging` (best effort removed at the next install,
  `install_rust_android.rs:219`):
  pre-existing.

## The alpha.31 findings, one by one

How judged:
the commit that claims it,
the code at the newer tag,
and the control's text;
the alpha.31 round's logs were
not opened.

- M-1 (link check waits for a killed program without a bound):
  mended at `ad36cd14a7`.
  `repository_link_cause.rs:298-400`,
  with the residuals in L7.
- M-2 (five printed sentences without the run's scope):
  mended at `e51982a7cd` (sites),
  `18a630e7b6` (control builds),
  `ebd51a6c03` and `0719906adc` (README and the scan's reach),
  merged by `586aa3d70d`.
  Residual:
  L4;
  the scan's unlisted reach in "Words against code".
- L-1 (second prune aborts on a path the first removed):
  mended at `389eb8718b` (cargo and archive passes,
  one control) and `edfef1da76` (the walk's rename arm).
  Residuals:
  L1,
  L2.
- L-2 (a prune killed mid-removal leaves an unjudged copy):
  mended at `edfef1da76` (rename aside;
  the hidden pass
  judges `removing`).
  Residuals:
  M1 (two states),
  L8,
  L9.
- L-3 (the listing snapshots names,
  not finish):
  mended in the half it could at `389eb8718b`;
  the Go copy still being
  copied at the listing stays open and the README says so (`README.md:3012-3015`).
- L-4 (README says every version directory is listed before the first lock):
  mended in the README at `ebd51a6c03`
  (`README.md:2988-3000`,
  correct against `the_prune_itself.rs:229-248` and `:410`).
- L-5 (the hidden pass keyed by id):
  mended at `83bdf672bd` (`what_the_known_locks_name.rs:511`;
  control in the
  version-directory tests,
  plus `the_prune_names_the_tool_id_a_lock_spells_when_it_leaves_a_hidden_name`).
- L-6 (a non-text `route` read as naming nothing):
  mended at `edfef1da76` for the walk and the cargo read;
  the archive read for hidden copies stays,
  named in the README.
- L-7 (one repository's prune removes another's finished tools):
  not mended,
  not decided;
  `e852af9b6a` measured it on a
  fixture and left four answers to the owner.
  Today's behaviour is under "A copy only another repository's lock names".
- L-8 (`MAX_ARRIVAL_HOPS` comment states a marker the recorded run did not make):
  mended at `78908b7076`.
  Read:
  the doc block (`arrival_marker.rs:84-119`) now says two starts,
  the same-name refusal,
  no marker of the real tool,
  and that eight is four times two as a pick;
  the control reads the file and the record
  (`shadow_identity_tests.rs:922-970`,
  the part I read).
- L-9 (limits without a measurement):
  labelled at `86617c7a9a`,
  which is not what `LQM` asks (see "Limits and waits":
  ten values still have neither);
  the three start-name constants this release added are new instances (L3).
- L-10 (the release's texts disagree about the grain):
  mended at `eb4fc62453` (`README.md:94-108` of the diff states
  both counts).
- L-11 (two runner controls could not fail):
  mended at `8f9db7f9ab`.
  Read:
  the no-deadline control counts the clock's readings and asserts fewer than ten;
  the stop control passes a clock that
  spends the bound,
  and `wait_for_the_system_to_report_it_gone` reads the bound before it asks,
  so the answer no longer
  depends on the kernel's timing.
  One comment is wrong:
  `ending_a_program_at_its_deadline_tests.rs:75-79` says the program "is never really stopped",
  and `end_the_program_at_its_deadline` begins with `child.kill()`;
  the control then kills the already killed child.
  The same real-clock shape stands in the link check's first control (L7).
- L-12 (the README's refusal list older than the code):
  mended in the README at `ebd51a6c03` (`README.md:2943-2957`).
- Nits:
  runner file over the code-line limit:
  mended by `48aa903362` for `runner.rs` (125 lines);
  the new `waiting_for_a_program.rs` is 515 lines and I did not count code lines.
  The other three stand (L13).

## Not verified

- Nothing was built,
  tested or run.
  No Rust standard library source was read:
  that `remove_dir_all` answers `NotFound` for an absent top path,
  and that
  `ExitStatus::from_raw(9)` means "ended by signal 9",
  are my knowledge,
  supported for the first by the hidden pass's own
  arm and the L-1 control.
- The README was not read end to end (4,303 lines);
  I read lines 1 to 190,
  the whole 574-line diff,
  and 940 to 1010,
  2702 to 3033 and 3770 to 3805.
- The alpha.31 round's red and green logs,
  the rounds' reports under `~/temp/agent/`,
  the measurement harnesses,
  and the
  measurements themselves (1,200 stops,
  2,000 asks,
  800 pauses,
  the 24 microsecond start-name figure) were not opened or
  retaken.
- Which tests passed in the release build;
  I opened no test log.
- Test files were read where named,
  not end to end:
  `shadow_identity_tests.rs` (507 added lines),
  `the_machine_wide_lock_that_is_not_there_tests.rs` (only lines 640 to 839),
  `tests/toolchain.rs` (lines 1090 to 1170),
  `the_version_directories_under_the_toolchain_root_tests.rs` (lines 1090 to 1254),
  `the_stand_ins_the_controls_of_a_wait_share_tests.rs`,
  `waiting_for_a_program_tests.rs` and `the_bounds_on_a_wait_tests.rs` (not opened).
- Unread test files:
  `tests/never_start_another_shadow/*` (three files),
  `toolchain/launcher_chain_tests.rs`,
  `tests/printed_remedy/a_machine_with_both_scopes_installed.rs` (the harness of the run-as-printed controls),
  `tests/printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs` (717 lines),
  the ten files of the
  crate's `doc/` other than the alpha.31 read and the bounds record,
  and `shadow_identity_tests.rs` outside lines 900 to
  970.
- Source not read whole:
  `waiting_for_a_program.rs`,
  `the_request_and_what_a_program_answers.rs`,
  `http.rs` (88 changed
  lines),
  `archive_staging.rs` beyond lines 190 to 400,
  `install_cargo.rs`,
  `cargo_git.rs`,
  the update,
  sync and exposure code,
  `manager_installs/the_removal.rs` (its record call at `:248` only).
- `<toolchain root>/bin` is not in `RESERVED_TOOL_DIRECTORIES` (`segment.rs:49-55`),
  so the walk lists it as a tool
  directory;
  I found no writer of a directory under it (the `bin` route writes files,
  `install_bin.rs`),
  and did not read
  that route closely.
- The check program (`package/repository-link/check`) was read only by `rg` for child starts.
- That a stop of the real repository-link check (a Node process) finishes inside 100 ms on a loaded host:
  not timed by
  anyone,
  as the code's own comment says.
- The other three crates' tags:
  only their blobs at `HEAD` were compared.
- Whether `/proc` is readable in the environments where the prune of M1 (a) would write the short name:
  reasoned from `Owner::here` and `this_reader`,
  which I did not read.

Finished after 2026-12-01T04:56:15-05:00 (the stamp is the last `date --iso-8601=seconds` before the closing edits) by one
same-vendor reader;
second pass of `562e4277df567a4feaf5552767ed85afcd0599c6` against
`4672011e244594a449d6a430b2ea8475e287274d`.
