Second pass (same vendor),
not an independent review

# Second pass of `monochromatic-mpm-shadow` 0.2.7-alpha.31, read on 2026-11-30

Unapproved and non-final.
One Claude Sonnet reader wrote this for the session that released the version.
The reader is of the same vendor as the code's writers,
so this is a second pass and the owner declares completion.
Everything below comes from reading,
at the tags,
with plain read-only `git` (`rev-parse`,
`log`,
`diff`,
`show`,
and `archive` of each tag's crate folders into this review folder,
which is not a checkout).
Besides `git`,
I used only tools that read and compare files (`rg`,
`sed`,
`diff`,
`cmp`,
`sha256sum`,
`tar` to unpack those exports,
`node` once to count rows of the repository's lock),
`date`,
and one `go version` (to name the Go toolchain whose source I read for L-3;
it builds nothing).
Nothing was checked out,
built,
tested or started,
and no release binary was run.
Every finding is marked "read,
not run".

A `src/toolchain/install_support.rs:<line>` below is a line of the newer release this pass read.
The round of 2026-12-01 split that file (commit `c104fd55d2`),
and each part now sits in a file of its own under `src/toolchain/install_support/`:
the artifact row of this host in `the_artifact_row_of_this_host.rs`,
the failure a run becomes in `the_failure_a_run_becomes.rs`,
the download the lock checks in `the_download_a_lock_checks.rs`,
the archive an installer unpacks in `the_archive_an_installer_unpacks.rs`,
and the execute bits of an unpacked file in `the_execute_bits_of_unpacked_files.rs`,
each part re-exported by `install_support.rs`.
No line number below moved with them.

## The two tags

- Older:
  `monochromatic-mpm-shadow-v0.2.7-alpha.30`,
  commit `44357ebd702adaf33083059d6b383c53297b3b63`.
- Newer:
  `monochromatic-mpm-shadow-v0.2.7-alpha.31`,
  commit `562e4277df567a4feaf5552767ed85afcd0599c6` (the release commit;
  `git log` printed its committer time as 2026-12-01T01:13:26Z,
  which is 2026-11-30T20:13:26-05:00).
- The seven merges between them touching the crate (`git log --first-parent --merges <older>..<newer> -- package/mpm-shadow/cli`),
  oldest first:
  - `337eb409fc` (L-6,
    M-4):
    a record of a lock read is asked before a mounted ancestor answers.
  - `2896816ee9`:
    `search-shadow` start failures (another crate's use of the shared folder;
    not read beyond its shared files).
  - `42cce17a64` (M-3,
    L-9):
    README and records,
    shadow started by a shadow,
    `prune --toolchain`.
  - `5a531df0b6`:
    the arrival marker's reader finds keyed fields by name (shared folder).
  - `a21ec7c777` (issue 6402):
    every printed remedy names the scope of its run.
  - `6f2e13b8da` (M-2,
    L-5,
    L-7,
    L-8):
    bounded wait after a kill,
    each bound's measurement beside it (touches the shared folder).
  - `ffceeec8a8` (M-1,
    L-1 to L-4):
    `prune --toolchain` lists before it reads locks,
    judges a copy by its finish,
    keeps Android copies and unknown routes.
- Files read in full at the newer tag:
  `prune_cargo/the_version_directories_under_the_toolchain_root.rs`,
  `prune_cargo/the_prune_itself.rs`,
  `prune_cargo/the_prune_itself/the_hidden_installs_it_names.rs`,
  `prune_cargo/what_the_known_locks_name.rs`,
  `prune_cargo/what_a_failed_run_says_it_removed.rs`,
  `worktrees.rs` (lines 100 to 592),
  `worktrees/the_machine_wide_lock_that_is_not_there.rs`,
  `worktrees/the_locks_this_tool_has_read.rs`,
  `worktrees/the_mounts_this_process_sees.rs`,
  `runner.rs` (lines 180 to 1300),
  `the_command_a_remedy_prints.rs`,
  `repository_link_cause.rs` (lines 150 to 290),
  `start_retry.rs` (diff and constants),
  `shadow_identity/arrival_marker.rs` and `vetted_program.rs` (diff and `arrival_stop`),
  the four copies of the shared folder,
  the earlier read,
  the bounds record,
  and the README hunks the release changed plus the passages named in "Docs" below.
  The test files named in "Tests" were read at the functions named there,
  not end to end.
- The earlier read:
  `package/mpm-shadow/cli/doc/second-pass-read-of-0.2.7-alpha.30-of-2026-11-30.md`,
  read whole first.
- The five rounds' own reports stand under `~/temp/agent/<round name>-scratch/keep/report.md`.
  I read the prune round's report (red and green lines,
  choices,
  open items),
  the bounds round's passage on its tasks and its guard-out note,
  and I looked at the tails of two red logs (`red-M-1-listing-taken-after-the-locks.log`,
  `red-L-2a-without-the-go-shape-guard.log`) and the bounds round's `m2-guard-out-run/what-was-run.txt`.
  I did not open the other logs,
  and I did not re-run anything.

## Summary

No high finding.
I traced every way `prune --toolchain` deletes a directory at the tag (cargo versions,
superseded release archives,
the new walk over the other routes' version directories,
hidden installs,
and empty crate folders) and found none that removes a copy a known lock names,
other than the snapshot window the README already concedes and a few narrow edges (L-1 to L-5) that are low.
All five fixes do what their commit messages say for the sequences the earlier read described:
of its thirteen findings,
nine are mended,
two (M-1 and L-4) are mended with small residual edges,
and two are mended only in part (M-2,
whose same defect class is still open in `repository_link_cause.rs`,
and L-8,
whose measurement claim is not backed by the run recorded for it).
The two medium findings are both of the kind "the fix did what it reached and no further":
the repository link check still waits for a killed program with no bound (M-1),
and five printed sentences still name a command with no scope word or the wrong repair in a machine-wide run,
which the control cannot see because it is a hand-made list of sites (M-2).
Twelve lows follow:
a second concurrent prune aborts on a path the first removed,
a prune killed mid-removal leaves a copy no later prune judges,
the listing snapshots names and not finish (and the README says more than that),
the hidden-install pass looks a tool up by directory name in a map keyed by id,
a few forward-compatibility and documentation edges,
and two controls that cannot fail on the behaviour they are named for.
The four copies of the shared folder are byte-identical at the tag.

## Findings by rank

Count:
high 0,
medium 2,
low 12.

### Medium

#### M-1: the repository link check still waits for its killed program with no bound

Where:
`package/mpm-shadow/cli/src/toolchain/repository_link_cause.rs:206-213` (`wait_for_check`:
`child.kill()` at `:209`,
then `child.wait()` at `:210`),
reached from `repository_link_verdict` (`:231-262`),
with `CHECK_DEADLINE` of 10 s at `:51`.

