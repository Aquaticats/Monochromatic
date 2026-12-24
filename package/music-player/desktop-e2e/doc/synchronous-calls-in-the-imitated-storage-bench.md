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

Paths are in `src/imitated-storage`.

### Commands and writes while the sound is recorded

`runHoldingEventLoop` in `shell.ts` (`execFileSync`),
the `writeFileSync` and `readFileSync` of `changeFiles` in `probe-while-measuring.ts`,
and the `writeFileSync` of `dropPageCache` in `mounted.ts`.

`recording.ts` dates each block of the recording with `Date.now()` in the recorder's `data` handler,
which runs when the event loop gets to it.
While one of these calls holds the loop the blocks wait and are dated after it;
awaited,
they would be read during it and dated earlier.
The times in `gaps`,
`recordingWhileMeasuring` and `clickToSound…` come from those dates.
The calls are `pw-link`,
the change of the music files,
`tc` when the network storage stops answering,
and the emptying of the page cache,
which the second start gets while its recording runs and just before its click.

### Reading the app's log

The `readFileSync` of `log` in `app-session.ts`.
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

### Counts read right after a start

The `readFileSync` of the trace in `countsOf` and of the loopback's counter in `loopbackBytes`,
both in `guest-steps.ts`.

The loopback's counter keeps running after the app has quit,
as `rclone` may still write back.
`fetchedBytesFirstStart` is read right after the trace of the first start;
awaiting either read would move the moment the counter is taken.
