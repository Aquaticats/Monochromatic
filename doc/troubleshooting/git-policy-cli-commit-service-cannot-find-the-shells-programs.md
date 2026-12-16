# The commit service cannot find the programs the committing shell has

## Symptom

A commit lands and its automatic push is refused with
`monochromatic-git-policy-cli: this push was stopped before it sent anything.`
and,
on the old text,
`git-lfs was not found in any directory of PATH.` The same push typed by hand in the same shell succeeds.

Measured on 2026-11-12 in two linked worktrees:
the commit service's `PATH`,
taken from the systemd user manager that started it,
held no folder `git-lfs` is installed in,
while the shell that made the commits had one.
Both commits landed and both pushes were refused for a program their own shell could start.

## Root cause

The commit service runs the push as its own child,
so the push searched the environment the manager started the service with.
Nothing of the committing shell reached it:
a wrapper command may start no program beyond the Git it forwards,
and the service is a long-lived process of another cgroup and another environment.

Two `GIT_*` variables make the same gap worse than a missing `git-lfs`:

- `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` are whole command lines,
  and a command line can hold a password,
  so the working directory of a repository was never a place to copy them into.
- `GIT_SSH` and `GIT_EXEC_PATH` name a program and a folder outright,
  and the manager's values name programs the person never chose.

An earlier fix wrote the five values into
`<git-dir>/monochromatic-git-policy-cli/push-programs.json` at the start of every commit.
That record was never removed,
a typed push never refreshed it,
and a killed write left it whole in a `.push-programs.json.<random>.partial` beside it,
so a credential outlived the command that owned it and every process of the account could read it.

## What the current release does

The owner's decision of 2026-11-12T11:58:45-05:00 is "Memory only".

- The five values (`PATH`,
  `GIT_EXEC_PATH`,
  `GIT_SSH`,
  `GIT_SSH_COMMAND`,
  `GIT_PROXY_COMMAND`) travel with the commit request and with the wake that announces a push record,
  are held in the service's memory against that record's own id,
  and are dropped when the record can no longer run:
  when its push lands,
  fails for good or is skipped,
  when a retry plan that carried it is dropped or replaced by another push's plan,
  when a batch that carries it is given back,
  when the recovery gives the record up after its tries run out,
  when a repository the filesystem proves gone ends its plans,
  and when the committing wrapper settles or removes the record itself,
  which tells the service which records can no longer run.
  None of the three transport values,
  and no value at all except the folder list a missing-program refusal names,
  reaches a file,
  a record,
  a journal line or a log.
- The five names the service's own environment held are removed from a push that carries a list,
  so a value the manager fixed never stands in for one the shell set,
  and a value the shell left unset never comes back from the manager.
- A push record keeps one flag and no value:
  whether the command that asked for the push chose `GIT_SSH`,
  `GIT_SSH_COMMAND` or `GIT_PROXY_COMMAND`.
  The journal's intent keeps that flag per commit,
  so a service that restarts re-holds the push with it.
- A push record a merge,
  a cherry-pick,
  a revert,
  an applied patch or a pull leaves names the command whose programs are coming,
  in a field of its own (`programsFrom`,
  `src/native/landing/push_record_waiting_for_its_programs.rs`).
  The value is that process's identity,
  `<boot id>/<pid>/<birth identity>`,
  and never a name or a value of an environment:
  a round leaves such a record in `pending` while that command lives and this service holds nothing for it,
  takes it as soon as the wake's values are in the service's memory,
  and takes it as it always did once that command is proven gone,
  so a command killed between its record and its wake loses the push nothing.
  The journal says which records a look left and when it looks again,
  and a command says the sentence about such a push,
  with the process that owes it and what the push does when that command ends.
- A push whose transport the command chose,
  and whose settings a restart took away,
  stops before it runs,
  says nothing was sent through another transport,
  and prints the one command that pushes (the command the service itself would have run).
  The words name both ways the settings can be gone:
  a service started again since,
  or a command that could not reach it.
