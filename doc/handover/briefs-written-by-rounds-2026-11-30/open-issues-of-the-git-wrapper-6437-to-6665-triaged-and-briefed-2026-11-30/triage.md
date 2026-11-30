# Triage of the Git wrapper's open issues 6665, 6661, 6653, 6649, 6648, 6516, 6479, 6474, 6442, 6438 and 6437

Unapproved and non-final;
a round wrote it on 2026-11-30,
against `main` as this worktree has it
(the branch point with `origin/main` was `c9e72edd1c`,
2026-11-30T05:53:20-05:00,
`git log -1 --format=%cI` of it,
and a later merge in the same round brought `origin/main` to `e5082d47a9`,
2026-11-30T07:15:33-05:00;
every quotation was checked against the tree again after that merge,
and the line numbers are the first branch point's).
The owner declares completion.

Every check below was made in this worktree,
by reading a file at the line named,
or by one search whose pattern is given.
The line numbers are `main`'s as of this branch point,
and `main` moves:
a round reads the file again.

## 6665: a_wrapper_whose_git_cannot_start_ends_with_status_two_and_its_words fails in the threaded run of its module and passes alone

Verdict:
**a brief is written**,
as `6665-a-forwarded-start-control-carries-no-state-another-test-set.brief.txt`.

The control is on `main` at `package/git-policy/cli/src/native/invocation/forwarded_git_failed_start_tests.rs:144`,
and it still starts each arm as a child test process through `child_request`
(`:324` names itself) with the marker variable `FAILED_START_CHILD_VARIABLE`,
and the child inherits this test process's descriptors.

Two pieces of the issue's reading are on `main`.
The words the failing runs carried come from `src/native/invocation/started_as_git.rs:581`'s `refusal_text`,
whose two arms the issue quotes:
`StartMode::Query` says "this is the program that a ... wrapper that runs as process N started as Git
to read the repository itself" (`:588`),
and the last arm says "this is a child of the ... wrapper that runs as process N and waits for its answer" (`:603`).
The process-wide state that decides which arm answers is the chain record:
`src/native/invocation/chain_starts_record.rs:172`'s `this_chain` is a `OnceLock` of the whole process
(`:173`),
and its own top doc says the marker is "carried in a small memory file whose descriptor every child inherits" (`:3`).

The cause is not measured here:
the issue says "which test sets the state" is not known,
and this triage ran no test,
so the brief's first step is the measurement.
`AGENTS.md`'s `SUF` binds it:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise".
One locating note,
offered as a lead and not as a finding:
`src/native/invocation/started_as_git_tests.rs` is the module's control of that record,
and the guide's section on inherited state names the same mechanism for issue 6514
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A child also inherits the records its parent holds").

## 6661: under load the account companion answers past its 100 ms deadline and a ZFS add falls back to the ordinary Git route

Verdict:
**a brief is written**,
as `6661-the-companion-deadline-is-measured-beside-a-build-and-the-fallback-says-which-route.brief.txt`.

The value is on `main` at `src/native/account_companion/companion_deadline.rs:46`
(`COMPANION_DEADLINE` = 100 ms),
with its margin at `:58` (97 ms),
and the doc beside both names the measurement it came from:
`doc/planning/cli-git-zfs-account-companion-cost.md`
and the harness `src/native/account_companion/companion_cost_measurement_tests.rs`,
an ignored test.
So the issue's second ask,
the source of the value named beside it,
is answered on `main`,
and the value is still sized from a measurement made on an idle-ish host:
"the slowest measured run plus the margin below" (`companion_deadline.rs:45`).

The issue's third ask,
what a person sees when the deadline is missed,
is partly answered on `main`:
`src/native/account_companion/companion_lines.rs:227` prints "managed add refused:
the account companion did not answer within its deadline (N ms);
this slot takes the reflink or ordinary Git route."
(`:38` is that route's word),
which names both routes and not the one the slot took,
which is what the issue asks for ("The arm that failed should then say which of the two it met").

What is not done,
and is the brief:
a measurement of the companion's answer times under a real build's load,
stated as a ratio to a control arm on the same machine in the same round with its range.
`AGENTS.md`'s `LQM` is what makes that the work:
"Shipped resource limits (unit caps,
timeouts,
size bounds) cite a workload measurement or owner decision beside the value".
The issue's own words say this must be a guest while the crate builds beside it;
the brief asks for that arm and says what a round may do instead where the guest cannot carry a build,
and the report says which was done.

## 6653: a removal stopped part way is not resumed, and the next git worktree remove of that slot goes to Git

Verdict:
**done already**,
by merge `2d5f167ae9`
(branch `fix/git-policy-cli-zfs-removal-entry-resumes-from-its-standing-plan-and-reads-a-persons-lock-before-it-destroys`,
merged 2026-11-28T05:13:57-05:00,
`git log -1 --format=%cI 2d5f167ae9`;
`git merge-base --is-ancestor 2d5f167ae9 HEAD` answers yes).

What I checked,
and what shows it is done and not only attempted:

- The removal's entry takes a slot a destruction plan names:
  `src/native/worktree_copying/worktree_removal_of_a_bound_clone.rs:344` to `:350` lists
  `SlotRouteState::PendingRemoval { .. }` among the states it answers,
  where the issue measured a `None`.
- The plan reaches the resume path rather than a fresh removal:
  `:378` to `:390` reads the plan from that state and hands it to the removal,
  with the comment "A standing plan is the record of what an earlier run destroyed,
  so the removal this spelling runs is the one that resumes it".
- `SPEC.md:7097` states the behaviour the issue asked for:
  "`git worktree remove <slot>` resumes the plan".
- The round that made it committed controls:
  `worktree_removal_of_a_bound_clone_tests.rs` grew 81 lines,
  and `worktree_clone_removal_proof_and_plan/removal_resume_tests.rs` 178,
  in that merge's stat.

What this does not settle,
said here so the coordinating session can route it:
the merge's own handover entry
(`doc/handover/cli-git-rust-implementation.md`,
the section on the lock control and 6653) records three choices waiting for the owner,
and two guest arms that still assert the refusal the release gave before the removal was switched on
(`binary_zfs_managed_lock_guest_tests.rs` and `binary_zfs_slot_state_guest_tests.rs`).
The issue's last unknown,
what a removal does at a clone mounted at the staging folder,
is answered in the code by a refusal and `doctor`'s own line (`SPEC.md:6625` to `:6629`),
and no brief of mine takes any of those three choices.

## 6649: a 17-byte file named `add_route` appeared in the package folder after test runs, and its writer is not known

Verdict:
**a brief is written**,
as `6649-no-test-writes-a-relative-add-route-file-or-the-writer-is-named.brief.txt`.

What I searched,
and what it answered:
`rg -n 'add_route' --glob '!target' .` from the package folder finds the module `worktree_clone_add_route`,
`source_guard/add_route_issues_no_destroy_tests.rs`,
`add_route_plan`,
and one comment naming `add_route_gate.rs`;
no source writes a file named `add_route`,
and `ls add_route` in the package folder answers `No such file or directory`
(a clean worktree,
so the file is not there now).

That search cannot settle the issue,
because the issue asks for a run:
the four modules named,
each with the guide's flags,
and the untracked files under the package folder listed after each.
The guide's rule is why the run and not the search:
"Never write a fixed path outside the fixture root (no `/tmp`,
no shared name under the build folder)."
The same guide's flags are quoted in the brief.
The brief is small and its kind is `test`,
because the answer may be "no test writes it",
which the round says in its report and the coordinating session then closes.

