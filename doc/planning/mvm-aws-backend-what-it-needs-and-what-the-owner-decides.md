# An AWS backend for `mvm`: what it needs and what the owner decides

**Written by Claude**,
2026-12-25,
second version.
The owner answered its four questions on 2026-12-25
("The owner's answers of 2026-12-25").
The facts come from Amazon's own pages,
read on 2026-12-25 by a Pi run and,
for the limits and the address price,
again by the session.
A reviewer of another vendor (DeepSeek) read the first version the same day and found errors in it;
what it found is worked in here,
and "What the first version had wrong" names it.
When this page was written nothing had been tried with an AWS account:
the sign-in on this computer had expired.
On 2026-12-25 the account was set up,
and `mvm --backend aws sizes` answers from it.

## Why now

The owner,
2026-12-19:
"Whenever local,
beam,
google are all filled,
tell me and add aws to the lineup."
([decision](../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md),
"AWS joins the lineup when local,
Beam and Google Cloud are all full").
That was so on 2026-12-24 at about 23:20-05:00.

## What is settled already

Decisions made for Google Cloud and for `mvm` as a whole hold here too,
so nobody is asked again:

- **The cheapest machine that is free is taken.**
  AWS gets a price like every other provider and wins when it is cheaper.
- **Work that can run in a container runs in a container.**
  The backend brings a container route (Fargate) and a machine route.
- **A machine goes as soon as it is idle,
  and a stored image after 24 hours.**
- **Spot first,
  then a kind that cannot be taken back.**
- **`mvm` calls the provider's own command** (`aws`,
  as it calls `gcloud`),
  which keeps the sign-in;
  no library is added.

## The limit comes first

