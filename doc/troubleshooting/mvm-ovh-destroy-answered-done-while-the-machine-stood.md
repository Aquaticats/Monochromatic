# An OVHcloud destroy answered done while the machine still stood

Sibling records:
`doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md` holds the wait's own history,
and `package/mvm/cli/doc/what-an-ovhcloud-destroy-waits-for.md` holds this round's readings.

## What you see

Five guest rounds of 2026-11-29 and 2026-11-30 reported the same shape:
`mvm --backend ovh destroy <name>` printed its last line and ended zero,
and the machine was still listed,
and still billed,
when the round read the project afterwards.
In two of them the round's own listing right after the destroy held the machine.
One of them destroyed the machine by hand about six hours later,
and reported no provider error from the destroy that answered done.

## Why it happened

The wait that ends an accepted delete read one source:
the project's listing.
It called a machine gone when the identifier the delete named was not in one answer of that listing.

That is a snapshot of a whole project's collection,
not the machine's own record,
and one answer of it is not proof that a machine is gone:

- the provider's listing is built from every region of the project,
  and a machine can be missing from one answer of it and named again by the next;
- a delete the provider has accepted does not end the machine,
  and on 2026-12-01 a machine this round made was listed as `DELETING`,
  then as `ACTIVE` again 66.1 s after the delete was accepted,
  and was gone only 85.7 s after it.

The provider's own documentation names the read that does answer the question:
"the resource transitions to DELETING,
the response echoes the instance,
and the backend then removes it.
Poll GET .../instance/{instanceId} until it returns InstanceDoesNotExist (404) to confirm removal."
The wait never made that read.

## What the command does now

A destroy reads both sources,
every three seconds:

- the project's listing,
  which is what the bill follows;
- the machine's own record,
  by the identifier the listing gave it,
  where `404` is the provider saying it holds no machine of that identifier,
  `DELETED` is the same answer as a status word,
  and `SOFT_DELETED` is **not**:
  OpenStack's own definition of that word is that a machine under it "will remain in the cloud for some configurable
  amount of time" and can be restored,
  so the wait keeps reading.

A machine either source still names is a machine that stands,
and the command answers done only when two reads an interval apart both find no machine in the listing and no
machine in its record.
A machine the listing names again after one read called it gone therefore keeps the wait reading,
which is the case the five rounds' reports could not distinguish from a machine that was really gone.

At its bound the command prints one line that says the machine still stands,
by what name,
and the command that ends it,
and ends nonzero.
The bound is fifteen minutes,
1.8 times the longest measured wait;
`package/mvm/cli/doc/what-an-ovhcloud-destroy-waits-for.md` holds the readings and the ratio.

## What a caller does with a nonzero answer

Read the line.
A machine it names still stands,
so run the command it prints until a destroy answers done;
a destroy that answers done has seen the machine gone.
A machine the line says no read of it answered in that time is a machine nothing about is known,
so read the project once with `mise run //package/mvm/cli:run -- --backend ovh list` before believing either answer.

## What the controls rest on

The four shapes the wait is controlled against are hand-written stand-ins
(`package/mvm/cli/src/backend/ovh/fixture.ovh-api-stand-in.ts`),
never OVHcloud:

- a delete accepted and the machine gone;
- a delete accepted and the machine still listed;
- a delete accepted,
  one read finding no machine,
  and the listing naming it again;
- a delete accepted and a read of the machine answering `500`.

Each was shown red against the wait this change replaces,
and green after it,
in `package/mvm/cli/src/backend/ovh/instances.unit.test.ts`.
No control calls the provider.

## What does not work

- Treating one answer of the project's listing as proof that a machine is gone.
  That is the defect above:
  the listing is a whole project's collection,
  and a machine missing from one answer of it can be named again by the next.
- Treating the machine's `404` from its own record as a refusal to stop on.
  For a machine whose delete was accepted it is the provider's answer that the machine is gone;
  every other refusal still ends the wait at once,
  because repeating a wrong request mends nothing.

## What is not answered

- Whether the machine that came back to `ACTIVE` came back because the provider re-sent the delete,
  because its `BUILD` was never finished,
  or for another reason.
  The readings show that it happened,
  not why.
- Which of the five rounds' machines went missing from the listing while they stood,
  if any did.
  Two of the five reported a provider error from the destroy and one reported none;
  the three caught nothing of what the wait read,
  so the runs cannot say which source failed them.
- Whether every OVHcloud delete can take a quarter of an hour.
  This round read one machine,
  once,
  in one region.

Unapproved and non-final:
this record was written by the round that changed the wait,
which made one billed run of one machine,
showed its four controls red then green,
and left every number as its own reading names it.
The owner declares completion.
