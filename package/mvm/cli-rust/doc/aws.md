# Amazon commands in the Rust mvm

Unapproved and non-final.
Moved here from the package `README.md` Status section when each provider started naming its own commands;
the words below are unchanged.

## `aws list`

`--backend aws list` and its `ls` alias are answered here from Amazon EC2's signed HTTPS reads,
with the role credentials read from the AWS CLI's cached Identity Center role-credentials file and kept in memory for one listing,
the enabled regions,
the standing machines asked side by side up to today's line of twenty-four requests,
every page followed and the local records read for memory and worktrees:
the same rows,
states,
sizes,
zone names,
gone times,
duplicate-name identifiers,
prefix filter and count,
record and request failure words,
masking of account numbers,
ARNs,
access key ids and tokens,
and exit status are printed without Node,
signed with HMAC-SHA256 and SHA-256 through the TLS client of rustls.
The call is handed over before any request when a sweep line waits,
when a run-owned record of this computer names an owner that ended,
when the call is verbose,
when the call named a host alias,
when `MVM_AWS_COMMAND` names a stand-in command,
when the local API address is not today's loopback root,
when the profile is not a plain Identity Center profile,
when the cached role credentials are missing or within botocore's fifteen-minute renewal window,
when a local machine record cannot be read plainly,
or when the sign-in would need a token,
a browser or a store write.

## `aws destroy`

`--backend aws destroy <name>` and its hidden `rm` alias are answered here for the plain case from Amazon EC2's signed HTTPS requests,
the schedule and launch-template removals,
and today's local record and host-folder removals.
The program reads the machine record for the region to ask first and the schedule name it carries,
finds the named machine by `DescribeInstances` filters for `mvm=true`,
its standing states and the exact `Name` tag,
terminates it with `TerminateInstances`,
and waits by polling `DescribeInstances` by instance id until Amazon says it is terminated or the deadline passes.
It removes the record's schedule with `DeleteSchedule` carrying one client token,
lists schedules with a signed GET with no body and left launch templates with direct signed requests,
falling back to the `aws` command where today's program falls back,
refuses a region that did not answer,
removes the AWS machine record and the provider record,
removes the leftover host folder with its shared-file line,
refuses a folder holding a local machine's records,
sends today's info and warning lines,
and exits with today's status without starting Node.
A change is sent again only where today's program sends it again:
a retryable 5xx refusal or lost answer for a read or safe change,
and up to ten tries for an unreadable accepted answer.
The call is handed over whole before any changing request when it is `--all`,
when it is verbose,
when it named a host alias,
when another logger level or destination is set,
when `MVM_AWS_COMMAND` names a stand-in command,
when the local API address is not today's loopback root,
when the profile is not a plain Identity Center profile,
when the cached role credentials are missing or within botocore's fifteen-minute renewal window,
when the machine record is not JSON or the host folder cannot be probed,
when the name reads `--by id` (refused in today's sentence),
or when the name breaks today's name rules (refused in today's sentence).
