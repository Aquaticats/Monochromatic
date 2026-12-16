# A command's reading of a push record says only what a command can prove

Status:
unapproved and non-final;
the owner declares completion.

Issue 6805.
The Low finding L1 of the two reads of `0.6.1-alpha.59`
(`second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-commits-pushes-merges-and-the-rest.md`),
and its place on the page that sorted those findings
(`where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md`,
the heading `L1 at line 123`).

## The defect

The programs a push must search and speak with are held in the memory of the commit service process
that will run that push,
in one process-wide list (`service_push_programs_held_in_memory`,
`static HELD`).
`held` answers from whichever process calls it,
and a command's copy of that list is empty for the command's whole life.
Every record therefore answered "not yet" when a command asked whether its programs had been handed over,
and it answered that in every state,
whatever the service held.

Two things followed.
The line a person reads ended "which still runs and has not handed them over yet",
and the second half of that is a fact about another process's memory.
And the record was named that way instead of as a queued push,
on a reason the command could not have.

Red,
at this branch's base commit `a6a8b97f7f`,
on a rented machine
(`native:rented:test` with `push_record_waiting_for_its_programs`:
`9/10 tests run: 7 passed, 2 failed`,
whole output kept as the round's own log):

- with the values in the memory of the process that stands in for the service,
  the queue as a command reads it named the record not at all
  (`left: 0`,
  `right: 1`),
  so the record was left out of the line and the wake;
- the line about the same record still said,
  in full,
  "the push of … waits for the programs of the command that asked for it (process …),
  which still runs and has not handed them over yet;
  …".

## What a command can prove

`src/native/landing/push_record_waiting_for_its_programs.rs` now holds two readings of one record,
over one private reader of its bytes:

- `reading_in_the_service`,
  the look of the process that holds the values:
  a record whose programs are here is claimed like any other,
  and one whose command still owes them is left where it is;
- `reading_in_a_command`,
  which answers only that the command that asked for the push lives,
  because that is the one part of the state a command can see.

`waiting_records`,
the way a command reaches the queue,
reads `reading_in_a_command`;
`work_item_claim_taking`'s look reads `reading_in_the_service`.

The sentence a command prints no longer says that the programs have not been handed over.
It says what holds in every state:
no round of the commit service runs this push with the service's own list while that command lives,
so it runs once those programs have been handed over or once that command ends,
and a push whose command chose `GIT_SSH`,
`GIT_SSH_COMMAND` or `GIT_PROXY_COMMAND` stops;
it speaks no other transport once that command is gone.

What the record is named as,
and that no wake goes with it,
is unchanged,
because this package's `SPEC.md` states both,
and the reason it gave for the missing wake is corrected there:
a running service looks at this repository's records by itself within `LOOK_AGAIN_AFTER`,
so a wake from a command would ask for a look that is coming anyway.

## The records this rests on

No file under `doc/decision/` and none under `doc/planning/` states this behaviour.
The one record of it is this package's own `SPEC.md`,
whose paragraph on the queued line and whose paragraph on the record's field are corrected in the same branch.
`doc/decision/cli-git-push-programs-are-held-in-memory.md` decides where the values live,
which is what makes a command unable to see them,
and decides nothing about the words.

## What was not verified

- The service's own look was not run against a real service holding real values in this round:
  the control puts the values in the memory of the process that stands in for the service,
  which is the same function the service calls.
- No control counts the journal lines a look writes while such a record waits.
- Nothing here measures how long a push waits while the command that owes its programs is stopped:
  the record waits while that command lives,
  and a stopped command is still alive.

## A choice for the owner

The other way the issue allows is for a command to ask the service what it holds,
with a message of its own on the service protocol,
instead of reading the record and saying only what the record shows.

What that would do for a person:
a command that met a record whose programs the service already held
would name it as a queued push and wake the service,
rather than saying that the push waits for the programs of a command that lives.
The push itself goes out either way,
within the service's own look (`LOOK_AGAIN_AFTER`,
five seconds) in the state this branch leaves.

What it costs:
a new client message,
its answer,
and a service that must hold the values for a repository no round has looked at yet;
a command showing notices would reach the service on every command that meets such a record,
where today it reaches it only when a queued push is named;
and the words would still have to say what a command does when no service answers.

This branch does not build it,
because a change to what the tool sends is not a change this round's records decide.
