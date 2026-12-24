# What a Google Cloud listing asks

Which questions `mvm --backend gcloud list` and a create put to Google Cloud,
what each cost when measured,
and why they are put as they are.
Measured on 2026-12-24 with `gcloud` 596.0.1,
on a workstation with a load average of 30 to 40,
in a project holding no or one `mvm-` machine,
and 130 zones.

## The listing

- `gcloud config get-value project` (0.35 to 1.0 s) stands open beside `gcloud compute zones list` (1.0 to 2.3 s,
  one request).
- `gcloud compute instances list --zones=<every zone>` follows (1.2 to 1.8 s,
  one batch holding a request per zone).
- `gcloud compute machine-types list` follows only when a machine is listed,
  for the listed zones and type names (1.5 to 2.0 s with two zones and two names).

Before this,
the last question asked every type of every zone
(21 to 45 s,
about 22 MB of JSON),
also when there was no machine to size.
Run in turns with the earlier code from the main checkout,
`mvm --backend gcloud list` took 26 to 36 s before and 3.2 to 5.2 s after.

## A zone that fails

`gcloud` exits 0 when some zones' requests fail,
prints the other zones' records,
and says so only on standard error:
`WARNING: Some requests did not succeed.` followed by a line for each failure.
Captured with `gcloud compute instances list --zones=us-central1-a,nowhere-nowhere1-a`;
with the invented zone alone it printed `[]` and exited 0.
mvm reads that warning,
so an unread zone never looks like an empty list,
and passes `--verbosity=warning` so a person's configuration cannot hide it.

A command that acts on a machine it finds (`destroy`,
the cleanup of a failed create or `run-commit`,
and the commands that reach a machine by name) still acts on one an answering zone showed.
A command that concludes a machine is gone stops.

The disk listing does not read this warning.
A destroy's wait reads the instance listing of the same zones beside it,
which does.

## Why the zones are named

Without `--zones`,
`gcloud` asks Google's `aggregatedList` with `returnPartialSuccess`,
which would drop the zone list's question.
It was not used:
for machine types that request answered between 38,066 and 38,208 records from one run to the next,
while asking each zone answered 38,633 every time,
with no warning,
no `unreachables` and exit 0.
The instance listing has not been seen to lose a record that way;
it was not tried with more machines than fit one page.

## Direct requests

The same interface asked directly with the token `gcloud auth print-access-token` prints
(0.4 to 0.5 s once cached):

- every zone's instances in one `aggregatedList` request:
  0.5 to 1.0 s,
  against 1.3 to 1.7 s through `gcloud`;
- every zone's machine types,
  a request for each zone at once:
  2.0 to 2.6 s,
  against 21 to 45 s through `gcloud`.

mvm does not ask directly.
What is left of a listing is mostly `gcloud` itself,
and direct requests would save some seconds of it (not measured as a whole listing).
For a create's machine types it is large,
and it would take a request client of its own
(pages,
failed zones,
the token,
proxy settings `gcloud` reads itself) and an HTTP stand-in for the tests.

## A create

A create that names no type still asks every type of every zone,
which is what it spends most of its time before the machine on (24 s with `--zones`,
measured alone).
Narrowing by size does not help:
a filter of at least 4 vCPUs and 8 GiB still answered most records and took 28 to 44 s.
A create that names a type asks for that name only (9 to 16 s across every zone).

Its questions stand open at once:
the machine types,
the stored images,
the Cloud Routers,
and the machines when a folder on this host may belong to a machine that is gone.
No folder holding a local machine's records starts that last question.

Under `local-beam-gcloud` the offers read each zone's types,
and hand them to the create of the chosen offer,
which does not ask again.
