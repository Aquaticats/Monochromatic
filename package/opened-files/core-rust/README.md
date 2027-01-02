# monochromatic-opened-files

Sends every later start of a desktop program to the program that already runs,
over the session bus on Linux,
through a per-person named pipe on Windows,
and carries later opens and requests to come forward into the running program.
On macOS it adds the delegate method that receives Finder's open URLs in the running program.
On a system without those the crate compiles and answers that there is no bus.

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

`Open` and `Activate` answer at once:
what the call named goes into an unbounded queue,
and the bus connection's helper thread goes back to the next call without waiting for the program.
A `Holder` hands the opens to the program through `deliver_to`,
which starts a thread of its own that calls the callback for every batch that already arrived,
in arrival order,
and for every later one.
A slow or stuck callback therefore holds only that delivery thread:
later starts still get their answer within their bound,
and their files wait in the queue.
If the system gives no thread for the delivery thread,
`deliver_to` hands the opens already waiting over on its caller's thread,
and later opens stay queued.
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
  and the running program receives it on both `Open` and `Activate` calls;
  a start with `--start-playing` and no songs asks the running player to go on playing its paused deck.

## Time bound

Every bus step is one bounded wait:
the connect,
claiming the name,
sending `Open`,
and giving the name up.
`STEP_BOUND` is three seconds,
the bound the player's notification crate already uses for its bus steps.
A caller passes its own bound to `hand_over_or_serve`.
A start whose connection cannot get a thread for its helper
returns `Started::Alone` within the bound instead of panicking.
A delivery thread the system refuses is logged,
and `deliver_to` hands the opens already waiting over on its caller's thread.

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

- `install_macos_open_handler` (Written by Claude) adds `application:openURLs:` to that class with `class_addMethod`,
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
Launch Services sent `open -a` opens while the player was closed and while it ran
and the default WAV handler's opens to the added method;
[the music player's macOS trial](../../music-player/design/plan-songs-opened-from-a-file-manager.md#macos)
lists the cases and pictures.
Not shown on the Mac:
Finder itself with a signed and notarized bundle,
a drop on the Dock icon,
and the system's privacy question for a song in Downloads,
Desktop or Documents;
the steps are in the plan's list under "macOS".

## On Windows

A start serves one local named pipe named for the application,
the Windows session number and the current user's SID,
with an SDDL permission list that allows only that person.
The first start creates the pipe and becomes the holder (D171).
The holder keeps one waiting pipe instance and creates the next waiting instance
before it hands a connected instance to a worker thread of its own (Written by Claude).
A later start that says nothing or stops in the middle is closed after the crate's bound
and holds no later start up (Written by Claude).
A refused worker thread answers that later start with the zero busy byte at once,
and a refused waiting instance is tried again so the next later start is taken (Written by Claude).
A later start connects within the crate's bound,
gives the running player's process,
and no other,
the right to come forward
(`GetNamedPipeServerProcessId` then `AllowSetForegroundWindow`),
sends its paths as exact UTF-16 code units and whether it named `--start-playing`,
or sends none,
reads the one-byte answer within the same bound and ends with `Started::HandedOver`.
A later start without songs is handed over too and delivers an empty open,
which the running player uses to bring its window forward (D175).
A start whose owner hangs,
refuses or disappears before answering returns `Started::Alone`
and goes on as its own program.
Paths keep their exact UTF-16 code units,
so long paths and lone surrogates arrive unchanged.

The owner gathers the paths that arrive in one burst:
the first start's own paths and the later starts' requests wait for a quiet time of 100 ms after the last new request,
capped at 2 s from the first (Written by Claude).
The gathered paths then go to the program as one `Opened`,
sorted by case-folded UTF-16 path order;
its `start_playing` is true when any request in the burst named `--start-playing`
(Written by Claude).
Explorer starting one process for each selected song therefore yields one list,
not one visit after another,
up to twenty songs.

A `DropTarget` verb instead hands every chosen file to one `IDropTarget::Drop` call through the COM drop target class.
Microsoft's [How to Employ the Verb Selection Model](https://learn.microsoft.com/en-us/windows/win32/shell/how-to-employ-the-verb-selection-model)
gives a COM verb with `Document` a 15-item limit and with `Player` no limit,
and recommends setting `MultiSelectModel` on every verb;
the Windows setup writes `MultiSelectModel=Player` under the open verb.
The burst splits when more than 100 ms lie between two of Explorer's starts
(a slow machine can do that):
the second part then replaces the first list.
The next piece of work registers a drop target so Explorer hands all selected files over at once.
`Holder::release_name` signals the pipe thread's stop event and joins it,
so the pipe name is gone as the first step of quitting.

## Other systems

On every other system without Linux's bus,
macOS's AppKit or Windows's named pipe the crate has no bus and no dependencies beyond `tracing`.
`hand_over_or_serve` returns `Started::Alone` without looking at its arguments,
`install_macos_open_handler` does nothing,
and `Holder`'s methods do nothing.
