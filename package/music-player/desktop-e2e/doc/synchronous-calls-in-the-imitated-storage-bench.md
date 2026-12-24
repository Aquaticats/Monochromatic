# Synchronous calls kept in the imitated storage bench

The rule `no-restricted-syntax/no-sync` is kept off single lines of `src/imitated-storage`
where an asynchronous call would move a moment the bench takes or changes.

## Why configuration cannot say this

The rule (`package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`) reports every call of a Node synchronous
API,
and its `meta` declares no option and no allow-list.
The shared Oxlint configuration (`package/config/oxlint/src/overrides.ts`) can only turn the rule off for whole files,
which would also let through every other synchronous call of those files.

## Kept calls

### Commands and writes while the sound is recorded

`runHoldingEventLoop` in `shell.ts` (`execFileSync`),
and the `writeFileSync` and `readFileSync` of `changeFiles` in `guest-main.ts`.

`app-session.ts` dates each block of the recording with `Date.now()` in the recorder's `data` handler,
which runs when the event loop gets to it.
While one of these calls holds the loop the blocks wait and are dated after it;
awaited,
they would be read during it and dated earlier.
The times in `gaps`,
`recordingWhileMeasuring` and `clickToSound…` come from those dates.
The calls are `pw-link`,
the change of the music files,
and `tc` when the network storage stops answering.

### Reading the app's log

`log` in `app-session.ts`.
A wait for a log line takes `Date.now()` right after the read that found the line.
An awaited read of a growing log is done in pieces,
with other events of the loop handled between them,
so the wait would end later by an amount that depends on what else arrived.
`listMs`,
the key times and `measuring ended` come from these waits.

### The block server's model and counts

The `readFileSync` of the model and the `writeFileSync` of the counts in `block-server.ts`.

The model is read in the `SIGHUP` handler:
read while holding the loop,
no request is served between the signal and the switch to the imitated disk.
The counts are read by another process (`guest-main.ts`) at any moment;
written while holding the loop,
no request is served while the file stands cut short and not yet written.
