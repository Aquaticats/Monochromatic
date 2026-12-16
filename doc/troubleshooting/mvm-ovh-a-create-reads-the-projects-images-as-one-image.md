# An OVHcloud create fails reading the new instance's image, because it asks the collection

Unapproved and non-final:
the owner declares completion.
Written by the round of 2026-12-04 that made the wrapper's fuzz sidecar compile again,
which could not rent the machine its last checks needed.

## What you see

`mvm --backend ovh create` makes the instance,
waits for it to run,
and then ends nonzero:

```text
mvm: creating <the machine's name> failed: OVHcloud GET /v1/cloud/project/<project>/image/ gave no readable answer: the image's body is a list, not the image this backend reads. The instance was deleted, so nothing is left billed.
```

Three calls in a row met it on 2026-12-05 between 02:18 and 02:34 UTC,
the third after a five-minute wait,
and every one of them deleted the instance it had made,
so nothing was billed.
A fourth call five minutes after the third made its machine normally,
and the answer was not seen again that night.
The two earlier `create` calls of that evening,
at about 01:00 and 01:17 UTC,
each answered `instance <name> is running at <address>; waiting for SSH as ubuntu`.

`mvm --backend ovh destroy <the name>` after such a failure answers that nothing of the machine is left.

## Why it happened

The path in the line names no image:
`/v1/cloud/project/<project>/image/` is the collection,
and the answer is therefore the array of the project's images.

`getImage` (`package/mvm/cli/src/backend/ovh/api-resources.ts:426`) builds its path from the identifier it is given,
so an empty identifier asks the collection.
It refuses that answer at `api-resources.ts:443`,
which is where the sentence comes from.

The identifier comes from the running instance's own body.
`instanceImageUser` (`package/mvm/cli/src/backend/ovh/instances.ts:491`) reads
`instance.image ?? await getImage({ imageId: instance.imageId })`,
and `provisioning.ts:304` asks `instanceLoginUser`,
which asks `instanceImageUser` at `instances.ts:525`,
right after `waitUntilRunning`
(corrected 2026-12-05T01:25:01-05:00:
this line first said line 304 asks `instanceImageUser` itself),
to learn which account an SSH client logs in as.
(corrected 2026-12-06T08:22:41-05:00:
the pointers to `instances.ts` and `provisioning.ts` name the code before `766286ade7`:
`instances.ts:491` and `instances.ts:525` now fall in the documentation of `instanceImageUser`,
the `instance.image ?? await getImage(...)` expression is gone,
and `provisioning.ts:304` asks no `instanceLoginUser`.)

**What is not proven here:**
the round could read no instance body,
because a read of the provider's API from this workstation is not a run's to make,
and the instance was deleted before anything else could look.
So the reading that the answer carried no `image` and an `imageId` that was the empty string is an inference from the
empty identifier in the path,
not a capture
(reworded 2026-12-05T01:25:01-05:00:
a missing `imageId` would have made the path end `/image/undefined`,
and the recorded path ends `/image/`;
since `ca53dbecb7` of 2026-12-06 an answer with no `imageId` asks for no image at all).
What a person can check in one call is the body of `GET /v1/cloud/project/<project>/instance` for a machine the account
still holds.

## What to do

- Retry once after a minute,
  in case the provider's answer changes back:
  on the evening of 2026-12-04 that did not help.
- If it keeps answering this,
  no size and no region change it,
  because the read that fails is of the project's images
  and not of the machine's size or place.
- Nothing bills while this stands:
  each failed create deletes its instance,
  and `mvm --backend ovh list --prefix <the round's prefix>` shows no machine of that round.
- The mend landed:
  see section `The state is met`,
  which names the commit and what it changed.

## The state is met

Unapproved and non-final:
the owner declares completion.
Written by the round that began 2026-12-05T01:27:25-05:00,
which handed the backend stand-in answers and ran no real create.

Commit `766286ade74c95df58dc996fa7867ff7e5ba5a15` meets it:
a create takes the login account from the image it asked OVHcloud to boot,
which it holds before the instance exists,
so a running body that names no image no longer decides who logs in.
`instanceImageUser` answers `''` for a body that names neither image,
without asking anything;
`getImage` refuses an empty identifier before it builds a path,
so no caller can ask the project's collection as one image.
That refusal names the state and not an instance,
because an identifier is all `getImage` is given;
the instance is named where the body is read,
and a create whose image names no login account is refused before the wait for the running status,
in a sentence naming that image and the instance,
with the instance it made deleted.
The controls are in `images.unit.test.ts`,
`api-resources.unit.test.ts` and `lifecycle.unit.test.ts`,
and the one that met the sentence kept above was red before that commit.

