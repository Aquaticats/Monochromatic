# An OVHcloud instance answer read from a running machine carries its image and a non-empty imageId

Unapproved and non-final:
the owner declares completion.
Read by the round for issue 6889 on 2026-12-07,
which made one OVHcloud instance with this backend,
read that instance's answer once while it stood,
and destroyed it.

The values that stand as `<...>` in this page are this round's masking,
listed under section `What the placeholders stand for`.
Nothing else is edited:
the body is the one OVHcloud answered that read,
field for field,
so a reader can compare it with the schema and with `package/mvm/cli/src/backend/ovh/types.ts`.

## What was read

The read is `readInstanceAnswer`,
added for this round in commit `2a80418116719001beee3d9ce6d6b075d4f0e703`
(`package/mvm/cli/src/backend/ovh/api-resources.ts:285-317`).
It is `GET /v1/cloud/project/<project>/instance/<the instance's identifier>`,
through `ovhRequest<unknown>`,
which is the same request `getInstance` makes,
with the body handed back before it is narrowed into the instance this backend reads.
No command calls it:
it is exported for the live check only.

The machine was the live check's own,
made by `mise run //package/mvm/cli:test:ovh`,
which the decision authorises:
"Its billed live tests are authorised,"
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
section "Decision").
The check made it at 2026-12-07T16:43:43Z,
read its answer once at 2026-12-07T16:45:33Z,
and destroyed it at 2026-12-07T16:45:54.062Z,
after which the project's listing held nothing of it.
The read was the only one this round made against a standing machine,
and no second machine was made.

## The answer as OVHcloud sent it

```json
{
  "id": "<instance id>",
  "name": "mvm-live-111d43",
  "ipAddresses": [
    {
      "ip": "<address>",
      "type": "public",
      "version": 4,
      "networkId": "<network id>",
      "gatewayIp": "<address>"
    },
    {
      "ip": "<address>",
      "type": "public",
      "version": 6,
      "networkId": "<network id>",
      "gatewayIp": "<address>"
    }
  ],
  "status": "ACTIVE",
  "created": "2026-12-07T16:43:43Z",
  "region": "BHS5",
  "flavor": {
    "id": "<flavor id>",
    "name": "d2-4",
    "region": "BHS5",
    "ram": 4,
    "disk": 50,
    "vcpus": 2,
    "type": "ovh.d2",
    "osType": "linux",
    "inboundBandwidth": 250,
    "outboundBandwidth": 250,
    "available": true,
    "planCodes": {
      "monthly": "d2-4.monthly.postpaid",
      "hourly": "d2-4.consumption",
      "license": null
    },
    "capabilities": [
      {
        "name": "resize",
        "enabled": true
      },
      {
        "name": "snapshot",
        "enabled": true
      },
      {
        "name": "volume",
        "enabled": true
      },
      {
        "name": "failoverip",
        "enabled": true
      }
    ],
    "quota": 4
  },
  "flavorId": "<flavor id>",
  "image": {
    "id": "<image id>",
    "name": "Ubuntu 26.04",
    "region": "BHS5",
    "visibility": "public",
    "type": "linux",
    "minDisk": 0,
    "minRam": 0,
    "size": 4,
    "creationDate": "2026-08-20T17:30:31Z",
    "status": "active",
    "user": "ubuntu",
    "flavorType": null,
    "tags": [],
    "planCode": null
  },
  "imageId": "<image id>",
  "sshKey": {
    "id": "<ssh key id>",
    "name": "<ssh key name>",
    "regions": [
      "BHS5"
    ],
    "fingerPrint": "<ssh key finger print>",
    "publicKey": "<ssh key material>"
  },
  "sshKeyId": "<ssh key id>",
  "monthlyBilling": null,
  "planCode": "d2-4.consumption",
  "licensePlanCode": null,
  "operationIds": [],
  "currentMonthOutgoingTraffic": null,
  "rescuePassword": null,
  "availabilityZone": null
}
```

## What the answer shows

This answer carried an `image`,
so the `image` key was present and not absent:
it held the booted catalogue image with its own identifier,
its name "Ubuntu 26.04",
its status `active` and its login account `ubuntu`.
Its `imageId` held an identifier and not the empty string,
and the instance's `status` was `ACTIVE` in the region `BHS5`.
So this machine did not meet the state issue 6889 records,
where an answer carries no `image` and an `imageId` that is `''`:
the answer read here is the state's opposite in both fields,
and the first line under the issue's "Done means" stays open.
The state is the provider's to give,
and one machine is all this round was to make,
so this page records one meeting,
and claims nothing about how often OVHcloud answers this way,
in this region or in any other.

## What the placeholders stand for

- `<project>`:
  the project the request path names,
  which is the shape `maskProjectId` writes
  (`package/mvm/cli/src/backend/ovh/api.ts:58`).
  The body itself carries no project field.
- `<instance id>`:
  the identifier OVHcloud gave the machine.
- `<address>`:
  every address the answer held,
  of either family,
  and each address's gateway.
- `<network id>`:
  the identifier of the project's network the addresses belong to.
- `<flavor id>`:
  the identifier of the size the machine ran,
  held in `flavor.id` and in `flavorId`.
  The size's own name,
  `d2-4`,
  and its plan codes stand,
  because they name a catalogue size and not a machine or a person.
- `<image id>`:
  the identifier of the booted image,
  held in `image.id` and in `imageId`.
  Masked because a branch scan refuses a provider identifier wherever it stands,
  and not because the value is sensitive.
- `<ssh key id>`,
  `<ssh key name>`,
  `<ssh key finger print>`,
  `<ssh key material>`:
  the identifier,
  name,
  digest,
  and public material of the project key the create injected into the machine.
- The machine's name,
  `mvm-live-111d43`,
  stands unmasked.
  A label of a machine that no longer stands may stay in evidence,
  which the owner decided
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "A destroyed machine's label may stay in evidence").

## What this does not settle

It does not say in which states an answer carries no `image` and an `imageId` that is `''`;
that state is an instance booted from a bootable volume instead of an image,
which `doc/troubleshooting/mvm-ovh-a-create-reads-the-projects-images-as-one-image.md`
records from OVHcloud's API reference.
This page's one answer carried an image,
so it did not meet that state.
It also does not say that the per-instance read can never answer with an `image`,
which the reference left open:
`cloud.instance.Instance.image` is nullable,
and the read this backend makes takes no `withImage` parameter
(`doc/troubleshooting/mvm-ovh-a-create-reads-the-projects-images-as-one-image.md:111-132`),
and this answer carried the whole image object anyway.
One answer from one machine in one region shows what that one machine was answered,
and nothing wider.