Sequence:
a launcher starts a program that lives under the repository link,
so it starts the installed check program,
whose job is to ask the drive the link points at (the doc comment at `:44-50` says the check itself waits 5 s for the drive).
The drive stalls in a way that parks the check in an uninterruptible kernel call.
At 10 s the loop sends `SIGKILL` and then blocks in `child.wait()`.
A process in that state acts on no signal until the call returns (`signal(7)` and the kernel passages quoted in `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
section "What a stop does to a program the kernel is holding"),
so the wait lasts as long as the stall,
with nothing printed,
and the launcher never starts the person's program.
This is exactly the sequence the earlier read's M-2 described for the runner;
the round mended `runner.rs` only.
The README names this check as a start outside the runner "under its own deadline" (`README.md:867-874`) and says a wait for the program itself "would be the silence the deadline exists to end" (`README.md:826-830`),
but the check's deadline ends in that wait.

New or older:
older code,
not touched by this release;
the release's own text (commit `6f2e13b8da`:
"a program that outlives its stop no longer holds mpm-shadow's wait") reads wider than what it did.

Mend:
replace the `child.wait()` with a bounded `try_wait` loop like `runner.rs:1078-1103` and let `LinkVerdict::NotReady` say the check may still be running.

Read,
not run (no stalled program can be produced on this machine,
as the bounds record itself says).

This round (2026-11-30,
the round of branch `fix/mpm-shadow-cli-alpha-31-read-no-wait-after-a-kill-is-unbounded-anywhere-and-each-bound-says-where-it-comes-from`):
**confirmed**,
and mended at `ad36cd14a7`.
The wait after the stop now asks the system whether the program has gone,
for at most `THE_BOUND_ON_ENDING_THE_CHECK`,
which is the runner's own `THE_BOUND_ON_ENDING_A_PROGRAM` (100 ms,
17 times the slowest of the 1,200 stops measured on 2026-11-30),
and when that bound runs out the sentence says the check may still be in the process table ("so it may still be in the process table and ends when that call does").
`wait_for_check` reads its clock from a parameter,
and `repository_link_verdict_with_the_clock_given` hands it the process clock,
so the one state this machine cannot produce is a control instead.
Control `a_check_the_system_does_not_report_gone_is_not_waited_for`:
with the released `child.wait()` put back in place of the bound it fails with "the sentence says the check program may still be running:
the repository link check did not answer within 0.1 s,
so the state of the repository is unknown",
and it passes with the bound in place.
A second control,
`a_check_the_stop_ends_is_reported_as_a_check_that_did_not_answer`,
holds the other direction:
a check the stop ends says nothing about a program that is still there.
Every `kill` followed by a `wait` in the crate was found with `rg` over `\bkill\b` and `\.wait\(\)|try_wait`,
and the rest are named in the round's report:
the shim's wait for the real `mpm`,
which is not after a kill and has no bound by the owner's choice,
and the reaps a control makes of its own stand-in.

#### M-2: five printed sentences still name a command with no scope word, or the wrong repair, in a machine-wide run, and the control cannot see them

Where:

- `package/mpm-shadow/cli/src/toolchain/manager_installs/the_sentences.rs:598-603`:
  "`mpm-shadow install` removes them once `rustup show` answers".
  The function takes no scope;
  `install`,
  `list` and `prune --managers` print it in either scope when rustup's host tuple cannot be read.
- `package/mpm-shadow/cli/src/toolchain/observe/what_a_rustup_components_row_holds.rs:266-272`:
  "run `rustup toolchain install <channel>`,
  then `mpm-shadow install` again",
  printed for a `rustup-components` row in either scope.
- `package/mpm-shadow/cli/src/toolchain/launcher_chain.rs:70, 78, 92`:
  "running `mpm install` in the tree writes it again",
  printed by any launcher (`launcher/starting_it.rs:306` is the one caller),
  including a machine-global launcher,
  whose record `mpm-shadow install -g` writes and whose `mpm` is the real one that "refuses `-g`" (`README.md:2605-2606`).
  Compare `launcher_current_link.rs:236-258`,
  which does choose by scope.

Sequence:
in a shell with a machine-global plan,
`mpm-shadow list -g` (or `install -g`,
or `prune --managers --global`) prints the first or second sentence;
the person pastes `mpm-shadow install` in a shell outside any checkout;
it exits 2 with `no toolchain.plan.jsonc in <dir> or any parent directory; run mpm-shadow inside the repository, set MONOCHROMATIC_WORKTREE_ROOT, or use --global`,
which is the second refusal issue 6402 reported.
For the third group,
a machine-global launcher whose records lead in a circle names `mpm install` "in the tree",
and no tree owns that record.

Why nothing caught it:
`tests/printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs` holds 22 named tests (`:274-672`),
one per site somebody listed;
a printed site nobody listed is invisible to it.
`README.md:943` says "Every sentence a refusal prints names a command a person is meant to paste,
and that command names the scope of the run that printed it".
Nothing mechanical (for example a source scan for `mpm-shadow <verb>` text outside `the_command_a_remedy_prints.rs`) holds that claim.

New or older:
the `rustup-components` sentence arrived with alpha.30 (`0ca3635369`) while the branch was open;
the other two groups are older;
the release's claim that every remedy is covered is what is unmet.

Mend:
route the three sites through `the_command(scope, ...)` (the launcher needs its record's scope) and add a control that scans the source for command spellings outside that one function.

Read,
not run.

### What the round of 2026-12-01 did with M-2

Unapproved and non-final;
the owner declares completion.
The round is `fix/mpm-shadow-cli-alpha-31-read-every-printed-command-carries-its-runs-scope-held-by-a-list-taken-from-the-source-and-the-readme-says-what-prune-refuses`.
The finding is confirmed;
it is also wider by one site:
`old_copies::precondition_reason` printed an upgrade hint naming this tree's lock
and `mpm update <tool id>` from `install --global` as well,
which the scan below found and this round mended.
All six sentences now take their scope from the run that prints them.
`the_host_tuple_could_not_be_read_sentence` takes a `ScopeKind`,
through `the_line_for_a_question_that_could_not_be_read` and `the_notice`.
`what_a_rustup_components_row_holds` builds the install from `ctx.scope.kind`.
`launcher_chain::chain_problem` takes the repair sentence its caller builds,
which `repair_command(record.scope, &record.lock_file)` words for that record's scope,
so a machine-global launcher names `mpm-shadow install -g`.
`old_copies::precondition_reason` names the machine's global lock
and `mpm-shadow update -g` in a machine-wide run.
`the_command_a_remedy_prints` gained `the_command_in_a_checkout` and `TREE_PROGRAM_NAME`,
so a checkout's `mpm` and the machine's `mpm-shadow` are spelled in that one file.

The control the mend asked for is `tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`.
It takes its sites from the source and not from a list somebody made.
It reads every `.rs` file of `src`,
joins a string a line continuation splits,
skips comment lines and the crate's `*_tests.rs` modules,
and every backticked command it finds must be one of two things:
one built from the scope of its run,
or a site that file lists with the reason its own spelling is right
and with a count of how often the source writes it.
A sentence added anywhere fails it by file and line;
an entry left behind fails it too.
Its own sample shows the reader reporting a new sentence at its line,
which is what makes the control's silence worth anything.
It also fails if the walk reads too few files or skips too few test modules.

Red on 2026-12-01,
kept in that round's `keep/red-M-2-host-tuple.log` and `keep/red-M-2-components.log`.
With the host-tuple site put back to `mpm-shadow install`,
`a_run_that_could_not_read_the_host_tuple_prints_a_command_that_runs_where_it_is_pasted` fails,
naming `the machine-wide sentence names the machine-wide command: mpm-shadow install`.
With the components site put back,
`a_components_row_whose_toolchain_is_not_installed_prints_a_command_that_runs_where_it_is_pasted` fails,
naming `must not be refused for want of a scope: mpm-shadow: no toolchain.plan.jsonc in`,
and the refusal behind it is the one issue 6402 reported.
With `chain_problem` put back to printing its own words,
`the_refusal_names_the_repair_command_its_caller_gave_in_both_scopes` fails on the whole refusal,
which ends `(running `mpm install` in the tree writes it again)` (`keep/red-M-2-launcher.log`).
Green after,
in the three controls of `the_commands_of_a_machine_wide_sentence_run_outside_every_checkout.rs`:
each sentence's command was pasted in a fresh shell outside every checkout
over the disposable home of `a_machine_with_both_scopes_installed`.
The launcher's two arms are held by
`launcher_chain_tests::the_refusal_names_the_repair_command_its_caller_gave_in_both_scopes`
and by `a_launchers_repair_names_the_install_of_its_own_scope` in the per-site suite.

The components row's own install step fails on this host,
so that control holds that the pasted command reaches the machine-wide plan
and is not refused for want of a scope,
and not that it exits 0;
the round's report says so.
Two listed sites stay as they were,
each with its reason in the list.
The `--help` texts in `cli.rs` and `shadow_notice.rs` and `verb_grammar.rs` describe an invocation
and tell nobody to paste a repair.
`start_failure/cause_and_remedy.rs`'s `mpm install` is a shadow found where the real `mpm` runs,
which only a checkout puts there,
so its words name that tree and its shim has read no scope to name.
What is not held:
an entry in the per-site tests of `every_sentence_names_the_scope_of_the_run_that_prints_it.rs`,
which hold none of these sites,
because each builder is not public API;
the end-to-end runs hold them instead.
The README's passage on the scope word now names this control and the three run-as-printed ones.

### The machine-wide arm of the old-copy upgrade sentence, held on 2026-12-01

Unapproved and non-final;
the owner declares completion.
The round above mended `old_copies::precondition_reason`,
and its report said the machine-wide arm of that sentence had no control that exercises it:
the source scan found the old text and failed without the mend,
and the choice of scope rested on reading.
This section records the controls that close that gap.

**Every branch of the arm from the source.**
The function is `src/toolchain/old_copies.rs:218-274`.
It takes the run's `ScopeKind`.
It returns the reason a copy is kept,
or nothing,
which lets the plan move the links.

- `:226-231` the entry is a symbolic link.
  Held by `a_symbolic_link_in_the_cargo_bin_directory_is_kept_as_it_is`.
- `:232-238` the tool's own install failed in this run.
  Held by `a_tool_whose_install_failed_in_this_run_keeps_its_old_copy_even_when_an_older_managed_one_exists`
  and by `a_failed_install_of_a_newer_version_leaves_the_old_copy_and_its_links_even_beside_an_older_managed_copy`.
- `:239-244` no finished managed copy exists.
  Held by `with_no_finished_managed_copy_the_old_one_and_every_link_to_it_stay_as_they_are`
  and by `an_unfinished_managed_install_behind_current_is_not_a_managed_copy`.
- `:245-272` cargo's record puts the old copy above the managed one.
  This is the only branch whose words differ by scope.
  The repository arm at `:260` is held by these two tests:
  `a_record_that_says_the_old_copy_is_newer_than_the_managed_one_keeps_it`
  and `a_record_newer_than_the_managed_copy_by_the_alpha_number_read_as_a_number_keeps_the_old_copy`.
  The machine-wide arm at `:261-264` says "this machine's global lock",
  names `` `mpm-shadow update -g <tool id>` ``,
  and had no test in any scope before this round.
- `:273` nothing to keep.
  The plan moves the links,
  and the copy stays for the reason `scan_reasons` gives,
  which in a machine-wide run is always the checkout one (`old_copy_places.rs:189-193`).
  The repository side is held by
  `install_moves_every_link_to_the_managed_copy_then_removes_the_old_one_and_a_second_run_does_nothing`.
  The machine-wide side had no end-to-end control either.

**The controls added at commit `04b84dc84c`** (`2026-12-01T04:43:40-05:00`),
in `package/mpm-shadow/cli/tests/old_copies/`.
Each runs the built binary in a directory outside every checkout,
over a disposable home whose machine plan and lock the fixture writes.
The fixture's own methods are `write_the_machines_plan_and_lock`,
`write_cargo_record`
and `run_global`,
in `tests/old_copies.rs`.

- `a_machine_wide_run_names_the_machines_lock_for_a_copy_its_record_says_is_newer`
  (`a_machine_wide_run_names_the_machines_lock_and_keeps_the_copy.rs`).
  A record at `0.4.6` over a managed `0.4.5`.
  `install --global --frozen-lockfile` exits 0.
  It prints the whole reason quoted below,
  and names neither "this tree's lock" nor the checkout's `mpm update` command anywhere in its report.
  The copy and `~/.local/bin/git` are where they were.
- `a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank_the_managed_copy`
  (`a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank.rs`).
  The same home with a record that ties the managed version,
  and again with no record at all.
  No upgrade is named in either.
  `~/.local/bin/git` names `<managed root>/current/bin/cli-git-native`,
  and the copy stays with the sentence about the checkouts.
  The two runs differ in one file,
  so together they hold that the sentence is decided by the comparison.
- `a_machine_wide_listing_names_the_same_lock_and_changes_nothing`
  (`a_machine_wide_listing_names_the_same_lock_and_changes_nothing.rs`).
  `list --global` reaches the same branch through `preview_lines`.
  It prints `toolchain list: warning: old copy <path> of <id> stays:` with the machine's words,
  exits 0,
  and leaves the copy,
  the link and the machine's lock byte for byte as they were.

The sentence the first control reads:

```text
cargo's record says it is monochromatic-git-policy-cli 0.4.6, newer than the managed 0.4.5; upgrade this machine's global lock with `mpm-shadow update -g cargo:monochromatic-git-policy-cli` so the newest copy is the managed one
```

The controls were shown red twice,
over the six tests of `tests/old_copies`.
With the machine-wide arm put back to `("this tree's lock", the_command_in_a_checkout("update", &word))`,
which is the text alpha.31 printed,
the two controls that read the sentence fail and print the checkout's words:

```text
upgrade this tree's lock with `mpm update cargo:monochromatic-git-policy-cli` so the newest copy is the managed one
```

The control whose record only ties the managed version passes there,
because what it holds is that no upgrade is named at all.
`cargo` also warns `unused import: the_command` there,
which is the mend taken back out.

With the comparison made `!= Ordering::Less`,
so that a tie fires the branch,
only the second control fails.
It prints the tie it should not have judged and leaves the link where it was:

```text
cargo's record says it is monochromatic-git-policy-cli 0.4.5, newer than the managed 0.4.5
```

Green after both,
with the source restored from `04b84dc84c`:
`6 tests run: 6 passed` over `tests/old_copies`,
and `1319 tests run: 1319 passed, 6 skipped` over the crate's 14 test binaries,
from `cargo nextest run --release` through `mise run //package/mpm-shadow/cli:test`.
The README's "When a copy stays" bullet and its passage on the scope word now name both arms and these controls.

What the controls do not hold,
and what a separate run of the built binary says about it.
The sentence claims that the command it prints makes the newest copy the managed one.
No control holds that claim,
and a run outside the tests says it is not the whole story.
Over a disposable home laid out the same way,
with a signed machine lock,
`mpm-shadow install --global --frozen-lockfile` printed the sentence.
The command it names,
pasted as printed in that home's shell,
exited 0 with:

```text
pinned    cargo:monochromatic-git-policy-cli
toolchain update: toolchain.lock.json is already current
```

The plan still asks for the version the lock pins,
so the paste pins the row and moves nothing.
Moving the lock to `0.4.6` would then need that version installed,
and the built program cannot reach a registry here:
the application firewall refuses a program built in a worktree any outside connection.
The sentence's own promise is therefore left open.
It is the checkout arm's promise too,
which the round above kept as it was.
That the command's scope word is right rests on the source scan
(`every_command_the_source_prints_is_a_listed_site.rs`),
which reads the two builders and no literal.

### Low

#### L-1: a second concurrent prune aborts on a directory the first already removed

Where:
`the_version_directories_under_the_toolchain_root.rs:433-435`,
`the_prune_itself.rs:365-367` (cargo) and `:192-194` (release archives):
`fs::remove_dir_all(&path)` errors are all turned into `partly_removed(...)`.
The hidden-install pass in the same run tolerates `ErrorKind::NotFound` (`the_hidden_installs_it_names.rs:323`),
which is the repository's own evidence that the call answers it.

Sequence:
two `prune --toolchain` runs (a person and a scheduled one,
or two terminals) read the same locks and plan the same copy.
The first deletes it.
The second's finish check still saw the marker,
then its `remove_dir_all` meets a path that is gone and fails with "cannot remove <dir>:
No such file or directory;
part of it may be gone,
and already removed:
...",
exits non-zero,
and does not reach its remaining deletions.
Nothing is lost;
the message is wrong about "part of it",
and the run stops early.

New or older:
the walk is from alpha.30;
the cargo and archive passes are older.
Mend:
treat `NotFound` at the top path as already removed (record the path,
go on),
as the hidden pass does.
Read,
not run;
the Rust standard library behaviour for an absent top path is from my knowledge of it and from the hidden pass's own handling (see "Not verified").

##### This round on L-1, 2026-11-30T21:37:08-05:00: confirmed, mended at all three removal sites, one control

Unapproved and non-final;
the owner declares completion.
**Confirmed by a control that fails on the code this round started from**:
`a_version_another_prune_removed_before_this_one_reached_it_is_no_failure`
(`src/toolchain/prune_cargo_tests.rs`) plants two versions no lock names and removes the first one at the worktree
listing,
which is after this run listed what is installed and before its deletions.
Before the change the run stopped on it and never reached the second version:

```text
a path another run already took is no failure: ToolchainError { kind: Failure, message: "cannot remove …/toolchain/cargo/fastmod/0.2.0: No such file or directory (os error 2); part of it may be gone" }
```

The log is `red-L-1-a-copy-another-run-removed.log` in this round's scratch folder,
which expires.
After the change the run ends 0,
deletes the copy it still has,
and reports that one only.

**The control needed L-3's mend first,
and that is a fact about this finding and not about the fix**:
the walk's copy had to pass its finish check at judging time to reach the removal at all,
so a copy taken by the other run before the
judging was skipped in silence and the failure the finding describes could not be built.
With the listing-time read in place the copy is judged from what it showed when the run listed it,
the removal then meets the gone path,
and the state is deterministic instead of a race.

**The mend is one helper,
`remove_a_version_directory`** in `what_a_failed_run_says_it_removed.rs`,
used by the cargo versions,
the release archives and the version directories of the other routes:
a `NotFound` at the top path is the state the other run left,
the run goes on,
and the path is **not** counted as this run's deletion,
because the report a person reads says what this run did.
That is narrower than the finding's "record the path":
a line reading `deleted <path>` about a copy another run deleted would be a false claim,
and a run that took no copy prints the `nothing to delete under …` line instead.
The line for a removal that fails for another reason is unchanged (`partly_removed`,
which names the path and says part of it may be gone).

**Sites without a control,
and why**:
the walk's and the archive pass's `NotFound` arm need the copy to vanish between their last read of it and the removal,
which is one instant and not a state a fixture can pose without a seam;
only the cargo pass reads what is installed before the locks,
so only it has a state to build.
The arm is the same three lines in all three places,
held by that one control.

#### L-2: a prune killed in the middle of a removal leaves a copy no later prune judges

Where:
`the_version_directories_under_the_toolchain_root.rs:244-311` (`the_copy_finished`) and `:433`.

Sequence:
the repository's standing expectation is that a process can be killed at any instruction.
A prune killed inside `remove_dir_all` of an unnamed archive or Git copy leaves part of its tree.
If the completion marker was already unlinked,
`has_complete_marker` is false (`:274`) and the Go shape needs the `bin` directory to be the whole copy (`:290-292`),
so the copy is "not finished" for every later run and stays for ever,
with no line anywhere that it is half removed.
If the marker is still there and the declared program is gone,
`is_finished` answers false for a copy whose tool some lock names,
and true for one no lock names (no program to look for).
Harmless to any install;
it is disk that only a person's hand frees,
and the README says such copies stay (`README.md:2860-2865`) without naming this origin.

New or older:
new in this release's shape rule (alpha.30 judged any `bin`-bearing copy).
Mend:
have `prune` move a copy to a hidden name (rename,
atomic) before it removes it,
so a kill leaves a name the hidden pass already judges.
Read,
not run.

##### This round on L-2, 2026-11-30T21:58:50-05:00: confirmed, mended with the finding's own rename, two controls

Unapproved and non-final;
the owner declares completion.

**The state as a fixture,
and what happened before**:
a Go copy no lock names,
whose removal this run cannot finish
because a directory inside its `bin` is one this account may not write.
Before the change the run unlinked part of the tree where it stood and the failure named the version directory:

```text
the version's name holds no half-removed tree: cannot remove …/toolchain/goserve/1.0.0: Permission denied (os error 13); part of it may be gone
```

That version directory,
with no completion marker and not the `bin`-alone shape,
is what no later run judges:
the listing reads it,
`the_copy_finished` answers false,
and the pass over hidden names never sees a name that does not start with a dot.
The log is `red-L-2-guard-out-rename-removed.log` in this round's scratch folder,
which expires.

**What happens after**:
`prune --toolchain` renames the copy to
`<tool id>/.<version>.removing.<process id>.<start>.<namespace>.<boot>` and only then unlinks anything inside it,
so a run killed at any instruction leaves that name.
The pass over hidden names removes a name whose run has ended,
**whatever the known locks say**,
because a copy under that purpose was already decided against;
and it prints one line
for a name whose run cannot be judged:

```text
mpm-shadow: left <path>: the run that moved it aside to remove it cannot be judged, so it is not removed; the next `prune --toolchain` in this process namespace, or after a reboot, removes it, and deleting it by hand loses whatever that name holds
```

**Controls** (all in `src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs` and
`tests/toolchain.rs`):

- `a_removal_this_run_cannot_finish_leaves_the_copy_under_a_name_the_next_run_judges`:
  the failing removal above,
  after
  which the version's name is gone,
  the `removing` name holds the remains,
  and the failure names it.
  Fails with the rename taken out (the red log above).
- `a_copy_a_prune_moved_aside_is_removed_by_the_next_run_whatever_the_locks_name`:
  a finished,
  vouched copy of a version a lock names under that purpose,
  and a half-removed one,
  both removed by the next run.
- `the_prune_says_which_run_removes_a_copy_it_moved_aside_and_could_not_judge` (`tests/toolchain.rs`):
  the one line,
  read from the real binary's standard error,
  for a name an earlier shape wrote,
  which no run can judge.

The purpose is a fourth value of `Holds` (`archive_staging`,
`holds_of`),
so every reader of a hidden name knows it,
no install publishes such a copy (`may_be_published` answers false for it),
and an install's own recovery removes a half-removed one when it installs that tool.

**What is left open by this mend**:
an install in another process namespace,
or a name an earlier release wrote,
is never judged by a later run either,
and such a copy now waits under the `removing` name for a person,
which its line says.
A finished copy under that purpose is left where it is by an install that recovers another version's copies,
and a later `prune --toolchain` removes it.

#### L-3: the listing snapshots names, not finish, and the Go route's finish proof is an executable that a running `go install` shows

Where:
`the_version_directories_under_the_toolchain_root.rs:105-147` (the listing keeps `name`,
`directory`,
`versions` only),
`:301-310` (Go finish),
`:430` (finish read at judging time);
`install_managers.rs:275-312` (`install_go_install` creates `<root>/<id>/<version>/bin` first,
then runs `go install`,
which "is waited for however long it needs").

Sequence:
the Go route's version directory exists from the start of its install,
so a Go install running at listing time is in the listing.
Its finish is read later,
after the locks are read.
If that install finishes between the listing and the judging,
or if `go` is mid-copy,
the copy is judged finished and removed when no known lock names it.
With no declared programs,
`any_executable_in(bin)` (`:165-182`) is satisfied by any file with an execute bit.
Go's own source on this machine (`go1.27.4`,
`cmd/go/internal/work/shell.go:162` and `:213`) creates `<target>-go-tmp-umask` with the target's mode in the destination folder and opens the target itself with `O_TRUNC` while it copies,
so both a probe file and a half-written program carry the bit.
Because a tree's lock is written before its install runs,
the install in that sequence belongs to a tree whose lock this run does not know (another repository,
a clone not given with `--lock`),
which this prune deletes from anyway;
what it adds is that an install in progress is cut.
The README says otherwise:
"a version that arrives after that listing,
which is any concurrent install,
is never in the plan" (`README.md:2853-2857`) and "a version an install finished after the listing ... [is] kept" (`README.md:2864`);
the command's line says "arrived" (`the_prune_command.rs:128-134`).
Both are true of the archive and `cargo-git` routes (hidden name,
then rename:
`install_archive.rs:439-472`,
`install_cargo.rs:246-282`) and not of the Go route.
The test `a_copy_that_arrives_while_the_locks_are_read_is_not_in_the_plan` plants a copy that arrives,
not one that finishes.

