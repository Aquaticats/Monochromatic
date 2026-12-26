# Android: holding a list of a million tracks

The design and its measurements.
The project supports libraries of about a million tracks,
on phones too ([decisions](decisions.md)).
The app holds a million songs over restarts;
the newest figures are under "In the running app:
a first start,
five restarts and a rescan".
"What the app holds today" and the designs describe the state before the packed list.

## Recommendation

Hold the list as a few large arrays in Kotlin (a **packed list**),
make a `Track` only when somebody asks for one,
do not store what can be derived (the track's address),
and give the media session a window of the queue.
Do not set `largeHeap`.

## What the app holds today

The phone gives an app 256 MB of Java heap,
or 512 MB with `largeHeap`,
on a 6 GB phone by [Android's own configuration][heap-config] (read from source,
not from a device).

Bytes a track,
counted on a computer's JVM with Robolectric at invented libraries,
by `MillionTrackListProbeTest`:

- The list,
  its addresses,
  signatures,
  scan metadata,
  derived lists and measured levels:
  682 at a million,
  599 at 10,000.
- The media session's rows,
  only while the queue holds them:
  about 813 more,
  when shuffle is over the whole library.
  (Counted at 100,000 tracks by an earlier probe of the same kind,
  not by this test.)
- The native search index,
  outside the Java heap:
  122 (`search-core/tests/million_track_index_bytes.rs`).

So 256 MB ends at about 390,000 tracks,
and at about 180,000 with shuffle over all.
`largeHeap` alone would move those to about 790,000 and 360,000.
These are computed from the counts,
not observed,
and leave out what the rest of the app holds.

### Who uses the list, and how

- **By index,
  on the main thread**:
  a row on the screen,
  the playing track,
  the queue (`Queue`,
  whose order and page scope are `List<Int>`,
  about 20 bytes a number).
- **By address,
  on the main thread**:
  `uris.indexOf` finds a track again,
  at `PlayerController` and its callers.
  It reads the whole list:
  18 to 63 ms at a million in the probe.
- **All at once,
  on a worker**:
  `buildLibrary` and `LibraryIngest` for every scan batch,
  the sorts in each source,
  `paginate`,
  the search index's intake,
  `PeakSweep` (which builds a second `BuiltLibrary`).
- **All at once,
  as new objects**:
  `PlayerController.libraryTracks()`,
  asked by `PlaybackService`,
  `PlayerHost` and `FolderPlaceRestore`.
- **By address as a map key**:
  `TrackSignatures`,
  `TrackCacheMetadata`,
  `MusicFolderKnownLevels`.
  No address can stop being a string while these are keyed by it.
- **By path**:
  pages,
  the folder rail,
  the search index,
  the music folder's file.

The native library already holds facts compactly
(`truepeak-core/src/facts_of_a_library/store.rs`:
a folder once,
names in one block,
a `TrackFact` made when asked),
and the search index holds every path.

## Designs

### A: packed list in Kotlin (recommended)

Folder paths once and file names once as UTF-8 bytes,
one array for each fact,
an `IntArray` for the order and one for each page.
An address follows from the granted tree and the path
(phone storage),
from the volume and media ID (the whole-device listing),
or from a stored document ID (other providers).
Byte order of UTF-8 is code point order,
the order the app already sorts by,
so sorting reads bytes and finding a path is a binary search.

- Heap:
  92 bytes a track at a million,
  117 at 10,000 (counted).
  It leaves out a second time value and a finer length if those cannot be derived,
  at most 12 bytes.
- A row:
  decode and encode on demand.
  A screen needs only names;
  an address is needed on a tap.
- Search over all:
  unchanged,
  the native index.
  Its intake should be fed in batches from the block,
  so that a million strings never exist at once.
- Sort,
  additions,
  finding a track:
  faster,
  see the times.
- Restart:
  the listing is read as today and packed.
  Saving the block to one encrypted file is a later,
  separate choice.
- Code:
  28 files name `List<Track>`;
  `PackedTracks` can be one (`AbstractList<Track>`),
  so they keep compiling and change step by step.
  `PlayerController` has 34 lines using `uris`,
  and 14 lines of the app call `uris.indexOf`.
- Cons:
  paths exist twice (Kotlin and the search index),
  and the heap limit still applies.

### B: the list held by the native library, read by index

The same columns in Rust,
sharing the search index's paths.

- Heap:
  order and pages only,
  about 8 bytes a track.
  Native memory about 40 bytes a track less than A with its index,
  because names are held once.
  Computed,
  not prototyped.
- A row:
  one crossing into Rust.
  10,000 trivial crossings took 1.2 to 2.9 ms;
  a crossing that returns a string was not timed.
- Search:
  as A.
  Sort and additions:
  in Rust,
  one copy.
- Restart:
  as A.
- Code:
  the 28 files of A,
  and every listing source hands its rows across,
  the list is tied to the index's replacement of a library,
  and every Kotlin test of the list needs the host library.

### C: only the page and its surroundings in memory

The rest in a private file.

- Heap:
  close to nothing for the list,
  but finding a track,
  merging a batch and the queue's order need offsets in memory or a read for each step.
- A row:
  a disk read,
  on the main thread or behind a placeholder row.
  That is a change people with 10,000 tracks would see.
- Search:
  the native index still holds every path,
  so memory falls by at most what A holds.
- Restart:
  the best,
  if the file is trusted until the scan answers.
- It writes paths to disk,
  which must be encrypted like the app's cache,
  so one row means decrypting a block.
- Ruled out by the row cost and by saving less than it seems.
  Not prototyped.

### Today's list with `largeHeap`

No code change,
and still short of a million by the counts.
Ruled out.

Ranking:
B > A on memory
(one copy of each path,
no Java heap limit),
and they are equal in what a person sees.
A is recommended because its bytes and times are measured and it meets a million with room,
while B's lead is computed;
the owner may prefer B,
and the steps that replace `uris` and the maps by index lookups serve both.
A > C
because every row and every lookup of C waits on a disk.
C > today with `largeHeap`
because C reaches a million at all.

## With and without `largeHeap`

For A and B it changes nothing a person can see up to a million.
It would move A's end from about two and a half million to about five
(computed at 100 bytes a track,
without the rest of the app).
C needs it less still.

## What 10,000 tracks notice

- **A**:
  nothing.
  Listing takes about as long as today,
  sorting and adding are as fast or faster,
  finding one track takes under 0.3 ms,
  the list takes about 1 MB instead of 6,
  and a screen of rows costs under 25 µs instead of about 2.
- **B**:
  by the same reasoning nothing;
  not measured.
- **C**:
  rows that wait for the disk,
  or placeholders.
- **`largeHeap`**:
  nothing visible.
- **The window**:
  nothing on the device's own screens.
  An app using Media3's controller would see 1,000 entries of a longer queue.

## Times

The app's own classes,
one run of the probe on 2026-12-24,
three rounds,
today and packed taking turns,
on a computer's JVM (Robolectric,
serial collector).
A phone is slower;
read the ratios.
The first round of a kind includes the JIT warming up.
Building makes each row's address and the pages on both sides;
today's side makes each `Track`,
its signatures,
scan metadata and levels too.

At 1,000,000 tracks:

- Build from a listing in path order:
  today 5.8 to 7.9 s,
  packed 3.2 to 4.0 s.
- Full sort:
  today 1.9 to 2.6 s,
  packed 25 to 27 ms for rows in path order
  and 0.31 to 0.46 s for shuffled rows.
- Add 4,096 found tracks,
  pages made again:
  today 140 to 400 ms,
  packed 154 to 401 ms.
- 1,000 screens of 20 rows:
  today 2.1 to 3.9 ms,
  packed 13 to 19 ms.
- Find one track again:
  today 27 to 75 ms,
  packed 0.16 to 0.22 ms.

At 10,000 tracks:

- Build from a listing in path order:
  today 23 to 31 ms,
  packed 26 to 30 ms.
  Making the addresses is most of both.
