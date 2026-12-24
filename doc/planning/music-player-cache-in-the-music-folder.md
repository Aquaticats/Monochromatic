# The music player keeps its cache in the music folder

Status:
asked for and confirmed by the owner on 2026-12-23 ("Build it"),
being built.
Where it applies,
it replaces
[the peak cache's privacy design](music-player-peak-cache-privacy-design.md),
which stays for libraries that cannot be written.

## What the owner decided on 2026-12-23

- "New plan:
  If music library dir is not read only,
  store cache and whatever cleartext at root of music library dir;
  fallback to the complex cache privacy dance if music library dir is read only."
- On several devices writing to one folder,
  asked with "one file per device,
  all are read":
  "One file per device,
  all are read - but "all" sounds like doing more work than necessary?"
- On what may stand there readable,
  asked with only facts about the files,
  or the last track and position too:
  "The listening state too".
- On opening a folder inside a library that has a cache:
  "Use the cache of the dir above,
  also this applies to Android.
  Think!"

- On the private cache that stays for libraries that cannot be written:
  "That doesn't mean we shouldn't take low hanging fruits for the read-only lib path."

- On a folder that cannot be written:
  "Warn when user opens a dir that's read-only and its implications.
  In the warning,
  link to our gh's appropriate doc page or something."
  And:
  "For example,
  I believe Android media store is read-only?"

- On which place a launch shows when another device has a newer one:
  "What ever introduces least complexity in our code."
- On where the last track and position are kept,
  told that they go wherever the folder goes:
  "Every folder,
  no switch".

Earlier words that still hold:
"nothing ever should block showing the tracks.",
"On a normal launch it should not even have to show the "loading your library" screen.",
and "It should never enumerate all files (or files of a kind) one by one during normal (non-big-lib switch,
change) operation."

## Why it is sound

The privacy design's goal was that the cache must not reveal what music somebody has.
Beside the music it reveals nothing:
whoever holds the folder sees the files.
It also needs no keystore,
no locks and no unlocking,
so the list and the levels are there as soon as one file is read.

"Nothing is written next to the music" in the privacy design was a conclusion of that design,
not the owner's words.

## What was measured

- The owner's Pixel 6 holds a persisted grant for the chosen folder with reading and writing (mode 0x3).
- The app never releases an earlier grant (no `releasePersistableUriPermission` in the package),
  so after Music and then Music/Artist were chosen,
  the app can still reach Music.
- On the owner's computer the folder lies in `~/Plain`,
  which a service syncs both ways with a storage of the owner's after every change.
  So every write there starts a sync,
  and what is written is uploaded.

## What follows from the decisions

Taken by the session,
each open to the owner's veto.
[A gate review on 2026-12-23](../audit/music-player-cache-in-the-music-folder-design-review-2026-12-23.md)
(Claude Sonnet,
reading only;
the design is by a model of the same vendor,
so it is a second pass) found gaps in an earlier version,
and the rules here answer them.

### Where the cache is

- One hidden folder,
  `.monochromatic-music-player`,
  at the root of the library holds everything the app writes.
- A folder inside a library with a cache uses that cache,
  also if it has one of its own from before.
  With several above each other the topmost counts,
  so each folder has one cache whichever way it was opened.
  Desktop looks upward from the opened folder
  and stops at the edge of the drive and below the home folder.
  Android looks among the folders it holds a grant for.
  A folder above that is granted for reading only does not count there while the opened one can be written;
  with no grant for writing at all the topmost with a cache is read.
- A cache further down is noticed only when the folder is listed anyway.
  It is taken over once and left where it is.
- Without one folder that is the library,
  as with Android's whole media library,
  the private cache stays.

### Who writes which file

- Each installation makes a random number once and writes only files that carry it:
  one with the facts,
  one with the listening state.
  The number is left out of Android's backup and of a move to a new phone.
