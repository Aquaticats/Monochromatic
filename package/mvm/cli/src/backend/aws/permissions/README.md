# What `mvm` may do at AWS

**Written by Claude**,
2026-12-25.
No acceptance or rejection of these files by the owner is recorded here.
Each action,
resource form and condition key was compared with
[Amazon's service authorization reference](https://docs.aws.amazon.com/service-authorization/latest/reference/reference.html)
in its
[machine-readable form](https://servicereference.us-east-1.amazonaws.com/)
on 2026-12-25,
which shows that a name exists and not that a call passes.

## What was tried against an account

On 2026-12-25 at 02:55-05:00 an account was set up with both files.
The session that started the round 1 writer reported
(the writer did not see the account's console):

- the permission set `mvm` holds `permission-set-inline-policy.json`,
  `mvm-role-boundary` holds `mvm-role-boundary.json`,
  and the profile `mvm` signs in with them,
  which was seen to hold and to refuse `iam list-users`;
- [IAM Access Analyzer's policy check](https://docs.aws.amazon.com/IAM/latest/UserGuide/access-analyzer-policy-validation.html)
  found no error in either,
  only two resources that a wider wildcard already covers
  (image and snapshot),
  and a note on `iam:PutRolePolicy` that the boundary condition answers.
  The two redundant resources grant nothing more and are still in the file.

The same day `mvm --backend aws sizes` ran with that profile and was refused nothing:
of `AskWhatMayBeRentedAndItsPrice` that shows
`ec2:DescribeRegions`,
`ec2:DescribeInstanceTypes`,
`ec2:DescribeSpotPriceHistory`,
`pricing:GetProducts` and `servicequotas:ListServiceQuotas`.
`servicequotas:GetAWSDefaultServiceQuota` was not called,
since the account's list held every quota asked.

### A machine, from 04:11 to 04:35-05:00

`create`,
`exec`,
`push`,
`pull`,
`list`,
`destroy` and `leftovers` ran with that profile in `us-east-1`,
and no call was refused.
Both roles were made under the boundary,
and `iam:AddRoleToInstanceProfile` passed with the condition `iam:PassedToService` as
`HandTheRolesToEc2AndTheScheduler` holds it,
so neither file needed a change.
The group of network rules,
a marked launch template,
a spot fleet of one machine,
a schedule,
an SSH session over Session Manager,
a termination and the removal of the template and the schedule all went through.

Not tried:
`ec2:CreateDefaultVpc` (the region had a default network),
a request on demand,
`servicequotas:GetAWSDefaultServiceQuota` as before,
and the statements for images (round 3).
Whether `ssm:TerminateSession` and its neighbours pass was not looked for.
`iam:CreateServiceLinkedRole` may or may not have been used:
whether the account already had Amazon's role for spot machines was not read.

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
  Amazon says
  [adding a role to an instance profile needs `iam:PassRole` too](https://docs.aws.amazon.com/IAM/latest/APIReference/API_AddRoleToInstanceProfile.html),
  and does not say that this check carries `iam:PassedToService`,
  which `HandTheRolesToEc2AndTheScheduler` requires:
  if round 2 is refused there,
  that condition is why.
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