- Amazon lets an account run
  [5 vCPUs of ordinary spot machines and 5 of on-demand ones in each region](https://docs.aws.amazon.com/ec2/latest/instancetypes/ec2-instance-quotas.html)
  until the limit is raised.
  Unusual families (graphics cards and the like) stand at 0.
- Most jobs of this repository ask for eight,
  in one machine.
  With the default an AWS backend takes none of them,
  in no region.
  Amazon raises limits by itself with use,
  which a job that never starts cannot produce,
  so the raise has to be asked for.
- [Smaller raises are usually granted automatically, larger ones go to support](https://docs.aws.amazon.com/servicequotas/latest/userguide/request-quota-increase.html).
  Amazon names no time.
  A higher limit costs nothing.
- Containers have
  [a limit of their own, 6 vCPUs in each region](https://docs.aws.amazon.com/general/latest/gr/ecs-service.html).

## What the account reported on 2026-12-25

- The account is set up,
  and `mvm --backend aws sizes` answers from it.
- Spot limits read at 03:19:
  32 processors each in `us-east-1`,
  `us-west-2` and `eu-west-3`;
  64 are asked for in `eu-west-3`.
- The `sizes` call took eight minutes and lost two regions under load.
- `session-manager-plugin` is not installed on this computer;
  its source is `aws/session-manager-plugin`,
  Apache-2.0.

## How it would work

### Making a machine

One [`CreateFleet` request of the type `instant`](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instant-fleet.html)
asks for **one** machine with at least the processors and memory wanted,
in one region,
from spot;
Amazon picks among the fitting kinds in every zone.
A spot request that finds nothing does not turn to on-demand by itself,
so `mvm` sends the next request:
the next region or on-demand,
in the order of price,
as at Google.
The request leaves out kinds that slow down under steady work ("burstable") and kinds whose processor the image does not fit.

### Ending it whatever happens here

Google deletes a machine itself after `--max-run-duration`.
EC2 has no such option.
Two guards together come nearest:

- the machine is made with
  [the setting that a shutdown deletes it](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/terminating-instances.html)
  (the default only stops it,
  and its disk goes on costing),
  and a timer inside shuts it down;
- Amazon's scheduler deletes it at the same time
  ([one-time schedule](https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html)),
  for a machine whose system hangs.
  The schedule removes itself afterwards.

### Reaching it,
and its way out

- A machine has to fetch from GitHub,
  which answers only on IPv4.
  A public address costs
  [0.005 USD an hour](https://aws.amazon.com/vpc/pricing/) while the machine runs.
  A NAT gateway costs 0.050 USD an hour with its address,
  whether used or not,
  about 36 USD a month in each region,
  and 0.045 USD for each GB.
  So the machine gets a public address with no port open to it.
- The command goes in as SSH inside a
  [Session Manager](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-sessions-start.html) connection,
  which the machine opens from its side.
  Amazon cuts a session after
  [at most 60 minutes in which the user does nothing](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-preferences-timeout.html).
  Whether SSH's own signs of life count as doing something is not written there:
  it is **measured first**,
  with a command that says nothing for 70 minutes.
- If they do not count,
  SSH goes straight to the public address,
  by key only.
  A port open to "this computer's address alone" is weak protection where that address is shared or changes.
- [Instance Connect Endpoint](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/connect-with-ec2-instance-connect-endpoint.html)
  ends every connection after one hour,
  which rules it out.

### The kept template of `run-commit`

At Google a `run-commit` keeps the disk of the first run and starts the next one from it,
which saves about two minutes.
A disk at Amazon belongs to one zone,
and a machine starts from an image,
not from a disk that stands.
So the template is an image of the first run's disk,
kept for 24 hours,
at 0.05 USD for each GB and month:
about three cents a day for 20 GB.

### What stands in the account

Free while nothing runs:
a role for the machine (Session Manager),
a role for the scheduler that may delete only machines `mvm` marked,
Amazon's own role for spot machines,
and in each region used a group of network rules;
where a region has no default network,
that too.
`leftovers` lists them.

## What it costs

Spot prices in Virginia on 2026-12-25 for eight processors,
from a public price file of Amazon's that no documentation names;
`mvm` would ask the documented
[price history](https://docs.aws.amazon.com/AWSEC2/latest/APIReference/API_DescribeSpotPriceHistory.html) instead:

- `m5a.2xlarge` (32 GiB):
  0.124 USD an hour.
- `c7i-flex.2xlarge` (16 GiB):
  0.143 USD an hour.
- `m7i.2xlarge` (32 GiB):
  0.177 USD an hour.

Beside it,
by the price lists in `package/mvm/cli/src/backend/price-lists`:
Google about 0.059 USD for eight processors with 16 GiB,
Beam about 0.061 with 8 GiB and 0.094 with 32 GiB.
So AWS would usually be taken when the others are full.
Nothing runs,
nothing costs,
beside the image of the day.

## The owner's answers of 2026-12-25

Asked through the question tool between 00:26 and 00:36-05:00;
"What the owner decides" holds what was asked.

1.  Sign-in:
    "A:
    Identity Center (Recommended)".
2.  Limit:
    none of the options,
    but "Take what AWS reports,
    no matter how high/low.",
    made clearer a minute later:
    "reports (allows)".
    So `mvm` reads the account's limits from Amazon when it chooses a machine,
    holds no number of its own,
    and asks Amazon for no raise.
    Where the limit stays at 5,
    a job of eight processors does not go to AWS and one of four does.
3.  Standing things:
    "A:
    mvm makes and keeps (Recommended)".
4.  Paid runs:
    "A:
    Yes,
    as at Google (Recommended)",
    with the bounds its text names:
    only names starting with `mvm-`,
    each deleted by the run that made it,
    the limit as the ceiling,
    leftovers listed and deleted.

At about 02:28 the limit was asked again,
because every session had begun to send its builds to the clouds:
"A:
Ask for 64 spot processors (Recommended)".
Its text:
in one region,
the cheapest one for these jobs;
ordinary machines and graphics cards stay as they are;
where the account already has 64 or more,
nothing is asked.
So answer 2 holds for what `mvm` reads,
and the one request is made by hand after the first sign-in
([the steps](../runbook/let-mvm-rent-machines-at-amazon.md)).

So the backend may be built.
What was chosen and why stands in the decision file once the backend is on `main`.

## What the owner decides

1.  **How `mvm` signs in.**
    - [IAM Identity Center](https://docs.aws.amazon.com/singlesignon/latest/userguide/permissionsetsconcept.html):
      a sign-in in the browser that can hold for up to 90 days,
      with a set of permissions that covers only what `mvm` does,
      and that can be ended centrally.
      It has to be set up once in Amazon's console.
      Until it ends,
      the token on this computer is as good as the sign-in.
    - [`aws login`](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sign-in.html):
      nothing to set up,
      12 hours at most,
      so agents at work overnight lose it,
      and it carries every permission of the account that signs in.
    - A key of a limited user:
      never ends,
      lies in a file on this computer and works from anywhere for whoever copies it.
2.  **Whether `mvm` may ask Amazon for higher limits**,
    and up to how many processors.
3.  **Whether `mvm` may make and keep the free standing things** that "What stands in the account" names,
    as it does with the routers at Google.
4.  **Whether jobs may rent there without a question each time.**
    The standing yes of 2026-12-20 names Google Cloud only.

## Rounds

Each is one task with its own check.
Everything but the last line of each is shown with a stand-in for the `aws` command;
the last line waits for the owner's sign-in.

1.  **Asking Amazon.**
    The one place that runs `aws`;
    a plain answer when nobody is signed in;
    what the account may use,
    read from Amazon;
    which kinds of machine fit a request,
    with their price;
    the list of permissions `mvm` needs,
    as a file the sign-in is set up from.
    Shown for real:
    `mvm --backend aws sizes`.
2.  **A machine.**
    Made,
    reached,
    given files,
    listed,
    ended by itself and destroyed,
    with the roles and network rules it needs.
    Shown for real:
    a command that says nothing for 70 minutes.
3.  **`run-commit`** with its template image.
4.  **Containers** on Fargate.
5.  **In the lineup**,
    by price,
    beside this computer,
    Beam and Google Cloud.

## What the first version had wrong

- It said one request goes to on-demand when spot has nothing.
  It does not.
- It let Session Manager carry the command by itself.
  A silent command can be cut,
  and it moves no files.
- It took the price of a kind with two processors times four.
- It left out the template of `run-commit`,
  the setting that a shutdown deletes the machine,
  and the roles.
- It asked whether machines or containers come first,
  which the owner had decided on 2026-12-19.
- It put AWS last by rule,
  where the price decides.