New or older:
older route code,
the README sentence is new in this release.
Mend:
record each listed version's finish state at listing time and judge only copies whose finish was already showing then (or say in the README that the Go route's judging is by the state at judging time).
Read,
not run.

##### This round on L-3, 2026-11-30T21:37:08-05:00: confirmed in part, and the mend is the finding's first form

Unapproved and non-final;
the owner declares completion.
**Confirmed by a control that fails with the mend taken out**:
`a_copy_that_finishes_while_the_locks_are_read_is_not_in_the_plan`
(`src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs`) plants what a `go install` has on disk
while it runs (`<toolchain root>/goserve/1.0.0/bin` and no program),
and writes the program at the worktree listing,
which is after this run listed the versions and before it judges them.
With the mend in place the plan is empty and the control passes.
With the listing-time read taken out of the judgement
(`green-L-3-snapshot-walk-tests.log`,
then `red-L-3-guard-out-snapshot-removed.log` in this round's scratch folder,
which expires) the dry run lists the copy:

```text
a copy whose finish arrived after the listing is not in the plan: ["…/toolchain/goserve/1.0.0"]
```

**What is mended**:
the listing now keeps,
for each version directory,
the three reads a route's finish is written by
(the Android route's `cmdline-tools/<version>`,
the completion marker,
whether the copy is `bin` alone,
and the names of the executable files in that `bin`),
and a copy is judged only when its finish showed **both** at the listing and at the judging.
The second read is the one the code already made,
so no copy this run deletes can be one whose finish appeared only later,
and a copy whose marker or `bin` is gone by judging time (an install replacing it) is still kept.
Full suite after the change and after `origin/main` was merged:
1,280 tests run,
1,280 passed,
6 skipped (`green-L-3-and-L-1-full-suite-1280-tests.log`).

**What remains,
and it is the half this mend cannot close**:
a `go install` that is *still copying its program at the
listing moment* shows the target with its final mode and the execute bit,
because Go opens the target itself and writes into it (`cmd/go/internal/work/shell.go`,
read at `go1.27.4` on this machine at `:162` and `:213`,
not run).
A listing-time read and a judging-time read of such a copy agree that an executable is there,
so the copy is judged finished and removed.
Nothing readable on disk tells that state from a finished copy,
so this round did not pretend to close it:
the README bullet that says a Go copy is finished by the programs `go` wrote now also says the shape is read twice,
and the residual is what the finding's own sequence names ("or if `go` is mid-copy").
A person who wants that half closed too needs a rule of a different kind,
for example an install writing a record of its own process into the version directory,
which is a change to the `go-install` route and not to this verb.

Not verified:
no real `go install` was run,
so the overserving claim rests on the installed Go source and not on a capture.
L-4's README sentence (which passes list after the locks) is not this finding and is left as it stands.

#### L-4: the README says every version directory the run judges is listed before the first lock is read; two passes list after

Where:
`README.md:2853-2857` against `the_prune_itself.rs:179` (`prune_archives` calls `present_archive_versions` after the locks and after the cargo deletions) and `the_hidden_installs_it_names.rs:265-266` (`hidden_siblings(directory)` per tool,
after the locks).

Sequence:
a release archive of this repository that a lock names is judged from a listing made after the lock snapshot,
so a version that arrives after the run's first listing is in that pass's plan.
That pass's rule (everything older than the newest finished version goes) does not use the lock for any version,
so the harm is nil;
the sentence is wrong as written.
Mend:
say "the cargo versions and the version directories of the other routes are listed before the first lock is read".
New:
the sentence was rewritten in this release (`ffceeec8a8`).
Read,
not run.

### What the round of 2026-12-01 did with L-4

Unapproved and non-final.
Confirmed against the source and mended in the README.
The round is the one named under M-2.
`the_prune_itself.rs:222` lists the cargo versions
and `:236` lists every tool directory's versions,
both before `known_locks` at `:241`.
`prune_archives` lists the release archives of this repository itself
through `present_archive_versions` (`the_prune_itself.rs:179`),
after the locks and after the cargo deletions.
`prune_hidden_siblings` reads each listed tool directory again for the hidden names an install left,
through `hidden_siblings` at `the_hidden_installs_it_names.rs:265-266`,
which is a second read after the locks,
and it is a read of hidden names and not of version directories:
this review's second site stands.
The passage now says the `cargo` versions and every tool directory's versions are listed before the first lock is read,
which is the whole of what the run judges as a version directory.
It also says a release archive of this repository is listed inside the pass that judges it,
after the locks.
`plan_archive_prune` keeps a version newer than the newest finished one
and removes one older than that
(`published_archive/what_a_lock_names.rs:253-281`).
Not run,
and the report says so:
no invocation can observe the order of two listings inside one run,
so these words rest on the source.
#### L-5: the hidden-install pass looks a tool up by directory name in a map keyed by tool id

