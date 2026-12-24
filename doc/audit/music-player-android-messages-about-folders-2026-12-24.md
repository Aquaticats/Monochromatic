# What the Android player says about folders, and providers that hang or leave things out, on 2026-12-24

One Claude Sonnet writer run made this report and checked it itself;
nobody else has checked it,
and nobody has accepted or rejected it.
Nothing in the app was mended.

## How it ran

The app is the debug build,
with its native library,
of commit `bb1a951b44f`.
The emulator is an AVD made for this run from the owned Pixel 9 Pro Fold settings
and the Google APIs system image of Android 17 (`x86_64-37.2_r08`,
no Play Store),
which allows `adb root`,
headful on the host graphics card,
without sound,
unfolded,
with a 1 GB virtual card of invented music.
Pictures stand in [`music-player-android-messages-about-folders-2026-12-24/`](music-player-android-messages-about-folders-2026-12-24/).

## Write-protected card (works)

The card was remounted read only with `mount(2)` before the app's data was cleared,
then `Card Album` on it was opened.
The notification says "This card is write-protected.",
with "Track levels and your place stay in this app.
To keep them with your music,
slide the lock on its side and insert it again."

![Write-protected card](https://monochromatic-lfs.aquaticat.workers.dev/561b8d3af02aa5111548c73800a1230b45e8024d2d3ba1e7d40d9ea0da1e2cdc/doc/audit/music-player-android-messages-about-folders-2026-12-24/write-protected-card.png)

```text
# logcat
07:24:19.842 I/ReadOnlyFolder: read-only folder notification posted situation=CARD_WRITE_PROTECTED
```

What the app could see,
from the app process's own table of mounts:
`/mnt/media_rw/0000-0000` `vfat ro`,
while `/storage/0000-0000` `fuse` still says `rw`.
The volume list still said `mounted`,
so the table of mounts is what told it.

Not reached:
a card whose block device is read only from the start.
With `blockdev --setro` this image left the volume `unmountable`,
so what a phone does with a locked card is not shown.

## A card that turns read only while playing (works)

`Card Album`,
written to before,
was playing when the card was remounted read only
and another track was chosen.
One notification:
"The app can no longer add files to this folder."

![Card turned read only](https://monochromatic-lfs.aquaticat.workers.dev/20f2f22ad202916376e2efbae0c34227554025aa0c0cc4af20ef9ad3474ac81e/doc/audit/music-player-android-messages-about-folders-2026-12-24/card-turned-read-only-while-playing.png)

```text
# logcat
07:26:52.607 I/ReadOnlyFolder: read-only folder notification posted situation=FOLDER_COULD_BE_WRITTEN_BEFORE
```

## A notice leaves with its folder (works)

Three ways were tried,
each with the app's notification gone from the shade afterwards:

- The write-protected notice,
  after a folder on the phone that takes files was opened.
- "The app can no longer add files to this folder."
  of the test provider's folder,
  after `Other Album` on the card was opened.
- "Files from Probe Files can be played,
  but not added to.",
  after access to that folder was cleared in App info and the app came to the front.

![Gone after another folder](https://monochromatic-lfs.aquaticat.workers.dev/c4e8d57aac0d265e0c2d059fba1d65d7b409cffd141a6c9d0e02c854d2f96f6d/doc/audit/music-player-android-messages-about-folders-2026-12-24/notice-gone-after-another-folder.png)

## "This drive is full." and its end (works)

The test provider's `writable` folder,
never written to,
answered every write with `ENOSPC`.
The notification says "This drive is full."
and Settings shows the same line.
With room again,
the app was sent to the background and brought back:
the facts file was written,
the Settings line was gone and so was the notification.

![This drive is full](https://monochromatic-lfs.aquaticat.workers.dev/c4499431c4ffcfa8159d507034e14249d0fa11baea3aefd0e9522f4239df803e/doc/audit/music-player-android-messages-about-folders-2026-12-24/this-drive-is-full.png)

```text
# logcat
07:27:52.289 I/ReadOnlyFolder: read-only folder notification posted situation=FULL_DRIVE
07:28:21.932 I/MusicPlayer: the app is in front; a rescan follows
```
