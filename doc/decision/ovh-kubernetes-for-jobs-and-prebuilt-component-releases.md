# Compute and release choices for the wrapper and shadows

## Instructions received on 2026-12-12T02:37:26+00:00

The owner asked for work that needs no virtual machine to use the existing OVHcloud Kubernetes cluster.
Use it first.
If the owner must unblock the cluster,
explain the exact action needed and run suitable work locally in the meantime.
The correction at 2026-12-12T02:38:07+00:00 ruled out making local execution the default.

Keep machine-specific checks on an [OVHcloud guest](./mvm-gains-an-ovhcloud-backend-billed-by-the-second.md).
A guest can provide its own kernel,
boot sequence,
mounts or block devices.
A cluster job can consume a build from GitHub or a checkout without needing a guest.

The owner gave standing permission to publish prebuilt component binaries on GitHub Releases.
Use [the release workflow](./releases-run-in-ci.md) and the
[wrapper release policy](./wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md).
Reuse verified downloads,
dependency caches and matching build outputs.
A locally changed test still needs a build of that change.
A released executable cannot substitute for a test binary compiled with test switches.

## Time and cost, clarified on 2026-12-12T02:42:50+00:00

The owner authorized billable nodes at 2026-12-12T02:40:11+00:00
and asked for a larger node whenever it would meaningfully shorten the work.
Check what determines the finish time.
A worker can run independent jobs together or give a compiler more memory.
Check how much work is runnable alongside a download or a queued release before adding capacity.
Avoid leaving capacity billed once its work ends.

## How Codex applied the decisions on 2026-12-12T02:54:51+00:00

Unapproved implementation record.
The existing free control plane in `BHS5` reported no pools or nodes through OVHcloud,
and the Kubernetes nodes API agreed.
Codex created a temporary hourly `d2-8` pool that can scale from zero to one node.
The OVHcloud size listing gave CAD 0.06392 per hour before tax for that size.
Only the invoice can establish the amount billed.
Kubernetes reported `3830m` CPU and `6047720Ki` memory allocatable.
The release checks run as an unprivileged user with a read-only root and no service account token.
A job-local cache separates archives by digest and verifies each hit before extraction.

Codex checked the public archives and ran Linux x86-64 commands on the worker.
The [integration record][checks] tracks results and gaps.

[checks]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

A Git guest that had already compiled the integration tests supplied matching executables to the ZFS guest.
Codex checked the digest after both transfers and the guest ran the named tests.
The test executables stay private to the run.

## Worker and cache checks on 2026-12-12T03:40:58+00:00

Codex used the `d2-8` node to verify the published archives while the `c3-32` node built Git's test targets.
Only the latter needed a Rust compiler.
The builder had 16 virtual CPUs and the job requested 13.
The catalogue read by `mvm --backend ovh sizes --location BHS5 --server-type c3-32`
gave CAD 0.68164 per hour before tax for an instance with local storage and a public IPv4 address.
These are catalogue rates for the sizes.
No invoice or comparison with a smaller build worker was available.

The build kept the downloaded tools and a Cargo target directory across revisions in the same job.
On an unchanged offline build of `a5b137be85`,
Cargo marked 334 of 334 artifacts fresh.
The cache disappeared with the job.
Use versioned GitHub archives and the lock's digest across jobs.
Keep builds that enable test switches out of the installation path.
No compiled test executable was attached to a release.

The Kubernetes job and the ZFS guest had different C libraries.
The test build targeted the guest's glibc 2.39.
Codex checked the transfer digest before running the named tests in the guest.
The guest supplied the kernel and mounts.
The cluster did the builds and source checks.

The provider reported no pools at 2026-12-12T03:40:37+00:00.
Kubernetes had no nodes.
The test namespace was empty but its deletion still needed the metrics API.
Keep the last worker until the namespace is gone.
The [cleanup note](../troubleshooting/kubernetes-namespace-remains-when-the-last-worker-leaves.md)
records the metrics service diagnosis and recovery.
The [integration record][checks] records the cleanup and installation checks.

## Proposed agent guidance

Codex proposes tightening the supplied-resource rule in `AGENTS.md` to retain the existing general duty
and make the cluster preference explicit.
The instructions in this decision already apply.

> Verify and use supplied resources first.
> Use OVHcloud Kubernetes for ordinary jobs and guests for machine-specific checks.
> If cluster access needs the owner,
> explain the fix and run locally meanwhile.
