# `gcloud compute instances create` 596.0.1 with `n4-highcpu-4` refuses a `pd-balanced` boot disk

Recorded 2026-12-19T19:01:27-05:00 from the Google Cloud probe.
Unapproved and non-final;
the owner declares completion.

## Symptom

Creating a spot `n4-highcpu-4` instance with a 20 GiB `pd-balanced` boot disk
fails with exit status 1 before any instance exists:

```console
$ gcloud compute instances create <name> --zone=northamerica-northeast1-a \
    --machine-type=n4-highcpu-4 --provisioning-model=SPOT \
    --instance-termination-action=DELETE \
    --image-family=ubuntu-2404-lts-amd64 --image-project=ubuntu-os-cloud \
    --boot-disk-size=20GB --boot-disk-type=pd-balanced \
    --no-service-account --no-scopes --network=default --subnet=default \
    --no-address --tags=mvm-ssh --labels=mvm=true
ERROR: (gcloud.compute.instances.create) Could not fetch resource:  - pd-balanced disk type cannot be used by n4-highcpu-4 machine type.
```

The same command with `--boot-disk-type=hyperdisk-balanced` succeeds
and creates a 20 GiB boot disk of type `hyperdisk-balanced`.

On 2026-12-20 a live `mvm --backend gcloud run-commit` attempt chose
`n4a-highcpu-1` from the price list and got the same rule:
`pd-balanced disk type cannot be used by n4a-highcpu-1 machine type.`
The N4A family is Hyperdisk-only too, so the backend now maps the C4D, C4N,
N4A and N4D fourth-generation families to `hyperdisk-balanced` along with
C3, C4, C4A and N4.
The installed client lists `pd-balanced` among the zone's disk types,
so the client passes the flag and the Compute Engine API refuses it.

## Root cause

The refusal is a Compute Engine machine-series compatibility rule:
the N4 machine series supports Hyperdisk volumes,
not Persistent Disk volumes,
and its default boot disk type is `hyperdisk-balanced`.
The gcloud 596.0.1 client does not check the machine series against
`--boot-disk-type` before sending the insert request,
so the refusal arrives as a request error from the API.

The N4 high-CPU machine type's own description
(`gcloud compute machine-types describe n4-highcpu-4 --zone=northamerica-northeast1-a`)
reports 4 vCPUs and 8192 MiB,
and does not describe disk compatibility.

## Verification

Version under test:
Google Cloud SDK 596.0.1,
gcloud core 2026.12.17,
against the Compute Engine API on 2026-12-19.

What fails:

- `--machine-type=n4-highcpu-4 --boot-disk-type=pd-balanced`
  fails with the error quoted in section `Symptom`.
- The same failure repeated on all three probe attempts.

What works:

- `--machine-type=n4-highcpu-4 --boot-disk-type=hyperdisk-balanced`
  with `--boot-disk-size=20GB` and `--provisioning-model=SPOT`
  creates the instance and reports it `RUNNING`.
- `gcloud compute disks list --filter=name=<name>`
  reports the boot disk with `sizeGb: "20"` and `type: hyperdisk-balanced`.

The full readings are in the probe record
[`what-the-google-cloud-probe-measured.md`](../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md).

## Verified workarounds

- Use `--boot-disk-type=hyperdisk-balanced` for an N4 machine.
  Tradeoff:
  the disk price is the Hyperdisk Balanced rate
  (`$0.088` per gibibyte month in Montreal on 2026-12-19,
  from the Disks and images pricing page),
  not the `$0.11` per gibibyte month of `pd-balanced`;
  anything that assumes `pd-balanced` must name Hyperdisk instead.
- Or choose a machine series that supports Persistent Disk
  when a `pd-balanced` boot disk is required.
  Tradeoff:
  the measured spot price and quota family change with the series.

## What does not work

- Passing `--boot-disk-type=pd-balanced` to an N4 create
  is refused by the API every time.
- `gcloud compute disk-types list` in the zone listing `pd-balanced`
  does not mean the machine series accepts it.

## Upstream filing decision

Nothing to file:
the machine-series restriction is intended behavior,
and the installed client's missing pre-check is a usability gap,
not a failure of the documented API.
No issue or comment was drafted.
