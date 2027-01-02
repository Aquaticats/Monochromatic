# What a Google Cloud listing asks

Which questions `mvm --backend gcloud list`,
`sizes` and a create put to Google Cloud,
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
- `gcloud compute machine-types list` follows only when a machine is listed
  and the kept machine types do not answer for it,
  for the listed zones and type names (1.5 to 2.0 s with two zones and two names).
  They answer when every listed zone is fresh and holds the type of each machine in it;
  the answer by name is not kept.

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
For a create's machine types,
keeping the answer on disk was chosen on 2026-12-24 over a request of mvm's own:
it needs no token,
pages,
proxy handling or HTTP stand-in,
and costs nothing after the first time.

## A create

Narrowing the types question by size does not help:
a filter of at least 4 vCPUs and 8 GiB still answered most records and took 28 to 44 s.
So a create that names no type takes the answer kept on disk,
and asks every type of every zone only when there is none:
24 to 32 s for the first create,
0.02 to 0.04 s for each later one
(38,633 types of 130 zones,
4.5 MB on disk).

The kept answer is one file for each project under `gcloud-machine-types/` in mvm's cache folder,
named by a digest of the project id,
and holds only the fields mvm reads.
A create,
`run-commit`,
`sizes` and the listing read it through one function.

- Each zone keeps the time it was read and is asked again after a day.
- A file that is damaged is read as holding nothing.
  The shape of what is kept is part of the file's name,
  so every worktree's build of mvm reads the same file whatever its package version,
  and a build that keeps another shape keeps another file.
- It is written under another name and renamed into place,
  so a crash or two creates at once leave a whole file,
  without a lock.
- A zone that did not answer is not kept.
  A failure that names no zone keeps none of the zones asked,
  since any empty one could be the failed one.
  A zone whose later page of types failed is left out only if the words name it,
  which was not tried.
- A create or `run-commit` that Google Cloud refuses for an unknown type or zone throws the file away
  and tries its next option.
  Before this such a refusal ended a `--backend gcloud` create.

`sizes` also keeps the list of zones it reads without `--location` or `MVM_GCLOUD_ZONES`,
beside the machine types in `gcloud-machine-types/`,
as `zones-<digest of the project id>.shape-1.json`,
with the same one-day age rule and the same whole-file write.
It shares the folder so deleting `gcloud-machine-types/` clears both,
and has its own name so each shape number changes on its own.
Its JSON is:

```json
{"readAt":"2026-12-24T12:00:00.000Z","zones":[{"name":"us-central1-a","region":"us-central1","status":"UP"}]}
```

A refused or half answer is never kept,
and a broken file or one of another shape is read as missing.
Only `sizes` reads this kept list.
`create`,
`run-commit` and `auto` still ask Google Cloud each time:
a zone missing from an old list can hide a machine,
a template disk or an offer,
and a gone zone a create tries throws away the kept machine types
and costs more than one failed attempt.

A create that names a type uses the kept answer when every searched zone is fresh and one offers it,
and otherwise asks for that name only (9 to 16 s across every zone),
without keeping the answer.

The refusal sentences `Unknown zone` and `was not found` were captured from
`gcloud compute machine-types describe` with an invented zone and type.
What `gcloud compute instances create` prints for them was not captured.

### A list that arrives cut off

The question asks for the fields mvm reads and no others
(`--format=json(name,zone,guestCpus,memoryMb,architecture,accelerators)`).
Measured on 2026-12-25 over 130 zones,
`gcloud` 596.0.1,
one-minute load average 121 to 127:
the list with every field took 50.7 s and was 22,479,386 bytes for 38,633 records.
`gcloud`'s own printer writes 5,099,186 bytes for the five fields then asked of those records,
under a quarter;
a second listing with that `--format` was not run.

The question has three minutes.
It had one,
which ended `gcloud` in the middle of the list three times on the night of 2026-12-24 (issue 7302).
A list that did not arrive whole is asked for once more:
the command was ended at the deadline or by a signal,
or its JSON stops in the middle.
A refusal is not asked again.

`sizes` and `run-commit` read and fill the kept answer as a create does.
`sizes` ends with a line naming the oldest time a used zone was read
and the folder to delete to have the types read anew;
the listing prints no such line,
since a type's size does not change.

## `sizes` before and after it read the kept answer

`mvm --backend gcloud sizes` took 31.0 and 27.1 s while it asked Google Cloud itself,
and 3.3 and 3.8 s once it read the kept answer,
with the same rows listed.
Both later runs were served by an answer a create had kept less than an hour earlier.
The runs were not taken in turns,
and a first `sizes` of a day,
which asks and keeps,
was not timed after the change.

## A zone that does not answer under `auto`

A create or a clone checks the name against the zones that answered
and against this computer's provider records,
and says the unread zone once.
It refuses a name that a record puts on Google Cloud in a zone that did not answer,
and keeps that record.
A follow-up command reaches a machine that an answering zone showed.
A failed Google Cloud attempt is taken as leaving nothing only when the unread zones are known
and its own zone is not among them.
A listing that could not be read at all still stops the create.

`gcloud`'s `update` counts the machines of the zones that answered and goes on.
`remove-template` and `destroy --all --no-enforce-one-round` say that they could not see everything.

Its questions stand open at once:
the machine types,
the stored images,
the Cloud Routers,
and the machines when a folder on this host may belong to a machine that is gone.
No folder holding a local machine's records starts that last question.

Under `auto` the offers read each zone's types,
and hand them to the create of the chosen offer,
which does not ask again.
