# The failure sentences name a log and a stop this release's service has

Unapproved and non-final:
the owner declares completion.
This page is the round's own record,
written by an agent on 2026-12-06.

## What stood

The second-pass read of `0.6.1-alpha.63` found printed sentences that still name the unit model this release stopped writing.
Its page is `doc/second-pass-read-of-0.6.1-alpha.63-of-2026-12-06-commits-pushes-merges-and-the-rest.md`,
and finding N3 of it is the one this round mends.
Since `f071b3da5c` the status prints the address of the worktree's socket and no unit,
which `service_route_what_the_status_answers.rs` holds,
and no text of the program prints "Its unit is".
But the steps of a service that stopped said the status "names the unit that serves it",
and sent the reader to `journalctl --user --unit` "and the unit name the status printed".

Three constants and one sentence stood behind that.
`LOG_COMMAND` was `journalctl --user --unit 'monochromatic-git-policy-cli@*.service'`,
printed by the failures of a start that did not greet,
a commit the service could not finish,
a step that ran too long,
a wait that ran out,
an interrupt,
and a request that was still with the service.
A service a commit starts is no such unit:
the wrapper starts it as its own child,
as `service_server_start_spawns_a_detached_process.rs` does,
or in a transient scope of the command's own,
which `service_server_start_through_the_manager.rs` builds.
So that pattern reads nothing,
and the service's own lines are its log file and the journal under the identifier it stamps on them,
which `service_server_log_file_of_an_instance.rs` names.
`STOP_COMMAND` was `systemctl --user stop 'monochromatic-git-policy-cli@*.service'`,
printed for a client older than the running service.
In an account where an earlier release's units are still loaded,
that pattern stops every worktree's unit-run service at once,
which the status words of this release say a failure must never ask for.
The answer for a service that took a connection and said nothing is that passage,
and `service_route_what_the_status_answers.rs` holds it.
And the failure for a service of another release said "this worktree's unit was restarted",
"stops this worktree's unit",
"the program the units install",
and "the program those units start":
this release restarts no unit and installs none.

## What a person reads now

The log command is the identifier the service stamps on every line,
which is `journald_native_the_fields_of_one_entry.rs`'s `IDENTIFIER`:

```text
pub const LOG_COMMAND: &str = "journalctl --identifier=monochromatic-git-policy-cli-service";
```

A wrapper command's own lines carry `journald_native.rs`'s `CLIENT_IDENTIFIER`,
whose text is `monochromatic-git-policy-cli`,
so a read under that identifier holds none of the service's lines.
This workstation's journal was measured on 2026-12-06,
under `journalctl --user --identifier=<id> --since=-1d --lines=100000 --output=cat | wc -l`:
the identifier `monochromatic-git-policy-cli` gave 19793 lines,
and `monochromatic-git-policy-cli-service` gave 30874.
The two are different identifiers,
and neither is a prefix of the other.

The steps of a service that stopped name the address the status prints,
and the log file beside it:

```text
1. `{STATUS_COMMAND}` says whether that service answers, and names the address it answers at.
```

```text
the address the status printed, whose name ends `.log` where that address ends `.sock`.
```

That file is the instance's own record of the same lines:
its folder is the address's own,
and its name is the instance's,
ending `.log`.
`service_server_log_file_of_an_instance.rs` builds that path.
So the step names this worktree's service and never every service of the machine,
which the file's own control holds.
That control is `the_steps_of_a_stopped_service_name_the_address_and_the_log_file_beside_it`,
in the module `landing::service_messages::tests`.

The failure for a client older than the service names the wrapper's own stop:

```text
belongs to and stop the newer service with `{STOP_THE_SERVICE_COMMAND}`; then run the commit again. {NOTHING_CHANGED}"
```

`STOP_COMMAND` is deleted,
with its line in `source_guard/items_nameable_from_outside_release.txt`,
because nothing prints it any more,
and a published command that names a unit this release does not write is what a later round would print again.

The failure for a service of another release names this worktree's service,
and the link an earlier release's unit starts its program from:

```text
finishing the work it held is replaced by the next commit, which stops this worktree's service and starts the
```

The failure for a manager that did not answer says the status names the address:

```text
`{STATUS_COMMAND}` says whether it still answers and names the address it answers at. {NOTHING_CHANGED}"
```

The doc of `STATUS_COMMAND`,
the doc of the program link,
both steps' docs,
the doc of the status report,
and the status file's top doc say the same.
`SPEC.md`'s passage about the four things a stopped service says now names the address and the log file,
where it said the unit.

## Clauses no release can print, and why they stay

