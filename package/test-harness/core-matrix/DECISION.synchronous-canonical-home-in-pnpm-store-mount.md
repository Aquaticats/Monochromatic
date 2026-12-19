# Decision: synchronous canonical home in `pnpm-store-mount`

Records why `package/test-harness/core-matrix/src/pnpm-store-mount.ts` keeps one
narrow lint suppression for `node:fs`'s synchronous `realpathSync`.

## Context

`pnpmStoreMountArguments()` returns the `podman run` volume options synchronously.
Callers pass its result directly into container argument lists in task bodies and the
matrix runner.

The repository's `storeDir` is spelled `${HOME}/.local/share/pnpm/store`.
On a host whose home directory is reached through a symbolic link, `pnpm-shadow`
supplies pnpm the canonical spelling of `HOME`, so fresh installs write links that
name the physical path. The container mounts must include that physical spelling as
well as the logical one, otherwise those links dangle inside the container.

Reading the home directory's physical spelling needs a filesystem call.
Changing this helper to an asynchronous `fs/promises` implementation would change
its return type to `Promise<readonly string[]>` and break every caller.

## Why configuration cannot express this

`package/config/oxlint/src/rule/restriction.ts` sets
`'no-restricted-syntax/no-sync': 'error'`.
Its implementation (`package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`)
has no schema or allow-list option.
A package-wide override would silence the rule for unrelated calls in this package
and weaken it without approval (`AGENTS.md` rule `LN7`).

## Decision

Keep the synchronous contract of `pnpmStoreMountArguments()`.
`canonicalHome()` in `src/pnpm-store-mount.ts` calls `realpathSync` with a
one-line `oxlint-disable-next-line` comment citing this document and the contract
it preserves, and falls back to the supplied spelling when the directory cannot be
resolved. No other file in this package suppresses this rule.
