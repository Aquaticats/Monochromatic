# Which Google machines can run virtual machines inside

**Written by Claude**,
2026-12-25.
No owner acceptance is cited.

`mvm` offers a job that declares `--needs-vm kvm` only the machine series listed under
[What each series had](#what-each-series-had) as having `/dev/kvm`.
The list stands in `package/mvm/cli/src/backend/gcloud/machine-types-with-nested-virtualization.ts`.

## Why a list

Google Cloud gives a guest the processor's virtualization only when the machine is created with
`--enable-nested-virtualization`,
and only on some series.
Its [page on nested virtualization][nested] leaves out E2,
Arm,
every AMD series but N4D,
and memory-optimized series but M4 and M4N.

A create with the flag succeeds on the other series too:
on 2026-12-25 at 03:15-05:00 `e2-standard-2` and `n2d-standard-2` were made with it,
and `gcloud compute instances describe` answered `enableNestedVirtualization: true` for the second.
Neither guest had `/dev/kvm`.
So a create that succeeds says nothing about KVM,
and no refusal teaches `mvm` which series lack it.

## What each series had

One spot machine of each,
in `us-central1-a`,
with Google's Ubuntu 24.04 image,
on 2026-12-25 between 03:15 and 03:23-05:00.
A startup script wrote `ls -l /dev/kvm`,
the processor's name and the loaded modules to the serial console;
every machine was deleted afterwards.

- C2,
  C3,
  C4,
  N1,
  N2 and N4 (Intel):
  `/dev/kvm` with `kvm_intel` loaded.
- N4D (AMD EPYC 9B45):
  `/dev/kvm` with `kvm_amd` loaded.
- E2 (on an AMD EPYC 7B12),
  N2D and C2D:
  no `/dev/kvm` and no virtualization flag on the processor.

Series that were not made,
such as M4,
are not offered.
To add one,
make a machine of it the same way and look for `/dev/kvm` in the guest.

## Who may open it

The device is `crw-rw---- root kvm` in Google's Ubuntu image,
and the login account `ubuntu` is not in the group `kvm`.
`mvm` writes a udev rule that opens it to every account,
through the machine's cloud-init text,
before the first login.
A group would count only from the next login on,
and `mvm` keeps its connection open between commands.
A `run-commit` runs its command as root and needs no rule.

[nested]: https://cloud.google.com/compute/docs/instances/nested-virtualization/overview#restrictions