`service_messages_of_a_start_the_manager_did_not_finish.rs`'s `what_the_manager_said` and `what_this_command_asked` word what a service manager said about a unit.
`did_not_start` reaches them only from `ClientFailure::DidNotStart` carrying a unit's name,
and no release code builds one.
`ManagerWatch` has a single non-test occurrence in the crate,
its own definition,
and every `start_watch` a release builds is `None`.
So those clauses are unreachable from the release executable,
and the control walks every failure a release can build.
That control is `every_failure_a_release_can_build_names_no_unit_of_a_service_manager`,
in the module `landing::service_messages::tests`.
What it checks is four tokens in each rendering:
`@*`,
`--unit`,
`.service` and `systemctl`.
It is no search for the word "unit",
so a sentence that says "this worktree's unit" or "names its unit" without one of those tokens passes it;
the failures whose words this round rewrote are held by their own assertions beside it,
which name the sentences they read:
`the_log_command_reads_the_identifier_the_service_stamps_and_no_unit`,
`the_steps_of_a_stopped_service_name_the_address_and_the_log_file_beside_it`,
`the_failure_for_a_service_of_another_release_says_what_the_next_commit_does`,
and `the_failure_for_a_manager_that_did_not_answer_names_the_address_the_status_prints`.
A round that gives the client a watch again owes them the words this page gives the rest.

## The controls

Each was red by name before the words moved,
in a whole run of the library on a rented machine under the `landing::` filter.
That run started 1197 tests.
Of them 1192 passed,
5 failed,
and 11357 were skipped.
Each is green in the run after the words moved,
which started 1197 tests and passed 1197,
skipping 11357:

- `an_older_git_is_told_how_to_get_a_service_it_can_work_with`
- `messages_quote_their_constants_and_facts`
- `the_log_command_reads_the_identifier_the_service_stamps_and_no_unit`
- `the_steps_of_a_stopped_service_name_the_address_and_the_log_file_beside_it`
- `every_failure_a_release_can_build_names_no_unit_of_a_service_manager`

## The second run: the two sentences nothing asserted, and the `--user` the log command never carried

The branch's merge owner held the first run for two groups of rewritten sentences that no control read:
the four phrases of `OtherRelease`,
and the clause of `ManagerDidNotAnswer`.
The first run's walk looked for the tokens `@*`,
`--unit`,
`.service` and `systemctl`,
which neither group's old words held,
so nothing failed when those words moved.
The second run adds one control to each group,
red by name against the old words put back for one run and never committed:

- `the_failure_for_a_service_of_another_release_says_what_the_next_commit_does`
- `the_failure_for_a_manager_that_did_not_answer_names_the_address_the_status_prints`

`LOG_COMMAND` carries no `--user`,
while the README's own examples for the service did,
so the README's examples dropped it and the passage says why.
journalctl's words for the form without either option are that it shows "all messages that the user can see",
and its note on `--user` is that `--user` "only works if persistent logging is enabled",
which is a promise a failure sentence must not depend on.
Measured on this workstation on 2026-12-06,
both forms show the service's lines there,
so the choice is which one carries no condition.

Both controls were red by name in one run of the library on a rented machine,
which started 1200 tests:
1198 passed,
2 failed,
and 11358 were skipped.
The same filter after the words came back ran 1200 of 1200,
and the whole set after the last commit and the last merge of `main` started 1472 tests,
all of which passed,
with the whole `source_guard` module's 272 among them.
The second run touched three files:
`src/native/landing/service_messages_tests.rs` for the two controls,
`README.md` for the `--user` the examples dropped,
and this page.

## Which files this round touched

- `src/native/landing/service_messages_what_a_failure_gives_a_person.rs`:
  `LOG_COMMAND`'s value and doc,
  `STOP_COMMAND` deleted,
  `STATUS_COMMAND`'s doc,
  and the cite of a unit file that no longer exists.
- `src/native/landing/service_messages.rs`:
  the two sentences,
  the re-export of the deleted constant,
  and the doc of the program link.
- `src/native/landing/service_messages_of_a_service_that_stopped.rs`:
  the two steps and their doc.
- `src/native/landing/service_messages_of_a_start_the_manager_did_not_finish.rs`:
  the manager sentence and its doc.
- `src/native/landing/service_route_what_the_status_answers.rs`:
  the top doc of the status.
- `src/native/landing/service_messages_tests.rs`:
  the five controls.
- `src/native/source_guard/items_nameable_from_outside_release.txt`:
  the line of the deleted constant.
- `SPEC.md`:
  the two passages that said the steps name a unit,
  and that the manager's journal holds the service's lines.
- `README.md`:
  the two lines that sent a person to the command's identifier for the service's reason,
  and the passage on reading the service's log,
  which taught the unit's journal and two `--unit` reads and now names the instance's log file and the service's identifier.
