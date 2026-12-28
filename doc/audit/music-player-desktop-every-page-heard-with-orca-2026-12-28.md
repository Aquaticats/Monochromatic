# Every page of the desktop player, heard with Orca

Written by Claude on 2026-12-28.
The owner chose the screen reader of the desktop as a part of 1.0
([D197](../../package/music-player/design/decisions.md));
the owner has not judged this record.
GitHub issue 7348 is the whole matter.

## What was tried

The player with the changes of the branch
`fix/music-player-quieter-unknown-start-chinese-fonts-and-spoken-control-names`
ran in a container with CachyOS,
X11,
openbox and Orca 51.2,
with invented songs of forty seconds.
Keys came from `xdotool`.
What Orca said was taken from its debug log,
and which element had the keyboard was taken from the accessibility bus by a listener of its own.
A dialog of `zenity` was heard first in every run,
to show that the way of listening hears something.

There were several runs,
each after the mends of the one before.
The [transcript](music-player-desktop-every-page-heard-with-orca-2026-12-28-what-was-said.txt) holds the last ones:
one over every page,
and one over the pages that one did not reach.

## What Orca says now

- The song list,
  the folder names and the results of a search are lists.
  A row says its name,
  the current one adds `Current track` or `Current folder`,
  and coming into a list says how many items it has.
- The menu of a song says the song and then each entry the ring is on.
- File details says `File details 02 Slow Lantern.wav` and `Close file details`.
- Each row of Settings says its name and what it stands at.
  A switch says its new state,
  the volume its new percentage.
  In the wide window the row whose page is open says `Current page`.
- Text size,
  Memory,
  Permissions,
  Licenses and the template editor name every control.
- The time on the seek bar is said once when the keyboard comes there and after each jump,
  and not while a song plays on.
- What comes up by itself is said wherever the keyboard is:
  the message with Undo,
  `No results for “zebra”` and a mistake in a template.
- Names in Japanese are said.

## What was wrong on the way

Each of these was heard or seen in one of the runs,
is mended on the branch and has a window test:

- Orca said some entries of the song menu before the one with the ring,
  because the card was a live region and passed that on to every entry.
- File details said nothing,
  and the element with the keyboard was the song behind it.
- The rows of Settings that open a page were toggle buttons in the wide window.
- A search that finds nothing said so only in print.
- The license text had the keyboard and no name.
- A field inserted into a template by keyboard took the keyboard away
  ([7370](https://github.com/Aquaticats/Monochromatic/issues/7370)).
- A mistake in a template came up in silence.
- A template opened in the narrow window left the keyboard on nothing a person can see.

One thing was found and left as it is,
because it is no matter of the screen reader:
two fields inserted one after the other make a template invalid
([7371](https://github.com/Aquaticats/Monochromatic/issues/7371)).

## What was not tried

- Narrator,
  NVDA,
  VoiceOver and Wayland.
- The keys with which Orca itself walks through a window.
  The facts in File details,
  the texts on the page of the permissions and the lines of the licenses have no keyboard of their own
  and are there only for those keys.
- A slider moved by the commands of a screen reader and not by the arrow keys.
- The line in Settings that offers to unlock the keyring;
  a window test covers where the keyboard goes when it leaves.
