# An AWS backend for `mvm`: what it needs and what the owner decides

**Written by Claude**,
2026-12-25.
Not accepted:
nothing is built before the owner's answers.
The facts were gathered by a read-only Pi run from Amazon's own pages on 2026-12-25;
the session read the limits and the address price again at their source.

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

## The limit comes first

- Amazon lets an account run
  [5 vCPUs of ordinary spot machines and 5 of on-demand ones in each region](https://docs.aws.amazon.com/ec2/latest/instancetypes/ec2-instance-quotas.html)
  until the limit is raised;
  use raises it by itself,
  and it can be asked for.
- Most jobs of this repository ask for eight.
  With the default an AWS backend takes none of them.
- [Smaller raises are usually granted automatically, larger ones go to support](https://docs.aws.amazon.com/servicequotas/latest/userguide/request-quota-increase.html).
  Amazon names no time.
- Containers (Fargate) have
  [a limit of their own, 6 vCPUs in each region](https://docs.aws.amazon.com/general/latest/gr/ecs-service.html).
- What this account may use is unread:
  its sign-in on this computer has expired.

## How it would work

Beside each part stands what the Google Cloud backend does today.

### Making a machine

One request (`CreateFleet`,
[type `instant`](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/instant-fleet.html)) names the processors and memory wanted,
and Amazon picks among every fitting type in every zone of one region,
spot first and on-demand when spot has none.
It cannot span regions,
so `mvm` asks region after region in the order of price.
Google needs one request for each type and zone.

### Ending it whatever happens here

Google deletes a machine itself after `--max-run-duration`.
EC2 has no such option.
Two guards together come nearest:

- the machine is made so that
  [its own shutdown deletes it](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-instance-lifecycle.html),
  and a timer inside shuts it down;
- Amazon's scheduler calls "terminate" once at the same time
  ([one-time schedule](https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html),
  free at this scale),
  for a machine whose system hangs.
  This leaves one permission role standing in the account.

### Reaching it, and its way out

- A machine has to fetch from GitHub and crates.io.
  A NAT gateway for that costs about 0.045 USD an hour whether used or not,
  some 33 USD a month.
  A public address costs
  [0.005 USD an hour](https://aws.amazon.com/vpc/pricing/) while the machine runs,
  and nothing stands afterwards.
- With a public address no port has to be open:
  [Session Manager](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-preferences-timeout.html)
  lets the machine call out and brings the command in that way.
  It needs a small program on this computer and a role for the machine.
  A session without a word for 60 minutes is cut,
  so a long silent command has to run apart from its session.
- [Instance Connect Endpoint](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/connect-with-ec2-instance-connect-endpoint.html)
  ends every connection after one hour,
  which rules it out for jobs of two.

### Images

Ubuntu's official image is found by name.
An own image with the development tools costs
0.05 USD for each GB and month,
so one of 20 GB that lives a day costs about three cents;
the rule that a stored image goes after 24 hours holds here too.

### Containers

The project runs what can run in a container in a container.
Fargate does that for 0.04048 USD for each vCPU and hour in Virginia
and has no kernel of its own to offer.
It wants a task definition for each kind of job.
It is a second step after the machines.

### The program

`mvm` calls the `aws` command,
as it calls `gcloud`:
the sign-in stays with that program,
and no library is added.

## What it costs

- Nothing while no machine runs,
  beside an image of the day.
- An `m7i.large` (2 vCPUs,
  8 GiB) was listed at 0.0413 USD an hour on spot in Virginia on 2026-12-25,
  by a public price file of Amazon's that no documentation names.
  Eight vCPUs of that kind are about 0.17 USD an hour,
  against 0.03 to 0.06 for eight at Google and Beam the same night.
  So AWS stands last in the order of price and is used when the others are full.

## What the owner decides

1.  **How `mvm` signs in.**
    [`aws login` lasts 12 hours at most](https://docs.aws.amazon.com/cli/latest/userguide/cli-configure-sign-in.html),
    so agents at work overnight lose it.
    [IAM Identity Center](https://docs.aws.amazon.com/singlesignon/latest/userguide/permissionsetsconcept.html)
    allows a sign-in of up to 90 days with permissions limited to what `mvm` does.
    A key of a limited user never ends and lies on this computer.
2.  **Whether `mvm` may ask Amazon for a higher limit**,
    and how high.
3.  **How a machine is reached**:
    no open port (Session Manager),
    or SSH open to this computer's address alone.
4.  **Machines first,
    or containers first.**
