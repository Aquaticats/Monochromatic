# Music in a folder the player cannot write to

**Is something wrong?**
No.
Your music plays as usual,
and every track gets the right level.
The player only keeps its own notes in the app instead of beside your music.

These notes are the level it measured for each track,
so that a loud album and a quiet one play alike,
and the place where you stopped.

## When this is just right

- You play a disc.
- You play from a shared folder,
  and whoever shares it wants nobody to change it.
- You play from your phone's own media library and like it that way.
- Your music lies in a snapshot,
  a backup or an archive that nothing may change.

Then there is nothing to do.
The notification comes once for each folder,
and again only when the reason has changed.
The player's Settings show one line about it for as long as it is so.

## What you get if the player can write there

- A track measured on one device has its level on your other devices at once,
  as soon as they see the same folder.
- The whole library is there at each start without looking through the folder first.

The player adds one hidden folder,
`.monochromatic-music-player`,
at the top of your music folder.
It changes a music file only when you tell it to,
for example when you move one to the trash
(the Trash on macOS,
the Recycle Bin on Windows).

## How to let the player write

### You play from Android's media library

Android gives apps the media library for playing,
with no place in it for anything else.
Choose **Open a folder** and pick the folder your music is in.
Android then lets the player read and write there.

Android does not offer the top level of the storage or of a card,
nor the Download folder.
If your music lies there,
move it into a folder inside,
such as Music.

### Someone shares the folder with you

Ask them whether you may add files.
With that right,
the levels are kept for everyone who plays from the folder.
So is a note with your last track,
which the others can then read.

### The drive is connected read-only

Connect it again with the right to write.
If you could write to it before and did nothing to change that,
look at the drive first:
systems also do this to protect a drive that reports errors.
Make sure you have a copy of what is on it.

### The card is write-protected

Many cards have a small lock on the side.
Slide it back and insert the card again.

### The folder belongs to another account

Whoever owns the folder can give your account the right to write in it.
If it is meant to stay theirs alone,
leave it as it is.

### The drive is full

Free some room.
The player then writes down what it kept in the app meanwhile.

### The folder belongs to another app

Some apps let others read their files but not add any.
Only that app can change this.
A copy of the music in a folder of your own works.

## What is kept where

Beside your music,
in the hidden folder,
if the player can write there:

- for each track its path in the music folder,
  size,
  date,
  length and level;
- for each device its last track,
  the position in it and when that was.

Everyone who can open your music folder can read this:
people you share it with,
a service that syncs it,
and whoever gets a copy of the folder with its hidden files.
A device appears as a random number,
not by its name.
The path of a track you deleted can stay readable for some days,
and longer in the notes of a device you no longer use.

In the app,
on this device only:

- your settings,
  such as the app's own volume slider in Settings and text size;
  that volume is kept on this device only,
  never beside your music;
- for folders the player cannot write to,
  the levels and your place.
  The levels are encrypted,
  so that they do not show which music you have.

## How to remove it

Close the player on all your devices and delete the hidden folder `.monochromatic-music-player`.
Your music is not touched.
The next time you open the folder,
the player makes it again and measures the tracks anew.
If you want no notes beside your music,
make the folder read-only for the player.
