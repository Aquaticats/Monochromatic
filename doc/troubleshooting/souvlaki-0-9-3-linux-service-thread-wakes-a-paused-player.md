# souvlaki 0.9.3 on Linux: its service thread polls, so a paused player keeps waking

**Written by Claude**,
unapproved and non-final.
Nothing was reported to anybody outside.
The repository does not use souvlaki;
this is why.

## Symptom

A program that attached souvlaki's `MediaControls` and then paused still wakes.
Voluntary context switches of all its threads in ten paused seconds,
measured 2026-12-24:

- feature `use_zbus`:
  about a thousand (1002 in this run);
- default feature `use_dbus`: 20.

No error is printed;
it costs power for nothing.

## Root cause

The `zbus` backend's service loop asks its channel with a ten millisecond limit and starts over
([`src/platform/mpris/zbus.rs`](https://github.com/Sinono3/souvlaki/blob/ba2b21e3188d6471cf6d70a37e5316d660c3e382/src/platform/mpris/zbus.rs#L415-L419)):

```rust
// src/platform/mpris/zbus.rs
loop {
    if let Ok(event) = event_channel.recv_timeout(Duration::from_millis(10)) {
```

The `dbus` backend does the same
([`dbus/controls.rs`](https://github.com/Sinono3/souvlaki/blob/ba2b21e3188d6471cf6d70a37e5316d660c3e382/src/platform/mpris/dbus/controls.rs#L231-L232))
and then blocks on the bus for up to a second
([the same file](https://github.com/Sinono3/souvlaki/blob/ba2b21e3188d6471cf6d70a37e5316d660c3e382/src/platform/mpris/dbus/controls.rs#L275)),
so it wakes about twice a second:

```rust
// src/platform/mpris/dbus/controls.rs
conn.process(Duration::from_millis(1000))?;
```

## Verification

Version:
souvlaki 0.9.3 from crates.io,
published from commit `ba2b21e3188d`,
which is also the head of `master` on 2026-12-24.

Harness:
a program that attaches,
sets metadata and a paused playback state,
then sleeps,
run on a private `dbus-daemon`.
After six seconds the sum of `voluntary_ctxt_switches` over `/proc/<pid>/task/*/status` is read,
and again ten seconds later.

```rust
// src/main.rs of the probe
use souvlaki::*;
use std::time::Duration;
fn main() {
    let mut controls = MediaControls::new(PlatformConfig { dbus_name: "souv", display_name: "souv", hwnd: None }).unwrap();
    controls.attach(|event| println!("{event:?}")).unwrap();
    controls.set_playback(MediaPlayback::Paused { progress: None }).unwrap();
    std::thread::sleep(Duration::from_secs(25));
}
```

Wakes while paused:
both features,
with the counts under `Symptom`.
Does not wake:
the same measurement of `package/media-controls/core-rust` with playwire 2.2.0
(test `a_paused_players_threads_do_not_wake`,
no switch in three seconds).

## Verified workaround

Use a library that blocks:
this repository uses playwire 2.2.0.
Tradeoffs:
playwire is young,
and takes a name from a running copy unless each copy asks for its own,
see [the bus name page](playwire-2-2-0-a-second-copy-takes-the-first-ones-bus-name.md).

For a souvlaki user with `use_zbus`,
a one-line change was tried:
`recv()` in place of `recv_timeout`,
which took the count from 1002 to 20.

```diff
-        if let Ok(event) = event_channel.recv_timeout(Duration::from_millis(10)) {
+        if let Ok(event) = event_channel.recv() {
```

Tradeoff:
if every sender were dropped without the `Kill` event,
`recv` would answer an error at once
and the loop would spin;
the released code would merely keep polling.

## What does not work

- The default `dbus` feature as a way out:
  it wakes less,
  still twice a second,
  and needs the C library `libdbus`.
- Pausing the player:
  the loop does not depend on the playback state.

## Upstream filing decision

Not filed:
this work's instruction is that nothing is reported outside.
Checked 2026-12-24:
`gh search issues --repo Sinono3/souvlaki` for "polling CPU",
"wakeups",
"recv_timeout",
"CPU" and "sleep loop",
pull requests included,
found no report of the waking.
Open pull requests [89](https://github.com/Sinono3/souvlaki/pull/89)
and [90](https://github.com/Sinono3/souvlaki/pull/90) work on the `dbus` loop,
for late updates,
not for the waking,
and say the `zbus` backend is untouched.
`.out-of-scope/` has no matching entry.

1. Upstream's fault:
   yes.
2. Fixable:
   yes for `zbus`;
   the `dbus` backend would need one wait on both the channel and the bus.
3. Supported use:
   a media controls library for players,
   which pause.
4. Contributions welcome:
   no `CONTRIBUTING` file and no ban found in the repository's files.
5. Likely to be fixed:
   unknown;
   open pull requests wait.
6. Prototype:
   `zbus` only,
   the diff under `Verified workaround`;
   the `dbus` backend has none.

With constraint 6 met for one backend only,
a report is not ready,
and no recommendation is made.
Filing puts the filer's account before a stranger's project,
where a report judged low-effort can be closed
or its author blocked;
whether to file is the filer's decision.
No trust or blocklist file was found on 2026-12-24.

Draft,
not to be filed as is:

```markdown
Title: Linux: the service thread wakes every 10 ms (use_zbus) while nothing changes

`run_service` calls `recv_timeout(Duration::from_millis(10))` in a loop
(https://github.com/Sinono3/souvlaki/blob/ba2b21e3188d6471cf6d70a37e5316d660c3e382/src/platform/mpris/zbus.rs#L415-L419).
A paused program made about 1000 voluntary context switches in ten seconds; with `recv()` it made 20.
Found and written with AI assistance.
```
