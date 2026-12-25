# playwire 2.2.0 on Linux: a second copy takes the first one's bus name, and after it quits no player is listed

**Written by Claude**,
unapproved and non-final.
Nothing was reported to anybody outside.

## Symptom

Two processes make `MediaControls` with the same `PlayerConfig::bus_name`.
Both calls succeed and no error is printed.
The name `org.mpris.MediaPlayer2.<bus_name>` then belongs to the second process.
When the second one ends,
the name has no owner,
so a panel lists no player although the first still runs.

The library's own documentation says the opposite,
that `MediaControls::new` answers `Error::Unavailable` for
["the D-Bus name already claimed"](https://github.com/SFG5453/playwire/blob/7e5b8c228e0801f0463087b85f4125fda66f1451/src/lib.rs#L75-L77).

## Root cause

playwire asks for the name with `request_name`
([`src/platform/mpris.rs`](https://github.com/SFG5453/playwire/blob/7e5b8c228e0801f0463087b85f4125fda66f1451/src/platform/mpris.rs#L537-L539)):

```rust
// src/platform/mpris.rs
let name = format!("org.mpris.MediaPlayer2.{}", config.bus_name);
futures_lite_block(connection.request_name(name.as_str()))
```

zbus 6.8.0 passes its default flags for that call
([`zbus/src/connection/names/mod.rs`](https://github.com/z-galaxy/zbus/blob/addc0c7e2e42b2316718a1b17bf1d7d5a39a4e26/zbus/src/connection/names/mod.rs#L56-L64)),
and the default both allows replacement and replaces
([`zbus/src/fdo/dbus.rs`](https://github.com/z-galaxy/zbus/blob/addc0c7e2e42b2316718a1b17bf1d7d5a39a4e26/zbus/src/fdo/dbus.rs#L77-L81)):

```rust
// zbus/src/fdo/dbus.rs
impl Default for RequestNameFlags {
    fn default() -> Self {
        Self::ALLOW_REPLACEMENT | Self::REPLACE_EXISTING | Self::DO_NOT_QUEUE
    }
}
```

So the second request takes the name from the first,
which was not queued for it and never gets it back.

## Verification

Version:
playwire 2.2.0 from crates.io,
checksum in `package/media-controls/core-rust/Cargo.lock`,
published from commit `7e5b8c228e08` (the repository has no tags;
the published sources equal that commit's).

The harness starts the repository's own `examples/print_events.rs` twice on a private `dbus-daemon`
and asks the bus who owns the name after each step:

```sh
# S is a scratch folder; EXAMPLE is the built print_events program
export DBUS_SESSION_BUS_ADDRESS=unix:path=$S/b.sock
dbus-daemon --session --nofork --address="$DBUS_SESSION_BUS_ADDRESS" &
"$EXAMPLE" & "$EXAMPLE" &
dbus-send --bus="$DBUS_SESSION_BUS_ADDRESS" --print-reply --dest=org.freedesktop.DBus /org/freedesktop/DBus \
  org.freedesktop.DBus.GetNameOwner string:org.mpris.MediaPlayer2.Fauxplayer
```

Fails (unpatched),
observed 2026-12-24:

- after the first copy,
  the owner is `:1.0`;
- after the second,
  the owner is `:1.2`;
- after the second ends,
  `NameHasNoOwner`.

Works:
two copies with different `bus_name` are both listed
(test `two_copies_are_listed_under_two_names_and_one_outlives_the_other` of `package/media-controls/core-rust`).

## Verified workaround

Ask for a name no other process asks for:
`<app id>.instance<process id>_<start time in nanoseconds>`,
as `package/media-controls/core-rust/src/what_playwire_is_told.rs` does.

Tradeoffs:

- a panel lists every running copy;
- a client that looks for the exact name `org.mpris.MediaPlayer2.<app id>` does not find it;
- it guards only our own copies:
  another program asking for our exact name,
  which holds the start time,
  is not a real risk.

## What does not work

- Relying on `Error::Unavailable` for a taken name:
  it is never returned,
  as `Root cause` shows.
- The process id alone as the suffix:
  sandboxes hand out the same process ids
  (reasoned from how process namespaces number processes;
  not run).

## Upstream filing decision

Not filed:
this work's instruction is that nothing is reported outside.
Checked 2026-12-24:
`gh search issues --repo SFG5453/playwire name` found one unrelated closed issue,
`gh search prs --repo SFG5453/playwire --state open` found none,
`.out-of-scope/` has no matching entry,
and the default branch head is still `7e5b8c228e08`.

1. Upstream's fault:
   yes,
   the documented error cannot happen.
2. Fixable:
   yes,
   one call.
3. Supported use:
   the documentation names the taken-name case.
4. Contributions welcome:
   no `CONTRIBUTING` file,
   template or ban found;
   the workflows folder holds `ci.yml` alone.
5. Likely to be fixed:
   no sign against.
6. Prototype:
   done and verified,
   `DO_NOT_QUEUE` alone.
   With it the second copy answers `claiming org.mpris.MediaPlayer2.Fauxplayer: name already taken on the bus`
   and the first keeps the name after the second ends;
   the library's unit tests pass (three of three).

Filing would put the filer's account before a stranger's project,
where a report judged low-effort can be closed or its author blocked;
whether to file is the filer's decision.
No trust or blocklist file was found in the repository on 2026-12-24.
Not run:
the readiness check's public reproduction repository.

Draft,
kept for whoever files:

````markdown
Title: MPRIS: a second instance takes the first one's bus name instead of failing

`MprisBackend::start` calls `connection.request_name`
(https://github.com/SFG5453/playwire/blob/7e5b8c228e0801f0463087b85f4125fda66f1451/src/platform/mpris.rs#L537-L539).
zbus's default flags there are `ALLOW_REPLACEMENT | REPLACE_EXISTING | DO_NOT_QUEUE`, so a second process with the
same `bus_name` takes the name, and when it exits no player is on the bus. The docs of `MediaControls::new` say this
case is `Error::Unavailable`.

Reproduce: run `examples/print_events` twice and ask `GetNameOwner` for `org.mpris.MediaPlayer2.Fauxplayer`.

Suggested fix, tested locally:

```diff
-        futures_lite_block(connection.request_name(name.as_str()))
-            .map_err(|error| Error::Unavailable(format!("claiming {name}: {error}")))?;
+        futures_lite_block(connection.request_name_with_flags(
+            name.as_str(),
+            zbus::fdo::RequestNameFlags::DO_NOT_QUEUE,
+        ))
+        .map_err(|error| Error::Unavailable(format!("claiming {name}: {error}")))?;
```

Found and written with AI assistance.
````
