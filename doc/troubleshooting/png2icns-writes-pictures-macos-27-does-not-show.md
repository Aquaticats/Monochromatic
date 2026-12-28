# png2icns 0.8.1 writes icon pictures that macOS 27 does not show

**Written by Claude** on 2026-12-28.

## Symptom

An app whose icon file (`.icns`) was made by `png2icns` has no picture on macOS 27:
in the Dock,
in Finder and in its notifications stands an empty gray square with round corners.
macOS prints no error.
The music player's releases up to 0.2.1-alpha.6 have such a file.

## Root cause

An icon file is a list of blocks,
each a four-letter type,
a length and a picture.
`png2icns` of libicns 0.8.1,
the version Arch and CachyOS package,
writes the pictures of 256,
512 and 1024 pixels (`ic08`,
`ic09`,
`ic10`) as JPEG 2000,
and those of 16 to 128 pixels in the old formats without compression by PNG.
A listing of the player's file showed that:
the three large blocks start with the JPEG 2000 signature (`jP  ` at byte 4),
none with that of a PNG.

macOS 27.3.1 does not read those three.
Its own `iconutil -c iconset` lists only the pictures of 16,
32,
48 and 128 pixels of that file,
and the Dock draws the plate on which it puts older icons,
without a picture on it.

## Verification

On a rented Mac with macOS 27.3.1 (26C91),
2026-12-28
([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52246067350)),
the released app stood twice in the Dock:
once as it is,
once with only its icon file replaced by one with PNG pictures and signed ad hoc again.

- The old file:
  an empty plate in the Dock and from `NSWorkspace iconForFile:`;
  `iconutil` lists four pictures.
- The new file:
  the triangle in both places;
  `iconutil` lists all ten.

Which macOS stopped reading JPEG 2000 there was not looked for:
macOS 15 and 26 were not tried.

## Verified workarounds

### Put PNG pictures into the file without a tool

[`bin/pack-macos-icon.ts`](../../package/music-player/desktop-app/bin/pack-macos-icon.ts) writes the blocks itself,
with a PNG in each,
and the task `gen.icons` of the desktop app uses it.
The test `every_picture_of_the_mac_icon_is_a_png_of_its_size` keeps the committed file that way.
Tradeoff:
the types and their sizes are a table of our own,
and systems before macOS 10.7 cannot read PNG in an icon file.

## Workarounds not tried

- `iconutil -c icns` makes the file on a Mac;
  the icon task runs on Linux.
- The [GitHub copy of libicns][libicns-copy] writes PNG for the large sizes
  ([`src/icns_element.c:576-577`][copy-png],
  where the call for JPEG 2000 is commented out).
  No distribution we use packages it.

## What does not work

- Leaving out the large pictures:
  macOS then enlarges the picture of 128 pixels.
  This was not tried,
  only ruled out,
  because the Dock on a sharp display draws more pixels than that.

## Upstream filing decision

Nothing to add:
the change that is needed already stands in the GitHub copy of libicns,
whose newest commit is of 2016,
and the music player no longer uses the tool.

[copy-png]: https://github.com/kornelski/libicns/blob/1137b6f67eed87fe7a31c7de5325686422bc4568/src/icns_element.c#L576-L577
[libicns-copy]: https://github.com/kornelski/libicns
