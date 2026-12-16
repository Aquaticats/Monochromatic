# A region from `mvm create` help got an OVHcloud 404

Codex checked the wrapper test environment with `mvm-cli` `0.0.2` at 2026-12-11T19:42:11-05:00.
This is an unapproved local diagnosis.
The observation applies to the project queried.

## Symptom

The old `--location` help supplied the example `bhs5`.
When Codex used it the flavor lookup stopped before machine creation with this answer.
The project identifier is redacted.

```text
# package/mvm/cli, OVHcloud flavor request
mvm: OVHcloud GET /v1/cloud/project/<project>/flavor?region=bhs5 answered 404:
not found: failed to get region for project: not found: region bhs5 not found
```

## Cause

An explicit list takes precedence over project discovery.
See `src/backend/ovh/regions.ts:241` to `:244` at `26f22160a6`.

```ts
// package/mvm/cli/src/backend/ovh/regions.ts
const fromOverride = parseRegions(override,);
if (fromOverride.length > 0) {
  return Promise.resolve(fromOverride,);
}
```

In `src/backend/ovh/config.ts:424` to `:430` the parser removes surrounding space and empty entries.
It preserves the capitalization the caller supplied.

```ts
// package/mvm/cli/src/backend/ovh/config.ts
return raw.split(',',)
  .map(function trimRegion(part,) {
    return part.trim();
  },)
  .filter(function keepNonEmpty(part,) {
    return part !== '';
  },);
```

## Verification and remedy

Read the project list and the command help without creating a machine.

```sh
# package/mvm/cli, run from the repository root
mise run //package/mvm/cli:run -- --backend ovh update
mise run //package/mvm/cli:run -- --backend ovh create --help
```

The project listed `BHS5`,
`DE1` and `GRA11` among its regions.
Using `BHS5` reached the flavor and image lookups and a running guest.
The source command and the built command both showed `BHS5,GRA11` in the corrected help.
Copy names exactly from the active project for either `--location` or `MVM_OVH_REGIONS`.
Leaving both unset delegates ordering and availability checks to discovery.
That can choose a different location.

Changing the flavor leaves an incorrect region in the request.
Uppercasing arbitrary names would assume a convention the parser does not require.
The defect was in this package's example and needs no provider issue.
An exact region name alone cannot guarantee quota or stock.
