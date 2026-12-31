# compare-by-core

Ready to publish.

One owner for comparators built from named keys.

`compareBy` builds a comparator that applies each key in order,
so the ordering rule lives once instead of at every call site.
Each key states its own direction,
and a key over text must state how text is compared,
so a caller cannot get a silent default.
Issue 671 holds the design.

## Usage

```ts
import { compareBy, } from '@monochromatic-dev/compare-by-core';

const bySize = compareBy({
  keys: [
    { select: (size: Size) => size.vcpus, },
    { select: (size: Size) => size.memoryGiB, },
    {
      select: (size: Size) => size.name,
      strings: 'locale',
    },
  ],
  label: 'bySize',
});
```

A string key carries `strings`:
`locale` follows `String#localeCompare`,
`code-unit` follows UTF-16 code-unit order,
and `code-point` follows Unicode code-point order.
A numeric key takes no `strings`.
`direction` is `'ascending'` when omitted or `'descending'` when the key runs the other way.
A full tie answers zero,
and the comparator's function name is `label`.

## Sources this package owns

The comparators of `package/mvm/cli` that issue 671's first step moved here:

- `compareBySize` in `package/mvm/cli/src/backend/offer-order.ts`,
  used by the AWS size listing and `byHourlyPrice`.
- `compareGcloudAttemptsBySize` in `package/mvm/cli/src/backend/gcloud/create-attempt-builders.ts`.
- `bySize` in `package/mvm/cli/src/backend/hetzner/server-type-words.ts`.
- `bySize` in `package/mvm/cli/src/backend/ovh/flavors-a-request-may-use.ts`.
- `nearestFirst` in `package/mvm/cli/src/backend/hetzner/server-type-fit.ts`.
- `nearestFirst` in `package/mvm/cli/src/backend/ovh/flavors-nearest-and-refusal.ts`.
- `cheaperFirst` in `package/mvm/cli/src/backend/hetzner/sizes.ts`.
- `newestFirst` in `package/mvm/cli/src/fixed-image-templates.ts`.
- `newestFirst` in `package/mvm/cli/src/backend/podman/dev-tools-image-listing.ts`.

Other packages' comparators stay where they are until later steps of issue 671.

Source imports use the package's `/ts` subpath,
per `doc/decision/workspace-ts-source-imports.md`.
