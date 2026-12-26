# What the desktop player did on macOS when its sound output vanished, tried on a GitHub runner on 2026-12-25

Tried by a Pi writer run on DeepSeek V4.1 Flash,
written down by the coordinating session from that run's report,
checked by nobody else.
Times are UTC,
so they read 2026-12-26.
What holds now stands in the [desktop app's README](../../package/music-player/desktop-app/README.md#a-pulled-out-output).

## Machine and build

- GitHub's `macos-15` runner,
  macOS 15.8.3 on arm64,
  run `51883269142` of the branch `test/music-player-desktop-app-an-output-that-vanishes-on-a-mac-runner`.
  The workflow and its scripts stand in that branch's history at `82b30b1d600`.
- The built application bundle with invented songs,
  over a real CoreAudio output,
  driven through its window's control protocol;
  what the system's media panel was told was read by an injected library.
- Outputs:
  the runner's own "Apple Virtual Sound Device",
  the virtual device BlackHole,
  and an aggregate device made and destroyed by a small program.

## Cases

- Playing,
  the device in use vanishes and another is left (02:28:24):
  `pulled=true`,
  paused at 3.09 s,
  the window shows Play,
  the media panel says paused.
  Play went on from there on the other output.
- Paused,
  the device in use vanishes and another is left (02:28:37):
  stayed paused at 1.17 s,
  and Play went on from there.
- Playing and paused,
  BlackHole taken away with the Null Audio device hidden (02:28:54 and 02:29:30):
  the same,
  because the system fell back to its own device at once.
- Playing,
  the default moves to BlackHole while the old device stays (02:29:55):
  `pulled=false`,
  no pause,
  the position went on from 5.12 s to 5.55 s within half a second.
- Paused,
  the default moves (02:30:04):
  stayed paused at 1.17 s.
- Playing,
  `sudo killall coreaudiod` (02:30:12):
  `pulled=false`,
  no pause,
  the position went on from 5.33 s to 5.87 s.
- Paused,
  `sudo killall coreaudiod` (02:30:23):
  stayed paused at 1.17 s.

No fault of the player was seen.

## What a runner cannot show

- No output left at all:
  the runner's own device lies on the sealed system volume and cannot be taken away,
  so losing the last output,
  the tries to open again and the message about it were not seen on macOS.
- A real headphone jack,
  a Bluetooth headset,
  a USB headset and an HDMI screen,
  and whether wired headphones show as a device of their own,
  as the player assumes.
