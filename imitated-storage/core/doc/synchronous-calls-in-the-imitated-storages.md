# Synchronous calls kept in the imitated storages

The rule `no-restricted-syntax/no-sync` is kept off single lines of `src`
where an asynchronous call would move a moment a test takes or changes.

## Why configuration cannot say this

The rule (`package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`) reports every call of a Node synchronous
API,
and its `meta` declares no option and no allow-list.
The shared Oxlint configuration (`package/config/oxlint/src/overrides.ts`) can only turn the rule off for whole files,
which would also let through every other synchronous call of those files.

## Kept calls

Paths are in `src`.

### Commands and writes while a caller measures

`runHoldingEventLoop` in `shell.ts` (`execFileSync`) and the `writeFileSync` of `dropPageCache` in `mounted.ts`.

A caller that records sound dates each block of the recording with `Date.now()` when the event loop gets to it,
as the desktop music player's bench does
(`package/music-player/desktop-e2e/src/imitated-storage/recording.ts`).
While one of these calls holds the loop the blocks wait and are dated after it;
awaited,
they would be read during it and dated earlier.
The calls are `tc` when a network storage stops answering,
and the emptying of the page cache,
which a test does just before a measured click.

### The block server's model and counts

The `readFileSync` of the model and the `writeFileSync` and `renameSync` of the counts in `block-server.ts`.

The model is read in the `SIGHUP` handler:
read while holding the loop,
no request is served between the signal and the switch to the imitated disk.
The counts are read by another process at any moment,
so they are written under another name and then renamed:
a reader finds the last whole file and never half of one.
Both calls hold the loop,
so no request is served between them.
