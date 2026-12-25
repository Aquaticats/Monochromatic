# monochromatic-media-controls

What a desktop app plays,
shown in the system's media controls,
and the media keys and buttons that come back:
MPRIS on Linux,
the System Media Transport Controls on Windows,
Now Playing on macOS,
through [`playwire`](https://github.com/SFG5453/playwire).
All talking to the system happens on a thread of the crate's own,
so no caller waits.
It has no timer:
a paused app publishes nothing and nothing wakes.

**Written by Claude**,
unapproved and non-final.
Linux was tested on a private `dbus-daemon`.
Windows was tested on a Windows 11 laptop,
read and pressed from a second process.
On macOS 27.2.1 (Apple Silicon) the tests pass,
and the desktop player's commands and Now Playing entry were read from inside its process
([how](../../music-player/desktop-app/README.md#call-the-macs-commands-without-pressing-a-key)).
With the desktop player,
Windows' panel and lock screen were looked at in a Windows Server 2025 guest
([what they show](../../../doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25.md));
no other desktop's panel was looked at.

## Use

```rust monochromatic-lint-skip-rustdoc
// in the app
use monochromatic_media_controls::{Identity, MediaControlsThread, NowPlaying, Request};

let controls = MediaControlsThread::spawn(
    Identity {
        app_name: "Music Player".to_string(),
        app_id: app_id.to_string(),
        desktop_entry: app_id.to_string(),
        windows_app_user_model_id: "Monochromatic.MusicPlayer".to_string(),
        windows_window_handle,
    },
    move |request: Request| {
        // Called on the crate's thread: hand it to the window's thread and return.
    },
);

controls.publish(Some(NowPlaying {
    track_number,
    title,
    artist_line,
    duration: Some(duration),
    position,
    playing,
}));
// Nothing chosen:
controls.publish(None);
```

- Call `publish` on every change and on every position update;
  it returns at once.
  The crate decides what reaches the system.
- Raise `track_number` each time another track is on,
  also one with the same title.
- `duration` `None` means the length is unknown:
  nothing can be sought.
- `publish(None)` takes the player out of the system's controls;
  the next `Some` brings it back.
- Dropping the handle ends the thread without waiting for it.
- On Windows,
  give the window's handle:
  make the thread at the first publication that has one,
  because without it the controls do not start.
  Windows names the panel's entry only through a Start menu shortcut
  that carries the process's AppUserModelID;
  this package writes none.
- `app_id` is part of the bus name:
  letters,
  digits,
  `_` and `-`,
  parts joined by dots,
  none starting with a digit.

A test or tool that runs an app using this crate points `DBUS_SESSION_BUS_ADDRESS` at a private bus,
or the run takes the person's media keys.

## Requests

`Play`,
`Pause`,
`PlayPause`,
`Stop`,
`Next`,
`Previous`,
`SeekTo(position)`,
`Raise` and `Quit`.
The app answers all of them;
a panel is told that it can quit and raise the app.

A relative seek becomes `SeekTo`,
counted from the last published position and never before the start.
Past the end it becomes `Next`
([MPRIS](https://specifications.freedesktop.org/mpris-spec/latest/Player_Interface.html#Method:Seek)).
A `SeekTo` past the end,
and any seek in a track of unknown length,
is dropped.

## What reaches the system

At once:
the first publication,
another track,
title,
artist line,
length or playing state,
a paused position that moved,
and a position two seconds or more from where playing would have brought it.
Otherwise,
while playing:
every second on Linux,
every five seconds on Windows,
never on macOS,
which moves the position itself.

A failure to start the controls is warned about once and tried again only after a `publish(None)`.

## macOS

- `playwire` hands its work to the main queue,
  so the program's first thread has to run a run loop,
  as a windowed app's event loop does.
  Work queued before the loop runs waits for it.
  A take-down queued when the loop has ended is not run;
  the end of the process takes the entry away.
- A program that was never heard playing holds no Now Playing entry,
  though it has published one paused.
- The system knows the program by its code signature's identifier,
  not by `Info.plist`.
- The crate answers the position command itself:
  `playwire` 2.2.0 ends the program on a position that is negative,
  not a number or too large
  ([record](../../../doc/troubleshooting/playwire-2-2-0-a-position-that-is-none-ends-the-program-on-the-mac.md)).

## Limits

- A panel may offer shuffle,
  repeat and volume,
  which `playwire` cannot switch off.
  Nothing is asked of the app for them.
  A panel that set one can show it until the track or state changes,
  or longer.
- No cover and no album are sent.
- A track with an empty title is named after the app.
- On Linux a jump is announced (`Seeked`) when the position differs by more than a second and a half from the one
  told before,
  which is `playwire`'s rule:
  a paused seek shorter than that sends no signal,
  and a panel sees it when it reads `Position`.
  An app that stops publishing for longer than that while playing causes one `Seeked` with the right position.
- Each running copy has its own bus name,
  `org.mpris.MediaPlayer2.<app id>.instance<process id>_<start time>`,
  because `playwire` would otherwise let one copy take another's:
  see [the bus name page](../../../doc/troubleshooting/playwire-2-2-0-a-second-copy-takes-the-first-ones-bus-name.md).

## Checks

```sh
# from the repository root; the tests need dbus-daemon
pants --no-pantsd export-codegen //package/media-controls/core-rust:test
pants --no-pantsd export-codegen //package/media-controls/core-rust:lint
pants --no-pantsd export-codegen //package/media-controls/core-rust:lint.clippy
pants --no-pantsd export-codegen //package/media-controls/core-rust:format.rust.check
```

The Windows tests are marked ignored,
because they need a signed-in session
(an SSH session is not one).
Run them on Windows,
from a program in that session;
their entries show in the signed-in person's media panel while they run.

```sh
# package/media-controls/core-rust, on Windows
cargo nextest run --run-ignored all -E 'test(windows_media_controls_session_tests) - test(player_with_a_window)'
```