Where:
`the_hidden_installs_it_names.rs:262-268` (`for tool in listed`,
`let id = &tool.name` which is the directory name,
then `every.get(id)`),
against `published_archive/what_a_lock_names.rs:~176-200` (`every_archive_named` keys by the lock's raw id) and `what_the_known_locks_name.rs:461-465`.

Sequence:
for a tool whose id `install_dir_name` rewrites (`:`,
`/`,
`@`:
eight of the eighteen `archive` rows in this repository's own lock at the tag,
for example `cargo:monochromatic-lint` and `cargo:monochromatic-git-policy-cli`;
counted by reading `toolchain.lock.json` at the tag),
the lookup misses,
so `named_version` is false and `first_bin` is empty.
A hidden,
finished,
vouched copy whose installer is gone,
of a version a lock names,
is then removed (`:309-335`),
although the README says such a copy is kept ("one that version's own install publishes or removes",
`README.md:2768-2773`).
The cost is one download and unpack on the next install.
The "left ..." lines for names it cannot judge also print the directory name as the tool id.
No test builds a hidden copy for a rewritten id (the hidden-install tests in `tests/toolchain.rs` use `fixtool`).

New or older:
older (the pass was written against `tool_directories`,
whose doc says "the tool id its name is").
Mend:
key the lookup by `install_dir_name(id)` or carry the id in the listing.
Read,
not run.

##### This round on L-5, 2026-11-30T21:10:26-05:00: confirmed, mended, with two controls

Unapproved and non-final;
the owner declares completion.
**Confirmed by a control that fails on the code this round started from**:
`a_hidden_copy_of_a_named_version_stays_when_the_lock_spells_the_tool_id_differently`
(`src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs`) plants a hidden,
finished,
vouched copy of
`0.5.2-alpha.31` in `<toolchain root>/cargo-monochromatic-lint` for a lock row whose id is `cargo:monochromatic-lint`,
under a name whose installer ended (a made-up boot id,
so the pass acts on it),
and asks the prune for nothing.
Before the change its dry run listed that copy for deletion:

```text
a dry run removes nothing: ["/home/user/.cargo/build/…/test-scratch/.tmpnDe4Ov/home/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-lint/.0.5.2-alpha.31.staging.42.100.7.00000000-0000-4000-8000-000000000000"]
```

The log of that run is `red-L-5-hidden-copy-of-a-named-version.log` in this round's scratch folder,
which expires.
After the change the same control passes,
beside the eighteen controls of that file
(`green-L-5-walk-and-hidden-tests.log`,
same folder:
19 tests run,
19 passed).

The count the finding rests on is re-measured here and is right:
of the eighteen `archive` rows of this repository's own lock (`toolchain.lock.json` at `de75b5b53c`),
eight carry an id that `install_dir_name` rewrites
(`cargo:monochromatic-lint`,
`cargo:monochromatic-git-policy-cli`,
`cargo:monochromatic-cargo-shadow`,
`cargo:monochromatic-pnpm-shadow`,
`cargo:monochromatic-search-shadow`,
`cargo:monochromatic-file-enforcer-cli`,
`cargo:monochromatic-nested-wayland-session`,
and `conda:bubblewrap`).
The command was a `node --input-type=module` one-liner that read the lock and applied the same rewrite
(`:`,
`/`,
`@` and every other non-name character to one `-`) to each id:
it printed `rows 67`,
`archive: 18` and `rewritten ids 35`,
and each `archive` row with its directory name.

The mend is the finding's first form:
`NamedByTheLocks.every_archive` is now keyed by the directory name
(`named_by_all` re-keys each row with `install_dir_name`),
because that is the name the pass over hidden names stands at.
`NamedArchive` gained `ids`,
the spellings a known lock writes for the copies under one directory name,
so a line about a directory prints the tool id a person can look up in a plan and not the directory's own name
(the second half of the finding).
A control for that line is in `tests/toolchain.rs`:
`the_prune_names_the_tool_id_a_lock_spells_when_it_leaves_a_hidden_name`.

The guard for this mend is the control itself:
put `every_archive.entry(id)` back and it fails as above.
Not verified:
no real toolchain root was read or changed,
so what a person's `cargo-monochromatic-lint` directory holds is not measured;
the fixture builds the state the install leaves.

#### L-6: a lock row whose `route` is present and not text is read as naming nothing

Where:
`what_the_known_locks_name.rs:294-301` (`entry.get("route").and_then(Value::as_str)`,
then `spelled_route.is_some()` decides the unknown-route keep),
and the same read in `named_versions` (`:106`) and `every_archive_named`.

Sequence:
the L-4 mend keeps the directory of a row whose route is spelled and unknown.
A row whose `route` is an object or a number (a later lock format that changes the field's shape) is read as no route,
and the copies it names are judged as if no lock named them.
The round chose this on purpose ("no route rather than a route this build does not know",
its report,
"Choices",
item 2),
and no such format exists.
Speculative;
recorded so the next format change checks it.
Mend:
treat a present `route` that is not text as unknown.
Read,
not run.

##### This round on L-6, 2026-11-30T21:58:50-05:00: confirmed by reading and by two controls, mended as a keep

Unapproved and non-final;
the owner declares completion.

The reading is right and the state is buildable without inventing a lock writer:
a row whose `route` is an object is what a later format could write,
and the two reads split the damage.

**The state as a fixture,
and what happened before**:
the scope's own lock holds one row whose `route` is `{"kind": "a-route-of-a-later-release"}`.
Before the change the walk judged the directory that row names as one no lock
names and deleted the finished copy in it,
and the cargo read skipped the row and planned every version of the crate it names:

```text
["…/toolchain/newroute-tool/1.0.0"]
["…/toolchain/cargo/fd-find/1.1.0"]
```

Both reds are in `red-L-6-guard-out-both-mends-removed.log` in this round's scratch folder,
which expires.

**What happens after**:
a `route` that is present and not text is read as a route this build does not know.
The walk keeps the directory it names (`unknown_route_directories`),
and the cargo read keeps the version that row names under the crate it names,
because a version kept costs a directory and a version removed costs an install.

**Controls**:
`a_row_whose_route_is_not_text_keeps_its_directory`
(`src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs`) and
`a_lock_row_whose_route_is_not_text_keeps_the_crate_version_it_names` (`src/toolchain/prune_cargo_tests.rs`),
both green in `green-L-6-both-controls.log` and both red with the two mends taken out (the log above).

**One residual,
recorded and not mended**:
`every_archive_named` still reads a non-text `route` as no archive row,
so a hidden copy of a tool a later format would name as an archive is judged unnamed and removed,
at the cost of one download.
Closing that has no keep to write,
because the pass over hidden names keeps a copy only for a version a lock names,
and a row this build cannot place does not name a version to it.

#### L-7: the shared toolchain root means one repository's prune removes another repository's finished tools, and the new routes widen that

Where:
`scope.rs:281-290` (the repository scope's root is `<data home>/monochromatic-dev/toolchain`,
one per account),
`the_prune_itself.rs:241` (`known_locks` reads this repository's worktrees,
the machine-wide lock and `--lock` files),
`the_version_directories_under_the_toolchain_root.rs:392-416` (a directory no lock names has every finished version judged).

Sequence:
repository A's `prune --toolchain` runs on an account where repository B's tools are installed in the same root;
B's lock is not among the known locks,
so B's finished archive,
Go and Git copies go;
B's links dangle until B's next `install`.
`README.md:2847` says "A `--lock` is the only way to protect a tree that git does not list",
and the new bullet for the other routes (`README.md:2788-2794`) does not repeat it;
a real run prints no warning,
only `--dry-run` shows what goes.
Before alpha.30 this reached cargo crates,
which `cargo binstall` fetches again quickly;
the new routes reach archives that are downloaded and Go and Git builds that are compiled.
Documented,
older,
and a design choice;
recorded as the largest remaining cost of a wrong answer.
Mend:
when the root holds a tool directory no known lock names at all,
say so in the output (or require `--lock`) before it deletes.
Read,
not run.

##### This round on L-7, 2026-11-30T22:06:32-05:00: confirmed and measured, not decided

Unapproved and non-final;
the owner declares completion.
L-7 is a documented choice and is not this round's to decide,
so nothing here changes the behaviour.
**Measured on a fixture**,
with the release binary and a disposable home,
in one account-wide toolchain root holding a
checkout A's finished copies (named by A's lock) and a repository B's (named only by B's lock,
which the run never reads):

- A's `prune --toolchain` deleted four of B's copies,
  on four routes:
  `cargo-binstall` 3,000,072 bytes,
  `archive` 2,000,082,
  `cargo-git` 4,000,028 and `go-install` 5,000,000.
- That is 14,000,182 bytes of a 23,000,265-byte root.
- The routes alpha.30 added reach 11,000,110 of those bytes in three copies;
  the `cargo-binstall` copy is the reach the verb had before.
- A's own copies stayed,
  and so did B's `android-sdk` copy,
  which no shape judges.
- Before the run the dry run prints the same four paths,
  which is the only warning a person gets.

The whole measurement,
with the commands and their output,
is kept beside this round's report in its scratch folder
(`what-a-prune-of-one-repository-removes-from-the-shared-toolchain-root-2026-11-30.txt`),
which expires.

**The question it leaves,
and what each answer would do** (the owner's,
not this round's):

1.  Say it in the output and delete:
    a run whose toolchain root holds a tool directory no known lock names prints one line before it deletes,
    naming the directory and the `--lock` flag.
    A person then sees the state;
    a scheduled run still deletes B's copies unless B's lock is given.
    This is the finding's own mend and costs one sentence and one line of output per such directory.
2.  Refuse the run until `--lock` names something that does:
    `prune --toolchain` refuses when it would delete a directory no known lock names,
    and the refusal says which directory and which flag.
    That closes the wrong answer entirely and makes the verb refuse in the ordinary case of a tool directory whose rows
    left every lock,
    which is the cleanup the verb exists for;
    a person then removes that directory by hand or passes `--lock`.
3.  Keep the root private to one repository:
    a root per checkout (or per `MONOCHROMATIC_WORKTREE_ROOT`),
    so no run can reach another repository's copies.
    That ends the class of wrong answers,
    and it changes the layout every installed tool lives at:
    every tool becomes one copy per checkout,
    and a machine with several checkouts downloads and builds each tool once per checkout.
4.  Keep the shared root and a register of every repository's lock:
    a run reads the locks of the trees this tool has installed into,
    from a record it writes,
    and treats each as known.
    That keeps one copy per account and makes a prune see the other repositories,
    and it needs a record that can go stale (a tree that was deleted leaves its lock named for ever or not at all),
    which is the same class of problem as
    the mount record this tool already admits it cannot close (the section on the open state above).

This round chose none of them and changed nothing for L-7.

#### L-8: the `MAX_ARRIVAL_HOPS` comment states an observation the recorded run did not make

Where:
`shadow_identity/arrival_marker.rs:64-79` ("the marker the real tool was started with named `hop=2 tool=grep`"),
the record `doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
section "The longest honest chain,
two starts".

Sequence:
the recorded run used the installed `search-shadow 0.2.3-alpha.2`.
`git show monochromatic-search-shadow-v0.2.3-alpha.2:package/search-shadow/cli/src/shadow_identity/arrival_marker.rs` holds no `hop` text at all (alpha.3 does),
so that binary could not write `hop=2`.
What the record prints is the older release's refusal at the second shadow ("stopped at once ... because it was started by ... as the real `grep`",
exit 2);
the real `grep` stand-in was never reached,
and the bounds round's own report says its first control failed because `arrival_stop` with `tool=grep` under its own name answers `SameTool`.
So "two" rests on counting two shadow processes in a refused chain;
"eight is four times two" is the delegated pick the comment also names.
The figure may well be right;
the sentence about the marker is not a measurement.
Mend:
say the count is two shadow processes in the recorded chain and drop the claim about the marker the real tool received (or take the run again with a release that writes `hop`).
Read,
not run.

This round (2026-11-30):
**confirmed**,
and mended at `78908b7076`.
`git show monochromatic-search-shadow-v0.2.3-alpha.2:package/search-shadow/cli/src/shadow_identity/arrival_marker.rs` answers no `hop` at all,
so the release that ran could not write the marker the comment quoted,
and what the record prints is the second start's refusal by the same-name rule,
which is reached before the real tool starts:
the stand-in `grep` printed nothing,
so no marker of the real tool exists in that run.
The sentence now says what the run shows (two shadow starts,
one under `egrep` and one under `grep` the system's script handed it,
the count read from that refusal line),
naming the release's missing count field,
and the record's section is worded the same way and says the multiplier four is the delegated pick and not a second measurement.
Eight keeps its value.
Control `the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed`,
in the four crates' copies of `src/shadow_identity_tests.rs`,
reads `src/shadow_identity/arrival_marker.rs` and the record from disk and holds the bounds' own sentences to the run's text:
**red** with the old sentence put back ("the bounds cite the two starts the recorded run made,
and no marker naming a count"),
**green** with the new one.
The four copies stay byte-identical,
which `cargo nextest run --test shadow_identity_copies` answered `PASS` for.

#### L-9: shipped limits elsewhere in the crate still have no measurement or owner decision beside the value

Where:
`start_retry.rs:73` (`START_RETRY_BUDGET` 5 s),
`:110` (`FIRST_PAUSE` 10 ms),
`:114` (`LONGEST_PAUSE` 500 ms);
`nesting.rs:22` (`MAX_NESTING` 4,
reasoning only);
`repository_link_cause.rs:60` (`CHECK_POLL` 10 ms);
`toolchain/http.rs:73-85` (30 s,
120 s,
60 s,
1,800 s and `:69` five redirects,
prose only);
`launcher_chain.rs:41` and `shadow_identity/launcher_chain.rs:38` (eight,
honestly labelled "delegated pick ... not a measurement").
The repository's rule asks for a measurement or an owner decision beside each.
The earlier read's L-8 named two bounds and the release mended those two;
the rest were not in its list.
Older;
recorded so the "each bound has its measurement" sentence is read as "each bound in the runner and the busy-start budget".
Mend:
cite or label each.
Read,
not run.

This round (2026-11-30):
**confirmed** for six of them and **refuted** for the two launcher-chain figures.
`.agents/skills/dum-dum-non-ts` and the record's own sections were the sources for what could be measured here,
and the round measured three figures with a harness of its own (`doc/the-measurement-harness-of-the-limits-the-second-pass-named.rs`,
run in a capped scope on 2026-11-30;
the sample sizes and the spread are in the record's section "The figures a later round took for the limits L-9 named"):
a 10 ms pause took 10.055 ms at the median and 10.064 ms at the slowest of 100,
a 500 ms pause 500.061 ms,
one ask of the system about a running program cost 0.45 to 0.56 microseconds over three samples of 2,000 asks,
and `node --eval ''` started and answered in 16.907 ms at the median and 24.528 ms at the slowest of 40.
So `CHECK_POLL` cites the ask's cost and the pause's own overshoot,
`CHECK_DEADLINE` cites the check's own five seconds plus that measured Node start,
and `FIRST_PAUSE` and `LONGEST_PAUSE` cite the pause sizes that were taken.
`START_RETRY_BUDGET` (5 s),
`MAX_NESTING` (4),
the four HTTP timeouts and the redirect count keep their values and now say in one sentence beside the value that neither a measurement nor an owner decision stands beside them,
with what does and why none could be taken here:
the budget needs a host at its process limit,
the nesting limit is reasoning about which programs start which,
and a program built in a worktree on this machine cannot reach an outside host,
so no run of the HTTP client met a registry.
The two launcher-chain figures were not a defect of this kind:
both already say "Delegated pick under the owner's rule that nothing waits without end" and then "not a measurement",
which names the decision the rule asks for,
so nothing about them changed.
Control `every_limit_the_second_pass_named_states_a_measurement_a_decision_or_that_it_has_neither` reads each declaring file with `include_str!`,
takes the doc block directly above the declaration,
and requires a record under `doc/`,
the owner's rule,
or the sentence that says neither stands there.
**Red** against the release's own blocks ("start_retry.rs:
START_RETRY_BUDGET states no record,
no owner's rule and no sentence that neither stands beside it:
/// How long refused starts may pause in total."),
**green** with the mends.
The control reads a written list,
which is the read's list plus the bounds this crate had already cited,
and not every constant of the crate;
that limit is stated in its own file.

#### L-10: the release's own texts disagree about what the 1 ms grain costs

Where:
`README.md:841-843` and `runner.rs:860-863` say about 915 asks a second and 0.37 ms of CPU per second,
458 asks and 0.19 ms in a whole deadline (the measured rate,
911 to 925);
the record (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md:269-271`) and the control `the_grain_spends_the_cpu_per_second_the_record_says` (`runner_tests.rs:1239-1264`) say a thousand asks a second,
0.405 ms and 0.203 ms.
458 asks at 0.4045 microseconds is 0.185 ms,
not 0.203 ms,
so the record disagrees with itself.
`runner.rs:857-859` repeats one clause ("measured over 2,000 asks against a program that was still running") and leaves a sentence without its stop.
Nothing here changes the bound;
the control holds the nominal figure and the README the measured one.
New in this release.
Mend:
state both (nominal and measured) in one place and have the control name which it holds.
Read,
not run.

