# Peak cache privacy: design

Since the owner's new plan of 2026-12-23,
this design is for libraries that cannot be written,
and for Android without a chosen folder.
A library that can be written keeps its cache,
readable,
in the music folder itself:
[the cache in the music folder](music-player-cache-in-the-music-folder.md),
which is being designed.

Status:
unapproved and non-final.
This is a design made outside the repository on 18 and 19 December 2026,
against commit `c3b61fee` (18 December 2026,
v0.1.20),
whose store was built on `main` on 19 December 2026.
The plan and what `main` still lacks are in the file another round writes beside this one,
`doc/planning/music-player-peak-cache-repo-plan.md`.
This file was checked by scripts for every owner quotation,
every figure and every repository path it names;
open limits stay in section 14 and in the sibling plan.

## Reference crate files in this repository

- `derive.rs` in the design's reference crate is `package/music-player/truepeak-core/src/cache_derive.rs` today.
- `record.rs` in the design's reference crate is `package/music-player/truepeak-core/src/cache_record.rs` today.
- `store.rs` in the design's reference crate is `package/music-player/truepeak-core/src/cache_store.rs` today,
  with parts split into sibling modules under `package/music-player/truepeak-core/src/cache_store/`.
- `locks.rs` in the design's reference crate is `package/music-player/truepeak-core/src/cache_locks.rs` today.
- `budget.rs` in the design's reference crate is `package/music-player/truepeak-core/src/cache_budget.rs` today.
- `flow.rs` in the design's reference crate is `package/music-player/truepeak-core/src/cache_flow.rs` today,
  with parts split into sibling modules under `package/music-player/truepeak-core/src/cache_flow/`.

This is the design for the music player's peak cache (the store of loudness decisions)
that a copy of the app's files doesn't turn into a list of the owner's music.
It was reached on 18 December 2026 by prototyping and benchmarking in a cloud sandbox,
not in the repo.
`reference/` is a small Rust crate that pins every format and algorithm here;
where this text and the crate disagree,
the crate's tests are what was checked.

Quotes in this file are the repo owner's own words from that day.
They are the reasons behind the rules they set,
so a change that breaks one should be raised with them,
not made quietly.

## 1. Goal and threat

- Goal:
  "I don't think we should make the cache reveal what music the user has,
  even if everything on the device is visible to someone else."
- Threat:
  someone gets "A copy of its files" (the app's data folder:
  cache,
  settings,
  lock files).
- At rest,
  and only at rest:
  "The definition of "at rest":
  The entire computer is turned off and someone takes the disk and decrypts it."
  "Yes,
  at rest is in scope."
  "Assume no swap or hibernation images or cold boot atk."
  So whatever the app leaves on the disk counts,
  the cache or not (section 1a);
  what is only in memory while the app runs does not.
- Out of scope:
  "Tampering is not part of what we need to protect against."
  No record carries an authentication tag for that reason;
  a wrong key is caught by 4 check bytes,
  not a forgery.

What a copy reveals under this design:
how many records there are (so roughly how many tracks were measured),
when files were written,
the random salt,
and lock records that open only for someone holding the same files with the same sizes and times (or btimes,
below).
It reveals no paths,
names,
sizes,
times or content IDs in readable form.
Someone who holds a song can test whether you have it only after opening the library secret,
which needs your keystore or one of your locks.

### 1a. Checked against "at rest"

- If the taken disk also holds the music,
  the time locks open from it,
  but the cache then shows nothing the disk doesn't already show.
  The case that matters is music on another disk,
  or music since deleted:
  then the locks need copies of the files with the same sizes and times,
  plus btimes where times are whole seconds (section 9a),
  and the keystore needs what protects it at rest.
- The keystore at rest,
  per platform:
  - Android Keystore:
    the wrapping key stays in secure hardware and never leaves it,
    so a decrypted disk alone doesn't open it.
    Strongest of the four.
  - macOS Keychain:
    the login keychain is encrypted with the login password.
  - Windows DPAPI:
    `CryptProtectData` data can usually only be decrypted with the same logon credentials.
    With automatic logon,
    Microsoft notes the password is stored in the registry in plain text (or as an LSA secret),
    and "anyone who can physically obtain access to the computer can gain access to all the computer's contents".
    Then the keystore adds nothing at rest.
  - Linux Secret Service:
    GNOME Keyring's login keyring is encrypted with the login password;
    with automatic login,
    people often give it a blank password,
    and then "The passwords are stored unencrypted" (ArchWiki,
    GNOME Keyring).
    Then too the keystore adds nothing at rest.

  In those two weak cases the cache rests on the locks alone,
  as above.
  Nothing more the app can do:
  a secret the app could open at boot without the user could be opened from the disk the same way.
- Temporary files:
  a whole-view lookup that spills writes bucket files of (record ID,
  row index) pairs.
  Record IDs are keyed by the library secret and row indexes are positions in a listing,
  so a leftover bucket file shows nothing without the secret.
  `open` deletes leftovers.
- Replaced and merged segments:
  their freed blocks hold only ciphertext under keys from the library secret.
- Deleted plain files:
  the old `decisions.db` and its `-wal` (unkeyed hashes of paths,
  so anyone can test a guessed path),
  and today's other plain files that name tracks (REPO_PLAN section 4) can stay readable in freed blocks,
  filesystem snapshots (ZFS,
  btrfs) and backups after the app deletes them.
  Overwriting before deleting helps only where a filesystem writes in place (ext4,
  NTFS,
  FAT on a hard drive);
  on SSDs and on copy-on-write filesystems such as ZFS it can't reach the old blocks.
  Say so in the release notes,
  so people who keep snapshots know the old files are in them.

## 2. Requirements, in the owner's words

- Speed:
  "We gotta still use XXH3.
  Speed is a major consideration too."
  "Also heavily penalize fs reads";
  "many music library devices are still crappy sd cards,
  usb drives,
  hard drives,
  emmc."
- "We also want the cache to rescan as few tracks as possible each time."
  "We should still try to avoid re-measuring where possible.
  We're not aiming for perfect perfect here."
- "people frequently put music on another disk";
  "the music player must support media on read only disks".
  Nothing is written next to the music:
  this design concluded that,
  and for a library that can be written the owner decided otherwise on 2026-12-23.
- Identical songs in different folders (links,
  clones,
  copies),
  nested and overlapping opened folders,
  and Android's media library must not force re-measuring.
- "Must survive reboots".
  "Lockers everywhere":
  the library secret is sealed by the OS keystore and by locks.
  The no-keystore fallbacks offered (memory only,
  a passphrase each launch,
  a key file beside the cache):
  "All 3 are not good options".
- "Whole program must not get stuck while keystore is not unlocked.
  We must inform user whenever this happens AND it is consequential for the current screen/opened dir."
  "And be careful with Android media store."
- Zero encrypted writes while nothing changes:
  "Nah,
  I meant 0 writes to the encrypted parts or modifying the encrypted parts or deleting them."
  Unencrypted parts may change.
- Crashes:
  "We don't really need to defend against crashes,
  do we?"
  So no journal;
  saves swap in whole.
- Memory:
  "Can we bound memory of this part to min(100MB,
  system_total_mem/128)?"
  "Disk is almost always more expensive than memory (in terms of perf).
  If we have mem in the 1% of situations we encounter,
  use mem."
  "we shouldn't exclude users who have only 2G ram but have like a billion tracks.
  That would be a correctness issue."
  "The lock rebuild doesn't need this cap,
  I believe?"
  On 2026-12-22:
  "We're supposed to measure and cache on disk and cache in memory aggressively and only evict what doesn't fit."
- Crypto:
  prefer "packages already in my repo's catalog".
- ZFS:
  "ZFS is first class."
- Reading for the screen:
  "Only one dir is visible at a time in the right (widescreen) pane."
  "the average artist has like <= 1k tracks."
  "Real trees are also sometimes very deeply nested."
  "optimizing for the average (best or good user) case is still the way to go for averagely best performance.
  We just need to ensure the edge cases are acceptable too."
  "There is a trap in Android Media store - it shows everything flat and we can't do much about that."
  "nothing ever should block showing the tracks."
  "most screens have 8k pixels max from top to bottom."
  ""Read ONLY what's on screen" is wrong.
  Because people scroll."
  "Each direct subDir displays everything in it when opened,
  recursively."
  "One random read can do considerably more than getting the data of 160 rows."
  "Aim for O(log n) or less",
  but "only as a loose rule":
  "Do not sacrifice actual perf to satisfy that rule."
  "We're not really solving the general general general problem here."