## 6648: a slow git worktree remove removes the worktree and then fails with "is not a working tree"

Verdict:
**a brief is written**,
as `6648-a-removal-that-succeeded-exits-zero-once-and-says-what-it-removed.brief.txt`.

Nothing on `main` records a fix:
the only record of it is the coordinating session's line
(`doc/handover/cli-git-rust-implementation.md:5629`),
and no branch of `origin` names it
(`git for-each-ref` searched for `6648`).

The code path the failure runs through is on `main`:
`src/native/worktree_copying/worktree_copy_forward.rs:363` to `:372` hands a removal to the subvolume destroy,
and that function's own comment says `None` leaves the whole command to Git while a removal that
"destroyed the files but could not remove the registration fails the command with the repair steps and
is never handed to Git,
whose removal would find the worktree already gone".
`SPEC.md:3725` to `:3735` states one path that lands in Git's own sentence for exactly this shape:
the spelling with a separator after the last name,
whose folder answers "is not a working tree" once the folder is moved aside,
and "the wrapper's reading of a path whose folder is gone answers nothing for that spelling,
which leaves the command to Git".

The cause is not measured,
and the issue says so itself
("whether the code on main still does this has not been looked at"),
so the brief begins with the reproduction and the reading.

## 6516: the version-cache controls start a fixture Git another thread's fork still holds open for writing