This round (2026-11-30):
**confirmed**,
and mended at `eb4fc62453`.
Both counts are now stated and named in all three texts:
the grain's own thousand asks a second,
0.405 ms of CPU per second and 500 asks and 0.203 ms in the whole 0.5 s deadline;
and the measured rate,
911 to 925 asks a second,
about 0.37 ms of CPU per second and 458 asks and 0.185 ms in that deadline,
which is what a pause of a millisecond really costs.
The control says it holds the nominal pair and now derives the measured pair as well,
and the constant's doc block no longer repeats a clause or leaves a sentence without its stop.
New control `the_readme_and_the_record_state_the_same_two_figures_of_the_grain` reads `README.md` and the record from disk and holds both to both pairs and to the measured rate as a range.
**Red** with the README's old sentence put back ("the README states the grain's figure 0.405"),
**green** with the two counts stated apart.
No shipped value changed:
1 ms stays the grain for the reasons the record gives.

#### L-11: two of the release's new runner controls cannot fail on the behaviour they are named for

Where:
`runner_tests.rs:1275-1315` (`a_request_with_no_deadline_is_waited_for_without_asking`) and `:1036-1126` (`a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for`).

- The first runs a program that closes its pipes and sleeps 0.5 s,
  and asserts "ended on its own",
  at least 0.5 s and no notice.
  A request with no deadline waited for by the old one-millisecond asking loop gives the same three facts,
  so putting `None => child.wait()` (`runner.rs:810`) back to the loop does not fail it.
  The round's claim that a request with no deadline "no longer reaches that loop at all" is therefore held by reading only.
- The second sends a real `SIGKILL` to a real `sleep` and relies on the first `try_wait()` after it still answering "not yet" (`runner.rs:1085`),
  so the injected clock can then say the bound ran out.
  If the process is already a zombie by then (the test thread descheduled between the two calls,
  plausible under the CPU cap and load this host is in),
  `try_wait` answers a status and the control fails on a correct build.
  The round's guard-out run confirms it fails with the old `child.wait()` (`StoppedAtTheDeadline(199.99991ms)`),
  and that `a_program_the_stop_ends_is_reported_stopped_within_the_bound` passes with the guard out,
  so that one holds only that an ordinary stop is not misreported,
  not the bound.
  A stand-in that cannot be reaped (a fake `Child` behind a trait) would make it deterministic.
New in this release.
Read,
  not run.

This round (2026-11-30):
**confirmed**,
both controls,
and mended at `8f9db7f9ab`.
The first control now hands the wait a clock that counts its own readings and holds the count under ten:
the blocking wait reads the clock twice,
and the asking loop reads it once a pass,
which for a half-second wait is hundreds.
**Red** with `None => child.wait()` put back to the loop ("the blocking wait read the clock 463 times in 503.239631ms;
the asking loop reads it once a millisecond,
which is hundreds"),
**green** with the blocking wait.
The second control no longer depends on the race:
the wait reads its bound before it asks the system about the program,
so a clock that has spent the bound answers `StillRunningAfterTheStop` whatever the kernel has done with the program meanwhile.
**Red** with the ask put back before the bound and a planted 20 ms deschedule between the stop and the first ask,
which is the shape this finding names ("a program the system never reports gone is answered as still there:
StoppedAtTheDeadline(199.99669ms)"),
**green** as shipped.
The trait the finding suggests was not needed:
reordering two statements made the state the control's own.

#### L-12: the README's refusal list for `prune --toolchain` is older than the code

Where:
`README.md:2818-2826` ("when a listed worktree's directory is missing and not marked prunable") against `worktrees.rs:247-321`,
which refuses for a missing directory marked prunable,
a prunable directory that is there,
and a locked entry with no lock file.
`README.md:3064-3075` (the manager-installs section) states the wider list correctly.
The bullet dates from 2026-10-31 (`d09fa12264`);
a person reading Cleanup learns a prunable-but-missing worktree does not stop the run,
and it does.
Older.
Mend:
point the Cleanup bullet at the wider list.
Read,
not run.

### What the round of 2026-12-01 did with L-12

Unapproved and non-final.
Confirmed and run;
the README mends it.
The round is the one named under M-2.
A disposable fixture of 2026-12-01 held a Git repository with one worktree per state,
in that round's `l12-refusals` folder beside `keep/`.
The branch's built `mpm-shadow` was run as `prune --toolchain --dry-run` from that repository,
with `HOME` inside the fixture:

- a prunable entry whose directory is gone:
  the lock's line says the directory is missing with git's own mark,
  that nothing was deleted,
  and that the ways out are mounting the disk and running `git worktree prune`.
- a locked entry whose directory is gone:
  the line says git lists it,
  that it is locked,
  and that its directory is missing.
- a prunable entry whose directory is still there,
  its `.git` file removed:
  the line says git marks the entry prunable while the directory is still there.
- a listed worktree whose directory is there,
  unlocked and holding no lock file:
  exit 0,
  with `nothing to delete under` and the toolchain root,
  so that state names nothing and is not one of the refusals.

The three refusals are logged in that round's `keep/l12-refusal-*.log`.
The bullet now says a worktree whose directory is gone is that state whether git marks the entry prunable or not,
names the directory-there-and-prunable state,
and points at "What a manager installed and the lock no longer declares" for the whole list,
together with the command that ends each state.
### Nits (not counted)

- `start_retry.rs`,
  the comment in `retry_refused_start_with` says one cause's wait never includes the other cause's;
  `measure_the_waits` measures each from its own first refusal to the answer,
  so alternating causes put the other's pauses inside it (the printed line stays true:
  "N ms after the first refusal").
- `runner.rs` is over the repository's 300-code-line limit (the bounds record says so,
  "What is open");
  not judged here.
- `an_empty_prune_result_names_the_copies_it_may_not_judge` (`tests/toolchain.rs:~807`) asserts words of a message that is printed whenever the result is empty,
  so it holds the sentence and not the states its doc comment lists.
- The empty-result line no longer says that a version some known lock names is kept (`the_prune_command.rs:128-134`);
  it lists only what else is kept.

## Traces behind the findings

### `ffceeec8a8`: every path by which `prune --toolchain` deletes a directory

Order of a run (`the_prune_itself.rs:213-399`):
`present_versions` (`:222`),
the listing of tool directories and their versions (`:236`),
`known_locks` (`:241`),
the record of the machine-wide lock read (`:252`),
refusal on any unreadable lock (`:264-266`),
refusal on a missing own lock (`:277-282`),
`named_by_all` (`:283`),
the cargo plan and its deletions (`:286-369`),
empty crate folders (`:370-394`),
release archives (`:395`),
the walk (`:396`),
hidden installs (`:397`).

1. Cargo versions (`:287-301`,
   `:364-369`).
   Proof:
   `plan_prune(&present, &names.crates)`:
   a version some known lock names stays;
   cargo's own record decides finished.
   Unchanged in this release;
   listing before locks,
   as before.
2. Empty crate folders (`:459-471`):
   `remove_dir` only,
   `ENOTEMPTY` and `NotFound` tolerated.
3. Release archives of this repository (`:173-198`).
   Proof:
   only tools a known lock names as repository-published,
   only versions older than the newest finished one (`plan_archive_prune`),
   `current` moved first (`:180-188`).
   Listing after the locks (L-4);
   `NotFound` not tolerated (L-1).
4. The new walk (`the_version_directories_under_the_toolchain_root.rs:328-440`).
   What proves no lock names a copy:
   every known lock's rows on the four routes,
   keyed by `install_dir_name(id)`,
   give `copies[name].versions` (`what_the_known_locks_name.rs:256-330`);
   a version in that set stays (`:414`).
   The version string is the directory name as written (`layout/install_directories.rs:122-132`),
   so lock text and disk name are compared byte for byte.
   Skips before judging:
   a directory a repository-published tool owns (`:342-351`),
   an unknown-route row's directory (`:361`),
   a `current` link (`:374`),
   a name two ids share (`:392-395`),
   a name this build would spell differently (`:403`).
   - A lock that cannot be read:
     `named_by_all` refuses with "nothing was deleted" for a not-found-but-there lock,
     an unreadable file,
     a text that is not JSON or has no `tools`,
     and a row on a judged route without `version` (`what_the_known_locks_name.rs:355-433`,
     `:305-312`);
     `locks.unreadable` (worktree gone,
     prunable,
     locked with no lock,
     `git worktree list` failing,
     machine-wide lock unreachable) refuses before any deletion (`the_prune_itself.rs:264-266`);
     the scope's own lock missing refuses (`:277-282`).
     Residual:
     a `route` that is not text (L-6).
   - The listing fails:
     `tool_directories` answers a failure that names the folder and the pass (`the_prune_itself.rs:130-139`),
     wrapped by `after_removing(error, &[])` into "...;
     nothing was deleted" (`:236-237`),
     before any deletion;
     an entry that fails to read is skipped silently (`:141`,
     `published_archive.rs:214`),
     so a partial listing means fewer deletions.
   - A copy is half written:
     archive and `cargo-git` copies reach a version name by a rename from a hidden name (`install_archive.rs:439-472`,
     `install_cargo.rs:246-282`),
     so a kill leaves nothing half at a version name except what an earlier release left,
     which has no marker and is kept (`:274-292`).
     Android copies are never judged (`:262-265`;
     the install makes `.cmdline-tools-staging` first,
     `install_rust_android.rs:179`,
     so the early states are also kept).
     Go copies:
     L-3.
   - The prune is killed:
     L-2.
   - Two prunes at once:
     L-1.
   - A directory appears between the listing and the delete:
     a name that arrives is never in the plan (`:236` before `:241`),
     so the M-1 sequence of the earlier read cannot happen;
     a listed name that is replaced is judged as it stands at judging time (L-3).
   - Symbolic links:
     tool directories and versions come from `DirEntry::file_type`,
     which does not follow a link (`the_prune_itself.rs:146-149`,
     `published_archive.rs:216-219`),
     and `remove_dir_all` removes a link,
     not its target;
     no control plants a link.
   I found no path that deletes a copy a known lock names,
     beyond the snapshot window the README concedes at `:2848-2852` (a lock written by another command between this run's read and its delete).
5. Hidden installs (`the_hidden_installs_it_names.rs:262-336`):
   removed only when the installer is provably gone,
   kept for a finished vouched copy of a named version (but see L-5),
   `NotFound` tolerated.

### `6f2e13b8da`: every wait in the runner

For each:
bound,
where its value comes from,
what the run reports at the bound,
what is left running.

- Wait for both pipes,
  up to `min(deadline, notice bound)` (`runner.rs:740-754`).
  Values:
  deadline 500 ms for the two read-only `rustup` questions (`:421`;
  owner's answer of 2026-11-30 and 1,200 measured answers,
  slowest 34.559 ms,
  14 times);
  notice bound 2 s (`:377`;
  measured 2026-11-28 and 2026-11-30,
  58 times the slowest real answer).
  At the bound:
  a request with a deadline is ended (next item);
  one without prints the notice once (`:774-776`).
  Left running:
  nothing for a deadline;
  for a notice,
  the program,
  by design.
- Wait with no deadline,
  for every other program (`:787-793`,
  `:809-810`):
  pipes then `child.wait()`,
  unbounded.
  Source:
  the owner's answer that only the two questions get a deadline (`:386-392`,
  `README.md:860-866`).
  Reports:
  one line at 2 s ("no deadline ends that wait"),
  nothing later.
  This includes `git worktree list` (`worktrees.rs:152-162`),
  which runs before any deletion,
  so a hang there deletes nothing.
  A program that ends while a grandchild keeps its pipe open is waited for until the pipe closes,
  with the same single line.
- Asking loop for a request with a deadline,
  1 ms apart (`:811-821`,
  grain `:875`).
  Bounded by the deadline;
  the grain cites a measured cost per ask (0.4045 microseconds over 2,000) and a measured rate (L-10).
- After the stop,
  up to 100 ms (`:960-1060`,
  `:1078-1103`,
  bound `:481`).
  Value:
  17 times the slowest of 1,200 measured stops (5.8619 ms);
  the measured programs were `sh -c 'exec sleep 30'` stand-ins on a two-CPU host under other load,
  not `rustup`,
  and one stop was timed by a blocking wait whereas the shipped loop asks every millisecond;
  neither changes the margin.
  At the bound:
  the outcome is `StillRunningAfterTheStop`,
  the status carried is death by `SIGKILL` (`:1031-1034`),
  and the failure sentence adds the clause about a program the kernel holds (`install_support.rs`,
  `the_deadline_failure`).
  Left running:
  that program (not waited for,
  its handle dropped unreaped),
  and the two reader threads,
  which are detached and end when the pipes close.
  What it cannot do is end the program;
  the record says so and no control produced the state (the host cannot).
- Reader joins (`:833-834`) happen only after both pipes ended,
  so they return at once;
  the deadline path never joins.
- Waits outside the runner:
  the busy-start retry (budgets 5 s uncited,
  20 ms cited,
  `start_retry.rs:73`,
  `:107`),
  the stream-write wait (1 s,
  measured,
  `notices.rs:131`),
  the link check (10 s,
  M-1),
  `shim.rs:355` (the real `mpm`,
  unbounded by design),
  the launcher's own start (by design),
  the HTTP timeouts (L-9).

### `a21ec7c777`: every sentence that names a command