OVHcloud's own description of the two fields,
as the brief of that round records reading it from `https://eu.api.ovh.com/v1/cloud.json`
on 2026-12-05 (that address answered status 200,
2,266,806 bytes):

- `cloud.instance.Instance.image` is `"canBeNull": true`,
  "Instance image",
  typed `cloud.image.Image`.
- `cloud.instance.Instance.imageId` is `"canBeNull": false`,
  "Instance image id",
  typed `string`.
- `GET /cloud/project/{serviceName}/instance/{instanceId}` answers `cloud.instance.Instance`,
  and only the region-scoped read takes a `withImage` parameter,
  "Add image information in response".
- `cloud.image.Image.user` is `"canBeNull": false`,
  "User to connect with".

So the reference says an instance answer may carry no `image` at all:
the field is nullable,
and the read this backend makes of one instance cannot ask for it.
It does not forbid an empty `imageId`,
because `canBeNull` false forbids null and not the empty string.

## The state that carries no image

Unapproved and non-final:
the owner declares completion.
Read from OVHcloud's own API reference on 2026-12-15,
with no request made to a project.

OVHcloud's Public Cloud Compute Instances API reference
([OVHcloud Public Cloud Compute Instances API reference][ovh-compute-instances-api],
read on 2026-12-15) names the state:
an instance booted from a bootable volume instead of an image has no image.
It states that "An instance booted from a volume has `image` set to null and cannot be rebuilt"
and describes the boot source as either `targetSpec.image` or one volume entry with `role: BOOT`.

The legacy v1 schema at `https://eu.api.ovh.com/v1/cloud.json`
(read on 2026-12-15) matches that for the path this backend reads:

- `cloud.instance.Instance.image` is `"canBeNull": true`,
  "Instance image",
  typed `cloud.image.Image`.
- `cloud.instance.Instance.imageId` is `"canBeNull": false`,
  "Instance image id",
  typed `string`.
- `cloud.ProjectInstanceCreation` and `cloud.instance.CreateInput.BootFrom` take either an `imageId` or a `volumeId`,
  "Boot the instance from an image or a volume.
  Both cannot be null.",
  where `volumeId` is "Specify a volume id to boot from it".
- The region-scoped `cloud.instance.InstanceList` types both `image` and `imageId` nullable.

So the state named by the reference is a boot-from-volume instance:
its answer carries no `image`,
and its identifier names no image.
The legacy v1 `imageId` is declared a non-null string,
so the no-image answer carries `''` there;
the newer region-scoped `cloud.instance.InstanceList` model types `imageId` nullable.
The path in the create failure of 2026-12-02 ended `/image/` and not `/image/undefined`,
which is the empty-string form.
Why OVHcloud answered that way for that one instance is still unknown,
because its answer was not kept,
and the state named by the reference does not prove what that machine was booted from.
The controls prove what this backend does with such an answer;
no kept answer of a real instance in this state exists yet.

A create that meets the state now records it.
`waitUntilRunning` says one `info` line on the running answer it hands back,
and `info` is what the create's own standard output carries,
so the line lands in the `mvm-create.log` the ZFS guest recipe keeps:

```text
[info] [2026-12-06T13:17:00.708Z] [mvm] [waitUntilRunning] the instance answer carries no image and an imageId that is the empty string, in region bhs5
```

That line is a capture of the built wait,
handed the default logger,
over a stand-in answer and never a real one,
so its region is the stand-in's.
Its words are `package/mvm/cli/src/backend/ovh/instances.ts:777-781`.
It names the region and which of the two fields the answer lacked,
and nothing else of the answer,
because the machine stands while the wait runs.
The line is not the answer:
a person who finds one in a create's log has the shape and the region of a meeting.
One answer read from a standing machine of this backend,
and what it carried,
is kept at `doc/troubleshooting/mvm-ovh-an-instance-answer-read-from-a-real-machine.md`;
that answer carried an image and a non-empty `imageId`,
so it did not meet this state.

[ovh-compute-instances-api]: https://developers.eu.ovhcloud.com/reference/public-cloud/compute/instances/#:~:text=An%20instance%20booted%20from%20a%20volume%20has%20image%20set%20to%20null