- On desktop nothing stops two running copies of the app.
  A running copy holds its number by a lock in the app's own folder,
  which the system lets go when the process ends;
  a second copy makes a number of its own.
  A lock is needed because two processes adding to one file mix their records.
- Before the first write the app compares its file's length and last record with what it wrote last.
  If they differ,
  as after a home folder was copied to a second computer,
  it takes a new number and treats the old file as another device's.
- Only names of the exact form the app gives are read.
  A copy that a sync program made of a conflict has another name and is ignored;
  since each file has one writer,
  nothing is lost with it.

### The facts

- One record for each audio file of the library,
  measured or not:
  path below the root,
  size,
  time,
  and once known the length,
  the level,
  how the level was found (whole file or estimate),
  what measured it,
  and the content ID.
  So the file is also the list a launch shows.
- What measured it is the `CacheIdentity` of the private cache.
  Both apps use the same decoders today and differ only in the word before their description
  (`desktop:`,
  `android:`).
  That word goes:
  there is one identity for both apps,
  in the facts and in the private cache,
  so each app accepts the other's levels.
  It comes from the code that measures and from the versions of the decoders,
  made when the app is built,
  so nobody has to remember to change it.
  A level of another identity is not used and is measured again.
  The owner on 2026-12-23:
  "I suggest to always re-measure.
  In the sense of after upgrades which change the logic."
  Of two levels of the same identity,
  a whole measurement goes before an estimate,
  and the device's own before another's.
- A file is recognized by path,
  size and time.
  Two times are compared as finely as the coarser of them was given:
  the desktop sees a file's time in nanoseconds,
  Android's document providers in milliseconds,
  a FAT drive or an archive in seconds.
  Compared exactly,
  no level of the desktop would count on the phone.
  Where the time does not fit,
  the rules of the private cache hold,
  which are built and tested:
  whole-second times modulo 15 minutes with the name,
  and size with the folder's and the file's name
  ([its section 5](music-player-peak-cache-privacy-design.md)).
  Size and time alone never count.
- No file is opened to take something over.
  A content ID is compared only when the file is read anyway,
  to be measured.
- A file that is gone is marked as gone after a look at the opened folder that ended without an error;
  what lies outside the opened folder is not touched.
  Its record leaves the file when a look on a later day still misses it,
  so half a sync or a card taken out costs no level.
  Until then,
  and in other devices' files and a sync service's history for longer,
  the name of a deleted file can still be read.

### Reading and writing

- A launch reads the device's own two files and nothing else before the library is shown.
  Afterwards the app looks at the names,
  sizes and times of the other devices' files,
  and reads one only if it changed since it was last taken over,
  which it notes in its own folder.
  What it brings goes into the device's own file.
- Facts are written when measuring pauses or ends,
  and while it runs,
  the more seldom the larger the file is
  ([the facts file on a cloud drive](../../package/music-player/design/plan-the-levels-file-on-a-cloud-drive.md)).
  A player that is killed loses what was measured since the last write.
- Whether a library can be written is found out by the first real write,
  not by flags and not by a trial file,
  because each file written there starts a sync.
- While the file can be written it is the only place for levels.
  What cannot be written goes into the private cache,
  as for a folder that can never be written.
- Nothing is ever moved from the private cache into the folder:
  what the file lacks is measured.
  So every track is measured once after the upgrade that brings the file.
  The owner on 2026-12-23:
  "And we're still at 0.x so we need not guarantee compatibility between upgrades.
  And one-time migrations by hand and the like are festering grounds for bugs."
- Desktop's watcher ignores the hidden folder.

- One walk of the opened folder gives the look,
  the walk that an opening makes anyway.
  A library without a file of this device gets it from that first look.
- On Android the list at a launch stays the media index's,
  which is as quick and already knows new files;
  the file's list stands in only where the index has nothing for the folder,
  such as a folder with a `.nomedia` file.
  The levels and the last track come from the file,
  so a launch needs no keystore for them.
  A second list to compare with the index at each launch would only be more code.
