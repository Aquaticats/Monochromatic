# What an OVHcloud destroy waits for

Status:
unapproved and non-final;
the owner declares completion.
Measured on 2026-11-30 and 2026-12-01 by the round that changed the wait,
against the one project,
on one `b3-8-flex` machine of the round's own (`zc-1`).

## What the command waits for

`mvm --backend ovh destroy <name>` sends the delete,
then reads until two sources agree that the machine is gone:

- the project's listing,
  which is what the bill follows,
  and which stops naming a machine only once its delete has run to its end;
- the machine's own record (`GET /cloud/project/{serviceName}/instance/{id}`),
  which answers `404` once the provider holds no machine of that identifier.

A machine either read still names is a machine that stands,
and the command answers done only when two reads an interval apart find no machine in the listing and no machine in
its own record.
When its bound passes first,
it says in one line that the machine still stands,
by what name,
and the command that ends it,
and it ends nonzero.

## The readings, each with the provider's own word

All times are the clock of this host,
which is UTC in the `mvm` log lines and UTC-05:00 in the reading lines.
The machine is `zc-1`;
no address,
instance identifier or project of the run stands in this file.

### The delete that came back to `ACTIVE`

The machine's create never reached `ACTIVE`:
it was listed as `BUILD` from `2026-12-01T00:18:17.063Z`,
the create gave up at its own five-minute bound,
and its cleanup sent a delete.

The moments,
each with what was read and which read it:

- `2026-12-01T00:23:16.958Z`:
  the create's delete is accepted,
  in the create's own log.
- `2026-12-01T00:23:26-05:00`:
  `deleting`,
  in `mvm list`.
- `2026-12-01T00:23:40.885Z`:
  `DELETING`,
  in the destroy's wait.
- `2026-12-01T00:28:36Z`:
  the first destroy gives up after 300 s,
  naming the machine and the command,
  in the destroy's own log.
- `2026-12-01T00:30:24.620Z`:
  a second delete is accepted,
  in the destroy's own log.
- `2026-12-01T00:30:34.051Z`:
  `DELETING`,
  in the destroy's wait.
- `2026-12-01T00:31:30.732Z`:
  **`ACTIVE`**,
  in the destroy's wait.
- `2026-12-01T00:31:50.367Z`:
  the listing lets it go and its own record answers no machine,
  in the destroy's log.

Three things follow from those moments,
and each is a property the command must survive:

- a delete the provider accepted was still `DELETING` 301.3 s later,
  so a bound of five minutes called a machine that was still going to be deleted a machine that stands;
- the same machine came back to `ACTIVE` 66.1 s after the second delete was accepted,
  so one read that does not name a machine,
  or one read that names it deleting,
  is not proof of anything;
- from the first accepted delete to the machine gone is 513.4 s,
  and from the second to gone is 85.7 s,
  so a reaction to a delete can take minutes and the whole delete can take a quarter of an hour.

### The delete that ran straight through

A second machine of the round,
`zc-2`,
reached `ACTIVE`,
and its delete ran to its end in the ordinary way:
OVHcloud accepted it at `2026-12-01T00:34:14.455Z`,
the listing named the machine as `DELETING` at `2026-12-01T00:34:20.554Z`,
the listing named no machine of the round's prefix at `2026-11-30T19:34:28-05:00`,
and the listing and the machine's own record both answered gone at `2026-12-01T00:34:37.413Z`,
23.0 s after the delete was accepted.
No reading after that named a machine of the round's prefix.

### The listings around it

The round's own listing,
read every two seconds while the second delete ran,
showed `zc-1` as `deleting` in every reading from `2026-11-30T19:23:26-05:00` to `2026-11-30T19:28:51-05:00`,
then `no VM begins this round's prefix` in every reading after `2026-11-30T19:31:55-05:00`,
which is the reading the report's last count rests on.
`zc-2` was read `active` at `2026-11-30T19:34:13-05:00`,
`deleting` at `2026-11-30T19:34:21-05:00`,
and absent from every reading from `2026-11-30T19:34:28-05:00` on.
The run's keep folder holds both listing files;
`mvm list --prefix` names only the round's own machines,
so their lines carry no other round's label.

## The bound, beside its measurement

`DELETE_TIMEOUT_MS` is 900,000 ms (fifteen minutes):

- 1.8 times the longest measured wait (513.4 s),
- 10.5 times the wait of the first delete that ran to its end (85.7 s),
- 39 times the wait of the second one (23.0 s).

What each way costs:

- a shorter bound refuses a destroy whose machine is genuinely still deleting,
  as the five-minute bound did here at 301.3 s,
  and the round has to run the destroy again;
- a longer bound holds a caller for longer before it is told the machine stands,
  and a machine that stands bills by the second either way.

The owner may veto the number;
nothing else in the wait rests on it.

## What the controls rest on

The unit controls answer a hand-written stand-in (`package/mvm/cli/src/backend/ovh/fixture.ovh-api-stand-in.ts`),
never OVHcloud,
so no claim about what the provider answers rests on them.
Their four shapes are the four this section's readings show and the rounds before them reported:

- a delete accepted and the machine gone;
- a delete accepted and the machine still listed;
- a delete accepted,
  the machine gone from one read,
  and the listing naming it again;
- a delete accepted and a read of the machine answering `500`.

## What a stand-in in a unit test has to answer

The wait is not injected through this backend's own code:
`ovhDestroy` calls `waitUntilDeleted({ instances: deleted })` from `deleteAndWait`
(`src/backend/ovh/destroy-and-list.ts`),
so a test that destroys a machine reads with the bound and the pause the source
states (`DELETE_TIMEOUT_MS` in `src/backend/ovh/delete-wait.ts`,
`POLL_INTERVAL_MS` in `src/backend/ovh/polling.ts`).
What ends that wait is the stand-in's answer,
never the test's clock.

So a stand-in has to stop answering the machine as standing once the provider accepted its delete.
The wait reads the machine's own record,
and OVHcloud's documentation of the delete,
quoted in `delete-wait.ts`,
says to poll it
"until it returns `InstanceDoesNotExist` (404) to confirm removal".
A stand-in that answers `ACTIVE` after the delete keeps the wait reading to its bound,
which is fifteen minutes,
and nothing says so until the case has spent them.

Measured on 2026-12-02 in this package's worktree.
With the stand-in answering `ACTIVE` for the whole case,
one run of the file alone failed the suite `ovh one-shot run` at 1801.3 s,
its two destroying cases read 900.6 s and 900.7 s,
and the whole unit run of that day read `(1802.9s)` on the suite's own line.
With the stand-in answering 404 once the delete was accepted,
the file alone ends at 6.2 s,
both destroying cases at 3.1 s,
and each destroy settles on the wait's second read one `POLL_INTERVAL_MS` later,
which is what the destroy cases of `src/backend/ovh/lifecycle.unit.test.ts` already did.

## What is not answered

- Whether every OVHcloud delete can take a quarter of an hour,
  or whether the region of this run (`DE1`) is slower than the ones earlier rounds used.
  This round read two machines:
  one whose delete took 513.4 s from an earlier accepted delete,
  and one whose delete took 23.0 s.
- Whether the machine coming back to `ACTIVE` is the provider re-sending the delete,
  a `BUILD` that was never finished,
  or something else.
  What the readings show is that it happened,
  not why.
- Why the create of this machine never reached `ACTIVE` in 300 s in `DE1`.
  That is a create's own bound,
  which this round did not change,
  and it is the same region's slowness on the same day.
