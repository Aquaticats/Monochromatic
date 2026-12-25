# What `mvm` may do at AWS

**Written by Claude**,
2026-12-25.
Not reviewed or accepted by the owner.
No policy here has been tried against an AWS account:
each action,
resource form and condition key was compared with
[Amazon's service authorization reference](https://docs.aws.amazon.com/service-authorization/latest/reference/reference.html)
in its
[machine-readable form](https://servicereference.us-east-1.amazonaws.com/)
on 2026-12-25,
which shows that a name exists and not that a call passes.
Only `sizes` is built,
so every statement for rounds 2 and 3 is a forecast of what they will call.

## The two files

- `permission-set-inline-policy.json`:
  the inline policy of the IAM Identity Center permission set `mvm` signs in with.
- `mvm-role-boundary.json`:
  a managed policy to create by hand in the account,
  named `mvm-role-boundary`,
  before `mvm` makes its first role.
  It is the most any role `mvm` makes can ever do.
  Without it,
  somebody holding the sign-in could write any permission into a role named `mvm-…`
  and have the scheduler use it.

The attribute that marks what `mvm` made is the tag `mvm` with the value `true`.
Round 2 must set that tag,
and name its roles,
instance profiles and schedules `mvm-…`,
or these statements refuse it.
A role or instance profile that already exists with a name starting `mvm-` falls under them too.

## Each statement and what needs it

- `AskWhatMayBeRentedAndItsPrice`:
  `sizes` (round 1):
  enabled regions,
  instance types,
  spot price history,
  the on-demand price list and the account's limits.
- `FindWhatStands`:
  rounds 2 and 3:
  the image to start from,
  `list` and `leftovers`,
  the network of a region,
  and whether a new machine has reached Session Manager.
- `AskAFleetForOneMachine`:
  round 2,
  the `instant` fleet request.
- `StartOnlyMarkedMachines` and `UseWhatAMachineIsStartedFrom`:
  round 2,
  which the fleet request needs beside `CreateFleet`.
  A machine without the tag is refused,
  since `mvm` could neither list nor end it.
- `MakeMarkedLaunchTemplates` and `DeleteOwnLaunchTemplates`:
  round 2,
  because `CreateFleet` takes a machine's description from a launch template.
- `MarkOnlyWhileMaking`:
  rounds 2 and 3:
  tags are set as a thing is made and at no other time,
  so the tag cannot be put on somebody else's machine to end it.
- `EndOwnMachines`:
  round 2,
  `destroy`.
- `MakeTheDefaultNetworkOfARegionThatHasNone`:
  round 2,
  where a region has no default network.
- `MakeAMarkedSecurityGroup` and `MakeItInANetwork`:
  round 2,
  the group of network rules with no port open inward.
- `MakeAnImageOfAnOwnMachine` and `MarkTheNewImage`:
  round 3,
  the template image of `run-commit`.
- `DeregisterOwnImages` and `DeleteTheSnapshotsOfOwnImages`:
  round 3,
  removing a template image and its disk copy after a day.
- `OpenASessionToAnOwnMachine`,
  `OpenItAsSsh` and `EndAndResumeOwnSessions`:
  round 2,
  SSH inside a Session Manager connection.
  The last is the form of
  [Amazon's sample policy](https://docs.aws.amazon.com/systems-manager/latest/userguide/getting-started-restrict-access-quickstart.html);
  the authorization reference lists no condition key for `ssmmessages:OpenDataChannel`,
  so whether that condition lets the call through is open.
- `SetTheTimeAMachineIsDeletedAt`:
  round 2,
  the one-time schedule that deletes a machine whose system hangs.
- `MakeTheTwoRolesOnlyUnderTheBoundary`,
  `FindTheRoles`,
  `GiveAMachineItsRole` and `HandTheRolesToEc2AndTheScheduler`:
  round 2,
  the machine's role for Session Manager and the scheduler's role.
- `MakeAmazonsSpotRole`:
  round 2,
  the first spot request of an account needs
  [Amazon's role for spot machines](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/service-linked-roles-spot-instance-requests.html).

In the boundary:

- `WhatTheMachinesRoleMayDo`:
  the five actions of
  [Amazon's smallest Session Manager role](https://docs.aws.amazon.com/systems-manager/latest/userguide/getting-started-create-iam-instance-profile.html).
  Amazon's managed `AmazonSSMManagedInstanceCore` is not used:
  it also lets the machine read every stored parameter of the account.
- `WhatTheSchedulersRoleMayDo`:
  ending a marked machine.

## What is left out on purpose

- A port open inward
  (`ec2:AuthorizeSecurityGroupIngress`):
  needed only if round 2 measures that Session Manager cuts a silent command
  and SSH goes straight to the machine's address.
- Removing the roles,
  the instance profile and the security group:
  no round does it.
  They cost nothing and are removed in the console.
- Deleting schedules' groups,
  asking for a higher limit,
  and everything containers need (round 4).