- The missing-program refusal names the program,
  every folder of the list it searched,
  and where that list came from.
  A list that came with the request is remedied with a commit made again,
  which hands that shell's list over again;
  a push that searched the service's own list is remedied with a push by hand once from a shell that holds the program,
  which searches that shell's own `PATH`.
- The first command that meets a `push-programs.json`,
  or a staging file of one of its writes,
  removes it and says so in the wrapper's own log.
  A link of that name is removed itself,
  never what it points at,
  and nothing else in the folder is touched.

## Verification

- `a_commit_and_a_typed_push_write_neither_command_line_anywhere` sweeps the fixture's Git directory,
  runtime directory,
  state directory and home for a planted command line,
  and finds it before removing it,
  so the search is proved able to see a value on a disk.
- `the_service_push_searches_the_list_the_command_that_asked_gave` builds a push record with a list held for it and
  without one,
  and reads the marker each push's environment carries:
  the command's list is searched and named for the record whose values the service holds,
  and the service's own list and its own name for a record it holds nothing for.
- `a_push_a_restarted_service_has_to_try_again_stops_and_names_the_command` kills a committing wrapper once its gate
  approved the push and before it promoted the record,
  stops the service that holds the settings while the record waits where no round looks,
  promotes the record as the killed command would have,
  starts the next instance,
  reads the words on the next command,
  and runs the command they print against a real bare remote.
  `doc/troubleshooting/git-policy-cli-a-control-stops-a-service-no-command-reaches.md` says why it does each step.
- `the_missing_program_message_names_the_list_the_command_that_asked_gave` reads the refusal of a push whose values came
  with the request and proves it names the shell's folders and the shell's own `PATH` as the one to install the program
  on,
  never the commit service's list.
- `the_record_an_unreleased_branch_wrote_is_removed_by_the_first_command` writes both shapes of the old record,
  runs one command,
  and proves no value of either is left on any disk.
- `a_later_push_that_lands_gives_up_the_values_of_the_plan_it_cancels` and
  `a_plan_replaced_by_a_later_pushs_plan_gives_up_the_values_of_the_record_it_carried` give a retryable push a plan
  and then end that plan the two ways a later commit ends it,
  by landing and by failing retryably in its place,
  and prove the older record keeps no value while asserting it held one before.
- `a_push_the_recovery_gives_up_on_gives_up_the_programs_it_held` drives the real recovery over a push on its last
  hold,
  so the record moves to `failed` by the step no handler performs,
  and proves it keeps no value while asserting it held one first.
- `a_record_settled_where_no_service_runs_starts_none_to_tell_it` proves the message that gives a record's programs
  up asks the manager for the unit's state first,
  starts no service,
  and waits for no start,
  while `a_running_service_is_told_which_records_can_no_longer_run` proves a service that is running is told exactly
  the records the command named.
- `push_programs_end_to_end::a_merges_push_is_not_run_with_the_services_own_list_while_its_programs_travel` forms the
  window itself.
  A wrapped merge is held at the phase marker `push-record-written`,
  which the trigger reaches after the record is on disk and before it reads the route or wakes the service;
  a record of upkeep queued beside the merge's record tells the control that the service's claim step ran over that
  queue,
  because a look claims every record of the kinds it holds in one step;
  and the merge is only then released to hand its programs over.
  Both arms run in 5.5 to 8.3 s against a fixture service that is running and looking,
  and every service and wrapper they start is a child of the control.
- `push_record_waiting_for_its_programs::tests` controls the field and the rule on their own:
  a record written with a command reads it back,
  a field that names no process is no command,
  a look leaves a record whose command lives and takes it once the values are held,
  and a record whose command is gone is claimed as it always was.
- `landing::service_handoff::tests::a_push_record_waiting_for_its_commands_programs_is_named_as_waiting_and_not_as_queued`
  proves the sentence a command says,
  that it never claims no service looked,
  and that the same record is the queued line again once its command is gone.

## What the round that closed the window measured