- Saves:
  "Saves must be automatic and have little delays,
  both in the act of saving and both in should save -> triggering save."
  "I'd prefer save and merge to be the same thing."
  And of the cache file itself:
  "We want to keep it as non-complex as possible."
- "No storing dir names plaintext."
- Resuming:
  "Give the resume position that 1s limit too."
- A broken keystore:
  "Don't forget our music player still needs to work well (or as well as it can be) when OS keystore is broken (in all kinds of ways)".
  "Follow the principle of warn when appropriate at appropriate delays and graceful degration."
  "We don't have to work PERFECTLY when keystore is broken."

## 3. How a folder opens, and what reads the cache

Tracks show at once from the listing;
nothing ever waits for the cache to show them.
The cache fills in each row's true peak (and its length when it has one;
otherwise the header probe gives the length,
as today) and the gain of the track about to play.
What the player shows and needs,
read from the repo:

- One page at a time (`pagination.rs`,
  `walk_order.rs`,
  `scan_stream.rs`).
  A page is one top-level folder of the opened folder with its whole subtree,
  in walk order:
  a folder's own files in natural order,
  then its subfolders,
  depth first.
  Loose files at the opened folder's root go to letter pages,
  A to Z and one `#` page for digits,
  symbols,
  CJK and other letters.
  Android pages the media library the same way,
  over its relative paths with `Music` stripped when every track sits under it (`RelPath.kt`,
  `DisplayRoot.kt`):
  a flat Music folder gives letter pages,
  and Music's subfolders folder pages.
  One page holds most of the library only when some tracks sit outside Music (in Download,
  say),
  which keeps `Music` as one page,
  or when everything sits under one folder inside Music.
- On that page,
  the rows on screen first,
  then the rows around them,
  since people scroll.
  Rows are at least 48 px tall,
  so a 1080p window or a phone shows about 20 rows and an 8K-tall screen (7,680 px) at most 160
  (`ui/tracks.slint`;
  Android's `TrackListPane.kt` reports its first visible row).
- The playing track's gain,
  before its first sample (`peak_swap.rs`;
  a miss plays at the -1 dBTP ceiling meanwhile,
  as today).
- The next track's gain when it's staged for gapless playback (`controller_audio_track_end.rs`).
  In order,
  Shuffle this folder and Repeat track take it from the page already read;
  Shuffle all picks anywhere in the opened folder,
  and the player then shows that track's page,
  so a pick reads its page.
- At idle:
  which tracks still need measuring (the sweep).
- Never:
  search (names only,
  `search_index.rs`),
  the listing,
  the queue.

Nothing in the player needs a whole-library read before the user can act.

1.  List the folder,
    depth first,
    streaming.
    Size,
    modified time (mtime) and btime come with the listing;
    no file is opened.
2.  As each folder's subtree finishes listing,
    try that folder's time locks (`Cache::try_folder_locks`).
    The first album folder usually opens the library secret,
    with no reads of the music.
    Folders that only hold one subfolder are skipped:
    their subtree is that subfolder's,
    so their locks would be the same records
    (`flow::pass_through`;
    real trees have chains of these).
    The unit's root locks are tried when the whole unit is listed.
3.  If no folder's locks opened,
    use the keystore's answer (section 8;
    it was asked quietly at launch).
    A locked keyring never blocks:
    tracks wait.
4.  If both failed,
    try the Opus locks (section 10).
    Opening one reads about 10 files.
    If nothing opens and the keystore isn't waiting on the person,
    a new store starts beside the old one,
    which is kept (section 8a).
5.  Fill in the page's true peaks (`Cache::lookup` with the rows' clusters from `Cache::clusters`).
    A page's size+time records sit side by side in the store (section 5,
    clusters),
    so one read brings the whole page in when its records span at most 512 KiB:
    about 11,000 tracks,
    so every page but a few flat dumps and a whole-library page.
    512 KiB is what a hard drive streams in the time of one seek;
    the same size is used on every disk,
    since it costs flash only a few milliseconds more on the widest pages.
    The screen's rows come from that read,
    and so does the rest of the page:
    scrolling within it reads nothing.
    A wider page reads the folders on screen instead,
    one read each,
    then the ones around them as the list scrolls;
    a folder wider still (a flat folder of over about 11,000 files) is read row by row,
    its rows side by side.
    Rows saved after the rest of their page sit in a newer,
    smaller segment until a merge brings them together,
    and cost a read each until then.
    - When the size+time records fit in memory (46 B a track within 7/8 of the cap:
      about 300,000 tracks at 2 GB of RAM,
      about 1.9 million from 12.5 GB),
      they're read whole at idle after the first screen,
      one sequential read per file (`Cache::preload`),
      and kept;
      every lookup after that reads nothing.
      The same on every disk:
      with a page costing about 17 ms on a hard drive,
      reading the whole cache first no longer pays.
    - A row missing from the cache reads the file's header for its content ID (section 4):
      1 or 2 small reads.
6.  The playing track and the next one:
    one lookup each,
    which brings in their page (nothing when the page was read already or the cache is held in memory).
7.  At idle,
    the sweep's pass over the opened folder:
    from memory when the cache is held;
    otherwise one batch sorted by record ID,
    so each chunk of the store is read once (section 6).
    Not in small batches:
    once the store doesn't fit in memory,
    each small batch reads the same chunks again (measured below).
8.  Measure only audio whose content ID has no measurement under the current identity.
9.  Write only what's new:
    new records become a new segment (section 6),
    and only folders with new or changed files get new locks.
    With nothing new,
    nothing is written.
    Saves start by themselves,
    about 2 seconds after the last change and at most 10 seconds after the first unsaved one,
    and when a page is left or the app goes to the background (section 6).

### 3a. How soon true peaks show, measured

`reference/examples/read_path.rs` on a messy tree:
artist folders of 1 to 120 albums (log-uniform,
so a few pass 1,000 tracks),
albums of 1 to 60 files,
disc subfolders,
loose files,
one-file folders,
flat download folders of up to 8,000 files,
compilations,
genre/artist/album trees,
and chains of 8 to 40 single-subfolder folders.
Each page is a top-level folder's subtree,
as the player pages it.
The cache is built as a first sweep would save it (1 MiB at a time,
merged by tier),
then every scenario starts cold (store reopened,
nothing cached).
Hard drive:
5.6 ms per seek plus 100 MB/s.
SD card:
0.67 ms per seek plus 10 MB/s.
The cache lives in the app's own data folder,
usually on an SSD or the phone's own storage,
so both are the slow end (a hard-drive laptop,
a Raspberry Pi booting from SD).

Times are when the screen's true peaks appear,
hard drive / SD card.
Ranges cover a median artist page,
an artist page of about 1,000 tracks,
the biggest flat download folder (about 8,000 files;
the SD card's top figure is that page's whole 0.38 MB read),
and the deepest chain (43 folders).

The columns are Library,
RAM;
First screen,
1080p (20 rows) or 8K tall (160);
Rest of the page;
A Shuffle all pick;
Size+time records whole,
at idle;
Idle pass when not held.

#### 4,500 (the owner's size), 2 GB

- First screen:
  17-18 ms / 3-10 ms
- Rest of the page:
  0-6 ms / 0-1 ms
- A Shuffle all pick:
  1.3 ms / 0.6 ms
- Size+time records whole,
  at idle:
  0.21 MB:
  19 ms / 23 ms
- Idle pass when not held: -

#### 100,000, 2 GB

- First screen:
  17-29 ms / 3-37 ms
- Rest of the page:
  0-45 ms / 0-7 ms
- A Shuffle all pick:
  4.9 ms / 4.8 ms
- Size+time records whole,
  at idle:
  4.6 MB:
  0.11 s / 0.47 s
- Idle pass when not held: -

#### 1,000,000, 2 GB

