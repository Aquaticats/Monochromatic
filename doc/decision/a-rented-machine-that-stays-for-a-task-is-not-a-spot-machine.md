# A rented machine that stays for a task is not a spot machine

The owner,
on 2027-01-01:
"The ideal:
Whenever we want some persistent machines to do everything
(this wording is vague but you get what you mean now
but agents wouldn't get what this means if you keep this exact wording),
no spot.
Otherwise,
auto."

In words an agent can act on,
**Written by Claude**:

- A task that builds or tests again and again,
  minutes each time from nothing,
  gets one rented machine for all its runs.
  It is rented at the full price and not as a spot machine,
  and it ends with the task.
- A single run,
  one command on a fresh machine that ends with it,
  names no kind of rental.
  `mvm` chooses,
  spot first.

What decides a landing or a release,
the checks at GitHub and the release jobs,
always gets a fresh machine,
because a leftover of an earlier run can make a test green that should be red.
This sentence is **Written by Claude** as well.

## What a spot machine is

A provider sells machines it has to spare for about a fifth of the price,
and may take one back at any time.
What was built on it is gone then.

## How it came to the question

The session that works on the music player measured on 2027-01-01 that its agents built the whole app from nothing for every test run,
411 seconds,
and 71 seconds on a machine that had stayed.
A first proposal let any machine wait ten minutes for its agent and priced that at the spot price.
The owner answered:
"You're ignoring how spot work.
It's not this simple."

## What was measured

333 agent runs that ended between 2026-12-31T17:20Z and 2027-01-01T20:26Z,
312 of the music player's session and 21 of the session on waste:

- 271 agents rented 1,613 machines,
  five each at the median.
  1,338 were the second or a later machine of the same agent,
  and setting those up again took 25 hours.
- From an agent's first machine to its last it was 42 minutes at the median.
  Half of the pauses between two runs were under 2.5 minutes,
  three quarters under 5.6 and nine tenths under 12.9.
- On the machines that stayed,
  12 agents made 89 further runs:
  2 seconds until the machine was ready instead of about 114,
  and 4 seconds for the command at the median.
  Many of those are looks at a file,
  which nobody rents a machine for otherwise,
  so that median says nothing about a build.

Machines taken back,
from the log `mvm` keeps of its spot machines since 2027-01-01T01:24Z
and,
for Google,
from Google's own list of the machines it took
(operations of the type `compute.instances.preempted`):

- At Google 3 of 557,
  after 2.2,
  3.4 and 11.0 minutes.
  The log called 6 taken.
  Around the times of the other 3 Google's list holds only deletions by our own account,
  so a command of ours or `mvm` itself ended them.
- At Beam 16 of 1,991 by Beam's own answer,
  and 9 more for which the log knows no reason.
- They come in bunches:
  three that Google took the same day went within 28 seconds in one zone.

Had every agent kept a spot machine with ten minutes of waiting,
Google's confirmed cases would mean about 14 taken of some 500.
Three cases are too few for more than an order of magnitude,
and they do not show whether the risk of a machine rises the longer it stands.

## What it costs

`mvm sizes` on 2027-01-01 for 8 processors and 32 GiB at Google:
US$0.223 an hour at the full price,
US$0.038 as spot.
A task of 42 minutes with ten minutes of waiting at its end costs about 19 cents on one machine at the full price,
and about 2 cents on spot machines,
one per run
(all 1,613 together cost US$5.00).
The 17 cents between them are what a main agent costs in two minutes
([the prices we count with](owner-answers-of-2026-12-28-on-waste.md)).
So one machine for the task pays off as soon as it shortens a wait by more than that,
which a second build from nothing already does when it takes minutes.
For a single run it never does.

These prices leave out what a machine fetches,
which the owner found on the bill the same day:
Google's [Cloud NAT](https://cloud.google.com/nat/pricing) took US$0.045 for every GiB,
and Google counted 703 GiB in 24 hours,
over a GiB for each machine.
Five machines for a task thus paid some 23 cents more at Google,
and one that stayed about 5,
so in truth both ways cost about the same there.
The machines at Google get an address of their own instead,
over which fetching is free.
Such an address costs [half a cent an hour](https://cloud.google.com/vpc/network-pricing),
and half of that on a spot machine.
From then on the 17 cents hold.

## What is being built

`mvm` has `--no-spot` since 2027-01-01,
which the owner asked for the same day.
`run-commit --keep-machine`,
which goes back to the machine of its task,
is being built by the session that works on `mvm`
([plan](../planning/run-commit-keeps-its-machine-for-a-task.md)).
Asking for it will itself mean a machine that is not spot,
so that nobody can get it wrong.

## What was not chosen

- To keep only the disk for an hour:
  each run still waits for a machine.
  `mvm` keeps the disk of a job that only a virtual machine can do,
  with what the job built,
  for the next run of the same `--name`
  ([how](../../package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md)).
  A job that a container can do,
  which most of ours are,
  starts from nothing each time.
- A fresh machine for every run as before.
