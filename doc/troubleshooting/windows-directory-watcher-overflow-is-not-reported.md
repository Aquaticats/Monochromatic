# Filesystem events can be silently dropped, in every ecosystem

**Referenced from:**
the `notify` pin in the workspace `Cargo.toml`.

## The problem

`ReadDirectoryChangesW` writes change records into a fixed-size buffer.
When a directory changes faster than the records are drained,
the kernel discards the whole buffer and reports `ERROR_NOTIFY_ENUM_DIR` — or,
in the common case,
simply returns success with **zero bytes written**.
Every event in that window is gone.

An unzip,
a game patcher,
or an installer copying a few hundred files overflows this trivially.

## What each ecosystem does about it

- Rust `notify` 8.2.0 (the pin here):
  - Buffer:
    16 KB,
    hardcoded
  - Overflow surfaced?:
    **No.** `handle_event` covers `ERROR_OPERATION_ABORTED` / `ACCESS_DENIED` / `SUCCESS`;
    a zero-byte success parses an empty buffer and returns nothing.
- Rust `notify` main branch:
  - Buffer:
    16 KB
  - Overflow surfaced?:
    Yes — [PR #964](https://github.com/notify-rs/notify/pull/964) maps it to `EventKind::Other` with `Flag::Rescan`.
    Merged 2026‑07‑30,
    **unreleased**.
- Node `fs.watch`:
  - Buffer:
    4 KB,
    hardcoded in libuv,
    not configurable
  - Overflow surfaced?:
    **No.** libuv calls the callback with status 0 and a NULL filename;
    Node emits an ordinary `'change'` event with `filename === null` and no error.
- `chokidar`:
  - Buffer:
    one `fs.watch` per directory
  - Overflow surfaced?:
    No. Narrower scope per handle,
    but each handle consumes Non-Paged Pool;
    a deep tree can exhaust it.
- `@parcel/watcher`:
  - Buffer:
    larger,
    resizable
  - Overflow surfaced?:
    Not converted to an explicit rescan signal either.

So:
**no released library in either ecosystem tells you when it lost events.**

## Why this is fine here

wfwc treats events as a *latency optimisation only*.
The invariant — "a rule exists if and only if a claimed executable exists" — is guaranteed by the
periodic full reconcile in `runtime.rs`,
not by events.

That sweep is needed regardless of overflow,
because it also covers:

* the service being stopped while files changed;
* a watch root that was offline (removable or network) and came back;
* a watch root that did not exist when the watch was created;
* a rule hand-edited in `wf.msc`.

Since a correct implementation needs the sweep anyway,
the missing overflow signal costs latency,
not correctness:
recovery takes until the next sweep rather
than seconds.

## Measured

Writing 250 `.exe` files at once into a watched tree,
on this machine:

```text
2026-08-03T09:36:32Z  INFO swept 252 executable(s) in 1.327975s; 250 added, 0 removed
2026-08-03T09:36:33Z  INFO swept 252 executable(s) in 68.3543ms; no changes
```

The 2-second debounce in `watcher.rs` coalesced the burst into a single sweep,
which converged fully.
Whether the buffer overflowed is not observable from here — and that is precisely the point:
it does not need to be.

## When to revisit

When `notify` 9.x ships with PR #964,
match on `Flag::Rescan` and trigger an immediate sweep.
That shortens post-overflow recovery from one sweep interval
(five minutes) to seconds.
It does **not** remove the need for the periodic sweep,
for the reasons in "Why this is fine here".

Do not pin a git revision to get this early.
The gain is a latency improvement on a path that is already correct,
and the cost is depending on an unreleased commit in a tool that edits the firewall.

## Related: what the watcher deliberately does not do

`watcher.rs` discards the event payload entirely and sends a contentless `Wake::FilesChanged`.
The reconciler recomputes desired state from scratch,
so *which* path changed is not needed — and trusting the event's detail would
reintroduce exactly the dropped-event problem this document describes.
