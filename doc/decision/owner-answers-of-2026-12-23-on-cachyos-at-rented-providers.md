# Owner answers of 2026-12-23 on CachyOS at rented providers

Answered between 2026-12-23T18:48-05:00 and 2026-12-23T19:03:07-05:00 in the question tool.
The work is issue [7257](https://github.com/Aquaticats/Monochromatic/issues/7257).

## A built image at Beam

Asked:
Beam keeps every image it builds,
and neither its command-line program nor its documented interface can delete one
([what was found](../../package/mvm/cli/doc/what-beam-keeps-of-an-image-it-built.md)),
so the rule that every stored cloud image expires after 24 hours cannot be kept there.
The options were one image that is brought up to date at each start (recommended),
a new image every day,
and no CachyOS at Beam.

The owner chose none of them and wrote:

> Do what we do for gcloud still,
> but when they start charging for storage and still doesn't provide an interface to delete images,
> we'll drop Beam entirely.

What follows from it:

- `mvm` uses no built image at Beam that is older than 24 hours and has a new one built instead,
  as it does at Google Cloud.
- The old images stay at Beam,
  because nothing can delete them.
  The owner accepts that as long as Beam does not bill storage.
- When Beam bills storage and still has no way to delete an image,
  Beam goes out of `mvm` and out of every job that uses it.
  On 2026-12-23 its [price page](https://www.beam.cloud/pricing#storage) said that storage is not billed yet
  and announced $0.0001 per GB and hour.

## Hetzner and OVHcloud

Asked whether CachyOS should be built for these two now.
The owner chose "A:
Leave both for now (Recommended)".
How it would be done stands in the pages on
[Hetzner](../../package/mvm/cli/doc/can-hetzner-boot-a-cachyos-of-our-own.md)
and [OVHcloud](../../package/mvm/cli/doc/can-ovh-boot-a-cachyos-of-our-own.md);
it is built when a job there needs it.
