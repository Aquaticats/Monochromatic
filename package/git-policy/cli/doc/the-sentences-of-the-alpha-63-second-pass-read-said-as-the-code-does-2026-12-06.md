# The sentences of the alpha.63 second-pass read, said as the code does

Status:
unapproved and non-final.
The owner declares completion.
Written on 2026-12-06 by the round on branch
`fix/git-policy-cli-the-commit-merge-and-push-sentences-the-alpha-63-read-named-say-what-the-code-does`.

## What this round is

The second-pass read of `0.6.1-alpha.63`
(`doc/second-pass-read-of-0.6.1-alpha.63-of-2026-12-06-commits-pushes-merges-and-the-rest.md`)
named printed sentences and doc lines that say more or less than the code does in the state that prints them:
N4,
K1,
K2,
K3,
K4 and K6.
None of them loses a person's work.
This round changes the words,
and the condition that picks a sentence in one place,
and changes no behaviour.
Every line number below is a line of this branch's tip.

## K1: a saved merge is made again, or kept and named

The wait in front of a merge the wrapper completes said the next command lands the saved merge
"unless what you typed would conflict there".
The make-again declines for more states than a conflict,
and each of them keeps the saved merge on its side reference and names it:
a branch that names nothing any more,
a branch already in the head the open merge made,
a fast-forward,
the person's own bytes at a path the merge writes,
a saved commit that is signed or cannot be read,
a save that kept no branch name to merge again,
a held index,
and any other reason `the_saved_merge_made_again_awaiting` finds.

The sentence now names the rule and the states it knows,
in the wait's first line
(`src/native/merge/merge_isolation_open_merge_words.rs:223` to `:230`),
in the line printed when the merge is saved
(`src/native/merge/merge_isolation_apply_findings.rs:258` to `:276`),
in `README.md:6074` to `:6083`
and in `SPEC.md:12246` to `:12255`.

## K2: the forwarded command's refusal is Git's own

The wait in front of a command the wrapper passes to Git said Git refuses it
"because a merge there has not concluded".
Git refuses some shapes for a reason of its own,
as for `git merge -q --abort` beside an open merge,
which waits the minute and then meets `fatal: --abort expects no arguments` with status 129
(`src/native/merge/merge_options.rs:322` to `:328`,
measured with Git 2.56.1 and written in `README.md:6062` to `:6064`).

Both lines of that wait now give the reason and the remedy to Git's own words,
so the first line says the command reaches Git where Git refuses it in its own words,
and that a second run is the remedy where those words name the open merge
(`src/native/merge/merge_isolation_open_merge_words.rs:277` to `:281`),
and the line the bound writes says the same
(`src/native/merge/merge_isolation_open_merge_words.rs:378` to `:381`).

## K3: the wait's last line promises the save where a save comes

The last line of the wait in front of a completed merge said its result "is saved beside the checkout",
and a merge beside an open merge that has staged a path the second merge changes is refused before any save
(`src/native/merge/merge_isolation_round.rs:401` to `:406`),
and a save can fail after that line too,
so the line promised what the lines after it took back
(`README.md:6006` to `:6013` says the same of the first state).

The line now says the merge stops waiting and is finished beside the checkout,
saved on a side reference where a save comes,
and that the lines after it say what stopped it otherwise
(`src/native/merge/merge_isolation_open_merge_words.rs:342` to `:345`).

## K4: a "not saved" line names what actually stood in the checkout

Two lines print when a merge could not be saved,
which are `a_merge_that_could_not_be_kept` and `a_merge_whose_save_could_not_be_recorded`,
and each of them stands on these lines of `src/native/merge/merge_isolation_apply_findings.rs`:
`:297` to `:314`,
and `:331` to `:351`.
Both said "another program holds this repository's index" whatever held the checkout,
and both offered to remove that lock,
while an open merge can be what held it:
the wait's bound ends with a save attempt,
and the record's identifier,
the side reference or the record itself can fail there
(`src/native/merge/merge_isolation_apply_save.rs:400` to `:447`).

Three clauses now build what each line needs from the hold the caller already carries,
so `what_stood_in_the_way` names that hold at `:179`,
and `when_the_bytes_come_back` names its ending at `:211`,
and `how_a_person_ends_it` names the person's own step at `:228`.
A lock is named as a lock,
with its removal;
an open merge is named as the merge that is open,
and the person is told to finish it or drop it.

The reason the line gives is the save's own,
not the side reference's alone:
a merge whose record could not be given an identifier never reached the side reference,
so the line says that neither part of the save stands
(`src/native/merge/merge_isolation_apply_findings.rs:304` to `:307`).

## K6: a count, a state and a wire name

- `src/native/commit/prepare_work_spans.rs:50` said the registry holds ten policies and that a commit
  takes thirty names.
  The registry holds eleven rows,
  and a commit names eleven at its pre-forward point,
  and the four content policies again at its post-commit gate,
  so fifteen policy names at most
  (`src/native/policy/policy_registry.rs`,
  `src/native/policy/policy_trigger.rs:101` to `:152`),
  and the work names are nine.
- `doc/the-states-issue-6383-leaves-free-2026-12-02.md` said R12 (a mistyped word) stays open.
  `33cf2f3438` merged the round that mended it,
  whose page is `doc/a-mistyped-word-never-runs-a-guessed-command-2026-12-03.md`,
  and the page now says so where it names R12 and says which states its own round left open.
