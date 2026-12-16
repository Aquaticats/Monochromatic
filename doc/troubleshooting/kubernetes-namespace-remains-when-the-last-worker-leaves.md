# Kubernetes v1.36.6 kept a namespace in `Terminating` after the last worker left

## Symptom

Codex recorded this on the free OVHcloud control plane in `BHS5` at 2026-12-12T03:41:24+00:00.
The worker pool had gone.
The test namespace still appeared in a namespace listing with `NamespaceDeletionDiscoveryFailure` true.

```text
# Status of the disposable namespace from the Kubernetes API
Discovery failed for some groups, 1 failing: unable to retrieve the complete list of server APIs: metrics.k8s.io/v1beta1: stale GroupVersion discovery: metrics.k8s.io/v1beta1
```

This is an unapproved operating note.
The cluster owner need not change the free control plane.

## Root cause

Codex requested the namespace removal and pool removal together.
The Kubernetes nodes list was empty before the namespace disappeared.
The following API observations distinguish the discovery problem from unfinished jobs.

- The namespace reported `ContentRemoved` and `ContentHasNoFinalizers`.
  Its pods,
  jobs,
  service accounts and configuration maps were empty.
- `v1beta1.metrics.k8s.io` reported `Available=False` and `MissingEndpoints`.
  The `metrics-server` pod was pending with `Unschedulable` and its deployment wanted a replica.
- With a worker again,
  the deployment had a ready replica.
  The metrics API reported `Available=True` and `Passed`.
  The namespace then disappeared without a change to its finalizers.

## Reproduction and checks

Use an isolated namespace and the cluster's authenticated Kubernetes API.
These probes perform reads and do not require changing node counts.

```text
# Kubernetes API paths, substituting the test namespace for NAME
GET /api/v1/namespaces/NAME
GET /api/v1/nodes
GET /apis/apiregistration.k8s.io/v1/apiservices/v1beta1.metrics.k8s.io
GET /apis/apps/v1/namespaces/kube-system/deployments/metrics-server
GET /api/v1/namespaces/kube-system/pods
```

When the worker left first,
the namespace still existed with the diagnostic in `status.conditions`.
A healthy metrics API and an absent test namespace were the recovery observations.
A different failing API group needs its own diagnosis.

## Verified recovery

Codex started one hourly `d2-8` worker in a separate temporary pool for the release installation checks.
At 2026-12-12T03:49:30+00:00 the old namespace had disappeared.
The control plane and the metrics deployment remained in place.
This recovery used billable capacity.

Keep the last worker while deleting the test namespace.
Verify its identity by name and UID before requesting deletion.
Once the namespace is absent,
check that the worker runs no other application workloads and remove only the pool the run created.
Verify both the OVHcloud pool list and the Kubernetes nodes list.

## What did not work

A successful job and an empty workload list did not prove that namespace deletion had finished.
Simultaneous removal left the namespace behind.
No forced finalization was needed.

## Upstream filing

Nothing to file.
The evidence identifies a shutdown order that left a required service without a worker.
It does not establish a Kubernetes or OVHcloud defect.

The [compute decision](../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md)
records the checks and the use of temporary workers.
