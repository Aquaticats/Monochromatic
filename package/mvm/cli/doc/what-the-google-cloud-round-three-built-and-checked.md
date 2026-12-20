# What the Google Cloud round three built and checked

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19T20:47:22-05:00,
and continued it after the workstation reboot at 2026-12-19T21:03:01-05:00,
and its report cites no owner acceptance.
What is done:
the `gcloud` backend now carries create,
clone,
exec,
shell,
push,
pull,
run,
update and quota wait through the `gcloud` command,
with the host SSH keypair and known-hosts policy file,
documentation and MCP descriptions,
and a gated expensive live test excluded from `test:unit`.
What is checked:
build,
`lint.types`,
`lint` and `test.unit` for `package/mvm/cli` and `package/mcp/mvm`,
`pants --no-pantsd export-codegen //:check.files`,
red controls for the spot-to-standard fallback,
quota refusal at zero,
name-conflict preservation,
failed-create cleanup and next-zone capacity fallback,
and one real `gcloud` create and destroy with the project's instances and disks
listed empty afterwards.
What is open:
the host AppArmor profile does not yet let `ssh-keygen` write the backend's
default host key folder,
the IAP transfer bound for a chunk route is unmeasured,
and the owner has not authorized a billed run of the expensive live test.
The project id is masked as `bl...` throughout.

## What this round adds

`mvm --backend gcloud` creates a machine with spot first,
standard in the same zone on a capacity refusal,
and the next zone when standard also refuses capacity.
It chooses the cheapest fitting predefined type by the pinned spot rate read on
2026-12-19,
or the smallest fitting type when no pinned row exists,
and makes a custom E2 type with its published 5% premium when no predefined type
meets the floors.
A quota refusal waits for room or refuses at once at `--quota-wait-seconds 0`,
reading the quota through `gcloud quotas info describe` and counting running
machines under the caller's prefix and under `mvm-`.
A failed,
interrupted or unreadable create removes its instance and any labelled disk it
left,
while a name-conflict refusal leaves another caller's machine alone.
Every create passes `--no-service-account --no-scopes`,
places only the host public key in metadata for `ubuntu`,
and carries `mvm=true` and,
for a round-shaped name,
`mvm-round=<prefix>`.

`exec` and `shell` run through `gcloud compute ssh` as `ubuntu`,
and `push` and `pull` move one file through `gcloud compute scp --compress`.
Every call passes `--plain` and explicit OpenSSH options through `--ssh-flag`
and `--scp-flag`,
including `-F /dev/null`,
the managed key,
the backend's own known-hosts file and `StrictHostKeyChecking=accept-new`.
`clone` snapshots the source disk with `gcloud compute snapshots create`,
creates the destination in the source's zone and deletes the temporary snapshot
on the way out,
including on failure.
`update` confirms the login and project by a read-only listing and reports the
current default image and the pinned rate table's read date.
`run` uses the shared ephemeral teardown.

## What rests on what

The create and failure classifiers use the installed `gcloud` 596.0.1 help and
error-code source,
and the stand-in `gcloud` command in
`src/backend/gcloud/fixture.gcloud-cli-stand-in.ts`.
The live create and destroy rest on real `gcloud` 596.0.1 invocations against
the project masked as `bl...`,
with no project id printed.
The pinned prices rest on the 2026-12-19 readings in
`doc/planning/google-cloud-in-place-of-beam.md` and
`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`.
The custom-machine 5% premium rests on the published rule recorded in
`doc/planning/google-cloud-in-place-of-beam.md`,
"Machine types and sizes".
The quota ids described through `gcloud quotas info describe` rest on
`gcloud quotas info list --service=compute.googleapis.com` read on 2026-12-19.

A compressed chunk route for large pushes and pulls is not built in this round:
IAP TCP forwarding is documented as not intended for bulk transfer and
disconnects an idle session after an hour,
and no IAP transfer bound has been measured,
so `push` and `pull` use `gcloud compute scp --compress` alone.

## The host key and AppArmor

The default host key folder is `~/.local/share/mvm/gcloud`,
and the workstation's `ssh-keygen` AppArmor profile grants only `~/.ssh` and
named folders including `~/.local/share/mvm/ovh`.
The first real create attempt therefore failed before contacting Google Cloud
with:

```text
# package/mvm/cli/doc/what-the-google-cloud-round-three-built-and-checked.md
Saving key "/home/user/.local/share/mvm/gcloud/id_ed25519" failed: Permission denied
```

Following the probe's recorded workaround,
the live check set `MVM_GCLOUD_DATA_DIR` to the existing managed keypair folder
`~/.local/share/mvm/ovh`,
whose private half stayed on this host and whose public half went into the
instance metadata.
A host change widening the `ssh-keygen` profile for
`~/.local/share/mvm/gcloud` is still to be made by the coordinating session;
this run made no host change.

## The live create and destroy

One spot `n4-highcpu-4` machine was created with the new code in
`northamerica-northeast1-a` and destroyed with the new code.
Both commands exited zero and printed no project id or address.
The project's instance listing and disk listing filtered to name,
status and zone were empty afterwards,
and `mvm --backend gcloud list --prefix xa-` said no machine of the prefix.
The IAP firewall rule `mvm-iap-ssh`,
the Cloud Router `mvm-probe-router` and the Cloud NAT `mvm-probe-nat`
that the probe left in the project stayed there and were not changed.
The expensive live test `src/backend/gcloud/provision.expensive.unit.test.ts`
remains skipped unless `MVM_GCLOUD_LIVE_TEST=1`,
and the owner has not authorized a billed run through it.
