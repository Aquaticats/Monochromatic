# `gcloud compute ssh` through IAP reports no instance until a fresh machine registers

Recorded 2026-12-20T08:17:00-05:00 from the live Google Cloud `run-commit` run.
Unapproved and non-final;
the owner declares completion.

## Symptom

A `gcloud compute instances create` call returns successfully,
and the next `gcloud compute ssh --tunnel-through-iap` to the same machine
fails at once with exit status 255:

```console
# gcloud compute ssh ubuntu@mvm-wt-e9215cfa0 --zone=us-east1-b --tunnel-through-iap ...
WARNING: To increase the performance of the tunnel, consider installing NumPy.
ERROR: [0] Error during local connection to [stdin]: Error while connecting [4047: 'Failed to lookup instance'].
Connection closed by UNKNOWN port 65535
```

The instance is listed in the zone after the create call,
and the listing after the failed `run-commit` still showed its kept template disk.

## Root cause

A newly created instance is not yet registered in the IAP tunnel backend,
so the tunnel answers error 4047 `Failed to lookup instance` until it is.
The probe recorded in `package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`,
section `2. Startup`,
measured the first successful `gcloud compute ssh --command true` at
31.335 s after the create call returned.
The `run-commit` port ran its guest script with a single `gcloud compute ssh`
call immediately after create returned,
so on a cold boot the tunnel refused before the machine could answer.

## Fix

`waitForGcloudRunCommitSsh` in
`package/mvm/cli/src/backend/gcloud/run-commit-ssh-ready.ts`
polls `gcloud compute ssh ubuntu@<machine> --command=true`
every 2 s for up to 120 s
(four times the measured 31.335 s registration time).
Only transient tunnel and boot answers are retried:
`failed to lookup instance`,
`failed to connect to backend`,
`connection refused`,
`connection timed out`,
`connection reset`,
`connection closed by unknown` and
`ssh: connect to host`.
Any other refusal fails at once.
A non-transient failure or an expired wait removes the unclaimed machine and
candidate disk,
then reports that the machine did not answer SSH.

## Verification

- Live failure quoted in section `Symptom` from the round 6 live `run-commit`.
- The live run of 2026-12-20T13:30:56Z waited from 13:31:12Z to 13:31:37Z
  and then ran `uname -a` on `n4-highcpu-2` in `northamerica-northeast1-a`.
- Stand-in controls in `package/mvm/cli/src/run-commit.unit.test.ts`
  hold a transient retry that masks the project id in streamed output and a
  non-transient refusal that removes the machine and disk.
- Showing the guard red:
  removing the readiness wait failed
  the first-run test (`expected 255 to equal +0`)
  and the non-transient test (`to include 'refused the SSH readiness probe'`).
