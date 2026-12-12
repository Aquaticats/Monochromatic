# Compute and release choices for the wrapper and shadows

## Instructions received on 2026-12-12T02:37:26+00:00

The owner asked for work that needs no virtual machine to use the existing OVHcloud Kubernetes cluster.
Use it first.
If the owner must unblock the cluster,
explain the exact action needed and run suitable work locally in the meantime.
The correction at 2026-12-12T02:38:07+00:00 ruled out making local execution the default.

Use an [OVHcloud guest](./mvm-gains-an-ovhcloud-backend-billed-by-the-second.md)
when a check needs its own kernel, boot, mounts or block devices.
A host checkout, a hosted release workflow and a guest can each supply inputs to a cluster job.
That does not make the job depend on a guest.

The owner gave standing permission to publish prebuilt component binaries on GitHub Releases.
Use [the release workflow](./releases-run-in-ci.md) and the
[wrapper release policy](./wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md).
Reuse verified downloads, dependency caches and matching build outputs.
A locally changed test still needs a build of that change.
A released executable cannot substitute for a test binary compiled with test switches.

## Time and cost, clarified on 2026-12-12T02:42:50+00:00

The owner authorized billable nodes at 2026-12-12T02:40:11+00:00
and asked for a larger node whenever it would meaningfully shorten the work.
Check what determines the finish time.
A worker can run independent jobs together or give a compiler more memory.
An upstream release queue, a download cache hit and a test waiting for a filesystem event use different resources.
Avoid leaving capacity billed once its work ends.

## How Codex applied the decisions on 2026-12-12T02:54:51+00:00

Unapproved implementation record.
The existing free control plane in `BHS5` reported no pools or nodes through OVHcloud,
and the Kubernetes nodes API agreed.
Codex created a temporary hourly `d2-8` pool that can scale from zero to one node.
The OVHcloud size listing gave CAD 0.06392 per hour before tax for that size.
That figure is a catalogue price, not a bill.
Kubernetes reported `3830m` CPU and `6047720Ki` memory allocatable.
The release checks run as an unprivileged user with a read-only root and no service account token.
A job-local cache separates archives by digest and verifies each hit before extraction.

Codex checked the public archives and ran Linux x86-64 commands on the worker.
The [integration record](../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md)
tracks results and gaps.
A Git guest that had already compiled the integration tests supplied matching executables to the ZFS guest.
Codex checked the digest after both transfers and the guest ran the named tests.
The test executables stay private to the run.

## Proposed agent guidance

Codex proposes tightening the supplied-resource rule in `AGENTS.md` to retain the existing general duty
and make the cluster preference explicit.
The instructions in this decision already apply.

> Verify and use supplied resources first.
> Use OVHcloud Kubernetes for ordinary jobs and guests for machine-specific checks.
> If cluster access needs the owner, explain the fix and run locally meanwhile.
