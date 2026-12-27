# The facts file on a cloud drive

What the player costs a drive that only knows whole files
while it measures the levels of a large library,
and what both apps do about it.
The file is each device's facts file in the hidden folder of the music folder,
which holds facts and levels
([the cache in the music folder](../../../doc/planning/music-player-cache-in-the-music-folder.md)).

## In short

- Both apps write the facts file while they measure,
  and wait the longer between two writes the larger the file is,
  never less than half a minute
  (the way the plan called G).
  One file per device stays,
  with no second place for levels.
- A write is also due when more than 32,768 levels wait since the last successful write,
  unless that write was refused.
  That bounds the levels held in memory on a fast measuring run,
  and what a crash or a kill loses there.
- A player that is killed,
  or a computer that loses its power,
  loses what was measured since the last write:
  at most that waiting limit on fast measuring,
  and the time rule's window on a slow drive,
  whichever is smaller;
  with the half-minute floor a killed player loses at most the songs of half a minute,
  which are measured again.
  So does a quit on a drive that does not answer.
- With `rclone mount` nothing is sent in parts:
  every upload is the whole facts file.
  Under this rule a link of 10 Mbit/s is busy with it about a tenth of the time.
- The sync clients of Google Drive,
  OneDrive for work or school and Dropbox say they send only changed parts.

## When the player writes

The rule stands in `truepeak-core/src/music_folder_library/when_a_write_is_due.rs`,
and both apps follow it:
the desktop's library worker and Android's folder owner ask after each measured song they record,
and write on their own thread,
so neither measuring nor a click waits.
While a write waits on a silent drive,
no second one queues behind it,
because the wait starts when a write ends.

- After a write,
  the next is due when ten times as long has passed as a link of 10 Mbit/s needs for the whole file,
  and never sooner than half a minute.
  The tenth,
  the 10 Mbit/s and the half minute are choices.
  Computed without the floor,
  at 271 bytes a measured song:
  2 s at 1,000 songs,
  22 s at 10,000,
  under 4 minutes at 100,000 and 36 minutes at a million;
  the floor holds the first two at half a minute.
  This is **written by Claude**:
  the half-minute floor comes from the owner's Pixel 6 measurement
  (`/home/user/temp/agent/music-player-start-level-integration-2026-12-22/keep/phone-2026-12-25/measure-9.out`):
  with one measuring thread 42 songs a minute and 70 scans a minute with Android's media service at 76% of a core;
  with four threads 113 songs a minute and 76 scans a minute at 114% of a core.
  A scan costs about half a second of a core,
  so eight scans every six seconds take about 56% of a core for nothing,
  and one scan a write leaves about 7%.
  One append now opens the file once and closes it once,
  and the floor keeps small libraries from asking for that scan more often than every half minute.
- A write is also due when more than 32,768 levels wait,
  unless the last write was refused;
  then the 5-minute wait below holds it.
  32,768 is a choice from measurements:
  a waiting level holds 378 bytes in one run and 368 in a repeat in Android's Java heap
  (`WaitingLevelsHeapTest`,
  2026-12-25 on a rented machine,
  JVM histogram),
  so the bound is about 12 MB on a phone;
  at 12,000 to 16,000 songs a minute that is one write every 2 to 3 minutes on fast storage.
  One write at a million songs appends only the waiting records.
  Measured 2026-12-25 in the in-memory test folder (`waiting_levels_write_tests`):
  onto a file of a million songs,
  16,384,
  32,768 and 131,072 waiting levels asked for
  1 opening for reading,
  1 opening for appending,
  0 new files,
  3 reads of 524,340 bytes (the 12-byte start and two tail frames),
  2,425,088,
  4,850,176 or 19,402,752 bytes in 3,
  5 or 19 writes,
  and 1 sync;
  those records have 52-byte paths and no content id.
  The records are gathered into pieces of 1 MiB,
  the most one request carries on Linux to a file system that runs as a program
  (Android's shared storage,
  many USB sticks,
  network mounts);
  one by one they had been one write for each level.
  The processor time of one write grew 3.95 times for four times the levels
  (32,768:
  40 to 44 ms;
  131,072:
  162 to 165 ms).
  The plan's 271 bytes a measured song stays the wait rule's estimate.
  On Android's side of the same write (`OwnerWriteCostTest`),
  applying 16,384 and 65,536 written levels in 512-row answers
  asked the facade for a track address 49,152 and 196,608 times (three a row),
  reported every row changed once,
  and took 193 to 263 ms and 714 to 770 ms (3.7 times for four times the rows);
  nothing walked all waiting levels in a run.
  A cloud drive at 2 songs a second reaches the time rule first:
  32,768 levels would take 4.5 hours there,
  while the time wait is shorter.