Sites routed through `the_command(scope, ...)` print the scope word after the verb in a machine-wide run (`-g`) and nothing in a checkout (`the_command_a_remedy_prints.rs:55-93`):
`the_record/the_text_of_the_file.rs:165`,
`the_sentences.rs:325`,
`load.rs:181`,
`update_select.rs:221-223`,
`old_copy_remove.rs:109`,
`segment.rs:114`,
`agree.rs:373-431`,
`binstall_no_archive.rs:140-145`,
`install_argument/the_words_a_refusal_says.rs:90-97`,
`install_support.rs:119`,
`sync/the_frozen_policy.rs:89-92`,
`sync/preparing_the_lock.rs:110-185`.
Pasted where printed:
in a checkout the text is the one printed before and runs in that checkout;
machine-wide,
the three states a disposable home can build are run as printed (`tests/printed_remedy/the_global_sentences_run_as_printed_where_they_are_pasted.rs`),
and the rest are only asserted to hold `-g`.
Where a sentence carries its own scope on purpose and is right:
`cargo_installs/the_older_lock_sentence.rs:155` (`update -g`,
the global lock),
`launcher_current_link.rs:236-258`,
`worktrees/the_machine_wide_lock_that_is_not_there.rs:403` and `:478` (`install --global`),
`old_copy_places.rs:186` ("inside a checkout"),
`the_older_lock_sentence.rs:151` and `old_copies.rs:234` ("this tree's lock"),
`tool_env.rs:94` (reachable only in a repository scope:
`write_tool_env` returns first when the scope has no mise file,
`tool_env.rs:361-363`).
Not right:
the five sentences of M-2.
One more limit:
the run-as-printed control pastes the first backticked command only (`a_refusal_holding_a_command`),
and `the_frozen_policy.rs:89-92` prints two.

## The earlier read's findings, one by one

How judged:
for each label,
the diff of the merge that claims it,
the code around it at the newer tag,
and the round's own red and green runs where its report stands.
"Can the sequence still happen" is answered for the sequence the finding described.