- First screen:
  17-21 ms / 3-40 ms
- Rest of the page:
  0-0.17 s / 0-28 ms
- A Shuffle all pick:
  15 ms / 11 ms
- Size+time records whole,
  at idle:
  doesn't fit
- Idle pass when not held:
  46 MB:
  0.66-0.72 s / 4.7 s

#### 1,000,000, 12.5 GB and up

- First screen:
  17-21 ms / 3-40 ms
- Rest of the page:
  0-0.17 s / 0-28 ms
- A Shuffle all pick:
  15 ms / 11 ms;
  0 once held
- Size+time records whole,
  at idle:
  46 MB:
  0.65 s / 4.7 s
- Idle pass when not held: -

#### 10,000,000, 2 GB

- First screen:
  17-105 ms / 4-54 ms
- Rest of the page:
  0 / 0
- A Shuffle all pick:
  31 ms / 12 ms
- Size+time records whole,
  at idle:
  doesn't fit
- Idle pass when not held:
  462 MB:
  4.9 s / 46 s

#### 10,000,000 under 168 KiB (a billion's ratio of memory)

- First screen:
  17-372 ms / 4-89 ms
- Rest of the page:
  0-0.17 s / 0-69 ms
- A Shuffle all pick:
  70 ms / 14 ms
- Size+time records whole,
  at idle:
  doesn't fit
- Idle pass when not held:
  462 MB:
  4.9 s / 46 s

The whole library as one page (a root holding only a Music folder,
or Android's media library with some tracks outside Music),
built and clustered as that one page:
13 ms / 22 ms at 4,500 tracks (one read of it all),
23-40 ms / 4-10 ms at 100,000,
and 34-62 ms / 7-14 ms at 1,000,000 per screen,
phone to 8K tall,
a fling to the middle included:
it reads the folders on screen.
Row by row,
the same first screens took 0.14-0.2 s (1080p) and 0.88-1.06 s (8K tall),
on a hard drive at 1,000,000 and 10,000,000 tracks.
A save of one page's newly measured rows (about 180,
26 KB) took about 1 ms here,
with no fsync.

At 10,000,000 tracks a page whose records sit outside the largest segment costs more:
a cold lookup tries segments largest first,
about 3 reads each (two index chunks and the data),
and the first sweep left that library in 15 segments,
so some pages took 18 reads (0.1 s on a hard drive).
A per-segment filter of the pages each holds would cut that to about 3,
at about 0.3 B a track of memory and one more thing in the file format;
not adopted,
since the result is already well inside the bar.
The 168 KiB row stands for a billion tracks' ratio of memory,
which is what the idle pass depends on;
there the chunk cache is smaller than a page,
so pages read folder by folder.
A billion tracks on 2 GB still has a 7.2 MiB chunk cache,
so its page reads are like the 2 GB row's plus an index level:
about 0.1-0.2 s on a hard drive at worst (estimated,
not run).
The idle pass scales with the library,
about 46 GB at a billion tracks:
roughly 8 minutes on a hard drive and 77 minutes on an SD card (scaled from 10,000,000,
not run);
nothing the user does waits for it.

The owner's bar was the first screen's true peaks within about a second on a hard drive,
with nothing blocking playback;
every setup measured now meets it with room to spare.
The slowest first screens are a whole-library page on a hard drive (62 ms at 1,000,000 tracks for 160 rows),
and on an SD card,
the flat download folder (40 ms,
its 0.38 MB read whole).

Culled,
measured on the same tree:

- Page runs:
  a second file holding each page's true peaks in walk order,
  found through a page directory read at open.
  One read per page too,
  but a second file type with its own directory,
  versions and cleanup.
  Clustering the records the store already has gets the same read with no new file;
  the owner wants the cache file "as non-complex as possible".
- A smaller read size on flash (64 KiB):
  a few ms better on the whole-library page,
  a few ms worse on wide pages.
  One size for every disk is simpler,
  and needs no check of the disk's kind.
- Reading the whole cache first on a hard drive:
  it paid when a first screen cost up to 0.9 s there;
  a page now costs about 17 ms.
