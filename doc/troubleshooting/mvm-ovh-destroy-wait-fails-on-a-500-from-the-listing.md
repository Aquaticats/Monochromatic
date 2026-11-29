# An OVHcloud delete that reached `DELETING` fails the destroy on one 500 from the project's listing

## What you see

`mvm --backend ovh destroy <name>` sends the delete,
which OVHcloud accepts,
and then ended nonzero while the instance was still deleting:

```text
[info] [2026-11-29T12:29:48.433Z] [mvm] [ovhDestroy] destroying <the machine's name> (id <the instance's identifier>)
[info] [2026-11-29T12:29:48.772Z] [mvm] [ovhDestroy] OVHcloud accepted the delete of <the machine's name>; waiting for the project's listing to let it go
[info] [2026-11-29T12:29:53.072Z] [mvm] [waitUntilDeleted] instance <the machine's name> is DELETING
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
```

The next listing of the project held none of that machine,
so the delete itself ran to its end;
what failed was a read of the listing taken while it did.

The machine's own name stands in angle brackets here,
because a committed record names no machine identifier.

## Why it happened

`waitUntilDeleted` polled `listInstances` until the machine left the listing,
and it had no answer for a read that fails:
the HTTP client's error for a `500` became the command's own error,
and the wait ended there,
before its own deadline,
with the machine still deleting.

That wait lived in `package/mvm/cli/src/backend/ovh/instances.ts` on the day of the capture;
commit `165ee5adf7` moved it to `package/mvm/cli/src/backend/ovh/delete-wait.ts`,
on 2026-11-29.
It now reads a failed read as the read it is.

The provider answers `500` on a listing while an instance of the project stands as `DELETING`:
that is what the one captured run shows,
five seconds after the delete was accepted,
while its own status line read `DELETING`.
Whether the `500` is the listing itself or one read of it is not established here:
one capture cannot tell a persistently failing endpoint from a transient one.
The same project's listing spoke 40 seconds later,
naming two machines,
and neither was this one.

## What the command does now

A destroy reads the project's listing every three seconds,
until the machine leaves it or five minutes pass.

A read the provider could not answer is not the destroy's answer:
it taught nothing about any machine,
so it is said at `warn` with OVHcloud's own words,
along with the interval the wait will use next,
and it is read again inside the same five minutes.

A read is read again when the status says the provider was busy with the request:
429,
503 and 504 as OVHcloud's own client repeats them,
408,
and every status at which the server failed to answer at all.
A `500` is in that range,
and it is the one the captured run met.
A request that got no response is read again too,
and so is an answer whose body is not the array of instances:
neither says anything about the machine.

A read the provider refuses as a wrong request ends the destroy at once,
with OVHcloud's own message,
and makes no second read:
that is 400,
401,
403,
404,
409 and 460,
the refusals the published client names.
A missing right therefore never becomes a wait,
and neither does a signature OVHcloud will not accept:
no number of repeats mends either.

When five minutes pass with a machine still listed,
the error names the machines a read still listed,
with the status the last answering read gave each,
the machines no read answered for at all,
how many reads failed and with what,
the bill,
and the two commands that answer it.
Two cases therefore read differently in that last line:
a listing that answered every read and still named the machine,
and a project this command could not read at all.
Which of the two a caller faces is what the last line says.

## What a caller does when a destroy still ends 1

Read the last line.
It names the machine's last known state,
or says that no read of the listing answered,
and when reads failed it counts them and quotes what each answer said.

Then list the project once:

```sh
# package/mvm/cli
mise run //package/mvm/cli:run -- --backend ovh list
```

A listing that names the machine again is a destroy to repeat,
before the round ends,
because the machine bills until it is gone:

```sh
mise run //package/mvm/cli:run -- --backend ovh destroy <name>
```

A listing that names no machine of that name is a delete that ran to its end,
so the destroy's failure was in the reading,
and nothing more is billed.

A destroy that ended on a refusal such as a 401 or a 403 ends the same way.
Repeating it cannot mend that:
the credentials are what to fix,
or the rights the consumer key holds,
or the project identifier.

## What is not answered

- Whether the `500` comes from OVHcloud's own side for every project,
  or from this run's own request.
  A project whose instance is deleting is the only case seen,
  and nothing here shows a second project or a second day.
- Whether a read that never answers needs a timeout of its own.
  The wait's deadline is checked between reads,
  so a connection that hangs holds the command past the five minutes,
  one read at a time.
  A per-request timeout was left out of this change,
  because no measurement here says how long a create legitimately takes.
- Whether a `Retry-After` on a 429 should set the delay before the next read.
  The wait reads again after its own three seconds,
  which is the shortest delay the provider's own client puts between two attempts,
  and it ignores the header.
  The cost is at most twenty reads a minute during a rate-limited spell,
  against the five-minute bound.

## What the controls rest on

The unit controls answer a stand-in,
`package/mvm/cli/src/backend/ovh/fixture.ovh-api-stand-in.ts`,
and never OVHcloud:
no billed run was made for this change,
so nothing here claims what OVHcloud answers.
The `500` body the stand-in answers with carries the `message` of the captured run's own error line,
and no code,
which is what that line shows.

The statuses the wait reads again come from the provider's published clients,
read on 2026-11-29.
The file `src/ovhcloud/_core/_retry.py` of `ovh/sdk-python` holds `_RETRYABLE_STATUS = frozenset({429, 503, 504})`,
beside the comment "the server says it is overloaded or not available for now,"
"not that the request was wrong."
The file `ovh/client.py` of `ovh/python-ovh` maps five statuses to refusals,
each naming what the caller got wrong:
400,
403,
404,
409 and 460.

This record was last written on 2026-11-29T13:36:14-05:00.

Unapproved and non-final:
the round that wrote it made the wait repeat a read the provider could not answer,
ran the package's build,
type check,
lint and the unit controls its report names,
and left no billed run.
The owner declares completion.