- M-1 (new walk listed after the locks):
  mended,
  with two small residual edges.
  `prune_toolchain` lists the toolchain root once,
  before `known_locks` (`the_prune_itself.rs:222-241`),
  and both the walk and the hidden pass use that listing.
  The sequence (a copy finished after the lock read) can no longer put a copy in the plan for the archive and Git routes.
  Residuals:
  L-3 (the Go route's finish is read at judging time) and L-4 (the README sentence is wider than the code).
  The round's red log `red-M-1-listing-taken-after-the-locks.log` ends with that control failing and listing the planted copy.
- M-2 (unbounded wait after a kill):
  mended in the runner,
  not mended as a defect class.
  The sequence for `rustup which` and `rustup component list` can no longer hang silently:
  the wait after the stop is bounded at 100 ms and the sentence says the program may still be running.
  The same sequence is open at `repository_link_cause.rs:209-210` (M-1 of this review).
  The round's guard-out run shows the control failing with the old wait,
  but the control is timing-dependent (L-11).
- M-3 (README said a shadow started by a shadow always stops):
  mended.
  `README.md:3729-3760` states the three stops and `arrival_stop` answers exactly those (`shadow_identity/arrival_marker.rs:529-552`:
  no tool,
  same tool,
  `hops >= 8`);
  the sentence at `README.md:3555-3556` was left because it is the lookup's rule,
  which `vet` and the lookup still hold.
- M-4 (README said the open state does not exist):
  mended in the README (see "Docs",
  the open state).
- L-1 (a rewritten id was never judged):
  mended.
  `copies.is_some_and(|found| found.ids.len() > 1)` (`:393`),
  control `a_tool_directory_whose_one_id_is_spelled_differently_is_judged` (`:681`),
  and the empty-result line no longer claims every version is named (`the_prune_command.rs`).
- L-2 (finished shapes too loose):
  mended in code and README.
  `holds_only_the_go_bin` (`:204-223`) and the Android guard (`:262-265`);
  the Android route's copies are now never judged,
  which the README says is the owner's choice to revisit (`README.md:2805-2811`).
  Residual for the Go shape:
  L-3.
- L-3 (failed listing named neither pass nor removals):
  mended.
  `tool_directories(root, for_what)` and `after_removing(error, &[])` before any deletion;
  control `a_root_that_cannot_be_listed_says_nothing_was_deleted_and_which_pass_needed_it` (`:724-768`).
- L-4 (unknown route read as naming nothing):
  mended for a row whose route is spelled text (`what_the_known_locks_name.rs:294-301`,
  `the_version_directories...rs:361`),
  controls `a_row_of_a_route_this_build_does_not_know_keeps_its_directory` and `a_directory_a_known_route_shares_with_an_unknown_one_is_not_judged`.
  Residual:
  L-6 (a `route` that is not text).
- L-5 (the deadline sentence said "on this machine"):
  mended.
  `install_support.rs`,
  `the_deadline_failure`:
  "in a measurement taken for this release,
  on one machine,
  on 2026-11-30,
  so a machine whose ordinary answers are slower than that one's gets less room";
  `README.md` carries the sentence and a control compares the two.
- L-6 (mounted ancestor hides a removed folder):
  mended.
  The mount answer is given first only when the mounted folder is the lock's own (`the_machine_wide_lock_that_is_not_there.rs:356-358`),
  otherwise the record is asked first (`:409-454`) and the mount answer then stands (`:463-465`);
  control `a_mount_point_above_the_locks_own_folder_does_not_hide_a_lock_the_record_names` (`_tests.rs:235-380`) checks the four states (record names a lock,
  unmounted,
  record empty,
  record unreadable).
- L-7 (budget reported as the wait):
  mended.
  `RetryTally.waited` read from `Instant` and the line gives both figures (`start_retry.rs:~230`,
  `:470-508`,
  `:702-709`);
  the failure notes the same (`start_failure/cause_and_remedy.rs:148-165`,
  `:312-321`).
- L-8 (two bounds without a measurement):
  mended in part.
  The grain cites its two sides (L-10 for a disagreement among them),
  and a request with no deadline now blocks in `wait` (`runner.rs:809-810`),
  but no control can fail if that is put back (L-11).
  `MAX_ARRIVAL_HOPS` now carries a measurement claim the recorded run does not support (L-8 of this review).
- L-9 (documentation left behind):
  mended.
  The verb list (`README.md:905-915`),
  the two `rustup` questions (`README.md:309-314`,
  `:806-834`) and the record's "First shipped" line.

## Docs

The crate's `README.md` at the tag,
sentence by sentence for the topics asked.
The line that decides is given for each verdict.

### The open state (decided, not a finding)

`README.md:2749-2767` says:
a mount point whose file system is away,
whose folder something wrote into while it was away,
on an account whose record has never named a lock below it;
that folder holds entries,
the mount table does not name a file system there,
the record names no lock below it,
so the rule answers that the lock names nothing;
a checkout's `install` and its two `prune` verbs then remove what only that lock asks for,
with nothing in the output to tell the states apart.
Accurate at the tag.
`the_word_for_a_machine_wide_lock_that_is_not_there` reaches that answer through `TheFolderAbove::Folder` (`:319`),
no mount point at that folder (`:350-361`),
a record that names nothing below it (`:434-452`),
and a folder that is not empty (`:469`,
`holds_nothing`),
and returns `None` (`:484`).
One precision:
the same answer is reached for a mount point at the lock's own folder,
whatever the record says (`:356-358`),
which `README.md:2721-2722` states.

### Accurate at the tag

- `README.md:2655-2669` (verbs,
  the same known locks):
  `known_locks` serves both (`worktrees.rs:520-590`).
- `README.md:2671-2685` (a `rustup-components` row's parts stay):
  no source outside tests spells `rustup component remove` or `rustup target remove` (searched);
  the only `rustup` removal is `toolchain uninstall` (`manager_installs/the_removal.rs:145`).
- `README.md:2687-2692` (known locks):
  this scope,
  `git worktree list --porcelain`,
  the machine-wide lock for a repository scope (`scope.rs:301-308`),
  `--lock`;
  a machine-wide scope has `other_scope_lock: None` (`scope.rs:356`).
- `README.md:2693-2748` (the rule,
  its five questions and the order):
  matches `the_machine_wide_lock_that_is_not_there.rs:281-485`;
  the printed example (`:2734-2738`) is the string the code builds (`:439-451`).
- `README.md:2739-2746` (who writes the record):
  callers of `record_that_this_run_read_the_machine_wide_lock` are `the_prune_itself.rs:252` and `manager_installs/the_removal.rs:248`,
  both with `!dry_run`;
  the write is atomic (`write_atomically`,
  `the_locks_this_tool_has_read.rs:279`),
  and a record that cannot be read is not overwritten (`:252-262`).
- `README.md:2781-2787` (third-party version kept when named,
  repository-published newest only):
  `the_prune_itself.rs:173-198`,
  `:287-301`.
- `README.md:2788-2817` (the other routes):
  matches `the_version_directories...rs` for the marker shapes,
  the Go shape (`bin` the whole copy),
  Android never judged,
  and the three not-judged directory kinds,
  subject to L-3.
- `README.md:2842-2846` (the last-read lock decides first bin):
  `named_by_all` overwrites `first_bin` in the order scope,
  worktrees,
  machine-wide lock,
  `--lock`;
  the parenthesis omits the machine-wide lock.
- `README.md:2866-2875` (`current` link windows):
  unchanged code.
- Deadlines and waits,
  `README.md:806-880`:
  the 0.5 s deadline,
  the 100 ms bound,
  the 17 times,
  the 1 ms grain and its cost per ask,
  "Every other program ... waited for however long it needs ... by the system's own blocking wait" (`runner.rs:809-810`),
  "Three starts do not go through the runner" (`shim.rs:355`,
  `launcher/starting_it.rs:119`,
  `repository_link_cause.rs`),
  and the 2 s line,
  all match the code;
  except that the link check's wait is bounded only up to the kill (M-1).
- A shadow a shadow started,
  `README.md:3729-3760`:
  matches `arrival_stop`;
  the older-release behaviour ("it still parses the marker and still stops") rests on the older release's reader reading everything after the birth as identity text,
  which the diff of this release confirms is what the new reader had to keep (`arrival_marker.rs:20-39`).
- The busy-start passage,
  `README.md:3775-3797` (budget at `:3785-3797`):
  tries one,
  two,
  four,
  eight milliseconds,
  15 ms to the last try,
  budget 20 ms (`start_retry.rs:107-142`);
  the two figures (`:3780-3797`) match `retry_line`.
- `install --global`,
  `README.md:1191-1198`,
  `:2326`,
  `:1072-1076`:
  `install -g` writes the machine's plan and lock;
  "An `install --global` searches no checkout" matches `old_copy_places.rs:186`;
  the machine-global scope writes no tool environment (`tool_env.rs:361-363`).

### Not accurate at the tag

- `README.md:2853-2857`:
  "Every version directory the run judges is listed before the first lock is read" (L-4),
  and its neighbour at `:2864` for the Go route (L-3).
- `README.md:2818-2826`:
  the refusal list (L-12).
- `README.md:841-843`:
  915 asks and 0.37 ms against the record's and the control's 1,000 and 0.405 ms (L-10).
- `README.md:943-966`:
  "Every sentence a refusal prints ... names the scope" (M-2).

## Tests

For each of the five fix merges:
what holds it,
whether each would fail with the behaviour taken out,
and the branches no test reaches.

### `ffceeec8a8` (prune)

Holding it,
in `the_version_directories_under_the_toolchain_root_tests.rs` and `tests/toolchain.rs`:
`a_copy_that_arrives_while_the_locks_are_read_is_not_in_the_plan` (M-1;
fails with the listing moved after the locks,
round's red log),
`a_tool_directory_whose_one_id_is_spelled_differently_is_judged` (L-1;
fails with the old `any(|id| id != name)`),
`an_archive_copy_an_earlier_release_unpacked_in_place_is_not_judged` (L-2a;
red log `red-L-2a-without-the-go-shape-guard.log`),
`an_android_copy_with_every_declared_program_is_still_left_alone` and `an_android_copy_no_known_lock_names_is_left_alone` (L-2b),
`a_root_that_cannot_be_listed_says_nothing_was_deleted_and_which_pass_needed_it` (L-3;
fails without the `after_removing` wrap),
`a_row_of_a_route_this_build_does_not_know_keeps_its_directory` and `a_directory_a_known_route_shares_with_an_unknown_one_is_not_judged` (L-4),
`an_unfinished_copy_of_every_route_is_left_alone`,
`a_directory_name_two_different_tool_ids_share_is_not_judged`,
`a_tool_directory_that_holds_a_current_link_is_not_judged_here`,
the three "stays" controls for the scope's,
a worktree's and a `--lock` lock,
and `an_unreadable_known_lock_refuses_the_prune_before_any_route_directory_is_removed`;
end to end,
`the_toolchain_prune_names_and_removes_the_archive_and_go_copies_of_the_other_routes` (an Android copy planted in the same state stands).
Each of these asserts what stands on disk after the run,
which is what makes it fail when the guard goes.
Not reached by a test I could find:
`install_dir_name(name) != name` (`:403`),
the repository-published skip (`:342-351`,
only indirectly through the archive tests),
a symbolic-link tool or version directory,
a Go copy with declared programs where only an undeclared executable is present,
a `NotFound` at removal (L-1),
a kill mid-removal (L-2),
a copy that finishes after the listing (L-3),
a hidden copy of a rewritten id (L-5),
and a `route` that is not text (L-6).
`an_empty_prune_result_names_the_copies_it_may_not_judge` holds the message words only (nit).

### `6f2e13b8da` (bounded wait, bounds, busy-start figures)

`a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for`:
fails with the old `child.wait()` (the round's guard-out run) but is timing-dependent (L-11).
`a_program_the_stop_ends_is_reported_stopped_within_the_bound`:
passes with the old wait too (the same guard-out run);
it holds that an ordinary stop is read as stopped,
with the shipped 100 ms against a real process.
`the_deadline_sentence_says_whether_the_stop_was_answered`,
`the_readme_quotes_the_sentence_the_deadline_really_prints` (README against code,
word for word),
`the_bound_on_ending_a_program_is_far_above_the_stops_measured` and `the_grain_spends_the_cpu_per_second_the_record_says` hold constants and sentences against the record,
not behaviour.
`a_request_with_no_deadline_is_waited_for_without_asking` cannot fail on its name (L-11).
For the retry figures:
`start_retry_tests::the_line_states_the_wait_that_happened_and_not_the_pauses_it_asked_for` (a pause four times longer than asked;
fails with the old line),
and the integration reads in `tests/launcher.rs` and `tests/retry_lines/read_from_a_message.rs` assert paused ≤ budget and waited ≥ paused.
For `MAX_ARRIVAL_HOPS`:
a control holds the bound above four times `THE_LONGEST_HONEST_CHAIN_MEASURED` in the shared `shadow_identity_tests.rs`;
it holds the arithmetic,
not the measurement (L-8).
Not reached:
the unbounded `child.wait()` of the link check (M-1),
a `try_wait` error in the stop loop (`?` at `runner.rs:1085` turns it into "cannot start",
read as an ordinary failure with `EndedOnItsOwn`).

### `a21ec7c777` (scope word)

22 named tests,
one per listed site,
each asserting `-g` in the machine-wide text and the old text in the checkout's (fails if a site loses its word);
3 run-as-printed tests for the states a disposable home can build;
unit tests of `the_command` (`the_command_a_remedy_prints_tests.rs`).
Not reached:
the five sentences of M-2;
a run-as-printed paste in a checkout (the checkout's text is only compared with its old text);
the second command of a two-command sentence.

### `337eb409fc` (record before a mounted ancestor)

`a_mount_point_above_the_locks_own_folder_does_not_hide_a_lock_the_record_names` covers four states and fails with the mount answer put back before the record (the round's red log,
same `.expect`);
`a_folder_the_record_names_is_a_mount_point_whose_file_system_is_away` holds the lock's own folder;
the other tests cover an empty config folder,
an empty home folder,
a file where a folder belongs,
a link to nothing,
an unreadable mount table,
an unreadable record,
and a fresh global scope.
Not reached by a test I could find:
`TheFolderAbove::CannotBeListed` for the machine-wide lock's folder (the only slot-listing control I found is for a worktree's slot,
`manager_installs_tests.rs`),
and two runs writing the record at once (a lost line if they add different paths;
the record names one path per account in practice).

### `42cce17a64` (README and records)

No control in the repository holds the changed README passages,
except the deadline sentence (`runner_tests.rs:1327`).
The round's script that checked 14 claims lives in its scratch folder and expires;
the README claims about the shadow-started rules,
the lock-rule order and the verb list can drift unseen.

## The shared folder

At the newer tag's commit,
in `package/mpm-shadow/cli`,
`package/pnpm-shadow/cli`,
`package/search-shadow/cli` and `package/cargo-shadow/cli`:
`src/shadow_identity.rs`,
every file of `src/shadow_identity/` (`arrival_marker.rs`,
`elf_section.rs`,
`identity_text.rs`,
`launcher_chain.rs`,
`same_file.rs`,
`vetted_program.rs`),
`src/shadow_identity_tests.rs` and `tests/shadow_identity_copies.rs` are byte-identical.
Method:
each crate exported at that commit into this folder with `git archive`,
then `diff --recursive --brief` of the folders and `cmp` of the top files against the `mpm-shadow` copy,
and `sha256sum` of every file (all four digests equal per file;
`arrival_marker.rs` `cdf85ffb...`,
`shadow_identity.rs` `53febe29...`,
`shadow_identity_tests.rs` `bd8fa0ff...`,
`shadow_identity_copies.rs` `f9f9cb1f...`).
The folder lists the same six files in each crate.
This release changed three of them (`arrival_marker.rs`,
`vetted_program.rs`,
and the re-export line in `shadow_identity.rs`) in the same merges (`5a531df0b6`,
`6f2e13b8da`,
`2896816ee9`).
I read the `new_fields` rewrite (named fields found by name;
a repeated `hop` or `tool` makes the marker unreadable and so stops the start,
the safe direction;
a tool name with a space or an equals sign survives) and found no defect;
`spelled()` and `exec_target()` in `vetted_program.rs` are used by `search-shadow` and are unused in `mpm-shadow` (a library crate,
so no warning).
The other crates' own tags were not compared;
only their state at this commit.

## Not verified

- Nothing was compiled,
  tested or run;
  every "fails with the guard out" is the round's report or my reading of the assertion,
  as marked.
- That `std::fs::remove_dir_all` answers `NotFound` for an absent top path (L-1):
  from my knowledge of the standard library,
  supported by the hidden pass's own `NotFound` arm,
  not read from the installed Rust source.
- How a Go install writes its target (L-3):
  read from the installed `go1.27.4` source (`cmd/go/internal/work/shell.go:162`,
  `:213`) on this machine,
  not run,
  and not read for the Go the plan locks.
- That the repository link check can really sit in an uninterruptible call (M-1):
  the check program (`package/repository-link/check`) was not read.
- What the `bin` manager puts under `<toolchain root>/bin` (the walk treats `bin` as a tool directory whose version folders are judged);
  I found no way it removes a placed program and did not read `install_bin.rs` closely.
- Whether any `rustup` start of the two questions leaves a child behind that the stop would not reach;
  the bounds record says nothing on it.
- The 12 machine-wide sentences that the run-as-printed control does not run were not run;
  only their `-g` is asserted by that suite.
- Which tests passed in the release build:
  I opened no test log beyond the tails named above.
- `README.md` was read for the hunks the release changed and the passages cited above (lines 296-330,
  786-975,
  1184-1300,
  2653-2877,
  2933-3075,
  3700-3800),
  not end to end (4,099 lines).
- The record `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` (31 changed lines),
  `doc/the-measurement-harness-of-the-bounds-on-a-wait.rs` (not re-run;
  its three claims are checked only against the record that quotes it),
  the `search-shadow` change `2896816ee9` beyond its shared files,
  and `package/git-policy/cli/SPEC.md` were not read.
- The measurements (1,200 stops,
  2,000 asks,
  800 pauses,
  the honest chain) were not taken again.

Finished after 2026-11-30T20:50:43-05:00 (the last `date --iso-8601=seconds` before the closing edits),
second pass of the older tag `44357ebd702adaf33083059d6b383c53297b3b63` against the newer tag `562e4277df567a4feaf5552767ed85afcd0599c6`.

## What has been mended since, finding by finding (2026-12-01)

Unapproved and non-final.
The owner declares completion.
One Pi run wrote this section on 2026-12-01.
It corrects no sentence of the read,
whose words stay the reader's:
what the read says that is no longer true is stated here instead of there.

### How each finding was placed

`git log --first-parent --merges origin/main` was searched for the finding's own label and subject,
every merge a search named was opened with `git log <merge>^1..<merge>^2`,
and the crate was then read at `origin/main`
for the code,
test or README sentence that merge says it put there.
`origin/main` was `dded6f09e2264c575e51a5dd7dd0ab907b090d4f` when the placement was made,
and the record was byte-identical there and at the commit this branch was cut from,
which `git diff --stat HEAD origin/main -- <the record>` answered with no output before the first edit.
Mended means a merge on `main` carries the mend and the mend is still there at that commit.
Open means no merge on `main` mends it.
A finding this run could not place would say not placed here;
none does.

Four merges carry every mend this section names:

- `5b5bf1023c` (2026-11-30T22:13:22-05:00),
  for `M-1`,
  `L-8`,
  `L-9`,
  `L-10` and `L-11`.
- `586aa3d70d` (2026-11-30T22:00:24-05:00),
  for `M-2`,
  `L-4` and `L-12`.
- `10274e2e6c` (2026-11-30T22:47:27-05:00),
  for `L-1`,
  `L-2`,
  `L-3`,
  `L-5` and `L-6`,
  and for the measurement of `L-7`.
- `65576d542a` (2026-11-30T21:42:50-05:00),
  which is named in the section "What the read says that is no longer true" and mends no counted finding.

### The mends

#### M-1, the wait after the repository link check's kill

Mended by `5b5bf1023c`,
whose branch commit `ad36cd14a7` replaces the blocking wait with a bounded ask.
The bound is `THE_BOUND_ON_ENDING_THE_CHECK` in `src/toolchain/repository_link_cause.rs` at `origin/main`,
and two controls hold it in `src/toolchain/repository_link_cause_tests.rs`:
`a_check_the_system_does_not_report_gone_is_not_waited_for` and
`a_check_the_stop_ends_is_reported_as_a_check_that_did_not_answer`.
What the mend does not do,
as the round that wrote it recorded,
is end the program:
the sentence says the check may still be in the process table and ends when its call does.

#### M-2, the printed sentences with no scope word or the wrong repair

Mended by `586aa3d70d`,
whose branch commits `e51982a7cd` and `ebd51a6c03` give every printed command the scope of the run that prints it
and add the control the finding asked for.
At `origin/main` that control is `tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`,
and `the_command_in_a_checkout` in `src/toolchain/the_command_a_remedy_prints.rs` is where a checkout's own program name is spoken.
The round mended six sites,
one more than the read listed:
`old_copies::precondition_reason` printed an upgrade hint naming this tree's lock from a machine-wide run,
which the new scan of the source found.
Two sites stay as they were,
each with its reason in the list that control reads.
The subsection headed "What the round of 2026-12-01 did with M-2" records what the mend does not hold:
the per-site suite `tests/printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs`
holds none of these sites,
because each builder is not public API,
and the three run-as-printed runs hold them instead.

#### L-1, a second concurrent prune aborts on a directory the first removed

Mended by `10274e2e6c`,
whose branch commit `389eb8718b` adds `remove_a_version_directory`,
used by the cargo versions,
the release archives and the other routes' version directories.
The control is `a_version_another_prune_removed_before_this_one_reached_it_is_no_failure` in
`src/toolchain/prune_cargo_tests.rs`.
The mend is narrower than the finding's own words:
a path another run already removed is not counted as this run's deletion,
because a line saying `deleted <path>` about a copy another run removed would be a false claim.

#### L-2, a prune killed in the middle of a removal leaves a copy no later prune judges

Mended by `10274e2e6c`,
whose branch commit `edfef1da76` moves a copy aside in one rename before it removes anything inside it.
At `origin/main` the moved-aside name is the `removing` purpose of `Holds` (`REMOVING_PURPOSE` in
`src/toolchain/archive_staging.rs`),
and the control is `a_removal_this_run_cannot_finish_leaves_the_copy_under_a_name_the_next_run_judges` in
`src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs`.
What stays open,
as the round recorded it:
an install in another process namespace,
or a name an earlier release wrote,
is still judged by no later run,
and such a copy waits under that name for a person,
which its own line says.

#### L-3, the listing snapshots names and not finish

Mended in part by `10274e2e6c`,
whose branch commit `389eb8718b` has the listing keep what each version directory showed about its finish,
as `WhatTheCopyShows` in `src/toolchain/prune_cargo/the_version_directories_under_the_toolchain_root.rs`.
The control is `a_copy_that_finishes_while_the_locks_are_read_is_not_in_the_plan`.
The half no read on disk can close is the finding's own second case:
a `go install` that is still copying its program shows the target with its final mode and its execute bit,
so a listing-time read and a judging-time read agree,
and the copy is judged finished and removed.
The subsection headed `This round on L-3` and carrying the time `2026-11-30T21:37:08-05:00`
says why that needs a rule of a different kind:
an install would write a record of its own process into the version directory,
which is a change to the `go-install` route and not to this verb.

#### L-4, the README said every judged version directory is listed before the first lock is read

Mended by `586aa3d70d`,
whose branch commit `ebd51a6c03` rewrites the passage in `package/mpm-shadow/cli/README.md`,
and whose branch commit `0719906adc` says what the archive pass does inside the pass that judges it.
At `origin/main` the passage says the `cargo` versions and every tool directory's versions are listed before the first lock
is read,
and that a release archive of this repository is listed inside the pass that judges it,
after the locks.
Nothing here was run:
no invocation can observe the order of two listings inside one run,
so these words rest on the source,
as the read said.

#### L-5, the hidden-install pass looked a tool up by directory name in a map keyed by id

Mended by `10274e2e6c`,
whose branch commit `83bdf672bd` keys the lookup by the directory the copy stands at (`named_by_all`),
and gives `NamedArchive` an `ids` field so a line about a directory prints a tool id a person can look up.
The controls are `a_hidden_copy_of_a_named_version_stays_when_the_lock_spells_the_tool_id_differently` in
`src/toolchain/the_version_directories_under_the_toolchain_root_tests.rs`
and `the_prune_names_the_tool_id_a_lock_spells_when_it_leaves_a_hidden_name` in `tests/toolchain.rs`.
The residual the round recorded and did not mend:
`every_archive_named` still reads a non-text `route` as no archive row,
so a hidden copy of a tool a later format names as an archive is judged unnamed and removed,
at the cost of one download.

#### L-6, a lock row whose `route` is present and not text was read as naming nothing

Mended by `10274e2e6c`,
whose branch commit `edfef1da76` reads such a row as a route this build does not know,
so the directory it names is kept,
through `unknown_route_directories` in `src/toolchain/prune_cargo/what_the_known_locks_name.rs`.
Two controls hold it:
`a_row_whose_route_is_not_text_keeps_its_directory` in the walk's own tests and
`a_lock_row_whose_route_is_not_text_keeps_the_crate_version_it_names` in `src/toolchain/prune_cargo_tests.rs`.

#### L-7, one repository's prune removes another repository's finished tools

Open.
`10274e2e6c` carries the finding's measurement and no change to the verb:
its branch commit `e852af9b6a` records what a prune of one repository removed from a shared toolchain root,
four of another repository's copies on four routes,
14,000,182 bytes of a 23,000,265-byte root,
and lays out the four answers for the owner.
Nothing on `main` since then prints the warning the finding asked for before it deletes:
the only line the prune prints that names `--lock` is the refusal for a lock it cannot read
(`what_the_known_locks_name.rs:433`),
a comment in the walk names the flag as the answer for a tree no known lock can see
(`the_version_directories_under_the_toolchain_root.rs:503`),
and `README.md` at `origin/main` still says a `--lock` is the only way to protect a tree that git does not list.
The answer is the owner's,
and this section records the state and not a choice.

#### L-8, the `MAX_ARRIVAL_HOPS` comment stated an observation the recorded run did not make

Mended by `5b5bf1023c`,
whose branch commit `78908b7076` rewrites the comment to the two starts the recorded run made
and names the release whose writer could print no count.
The control is `the_sentence_beside_the_bounds_quotes_no_marker_the_recorded_run_could_not_have_printed`,
in `src/shadow_identity_tests.rs` and in the three other crates' copies of it,
which are still byte-identical.
`MAX_ARRIVAL_HOPS` keeps its value of eight (`src/shadow_identity/arrival_marker.rs` at `origin/main`).

#### L-9, shipped limits with no measurement or owner decision beside the value

Mended by `5b5bf1023c`,
whose branch commit `86617c7a9a` states,
for each limit the read named,
a record,
the owner's rule,
or the sentence that neither stands beside it.
The control is `every_limit_the_second_pass_named_states_a_measurement_a_decision_or_that_it_has_neither`
in `src/the_limits_this_crate_ships_tests.rs`.
The round confirmed six of the eight and refuted the two launcher-chain figures,
which already said they were a delegated pick and not a measurement.
The control reads a written list and not every constant of the crate,
which its own file says.

#### L-10, the release's own texts disagreed about what the one-millisecond grain costs

Mended by `5b5bf1023c`,
whose branch commit `eb4fc62453` states the nominal and the measured pair in the README,
the constant's doc block and the record,
and derives the measured pair in the control.
The control is `the_readme_and_the_record_state_the_same_two_figures_of_the_grain` in
`src/toolchain/runner/the_bounds_on_a_wait_tests.rs`.
No shipped value changed:
the grain stays at one millisecond.

#### L-11, two runner controls that could not fail on the behaviour they were named for

Mended by `5b5bf1023c`,
whose branch commits `8f9db7f9ab` and `4d044122b2` give both controls a shape that fails with the behaviour taken out.
At `origin/main` the first is `a_request_with_no_deadline_is_waited_for_without_asking` in
`src/toolchain/runner/waiting_for_a_program_tests.rs`,
which now hands the wait a clock that counts its own readings;
the second is `a_program_the_stop_does_not_end_is_reported_after_the_bound_and_never_waited_for` in
`src/toolchain/runner/ending_a_program_at_its_deadline_tests.rs`,
which no longer depends on a real `SIGKILL` racing a zombie:
the wait reads its bound before it asks the system about the program.
The trait the finding suggested was not needed,
and the round says so.

#### L-12, the README's refusal list for `prune --toolchain` was older than the code

Mended by `586aa3d70d`,
whose branch commit `ebd51a6c03` rewrites the Cleanup bullet,
and which ran a disposable fixture of four worktree states to read each refusal from the built binary.
At `origin/main` the passage says a worktree whose directory is gone is that state whether git marks the entry prunable or
not,
names the prunable-directory-that-is-there state,
and points at the wider list.
The subsection headed "What the round of 2026-12-01 did with L-12" quotes the four lines that fixture printed.

### What the read says that is no longer true

#### Android copies are judged when they carry the marker

Three of the read's statements and two of its test names rest on the rule the tag had,
that a copy of the `android-sdk` route is never judged.
`65576d542a` changed it:
its branch commit `6ec18263a8` has the route write the completion marker last,
and `210c995d3f` extends the real-binary control to the route.
At `origin/main` a marked Android copy whose version no known lock names is removed,
and a copy without a marker stays,
which is the rule the `archive` and `cargo-git` routes already had (`README.md` at `origin/main`,
the passage on the four routes' shapes).
So a reader of the read's Trace passage,
its "Accurate at the tag" bullet for the routes,
and the summary line on L-2 of the second-pass read of `0.2.7-alpha.30` should take that rule from here.
The tests the read names changed with it:
`an_android_copy_with_every_declared_program_is_still_left_alone` and
`an_android_copy_no_known_lock_names_is_left_alone` are not on `main`,
and their places hold `an_android_copy_with_every_declared_program_and_no_marker_is_still_left_alone`,
`an_unmarked_android_copy_no_known_lock_names_is_left_alone`,
`an_unmarked_android_copy_is_left_alone_whatever_its_packages_hold` and
`a_marked_android_version_no_known_lock_names_is_printed_and_removed`.
The end-to-end control the read names as
`the_toolchain_prune_names_and_removes_the_archive_and_go_copies_of_the_other_routes` is on `main` as
`the_toolchain_prune_names_and_removes_the_archive_go_and_android_copies_of_the_other_routes`.

A dated note on the copy such a copy becomes,
recorded 2026-12-01T08:37:59-05:00.
Two merges since this section was written bear on it,
and neither changes the rule it states.
`cc957b238e` (2026-12-01T05:36:40-05:00) has `observe_android_sdk`
(`src/toolchain/observe/what_the_file_system_holds.rs`)
read the SDK's own `package.xml` in every package directory the row names,
so a copy a failed package step left reads as drift in `list`;
the copy this section is about carries every one of those records,
because an install that ended did write them,
so `list` still reads it as installed and still never reads the marker.
`dc1a48106a` (2026-12-01T06:30:58-05:00) has `prune --toolchain` say one line on standard error for each tool folder no
known lock names,
keyed to the folder and said before any deletion.
The note the draft of 2026-11-30T21:21:21-05:00 made in the Trace passage and on L-2 of this page is not in either place:
this page's rule puts what is no longer true here instead of there,
and this subsection is where the rule itself is stated.
The round of 2026-12-01 that mends the sentence `M2` of the second-pass read of `0.2.7-alpha.32` quotes leaves its
record at `doc/prune-names-the-android-copy-it-keeps-for-want-of-a-marker-2026-12-01.md`:
that run says one line for each copy it keeps for want of a completion marker,
the README says that no install re-installs such a copy unasked and names the two ways a person ends the state,
and the words this page's quoted sentence calls the owner's answer are named for what they are,
the session's taking of 2026-11-30T20:54:38-05:00 with the owner's veto open.

#### `runner.rs` is no longer one file

The read cites `runner.rs` by line throughout its Trace section and its Tests section,
and lists the file's length as a nit.
`9bf6742b33` (a merge of 2026-11-30T21:21:06-05:00) split it by what each part does:
at `origin/main` `src/toolchain/runner.rs` is 125 lines
and the code it held is in seven modules under `src/toolchain/runner/`,
with eight more files beside them holding their controls,
which answers that nit.
Every `runner.rs:<line>` in the read names a file that no longer holds that line;
the file names beside each mend are where its control sits at `origin/main`.

#### The stops a marker decides are four, and they are in a file of their own

The read's verdict on M-3 of the second-pass read of `0.2.7-alpha.30` says `arrival_stop` answers three stops,
at `shadow_identity/arrival_marker.rs:529-552`.
`6d274caacf` (2026-11-30T23:06:02-05:00) adds a fourth,
`TooManyHopsThroughAnotherProcess`,
for a chain that is handed from one shadow to another through a program a shadow started,
and its branch commit `8b55d6861c` moves the enum and its sentences to `src/shadow_identity/arrival_stops.rs`.
The read's own finding M-3 is still mended by the merge it names;
what changed after it is that the rule now has one more stop than the sentence counts.

### The nits, which are not counted findings

The nits at the end of the read's findings are outside its count,
so none of them is one of the entries this section lists.
Two of them can be placed here:
the nit against the length of `runner.rs` is answered by `9bf6742b33`,
and the nit about a control that asserts the words of a message rather than the states it lists was not placed,
because no merge names it and I did not read that control at `origin/main`.
The remaining two stand as the read wrote them.

### The old-copy sentence's promise, mended on 2026-12-01

Unapproved and non-final;
the owner declares completion.
The section named for the machine-wide arm of the old-copy upgrade sentence ends with a promise left open:
the sentence quoted there named the update of the scope's lock and no install,
and the update pasted as printed moved nothing.
This round ran it and mended the sentence in three commits:
`9f143b01b2` carries the two controls and is red,
`bc2e9b217b` carries the sentence,
and `cfeabc7e2e` carries the two README passages.

**Reproduced** over a disposable home laid out the way `tests/old_copies.rs` lays one out:
the plan pinning `cargo:monochromatic-git-policy-cli@0.4.5`,
cargo's record naming the old copy at `0.4.6`,
a managed `0.4.5`,
and `~/.local/bin/git` pointing at the old copy.
`mpm-shadow install --global --frozen-lockfile` printed the sentence,
run outside every checkout where a person pastes it.
That command pasted as printed in that home's shell exited 0 and printed:

```text
pinned    cargo:monochromatic-git-policy-cli
toolchain update: toolchain.lock.json is already current
```

and the copy and its link stood where they were.
The checkout's command did the same in a checkout,
which has the same gap.

**Why it moved nothing.**
The lock is derived from the plan,
and `resolve_origin` (`update_resolve.rs`) answers `keep(locked)` when the plan's request is exact and equals the locked one,
so a plan that pins the managed version makes `update` write the same lock text:
`the_update_itself` publishes only a text that differs.
No command but an `install` reaches the old copies at all,
because the only call sites of `retire_after_install` are in `sync/the_install_entry_points.rs`.
A machine-wide install keeps the copy even then,
because a global run searches no checkout (`visible_checkouts` in `old_copy_places.rs`).

**What the sentence says now.**
It names the plan file and the version its request has to ask for,
then the update and the install of its own scope,
and for a machine-wide run the checkout's install as the one that removes the copy:

```text
cargo's record says it is <crate> <copy's version>, newer than the managed <managed>; set the request of <tool id> in <the machine's plan file> to <copy's version> if it still pins <managed>, then run `mpm-shadow update -g <tool id>` and `mpm-shadow install -g`, and then `mpm-shadow install` inside a checkout, which is the run that removes this copy: a machine-wide install keeps it, because it does not search the checkouts
```

```text
cargo's record says it is <crate> <copy's version>, newer than the managed <managed>; set the request of <tool id> in <this tree's plan file> to <copy's version> if it still pins <managed>, then run `mpm update <tool id>` and `mpm install`: the install is the run that removes this copy
```

Those steps run as printed from the same fixture ended with:

```text
toolchain install: removed <copy> (old copy of <tool id>; the managed copy is <managed copy>; `cargo uninstall` removed it from cargo's record of <crate> <copy's version>)
```

with the copy gone and the link on the managed copy.

**The verb that is missing.**
No command of this tool raised a request the plan pinned,
so the sentence named the edit a person made:
`update` took tool names and `-g` and nothing else,
and `install <request>` adds a new entry rather than moving a declared one
(`target` and `collision` in `install_argument/`).
A verb like `update --to <version> <tool id>`,
or a removal of its own (`prune --old-copies`),
would have let the sentence be commands only.

Note of 2026-12-01T13:01:31-05:00,
added by the round that built it:
the paragraph above said "and the owner has not decided that".
The design rule "pnpm answers first" decides it,
because pnpm answers it:
`pnpm update <pkg>@<version>` writes a version back to the place the dependency is declared
(read from the source of `package/mpm-shadow/cli/README.md`,
"Design rule:
pnpm answers first",
whose words are the owner's:
"Please go with pnpm style instead of blocking questions that can be resolved by it on me").
So `mpm-shadow update <tool id>@<version>` exists,
the printed sentence names commands only,
and no removal verb was built:
an `install` that finds its tool current still reaches the old copies,
which `tests/old_copies/every_link_moves_and_the_old_copy_goes.rs` holds with `--frozen-lockfile`.
The two sentences quoted above are the words of this read's date;
`README.md`,
"When a copy stays",
holds the sentence as it prints now.

**The controls.**
`tests/old_copies/` held three about the machine-wide arm,
and it now holds five.
The two new ones read the sentence out of the run's report,
take every command it prints from the backticks,
make the plan edit its words ask for,
run each command where it belongs,
and hold that the old copy is gone:

- `the_machine_wide_sentence_steps_remove_the_old_copy` (`old_copies/the_printed_steps_remove_the_old_copy_machine_wide.rs`).
- `the_checkouts_sentence_steps_remove_the_old_copy` (`old_copies/the_printed_steps_remove_the_old_copy_in_a_checkout.rs`).

The fixture's `cargo` is a stand-in and says so:
a run in that home has no network.

**Statements above that are no longer true** stand as the round that wrote them wrote them:

- the sentence quoted in "The machine-wide arm of the old-copy upgrade sentence" is printed by no run now.
- that section says `precondition_reason` takes the run's `ScopeKind`,
  and it takes the run's `&Scope`:
  the sentence names that scope's plan file and commands.
- the promise that section leaves open is held by the five controls,
  for the shape its own reproduction used:
  a plan that pins a version.
  A plan that asks `@latest` moves only through a registry lookup,
  which no control here can run,
  because a program built in this worktree cannot reach one.
  That shape rests on the source and not on a run.