- Album packs (one record per 16 files of a folder,
  keyed by the folder's files):
  clusters do the same job for whole pages,
  with no second copy of anything.
  Code and figures:
  `music-player-prototypes/packs-culled/`.
- Catching up in small batches once the store no longer fits:
  at 1,000,000 tracks,
  batches of 4,096 read 14.5 GB where one sorted batch reads 59 MB.

If no lock opens,
the keystore has no secret (or there is no keystore) and no Opus lock opens,
the old store can't be read here.
It is not deleted:
a new library secret starts a new store beside it,
and the old one comes back when any of its folders' locks open it or the keystore gives its secret again (section 8a).
If the keystore exists but waits on the person,
the open reports Waiting instead and starts nothing.

### 3b. Resuming where you left off

The same bar holds for the resume position:
"Give the resume position that 1s limit too."
Today the player lists the whole opened folder before it restores the selected track
(`Command::Restore` calls `scan_root_into_queue`,
then looks up the saved path),
so a large library waits for the whole walk.
And the design so far kept the selected track as an opaque ref that only a search of the library could match.

The session file (`session_record.rs`;
Android's `SessionStore.kt` and `LibraryRoot.kt`) keeps two parts:

- Plain:
  the path of the folder opened in the app (on Android its tree URI,
  or the media library),
  the position,
  volume,
  playback mode and the rest,
  as today.
  The owner:
  "No,
  top level folder isn't secret",
  meaning "the folder opened in the app,
  not direct subDirs in the top level dir":
  the folders inside it stay sealed.
  Position updates while playing write nothing encrypted.
- Sealed:
  the selected track's path inside the opened folder (on Android its URI and display name),
  in AES-256-GCM under `h(DOMAIN_SESSION, K)[0..32]` (`derive::session_key`) with a random nonce.
  About 100 bytes,
  written only when the selected track changes.

At launch:

1.  Read the plain part,
    ask the keystore quietly (section 8a) and start listing the opened folder at the same time.
    `K` comes from whichever answers first:
    the keystore (one call) or the first album folder's locks (no reads of the music).
    `K` opens the sealed part.
2.  Open the selected track by its path,
    read its header and seek to the saved position,
    as `decode.rs` does (symphonia,
    `SeekMode::Accurate`).
    Measured (`seekbench`,
    symphonia 0.6.1,
    a seek to three quarters of the track):
    Opus from 5 minutes to 2 hours 59-88 ms on a hard drive and 42-58 ms on an SD card,
    FLAC 79 ms and 16 ms,
    MP3 41 ms and 0.3 s (symphonia reads an MP3 up to the position:
    3 MB).
3.  Its gain and true peak:
    one cache lookup,
    which brings its page in (section 3a:
    17-105 ms on a hard drive).
4.  List the selected track's page first,
    so its rows show around it,
    then the rest of the opened folder.

So the track waits at its position,
paused,
with its gain,
in about 0.1-0.2 s on hard drives and at worst about 0.4 s (an MP3 on an SD card),
whatever the library's size.
The rest of the walk,
the search index and the idle pass follow in the background.

With the keystore broken in any way (locked,
unreachable,
lost),
the folder still reopens by itself,
since its path is plain,
and its locks give `K`,
which opens the selected track:
the same resume,
after the first album folder's listing instead of one keystore call.
Only if no lock opens either (the files have new times,
and no Opus lock opens) does the folder show without the selected track,
since the track's path is sealed under a secret that didn't open.
Section 8a has the rest.

## 4. Content IDs (the copy check)

A content ID is 128 bits that stay the same for a copy,
a move or a tag edit and change when the audio changes.
Records are found by it,
so copies share one measurement.

The columns are Format,
Reads,
and What goes in.

### FLAC

- Reads:
  1 read of 4 KiB
- What goes in:
  STREAMINFO (34 bytes from offset 8):
  sample rate,
  channels,
  bits,
  total samples,
  the audio MD5.
  An all-zero MD5 falls back to the raw check.

### Ogg Opus

- Reads:
  4 KiB head + 24 KiB tail
  (a third read of up to 65,307 bytes if the last page is longer)
- What goes in:
  OpusHead pre-skip and output gain,
  then the last page's serial,
  granule position and payload.
  The last page must end exactly at the end of the file and pass its CRC.

### Anything else

- Reads:
  First and last 64 KiB (one read if the file is 64 KiB or smaller)
- What goes in:
  Size,
  head,
  tail.

The ID is `XXH3-128` over a format code and the parts (`content::id`).
Measured on fake libraries shaped like the owner's:
tag edits on 10% of the library re-measure 488 tracks instead of 6,463.
Two people who download the same video with yt-dlp get different Ogg serials,
so different Opus content IDs.

Format is chosen by file name (`content::Format::from_name`):
`flac`;
`opus`,
`ogg`,
`oga`;
everything else.

## 5. Records and lookup

### Keys and inputs (`derive.rs`)

`h(parts)` is SHA-512 over each part as a little-endian u32 length and its bytes.
Every use has its own domain string,
the first part (`derive::DOMAIN_*`,
all ending in `.v1`).

- Library secret `K`:
  32 random bytes,
  made once (section 8).
- Salt:
  8 random bytes in the plain file `salt`.
  It only varies lock member choice and the lock file key.
- Stat input:
  size (u64 LE) and mtime in ns since the epoch (i128 LE).
  When the mtime is a whole second,
  it enters modulo 15 minutes (section 9b) and the file name is appended (UTF-8).
  FAT32's 2-second times and Android's whole-second media library times can put two songs on one size and time;
  the name tells them apart,
  and copies keep it.
- Name input:
  size (u64 LE),
  then the parent folder's name and the file name,
  each as a u16 LE length and UTF-8 bytes.
  The folder name is there because two songs can share a size and a file name ("01.flac" in two albums);
  a test in `reference/tests/flow.rs` caught that mix-up with the file name alone.
- Measure input:
  content ID (u128 LE),
  then the cache identity:
  policy ID,
  meter ID,
  decoder stack ID (u64 LE each) and schema version (u32 LE),
  as `truepeak_core::CacheIdentity` has them.

### Record layout (`record.rs`)

`ID (8 bytes, big-endian) | version (1) | (value | 4 zero bytes) XOR keystream`

- `o = h(domain, K, input)`.
  The ID is `o[0..8]`,
  except a size+time record's,
  which is clustered (below).
  Version 0's keystream is `o[8..64]`.
  Version `v > 0` uses `h(domain, K, input, [v])[0..56]`,
  so a rewritten record never reuses a keystream.
- Values:
  a stat (size+time) record holds the content ID (16 bytes),
  and the file's measurement once there is one (17 bytes;
  seventeen 0xFF bytes before):
  46 bytes a record.
  Name records hold the content ID:
  29 bytes.
  Measurement records hold the decision (17 bytes:
  kind u8,
  gain f32,
  measured peak f32,
  duration f64,
  little-endian):
  30 bytes.
- A stat record is written without a measurement at version 0,
  and with one at one more than the measurement record's version,
  so measuring a file,
  or an exact measurement replacing an estimate,
  writes the next version.
- A record decodes if its 4 check bytes come out zero.
  Among records with the input's ID,
  the newest version that decodes wins (`record::pick`).
  Equal IDs from different inputs are expected (about 0.03 pairs per array at a billion tracks)
  and are kept side by side.
- An exact measurement replacing an estimate is written as the next version.
  Nothing is deleted in place.

So 105 bytes per track (46 + 29 + 30).
The measurement is stored twice on purpose:
in the stat record,
so a measured file is found in one read (the screen's case),
and in the measurement record,
keyed by content,
so a copy found by name or content reuses it.
An earlier layout (88 B,
stat records holding only the content ID) needed two reads per row;
the page's earlier "84 B" assumed a 13-byte decision.

### Clusters (`record::cluster_keys`, `record::stat_id`)

A size+time record's ID is its row's cluster (40 bits) followed by the top 24 bits of the record's own ID
(`o[0..8]` above).
The cluster is the page's key (24 bits),
then the folder's key (16 bits):

- A folder's key:
  the smallest own ID (`o[0..8]`) among the size+time records of the folder's own files,
  hashed:
  `h(DOMAIN_FOLDER, K, smallest)[0..2]`.
  The page's key:
  its first folder's smallest (the folder of the page's first row in walk order),
  hashed:
  `h(DOMAIN_PAGE, K, smallest)[0..3]`.
- So in every segment a page's records sit together,
  each folder's together within them,
  and one read of that span brings a page in (`Store::prefetch_range`,
  section 6).
- Only sizes and times go in,
  never a name:
  with `K` alone nobody can test whether a folder or page exists
  ("No storing dir names plaintext.").
  With `K` the grouping does show how many rows each page and folder holds.
- Renaming or moving a folder moves nothing.
  A new file whose own ID is below its folder's smallest moves that folder's records,
  and the whole page's when it's the page's first folder;
  so does removing the smallest.
  Moved rows are found by name in one sorted pass and written under the new cluster.
  The same file on two pages (a folder opened,
  then its parent) gets a record in each page's cluster,
  found by name the first time.
- A letter page (the opened folder's loose files under one letter) is a page of its own:
  its key comes from its own files,
  so a flat folder split A to Z reads one letter at a time,
  one read each.
- Equal IDs:
  24 bits per record within a folder's cluster gives about 0.03 equal pairs in a 1,000-file folder;
  they are handled like any equal IDs.
- Name and measurement records keep plain IDs:
  they are read one at a time,
  only on misses.

### Lookup order (`flow.rs`, `Cache::lookup` and `resolve`)

0.  Bring the page's records in:
    one read of the page's span in the largest segment,
    when it is at most the read size (512 KiB,
    `Cache::set_read_size`;
    at most half the chunk cache);
    otherwise one read per folder on screen.
    Whole-folder lookups (more than 4 pages) skip this and do their one sorted pass.
1.  Stat records for every file in the view,
    in one batch.
    A stat record carrying a final measurement settles the file:
    one record read.
2.  Name records for the misses.
    A name hit also writes a stat record for the file's current size and time.
3.  Measurement records by content,
    only for files without a final measurement in their stat record.
    A stat record found behind its measurement record (a copy measured elsewhere,
    an estimate made exact) gets a newer version.
4.  For files still unknown,
    the caller reads the content ID (section 4) and calls `resolve`,
    which writes the name record (and the stat record,
    when a measurement exists),
    and returns the measurement if one exists.
    Measuring writes the measurement record and the file's stat record carrying it
    (`Cache::put_measurement` takes the file).

Measured:
0 reads to reopen an unchanged library,
after renames,
and for copies that keep their names.

Small lookups probe the store's segments largest first and stop at the first segment that settles the record
(`Store::get_until`):
name records are written once per input,
and a measurement of any kind but a probe estimate is never replaced,
so a stat record carrying one settles too.
An estimate keeps the lookup going to find an exact successor;
a test covers that.
At 1,000,000 tracks this cut the first screen from 661 reads to 126.

The segment that settled the last lookup is probed first (`Store::last_hit`,
per array).
A folder's tracks are measured and saved together,
and merges keep them together,
so the next row on screen usually sits in the same segment.
Only the probing order changes,
never a lookup's result.
At 10,000,000 tracks under a 168 KiB cap,
a 1,000-track artist page's first screen went from 273 reads (1.2 s on a hard drive) to 84 (0.37 s);
a Shuffle all pick,
whose tracks share nothing,
went from 48 to 54 ms.

## 6. The encrypted store (`store.rs`)

A store is a set of immutable segments plus two plain manifests.
Three stores share the format:
`ids/` (name records,
one array),
`measure/<identity dir>/` (measurement records and stat records,
two arrays) and `locks/<unit id>/`.

- Each segment holds,
  per array,
  its records sorted by ID in 4 KiB chunks,
  each sealed with AES-256-GCM.
  The nonce is the segment's random 40-bit ID (5 bytes),
  the store family,
  the array,
  the level and the chunk number (u32).
  Keys:
  `h(DOMAIN_OUTER, K, [family])[0..32]`;
  lock stores use a key from the salt (integrity of the format only,
  since lock records are made to be public).
- Above the data,
  index levels of 9-byte entries
  (a chunk's first ID and a flag when that chunk starts inside a run of equal IDs) until one chunk holds a level.
- Files are `s{segment id, 10 hex}-a{array}-l{level}`.
  Two manifests,
  `manifest-a` and `manifest-b`,
  take turns:
  each holds a sequence number,
  every segment's ID and per-level chunk counts,
  and a last line `check <XXH3-64 of the lines above>`.
  `open` takes the newer one whose check holds,
  drops any segment it lists whose files are missing,
  and deletes files it doesn't list and any temp or bucket leftovers.
- A save writes the segment's files and the next manifest (temp names,
  then renames) with no fsync,
  so a save costs about what it writes.
  A crash can lose the last save:
  its segment fails its checks or is missing and is dropped,
  or its manifest is torn and the other one opens;
  those tracks are measured again.
  Nothing older is at risk,
  because a merge (below) fsyncs its output and its manifest before it deletes the segments it replaces.
- Lookups take the last chunk starting at or below the ID;
  if its flag says the run started earlier,
  they go back to the last chunk starting below it.
  Every record with an equal ID is returned for `pick`.
- A chunk that fails to decrypt drops its whole segment from the manifest;
  its tracks are re-measured,
  never misread.
- A save adds a segment,
  and when 8 segments then share a size tier,
  the same save merges them (streaming k-way merge):
  saving and merging are one step ("I'd prefer save and merge to be the same thing.").
  A merge is rarer the bigger it is:
  the largest at 10,000,000 tracks happen only while a library that size is first measured.
  Lock stores never merge:
  they are rebuilt whole instead (section 9).
- Range reads (`prefetch_range`):
  every record whose ID lies in a range (a page's or a folder's cluster) into the chunk cache,
  one read of the span's side-by-side chunks per segment,
  trying segments in lookup order and stopping at the first that holds any of it.
  When the largest segment's span is over the read size nothing is read,
  and the caller asks for each folder's range instead.
- Whole-view lookups (`batch`) sort (ID,
  track) pairs in memory when they fit the transient budget,
  else split them by ID range into bucket files (fan-out up to 256,
  recursive),
  so each chunk is read once.
  One forward pass per segment carries across buckets;
  clustered IDs leave many buckets nearly empty,
  and the pass carries on through them rather than restarting (which cost a seek per segment each time).

When saves happen,
by themselves
("Saves must be automatic and have little delays,
both in the act of saving and both in should save -> triggering save."):
about 2 seconds after the last change,
and at most 10 seconds after the first unsaved one,
so a steady sweep saves every 10 seconds;
when unsaved records reach their share of the cap;
when a page is left;
and when the app goes to the background or exits
(Android's dataSync foreground service also stops at its 6-hour daily limit for apps targeting Android 15+).
Saves run off the UI thread.
A plain save of one page's newly measured rows (about 180 rows,
26 KB) took about 1 ms in the prototype;
a save of 1 MiB of records about 4 ms,
and the rare ones that merge up to 2.7 s at 10,000,000 tracks (this machine's disk,
merges fsynced).
There is no append log.

Zero-write rule:
an open with nothing new writes no encrypted byte and touches no encrypted file.
The test `folder_open_cycle` snapshots the cache folder and compares it after an unchanged reopen.

## 7. Memory (`budget.rs`)

- Cap:
  `min(100 MiB, total RAM / 128)`,
  total RAM from `sysinfo` (in the catalog).
  2 GiB gives 16 MiB.
- Split of the cap:
  chunk caches 5/8 (29:76 between `ids` and `measure`,
  their bytes per track),
  lock store cache 1/16,
  whole-view sort floor 1/4,
  unsaved records 1/16 (a save starts when they reach it).
  A page read takes at most half the measure store's chunk cache (7.2 MiB at 2 GiB,
  so the full 512 KiB).
- Transient sort budget:
  the larger of a quarter of the cap and a quarter of the memory available right now
  ("If we have mem ...,
  use mem").
  Past it,
  the sort spills to bucket files and still finishes.
- The lock rebuild is not capped (owner's call);
  it runs only after a change and frees everything after.

Held whole (`Cache::preload`,
section 3):
the stat records alone,
46 B a track,
within the chunk caches plus the sort floor (7/8 of the cap;
a cache held whole never sorts).
Measured with `reference/examples/read_path.rs`:
300,000 tracks fit at 2 GiB and 320,000 don't;
1,900,000 fit at 100 MiB (12.5 GiB of RAM and up) and 2,000,000 don't.
Name and measurement records stay on disk:
only copies with new times and unmeasured files read them.
The owner's library (about 4,500 tracks) is about 0.2 MB held.
Past the limit,
chunks go through the bounded cache.

At scale (scalebench,
earlier store prototype):
10 million tracks under a 168 KiB cap (a billion tracks' ratio of memory) peaked at 0.11 MiB,
a whole-library open read 554 MB of cache and 1.9 GB of bucket files,
and every track was found.
With the reference store at that ratio,
the idle pass (every row,
one sorted batch) is in section 3a;
nothing the user does waits for it.

## 8. The library secret and the keystore

- `K` is 32 random bytes,
  sealed by the OS keystore in `secret.sealed` and by the locks.
  Either opens it.
  Each store keeps 8 plain bytes,
  `check` = `h(DOMAIN_CHECK, K)[0..8]` (`derive::secret_check`),
  so a keystore item holding another secret is never used on it.
- Never block on the keystore.
  If it's locked,
  the open returns Waiting:
  lookups and measuring for that view wait,
  playback goes on without cached gain,
  and a notice shows only when the open folder or current screen has tracks waiting (section 8a).
  When the keyring unlocks,
  the open is retried.
- Ask quietly first:
  the call at launch never brings up the system's own dialog.
  Secret Service:
  `SearchItems` returns locked and unlocked items without a prompt (only `Unlock` can return one),
  and the secret is read from unlocked items only.
  DPAPI:
  `CRYPTPROTECT_UI_FORBIDDEN`.
  macOS:
  the legacy file-based Keychain ignores `kSecUseAuthenticationUIFail` for an item made by another ad-hoc signature
  (measured on macOS 26.7.5 and Sequoia,
  `doc/troubleshooting/macos-legacy-keychain-quiet-read-prompts.md`),
  so the quiet call holds `SecKeychainSetUserInteractionAllowed(false)` around the read and restores it afterwards.
  Android:
  a key that needs no user authentication shows nothing.
  Every call runs off the UI thread under a time bound,
  as the repo's D-Bus calls already do (`dbus_step_bound.rs`,
  3 s).
- Android:
  Android Keystore (an AES key in the keystore wraps `K`;
  Kotlin side),
  present on every supported version.
  Windows:
  DPAPI (`CryptProtectData`,
  current user) through the `windows` crate.
  Linux:
  the Secret Service API over D-Bus through `zbus` (both in the catalog).
  macOS:
  Keychain;
  no catalog crate covers it today
  (`objc2` is in the catalog;
  `objc2-security` is the matching bindings crate,
  not yet in it).
- If the keystore has no item but a lock opened,
  seal `K` again.
- What each keystore protects at rest:
  section 1a.

### 8a. When the keystore is broken

The owner:
"Don't forget our music player still needs to work well (or as well as it can be) when OS keystore is broken (in all kinds of ways)",
"Follow the principle of warn when appropriate at appropriate delays and graceful degration",
and "We don't have to work PERFECTLY when keystore is broken."

Every way it breaks comes to the cache as one of four answers (`library::Answer`):

The columns are How it breaks,
Where,
and Answer.

#### Keyring locked: automatic login with a keyring password, or a keychain locked with the screen

- Where:
  Linux,
  macOS
- Answer:
  Needs you

#### The app's signature changed with an update

- Where:
  macOS
- Answer:
  Lost
- How it breaks:
  releases are ad-hoc signed (`music-player-release.yml`),
  an ad-hoc signature's designated requirement is "tied to that specific version of the code" (Apple TN3127),
  and a keychain item's access list names the app by that requirement (Apple developer forums,
  DTS).
  The quiet read turns off the legacy Keychain's interaction and gets `errSecAuthFailed`,
  which is read as Lost,
  so a new generation measures again silently and no automatic ask follows.

#### No keyring program at all (common on minimal desktops)

- Where:
  Linux;
  Android on some devices
- Answer:
  Unreachable
- How it breaks:
  no session bus,
  a call past its time bound,
  a keystore error that may pass

#### The item was deleted, or another keyring program now answers (GNOME Keyring, KWallet, KeePassXC)

- Where:
  Linux
- Answer:
  Lost

#### A DPAPI blob that no longer opens

- Where:
  Windows
- Answer:
  Lost
- How it breaks:
  after an administrator forced a password reset on a local account (Microsoft KB 309408),
  or as another user or on another computer (`CryptUnprotectData` docs)

#### A new phone after a restore or a transfer

- Where:
  Android
- Answer:
  Lost
- How it breaks:
  Auto Backup copies `filesDir`,
  where `secret.sealed` lives (`allowBackup` is true in the manifest),
  but a keystore key can't be taken off the device it was made on (Android Keystore docs)

#### The item holds a secret for neither store (an app folder copied from another computer)

- Where:
  any
- Answer:
  Lost
- How it breaks:
  caught by `check`

What keeps working,
from best to worst:

1.  Always:
    listing,
    browsing,
    search,
    playback,
    and reopening the last folder at launch (its path is plain,
    section 3b).
2.  A lock opens `K`:
    the usual case,
    since the reopened folder's first album tries its locks.
    Everything works as with a keystore,
    the selected track included.
    `K` is sealed again quietly where the keystore answered Lost or Unreachable (`Unlocked::reseal`).
    No notice.
3.  Needs you,
    and no lock opens:
    rows wait for true peaks;
    nothing starts and nothing is deleted.
    Only now,
    and only if the folder on screen has rows waiting,
    the player lets the system ask the person once (the keyring's unlock prompt,
    the keychain's alert).
    If they dismiss it,
    the player doesn't ask again by itself this launch;
    the notice below has an Unlock button.
4.  Unreachable,
    and no lock opens:
    retried quietly for about 5 seconds (a few calls under the time bound),
    then as for Lost.
5.  Lost,
    and no lock opens:
    a new store starts at once beside the old one (a new *generation*),
    so measuring goes on and survives restarts.
    The old store is kept as it is.
    When its secret turns up again (any of its folders' locks,
    or the keystore giving it back),
    lookups that miss in the new store fall through to the old one,
    what they find is copied over,
    and the two secrets are chained (the old one sealed under the new one,
    in `chain`),
    so from then on the new secret opens both.
    At most two generations are kept:
    the older goes when a third would start.

Before this,
step 5 deleted the old store:
on a desktop with no keyring program,
opening a folder that had never been opened,
first thing after a launch,
cost every measurement made so far.
And a keystore item holding another secret was used as it was,
on a store it couldn't read.

Notices,
shown only when the waiting is visible and lasts:

The columns are Notice,
Shown when,
and Gone when.

#### True peaks here are waiting for your keyring, with an Unlock button

- Shown when:
  the keystore needs the person,
  no lock opened,
  and rows on screen still wait 2 s after the folder opened
- Gone when:
  the secret opens,
  or another folder is opened

#### Measuring again: your keyring isn't answering, so earlier results can't be read yet

- Shown when:
  a new generation started while an older one exists,
  and rows on screen are still being measured 2 s later;
  once per launch
- Gone when:
  the screen's rows are measured

#### The last track couldn't be reopened (a line, no dialog)

- Shown when:
  at launch,
  the folder reopened but nothing opened the sealed part by the time its first album was listed
- Gone when:
  the person picks a track

#### In settings only: no keyring, so the cache is protected only by your music files' sizes and times

- Shown when:
  no keystore answered this launch
- Gone when:
  a keystore answers

The 2 s:
a wait up to about 1 s keeps the flow of thought,
and from 1 to 10 s people feel the wait but can handle it
(Nielsen,
"Response Times:
The 3 Important Limits").
So shorter waits get no notice,
and a notice comes before the wait gets long.
The wording is the app's;
on Windows and Android it isn't a "keyring".

Where the build filled this table in:
the table leaves four things unsaid,
and the round that built the decision on 2026-12-20 chose them
(`package/music-player/truepeak-core/src/cache_keystore_notices.rs`).
The owner has not reviewed these choices,
and any of them is open to change.

- "No keystore answered" means the keystore was unreachable.
   A keystore that needs the person,
   one that has lost its item,
   and one that opened each count as an answer,
   and clear the settings line for the rest of the launch.
- The 2 s of "Measuring again" count from the moment a new generation starts while an older one exists.
- "Waiting for your keyring" also goes when a later answer no longer says that the keystore needs the person.
- The player may let the system ask once:
   the permission is given on one decision only,
   and a dismissed prompt forbids another automatic ask for the rest of the launch.
- Each platform's notices name its keystore by that platform's word,
   chosen by the rounds that built the screens on 2026-12-20:
   "keyring" on Linux as this table has it,
   "keychain" on macOS,
   "Windows sign-in" on Windows
   (its settings line reads "No Windows sign-in protection,
   so the cache is protected only by your music files' sizes and times"),
   and "keystore" on Android.
- Android never shows "True peaks here are waiting for your keyring":
   its key needs no authentication by the person,
   so its keystore never answers that it needs them,
   and there is no Unlock button there.
- "The first album is listed" is the first folder holding audio files that the listing meets.
- The desktop asks the decision every 250 ms,
   so a notice can appear up to that long after its 2 s.
- The desktop's quiet retries of an unreachable keystore last 5 s,
   with 1 s from the end of one call to the start of the next,
   so a keystore that fails at once is called five times in all.
   A call still out when the 5 s end is waited for,
   under the bound each call already has.
- Nothing asks a keystore again in a running launch unless a folder is opened or the person presses Unlock.
   The settings line therefore stays when a keyring comes up later in the launch,
   until the next folder is opened.
   Seen in the running desktop app on 2026-12-20:
   a keyring service started after launch got no call in 7 s.
- A failed call to unlock is read as an unreachable keystore,
   and "Waiting for your keyring" then goes although the item is still locked.
   Seen in the running desktop app on 2026-12-20,
   before the quiet retries were built;
   what the retries do with that answer has not been run.

Per platform:

- Android:
  leave `secret.sealed` out of backups and transfers
  (`dataExtractionRules`,
  and `fullBackupContent` for versions before 12):
  off this phone it can never open,
  so it only turns a restore into the Lost case.
  The rest of the cache can stay in backups:
  on a new phone the Opus locks (content and size,
  which a copy keeps) usually open it,
  so measurements come along.
  Auto Backup stops for the whole app past 25 MB per app (Android docs);
  at 105 B a track,
  the cache alone passes that at about 240,000 tracks.
- macOS:
  until releases carry a Developer ID signature
  (`desktop-app/HANDOVER.macos-signing-credentials.md` has the steps),
  each update makes the keychain item ask again.
  With the quiet first call,
  the locks carry `K`,
  and the person sees the keychain's alert only in step 3's case.
- Linux:
  with automatic login and a keyring password,
  the keyring stays locked until something asks.
  The quiet call doesn't ask,
  so a folder that opens by its locks never brings up the unlock prompt.

Culled:

- Deleting the old store when nothing opens (the old behaviour).
- Measuring in memory only until the old secret turns up:
  on a desktop with no keyring program,
  nothing measured in a folder never opened before would survive a restart.
- A name-free hint for finding the last folder without a keystore
  (inode numbers and places among siblings;
  `music-player-prototypes/resume-hint-culled/`):
  not needed once the opened folder's path is plain.

Tests:
`reference/tests/keystore.rs`.

## 9. Time locks (`locks.rs`)

A lock hides `K` behind a small set of files' sizes and times,
so the store opens without the keystore when the same files are present.

- Unit:
  each top-level opened folder,
  split where a mount point starts inside it (st_dev changes during the listing).
  Android:
  one unit per volume.
  A unit is named in the sealed `units` file by its content,
  never its path
  (with its lock folder ID,
  a digest of its listing
  and a sample of 64 hashes of its files' sizes and times):
  `h(DOMAIN_UNITS, K, smallest size+time ID of its first folder, that folder's depth)` (`flow::unit_key`).
  With `K` alone nobody can test a guessed path.
  A folder and its parent opened as units differ by the depth.
  A unit whose first folder changes gets a new name and keeps its lock folder:
  the sample says that it is the same unit.
  Once the `units` file is written,
  a lock folder that it does not name is removed;
  a `units` file that cannot be read or written removes nothing.
- Per unit:
  the root folder gets `L_ROOT = 128` locks;
  every subfolder whose subtree has at least `MIN_FILES = 8` tracks gets `L_SUB = 16`.
- Lock `j` of a folder ranks the folder's files by `mix64(XXH3_64_seed(salt, size) ^ (j+1) * 0x9E3779B97F4A7C15)`,
  ties broken by member digest,
  and takes the `K = 8` lowest as members.
- Member digest:
  `XXH3-128(size u64 LE | mtime i128 LE [| btime floored to 10 ms, i128 LE | "created"])`.
  btime joins a member only when that member's own mtime is a whole second,
  and then both times enter modulo 15 minutes (`locks::member_digest`,
  section 9b).
  Owner's pick,
  "Per file",
  after the evidence in section 9a.
- Locator and mask:
  `h(DOMAIN_LOCK, salt, j u64, sorted digests)`;
  the record is `locator (16) | mask (32) XOR K`.
  Records sit in the lock store under the locator's first 8 bytes.
- Opening takes the `K + EXTRA = 10` lowest-ranked files and tries every 8-subset (45),
  so up to 2 changed or new files among them still open the lock.
  Root first,
  then subfolders by depth;
  one open lock is enough.
- After a view's lookups,
  if anything in the unit changed (a file not found by size and time,
  or another digest of the listing),
  new locks are appended for the root and for each folder holding such a file.
  On the desktop a renewal always covers every listed track,
  never only the part a sweep asked for,
  and waits until one track in sixteen has changed since the locks were written;
  fewer changes wait for the next start (`actor_relock_scope.rs`).
  Old locks stay and are never read back.
  When stored locks would pass twice a fresh build,
  the unit's locks are rebuilt whole (temp files and rename).
  Measured at 100,000 tracks:
  no lock-file reads,
  0.12-0.15 s of CPU per change,
  40.7 MB of lock writes a year;
  after a year,
  170 of 200 albums still open on their own.

### 9a. btime, per file

btime is the file's creation (birth) time,
not Linux's ctime (the status-change time).

- Why:
  whole-second mtimes are the ones others can share or guess:
  FAT32's 2-second times,
  an archive's times,
  one time stamped on a whole album.
  The owner's own listing has 3 albums (57 files) where every file carries one shared even-second mtime.
  On a disk that otherwise has fine times,
  those albums' locks rested on size plus that one time:
  0 bits if the time came from an archive anyone can get,
  about 24 bits if it must be guessed within a year.
  With btime,
  someone also needs when each file landed on your disk.
  Using the listing's ctime as a stand-in for that,
  files landed 43-496 ms apart and scatter by 74-145 ms around a size-based model:
  about 5 bits a file at 10 ms,
  roughly 58 bits for an 8-file lock if they know the day.
- Each member decides for itself,
  so one changed file never changes another member's digest
  (deciding per folder was culled earlier:
  new downloads in a folder broke every lock in it).
- Read it through Rust's `Metadata::created()`.
  On Linux (glibc) std already asks statx for btime in every stat,
  so it costs nothing extra;
  measured statx with btime vs without:
  +8-10 ns a file on ext4,
  XFS and btrfs.
  No filesystem needs an extra read for it.
  Windows:
  `FindFirstFile`/`FindNextFile` return it.
- Where it exists (kernel sources checked):
  ext4,
  XFS,
  btrfs;
  OpenZFS (crtime via statx since a change committed in August 2021);
  vfat on Linux 5.19+ (10 ms;
  before 5.19 Linux showed FAT's creation time as ctime and wrote ctime changes into it,
  so never fall back to ctime);
  exfat (10 ms);
  ntfs3 (100 ns).
  Missing:
  ntfs-3g (FUSE;
  measured),
  FUSE daemons without statx support,
  Android's media library and folder picker (the player's queries have no creation column).
- Copies:
  on Linux every copy gets a new btime,
  even `cp -a` and `rsync -a`,
  which keep mtime;
  moves within a filesystem,
  in-place writes and `touch` keep it.
  Windows copies get the current time and moves keep it (Microsoft KB 299648).
  ZFS snapshots,
  clones and `zfs send`/`zfs receive` carry the file records as they are,
  so btime survives them.
- Cost of the rule:
  after a copy that gives new btimes,
  locks whose members have whole-second mtimes stop opening;
  the unit's other locks,
  the keystore or the Opus locks open it instead.
  On a FAT32-only card every member is whole-second,
  so a copied card needs the keystore or an Opus lock,
  as before.
- Not used:
  btime in the stat key (copies would miss it);
  a size+btime hint to skip the copy check after tag edits
  (saves one 4 KiB read per retagged FLAC,
  but trusts that a file rewritten in place,
  such as a WAV re-rendered by an editor,
  kept its audio);
  btime to tell copies apart (copies should share results).

This replaces the earlier per-disk "coarse time" verdict,
its plain `disks` file and the fs-id call.
The player doesn't need `monochromatic-fs-id` for the cache.
(Checked anyway:
`package/fs-id/core-rust` resolves through `findmnt` on Linux,
about 3.1 ms a call here,
and on ZFS it can only give a per-boot ID.)

### 9b. Time shifts on FAT, with no retries

FAT stores local time with no zone.
Each OS turns it into UTC with an offset of its own:
Windows with the current zone and daylight-saving setting,
even for a file written in the other season
(Microsoft,
"File Times",
which also notes `GetFileTime` keeps a cached value until restart);
Linux with the kernel's zone (`sys_tz`,
which systemd sets at boot),
unless the mount sets `tz=UTC` or `time_offset` (`fs/fat/misc.c`);
Android with whatever its own mount uses.
So the same card reads an hour apart after a daylight-saving change,
and further apart in another zone.

Recovering each platform's offset to get back the raw local time doesn't hold up:
Windows applies two different offsets through two APIs,
and Android's apps can't see the FAT mount under its storage layer.

Instead,
every such shift is a whole number of 15-minute steps:
every offset in the tz database from 1990 to 2039 is a multiple of 15 minutes (checked over all 599 zones).
So whole-second times enter the stat key and lock members modulo 15 minutes (`derive::SHIFT_STEP_NS`),
and a shifted card matches exactly,
with no retry.
The test `a_fat_card_read_with_another_time_offset_still_opens` reads one at +1 h,
-1 h,
+5:45,
-0:30 and +12:45:
0 reads,
0 measured,
opened by its own locks.

Cost:
the hour part of a whole-second time no longer counts.
For locks that's the first member's position within the day:
the 3 albums in section 9a go from about 58 bits to about 51.
exFAT stores a UTC offset with each time where the writer sets it (Windows does),
and its 10 ms times aren't whole seconds,
so it is keyed as before.

### 9c. Android: the media library and the folder picker

The same files reach the player two ways:
Android's media library (whole-second `DATE_MODIFIED`,
the volume as the unit),
and the folder picker (millisecond `COLUMN_LAST_MODIFIED`,
the picked folder as the unit).
Both give the same size,
file name and parent folder name.

Test `android_media_library_then_folder_picker_and_back`:
the media library resolves every file and its sweep stops after measuring half;
then the folder picker opens the same files.
Its stat keys differ (other times),
so it finds every file by size and names:
0 file reads,
and only the half not yet measured is measured.
Its times aren't whole seconds,
so the media library's locks don't match it and Android's keystore opens it
(present on every supported version;
it doesn't prompt).
Going back to the media library then opens by its own locks:
0 reads,
0 measured.
Measurements are keyed by content,
so a sweep stopped in one view is picked up by the other.
Today's player keys by the document URI,
which differs between the two views,
so the same switch re-measures everything.

## 10. Opus locks

The same lock machinery over a folder's Opus files only,
with salt `salt ^ 0x6f707573`,
and member digest `XXH3-128(content ID u128 LE | size u64 LE | "opus-lock")`.
Built from content IDs the cache already knows,
and from nothing else:
building or renewing a lock opens no music file.
The owner,
2026-12-23,
after both apps had been found opening the library's files one by one to renew the locks
(Android every Opus file,
desktop every file):
"That might have been a bad fix in the cache privacy section.
It should never enumerate all files (or files of a kind) one by one during normal (non-big-lib switch,
change) operation."
So a start,
a rescan or a listing where nothing or a few files changed opens at most the new and changed files,
and those only when they are opened to be measured anyway.
Opening reads the content IDs of a folder's Opus files (2 small reads each),
deepest folders first,
and stops at the first lock that opens.
Ranking uses sizes alone,
so the apps read only each lock's 10 candidates;
the reference reads the whole folder,
which the owner's rule rules out for them.
Measured:
about 10 files read where 9,846 tracks were re-measured before,
for copies with new times and no keystore.

## 11. Measurements, identity and playback state

- Each cache identity (policy,
  meter,
  decoder stack,
  schema) has its own folder under `measure/`,
  named by `h(DOMAIN_IDENTITY_DIR, K, identity)[0..8]` in hex,
  holding its measurement and stat records.
  On open,
  other identity folders are deleted whole;
  that is the only time measurements are deleted.
  After such a change every file is found by name instead (its content ID was learned before),
  and measured again,
  as it had to be anyway.
- The selected track lives in the session's sealed part (section 3b),
  outside the encrypted store,
  rewritten only when the selection changes;
  the opened folder and the position stay plain,
  so playing music writes nothing encrypted.
  Other state that must name a track (the can't-play list) keeps opaque refs
  `h(DOMAIN_PLAYBACK, K, content ID)[0..16]`,
  which nothing needs to resolve quickly.
  Without `K` the refs can't be matched to songs.

## 12. Files in the cache folder

The columns are Path,
Encrypted,
and Changes when.

### `gen-<n>/`

- Encrypted:
  (a folder)
- Changes when:
  one per library secret,
  normally one;
  a second only after the keystore broke (section 8a)

### `salt`

- Encrypted:
  no
- Changes when:
  first run

### `check`

- Encrypted:
  no (a hash of `K`)
- Changes when:
  first run of the generation

### `chain`

- Encrypted:
  AES-GCM under `K`
- Changes when:
  once,
  when two generations are open together

### `secret.sealed`

- Encrypted:
  by the keystore
- Changes when:
  first run,
  new secret

### `units`

- Encrypted:
  AES-GCM under `K`
- Changes when:
  a unit's locks change

### `ids/`

- Encrypted:
  yes
- Changes when:
  new files or new names

### `measure/<identity>/`

- Encrypted:
  yes
- Changes when:
  new measurements,
  new times

### `locks/<unit id>/`

- Encrypted:
  format only
- Changes when:
  a unit changes

### Playback file

- Encrypted:
  no (opaque refs)
- Changes when:
  playback

## 13. Measured figures and where they came from

All runs are in `evidence/music-player-prototypes/`
(scripts,
raw output in `results/`,
summary in `RESULTS.md`).
Read costs use an A1 SD card's floor (0.67 ms per random 4 KiB read,
10 MB/s) and a 5,400 rpm disk (5.6 ms per random read,
100 MB/s);
a run of sequential reads pays the per-read cost once.

The columns are Claim,
Figure,
and Source.

### Reopen an unchanged library

- Figure:
  0 reads,
  0 encrypted bytes written
- Source:
  reference `tests/flow.rs`;
  `versions.rs`

### Copies with new times, keystore present

- Figure:
  0 reads,
  0 measured
- Source:
  reference `tests/flow.rs`

### Copies with new times, no keystore

- Figure:
  Opus lock,
  about 10 files read
- Source:
  `versions.rs` mix rounds

### Tag edits on 10% of the library

- Figure:
  488 re-measured,
  not 6,463
- Source:
  `versions.rs`

### Store vs Turso, a month at 100,000 tracks

- Figure:
  12.2 MB vs 31-92 MB written
- Source:
  `tursotune.rs`,
  `steady.rs`

### Size+time records held in memory

- Figure:
  up to 300,000 tracks at 2 GiB,
  1,900,000 from 12.5 GiB
- Source:
  reference `examples/read_path.rs`

### 10M tracks under a 168 KiB cap

- Figure:
  peak 0.11 MiB,
  all found
- Source:
  `scalebench.rs`

### Lock upkeep at 100,000 tracks

- Figure:
  0.12-0.15 s CPU per change,
  40.7 MB a year
- Source:
  `versions.rs` mix9 mode 3

### btime cost

- Figure:
  +8-10 ns a file
- Source:
  `btime/statxbench.c`

### A page's true peaks, cold, 1M tracks, 2 GiB, 1080p or 8K tall

- Figure:
  17-21 ms hard drive / 3-40 ms SD,
  the rest of the page in the same read
- Source:
  reference `examples/read_path.rs`

### Same, 10M tracks, 2 GiB

- Figure:
  17-105 ms / 4-54 ms
- Source:
  reference `examples/read_path.rs`

### The whole library as one page, 1M tracks

- Figure:
  34-62 ms / 7-14 ms per screen
- Source:
  reference `examples/read_path.rs`

### Idle pass, 10M tracks under 168 KiB (a billion's ratio)

- Figure:
  462 MB:
  4.9 s / 46 s
- Source:
  reference `examples/read_path.rs`

### A save of one page's newly measured rows

- Figure:
  about 1 ms,
  no fsync
- Source:
  reference `examples/read_path.rs`

### Resume: open the selected track and seek to its position

- Figure:
  Opus 59-88 ms hard drive / 42-58 ms SD,
  FLAC 79 / 16 ms,
  MP3 41 ms / 0.3 s
- Source:
  `seekbench` (`results/resume-open-seek-2026-12-19.txt`)

### Deep chains

- Figure:
  single-subfolder folders get no locks:
  4% fewer lock records on the messy tree
- Source:
  reference `tests/flow.rs`,
  `examples/read_path.rs`

### FAT card read with shifted offsets

- Figure:
  0 reads,
  0 measured
- Source:
  reference `tests/flow.rs`

### Media library, then folder picker

- Figure:
  0 file reads,
  only unmeasured tracks measured
- Source:
  reference `tests/flow.rs`

### fs-id per call (Linux)

- Figure:
  about 3.1 ms
- Source:
  measured on the bundle machine;
  not used by this design

### A broken keystore: unreachable, lost, holding another secret, waiting on the person, back with an older secret

- Figure:
  no store that may still open is deleted;
  a folder measured before a failure comes back with 0 measured (40 of 40 rows copied over)
- Source:
  reference `tests/keystore.rs`

## 14. Known limits

- Android's media library gives whole-second times and no btime,
  so album locks there are weak (about 25 bits).
  Android's keystore,
  present on every supported version,
  carries it.
- After a copy with new btimes,
  folders whose lock members have whole-second mtimes keep stale locks until that folder changes or the unit is rebuilt.
- If nothing opens and the keystore can't help,
  the folder is measured again in a new generation until the old one's secret turns up,
  and the selected track can't be reopened (its path is sealed).
  If that happens twice before the oldest generation's secret turns up,
  that oldest one is dropped (section 8a).
- macOS releases are ad-hoc signed,
  so each update makes the keychain ask again;
  the locks carry the secret meanwhile,
  and a Developer ID signature ends it (section 8a).
- On Windows with automatic logon and on Linux with a blank keyring password,
  the keystore adds nothing at rest;
  the locks carry it (section 1a).
- A page's records saved apart from the rest (rows measured later,
  or pages split by the first sweep's save boundaries) cost a read each,
  or a probe of each larger segment,
  until merges bring them together:
  up to 0.1 s for a page at 10,000,000 tracks on a hard drive (section 3a).
- A flat folder of over about 11,000 files is read row by row,
  and a whole-library page folder by folder.
- A crash loses the last save (a few seconds of measuring),
  since plain saves skip fsync.
- Deleted plain files (the old `decisions.db` and others in REPO_PLAN section 4) can stay readable in freed blocks,
  snapshots and backups (section 1a).
- Not measured:
  macOS (Keychain from Rust,
  its quiet call,
  its FAT conversion),
  the folder picker's times on a real device.
