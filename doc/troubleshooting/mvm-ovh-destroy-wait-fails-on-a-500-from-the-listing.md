# An OVHcloud delete that reached `DELETING` fails the destroy on one 500 from the project's listing

Sibling record:
`doc/troubleshooting/ovhcloud-public-cloud-lists-storage-only-regions-gpu-images-and-memory-labels-that-do-not-match-what-a-guest-holds.md`
carries what the same provider answers about a region that makes no machine,
an image named after a distribution,
and a size's memory label.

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

## What the waits over one machine and one image do now

The destroy's wait was one of three waits of this backend that read provider state on their own.
The other two are the create's,
`waitUntilRunning` in `package/mvm/cli/src/backend/ovh/instances.ts`,
which reads one instance until it reports `ACTIVE`,
and the clone's,
`waitForSnapshotReady` in the same file,
which reads one image until it is usable.
The clone's wait for its own new machine is the same `waitUntilRunning`.
All three had the defect the capture in "What you see" shows,
and the two others cost more:
a failed read ended them,
and their failure path deletes what was being made.
One `500` from `GET /cloud/project/{serviceName}/instance/{instanceId}` destroyed a machine that was building fine,
and the same answer from `GET /cloud/project/{serviceName}/image/{imageId}` deleted a clone's snapshot.

Since 2026-11-29 all three read a failed read the same way.
Each read is taken through `readForWait` in `package/mvm/cli/src/backend/ovh/repeatable-reads.ts`,
which tells an answer from a read that gave none,
and `isRepeatableStatus` in the same file decides which failed read is read again:
the statuses "What the command does now" lists for the destroy's wait.
A read that failed is said at `warn` with OVHcloud's own words and the interval the wait will use next,
it changes nothing about where the wait thinks the machine or the image stands,
and the wait reads again inside the bound it already had.
A refusal such as a 401 or a 403 ends the wait at once,
with OVHcloud's own message,
and makes no second read.
No bound,
interval or deadline changed.

An answer whose body is not what the reader reads counts as a failed read here too.
`getInstance` and `getImage` previously handed back whatever JSON came,
so a body of another shape reached a wait that read `status` out of it;
both now refuse such a body as `OvhUnreadableAnswerError`,
the answer `listInstances` already gave for a listing that is not an array.

At its bound the create's wait now names the instance,
the status the last read that answered gave it,
how many reads failed and with what,
that OVHcloud bills an instance until it is deleted,
and `mvm --backend ovh list`.
The clone's snapshot wait says the same of its image at its own bound,
and adds that the clone boots the snapshot anyway,
so OVHcloud's own answer says what is wrong with it.
The sentence counting the failed reads is `failedReadsSentence` in `repeatable-reads.ts`,
shared with the destroy's wait,
so the three reads count the same way.

## What does not work

- Reading one instance or one image with `getInstance` or `getImage` and passing a body of another shape to the caller.
  A wait then reads `status` out of a body that holds none,
  follows nothing,
  and its deadline deletes the machine or the snapshot.
Both reads now refuse that body.
- Treating a failed read as the provider's answer.
  That is the defect the capture in "What you see" shows,
  and it costs a machine a create was building,
not only a destroy's second read.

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

This record was last written on 2026-12-01T15:10-05:00.
On 2026-11-29 the two other waits of this backend were given the reading the destroy's wait already had,
and the sections "What the waits over one machine and one image do now" and "What does not work" record what they do now.
On 2026-12-01 a section on the single read a command resolves its machine by was added,
and the final note says what the round that added it ran.

Each wait's controls answer the same stand-in,
`package/mvm/cli/src/backend/ovh/fixture.ovh-api-stand-in.ts`.
For every status the three waits read again,
for a request that got no response,
and for an answer whose body is not what the reader reads,
one case per wait holds that it reads again and stops on the answer after it,
and for each refusing status one case holds that it stops at once with OVHcloud's own words and makes no second read.
No case here is a capture,
and no claim about OVHcloud rests on one.

## A listing that answers 500 for an hour refuses every task, not one wait

Recorded 2026-12-01T04:30-05:00 to 2026-12-01T06:07-05:00.
The retries above are the waits over a resource the call already has.
A round of the same day met the other shape:
`mvm --backend ovh list` itself answered
`mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`
for every caller for an hour and a half,
so every rented task refused at its first step,
because each of them asks the listing whether its machine stands before it does anything.
The round's own counts,
each from its logs:

- twelve attempts of a bounded loop that asked the listing every 60 to 90 seconds,
  all refused;
- six reads made by hand,
  all refused;
- one `native:rented:check` call whose log follower stopped reading pages at 04:30 and ended 43 minutes later with
  `the action wrote no status line inside the bound this call gave it`,
  although the machine's own `cargo check` had gone on and finished;
- the first `native:rented:check` that answered 0 was a seventh attempt,
  and the first `clippy` that answered 0 a sixth,
  five of them refused at the listing.

What a round does with that:
a refusal of the listing is not the machine's answer and it is not a defect of the round's code.
The call is run again,
from its start,
and the machine keeps its build folder and its work,
so the retry costs the seconds a listing takes and not the build.
The driver's page reader holds one read open for its own timeout,
so a call whose pages stopped arriving ends on its bound alone;
a round that meets one writes its own bounded loop around the whole task,
as the round of 2026-12-01 did.

## The single read a command resolves its machine by repeats too, three reads at most

Recorded 2026-12-01T15:10-05:00,
for issue 6830.
The retries in the sections in section `The single read a command resolves its machine by repeats too, three reads at most` belong to the waits,
and the command that could not resolve a machine had none:
`mvm --backend ovh push` read the listing once,
and one `500` ended it before the copy.
Since the round for issue 6830 the read every such command resolves its machine by is sent again by the same statuses,
three reads at most and three seconds apart,
so the bound is the one OVHcloud's own client states for one request
(`src/ovhcloud/_core/_retry.py` of `ovh/sdk-python`:
`MAX_RETRY_ATTEMPTS` 3 and `MIN_RETRY_DELAY` 3.0) rather than one this package measured.
Only the listing read is repeated:
it changes nothing,
and no request that creates,
deletes,
snapshots or copies anything is made from a read that gave no answer.
A refusal is never repeated.
That covers six seconds of a provider's bad moment,
not an outage of an hour and a half,
so a command ending on the third failed read still says OVHcloud's own words,
the count of reads,
that no machine was touched,
and the command to run again,
and the round runs it again.
The words are the package's own,
in `package/mvm/cli/README.md` under "A read that fails while a command resolves its machine",
and the bound is `RESOLVING_READ_ATTEMPTS` in `package/mvm/cli/src/backend/ovh/resolving-reads.ts`.

Unapproved and non-final:
this record was written by two rounds,
and a third added the section on the single resolving read.
The first made the wait for accepted deletes repeat a read the provider could not answer.
The second gave the waits over one machine and one image the same reading,
made the two reads of one resource refuse a body of another shape,
and made each wait's bound say what it knows.
The third made every command that resolves a machine by the listing read it again inside the provider's own retry bound,
and ran the package's build,
type check,
lint and unit controls;
like the two before it,
it made no billed run:
no request reached OVHcloud for it either,
which is why nothing here claims what OVHcloud answers.
The owner declares completion.
