# The music player keeps its cache in the music folder

Status:
asked for by the owner on 2026-12-23,
being designed,
nothing built.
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
each open to the owner's veto:

- One hidden folder at the root of the library holds everything the app writes.
- Each installation makes a random number once and writes only files that carry it:
  one with facts about the files,
  one with the listening state.
- A launch reads the device's own two files and nothing else before the library is shown.
  Afterwards the app looks at the names,
  sizes and times of the other devices' files,
  and reads one only if it changed since it was last taken over.
  What it brings goes into the device's own file,
  so nothing is read twice.
- Only levels and lengths are taken over from another device,
  and only for a file that is here with the same size and time,
  or the same content.
  What is in the library is decided by the library.
- The facts are the path below the root,
  size,
  time,
  length,
  level and content ID.
- A file that is gone is taken out of the facts after a complete look at the folder,
  so the cache does not go on naming deleted music.
- The device's own listening state is used at a launch;
  a device that has none yet takes the newest of the others.
- Facts are written in batches when measuring pauses or ends.
  The listening state is written when playback pauses or stops,
  when the track changes,
  and when the app leaves the front.
  The position by the second stays a bare number in the app's own folder,
  because each write into the music folder starts a sync.
- Whether a library can be written is found out by writing,
  not by its flags.
  If a write fails later,
  the app goes on with what it holds and falls back.
- A folder inside a library with a cache uses that cache.
  Desktop looks upward from the opened folder.
  Android compares the opened folder with the folders it still holds a grant for,
  and uses the nearest one above that has a cache.
  A cache found further down,
  in a folder that was once opened on its own,
  is taken over once and left where it is.
- Without one folder that is the library,
  as on Android with the whole media library and no chosen folder,
  the private cache stays.
- Levels in today's encrypted cache are carried over the first time a library can be written.
  The encrypted cache is not deleted.

## The warning for a folder that cannot be written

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

Drafts of the texts,
each with **OK** and **Learn more**:

- Android's media library.
  "Playing from Android's media library.
  Track levels and your place stay in this app,
  on this phone.
  To keep them with your music and use them on your other devices,
  open your music folder instead."
- A disc.
  "Playing from a disc.
  Track levels and your place stay in this app,
  and are there again when you insert this disc."
- A shared folder,
  a disk mounted read-only,
  or a folder of someone else.
  "This folder is read-only.
  Track levels and your place stay in this app,
  on this device.
  If the folder becomes writable,
  they are kept with your music and your other devices can use them."
- Android,
  a folder for which only reading was allowed.
  "This app can read this folder but not change it.
  Track levels and your place stay in this app,
  on this phone.
  To keep them with your music,
  open the folder again and allow changes."

It comes once for a place:
once for the media library,
once for the disc drive and not for each disc,
once for a folder.
Closing it is enough;
nothing has to be ticked.
What was closed is remembered without a readable folder name.
Settings states it in one line for as long as it is true,
with the same link and without a warning sign.

Two cases are faults and get a message of their own,
which does say what helps:
a folder that could be written before and no longer can,
and a disk that is full.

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
  the place where another device stopped,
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

## What has to be tried before it is built

- Android,
  through a folder grant:
  whether a hidden folder can be made,
  how a file is replaced without a moment in which it is missing or half written,
  how long reading a file of some megabytes takes at a cold start,
  whether the media index leaves the hidden folder alone,
  and whether the app's own writes wake its own watcher and start a rescan.
- The file format:
  what a launch with a few thousand,
  a hundred thousand and a million tracks costs in time and memory,
  what a small change writes,
  what survives a write cut short,
  and which library of the catalog does it with the least code of our own.
- Sync programs:
  what they do with a file that is replaced while they read it.