`doc/` and this record hold what was run,
not the round's scratch folder,
which expires a day after its last change.
An ellipsis inside a quotation stands for a value this record leaves out:
the push record's own id,
the process number of the command that wrote it,
and the repository's path.

- The window holds on `main`.
  With the claim step's guard removed,
  which is `main`'s decision,
  the control failed in 5.9 s at its assertion:
  the merge's push record was gone from `pending` and nothing was in `claimed`,
  the person's next command printed "The backup push of branch main for commit 9d547e1 was not made,
  so that commit exists only on this computer for now",
  then the stop with its reason and "Run this in ...:
  git push origin refs/heads/main:refs/heads/main",
  and the stand-in `git-lfs` of the shell's list never ran.
  The service's own line about the push says `outcome=skipped push_ms=0` and the same stop.
- With the rule in place the same control passed in 5.9 s and 5.5 s,
  which are the two runs of the code this record describes,
  and in 7.5 s and 5.8 s in earlier runs of it before the person's line was read.
  The service wrote,
  once per look while the command lived,
  "the look left 1 push record waiting for the programs of the command that asked for their push,
  so the push cannot search or speak as that command would until they arrive or that command ends:
  ... (process ...);
  the look is made again in 5 seconds".
  After the release the push landed,
  the stand-in recorded `request-mark=set`,
  `path-has-the-shell-folder=yes` and `ssh-command=the-fake`,
  and the person's next command printed
  "the push of ... of refs/heads/main waits for the programs of the command that asked for it
  (process ...),
  which still runs and has not handed them over yet;
  no round of the commit service runs that push with its own list while that command lives,
  and a push whose command chose GIT_SSH,
  GIT_SSH_COMMAND or GIT_PROXY_COMMAND stops rather than speaking another transport once that command is gone".
  That line was written again on 2026-12-01 by the round for issue 6805,
  which found that a command cannot read the memory those values are held in:
  it now says "which still runs;
  no round of the commit service runs this push with the service's own list while that command lives,
  so it runs once those programs have been handed over or once that command ends,
  and a push whose command chose GIT_SSH,
  ...
  once that command is gone".
  The quotation above is what the run this record describes printed.
- What was not measured:
  a production cold start through socket activation.
  The fixture starts the service itself and has no user manager,
  so the runs in section `What the round that closed the window measured` are a service that was already running and looking.
  A service started by the wake remembers the values before its first round,
  and its first look is a bound of `LOOK_AGAIN_AFTER` away,
  so the rule covers that order as well,
  but no run here met it.

## Limits

- A service that restarted holds nothing,
  so a push whose command chose a transport stops there.
  That is the decision:
  speaking another transport would use credentials nobody chose,
  and writing the values is what this change removes.
- A push an earlier release queued carries no list,
  so it searches the service's own and its refusal says so.
- The window issue 6332 named is closed:
  a merge's,
  a cherry-pick's,
  a revert's,
  an applied patch's or a pull's own push record is written before the wake that carries its values,
  and it names the command whose programs it waits for,
  so a round that meets it in that window leaves it and says so.
  What remains is narrower and named:
  a record an earlier release queued names no command,
  so it is claimed as it always was and either searches the service's own list or stops with the words above;
  a record whose command lives and whose wake never reached any service waits for that command to end:
  the hand-over's own greeting bound ends the wake
  (`HAND_OVER_GREETING_WAIT`,
  two seconds),
  and the next look of a running service takes the record,
  so the push waits one look of `LOOK_AGAIN_AFTER` at most;
  and a service that restarted after that command ended holds nothing for the record,
  which is the first limit above.
  A commit's own push carries no such field,
  because the service writes its record and holds its values in the same step.
- The values are a few hundred bytes per push in flight;
  a service that keeps running holds them until each record settles,
  or until a plan that carries the push gives it up.
- `GIT_ASKPASS` and `SSH_ASKPASS` are not carried:
  the service's pushes set the never-prompt pair,
  so a login prompt cannot be carried either.
