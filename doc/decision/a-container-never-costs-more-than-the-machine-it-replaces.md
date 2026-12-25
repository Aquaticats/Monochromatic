# A container never costs more than the machine it replaces

## The owner's words

On 2026-12-25 the session told the owner that `mvm` priced a Beam container at 0.28 USD an hour
for a size that costs 0.036 USD as a Beam spot machine.
The owner answered:

> fix this.
> Coordinate well with other sessions.
> Expected:
> Beam containers that are more expensive than equiv full VMs are never eligible.

And minutes later:

> Still prefer containers generally.
> The idea is avoid wasting anyone's compute or money.

Later that day the session asked whether another company's cheaper machine may take a job before a container.
It named both prices for 4 processors and 8 GiB,
0.036 USD an hour for a Beam container and 0.016 USD for Google's cheapest spot machine,
said that a container starts in about 3 seconds against about 24,
and recommended the container.
The owner answered:

> Cheapest first.

Together these narrow the answer of 2026-12-19 that work which can run in a container never runs in a virtual machine
([record](owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md)):
price decides,
and a container goes first only where it costs the same.

## What was built from them

**Written by Claude**;
no owner acceptance of these details is cited.

- **Beam's containers run on the spot tier.**
  They cost 0.28 USD only because `beam container create` has no flag for the tier
  and Beam then takes the account's default,
  `performance`.
  On spot a container costs what the machine costs.
- **The cheapest offer goes first**,
  whichever company makes it,
  and a container before a machine of the same price.
- **A container dearer than the same company's machine is never taken
  where the company has one limit for containers and machines**,
  as Beam has:
  it has room only when the cheaper machine has it too.
- **A dearer container elsewhere waits in the order of its price.**
  That is Google's Cloud Run,
  at 0.3168 USD for the same size.
  It has [a limit of its own](https://docs.cloud.google.com/run/quotas),
  so it can have room when no machine has.
- **Every company's list is read before the first offer is asked**,
  because the cheapest is known only then.
- **A full quota leaves out only the offers that draw on it.**
  Google counts each machine family in each region by itself:
  C3,
  the cheapest that day,
  had 24 processors in each of 43 regions,
  read from the project on 2026-12-25.
  So the next region is asked at nearly the same price
  before a dearer place elsewhere.
- **Nobody waits at a full company while another has room.**
  A wait the caller allows is spent when no offer is left.
- **A job that names a container image goes to no machine.**
- **A job that could have run in a container keeps nothing at Google when a machine takes it.**
  A machine's `run-commit` keeps a disk that is billed until somebody removes it,
  and the caller of a container job does not know of one.

The rule is in `package/mvm/cli/src/backend/offers-worth-their-price.ts`.
It names no company,
and Amazon's offers go through it like the others.

## What it gives up

- Beam ends a spot sandbox when it takes the capacity back,
  as it interrupts a spot machine.
- Most container jobs now run on a Google Cloud machine,
  which starts more slowly than a container.
- The commands of `run` and `exec` are not root on a machine at Google Cloud or Amazon,
  as they are in a container;
  the answer says so.
- `create` and `run` wait for every company's list before they start anything:
  on 2026-12-25 Google Cloud's took 2 to 3.5 seconds and Amazon's 15.
- The hourly price leaves out how long a machine is prepared before the job starts.
  In `run-commit` runs with 8 processors that day
  Google Cloud took 84 and 129 seconds,
  from its stored image of the day,
  and Amazon 378 and 410,
  where every run installs all tools.
  What a Beam container takes is not recorded:
  it keeps nothing between runs either,
  and Beam started none that evening.
  If it takes 4 minutes or more,
  Amazon at 0.0434 USD an hour costs less than the container at 0.072 USD for a command of any length,
  so the order by the price of an hour stays.
- When Google Cloud is nearly full,
  a `run-commit` can be refused several times before it gets a machine:
  one run spent 7 minutes on that.