- On Android everything that needs the library in the folder shares one owner,
  because its parts run in one process and write under one number.
- A look is whole only when every folder below the opened one was listed without an error.
  A folder below it that refuses to be read is an answer:
  it counts as listed and empty.
  Silence from the drive is no answer:
  what the list holds there stays.
  Only a whole look marks a file as gone;
  from another one what it found counts,
  and the shown list keeps the tracks of what could not be listed.
  The first build took every look for whole:
  a drive that was unplugged on two different days would have cost its levels.
- A change that arrives while the look runs does not throw the look away:
  it is made again once the changes have settled.
- Nothing that plays,
  shows or answers a person waits for the folder.
  A network drive or another app can take minutes to answer,
  so each request is sent and its answer comes back later.

### The listening state

- It holds the last track,
  its path below the root,
  the position and the time of writing.
  Volume,
  playback mode and the list of files that cannot be played stay in the app's own folder.
- It is written when playback pauses or stops,
  when the track changes,
  and when the app leaves the front.
  The app's own folder gets the place at the same moments,
  together with the library and the track it belongs to,
  and counts only for these.
  On Android,
  which can end an app at any moment,
  it also gets it once a minute while a track plays.
  An earlier version of this plan said "by the second";
  that was a forced write each second for as long as music plays.
- Of the two places on the device itself,
  the music folder's file and the app's own,
  the one that was written last counts,
  with its track.
  The app's own is newer when the folder could no longer be written.
  After a normal end both carry one time,
  and the folder's is taken,
  so a start needs no keystore for it.
- Each device reads only its own.
  Nothing compares or offers another device's place,
  which is the least code,
  as the owner asked.
- The file has the format of the facts and is read and written by the same code.
  It is a file of its own because it changes with every track,
  and a sync uploads whole files.
- Unlike the facts it is not forced to the disk,
  neither a record added nor a file written anew:
  a power loss or a full drive then costs one position,
  which the app's own folder holds too.
  A facts batch is still forced,
  because a full card or share may report only there,
  and so is a facts file written anew,
  before the older one is deleted.

## The warning for a folder that cannot be written

It is a system notification.
On 2026-12-23 the owner was shown it built inside both apps,
at the top of the list and over the list's end,
and answered:
"System notification instead."
So nothing appears in the player's window,
and how it looks and leaves the screen is the system's.
The notification has the texts of this section and **Learn more** as its action.
It follows the player's earlier decisions on such messages (D122 and D123 in
`package/music-player/design/decisions.md`),
and D147 there holds its details.
Settings keeps its one line for as long as the folder cannot be written.
There the message can be read again,
and it is the only sign when notifications are switched off.

Both apps show it when a folder is opened and the first write there fails,
and Android also for its media library.

A folder that cannot be written is no fault.
The owner,
on a draft that explained how to change it:
"not good enough.
Sometimes this is intentional.
Sometimes the user just really want this to be an Android media store player.
Sometimes the user is playing a CD.
Sometimes the user is playing a read only shared dir."
And on a second draft,
which left every way out to the page:
"we should both assume the user knows better and assume the user doesn't know.
The message/doc should be written smartly.
This is possible."

So one text serves both readers:

- The first words name the situation as a fact.
  Who chose it on purpose knows at once what this is about,
  and can stop reading.
- Then comes the effect,
  in things a person notices,
  not in words of the app's inside.
- Last comes what else is possible,
  tied to a wish and never to a duty:
  "to have them on your other devices,
  ...".
  Who has that wish learns the way;
  who has not is told nothing about themselves.
- Where nothing else is possible,
  as with a disc,
  the text offers nothing.
- No word calls the folder a problem,
  and none says "should",
  "recommended" or "unfortunately".
- Encryption and the keystore stay on the page:
  they change nothing the reader has to know here.