Verdict:
**done already**,
by commit `45a3904554`
("fix(git-policy-cli):
the version cache controls write their fixture Git in a child of their own",
2026-11-26T16:46:05-05:00,
which closes issue 6517,
`git log -1 --format=%cI 45a3904554`;
`git merge-base --is-ancestor 45a3904554 HEAD` answers yes).

What shows it is done:

- Each of the four controls the issue names runs its body in a child of its own:
  `src/native/invocation/git_version_cache_tests.rs:182` (`the_cache_is_private`),
  `:243` (`an_executable_rewritten_with_other_size_is_noticed`),
  `:268` (`a_same_size_rewrite_with_the_old_mtime_is_noticed`)
  and `:438` (`without_a_cache_or_an_identity_nothing_is_recorded`),
  each through `run_the_body_in_a_child_of_its_own` with a comment saying why.
  The file holds 13 `#[test]` lines and 12 such bodies,
  counted by `grep -c`.
- A guard now refuses the shape the issue reported:
  `src/native/source_guard/no_control_writes_a_fixture_git_in_the_run_tests.rs`,
  added by the same commit,
  whose top doc records the measurement
  (eight threaded runs,
  two failing,
  and the traced descriptor and its holder).
- The module's own record agrees:
  `doc/troubleshooting/git-policy-cli-a-fixture-git-is-refused-with-etxtbsy.md:11` says
  "issue 6516 reports the same defect with its own measurement".

I ran no test for this verdict.
The evidence is the code and the guard,
and the guard is the thing that keeps the shape out.

## 6479: four binary controls fail on wall-clock bounds when the host is loaded

Verdict:
**a brief is written**,
as `6479-controls-that-fail-on-a-wall-clock-bound-wait-on-the-event-they-are-about.brief.txt`,
which also covers entry 4a of 6438.

What is still on `main`:

- `src/native/binary/binary_option_order_guard_tests.rs:372`
  (`no_commit_the_wrapper_builds_has_its_own_option_after_the_separator`) runs each case through `run_logged` (`:67`),
  which builds the command with `bounded_for(..., COMMIT_BOUND_SECONDS)`,
  and both of that control's own bounds are wall clocks:
  `COMMIT_BOUND_SECONDS` is `"120"` (`src/native/binary/binary_commit_tests.rs:37`) for the logged runs,
  and `NATIVE_GIT_BOUND_SECONDS` is `"60"`
  (`src/native/binary/binary_support_program_names_and_time_bound.rs:34`) for the fixture's own native Git reads,
  which is the bound the gate's message named.
  So the wall clock the gate met is still there,
  whether or not its size changed.
- `src/native/binary/binary_support_observation_tests.rs:357`
  (`a_bound_counts_from_the_commands_own_start`) still asserts `elapsed < ALREADY_SPENT_PATIENCE` (`:392`),
  a quarter of the 4 s bound (`:139`,
  `:152`),
  and the wait it drives panics after `REAPING` = 5 s
  (`binary_support_observation_bound.rs:73`,
  `:236`):
  the message the gate printed,
  "ended at its bound of 4s and not reaped within 5s".
- The two `worktree_copy_forms` controls
  (`binary_worktree_copy_forms_tests.rs:102` and `:143`)
  now run through `run_wrapped` and the supervisor that watches for progress,
  so that one may be already answered;
  the brief says to measure each of the four and fix what still fails.

The library control the issue's comment adds,
`commit::commit_prepare_part_durations::tests::a_git_step_inside_a_stretch_is_taken_out_of_it_and_named_beside_it`,
is answered on `main`:
it now plants the step with `note_step("git add", Instant::now(), Duration::from_millis(500))`
and asserts the stretch's own time (`commit_prepare_part_durations_tests.rs:80` to `:118`),
which is the relation the comment asked for and not a bound on how soon the thread ran,
so the brief leaves it alone and says so.

