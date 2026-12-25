# playwire 2.2.0 on macOS: a playback position that is negative, not a number or too large ends the program

**Written by Claude**,
unapproved and non-final.
Nothing was reported to anybody outside.

## Symptom

The system's "change playback position" command arrives with a number that is no position,
and the whole program ends with `SIGABRT`:

```text
thread 'main' panicked at .../library/core/src/time.rs:962:23:
fatal runtime error: failed to initiate panic, error 3, aborting
```

Whether macOS or any remote ever sends such a number was not observed.
It was handed to the command from inside the process.

## Root cause

The handler playwire registers converts the number with the conversion that panics
([`src/platform/macos.rs`](https://github.com/SFG5453/playwire/blob/7e5b8c228e0801f0463087b85f4125fda66f1451/src/platform/macos.rs#L138-L148)):

```rust
// src/platform/macos.rs
let seconds = unsafe {
    let event = event.as_ref();
    let event: &objc2_media_player::MPChangePlaybackPositionCommandEvent =
        &*(event as *const MPRemoteCommandEvent as *const _);
    event.positionTime()
};
position_emit(Event::SeekTo(Duration::from_secs_f64(seconds)));
```

`Duration::from_secs_f64` panics on a negative,
non-finite or too large number.
The handler is a block the MediaPlayer framework calls,
and the panic does not unwind out of it
("failed to initiate panic"),
so no `catch_unwind` of the program's can stop it.

The Linux side refuses a negative position before the same conversion
([`src/platform/mpris.rs`](https://github.com/SFG5453/playwire/blob/7e5b8c228e0801f0463087b85f4125fda66f1451/src/platform/mpris.rs#L240-L249)),
and the Windows side's own conversion takes such numbers as zero
(its test `duration_from_secs_handles_edge_cases`).

## Verification

Version:
playwire 2.2.0 from crates.io,
checksum in `package/media-controls/core-rust/Cargo.lock`,
on macOS 27.2.1 (Apple Silicon),
2026-12-24.

The harness is a program whose `main` makes `MediaControls`
and then calls the position command with two private selectors
(`newCommandEventWithPositionTime:`,
`invokeCommandWithEvent:completion:`):

```rust
// src/main.rs of a harness depending on playwire 2.2.0, block2, objc2 and objc2-media-player
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_media_player::MPRemoteCommandCenter;

fn main() {
    let _controls = playwire::MediaControls::new(playwire::PlayerConfig::default(), |event| println!("{event:?}")).unwrap();
    let command = unsafe { MPRemoteCommandCenter::sharedCommandCenter().changePlaybackPositionCommand() };
    let done = block2::RcBlock::new(|| {});
    for seconds in [5.0_f64, -1.0] {
        let event: Retained<AnyObject> = unsafe { msg_send![&*command, newCommandEventWithPositionTime: seconds] };
        let () = unsafe { msg_send![&*command, invokeCommandWithEvent: &*event, completion: &*done] };
    }
    println!("still running");
}
```

- Works:
  `5.0` prints `SeekTo(5s)`.
- Fails:
  `-1.0` panics with "cannot convert float seconds to Duration:
  value is negative",
  and `still running` is not printed.

In the desktop player,
whose handler the framework's own block calls,
`-1`,
not-a-number,
`1e300` and infinity each ended the process with status 134.

## Verified workaround

`package/media-controls/core-rust` removes every target of the position command after playwire registered its own,
and adds one that refuses such a number
(`src/the_position_command_of_the_mac.rs`).
With it the same four numbers leave the player running,
and a warning is logged.

Tradeoffs:

- the removal takes away every answer of that one command in the process,
  also one another library of the same program added before;
- it relies on playwire registering on the main queue before this registration,
  which holds while both are queued from the same thread in that order;
- it depends on playwire's answer being registered only when the controls are made.

## What does not work

- Catching the panic:
  it cannot unwind out of the framework's block.
- Filtering in the program's own event handler:
  the panic comes before the handler is called.

## Upstream filing decision

Not filed:
the work that found it was not asked to report outside,
and filing is the poster's decision.
A report puts the poster's account before a stranger's project,
where one judged low-effort can be closed or its author blocked.

No file of `.out-of-scope/` covers playwire.
Searched 2026-12-24 with `gh search issues --repo SFG5453/playwire position` and `... panic`,
and `gh search prs --repo SFG5453/playwire --state open`:
one closed issue about artwork,
nothing about this.
The default branch's head was `7e5b8c228e08`.

1. Upstream's fault:
   yes,
   a library's handler ends its host.
2. Fixable:
   yes.
3. Supported use:
   seeking is what the handler is for.
4. Contributions welcome:
   the repository root and `.github/workflows` (`ci.yml`) show no contribution policy and no ban.
5. Likely to be fixed:
   nothing against it;
   its other two systems already guard.
6. Prototype:
   done in a disposable copy of the published source;
   with it the harness prints `SeekTo(5s)` and then `still running`.

```diff
-        position_emit(Event::SeekTo(Duration::from_secs_f64(seconds)));
+        let Ok(position) = Duration::try_from_secs_f64(seconds) else {
+            return MPRemoteCommandHandlerStatus::CommandFailed;
+        };
+        position_emit(Event::SeekTo(position));
```

Not run:
the readiness check (a public reproduction repository,
a trust-list search,
a second release line).
No recommendation is made until those are done.

Draft,
do not file as-is:

~~~markdown
Title: macOS: a negative or non-finite playback position aborts the host process

The position handler calls `Duration::from_secs_f64(event.positionTime())`
(https://github.com/SFG5453/playwire/blob/7e5b8c228e0801f0463087b85f4125fda66f1451/src/platform/macos.rs#L138-L148), which panics on a negative, NaN, infinite or huge value.
Inside the framework's block the panic cannot unwind, so the process aborts.

Suggested fix, tried locally: use `Duration::try_from_secs_f64` and answer `CommandFailed` on error.

Found and written with AI assistance.
~~~