The owner:
"Different situation gets a different message."
So each has a text of its own,
and the app says only what it knows:
the system's error,
the kind of file system and how it is connected tell most of them apart.
Where they do not,
the last text is used,
and no cause is guessed.

Drafts,
each with **Learn more**:

### Android's media library

Recognized by no folder being chosen.

> **Playing from Android's media library.**
> Track levels and your place stay in this app,
> on this phone.
> To keep them with your music and use them on your other devices,
> open your music folder instead.

### A folder of an app that takes no files

Recognized by the document provider not offering to create files;
the text names that app.

> **Files from this app can be played,
> but not added to.**
> Track levels and your place stay in the player,
> on this phone.

### A disc

Recognized by a disc drive (device type 5 on Linux).

> **Playing from a disc.**
> Track levels and your place stay in this app,
> and are there again when you insert this disc.

### A snapshot or a disk image

Recognized by the read-only flag of a btrfs subvolume,
which is the only sign of it,
or a file system for images (ISO 9660,
SquashFS) on something that is no disc drive.

> **This is a snapshot,
> so nothing in it can change.**
> Track levels and your place stay in this app,
> on this computer.

For an image the first words are "This is a disk image".

### A shared folder

Recognized by a network file system refusing the write,
whatever the error is.

> **This shared folder is read-only for you.**
> Track levels and your place stay in this app,
> on this computer.
> If whoever shares it lets you add files,
> the levels are kept with the music,
> for everyone who plays from it.

On Android the first sentence ends with "on this phone".

### A drive connected read-only

Recognized by the connection being read-only while the device itself is not (`ro=0` on Linux).

> **This drive is connected read-only.**
> Track levels and your place stay in this app,
> on this computer.
> Once it is connected with write access,
> they are kept with your music.

### A card or stick with its lock on

Recognized by the device itself being write-protected (`ro=1` on Linux) and being a card reader or a removable drive.

> **This card is write-protected.**
> Track levels and your place stay in this app.
> To keep them with your music,
> slide the lock on its side and insert it again.

### A format the system cannot write

Recognized by the file system being one this system only reads,
such as NTFS on macOS.

> **This system can read this drive's format,
> but not write it.**
> Track levels and your place stay in this app,
> on this computer.

### Another account's folder

Recognized by the write refused by permissions,
and the folder having another owner.

> **This folder belongs to another account.**
> Track levels and your place stay in this app,
> in your account.

### Anything else

Recognized by none of the others.

> **The app can't add files to this folder.**
> Track levels and your place stay in this app,
> on this device.
> The system's reason:
> Permission denied.

The last words are the system's own message.

Three more are changes that somebody may not know of,
so their texts say what has happened,
and come each time it happens:

### A drive that turned read-only while in use

Recognized by a write failing with the read-only error or an input/output error after earlier ones worked.

> **This drive has just become read-only.**
> Your music keeps playing,
> and new track levels stay in this app for now.
> Systems can do this when a drive reports errors,
> so it is worth checking the drive and your backup.

### A folder that could be written before

Recognized by a refused write where this installation has a cache file.

> **The app can no longer add files to this folder.**
> It still uses the track levels that are there.
> New ones,
> and your place,
> stay in this app until it can.

### A full drive

Recognized by the system's error for no space or an exceeded quota,
which comes with the first bytes and not when the file is made.

> **This drive is full.**
> New track levels and your place stay in this app until there is room.