The brief's own basis is the guide's rule for a control's bound:
"A bound in an assertion holds under this host's load,
because other sessions build on it all the time".
The debt is item 7 of `package/git-policy/cli/doc/debt-ledger-2026-11-25.md`
("Test waits without deadlines,
sleeps as synchronisation,
and wall-clock bounds").

## 6474: 181 test child starts still name no owner, and a sleep outlives the parent-death signal here

Verdict:
**two briefs are written**,
because the issue holds two pieces of work:
`6474-every-test-child-start-names-its-owner-and-the-ledger-is-empty.brief.txt`
and `6474-a-child-that-ends-at-its-parents-death-does-so-for-hosts-with-any-program.brief.txt`.

The ledger has shrunk since the issue was filed:
`src/native/source_guard/test_children_not_yet_owned.txt` holds 142 sites today
(`grep -c -v '^#\|^$'` of that file),
where the issue counted 181,
and its own header says the list "can only shrink".
The guard that reads it,
`src/native/source_guard/test_children_owned_tests.rs`,
fails on a bare start the ledger does not name and on a ledger line whose site is gone,
so the sweep is mechanical and provable.

The second piece is measured in `doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md`,
the section "`PR_SET_PDEATHSIG` ended a helper but not `/bin/sleep` here (2026-11-25T23:00:00-05:00)",
and its last line is the open question:
"The cause of `/bin/sleep` outliving the parent-death signal is not established."
That is one task of its own,
and it is not the ledger's.

## 6442: a landing's word-level merge pass may name its repository from the wrong directory when the command line used a relative -C

Verdict:
**a brief is written**,
as `6442-the-word-pass-names-its-repository-from-the-directory-the-command-ran-in.brief.txt`.

The defect the issue describes is on `main`,
at lines 116 and 131 of `src/native/landing/service_replay_the_word_pass.rs`
(the issue cites line 458 of `landing/service_replay.rs`,
which the file has since been split out of):
the top request's selection is computed from `site.cwd` (`:116`),
and the word pass's own selection is computed from `top` (`:131`),
the directory Git discovered,
which is the argument the selection's own documentation forbids:
"`directory` must therefore be the directory the command runs in,"
(`src/native/invocation/repository_selection.rs`,
its doc for `from_global_options`).
The comment beside the call says what the selection is for:
"carried here:
a Git directory beside the work tree is found only when it is named."
No control reaches the word pass in a `cfg.git` beside `wt` fixture,
which the issue says and which a `rg` of `src/native/landing` for `word_pass` does not contradict.

## 6438: unreproduced faults seen once on 2026-11-13 and 2026-11-14 that no run or issue has taken up

Verdict:
**a brief is written**,
for three of the five entries,
in three briefs;
the rest are named here with what each needs,
and none of them is briefed:

- `6438-a-relative-pathspec-is-read-from-the-commands-directory-and-only-git-refuses-it.brief.txt` takes entry 2.
- `6438-a-fresh-commit-services-first-commit-is-measured-against-a-later-one.brief.txt`
  takes entry 5's latency observation and,
  in the same subject,
  the two markers it leaves.
- entry 1,
  the gate container task that cannot run one named test,
  is **the owner's to decide**:
  the issue's own sentence is "Whether the task should take a test filter is a decision.",
  and the task still accepts only the three options
  (`package/git-policy/cli/bin/test-native-container.ts:89`).
- entry 3,
  a volume that goes away after the removal pass listed it,
  is **not found on `main` in the shape the issue describes**:
  the removal that goes around a volume has a report for a volume that has gone by the time its pass
  ends (`src/native/worktree/worktree_removal_goes_around_a_foreign_volume_reports.rs:274`),
  which is the sentence the round for that shape added,
  and `rg -n 'fix what the reason names' src/native` finds `fix what the message names` in push
  retry words and no removal sentence of that shape.
  A round that reproduced it would have to run a removal whose volume disappears,
  which is a removal's order and a deletion,
  and that is not a brief of mine.
- entry 4 has three sightings:
  its landing control (`a_push_goes_out_while_a_review_and_a_trash_are_held_claimed`)
  still asserts a wall clock (`PUSH_BOUND` = 10 s,
  `src/native/landing/service_work_items_side_by_side_tests.rs:1118`,
  `:1318`),
  so it is briefed,
  but in the 6479 brief rather than here,
  because it is that issue's own defect class;
  the `package_repair_command.rs` start test is not identified ("this may be the same" as 6399),
  so no brief names it,
  and the coordinating session decides whether it is 6399's;
  the "still waiting for git rev-parse ... after 5 seconds" line is a notice of a wait that ended,
  and no defect is shown for it here.
- entry 5's other half,
  the two prestaged markers that stand until the next service start,
  is **answered by the code's own design**:
  `src/native/landing/service_index_prestage.rs` says at most two files exist for the service,
  they are removed when the service ends or the batch a marker was made for is passed,
  and they name this process so the next service removes what a crash left.
  So the site is intended and the brief on entry 5 says so in its report rather than removing it.

## 6437: when the service program cannot load under a low descriptor limit, the wrapper says the account has no user service manager

Verdict:
**a brief is written**,
as `6437-a-service-that-cannot-load-under-a-low-descriptor-limit-is-not-called-a-missing-manager.brief.txt`.

The defect is on `main`,
and it is two lines:
`src/native/service/service_provision_host_and_manager.rs:207`'s `platform_without_manager` returns
`Platform::LinuxWithoutUserServices` for every Linux (its `cfg!(target_os = "linux")` arm),
and `src/native/landing/service_messages_of_a_platform.rs:40` prints "This account has no user service manager.
Turn it on with `{LINGER_COMMAND}` ...".
A search for a separate answer finds none:
`rg -n 'RLIMIT_NOFILE' src/native` finds the limit only in the binary controls' resource-limit helpers
and in a merge corpus,
and `rg -n 'cannot load|could not load' src/native` finds the rules-file loaders and the configuration,
never a service program.
The fixture the brief points at exists:
`src/native/binary/binary_support_resource_limits.rs` sets `RLIMIT_NOFILE` between `fork` and `exec`,
and `src/native/binary/binary_fault_limits_tests.rs` is the control family that runs the wrapper and the
service under it.

## The form of the briefs here, and one conflict in it

Each brief is a plain-text file ending `.brief.txt`,
one field to a line,
in the form the coordinating session gave,
because the instructions of 2026-11-30 about 06:57 set that ending for a brief.
`triage.md` is the only Markdown file in this folder.

One field carries a leading space:
` CPU: 400`,
not `CPU: 400`.
The repository's own forbidden-strings rule refuses the second spelling,
and a commit of these files was refused with it:
`Forbidden string matched at line 5 (rule ncd-reserved-shortcodes)`,
whose rule is `forbidden-strings.append.txt`,
the line `/^(?:(?:INF)|...|(?:CPU)|...):/`,
and whose comment says what it is for
("AGENTS.md shortcode labels reserved against the NCD rule").
A line that begins `CPU:` is read as such a label,
so the form's own field name collides with it,
and a script that reads a brief must allow leading whitespace before a field's name.
The way not taken is to rename the field,
which is the coordinating session's to decide,
and the other way not taken is to change the rule,
which no round may do (`AGENTS.md`'s `LN7`).

The same collision is already on `main` for the folders beside this one:
`git monochromatic-git-policy-cli check --policy security/forbidden-strings` answers with a finding at line 6 of
`doc/handover/briefs-written-by-rounds-2026-11-30/handover-open-issues-of-the-git-wrapper-from-6404-to-6436-are-triaged-and-a-brief-is-written-for-each-that-is-ready/6404-the-process-limit-fault-control-names-its-cause.brief.txt`,
which is its `CPU:` line.
So a later commit that touches any of those files is refused by the same rule,
and the coordinating session is the one to settle whether the field or the rule moves.

## What this triage did not do

No test or build ran for a verdict here,
and the linter ran on this file alone:
the instruction is one cheap command where one settles an issue,
and each verdict above rests on a file read at the line named or on a search whose pattern is given.
The two exceptions are the `grep -c` counts of the version-cache file and the child ledger,
and `ls` of one path.
Nothing in `main` was changed.
