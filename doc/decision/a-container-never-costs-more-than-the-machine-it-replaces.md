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

This narrows the answer of 2026-12-19 that work which can run in a container never runs in a virtual machine
([record](owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md)):
containers stay preferred,
and price decides where a container costs more.

## What was built from them

**Written by Claude**;
no owner acceptance of these details is cited.

- **Beam's containers run on the spot tier.**
  They cost 0.28 USD only because `beam container create` has no flag for the tier
  and Beam then takes the account's default,
  `performance`.
  On spot a container costs what the machine costs,
  so it is still what a container job gets first.
- **A container that costs no more than the same company's machine is tried first**,
  also before a cheaper machine of another company.
- **A dearer container is never taken where the company has one limit for containers and machines**,
  as Beam has:
  it has room only when the cheaper machine has it too.
- **A dearer container elsewhere waits behind every cheaper machine.**
  That is Google's Cloud Run,
  at 0.3168 USD for the same size.
  It has [a limit of its own](https://docs.cloud.google.com/run/quotas),
  so it can have room when no machine has.
- **A container of a company is measured against that company's price for a machine of the size**,
  also where that machine cannot boot the job's image.
  So a CachyOS job still gets Beam's spot container first,
  although Beam's machines do not boot CachyOS.
- **A job that names a container image goes to no machine.**
- **A job that could have run in a container keeps nothing at Google when a machine takes it.**
  A machine's `run-commit` keeps a disk that is billed until somebody removes it,
  and the caller of a container job does not know of one.

The rule is in `package/mvm/cli/src/backend/offers-worth-their-price.ts`.
It names no company,
so Amazon's offers go through it when they come.

## What it gives up

- Beam ends a spot sandbox when it takes the capacity back,
  as it interrupts a spot machine.
- A container job can now run on a virtual machine,
  where commands at Google Cloud do not run as root;
  the answer says so.
