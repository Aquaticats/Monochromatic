# Decision: synchronous scratch-root boundary and native PromiseLike.then

Records why `package/test-harness/core` keeps two narrow lint suppressions,
one in `src/scratch-root.ts` and one in `src/descriptor.ts`.

## Context

`scratchRoot()` returns a directory path synchronously.
Callers pass it straight into synchronous APIs such as `mkdtempSync` and path
joins,
and its contract creates the directory and resolves symbolic links
before returning.
An asynchronous `fs/promises` implementation would change the signature to
`Promise<string>` and break every synchronous caller,
which is a behaviour
change the repository does not allow here.

`TestDescriptor.then` implements the PromiseLike contract.
The contract takes `onfulfilled` and `onrejected` in one call so a throw from
`onfulfilled` is not routed to `onrejected`.
A `.then(onfulfilled).catch(onrejected)` chain changes that observable
behaviour by catching errors thrown inside `onfulfilled`.

`usingTempDirectorySync()` creates and removes a disposable directory for
callers whose store API is synchronous,
such as the `conf` fork adapters.
Its callers construct their store immediately after the directory exists and
remove it when a synchronous `using` scope ends,
so an asynchronous helper
would change their contract.

## Why configuration cannot express this

`package/config/oxlint/src/rule/restriction.ts` sets
`'no-restricted-syntax/no-sync': 'error'`.
Its implementation (`package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`)
has no schema or allow-list option,
so a per-call exemption cannot be
configured.
The `promise/prefer-catch` rule reports every two-handler `.then` call and has
no option exempting a PromiseLike boundary.
A package-wide override would silence the rules for unrelated calls and weaken
them without approval (`AGENTS.md` rule `LN7`).

## Decision

Keep the synchronous `scratchRoot` contract,
the synchronous temporary
directory helper,
and the native PromiseLike handler pair.
The sync calls in `src/scratch-root.ts` and the `.then(onfulfilled, onrejected)`
call in `src/descriptor.ts` carry one-line `oxlint-disable` comments citing
this document and the exact contract each preserves.
No other file in the package suppresses these rules.