- Full sort:
  today 3.4 to 23 ms,
  packed 0.3 to 1.0 ms for rows in path order
  and 1.4 to 8.5 ms for shuffled rows.
- Add 4,096:
  today 6.7 to 15 ms,
  packed 5.8 to 9.7 ms.
- 1,000 screens of 20 rows:
  today 1.9 to 2.1 ms,
  packed 16 to 19 ms.
- Find one track again:
  today 0.09 to 0.16 ms,
  packed 0.15 to 0.28 ms.

At 10,000 tracks making rows and finding one are slower:
under 25 µs for a screen and under 0.3 ms for a find,
where a frame lasts 16 ms.
The probe's packed rows make the address too,
which drawing a row does not need.

The probe's search timings are not used:
the host library is a debug build.

The bytes a track in this plan's comparison of designs were taken from a packed prototype,
which is deleted.
The app's own list with its pages takes 100 bytes a track at 10,000 and 94 at a million
(today 577 and 658).
The probe measures that list and those pages.
It is `MillionTrackListProbeTest.kt` in `android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/millionlist/`,
and holds neither signatures nor scan metadata beside the packed list.
To run it,
set `MUSIC_PLAYER_MILLION_PROBE` to a results file
and run the `MillionTrackListProbeTest` unit test.

## largeHeap

