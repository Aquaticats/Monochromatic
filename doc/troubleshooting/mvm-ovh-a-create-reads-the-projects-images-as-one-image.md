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

**What is not proven here:**
the round could read no instance body,
because a read of the provider's API from this workstation is not a run's to make,
and the instance was deleted before anything else could look.
So the reading that the answer carried no `image` and an `imageId` that was the empty string is an inference from the
empty identifier in the path,
not a capture
(reworded 2026-12-05T01:25:01-05:00:
a missing `imageId` would have made the path end `/image/undefined`,
and the recorded path ends `/image/`).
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
- The mend belongs in `package/mvm/cli`:
  `getImage` should refuse an empty identifier with a sentence that names the instance whose body carried none,
  and `instanceImageUser` should not ask for an image at all when the instance named no identifier.
  A control beside `instances.unit.test.ts` would hold it.