- `SPEC.md:22153` named the wire word `index_in_use`,
  and the word a failure goes by is `index-in-use`
  (`src/native/landing/service_messages_of_a_failure.rs:102`,
  `src/native/service/service_protocol_messages_and_name_checks.rs:393`).

## N4: a platform sentence and two environment sentences

- `src/native/landing/service_messages_of_a_platform.rs:42` said that for a Linux account without a user
  service manager "a commit needs none",
  and it is printed right after "This computer cannot start the commit service on demand,
  so this commit was not made" (`src/native/landing/service_messages.rs:124` to `:127`).
  It now says what this program does there,
  which is that it cannot start the service on demand and stops rather than waiting for one.
  No release code builds `Activation::Unsupported`
  (`src/native/service/service_client_reach_service_the_waits_own_steps.rs:152` to `:155`),
  so no person meets this state.
  The sentence is kept and made true rather than removed,
  and the variant stays for the tests that render it.
- `src/native/push/push_deadline_advice.rs:59` and `src/native/push/push_failure_notice_words.rs:116`
  to `:119` said a variable set in a terminal never reaches the commit service.
  The service inherits the whole environment of the command that started it,
  which `service_server_start_spawns_a_detached_process.rs:32` carries through its `execv`,
  so a variable set in that terminal before the next command does reach it,
  and only one set after the command started does not.
  Both clauses now say that.

## The controls

Eleven controls were red by name from a failed assertion against the sentence they replace:
five in the library's target
and six in the executable's.
Three were shown failing with the old words put back for one run,
never committed:
K3's assertion in `the_wait_names_the_open_merge_and_ends_at_its_bound_leaving_it_alone`,
the open-merge arm of `the_line_of_a_merge_that_could_not_be_kept_says_what_stands`,
and the control this resume adds for `a_merge_whose_save_could_not_be_recorded`.
The logs are the round's own and are named in its report.

- `merge::merge_isolation_open_merge::tests::the_wait_names_the_open_merge_and_ends_at_its_bound_leaving_it_alone`
  holds K1's first line and K3's last line.
- `merge::merge_isolation_open_merge::tests::a_forwarded_commands_wait_says_what_becomes_of_that_command`
  holds K2's two lines.
- Two controls hold K1's two lines from a real run,
  and they are `binary_merge_never_fails::a_merge_asked_while_another_merge_is_open_waits_and_lands_on_the_head_it_made`
  and `binary_merge_never_fails::a_merge_that_outlasts_the_wait_is_held_and_the_open_merge_stands_byte_for_byte`.
- Two controls hold K2's two lines from a real run,
  and they are `binary_merge_never_fails::a_ff_only_merge_asked_beside_an_open_merge_waits_and_then_git_runs_it`
  and `binary_merge_never_fails::a_ff_only_merge_that_outlasts_the_wait_is_passed_to_git_unchanged`.
- One control is new and runs K4's state,
  where a merge stands beside an open merge whose side reference cannot be made,
  and it is this one:
  `binary_merge_never_fails::a_merge_beside_an_open_merge_that_cannot_be_saved_names_the_open_merge_and_no_lock`.
  It asserts that the line names the open merge,
  that no line names an index lock or offers its removal,
  that the command exits 0,
  that the branch did not move,
  that no side ref stands,
  and that the open merge stands byte for byte.
- The lock state of the same line is held by `binary_merge_lock_after_the_clear`'s control for a side ref
  that cannot be kept,
  which is `a_merge_whose_side_ref_cannot_be_kept_says_what_stands_and_the_next_command_puts_the_bytes_back`.
- `merge::merge_isolation_apply::tests::the_line_of_a_merge_that_could_not_be_kept_says_what_stands`
  holds the lock words and the open merge's words side by side,
  and its open merge arm was shown failing with the old clause put back for one run.
- `merge::merge_isolation_apply::tests::the_line_of_a_merge_whose_save_could_not_be_recorded_names_the_open_merge_and_no_lock`
  holds the sister line's three clauses in the open merge's state,
  which are what stood in the way,
  when the commit kept on the side ref can be landed,
  and how that merge is ended,
  and holds that no clause of the lock state stands there.
  It too was shown failing with the old lock clause put back for one run.
- `landing::service_messages::tests::messages_quote_their_constants_and_facts`
  which holds N4's platform sentence.
- Two controls hold N4's two environment clauses,
  and they are these two:
  `push::push_deadline_advice::tests::the_service_advice_reaches_the_service_and_the_terminal_advice_names_the_variable`
  and `push::push_failure_notice::tests::the_text_names_the_branch_the_commit_the_reason_and_the_remedy`.

## What was not changed, and why

- `README.md:5988` to `:5992` and `SPEC.md:12221` to `:12225` still list two of the states where the
  make-again keeps the saved commit.
  Neither says it lists all of them,
  and the read named neither,
  so the sentences that did claim to be the whole rule are the ones this round mended.
- The state where `the_branch_moved` refuses the save prints its own line,
  which is `a_merge_the_branch_moved_before_its_save`,
  and this round did not read it.
- No run met K4's open-merge state before this round,
  since the read's evidence for each finding is the source,
  and the new binary control here is the first real run of that state.
  The lock state K4 also names has a control that runs it for real,
  in `binary_merge_lock_after_the_clear_tests.rs`.

## What is open

- The words are the second-pass read's own reading of the code,
  and the owner has approved neither the findings nor these sentences.
- `Activation::Unsupported` is still built by tests only,
  so the platform sentence is still a sentence no person meets.
  Removing the variant is a change of the failure set and not of words,
  and it is left for the owner.
