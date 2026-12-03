# A commit whose admission record cannot be written, and the sentence that names why

Unapproved and non-final:
the owner declares completion.
This page is the round's own record of issue 6289,
written by an agent.

## What stood

The commit service writes one file per request before it lands the request,
`busy/<id>.decision` inside the instance's journal,
which the unit names as `<state>/monochromatic-git-policy-cli/service/<instance>` under `$XDG_STATE_HOME`
or `~/.local/state`
(`src/native/service/service_busy.rs`,
the board's `new` and `decide`;
`src/native/service/service_journal_folder_of_an_instance.rs`).
When that write failed,
`begin_group` answered the group with an `unavailable` refusal,
the group answered the client `ServiceMessage::Failed { code: unavailable }`,
and the sentence the client printed was this one,
verbatim:

```text
The commit service could not finish this commit, so it was not made. Run the commit again; if it fails again, look at the service's log with `journalctl --user --unit 'monochromatic-git-policy-cli@*.service'`. Nothing in the repository changed.
```

So the folder,
which can be on another file system than the repository,
and the operating system's own answer were both known to the service and neither reached the person.
On 2026-11-12 the disk under the state folder was full while the repository's own disk had 559 GiB free,
and the same command landed about two minutes later (issue 6289).

## The decision this answers

The owner,
2026-12-02 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A commit whose admission record cannot be written is refused,
and the refusal names the cause"):
"nothing lands without its record,
as now;
the sentence printed to the person names the cause
(no space left under the wrapper's state folder,
with its path) instead of sending them to the log."
It is the owner's explicit exception to "Commits should never fail."
for this cause,
and `SPEC.md` records it in one line under "Merges and commits never fail",
beside the exception of 2026-11-10 for an index the commit repair cannot read or write.

## What a person reads now

For a folder that refuses the write (the state the issue met,
here made with mode `0500` instead of a full disk):

```text
The commit service could not write its record of this commit, so it was not made. The record of this commit was to be written in <the state folder>/monochromatic-git-policy-cli/service/<instance>/busy, and the operating system answered: Permission denied. Free space on the disk that holds that folder, or make that folder writable, then run the commit again. Nothing in the repository changed.
```

For the folder that is not there,
the same sentence with `No such file or directory`;
for the day this was written about,
the same sentence with `No space left on device`.
A refusal whose write met no answer of the operating system's own keeps the words it always had:
the sentence above is printed only for a cause the service can state.

A commit Git built before the request is refused in the second ending,
which names the object and the command that gives it a branch,
and never claims that nothing in the repository changed (issue 6290).

## How the cause travels

- `begin_group` is still the one place that sees the write's `std::io::Error`;
  it now also composes the sentence from the board's own folder and the answer with the system's error number cut off
  (no failure shows a person `os error`).
- The service's `failed` line gains one optional field,
  `{"type":"failed","id":…,"code":"unavailable","cause":"…"}`,
  and writes it only when it has one.
  The code stays `unavailable` because a client looks a code up in a closed list and refuses an unknown word.
- `PROTOCOL_VERSION` stays 12,
  as it did when the `waiting` line gained `inside_write`:
  an older client reads `id` and `code` by name and never refuses a key it does not read,
  so it prints the sentence it always printed for `unavailable`,
  which is true of this refusal;
  a newer client meeting a service that sends no cause reads nothing there and prints that same older sentence.
- Nothing lands without its record:
  `decide` is untouched,
  and the journal line still names the decision file,
  the error and its kind.

## The controls

Two binary controls in `src/native/binary/binary_a_commit_whose_record_cannot_be_written_tests.rs`,
committed alone before the change (`6b82e0319c`):

- `a_commit_whose_record_the_folder_refused_says_why_and_changes_nothing`:
  the record's folder takes no new file,
  the system's answer is taken from a write the control makes in that same folder,
  and the control reads the command's sentence,
  the folder in it,
  `Permission denied`,
  that no `os error` reaches the person,
  `Nothing in the repository changed.`,
  that the sentence does not send the person to the log,
  an unchanged `HEAD`,
  and an unchanged porcelain status.
- `a_commit_whose_record_folder_is_gone_says_its_own_answer`:
  the folder is removed and the same command reads `No such file or directory` and not `Permission denied`,
  so the sentence names the system's own answer and not one fixed word.

Library controls hold the sentence itself
(`src/native/landing/service_messages_of_a_record_that_could_not_be_written_tests.rs`,
built from the service's composer with `libc::ENOSPC` for the decision's own cause),
the board's cause for `EACCES` and `ENOENT` (`service_busy_tests.rs`),
the answer the group sends (`service_server_landing_one_group_tests.rs`),
and the wire field both ways (`service_protocol_tests.rs`).

Red on `main` and green after:
the round's report holds the two logs and their counts.

## What this round does not claim

- No real commit was refused by a full disk:
  the folder's own permissions,
  and the folder removed,
  stand for the state.
- No build of an older release was run against this service,
  and no older client was built to meet it;
  what each mixture does rests on the two readers' source.
- One message a client can meet still sends it to the log:
  a client of this release meeting a service of an older one,
  which cannot state a cause it does not send.
- The sentence names the folder the record was to be written in,
  which is the file system to repair;
  a person who freed space elsewhere is not helped by it,
  and `df` on that path still answers what the disk is.
