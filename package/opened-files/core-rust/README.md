# monochromatic-opened-files

Sends every later start of a desktop program to the program that already runs,
over the session bus on Linux,
and carries later opens and requests to come forward into the running program.
On macOS it adds the delegate method that receives Finder's open URLs in the running program.
On a system without that bus or AppKit the crate compiles and answers that there is no bus.

## Use

```rust package/opened-files/core-rust/README.md
use std::path::PathBuf;
use std::time::Duration;
use monochromatic_opened_files::{Started, hand_over_or_serve};

let started = hand_over_or_serve(
    "dev.monochromatic.musicplayer",
    &[PathBuf::from("/home/x/Music/a.flac")],
    false,
    Duration::from_secs(3),
);
match started {
    Started::HandedOver => {
        // The running program took the files or the request to come forward;
        // this start ends without opening a window.
    }
    Started::Holding(holder) => {
        // This start took the name and goes on as the program.
        holder.deliver_to(|opened| {
            let _paths = opened.paths;
            let _token = opened.activation_token;
            let _play_at_once = opened.start_playing;
        });
        // As the first step of quitting:
        holder.release_name();
    }
    Started::Alone => {
        // No bus, or the owner refused or did not answer in time.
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
- A start that finds the name taken and named files or a folder sends `Open` with the files as `file:` addresses,
  in the order named,
  and returns `Started::HandedOver`.
  It does not become a program.
- A start that finds the name taken and named no files sends `Activate` with its platform data,
  and returns `Started::HandedOver`.
  It does not become a program;
  the running program receives an `Opened` with an empty `paths` list and brings its window forward with the token,
  or asks for attention when there is none.
- A start whose `Open` or `Activate` is refused,
  or is not answered within the bound,
  returns `Started::Alone` and goes on as its own program.
- A start that finds no session bus returns `Started::Alone` at once.

`Open` answers at once and the received files go to a queue.
A `Holder` hands them to the program through `deliver_to`,
which calls the callback for every file batch that already arrived,
in arrival order,
and for every later one.
The callback runs during the call,
so it hands the songs on and returns at once.
The held name's connection is driven by zbus's own runtime helper thread,
so it answers also while the program's thread does other work.

## What the program receives

`Opened` has three fields:

- `paths`:
  the paths the `file:` addresses named,
  with percent escapes decoded back into the path's bytes,
  also bytes that are not UTF-8.
  Both `file:///…` and `file:/…` are accepted,
  as are literal spaces and quotes in an address.
  An address of another scheme is logged and left out.
  An `Activate` call gives an empty list.
- `activation_token`:
  the value of `activation-token` in the call's `platform_data`,
  or of `desktop-startup-id` when that key is absent.
  The start fills these from `XDG_ACTIVATION_TOKEN` and `DESKTOP_STARTUP_ID` in its environment.
  The crate hands the token over and does nothing with it.
- `start_playing`:
  whether the start named `--start-playing`.
  The start sends it as the boolean `start-playing` key of `platform_data`,
  and the running program receives it on an `Open` call;
  an `Activate` call always carries false.

## Time bound

Every bus step is one bounded wait:
the connect,
claiming the name,
sending `Open`,
and giving the name up.
`STEP_BOUND` is three seconds,
the bound the player's notification crate already uses for its bus steps.
A caller passes its own bound to `hand_over_or_serve`.

## Speed tests

`src/linux/hand_over_speed_tests.rs` times one `Open` call of the most songs one message carries
against a quarter as many,
by turns on a private bus,
and `src/linux/uris_speed_tests.rs` times the `file:` address reader on long and many escaped addresses.
Each uses the repository's growth or turn-taking helper and fails when the time grows faster than the input.
Measured on a rented Google Cloud machine with 4 processors:
over ten green runs the hand-over's ratio of 100,000 songs against 25,000 was 3.98 to 4.21
(bound 6.5),
and the control against itself was 1.002 to 1.090 (bound 1.5);
the address reader's growth ratios were 3.72 to 4.48 for a list of addresses
and 3.76 to 4.29 for one all-escaped name,
against the helper's bound of 8.

## On macOS

macOS does not start a second program for a song opened in Finder.
AppKit sends `application:openURLs:` to the running application's delegate.
The delegate is winit's own class `WinitApplicationDelegate`,
which in winit 0.30.13 has no such method.

- `install_macos_open_handler` (Written by Claude) adds `application:openURLs:` to that class
  with `class_addMethod`,
  and sets the same delegate again.
  The player calls it after Slint has made its event loop and before it runs,
  so the method receives opens before and after the window stands.
- The method reads each file URL's bytes with `NSURL::fileSystemRepresentation`,
  so spaces,
  letters outside ASCII and names that are not UTF-8 keep their path bytes.
  A URL that is not a file URL is logged and left out.
  No activation token goes with this path,
  so `activation_token` is `None`.
- The paths go into the same `DeliveryState` as on Linux.
  An open that arrives before the program registers its callback waits there,
  and `Holder::deliver_to` hands the queued paths and every later one over in arrival order.
- `hand_over_or_serve` on macOS returns `Started::Holding` with a `Holder` around that state.
  It ignores its `app_id`,
  `paths` and `bound` arguments because macOS has no name to take or hand over.
  `release_name` does nothing.
- When the class `WinitApplicationDelegate` or the application's delegate is not there under that
  name (for example after a winit upgrade),
  `install_macos_open_handler` logs one warning line and returns without changing anything.
  The player still starts as before;
  it never panics for it.
- A headless test builds a class of its own and a delegate instance,
  adds the method,
  sends `application:openURLs:` with spaces,
  non-ASCII labels and a folder,
  and checks the paths and their order after the callback is registered.
  Another test checks that a missing class or delegate reports failure without a panic.

Shown on a GitHub `macos-15` runner (2026-12-25,
Written by Claude):
Launch Services sent `open -a` opens while the player was closed and while it ran,
with one song,
three songs at once,
a folder,
one song from each of two folders,
a name with spaces,
an umlaut and CJK letters,
and `open <song>` without `-a` as the default WAV handler;
the added method logged every path and the player took each open.
Not shown on the Mac:
Finder itself with a signed and notarized bundle,
a drop on the Dock icon,
and the system's privacy question for a song in Downloads,
Desktop or Documents;
the steps are in the plan's list under "macOS".

## Other systems

On Windows and every other system without Linux's bus or macOS's AppKit
the crate has no bus and no dependencies beyond `tracing`.
`hand_over_or_serve` returns `Started::Alone` without looking at its arguments,
`install_macos_open_handler` does nothing,
and `Holder`'s methods do nothing.