[Android's documentation][large-heap]:
"Most apps don't need this and instead focus on reducing their overall memory usage",
and it "doesn't guarantee a fixed increase in available memory".
It applies to every process of the app.
In the source,
`ActivityThread` calls `VMRuntime.clearGrowthLimit()` for such an app:
the heap may grow to the large size,
and nothing else is given.
A process that holds more while in the background [is more likely to be ended][cached].
With a packed list it buys nothing a million tracks need.

## The media session

### What reads the queue today

- **The system notification,
  lock screen,
  Bluetooth,
  car and watch** read the platform session.
  They get **no queue**:
  `PlatformSessionCallback` takes the timeline read from the notification controller,
  and Media3 turns the platform queue on only when that controller has it ([`isQueueEnabled`][legacy-stub]).
  They get the current track,
  its title and artist,
  and the buttons.
- **An app that connects with Media3's own controller** gets the whole queue.
- The app has a `MediaSessionService` and no library service,
  so a car cannot browse it.

### What Media3 and binder allow

- One binder transaction shares [a buffer of 1 MB][binder],
  so a long list cannot go in one piece.
- It does not have to:
  Media3 hands the timeline over in pieces ([`BundleListRetriever`][retriever]),
  and the platform queue is sent in slices ([`ParceledListSlice`][legacy-stub]).
- Android's advice for an unbounded queue is [a sliding window][set-queue].
- So nothing forbids the whole queue;
  its cost is memory and time.
  For each queued track the app holds a row,
  Media3 a window and a map entry,
  and every other reader a copy.

### What a window changes

Only an app using Media3's controller would see a difference:
it would see,
say,
1,000 entries around the playing track instead of all,
and could jump only among those.
Next,
previous,
shuffle and repeat are decided inside the app and stay as they are.
The notification,
car,
watch and headset show what they show today.
The window costs under 1 MB of rows
where the whole queue of a million costs about 813 MB.

### What the owner decided

Other apps that control the player see up to 1,000 tracks around the one playing when the queue is longer;
a queue of 1,000 or fewer is handed over whole
([D169](decisions.md#d169-other-apps-on-android-see-a-part-of-a-long-queue-2026-12-24t200315-0500)).

## Steps

In this order.
Each is under an hour and leaves the app working.
Until step 13 the ceiling in `TrackHeapTest` is what shows progress;
lower it in the step that earns it,
and show once that it fails without the change.

Every step also runs the probe's 10,000 case:
no time there may get worse,
except making rows.

1. **Queue numbers in `IntArray`** (order,
   page scope):
   20 bytes a number to 4.
   Check:
   `QueueTest` unchanged and passing;
   a heap count of a shuffle over a million.
2. **`PackedTracks` in the app's source**,
   not yet used:
   columns,
   addresses of the three kinds.
   Check:
   every row equals the `Track` it was built from,
   with `é`,
   `%`,
   `#` and root files;
   at most 100 bytes a track at 100,000.
3. **Pages and order as index arrays**,
   a `PageEntry` made when asked,
   since a library under one top folder has one page of every track.
   Check:
   the same pages as `paginate` on random names,
   letter pages included.
4. **Find a track through the list** (binary search or an index by address) in place of every `uris.indexOf`.
   Check:
   a list that counts rows made shows that finding makes none.
5. **Feed the search index in batches** from the list and drop the address list in `SearchService`.
   Check:
   search tests;
   no list of all paths is made.
6. **The folder walk writes into the builder**.
   Check:
   its source tests;
   ceiling down by the walk's list.
7. **The media index and the whole-device listing write into the builder**.
   Check:
   their source tests.
8. **Scan batches merge the order** in `LibraryIngest`,
   appending to one list and never building a second.
   Check:
   `LibraryIngestTest`;
   an added batch of 4,096 into a million makes no row.
9. **Signatures read from the columns** (done):
   the map is gone,
   63 bytes a song in the dumps under "What Android's own runtime counts".
   Check:
   `TrackSignatures` tests;
   ceiling down about 70 bytes.
10. **Scan metadata derived from the columns** (done):
    the map is gone,
    119 bytes a song in the same dumps.
    Check:
    the fingerprint tests;
    ceiling down about 150 bytes.
11. **Known levels in the columns**.
    Check:
    `MusicFolderKnownLevels` tests;
    ceiling down about 70 bytes.
12. **Callers of `libraryTracks()`,
    `PlayerHost`'s `pageTracks`,
    `PeakSweep` and the folder walk's differences read the one list** (done):
    walk the sorted runs instead of making sets of all addresses.

    - Rust hands the kept list to Kotlin in runs of 512 rows
      (`OPENED_ROWS_AT_ONCE` in `rust/src/music_folder_library_events.rs`),
      one run to an event,
      with `moreFollows` saying whether another comes.
    - A kept list read while no list is installed puts its levels into the columns of its own rows,
      not into a map by address.
    - A kept list that names just the installed songs with their sizes and times builds no list of its own:
      the installed list is the answer,
      and rows nothing was read of take the file's sizes and times where they stand.
    - A run no listing has named keeps its levels and lengths,
      not its paths and facts.
    - The first walk over a list shown from the held list fills that list's rows,
      which know the walk's storage unit,
      instead of adding a second row for every song.
    - The sweep compares its listing of the media index with the app's list row by row
      and builds nothing while they are the same.

13. **The whole chain at a million** (done):
    `MillionSongsHeapTest` lists,
    installs,
    feeds Search,
    shuffles over all,
    reads the kept list,
    walks,
    measures,
    rescans,
    and then takes in a second list of a million different songs while the first still plays.
    Its ceilings are taken from the run.
    Counted on a JVM with a computer's object layout,
    in bytes a song:

    - At rest,
      everything read: 100.
    - Highest with one list installed:
      106,
      a measuring begun.
    - A second list of other songs beside the first:
      183,
      and 187 once it is installed.
      A change of folder needs the same.
    - A list that changed makes the sweep,
      or the reading of the kept list,
      build a second one,
      about 90 more.

    At 100,000 songs `FolderStartHeapTest` counts 185 while the media index is listed beside a kept list
    that was read first,
    the one order of a start that holds two lists.

    Not counted:
    the app's own heap without a library,
    garbage not yet collected,
    and the folder pane,
    which holds composed only the names near the view
    (see "The folder pane").
    Nothing was counted on a phone.

14. ~~**Window of the queue**~~ (done,
    D169):
    `core/QueuePart.kt` says which part of the queue gets rows,
    at most 1,000 around the shown song,
    and `BrainPlayer` moves a row a controller names to its place in the queue.
    Check:
    `QueuePartTest`,
    `QueuePartControllerTest`
    and `MillionSongsHeapTest.aQueueOfAMillionIsPublishedAsItsPart`.

15. **The open page is made row by row** (done):
    the places of a page's rows and headings are laid out when the library is built,
    a row is made when the list asks for it,
    and choosing a page copies no number for each track.
    Check:
    `PageChangeCostTest` allocates the same for a page of 1,000 tracks and one of 20,000,
    and `PageRowsTest` shows the rows the folder index gives.
    `PageChangeProbeTest` measures 100 to 1,000,000 when `MUSIC_PLAYER_PAGE_PROBE` names a results file.

## What Android's own runtime counts

Counted on 2026-12-24 on an emulator (Android 17,
x86_64),
not on a phone,
in a debug build,
from heap dumps taken after a forced collection (`am dumpheap -g`).
One dump a state,
so the run-to-run spread is not known.
"Before" is main at `3999db37551`,
"after" is main at `43211007226`,
where steps 9 and 10 had landed
(with whatever else landed between them).
The songs are invented and named as `TrackHeapTest` names them,
twelve to an album and a hundred and twenty to a top folder,
all under the letter A,
in `Music/Five` (5,000) and `Music/Twenty` (20,000).

The states:

- **Chosen**:
  the folder was just chosen,
  the list is whole and the levels are being measured.
- **At rest**:
  after a restart,
  every level measured,
  half a minute or more after the folder walk and the sweep had answered.
- **Measuring**:
  after a restart,
  about twenty seconds into the sweep of the songs still unmeasured
  (17,824 before and 19,758 after,
  so the two are not quite alike).

### Who holds how much

Bytes a song at 20,000 songs,
objects the app's process can still reach (the zygote's heap left out).

```text
# package/music-player/design/plan-a-million-tracks-on-android.md
holder                                             chosen       at rest      measuring
                                                before after  before after  before after
songs' addresses as strings (200 bytes each)       201   404     204   400     204   603
packed list: columns, order, names                 186   186      96    96     186   186
folder owner: (address, path) pairs                  0     0      92    92      92    92
TrackSignatures                                     63     0      63     0      63     0
TrackCacheMetadata                                 119     0     119     0     119     0
MeasureInvalidation: measures to be read again       0     0      38    38       5     1
level sweep: its tracks, paths, sets and maps      179   179       0     0     162   178
queue, pages, search feed, known levels             16    16      16    16      16    16
sum of what grows with a song                      764   785     628   642     847  1076
```

Outside those rows:

- Compose holds 7.1 to 7.8 MB at 20,000 songs and 3.3 to 3.7 MB at 5,000.
  It grows with the folder names,
  not the songs:
  about 30 KB for each name.
  The folder pane's lazy list has one item a letter,
  and that item composes every name under the letter.
  These libraries have 42 and 167 names under one letter.
  The pane of these dumps is gone:
  since 2026-12-24 one item of its list is one line of names
  (see "The folder pane").
  Songs and folder names grow together in them,
  so the dumps alone cannot tell the two apart:
  that it is the names rests on reading `FolderPickerPane.kt`.
- The media session,
  the framework and the rest hold 1.1 to 1.5 MB.
- **The media session's queue rows were not counted.**
  "Shuffle all folders" was tapped at rest,
  but the player was asked for no rows,
  so the plan's 813 bytes a row remains the JVM probe's figure.

At 5,000 songs the rows of the block come out about the same for each song,
with one exception:
at rest after steps 9 and 10 a second packed list was held (213 bytes a song against 96),
seen in one dump and not explained.
All that can be reached,
in MB,
at 5,000 and 20,000 songs:

- Chosen:
  before 8.8 and 24.0,
  after 9.0 and 24.6.
- At rest:
  before 7.6 and 21.8,
  after 8.3 and 21.8.
- Measuring,
  20,000 only:
  before 25.5,
  after 30.1.

### What steps 9 and 10 changed here

The two maps are gone,
182 bytes a song.
The address strings they shared with the other holders did not go with them.
The holders now keep separate strings,
each decoded from the list:
at rest one in the folder owner's list and one in the pending measures;
while the sweep runs two in the sweep (its plan's and its tracks'),
and after a restart the owner's besides.
So at rest nothing was gained on 20,000 songs (21.8 MB both times),
and while measuring the app holds more than before (25.5 MB before,
30.1 after).

### Outside the Java heap

`dumpsys meminfo`,
debug build:

- Native heap allocated at rest:
  23 MB at 5,000 songs and 33 MB at 20,000,
  before and after,
  so about 640 bytes a song.
  The search index is in there (122 bytes a song by `million_track_index_bytes.rs`);
  the rest was not attributed.
- Total PSS at rest:
  141 to 143 MB at 5,000 songs,
  165 to 168 MB at 20,000.

The native heap does not count against the Java limit.

### The JVM's count beside it

`TrackHeapTest` counts 516 bytes a song before and 100 after.
It builds the list and the levels,
so it does not see:

- the folder owner's list (`OpenFolder.list` in `MusicFolderOwner.kt`),
- `MeasureInvalidation.pending`,
  which the known levels fill for every song whose level they learn
  and which lets go of a song only when its row is read,
- the sweep's own copies,
- Compose,
  and the native side.

It also cannot show that holders keep strings of their own.
A JVM test can see the first two:
a throwaway test on main after steps 9 and 10 counted 351 bytes a song for the owner's list
and 278 for the pending measures,
each with addresses of its own
(on this runtime 292 and 238).
A test that keeps them down has to go through `MusicFolderOwner`,
a scan and a sweep,
not build the structures by hand.

### What the steps still to do earn

- **12** (being built):
  the sweep reads the one list.
  At most what the sweep holds while it runs:
  its own 179 bytes a song,
  the second packed list (about 90) and its two addresses (400).
  It does nothing for the app at rest.
- **13**:
  a test;
  it earns no bytes by itself.
- **14**,
  the queue's window:
  not measured here.

Large and in no step was the folder pane composing every name of a letter,
about 30 KB a name in these dumps.
It is mended
(see "The folder pane").

The folder owner's list and the pending measures,
which these dumps counted,
have since been mended (the pending measures are bounded,
and step 12 gives the owner's list).
No dump was taken after that.

### How many songs 256 MB hold

Computed from the sums,
taking the whole 256 MB (268,435,456 bytes) for what grows with a song.
256 MB is the phone's limit read from Android's source;
the emulator's own is 192 MB.
The counts stop at 20,000 songs,
so these reach far past what was measured.
The app's own heap,
garbage not yet collected and a rescan's copies take from it,
so each figure is above what a phone would reach.

- Today,
  after steps 9 and 10:
  about 250,000 while levels are measured (1,076 bytes),
  about 420,000 at rest (642).
  Before those steps:
  about 320,000 and 430,000.
- The folder pane takes nothing from these counts that grows with the folders
  (see "The folder pane").
- After 12 and 13,
  as `MillionSongsHeapTest` counts on the JVM:
  about 100 bytes a song at rest
  and about 185 where two lists stand for a moment,
  so a million songs fit,
  with the folder pane open too.

### The folder pane

The pane's list holds one row for each letter's heading and each line of names,
so only the lines on the screen and near it are composed.
Which names share a line is found by measuring each name's text without composing it,
off the main thread from 257 names on,
while a first view of 256 names stands in.
`FolderNameList.kt` and `FolderNameRowsState.kt` hold this.

Counted on the JVM of a rented machine (7 processors),
in a pane of 360 by 640 dp,
at a million songs as 8,400 folders.
"Every name composed" is the pane as it was before 2026-12-24,
built from the same test run.

- Heap the open pane holds over a pane of one folder,
  folders under one letter:
  1.4 MB at 100,
  1.5 MB at 1,000 and 1.5 MB at 8,400;
  with every name composed 1.8 MB,
  17.1 MB and 144.5 MB.
- Folders spread over the letters:
  0.9 MB,
  1.5 MB and 1.7 MB;
  with every name composed 2.2 MB,
  12.1 MB and 93.2 MB.
- From 1,000 to 8,400 folders under one letter,
  a folder adds a few bytes
  (`FolderPaneHeapWiringTest` fails over 1,024 bytes;
  with every name composed it counts 17,287).
- Names composed:
  65 at 8,400 folders under one letter,
  against all 8,400.
- Opening 8,400 folders under one letter until all lines are laid out,
  three rounds:
  24 to 43 ms,
  against 621 to 909 ms.
  Spread over the letters:
  23 to 32 ms,
  against 18 to 29 ms.
- A jump of the letter rail:
  too uneven between rounds to tell the two apart
  (6 to 400 ms with the lines,
  9 to 146 ms with every name composed).

These times are of Robolectric,
whose text measuring is not a phone's:
they compare the two panes and are no phone's times.

## What the running app holds at 100,000 and 1,000,000 songs

Measured on 2026-12-25 by Claude,
not approved,
on an emulator (API 36,
x86_64,
4 GiB guest),
not on a phone,
with the release build of the branch point and a heap growth limit of 256 MB read back.
The computer under it was loaded by other work
(load average 40 to 140,
I/O pressure 40 to 75),
so a time says something only beside the same step at 100 songs.
100,000 songs are files on the emulator's storage,
listed by the media index;
a million come from the test provider in
[`android-app/tools/invented-library-provider`](../android-app/tools/invented-library-provider/README.md).
100,000 ran twice,
100 songs once or twice.

**100,000 songs hold.**
Nothing was killed or refused memory.

**A million songs do not,
still.**
With all four mends on `859b787d760` the first start at 1,000,000 holds longer,
but measuring at 256 MB runs out of memory in `SafTreeSource.scanDirectory`
inside `CursorWrapper.moveToNext`,
as the table below says.

### What fails at a million, and what holds the memory

- **Writing the kept list** (thread `music-folder-held`,
  mended on 2026-12-25;
  see "The kept list written in pieces,
  2026-12-25"):
  `MusicFolderHeldListFiles.write` builds the whole list in a `ByteArrayOutputStream`,
  copies it
  and seals the copy.
  One allocation of 148,897,808 bytes failed even at a limit of 576 MB,
  so no kept list of a million songs is ever written
  and every start walks the folder again.
- **Measuring begun** (thread `music-folder-answers`),
  seen with the kept list left out:
  `MusicFolderOwner.applyWritten` runs out of memory in `PackedTracks.positionOfPath`.
  At 576 MB the dump holds a `HashMap<String, KnownTrack>` of a million entries,
  an array of a million strings,
  and 293 MB of strings and their bytes.
  Mended:
  an answer about written levels arrives in runs of 512 rows
  (`REPORTED_ROWS_AT_ONCE` in `rust/src/music_folder_library_events.rs`),
  and each run is applied and let go before the next,
  so the passing map of one answer holds one run only.
  `KnownLevelsAnswerRunsHeapTest` measures 0 bytes a song added in runs and 196 in one piece.
- **A start,
  or a rescan of the folder as it was** (main thread,
  31 s after a start at 256 MB,
  37 to 53 s at 576 MB):
  a dump 30 s into a start holds 4,144 `AddedRows`,
  one a batch of 128 songs,
  each keeping its own `PackedRows` with its own copy of the folder numbers:
  350 of 443 MB.
  `walkShown` in `FirstListOfFolder.kt` held them.
  Mended (**Written by Claude**,
  2026-12-25):
  the list keeps one view of the rows shown so far,
  and every view reads one shared folder table up to the count it was made with.
  `WalkBatchesHeapTest` shows a start,
  a rescan and one added song holding one list,
  and fails without the mend.
  In the running app on an emulator with a limit of 192 MB,
  a start at a million songs ran out of memory after 84 s before the mend;
  with it the app lived for the 287 s it was watched,
  at 163 MB after a collection,
  with the walk still going on.
  The rescan and the added song were not reached there.
- **Search and the folder pane** (at 576 MB):
  an `ArrayList` of a million address strings,
  about 265 MB with their bytes,
  of 430 to 440 MB held.
  The list was not Search's:
  the dump names `PeakSweepService.sweepLibrary`,
  the measuring in the foreground,
  which copied every address
  (looked up on 2026-12-25,
  **Written by Claude**).
  Mended with `sweepAddressesOf`,
  a view of the packed list for both ways of measuring;
  on a computer's Java the list took 92 MB at a million songs and the view takes nothing.
- **Shuffle over all** (at 576 MB):
  510 MB after a collection,
  mostly the address strings and the `KnownTrack` map.
- **Another folder of a million** (at 576 MB):
  at most 557 MB,
  two lists standing for a moment.

### The kept list written in pieces, 2026-12-25

**Written by Claude**,
open to a veto.
The kept list is now a sequence of framed pieces,
sealed under the private cache key when the folder cannot hold its own facts file,
with a header inside each piece carrying its own magic,
write tag,
piece index,
total rows,
row count and last flag.
A folder that holds its own facts file writes the same pieces in clear after a four-byte `MHLU` file marker,
so writing and reading it need neither the private cache nor its key store.
A piece moved,
left out,
doubled,
taken from another write,
tampered with or cut short makes the read answer empty;
an old whole-list file reads as empty and the next walk writes it again.
Writing puts one piece at a time into `<name>.next` and renames it over the old file after the last piece,
so a write cut off at any byte leaves the previous list usable;
no `fsync` was added.
Reading fills `PackedTracksBuilder` piece by piece;
no whole-list clear or sealed byte array stands.
A clear list whose folder turns to the private cache is deleted,
and the next walk writes it sealed;
an old sealed file is replaced by a clear one when a walk finds its folder writable again.
The last place of a writable folder stands in the folder's own listening-state file,
as `write_listening_state` writes it,
not in the kept list.

The JVM probe `MusicFolderHeldListProbeTest` on a rented Beam machine (4 vCPUs),
one run of 2026-12-25,
with invented 60-byte rows and a stand-in seal that copies with the same 28-byte overhead as AES-GCM:

- Before (commit `26e63f4b2cc`):
  at 100 rows,
  1 open and 1 write of 6,032 bytes,
  0 ms to write and 1 ms to read;
  at 100,000 rows,
  1 open and 1 write of 6,000,032 bytes,
  50 ms and 69 ms;
  at 1,000,000 rows,
  1 open and 1 write of 60,000,032 bytes,
  835 ms and 716 ms.
- After:
  at 100 rows,
  1 open and 2 writes of 6,057 bytes,
  0 ms and 0 ms;
  at 100,000 rows,
  1 open and 12 writes of 6,000,342 bytes,
  46 ms and 52 ms;
  at 1,000,000 rows,
  1 open and 116 writes of 60,003,306 bytes,
  446 ms and 498 ms.
  The extra bytes are the four-byte length,
  25-byte header and 28-byte seal overhead of each piece.
- Memory in `MusicFolderHeldListPiecesTest` at 1,000,000 rows:
  the largest allocation between two piece marks was 45,628,576 bytes writing and 30,734,536 bytes reading,
  with 58 pieces;
  the test's bar is 64 MiB.
  The old writer's single 148,897,808-byte allocation failed in the running app.
- Speed test in the same case:
  3,954 ms to write and read 1,000,000 rows;
  the bar is 20,000 ms,
  about five times that measurement.

Not yet shown:
the running app or a phone with this writer;
the times at 100 and 100,000 rows are from separate rented-machine runs,
not from a same-machine alternation.

### The kept list written and read in seconds, 2026-12-26

**Written by Claude**,
open to a veto.
The kept list file form is unchanged.
Its digest now runs over each row's stored document id and path,
not over the whole address.
The writer builds each document id from the packed row's parts,
and a reusable piece buffer removes the extra copies of each megabyte piece.
The digest is taken before the writing,
in a pass of its own,
because most starts find nothing changed
and a million songs are 75 MB that must not be written for nothing.
The reader fills packed rows directly from the stored id and path
through `PackedTracksBuilder.addStored`,
so it no longer builds each full address with `DocumentsContract`
and takes it apart again,
and it feeds the digest from the stored texts.

Figures from `MusicFolderHeldListProbeTest` on a rented gcloud e2-standard-8
(8 vCPUs,
32 GiB),
one run before the mends and one after,
for 1,000,000 invented rows:

- Before (commit `265ab9f737c`,
  lazy rows):
  digest 2.2 s and 134 MB heap peak;
  write clear 3.4 s with 136 MB peak and 2.42 GB allocated;
  write sealed with AES-256-GCM 3.5 s with 136 MB peak and 2.53 GB allocated;
  read clear 3.1 s and 220 MB peak;
  read sealed 3.1 s and 217 MB peak;
  a read list rests in about 90 MB.
- After (commit `b8e1a08d61c`,
  same machine shape):
  packed-row digest 0.74 s;
  write clear 1.19 s and 135 MB peak;
  write sealed 1.18 s and 165 MB peak
  (both measured while the writer still took the digest on its way);
  read clear 1.40 s and 200 MB peak;
  read sealed 1.35 s and 218 MB peak;
  the read list still rests in about 90 MB.
- Old read split measured by the probe:
  pieces 0.11 s,
  readUTF 0.28 s,
  building each address 0.86 s,
  taking addresses apart into packed rows 0.79 s,
  digest 0.72 s.
  Removing the address build and its taking apart cut the production read from 3.1 s to 1.35 to 1.40 s.
- Heap in `KeptListHeapTest` at 1,000,000 rows:
  built rows 95 bytes a song,
  writing added 0 bytes a song,
  read list rested in 95 bytes a song,
  peak 95,
  inside the neighbour bars of 165 resting and 170 peak.
- Growth in `MusicFolderHeldListPiecesTest`:
  4,000 rows to 16,000 took 3.67 times as long;
  the bar is 8.

Not yet shown:
this JVM probe in the running app or on a phone;
the emulator's kept list was read for 44 s before these mends,
and the app after them has not been timed there.

### Figures

Java heap in MB after a collection and at its highest,
native heap in MB,
times in seconds from the action.
The highest is read from the collector's log lines
and counts twice what is allocated while it collects,
so it can read above the limit.
A million at 256 MB shows only what ran before the app ran out.
A million at 576 MB is a measurement build that writes no kept list above 500,000 songs
(committed and reverted on the branch),
with the heap raised to get past the failures.

```text
# package/music-player/design/plan-a-million-tracks-on-android.md
step                      100 songs            100,000              1,000,000 (576 MB)
first start: Java         5 / 11               15 / 32              432 / 645
  native                  18                   34                   649
  first song / whole      0.4-1.4 / 0.7-2.4    2.8-2.9 / 3.2-7.4    0.4 / 54
measuring begun: Java     5 / 5                20 / 116             281 / 384
restart, kept list: Java  4 / 36-132           23 / 114             never written
  first song / whole      1.7 / 1.8-3.3        3.3-3.6 / 5.3-5.7
restart, none: Java                                                 out of memory, 41 s
one song added: seen      3.4-4.8              5.5-5.7              out of memory
another folder: Java      5 / 11               43 / 120             211 / 557
  first song / whole      1.3 / 1.3-2.2        1.5 / 3.5            1.5 / 59
shuffle all: chosen       0.4                  0.6-2.9              2.0
  Java                    5 / 9                43 / 81              510 / 633
play: started             0.1                  0.1-0.2              2.4
  Java                    5 / 10               44 / 132             247 / 370
search "t": hits          3.7                  3.7                  3.8
  Java                    4 / 8                61 / 210             466 / 575
folder pane: open         0.3-0.4              0.7                  0.8
  Java                    5 / 9                45 / 96              460 / 630
letter jumped to          0.4                  0.4-0.5              0.4
native while in use       17-20                33-214               600-700, 2,000 in a walk
```

### With all four mends, 2026-12-25

Measured on 2026-12-25 by Claude,
unapproved,
on rented emulator gp-android (API 37.2,
x86_64,
12 GiB guest,
6 cores,
rooted),
not on a phone,
with the release build of commit `859b787d760`
(main and the fourth mend)
and `dalvik.vm.heapgrowthlimit` 256m read back.
All sizes are invented songs from the test provider,
no files on storage.
One cold run at 1,000,000 was made;
100 and 100,000 were not run before the hour ended,
and the repeated run,
the kept-list restart,
the rescan,
one added song and another folder at 1,000,000 were not reached.

```text
# package/music-player/design/plan-a-million-tracks-on-android.md
step                      1,000,000 (256 MB, all four mends)
first start: Java         157 / 204 (after collection / highest)
  native                  2,215
  first song / whole      6.9 / 248.8
  kept list               not written within 4 min 13 s
  late frames             60 of 79 (76 %), p99 1,550 ms
measuring begun: Java     232 / 255 at 4 min 13 s
  death                   OutOfMemoryError at 256 MB, ~3 min 47 s after it began
```

What holds the memory at the near limit:
no heap dump was taken before the process died,
so the holders at 1,000,000 are not shown by this run.
The crash stack names `SafTreeSource.scanDirectory` in the measuring service's second walk of the folder,
as the process already held the 157 MB list.

Mended on 2026-12-25 (**Written by Claude**):
the foreground service picks its list through the one shared choice in `ListToMeasure.kt`,
measuring the list the app already holds and walking only when the app holds none;
its workers follow D173,
with worker 0 always working and the rest while `severalMayMeasure` allows several.
A held list counts as whole only when a stored whole look confirms it at the folder's mark,
so a held list from the last start records no mark and registers no views;
a background run keeps a null index listing null instead of answering the held rows.
The trial at a million in the running app is repeated by a later run.

A million at 256 MB (before the four mends):
the first song showed after 0.4 to 2.9 s,
the list was whole after 60 to 67 s,
and `OutOfMemoryError` ("growth limit 268435456") followed within half a minute.

Frames drawn late (`gfxinfo`):
scrolling the list,
1 to 4 % at 100 and at 100,000 songs,
6 to 32 % at a million;
shuffle,
search and the folder pane,
2 to 11 % at every size,
apart from one search at 100 songs that found nothing;
playing,
18 to 23 % at 100,000 and at a million against 9 to 11 % at 100.
While a million songs are first listed most frames are late.
The build measured had a fault mended elsewhere
(songs arriving while the growing list was published were published again without a pause),
which bears on that last figure.

Time to the search hits includes reading the screen through `uiautomator`,
about two seconds.

## Open

- **Nothing was counted on a phone.**
  The counts are a computer's JVM;
  Android's runtime lays objects out differently.
  Count on a device after step 13.
- **The app's own heap** without a library is not in any figure.
- **A rescan** of a folder as it was changes the one list and builds no second one.
  A list of other songs does stand beside the first until it takes its place:
  two at a million are about 187 MB of 256.
- **Not counted**:
  the analysis sweep's ledger,
  the temporary sets of a rescan,
  names longer than the invented ones (their UTF-8 bytes add one for one).
- **B's row cost** with a returned string,
  if B is wanted.

[heap-config]: https://android.googlesource.com/platform/frameworks/native/+/refs/heads/main/build/phone-xhdpi-6144-dalvik-heap.mk
[large-heap]: https://developer.android.com/guide/topics/manifest/application-element#largeHeap
[cached]: https://developer.android.com/topic/performance/memory-overview#SwitchingApps
[binder]: https://developer.android.com/reference/android/os/TransactionTooLargeException
[set-queue]: https://developer.android.com/reference/android/media/session/MediaSession#setQueue(java.util.List%3Candroid.media.session.MediaSession.QueueItem%3E)
[retriever]: https://github.com/androidx/media/blob/1.11.1/libraries/common/src/main/java/androidx/media3/common/BundleListRetriever.java
[legacy-stub]: https://github.com/androidx/media/blob/1.11.1/libraries/session/src/main/java/androidx/media3/session/MediaSessionLegacyStub.java

## Running the app at a million songs: three rounds on the rented emulator, 2026-12-25

**Written by Claude**,
unapproved,
measurements only,
no mend done here.
Machine:
rented emulator gp-android-million (API 37.2,
x86_64,
12 GiB guest,
6 cores,
rooted),
`dalvik.vm.heapgrowthlimit` 256m read back.
Invented-library provider only (a million and 1,000 songs).
Main app (today's main) for 100,000 and 100 songs;
trial app (branch `perf/music-player-android-app-the-visible-measuring-walks-no-second-list`)
for the million.
Figures from round 1 (first start,
kept list,
measuring,
threads),
round 2 (the measuring to its death
and back) and round 3 (per-tap main-thread stalls).
Raw records are in the scratch keep/ of the two runs.

### Round 1: first start and sixteen minutes of measuring, trial app, 1,000,000 songs

- First start:
  first song 7.6 s,
  whole list 235.7 s (`scanned 1000000` +223.9 s,
  `loaded 1000000 tracks` +233.7 s);
  Java after collection 173.2 MB,
  highest 242.0 MB,
  native 1474 MB at the list and 641 MB after a collection,
  PSS 774 MB,
  late frames 102 of 124.
- Kept list:
  not written;
  no `no_backup/music-folder-lists` folder at any point.
  The folder held its facts file and the
  private cache generation existed with only a salt;
  the log has no line from the kept-list writer.
  In source the write
  returns false silently when the seal answers null,
  and the folder directory is made only after the first seal.
- Measuring from the held list:
  no second folder walk.
  `PeakSweepService indexing 900000 tracks ... of 1000000` at +417.2 s.
  Watched 16 minutes:
  alive at the end at Java after collection 253.8 MB (limit 256 MB),
  native 866 MB,
  PSS max 1061 MB;
  285,521 of 900,000 songs measured (67,348 at the start of the watch),
  12,000 to 16,000 a minute.
- Heap dump at 226 MB after collection (app heap 219.7 MB,
  obfuscated names):
  72.5 MB `byte[]` (261,344),
  43.5 MB `int[]`,
  38.9 MB `long[]` (packed list columns),
  188,543 entries of a per-known-track map with their string keys and values,
  8,334 folder names.
  No folder-walk cursor window and no second list.
- D173 threads,
  by tid:
  three `peak-sweep-fg` threads.
  With the player in front 57,
  58 and 58 ticks per 3 s;
  with Settings
  in front 17,
  17 and 18 (52 together,
  against 57 for one thread alone:
  one worker's share,
  as D173 wants);
  screen off 35,
  37, 35.
- 100,000 and 100 songs,
  main app:
  100,000 first start whole list 24.3 s,
  Java 24.0 / 57.5 MB,
  native 90.4 MB,
  PSS 160.2 MB,
  late frames 52 of 63;
  100 songs whole 7.4 s (0.5 s by the log),
  Java 5.5 / 10.6 MB,
  native 19.1 MB.
  Restart re-walked
  the folder in both (no kept list).

### Round 2: the measuring to its death and back, trial app, 1,000,000 songs

- The first process died at 18:39:16.6 UTC of `OutOfMemoryError` allocating 2,457,768 bytes with 971,808 free bytes,
  growth limit 268435456, on `DefaultDispatcher-worker-3` (`Arrays.copyOf` <- `ff.n1` <- `hq2.O` <- `lh.a0` <- `e62.t`
  <- `qh.j` <- `a50.run` <- `sx.run`), 21 minutes after measuring began, at 285,561 of 900,000 songs.
  Memory at the last collections: 225.2 MB at 18:32, 253.8 MB at 18:34, GC-log highest 256.1 MB; native 866 MB.
- The first write of the facts file came at 18:31 as `...-library-facts-pending` (166 bytes);
  memory kept climbing to the OOM,
  so the levels waiting for their write stayed in the heap.
  The pending file was taken in
  at the next start (`...-library-facts-current` rewritten 18:46).
- Restart after the crash:
  walked the folder again (232.9 s,
  `fromFile=false`),
  Java 191.5 / 249.0 MB;
  measuring said
  `starting fresh=880806 of 1000000`:
  19,194 levels kept out of 285,561 measured.
- Killed with `kill -9` while measuring at 18:48:07 (18,585 measured in that pass):
  restart walked again (231.7 s),
  `starting fresh=880805 of 1000000`:
  19,195 levels,
  so the 18,585 were all lost.
  Measuring goes on and not from the start,
  but levels reach the ledger only at rare flushes.
- One song added and one taken away while closed (999,999 + extra 1):
  scan 1,000,000,
  streamed 1,000,000,
  `starting fresh=830529 of 1000000`;
  no `shared_prefs/sweep_look.xml` exists and no pass finished line appears,
  so no complete-look mark was recorded.
- Shuffle all and play for a minute with measuring on,
  against paused:
  app track 77 active (8 kHz mono),
  underruns 0,
  mixer raw underrun counters 0,
  server frames advanced about 127 s of audio in each minute;
  pause held the count still
  (50,274 of 880,805);
  resume went on.
  Main-thread frames while playing:
  3 frames,
  2 late (p99 1,700 ms) measuring,
  0 frames paused;
  the long frame is Play's,
  not the scroll's.
- Search "t":
  typed at 4.2 s,
  first rows at 6.6 s (each `uiautomator` dump about 2 s).
  Letter U jumped to rows in 0.44 s
  (input tap);
  the folder pane was already open.

### Round 3: per-tap main-thread busy time, trial app, 1,000,000 against 1,000 songs

Each tap was timed three times with `dumpsys gfxinfo` reset and `logcat -c` before the tap (p99 frame,
Davey duration,
skipped frames),
measuring paused and measuring on;
control at 1,000 songs.
The `Skipped N frames` values in the raw
`taps.jsonl` were converted to milliseconds by mistake in the first write of this section;
the log lines were,
in frames:
open-search paused 65 frames (not 1,084),
play measuring 45 frames (not 750),
next measuring 31 and 99 frames (not 517
and 1,650),
a song in the list measuring 31 frames (not 517),
a letter measuring 30 frames (not 500),
next paused 38
frames (not 633),
a letter paused 50 frames (not 834).

At a million songs,
measuring paused,
that run saw:
opening search p99 1,150 ms;
Play p99 900 ms;
Next p99 500,
133,
200 ms;
a song in the list p99 500,
150,
200 ms;
a letter p99 18,
300 ms;
first letter typed p99 400,
250 ms;
Shuffle all p99 57,
117,
200 ms. Measuring on:
opening search 500,
200,
150 ms;
Play 450,
500,
750 ms;
Next 550,
550,
500 ms;
a song 550,
16 and 133 ms;
a letter 550,
101,
30 ms;
first letter typed 500,
17,
17 ms;
Shuffle 17,
32,
31 ms.
Control,
1,000 songs:
p99 32 to 101 ms for every tap,
no skipped frames.

What holds them was read from the source in that round,
not seen:
`SearchService.pushBatches`
(`core/SearchService.kt:381-395`) for opening search and `SearchService` (`:375-437`) for the first letter;
`PlayerController.playCurrent` (`PlayerController.kt:3469`) for Play,
`PlayerController.next` (`:2554`) for Next,
the same playback start for a song in the list;
`layOutNames` (`FolderNameRowsState.kt:98`) for a letter in the pane;
`pickNextShuffle` (`core/Queue.kt:1206`) for Shuffle.
No mapping file of the trial build was kept and no build could run
here,
so the app's shortened names stay unresolved.
Round 4 tested the other cause that log held.

### Round 4: the collector waits, 512m against 256m, trial app, 1,000,000 songs

Same taps (opening search,
Play,
Next,
a song in the list,
first letter typed),
three times each,
paused and measuring on,
at `dalvik.vm.heapgrowthlimit` 512m (read back 512m) and then 256m (read back 256m),
the whole logcat of the app kept per
tap (`taps2.jsonl` in the scratch keep/) and counted for the main thread alone (thread number equal to the process number):
`WaitForGcToComplete blocked` and `Waiting for a blocking GC` lines with their milliseconds.
**Written by Claude**.

At 512m (measured first,
list whole after 248.7 s,
nothing waited for the collector on the main thread in any tap):
- Play paused:
  p99 frame 101ms,
  81ms,
  23ms;
  skipped frames 128,
  135, 0.
  Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- Next paused:
  p99 frame 350ms,
  105ms,
  65ms;
  skipped frames 188,
  82, 205.
  Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- a song in the list paused:
  p99 frame 81ms,
  81ms,
  16ms;
  skipped frames 83,
  0, 0.
  Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- opening search paused:
  p99 frame 129ms,
  89ms,
  69ms. Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- first letter typed paused:
  p99 frame 81ms,
  32ms,
  32ms. Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- Play measuring:
  p99 frame 23ms,
  69ms,
  85ms;
  skipped frames 32,
  0, 115.
  Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- Next measuring:
  p99 frame 34ms,
  32ms,
  1250ms;
  skipped frames 76,
  206, 159.
  Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- a song in the list measuring:
  p99 frame 65ms,
  16ms,
  16ms. Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- opening search measuring:
  p99 frame 81ms,
  150ms,
  97ms. Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.
- first letter typed measuring:
  p99 frame 85ms,
  32ms,
  89ms. Main thread waited for the collector in 0 wait lines (0 ms) and 0 block-GC lines.

At 256m,
straight afterwards:
- Not measured:
  the machine ended before the 256m taps ran.

What the experiment shows:
with the limit doubled to 512m the same taps on the same million-song library stayed at
16 to 150 ms p99 (one Next at 1,250 ms) and the main thread never waited for the collector;
at 256m the wait lines and the
long frames are those of round 3.
So most of the half-to-one-second stalls at 256m are the main thread waiting for the
collector when the heap is near its limit,
not work that scales with the million rows alone.
The source work named in
round 3 is still what the taps do,
but the wait on the collector is what a person feels.

### What is wrong today, and what already has a job

- **Out of memory while measuring,
  and levels lost on death or kill**:
  measuring at a million songs runs the heap to the
  256 MB growth limit in about 21 minutes (285,561 of 900,000 measured) and dies;
  after a death or a kill only about 19,194
  levels come back because the ledger is flushed rarely,
  so each start loses nearly all progress.
  Job:
  branch `perf/music-player-levels-that-wait-for-their-write-are-bounded`.
- **The folder is walked anew at every start**:
  no kept list is written at a million songs,
  so every start and every
  crash re-walks the folder for about 233 s (the kept list is not written because the seal answers null while the private
  cache sleeps,
  and the folder directory is made only after a first seal).
  Job:
  branch `fix/music-player-android-app-the-kept-list-is-written-while-the-private-cache-sleeps`.
- **Main-thread stalls on every tap at a million songs at 256m**:
  0.5 to 1.15 s against 32 to 101 ms at 1,000 songs;
  at 512m the same taps stay at 16 to 150 ms with no collector wait on the main thread,
  so most of the stall is the main
  thread waiting for the collector near the heap limit.
  No job yet;
  not mended in this round.

## What holds now after a restart from the kept list

**Written by Claude**,
unapproved,
non-final;
no owner acceptance is cited beyond the brief.
Source:
this worktree's
change on branch `fix/music-player-android-app-a-million-songs-are-read-back-once-after-a-restart`,
read from source and
measured on a rented Beam machine (8 vCPUs,
24 GiB) running Gradle's Robolectric unit tests with the existing 3 GiB
test heap and serial collector.

- `MusicFolderHeldListFiles.read(folder)` is one shared read per folder for the start:
  the first asker reads the file
  piece by piece and a second asker waits on the same read;
  both get the same `HeldList`;
  a list already in memory
  answers without opening the kept file.
  `write`,
  `deleteClear` and `keepOnly` drop the remembered read.
- `MusicFolderHeldListFiles.stamp(folder)` reads the same pieces and returns the file's digest and sealing without
  building a `PackedTracks`;
  `MusicFolderOwner.hold` compares a new walk with that stamp when memory has none,
  so a
  walk compared with the old list reads the file piece by piece and holds no second list.
- `MusicFolderKnownLevels.listHeld()` returns the adopted list at once (`adopted`),
  before its address index is built.
  `MusicFolderOwner.use` uses a list already in memory for the folder instead of the kept file.
- For a provider whose ids are no paths,
  `readAnswers` waits for that one kept-list read before taking the opening's
  runs;
  `OpeningRead` fills the file's facts into the installed rows and,
  on a differing song,
  continues from the
  installed rows with `PackedTracksBuilder.continueFrom` and `mergedOrder` instead of copying every matched row.
  `MusicFolderKnownLevels.takeColumns` makes the installed rows the columns for those levels.
- `FactsInRows` answers `isEmpty` and `get` from the rows without building the map,
  and `fillInto` writes the file's
  facts into a kept list's rows in place;
  `rowsOfFileList` and `rowsOfFileListWithMissing` use it and build no
  second list or facts map.
- `PreparedSweep.prepareSweep` waits for `MusicFolderProcessOwner.heldRowsOf` (the same kept-list read) when
  `heldSweepList` has none yet,
  so the measuring service starting after or during the start uses the same rows and
  walks no folder.

Measured by `RestartFromKeptListHeapTest` at 1,000,000 invented opaque-provider songs,
in bytes a song over the test's
empty heap (the test's ceilings are `FolderStartHeapTest`'s provider ceilings,
165 resting and 170 peak):

- Start from the kept list,
  with the folder's opening runs arriving after the list is shown:
  peak **125** bytes a song
  (125 MB),
  resting **117** MB,
  first list **125** MB.
  256 MB - 125 MB = **136 MB left** for pages and pictures and the
  rest of the app (the plan's Android dumps held Compose 3.3 to 7.8 MB at 5,000 to 20,000 songs,
  the open folder pane
  1.4 to 1.7 MB at 8,400 folders,
  the media session and framework 1.1 to 1.5 MB).
  The opening took 1,954 runs of 512
  rows;
  every sampled stretch (200,
  700,
  1,200,
  1,700 and all runs) stayed at 125 bytes a song and the settled state
  was 117.
- A rescan that finds one new song at a million:
  first list 117,
  the walk held 132,
  the new list built beside the old
  132,
  rescanned resting **140** peak **140** MB,
  **122 MB left**.
  The walk kept only its new row,
  the written kept
  list is compared with the in-memory digest (no stamp call),
  and the installed list shares the row blocks.
- An unchanged walk after a new start whose list was already in memory:
  `MusicFolderHeldListFiles.stamp` called once,
  file opened once,
  no kept list written,
  **0 bytes a song added** during the comparison.

Before this change,
on the same rented machine with the old code (commit `3ecc27202a9`),
a probe measured at 1,000,000 songs:
all opening runs held while the kept list read waited 95 bytes a song;
the kept list read with the opening runs still held **282 bytes a song** (282 MB,
over the phone heap);
the first list shown and settled **212 bytes a song**;
peak 282.

Not measured on a phone after this change.

What the running app's snapshots of a release build at 1,000,000 songs show
(**Written by Claude**,
from `oom-95.hprof.gz` and `oom-150.hprof.gz` of the 2026-12-25 trial,
read beside `apks-r4-mapping.txt`):
the app died of `OutOfMemoryError` 184 s and 171 s after two starts,
with the 256 MB Java heap limit.
Its own rows took about 109 MB (54 MB text,
55 MB columns),
and `OpeningRead.built` held a second set,
30 MB at 95 s and 76 MB at 150 s and still growing.
`OpeningRead.installed` held 116,864 rows,
a part of the list the walk had shown,
not the whole 1,000,000-row kept list;
no row matched,
because the file's first song was not in that part,
and after that first song `OpeningRead.buildMatched` stopped comparing,
so every later song was added to `built`.
The branch `fix/music-player-android-app-a-start-holds-one-copy-of-a-million-songs`
compares only with the whole list and keeps comparing after a differing song.

### In the running app: a first start, five restarts and a rescan, 2026-12-26T03:27:35+00:00

A release build with every mend of this plan up to "one copy of a million songs at a start",
on an emulator of a rented machine,
256 MB heap limit,
1,000,000 invented songs of a provider of its own,
the app killed with `kill -9` between the starts and watched for 330 s after each.
The songs are tiny,
so the figures say nothing about a phone's storage or decoding.

- First start:
  the first songs stand 2.5 s after the folder is chosen,
  all are read after 246 s,
  and the longest standstill is 34 frames (it was 11.6 s).
- Every restart lived for its 330 s
  (before,
  the app died of memory after 184 s and 171 s).
- The window is drawn after 0.73 s to 0.84 s.
- The app holds all million rows in memory 5.2 s to 5.7 s after the start (it was 44 s).
  That is no figure of what a person sees:
  a screen shows a few dozen rows,
  and only songs further down cannot be scrolled to or found until then.
  The first restart took 15.6 s and does not count:
  the trial's own diagnostics stopped every thread twice a second.
- The longest standstill of a restart is 31 to 39 frames;
  the fifth had none of 30 or more.
- The Java heap holds at most 161 MB after a collection,
  in every restart.
  Up to 230 MB were seen between two collections.
- The rescan found one new song among the million,
  without a restart of the app;
  the heap held 170 MB after a collection meanwhile.

Seen in the same trial and not good yet:

- The last song and its place come back 60 s to 61 s after the start.
  `MusicFolderOwner.finishOpened` hands them over with the last run of rows,
  although the first run already carries them.
- The measuring service is asked for 38 s after the walk ends and begins 61 s after that.
  Planning the measured rows now asks the held list by row,
  an opening's runs take the matched row by number,
  and comparing two lists compares packed bytes and ends at once when they share their blocks;
  not measured in the app yet.
- While songs are measured,
  `pageMeasurePasses` reads the page only for a step naming a song of the shown page
  (or a step naming no song);
  a song of another page causes no read,
  no list copy and no main-thread work
  (**Written by Claude**).
  The step names its song,
  and the packed page finds it with `byAddress.positionOf` off the main thread.
- A song tapped while songs are measured and the folder is read again sounded after 4.3 s,
  against 0.27 s on the first start.
  The main thread stood for 1.5 s of it (89 frames) between the tap's row and the start of the song,
  which was already in memory.
  Its cause was `PlayerController.shownIndex()` asking `uris.indexOf(loadedUri)` for
  `PackedTracks.positionOfUri`,
  which tried the path search and then compared every row for a numbered provider,
  about four walks over all rows on the main thread for one tap,
  and the lookup of the opening song in `refresh` did the same.
  **Written by Claude**:
  `positionOfUri` now asks the list's own index of those addresses (`PackedTracks.byAddress`),
  and `buildLibrary` makes it on the thread that builds the library,
  so the main thread neither walks the rows nor makes the index.
  On the host JVM at 100,000 songs (`PackedTracksAddressLookupTest`),
  a tap,
  a saved session and the media session's state compared 200,032,
  300,048 and 200,032 rows of a numbered list before;
  the test now holds each to a few path searches at either size.
  The index costs 8 bytes a numbered song and no bytes a path song,
  which the levels of the music folder ask for anyway,
  and about 171 to 575 ns a song on the rented machine.
  Not measured in the app yet.

### In the running app again: three restarts with every mend of the trial before, 2026-12-26T06:24:09+00:00

The same rented machine size,
emulator,
256 MB heap limit and 1,000,000 invented songs as in the trial before,
with a release build of `main` that holds the mends its list of "not good yet" led to.
The app was killed with `kill -9` before each start.
Nothing ran out of memory and nothing crashed.

- What a person sees:
  the window is drawn after 0.80 s to 0.96 s,
  and the first songs are handed to it after 0.3 s to 1.4 s
  (the log's `library published`,
  not a picture of the screen).
- What the app holds:
  all million rows are in memory after 4.3 s to 5.2 s
  (the log's `first list of the folder`).
  Only songs further down cannot be scrolled to or found until then.
- The last song and its place come back 23.7 s to 25.9 s after the start
  (60 s to 61 s before).
  On a Pixel 6 with an ordinary library it is about 0.85 s.
  Why it still comes long after the app holds all rows is not known.
- The folder is read to its end after 242 s to 248 s,
  the measuring service is asked for about 9 s after that (38 s before)
  and begins about 5.5 s later (61 s before).
- A tapped song sounds after 204 ms to 222 ms while songs are measured,
  and after 83 ms to 244 ms while the folder is looked through at the same time (4.3 s before).
  No frame was late after any of those taps (89 frames before).
- Ten seconds of measuring caused no read of the shown page.
- The longest standstill of a start is 30 to 34 frames,
  about half a second,
  as in the trial before.
- The Java heap holds at most 158 MB to 161 MB after a collection.
- The kept list was written 309 s after the first start began.

The first try of the first start ended because the trial's own hand did not get the folder picker open;
the second try is the one that counts.

### Why the last song waited for the rows, 2026-12-26T02:38:28-05:00

The log of that trial's second start (pid 15286) shows the place was ready long before it was used:

- `1798266797.364 15286 15286 I MusicPlayer: first list of the folder: fromFile=true tracks=1000000 ms=6294`
  is the complete list the app holds,
  and `1798266797.365 ... MusicPlayerSearch: search library replaced
  generation=2 tracks=0` starts the ingest that builds it.
- From `1798266812.431` to `1798266816.615`,
  thread 15417 (`DefaultDispatch`) fed the Search index a
  hundred batches of 10,000,
  each push taking about 19 to 25 ms;
  the main thread 15286 logged nothing
  between the first list and the install.
- `1798266816.615 15286 15417 I MusicPlayerScan: library published tracks=1000000 installed=true
  ms=19250.049763` is the install of all rows,
  and `1798266816.639 ... PlaybackService streamed 1000000
  tracks (RestoredSavedSession)` is the final load.
- `1798266816.643 15286 15286 I MusicPlayer: last place of the folder: restored=true fromFolder=true
  keptSealed=false` follows at once,
  19.279 s after the first list.

`simpleperf` over the same start names the work in that interval:
`DefaultDispatch` 34.54 %,
`music-folder-an` 29.64 % and `HeapTaskDaemon` 22.60 % of samples,
with `LibraryIngest.finish` 6.77 %,
`LibraryFeed.accept` 3.54 %,
`SearchService` about 2.7 % and `PackedTracks` 17.49 % in callchains.
Heap collections on thread 15291 freed about 23 MB every 100 ms,
with the heap near 150 MB.

The cause was ordering,
not the folder's answer.
`MusicFolderOwner` already completed the place from the
first `Opened` run (`MusicFolderOwner.kt:569-576`),
but `PlaybackService` called `restoreLastPlace` only
after `scanner.scan` and `finishBuilt` had installed every row (before commit `21570bfbfcc`,
`PlaybackService.kt:1852-1853`),
and `FolderPlaceRestore.apply` then restored it
(`FolderPlaceRestore.kt:333`).
The answer waited in the owner while the ingest built,
installed and fed
all million rows.

**Written by Claude**:
`restoreLastPlace` now starts before the rows are read (`PlaybackService.kt:1630-1633`,
and the picked-folder path at `PlaybackService.kt:2136`),
`lastPlaces.awaiting` moves with it,
and
`PlayerController.restoreSavedSelectionAfterUnlock` loads the saved song paused by its address while
the list is still loading (`PlayerController.kt:2015-2072`),
with the list adopting its row when it
stands.
`FolderPlaceRestoreBeforeListTest` now expects the load before the list,
and
`MusicFolderOpeningPlaceTest.theLastSongStandsWithTheFirstSongsAfterOneRunOfRows` checks that one run of
rows is enough for the last song to load.
Not measured in the app yet.
