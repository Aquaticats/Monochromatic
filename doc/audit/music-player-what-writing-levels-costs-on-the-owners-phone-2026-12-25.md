# What writing levels costs on the owner's phone

Measured on 2026-12-25 on the owner's Pixel 6,
while the player measured songs of the owner's library.
**Written by Claude**;
only counts were read,
no song's name.
The numbers stood in a scratch folder until 2026-12-28 and were brought here from a snapshot of the file system.

## What was seen

The version measured opened the levels file several times for each write,
and Android scanned it each time.

- Another app in front,
  one thread,
  120 s:
  42.0 songs a minute,
  140 scans,
  the media service at 76% of a core,
  the player at 93%.
- The player in front,
  four threads,
  240 s:
  112.7 songs a minute,
  304 scans,
  the media service at 114% of a core,
  the player at 291%.
- Screen off,
  240 s:
  66.7 songs a minute,
  248 scans,
  the media service at 111% of a core,
  the player at 335%.
- The player ended,
  90 s:
  no scan,
  the media service at 11% of a core,
  the player at 0%.

So Android's own scanning took about a whole core for as long as songs were measured.
[The plan of the levels file](../../package/music-player/design/plan-the-levels-file-on-a-cloud-drive.md) draws from it
that a write opens its file once and comes at most every half minute.

## What is still to measure

What that change saves on the phone was not measured.
It can be the next time songs are measured there:
the first start of a version that measures differently measures every song once more.

[The program](music-player-what-writing-levels-costs-on-the-owners-phone-2026-12-25.ts) reads the same numbers,
in the first three of those states:

```sh
# doc/audit, with the phone connected
node music-player-what-writing-levels-costs-on-the-owners-phone-2026-12-25.ts <serial>
```

It plays nothing,
turns the media volume to 0,
stops when that does not read back as 0,
and leaves it at 0
([D187](../../package/music-player/design/decisions.md)).
The script of 2026-12-25 turned the volume up again at its end;
it was not kept for that reason.
The program was tried against a stand-in for `adb`,
not yet on a phone.
