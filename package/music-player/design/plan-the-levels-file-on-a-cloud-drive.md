# The facts file on a cloud drive

A plan,
not yet built.
It asks what the player costs a drive that only knows whole files
while it measures the levels of a large library,
and what to do about it.
The file the question is about is each device's facts file in the hidden folder of the music folder,
which holds facts and levels
([the cache in the music folder](../../../doc/planning/music-player-cache-in-the-music-folder.md)).

## In short

- With `rclone mount` nothing is sent in parts:
  every upload is the whole facts file.
- What a first measuring uploads depends on the time between two writes,
  and it is far from "a little more each batch":
  nothing until the end,
  a link kept busy with uploads that are cancelled and never arrive,
  or the whole file after every write.
- Writes under 5 s apart end in one upload.
  Slower ones are costly:
  for a million songs at 2 a second,
  a write every 32 comes to about 0.5 TB at 10 Mbit/s and 1.5 TB at 50 Mbit/s,
  none of it arriving before the measuring ends.
- **The desktop,
  where `rclone mount` runs,
  writes once per measuring run**
  (and after the first walk),
  so it pays about 0.4 GB for a million songs today.
- The large totals need a device that writes after every batch into a drive that sends whole files.
  Only the phone writes so,
  what a cloud app on a phone sends of such writes is unknown,
  and nobody has reported meeting this.
- The sync clients of Google Drive,
  OneDrive for work or school and Dropbox say they send only changed parts.

## Recommendation

Write the facts file while measuring on both apps,
and wait the longer between two writes the larger the file is (way G):
one file per device stays,
no second place for levels is needed,
and a player that is killed loses the wait and not the whole measuring.
The session chose this over way A,
which the run that measured had recommended,
and the owner can overrule it.

The upload costs somebody only where a drive sends whole files:
see who meets the cost under "What a first measuring costs".
What reaches every user is the other half:
today a desktop player that is killed while it measures loses every level of that run.

## When the player writes

One write is the same in both apps,
in `truepeak-core/src/music_folder_library/writing.rs`:

1. Open the own file for reading,
   read its length and last record,
   close it (the ownership check).
2. Open it for adding (read and write),
   write one record per waiting level,
   `fsync`,
   read the length and last record,
   close it.
3. Where the file is new,
   or more than half of its records were replaced,
   write a whole new file beside it and rename it instead.
   Measuring a library for the first time never reaches this:
   replaced records end at exactly half.

Android writes through the descriptor its document provider opens with mode `rw`
(`MusicFolderProviderStore.kt`),
the desktop through `std::fs` (`desktop_cache_folder.rs`).

When that happens while measuring differs:

- **Android** writes after every 32 new levels in the measuring service (`PeakSweepService.kt`),
  after every 16 in the background check (`BackgroundSweepRun.kt`),
  and when a run pauses or ends (`PeakSweepCoordinator.kt`).
- **The desktop** writes when the whole queue's measuring is done
  (`controller_measures.rs`,
  `done >= total`),
  and at a rescan,
  a refresh,
  a change of folder and at quit.
  It does not write after batches.
  This is read in the code,
  not watched in the running app.
  A desktop player that is killed during a long measuring loses the levels that were still waiting.

## Measured with rclone

On 2026-12-24,
on a rented Google Cloud machine (4 processors,
Ubuntu),
with rclone 1.76.1 and the mount options of the bench
(`package/imitated-storage/core/src/mount-network.ts`):
`rclone serve webdav` on the machine itself,
`rclone mount` with `--tpslimit 10` and `--vfs-cache-mode writes` (some cases `full`,
one `off`),
and a round trip of 90 ms added by `netem`.
The upload rate was capped with `--bwlimit`,
and `nft` counted every byte the mount sent to the server.
No cloud account was used.

The writes were made by the real `MusicFolderLibrary` of `truepeak-core`,
driven by a small program that stands for the app:
it records one level at a time at a set pace and writes after every 16,
32 or 500 levels.
Its cache folder does what `desktop_cache_folder.rs` does.
The player itself did not run,
nothing was decoded,
and Android's document provider was not in the path.
The libraries were invented,
with paths of 55 bytes:
2,000,
100,000 and a million songs,
all but 500 already measured,
so the files had 0.4,
16.7 and 166 MB.
A record of a song that is only listed takes 105 bytes,
the record with its level 166 more bytes of the file.

### 500 songs measured

Sent from the mount to the server,
until the last upload ended.

At 10 songs a second (a write every 1.6 or 3.2 s),
and in every run that wrote once at the end:
one upload,
of the whole file,
after the measuring:
0.4,
16.7 and 166 MB.
rclone waits 5 s after a file is closed before it uploads it,
and the next write came sooner.