On Android a chosen folder always comes with the right to write.
The owner asked whether "Android allows reading only" can happen at all,
and it cannot:
the system's folder picker grants reading and writing together
([`ActionHandler.java`](https://android.googlesource.com/platform/packages/apps/DocumentsUI/+/refs/heads/main/src/com/android/documentsui/picker/ActionHandler.java),
`ACTION_OPEN_TREE`),
and offers nobody a choice.
So a chosen folder there cannot be written only when its storage is connected read-only,
or when it belongs to another app that takes no files;
both show in what the folder says it supports (`FLAG_DIR_SUPPORTS_CREATE`).
A draft had a text for a read-only grant,
derived from the app's own code and not from Android's.

The storage's own provider (`com.android.externalstorage.documents`) is never called another app,
and a folder is said to belong to another account only when its owner is a different one;
a refusal by a sandbox,
by the system's privacy protection or by the folder's own permissions gets the last text.

Each of these situations is therefore produced on a real system before its text is built,
with the signs the app would recognize it by written down.
[On Linux that was done on 2026-12-23](../audit/music-player-how-linux-tells-folders-that-cannot-be-written-apart-2026-12-23.md),
except for a real disc and a real card.
One that cannot be produced gets no text,
and the last one covers it.

It comes once for a place:
once for the media library,
once for the disc drive and not for each disc,
once for a folder.
Closing it is enough;
nothing has to be ticked.
What was closed is remembered without a readable folder name.
Settings states it in one line for as long as it is true,
with the same link and without a warning sign.

**Learn more** opens a page of this repository on GitHub,
written for people who use the player and not for its developers.
It is built for both readers too:

- Its first lines answer "is something wrong?"
  with no,
  and say in two sentences what is different.
- Then "when this is just right":
  a disc,
  a shared folder,
  the phone's media library,
  music that nothing may change.
  Such a reader is done here.
- Then "what you get if the app can write there",
  as things one can see:
  the same levels on every device without measuring again,
  and the library at once at each launch.
- Then how to do that,
  for each system and each place,
  with what it changes for others who use the folder.
- Last,
  what is kept where,
  who can read it,
  and how to remove it.
The link names the release the app was built as (`music-player-v<version>`),
as the release notes do,
so the page fits the app somebody has,
and the page has to be in that release.

Android's media library is not read-only in every sense:
[Android's guide](https://developer.android.com/training/data-storage/shared/media)
lets an app add media files of its own,
and change those of others with the user's consent.
But it has no folder that is the library,
so there is no place for the cache beside the music.

How it looks is shown to the owner in pictures from the running apps before it is settled.

## The file with the facts

One file for each device,
to which changes are added at the end.
Each record carries its own checksum (XXH3-64,
from `twox-hash`,
which the cache uses already),
so no new library is needed.
When the added part has grown large against the rest,
the file is written anew beside the old one and put in its place.

It was chosen by
[a comparison of five formats](../audit/music-player-cache-file-format-in-the-music-folder-2026-12-23.md):

- **Appended records**
  read 5,000 tracks in about 1 ms and a million in 206 ms from memory (577 ms from the disk),
  write 118 bytes when one track changes,
  and lose only the last,
  unfinished record when a write is cut short.
  They need nothing but an open file,
  which is all Android gives.
- The store of the private cache without its encryption
  writes 8 KB for one change,
  and needs four files that belong together.
- SQLite cannot work from an open file alone:
  it wants a path for its second file.
  Three of its files belong together while it writes,
  which a sync program can tear apart,
  and it returned wrong data unnoticed for 232 of 512 flipped bits.
- A sorted table and JSON Lines
  write the whole file for each change,
  114 and 215 MB at a million tracks,
  and JSON Lines returned wrong data unnoticed for 78 of 512 flipped bits.

Each record starts with a fixed mark and its length.
After one whose checksum does not hold,
the reader goes on at the next mark whose record holds,
so a write cut short costs that record and nothing before or after it.
The file starts with its format's version.
An app that meets a newer version leaves that file alone and writes its own.
If the start itself is damaged,
which is twelve bytes,
the device's file cannot be read.
The app then leaves it where it is,
starts a file under a new number,
and takes back what it finds in the other devices' files and in the private cache.
What nobody else has is measured again.

It is written anew when more than half of it is records that a later one replaced.
The older file is deleted only after the new one was read back whole.

The file is not made for reading by a person.
A sync program that copies whole files,
like the owner's,
uploads about 850 KB for a library of 5,000 tracks after each batch of changes:
the built format takes about 172 bytes for a track whose path has 61 bytes,
as they had on average in the comparison.
At a billion tracks the list no longer fits into memory,
whatever the file:
there the app has to go on with the private cache's way of loading only what is looked at.

## Who else can read the listening state

It goes wherever the folder goes:
to everyone who opens a shared folder,
to a sync service,
and with a copy of the folder.
The owner knows this and wants it in every folder without a switch.
Settings says in one line for a folder that can be written too
what the app keeps there,
with the link to the page,
and the page says who can read it and how to remove it.

## How the file lives on Android

[Tried on an emulator on 2026-12-23](../audit/music-player-android-writing-into-the-music-folder-2026-12-23.md),
through a folder grant from the system's picker:

- A folder whose name starts with a dot can be made,
  keeps its name and is found again.
  The media index lists none of it as media;
  its table of all files has a row for each,
  as for any file.
  No watcher on the music was woken within four seconds,
  so writing starts no rescan.
- A file cannot be replaced in one step.
  Renaming one over another makes "name (1)",
  renaming by path is refused,
  and opening a file to write it anew empties it first;
  a process killed then leaves half a file.
  Deleting the old one before renaming can leave none.
  So the file written anew gets a new number:
  it is written under a temporary name,
  forced to the disk,
  and renamed to a name nobody uses yet;
  only then is the older one deleted.
  A reader takes the highest number whose start and version can be read,
  and else the one before.
  A bad record inside does not turn it down.
  Adding at the end works as on desktop.
  Desktop does the same,
  so that both read each other's files.
- Reading 1 MB took 28 to 128 ms through the grant at a cold start of the app,
  against 1 to 15 ms from the app's own folder,
  on a busy computer.
  A library of 5,000 tracks is about 0.6 MB.
- The grants for Music and for Music/Artist are kept side by side,
  also after a restart and an update of the app,
  so the cache of the folder above can be used.
  Android keeps at most 512 grants for an app and drops the oldest.
- The picker offers neither the root of the storage,
  nor the root of a card,
  nor Download.
  Somebody whose music lies there cannot choose that folder,
  and stays with the media library or picks a folder inside.
- When a chosen folder is renamed,
  Android takes the grant away,
  also if the old name comes back.
  The cache lies in the folder and is found again once the folder is chosen anew.
  A card that was unmounted and mounted again on the emulator kept its grant;
  pulling out a real one was not tried.
- Without a folder grant no cache can lie beside the music:
  Android refuses a file that is not media in Music (`Primary directory Music not allowed`).
  It would accept one that pretends to be an MP3,
  which the app does not do.

[Folders that cannot be written were produced there on 2026-12-23](../audit/music-player-what-android-says-about-a-folder-that-cannot-be-written-2026-12-23.md):

- Only writing decides here too.
  An app whose folder says that it takes new files (`FLAG_DIR_SUPPORTS_CREATE`) may still refuse them,
  with any message it likes.
  Without the flag it is certain that it takes none.
- On a full card everything seems to work until the file is forced to the disk:
  only then comes an error,
  "sync failed",
  which does not say that the card is full,
  and the file is empty afterwards.
  So a write counts only after `fsync` and,
  for a new file,
  after reading it back.
  The text for a full drive is shown when the drive has less room left than the file needs;
  the error alone does not say it.
- When a card is pulled out while the app holds a file on it open for writing,
  Android ends the app,
  without any error in it.
  So the cache's file is open only for the moment of a write,
  and half a record left behind is what the format is made for.
- A renamed or deleted folder and no chosen folder look the same in Android's list of grants.
  The app therefore remembers its own choice,
  and does not say that it plays from the media library when a chosen folder has gone.
- The name of another app comes from its provider
  (`resolveContentProvider` and the label of its application).

A card that is mounted read-only,
a write-protected one and a full internal storage could not be produced on the emulator.
Their texts wait for a real one;
until then the last text covers them.

## The storages people have

The owner on 2026-12-23,
on what the player should still reasonably support:
"Someone with a Toshiba MG09 4Kn 14 TB 3.5\" 7200 RPM Internal Hard Drive storing 1 bil tracks and its fs is exfat.",
"Someone with a Google Drive (unlimited storage) storing 1 bil tracks and mounted it to the system with rclone vfs.",
"Someone with a 1TB flagship Android phone and connected it to computer using MTP."
And:
"Yes,
but people do this,
and we should always have fallbacks."

### How many tracks fit

- The hard disk holds about 3.3 million files:
  exFAT gives each file at least one cluster,
  [4 MB on a volume of 8 to 16 TB](https://en.wikipedia.org/wiki/ExFAT) by default.
  A billion files would leave 14 kB for each,
  less than a second of music.
- Google allows [500 million items for an account](https://developers.google.com/workspace/drive/api/guides/handle-errors),
  and [rclone keeps 0.5 to 1 kB for each](https://rclone.org/faq/) in memory.
- The phone holds about 250,000 tracks of 4 MB.

The owner's choice from these figures on 2026-12-23:
the player works well up to about one million tracks.
A larger library still opens and plays,
only slower and with more memory.

### What the desktop app says when the folder is not there at a start

"The folder “Music” is not there right now.
It opens by itself when its drive is back."

With the name of the folder that was open.
The owner approved these words and what they promise on 2026-12-23,
before seeing them in the app:
"I'm pre-approving this."
The choice of the folder,
the last track and the position stay as they were,
and the system's music folder does not open in its place.

When the drive is there and has said nothing for two seconds:

"The folder “Music” is not answering yet.
It opens by itself when its drive answers."

The owner chose this on 2026-12-23 over the same words as for a missing drive and over saying nothing.

### What is measured on a cloud mount or a phone

Everything,
in the background,
as on a hard disk.
The owner on 2026-12-23,
against the proposal to measure there only what is about to play:
"Everything,
in the bg,
and 'on a phone it also slows down what you want to hear' - not necessarily true if we are smart."

So measuring must never be felt:

- What is to be heard goes first.
  Measuring reads in small pieces and lets go between them,
  so a track that is clicked waits for one piece at most,
  also where the storage answers one request at a time.
- No file is fetched twice:
  the playing track is measured from the bytes that are played,
  and a track that is measured because it can come next stays in memory and starts from there.
- The rest of the library follows when nothing else is wanted,
  and goes on where it stopped.

### What a storage may not be able to do, and what the player does then

- Add to a file (rclone with its defaults,
  MTP):
  the file is written anew,
  and where that fails too the private cache is the place,
  with the notification that says so.
- Say that something changed (cloud mounts,
  MTP,
  many network folders):
  the look at the next start or return finds it.
- Tell a file's time finely or at all:
  times are compared as finely as the coarser was given,
  and then name and size decide.
- Answer more than one request at a time (MTP):
  what is to be heard goes first,
  and listing and measuring wait for it.
- Answer soon,
  or at all:
  nothing that plays,
  shows or answers a person waits for it.
- Stay (a cable,
  a card,
  a connection):
  the list,
  the place and the levels stay,
  and go on when it is back.
- Be looked through in one session:
  the look goes on where it stopped at the next one.

The last one and the waiting of the measuring are not built yet.
At a million tracks two things of this plan may be too big as they are,
by calculation and not yet by measurement:
one look through some 100,000 folders at each start,
and one facts file.
The second has been measured since:
a million songs with their levels take 271 MB at the end of a first measuring,
and what a cloud drive uploads of it is in
[the facts file on a cloud drive](../../package/music-player/design/plan-the-levels-file-on-a-cloud-drive.md).

## Still to be tried

- What the owner's sync does with a file that is replaced while it is read.
  The numbered files are made for that:
  a file never changes its content once a newer one stands beside it.
