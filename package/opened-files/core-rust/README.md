# monochromatic-opened-files

Hands the files named by a second start of a desktop program to the program that already runs,
over the session bus,
and carries later opens into the running program.
On a system without that bus the crate compiles and answers that there is no bus.

## Use

```rust package/opened-files/core-rust/README.md
use std::path::PathBuf;
use std::time::Duration;
use monochromatic_opened_files::{Started, hand_over_or_serve};

let started = hand_over_or_serve(
    "dev.monochromatic.musicplayer",
    &[PathBuf::from("/home/x/Music/a.flac")],
    Duration::from_secs(3),
);
match started {
    Started::HandedOver => {
        // The running program took the files; this start ends without opening a window.
    }
    Started::Holding(holder) => {
        // This start took the name and goes on as the program.
        holder.deliver_to(|opened| {
            let _paths = opened.paths;
            let _token = opened.activation_token;
        });
        // As the first step of quitting:
        holder.release_name();
    }
    Started::Alone => {
        // No bus, no running owner, no files to send, or the owner refused or did not answer.
        // This start goes on as its own program and serves nobody.
    }
}
```

## On Linux

The talk is the freedesktop `org.freedesktop.Application` interface on the session bus.

- The well-known name is the application id the caller passes,
  such as a desktop entry's name without `.desktop`.
- The object path is derived from that id:
  a leading slash,
  each dot becomes a slash,
  each dash an underscore.
- A start connects to the session bus,
  registers the served object at that path,
  and asks for the name without queueing.
- The start that gets the name is the holder.
  It returns `Started::Holding` and goes on as the program.
- A start that finds the name taken and named files sends `Open` with the files as `file:` addresses,
  in the order named,
  and returns `Started::HandedOver`.
  It does not become a program.
- A start that finds the name taken and named no files returns `Started::Alone`
  and goes on as its own program.
- A start whose `Open` is refused,
  or is not answered within the bound,
  returns `Started::Alone` and goes on as its own program.
- A start that finds no session bus returns `Started::Alone` at once.

`Open` answers at once and the received files go to a queue.
A `Holder` hands them to the program through `deliver_to`,
which calls the callback for every file batch that already arrived,
in arrival order,
and for every later one.
The held name's connection is driven by zbus's own runtime helper thread,
so it answers also while the program's thread does other work.

## What the program receives

`Opened` has two fields:

- `paths`:
  the paths the `file:` addresses named,
  with percent escapes decoded back into the path's bytes,
  also bytes that are not UTF-8.
  Both `file:///…` and `file:/…` are accepted,
  as are literal spaces and quotes in an address.
  An address of another scheme is logged and left out.
- `activation_token`:
  the value of `activation-token` in the call's `platform_data`,
  or of `desktop-startup-id` when that key is absent.
  The start fills these from `XDG_ACTIVATION_TOKEN` and `DESKTOP_STARTUP_ID` in its environment.
  The crate hands the token over and does nothing with it.

## Time bound

Every bus step is one bounded wait:
the connect,
claiming the name,
sending `Open`,
and giving the name up.
`STEP_BOUND` is three seconds,
the bound the player's notification crate already uses for its bus steps.
A caller passes its own bound to `hand_over_or_serve`.

## Other systems

On macOS and Windows the crate has no bus and no dependencies beyond `tracing`.
`hand_over_or_serve` returns `Started::Alone` without looking at its arguments,
and `Holder`'s methods do nothing.