- A level measured when nothing was written since the folder was opened,
  or longer ago than the wait,
  is written at once.
- On Android,
  a write's answer releases the written levels from
  `MusicFolderKnownLevels.local` and `MusicFolderMeasuring.unwritten` at once.
  In the trial at a million songs a pending facts note appeared at 18:31 and still stood
  when the app crashed at 18:39,
  eight minutes later,
  at 285,561 of 900,000 songs with its 256 MB heap;
  the Java heap did not fall after the note appeared.
  The log had no line of the write,
  so what it was doing is not known.
  With the count bound,
  a crash or a kill loses at most 32,768 levels on fast measuring,
  about 12 MB on a phone and one append's worth of file bytes.
- After a write the folder refused,
  the next one by this rule waits at least 5 minutes.
- The end of a measuring run,
  a pause on Android,
  a leaving of the app,
  a folder left,
  a rescan and a quit write at once.

One write,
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
   write a whole new file beside it,
   read it back and give it the next number,
   then delete the old one.

Where the folder refuses the addition with "operation not permitted",
"input/output error" or "illegal seek",
which is how a mount that only takes whole files answers,
the whole new file is written instead,
with nothing read through the handle it is written by:
it is read back once closed,
and only then does the old one go.
The library remembers this until the folder is closed.
Where that fails too,
the levels go into the private cache as for any refused write.
A full drive or a drive that left is not tried a second way.
Checked on 2026-12-24 against rclone 1.76.1 with its default `--vfs-cache-mode off`,
on a mount of a folder of this computer,
with the desktop's library worker:
the look's write and three measured songs ended in one facts file that a new opening read three levels from.

Android writes through the descriptor its document provider opens with mode `rw`
(`MusicFolderProviderStore.kt`),
the desktop through `std::fs` (`desktop_cache_folder.rs`).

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
says such a file is written anew instead,
which `truepeak-core` did not do when this was measured and does now.

## What a first measuring costs

For a library whose levels are not known yet,
the file starts at 105 bytes a song,
from the first walk,
and ends at 271:
10.5 to 27 MB for 100,000 songs,
105 to 271 MB for a million.

Under the rule above,
where each write sends the whole file,
measuring at 2 songs a second uploads about 6 GB for 100,000 songs and 62 GB for a million,
which is 62 kB a song.
These are computed,
not measured.
Measuring a song from a cloud drive brings the song itself down first,
and that is megabytes.

The totals that follow are what a write after every batch of songs would pay,
which is how Android wrote before this rule.
They are computed from the measured runs
(the bytes sent per write,
or the whole file where uploads finished,
times the number of writes),
and are estimates,
not runs of that length.
A million songs do not fit the phone app
([the plan for a million tracks](plan-a-million-tracks-on-android.md)).
What a cloud app's document provider on a phone sends of such writes is unknown,
and nobody has reported meeting this.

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

### A write every 32 songs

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

The background check wrote every 16 songs.
At 2 a second that is about 32 GB (10 Mbit/s) or 46 GB (50) for 100,000 songs,
and about 0.3 or 0.45 TB for a million,
with no upload finishing before the end:
less traffic than with 32,
because each upload is cut off sooner.

Above some 6 songs a second with a write every 32,
the writes are under 5 s apart and one upload follows the end:
27 MB or 271 MB,
4 minutes at 10 Mbit/s for the million.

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

## Not measured

- The player under this rule on a mount over a slow link,
  and either app's pace of measuring from a cloud drive.
- Android:
  no document provider of a cloud app was tried,
  nor which error one answers where it takes no additions.
- Any sync client.