At 2 songs a second:

- **2,000 facts:**
  every upload finished.
  A write every 16 songs made 31 uploads and 10.7 MB,
  every 32 songs 16 uploads and 5.6 MB,
  at 10 and at 50 Mbit/s alike.
- **100,000 facts,
  every 32 songs:**
  at 50 Mbit/s 15 uploads finished and 1 was cancelled,
  263 MB.
  At 10 Mbit/s 15 were cancelled and only the last one finished,
  250 MB.
- **100,000 facts,
  every 16 songs:**
  30 cancelled and 1 finished at both rates,
  175 MB at 10 Mbit/s and 247 MB at 50.
- **A million facts,
  every 32 songs:**
  15 cancelled and 1 finished,
  403 MB at 10 Mbit/s and 895 MB at 50.
- **A million facts,
  every 16 songs:**
  29 cancelled and 1 finished,
  327 MB at 10 Mbit/s and 388 MB at 50.

At 0.5 songs a second,
every 32 songs:
100,000 facts sent 16 whole files (266 MB) at both rates;
a million facts sent 15 whole files (2.6 GB) at 50 Mbit/s,
and at 10 Mbit/s cancelled 15 of 16 and still sent 1.2 GB.

The next write cancels an upload that is still running,
as soon as the file is changed
([rclone's write-back](https://github.com/rclone/rclone/blob/v1.76.1/vfs/vfscache/writeback/writeback.go#L259-L283)),
and what was sent by then is thrown away.
`--vfs-cache-mode full` gave the same numbers as `writes`.
A write itself took at most 3.2 s.

With `--vfs-cache-mode off`,
rclone's default,
every one of the 16 writes failed with "Input/output error":
the mount cannot add to a file.
[The plan of the cache](../../../doc/planning/music-player-cache-in-the-music-folder.md)
says such a file is written anew instead;
`truepeak-core` does not do that.

## What a first measuring costs

For a library whose levels are not known yet,
the file starts at 105 bytes a song,
from the first walk,
and ends at 271:
10.5 to 27 MB for 100,000 songs,
105 to 271 MB for a million.
The totals below are computed from the measured runs
(the bytes sent per write,
or the whole file where uploads finished,
times the number of writes).
They are estimates,
not runs of that length.

Who meets which of these:

- The desktop writes the walk's facts and then once when measuring ends:
  two uploads,
  about 0.4 GB for a million songs and 38 MB for 100,000,
  plus one for each rescan or quit in between.
  This is the program that runs on an `rclone mount` or beside a sync client.
- The phone writes after every batch.
  It reaches a cloud drive only through a cloud app's document provider
  or through an app that syncs a folder of the phone,
  and what either of them sends is unknown.
  The figures below are what it would pay where the drive behaved as `rclone mount` does.
- A million songs do not fit the phone app today
  ([the plan for a million tracks](plan-a-million-tracks-on-android.md)).

How fast songs are measured decides everything.
On the owner's Pixel 6,
from the phone's own storage,
the sweep first did about 130 songs a minute,
some 2 a second
([the sweep's benchmark](../android-app/DECISION.peak-sweep-parallelism.md)),
and 483 to 588 a minute,
8 to 10 a second,
once it read only windows of long songs
([the sweep's handover](../android-app/HANDOVER.peak-sweep-optimization.md)).
At the newer pace a write comes every 3 to 4 s and one upload follows the end.
The slower rates below stand for songs that have to come down from a drive first,
or a hot or slower phone;
nobody has measured either on a cloud folder.

### Phone's service, a write every 32 songs

100,000 songs:

- At 2 a second (14 hours of measuring):
  about 46 GB at 10 Mbit/s,
  the link busy 10 hours;
  about 59 GB at 50 Mbit/s,
  busy under 3 hours.
- At 0.5 a second (2.3 days):
  about 59 GB at either rate,
  one whole file for each of the 3,125 writes.

A million songs:

- At 2 a second (5.8 days):
  about 0.5 TB at 10 Mbit/s,
  the link busy some 110 of 139 hours;
  about 1.5 TB at 50 Mbit/s,
  busy some 70 hours.
  No upload finishes before the measuring does.
- At 0.5 a second (23 days):
  about 2.3 TB at 10 Mbit/s,
  busy some 500 of 556 hours,
  none finishing;
  about 5.9 TB at 50 Mbit/s,
  busy some 260 hours.

The background check writes every 16 songs.
At 2 a second that is about 32 GB (10 Mbit/s) or 46 GB (50) for 100,000 songs,
and about 0.3 or 0.45 TB for a million,
with no upload finishing before the end:
less traffic than with 32,
because each upload is cut off sooner.

Above some 6 songs a second with a write every 32,
the writes are under 5 s apart and one upload follows the end:
27 MB or 271 MB,
4 minutes at 10 Mbit/s for the million.
The desktop does the same at any pace.

## The sync clients

These keep a folder on the computer and send what changes in it,
which is not what `rclone mount` does.

- **Google Drive for desktop:**
  announced in January 2025 that it uploads only the changed parts of edited large files
  ([Workspace's weekly recap, in its Portuguese translation](https://workspaceupdates-pt.googleblog.com/2025/01/resumo-semanal-do-blog-google-workspace_16.html):
  "uploads diferenciais").
  From which size and in parts of which size:
  unknown.
- **OneDrive:**
  differential sync for all file types,
  said under the heading for work or school accounts
  ([restrictions and limitations](https://support.microsoft.com/en-us/onedrive/restrictions-and-limitations-in-onedrive-and-sharepoint)).
  For personal accounts the page says nothing:
  unknown.
- **Dropbox:**
  cuts files into blocks of 4 MB and uploads the blocks its servers lack
  ([its own article of 2014](https://dropbox.tech/infrastructure/streaming-file-synchronization)).
  An added record changes the last block,
  so each write would send up to 4 MB.
  Whether this holds unchanged today:
  unknown.
- **iCloud Drive:**
  no statement of Apple's about it was found:
  unknown.
- **What any of them does with a file that changes while it is uploading:**
  unknown.

So of these,
`rclone mount` is the one shown to send the whole file.
The other device still has to fetch a changed facts file to take anything over,
and whether a client fetches only parts is unknown for all of them.

## Ways out

The numbers for a million songs below are computed,
not measured:
32 levels a write,
2 songs a second,
a file that grows from 105 MB to 271 MB.
None changes where the cache lies,
who writes which file
or that all devices' files are read.

### G: wait the longer the larger the file is (recommended)

- How:
  after a write of the file,
  the next one is due when ten times as long has passed as a link of 10 Mbit/s needs for the whole file,
  and at once when measuring ends or pauses,
  the folder is left or the player quits.
  So a drive that sends whole files keeps such a link busy for a tenth of the time.
  The tenth and the 10 Mbit/s are choices.
- The wait,
  computed:
  2 s at 1,000 songs,
  22 s at 10,000,
  under 4 minutes at 100,000 and at most 36 minutes at a million.
- In the folder,
  a start,
  two devices,
  a late or lost file:
  as today.
- Cost:
  one rule in `truepeak-core` that says when a write is due,
  asked by both apps after each measured song;
  it replaces Android's `FLUSH_BATCH` and the desktop's write at the end only.
- Uploaded:
  about 6 GB for 100,000 songs and 62 GB for a million at 2 songs a second,
  which is 62 kB a song.
  Measuring a song from a cloud drive brings the song itself down first,
  and that is megabytes.
- Gives up:
  a player that is killed loses what it measured since the last write.

### A: write when the file has grown by a share

- How:
  a write is due when the waiting records are at least a quarter of the file,
  and at once when measuring ends or pauses,
  the folder is left or the player quits.
  Until then each level is added to a journal in the app's own folder,
  which the next start reads and empties.
- In the folder:
  what is there today.
  One facts file per device.
- A start reads:
  what it reads today,
  and the journal.
- Two devices:
  as today.
  The other device sees new levels later.
- A file late or lost:
  as today:
  a lost own file is written whole from memory at the next write.
- Cost:
  the rule of when a write is due and the journal in `truepeak-core`,
  which both apps share;
  in each app,
  saying whether a call is one of the batches or a forced one.
  Android's `FLUSH_BATCH` stays as the rhythm of the journal.
- Uploaded:
  about 5 writes of the whole file while a million songs are measured,
  about 1 GB after the first walk's own 105 MB.
  With a tenth as the share,
  about 10 writes and 1.8 GB.
- Gives up:
  at 2 songs a second the steps of a million-song file are one to two days of measuring each,
  which no other device sees.
  A time limit beside the share bounds that and costs more:
  one write an hour comes to about 26 GB for the million.

### F: write only when measuring ends or pauses

The desktop's way,
given to Android as well,
with the same journal.

- In the folder,
  a start,
  two devices,
  a late or lost file:
  as in A.
- Cost:
  as A,
  without the rule about shares.
- Uploaded:
  the file once or a few times,
  about 0.3 GB.
- Gives up:
  for days nothing of a first measuring reaches the folder.
  Another device measures the same songs again.

### D: every batch in a file of its own, merged in tiers

- How:
  a write makes a new file that is never changed.
  Two files of about the same size are merged into one and deleted,
  as the digits of a binary counter carry.
- In the folder:
  up to about 15 facts files per device.
  **This needs more than one file per device,
  which the owner has to decide.**
- A start reads:
  all of them,
  its own and the other devices'.
- Two devices:
  each merges only its own files.
- A file late or lost:
  a merged file that arrives before its parts are deleted repeats records,
  which the reader already settles by taking the later one;
  a lost file costs only its records.
- Cost:
  file names,
  opening,
  the take-over of other devices' files
  (today it reads only the highest-numbered file of each device),
  the deletion of older files and the notes about what was taken over,
  all in `truepeak-core`;
  both apps' cache folders stay.
- Uploaded:
  each record about 16 times,
  about 3 GB,
  in some 31,000 small uploads.

### B: close the file at a size and begin a new one

- How:
  the file being added to is closed at 1 MB and never changed again;
  the closed ones are joined when measuring ends.
- In the folder:
  one file per MB until they are joined,
  some 170 for a million songs.
  **More than one file per device.**
- A start reads:
  all of them,
  and a cloud drive that lets one request through each 100 ms needs 17 seconds for 170 files before the first byte.
- Two devices,
  a late or lost file:
  as in D.
- Cost:
  as D without the merging rule,
  plus the joining.
- Uploaded:
  about 16 GB plus the joined file.
  At 4 MB a segment,
  about 62 GB and a quarter of the files.

### C: a small file of what is new beside the large one

- How:
  the large file is left alone;
  a second file takes the new records and is written again at each write.
  When it reaches a size,
  here about 1.4 MB,
  it is added to the large one.
- In the folder:
  two facts files per device.
  **More than one file per device.**
- A start reads:
  both.
- Two devices:
  as today,
  each with its two.
- A file late or lost:
  a small file that arrives before the large one it belongs to is still valid,
  because each record stands for itself.
- Cost:
  less than D:
  opening and take-over read two named files.
- Uploaded:
  about 44 GB.

### Looked at and set aside

- **Leave the player and set the drive.**
  `rclone mount` with `--vfs-write-back 1h` puts an upload off as long as writes keep coming
  ([write-back](https://rclone.org/commands/rclone_mount/#vfs-file-caching),
  [its code](https://github.com/rclone/rclone/blob/v1.76.1/vfs/vfscache/writeback/writeback.go#L259-L283)).
  Read,
  not measured.
  It helps only somebody who knows of it,
  and no sync client is known to have such a setting.
- **Act differently on a cloud drive only.**
  An rclone mount can be seen in the Linux mount table;
  a folder that a sync client keeps looks like any other folder,
  so A is meant for every folder.
- **Smaller records.**
  Shorter records divide every number here by a constant and leave the growth as it is.
- **The cache outside the music folder on such a drive.**
  Against the decision that it lies in the music folder when that can be written.

## Ranking

G > A > F > D > B > C.

- G before A:
  A uploads about 1 GB where G uploads 62,
  but needs a journal outside the music folder,
  with its own reading at each start and its own ways to fail,
  and shows other devices nothing for one to two days,
  where G shows it within 36 minutes.
- A before F:
  F uploads under 1 GB less and keeps everything from other devices for the whole measuring;
  A bounds that for the same code.
- F before D:
  D keeps other devices current and uploads ten times as much,
  needs a decision on the files per device and changes how files are read and taken over.
- D before B:
  D uploads a fifth and keeps the number of files small,
  where B's start has to read some 170.
- B before C:
  B uploads about a third of what C does.
  C is the smaller change and keeps two files,
  so this pair turns round if a start's reads count for more than the upload.

## Questions for the owner

None for way G.
These come back if A,
F or D is taken instead.

1. **How old may the facts in the music folder be while a long measuring runs?**
   A quarter of the file as the share means one to two days at a million songs and 2 a second;
   a time limit on top costs about 26 GB of upload there for one write an hour.
2. **May levels that are not yet in the folder wait in the app's own folder?**
   The cache lies in the music folder when that can be written;
   A and F keep a journal of the waiting part outside it until the next write.
3. **Is more than one file per device open?**
   Only if the answer to the first is that other devices must be current:
   then D is the way.

## Not measured

- The player itself on a mount,
  and either app's pace of measuring from a cloud drive.
- Android:
  no document provider of a cloud app was tried.
- Any sync client.
- The ways out:
  their numbers are arithmetic.
