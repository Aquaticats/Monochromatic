# An OVHcloud delete that reached `DELETING` fails the destroy on one 500 from the project's listing

## What you see

`mvm --backend ovh destroy <name>` sends the delete,
which OVHcloud accepts,
and then ends nonzero while the instance is still deleting:

```text
[info] [2026-11-29T12:29:48.433Z] [mvm] [ovhDestroy] destroying <the machine's name> (id <the instance's identifier>)
[info] [2026-11-29T12:29:48.772Z] [mvm] [ovhDestroy] OVHcloud accepted the delete of <the machine's name>; waiting for the project's listing to let it go
[info] [2026-11-29T12:29:53.072Z] [mvm] [waitUntilDeleted] instance <the machine's name> is DELETING
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
```

The next listing of the project held none of that machine,
so the delete itself ran to its end;
what failed was a read of the listing taken while it did.

## Why it happens

`waitUntilDeleted` (`package/mvm/cli/src/backend/ovh/instances.ts`)
polls `listInstances` until the machine leaves the listing,
and it has no answer for a read that fails:
the HTTP client's error for a `500` becomes the command's own error,
and the wait ends there,
before its own deadline,
with the machine still deleting.

The machine's own name stands in angle brackets here,
because a committed record names no machine identifier.
The provider answers `500` on a listing while an instance of the project is in `DELETING`:
that is what the one captured run shows,
five seconds after the delete was accepted and while its status line read `DELETING`.
Whether the `500` is the listing itself or one read of it is not established here:
one capture cannot tell a persistently failing endpoint from a transient one,
and the same project's next listing,
taken 40 seconds later,
named two machines and neither was this one.

## What a round does now

Destroy by the machine's name,
as the run's own rules say,
and when the command ends on a non-`2xx` read of the listing,
list the project once and check that the machine is absent before treating the destroy as failed:

```sh
# package/mvm/cli, after a destroy that ended on a 500
mise run //package/mvm/cli:run -- --backend ovh list
```

A listing that names the machine again is a destroy to repeat,
before the round ends,
because the machine bills until it is gone.

## What is not answered

- Whether a retried listing read would have carried the wait past the `500`,
  which is the change `waitUntilDeleted` would need:
  a bounded retry of a failed listing read,
  with the deadline it already has deciding when to give up.
- Whether the `500` comes from OVHcloud's own side for every project with a deleting instance,
  or from this run's own request.
  One run on one day is the whole evidence,
  and nothing here shows a second project or a second day.
