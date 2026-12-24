# The desktop music player on drives macOS mounts

Status:
proposed on 2026-12-23T22:13:40-05:00,
unapproved and non-final.
Written by the assistant of the branch `docs/music-player-desktop-how-macos-treats-music-on-external-drives`.
Nobody else has reviewed it,
and it was written before any trial named here had run.
Everything that only a Mac trial could settle is marked **trial**.
Some have run since,
on disk images:
see [the trials on a real Mac](../audit/music-player-desktop-on-a-real-mac-2026-12-24.md).
Claims they proved wrong carry a note headed **corrected 2026-12-23**.
Permission to read a removable or network drive is outside this document.

This covers what macOS itself does to a music folder on an external drive,
on a network share mounted by the Finder,
and in a cloud folder whose files exist locally only by name,
and what the player does with that today.
It follows [the cache in the music folder plan](music-player-cache-in-the-music-folder.md),
[the imitated storage audit](../audit/music-player-desktop-on-imitated-storage-2026-12-23.md),
and D148,
D152 and D153 in `package/music-player/design/decisions.md`,
including the owner's note recorded in D152:
"Mac also interact weirdly with external drives."

## What each mark means

- **source**:
  a passage in Apple's or Microsoft's documentation,
  in a published article or engineer answer on macOS,
  or in the source of a crate the app links.
  A link names the page,
  and a quote repeats its words.
- **code**:
  a file and line under `package/music-player/desktop-app/` or `package/music-player/truepeak-core/` in this worktree.
  Nothing marked **code** was run on a Mac in this work.
- **trial**:
  only a Mac with the named drive can settle it.
  The steps are in the section **Trials on a Mac**,
  and the trial's number is written beside the claim.

## How the player meets a drive today

- The cache is one hidden folder,
  `.monochromatic-music-player`,
  found by asking each folder from the opened folder upward for that name (`package/music-player/desktop-app/src/music_folder_cache.rs:117`,
  `:337`).
- The upward search canonicalizes both the opened folder and the home folder,
  stops before the home folder and at the first parent on another device (`package/music-player/desktop-app/src/music_folder_cache.rs:350`,
  `:542`,
  `:552`).
  On a drive mounted at `/Volumes/Music` the topmost folder it asks is `/Volumes/Music`.
- The app's own folder is the config directory of the `directories` crate,
  which on macOS is `~/Library/Application Support/dev.monochromatic.musicplayer` (**source**:
  `directories-6.0.0/src/mac.rs:68`,
  `package/music-player/desktop-app/src/identity.rs:147`).
  The writer-number lock files and the own-write position notes live there,
  not on the drive (`package/music-player/desktop-app/src/music_folder_cache.rs:974`,
  `package/music-player/desktop-app/src/music_folder_cache/own_write_state.rs:242`).
- Each installation writes numbered files `facts-<16 hex>-<16 hex>` and `listening-<16 hex>-<16 hex>` (`package/music-player/truepeak-core/src/appended_records/file_name.rs:48`).
  Only names of that exact form are read (`package/music-player/truepeak-core/src/appended_records/file_name.rs:85`).
- A walk lists a folder with `read_dir` and keeps only files whose name passes `is_audio_file` (`package/music-player/desktop-app/src/folder_listing.rs:309`,
  `:316`).
  The only directory name it skips is `.monochromatic-music-player` (`package/music-player/desktop-app/src/folder_listing.rs:311`).
- A live change is reported by the `notify` crate's macOS backend,
  FSEvents,
  under the app's own debounce of 500 ms with a 5 s cap (`package/music-player/desktop-app/src/watch.rs:73`,
  `:81`,
  `:157`).
  A path touching `.monochromatic-music-player` is dropped (`package/music-player/desktop-app/src/change_set.rs:493`,
  `:604`).
  An event that asks for a rescan becomes "everything" (`package/music-player/desktop-app/src/change_set.rs:571`).
- The facts name a track by its path bytes below the opened folder,
  its size and its modified time (`package/music-player/desktop-app/src/music_folder_library_service/worker_paths.rs:57`,
  `package/music-player/truepeak-core/src/facts_of_a_library/look.rs:399`).
  Times match as finely as the coarser of the two given (`package/music-player/truepeak-core/src/facts_of_a_library/recognition.rs:385`),
  with a fallback that folds whole-second times modulo 15 minutes and adds the file name (`package/music-player/truepeak-core/src/facts_of_a_library/recognition.rs:284`,
  `package/music-player/truepeak-core/src/cache_derive.rs:160`).
- A facts append is forced to disk with `File::sync_all` (`package/music-player/truepeak-core/src/music_folder_library/writing.rs:199`).
  A rewritten file is written under a temporary name,
  renamed to a fresh final name and its folder is synced (`package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:220`,
  `:233`,
  `:252`).
  The older file is deleted after that (`package/music-player/truepeak-core/src/music_folder_library/writing.rs:293`).
- System notifications for a folder that cannot be written and for a track that cannot be played are no-ops off Linux (`package/music-player/desktop-app/src/folder_write_notification.rs:15`,
  `:438`,
  `package/music-player/desktop-app/src/analysis_notification.rs:291`).
  On macOS the Settings line is the only sign of a folder that cannot be written.

## Extra files macOS writes on drives

### What macOS does

- The AppleDouble format exists,
  in Apple's engineer's words,
  because the resource fork was unusual and "a flat file structure was created so that the data streams could be stored separately in single data stream file systems" ([Apple Developer Forums][appledouble-forum]).
  On such a filesystem a file with extended attributes or a resource fork gets a sidecar named `._` plus its own name.
  A sidecar therefore appears when the Finder copies a tagged,
  quarantined or commented file to the drive,
  or when a program sets an extended attribute there.
- `.DS_Store` holds the Finder's view settings and "can be found in any folder",
  written when the Finder shows or changes a folder ([Eclectic Light][hidden-folders]).
- `.Spotlight-V100` holds the Spotlight indexes and is kept "individually on each mounted volume" that Spotlight indexes ([Eclectic Light][hidden-folders]).
  Spotlight indexes external volumes too,
  and indexing "may prevent a volume from being unmounted for many hours" ([Eclectic Light][spotlight-sequoia]).
- `.fseventsd` holds FSEvents' change records,
  "stored individually on each mounted volume" ([Eclectic Light][hidden-folders]).
  FSEvents itself keeps "a persistent database which stores a record of all changes throughout time" ([FSEvents overview][fsevents-overview]).
- `.Trashes` is the volume's Trash,
  stored on each mounted volume,
  and the same article marks it a drop box,
  write only ([Eclectic Light][hidden-folders]).
  Deleting a file from that volume in the Finder moves it into this folder (trial:
  its exact mode and its per-user folder).
- `.TemporaryItems` and `.DocumentRevisions-V100` are further hidden folders at a volume's root ([Eclectic Light][hidden-folders]).
- A folder whose name starts with a dot is hidden from the Finder,
  and the same naming is the first of the ways to exclude a folder from Spotlight's indexing ([Eclectic Light][exclusions]).

### What the player does today

- `._Song.flac` is never taken for a track and never copied into the facts.
  `is_audio_file` rejects any final name that starts with `._` before it looks at the extension (`package/music-player/desktop-app/src/playback.rs:69`,
  `:85`,
  `:149`).
  The walk and the live refresh both use that predicate (`package/music-player/desktop-app/src/folder_listing.rs:316`,
  `package/music-player/desktop-app/src/disk_view.rs:456`),
  and the session pruner uses it too (**code**:
  `package/music-player/desktop-app/src/playback.rs:345`).
- A new `._Song.flac` is still an event the watcher receives.
  It is classified `Other`,
  not a track or a folder (`package/music-player/desktop-app/src/disk_view.rs:431`,
  `:456`),
  so the plan neither adds nor removes a track for it.
  Since the player sets no extended attributes and writes nothing in the music folder outside the hidden cache folder,
  it does not cause its own `._` files there and is not woken in a loop by them.
  **Corrected 2026-12-23**:
  on exFAT macOS wrote `._.monochromatic-music-player` and `._facts-…` for the `com.apple.provenance` attribute
  it puts on what the player creates.
  The player listed none of them.
  A `._facts-...` sidecar inside `.monochromatic-music-player` is ignored by the name parser (`package/music-player/truepeak-core/src/appended_records/file_name.rs:85`),
  and every event under that folder is dropped (`package/music-player/desktop-app/src/change_set.rs:493`).
- The hidden folders at a volume's root are **not** skipped by the walk,
  except the player's own cache folder (`package/music-player/desktop-app/src/folder_listing.rs:309`,
  `:311`).
  `.Spotlight-V100`,
  `.fseventsd`,
  `.Trashes`,
  `.TemporaryItems` and `.DocumentRevisions-V100` are therefore walked like any other folder when the library is a volume root or contains such a folder (**code**:
  `package/music-player/desktop-app/src/folder_listing.rs:309`).
  The live refresh treats them as folders as well,
  and walks the folder a named event belongs to (`package/music-player/desktop-app/src/disk_view.rs:444`,
  `package/music-player/desktop-app/src/change_plan.rs:825`).
- A hidden folder that refuses to be listed with a permission error counts as "nothing is there" while the opened folder answers (`package/music-player/desktop-app/src/drive_answer.rs:143`).
  `.Trashes` is reported as write only (source:
  the `.Trashes` bullet under **What macOS does** in this section),
  so the walk may skip it softly;
  whether the user can list `.Trashes` and its per-user folder is a trial
  (answered 2026-12-23:
  yes on exFAT and FAT32,
  no on APFS and HFS+,
  where `.Trashes` is `d-wx--x--t`).
  A track created inside it by a deletion is named by its full path in an event,
  and `kind_of` does not look at hidden components at all,
  so that event would add it as a track even when the walk cannot list the folder (**code**:
  `package/music-player/desktop-app/src/disk_view.rs:431`,
  `package/music-player/desktop-app/src/change_plan.rs:824`).
  **Corrected 2026-12-23**:
  on the branch `feat/music-player-cache-in-the-music-folder`,
  commit `49891c4bac7` skips trash folders,
  and after a delete on exFAT and HFS+ no row came back.
  `main` did not carry that commit when this note was written.
- Deleting a track in the player calls `trash::delete` (`package/music-player/desktop-app/src/ui_files.rs:183`).
  In `trash` 5.4.1 (pinned in `package/music-player/desktop-app/Cargo.lock:5894`) the default macOS method is the Finder:
  it runs `osascript` with `tell application "Finder" to delete ...` (`trash-5.4.1/src/macos/mod.rs:13`,
  `:44`,
  `:111`).
  The crate's own table lists "No extra permissions" as false for that method and true for its `NsFileManager` method (`trash-5.4.1/src/macos/mod.rs:13`).
  The macOS build is signed with the hardened runtime and an empty entitlements plist (`package/music-player/desktop-app/BUILD:472`,
  `package/music-player/desktop-app/macos/entitlements.plist`).
  Sending Apple events from a hardened runtime app needs the Apple Events entitlement,
  which "indicates whether the app may prompt the user for permission to send Apple events to other apps" ([Hardened Runtime][hardened-runtime]).
  Whether the call fails or prompts on the signed build is a trial.
  When the Finder does delete a track on a drive,
  the file goes to that volume's `.Trashes` folder (trial:
  exact place).
  `was_just_trashed` only suppresses the row for the path the player moved (`package/music-player/desktop-app/src/ui_screen_update.rs:263`,
  `package/music-player/desktop-app/src/ui_files.rs:279`).
  `can_restore_from_trash` is false on macOS and `restore_from_trash` is a stub (`package/music-player/desktop-app/src/ui_files.rs:295`,
  `:374`),
  so nobody is offered Undo there.

### What a person notices

- With a library folder other than the volume root,
  the extra files stay invisible:
  `._Song.flac` is ignored and copying tracks from a Mac leaves sidecars that do not become rows.
- With the volume root as the library,
  the list is slower and can hold tracks that are not music:
  every file under `.Spotlight-V100` and `.fseventsd` is listed and stated during the walk,
  and when `.Trashes` can be listed,
  or when a deletion inside it is reported by an event,
  a deleted song comes back as a row under `.Trashes`.
  A reindexing by Spotlight adds more of that work while it runs.
- Deleting a track in the player can fail with a permission error or ask to control the Finder.
  When it succeeds there is no Undo,
  and the row can reappear from `.Trashes`.

**Corrected 2026-12-23**:
with trash folders skipped (`49891c4bac7`) the deleted track did not reappear.
A refused Finder permission shows the raw error in a box too small for it.
The file lands in `.Trashes/501` on each image format.

### What to change, ranked

1.  Skip every hidden folder below the opened folder in the walk,
    in the live refresh and in the plan (`package/music-player/desktop-app/src/folder_listing.rs:309`,
    `package/music-player/desktop-app/src/disk_view.rs:431`).
    The damage is wrong rows and work over files that are not music;
    skipping dot-folders removes both and also covers `.DocumentRevisions-V100`,
    `.TemporaryItems` and future housekeeping folders.
    The opened folder itself may lie inside a hidden folder,
    so only components below the opened folder count.
2.  Delete through the `NsFileManager` method of `trash` on macOS,
    which the crate documents as needing no extra permission,
    and keep the trash URL it returns so Undo can move the file back without the Finder (`package/music-player/desktop-app/src/ui_files.rs:183`,
    `trash-5.4.1/src/macos/mod.rs:85`).
    A failed delete or a surprise permission prompt is visible at the first click;
    lost Undo is a smaller loss than a delete that cannot work.
    If the owner prefers the Finder method and its Put Back item,
    the Apple Events entitlement and its prompt become part of the decision.
3.  Treat a track whose path has a dot component below the opened folder as not music even when an event names it,
    so a deletion into `.Trashes` cannot add a row while the walk cannot see the folder (**trial**:
    whether events inside `.Trashes` arrive at all).
    This rests on the same rule as item 1 and costs one check in the path classification.

### What only a trial on a Mac settles

- Trial 1:
  which of `._`,
  `.DS_Store`,
  `.Spotlight-V100`,
  `.fseventsd`,
  `.Trashes` appear,
  when they appear,
  and which of them the walk and the watcher read.
- Trial 2:
  what deleting a track in the signed app does,
  where the file lands,
  and whether a row comes back from `.Trashes`.

## The path of a drive

### What macOS does

- Volumes mount under `/Volumes/<name>`.
  Apple describes a mount point that was not removed after an unexpected restart and a new,
  false mount point "with a \" 1\" appended to the name (such as \"My Volume 1\")" ([Apple 101248][apple-101248]).
  The article also describes deleting the leftover empty mount point folder from `/Volumes`,
  so a leftover folder can exist there on the boot volume.
- The FSEvents guide notes that the same UUID check is needed because "the user has two volumes with the same name",
  and that "Device IDs may not remain the same across reboots (particularly with removable devices)" ([FSEvents guide][fsevents-using]).
  Which of two same-named volumes gets the plain name and which gets the suffix is a trial.
- A leftover mount point left behind in `/Volumes` is an ordinary empty folder on the boot volume;
  Apple describes removing it there by hand ([Apple 101248][apple-101248]).

### What the player does today

- The session stores the opened folder as an absolute path,
  and the selected track below it (`package/music-player/desktop-app/src/session_record.rs:53`,
  `package/music-player/desktop-app/src/session.rs:132`,
  `package/music-player/desktop-app/src/controller_waiting_for_the_folder.rs:123`).
  Nothing stores a volume UUID or another identity of the drive.
- At a start the player polls the saved folder every 3 s
  and treats silence after 2 s as not answering (`package/music-player/desktop-app/src/waiting_for_a_folder.rs:82`,
  `:87`).
  While it is missing it tells:
  "The folder “Music” is not there right now.
  It opens by itself when its drive is back."
  (`package/music-player/desktop-app/src/first_run.rs:367`).
  A `PermissionDenied` counts as there,
  a missing folder counts as away (`package/music-player/desktop-app/src/waiting_for_a_folder.rs:283`).
  If the drive returns at `/Volumes/Music 1`,
  the poll keeps asking `/Volumes/Music` and the promise does not come true;
  the person has to open the folder again.
- An empty saved folder only counts as away when a track or a position is saved (`package/music-player/desktop-app/src/waiting_for_a_folder.rs:290`).
  With no saved place an empty leftover `/Volumes/Music` counts as found,
  is opened,
  and the walk marks an opened folder with nothing in it as unanswered (`package/music-player/desktop-app/src/folder_listing.rs:392`).
  The first facts write then creates `.monochromatic-music-player` in that folder on the boot volume (`package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:107`,
  `:188`).
- Two drives of one name cannot be told apart:
  whichever one carries `/Volumes/Music` is opened,
  its own `.monochromatic-music-player` is used or created,
  and the saved track below the folder is resolved in that other drive (`package/music-player/desktop-app/src/controller_waiting_for_the_folder.rs:133`).
- The app folder's own-write notes are keyed by the canonical cache folder path (`package/music-player/desktop-app/src/music_folder_cache/own_write_state.rs:255`),
  and the app sets `library_key` to that cache folder (`package/music-player/desktop-app/src/music_folder_library_service.rs:215`).
  When the same drive mounts at `/Volumes/Music 1`,
  the note for its own facts file is absent.
  The writer number held at start is the lowest free recorded number (`package/music-player/desktop-app/src/music_folder_cache.rs:974`),
  which is the number of the old facts file.
  `verify_owner` finds the note missing and takes a new writer number (`package/music-player/truepeak-core/src/music_folder_library/ownership.rs:112`,
  `:204`).
  The next start again picks the lowest free number,
  whose note for the new path is still missing,
  so by reading the code every start at the new path takes another number and writes a whole new facts file (**code**:
  `package/music-player/desktop-app/src/music_folder_cache.rs:974`,
  `package/music-player/truepeak-core/src/music_folder_library/writing.rs:216`).
  Whether that repeats as read,
  and what a launch costs on a slow large drive,
  is a trial.
  **Corrected 2026-12-23**:
  in a trial the first write of a listening record at the suffixed path took one new number,
  and the next start reused it.
  A start that had to write facts there was not tried.

### What a person notices

- After an unclean unplug,
  a restart or a second drive with the same name,
  the player can say the folder is not there although the drive is mounted,
  and does not open it by itself because the path changed.
- Opening the renamed mount by hand finds the levels again through the other files,
  but the saved place may point at a different track on a different drive,
  and a leftover empty folder at the old path is opened as an empty library and receives cache files on the boot disk.
- After the mount path changes,
  each launch writes a new full facts file on the drive and adds another numbered file to `.monochromatic-music-player`,
  which on a million-track library is a large write and read at each start (trial:
  measured size and time).
  **Corrected 2026-12-23**:
  "at each start" was not seen for listening records,
  as said under **What the player does today** in this section.

### What to change, ranked

1.  Remember the drive,
    not its path.
    Store the volume's UUID and the folder's path below the volume root,
    and find the current mount point of that UUID among mounted volumes at start and on each poll.
    Never open a folder whose volume UUID differs from the saved one.
    This fixes the renamed mount point,
    two drives of one name and the leftover empty folder at once,
    and it is the root of the larger losses:
    a wrong track restored or a wrong library opened.
    On macOS the UUID comes from DiskArbitration or the volume's `ATTR_VOL_UUID` (trial:
    API and value on exFAT,
    FAT,
    NTFS and SMB).
2.  Key the app-folder own-write state by that same drive identity and relative folder (`package/music-player/desktop-app/src/music_folder_cache/own_write_state.rs:242`,
    `package/music-player/desktop-app/src/music_folder_library_service.rs:215`),
    and make `hold_writer_number` pick a number whose note exists for this library,
    or verify the position before drawing a new number.
    That stops the churn of installation numbers and full facts rewrites after a path change,
    and it costs less than item 1 while sharing its key.
3.  Treat an empty save path with no saved place as away unless its folder is a mounted volume with the saved UUID (`package/music-player/desktop-app/src/waiting_for_a_folder.rs:290`),
    so a leftover folder in `/Volumes` is never opened or written to.
4.  Change the message and the waiting:
    listen for mount and unmount events of the system instead of polling every 3 s,
    and promise "opens by itself" only for a drive the system reports as mounted.
    This makes the existing message true and drops a fixed poll.

### What only a trial on a Mac settles

- Trial 3:
  the path a drive gets when two carry one name,
  what remains in `/Volumes` after an unclean removal,
  what the player shows and which cache files appear in the app folder and on the drive after repeated launches.

## Formats a drive can carry

### What macOS does

- NTFS is read only on macOS:
  "Disk Utility does not support NTFS format,
  which your Mac may be able to read from,
  but not write to" ([Apple 101830][apple-101830]).
  The exact error a write returns there is a trial.
- exFAT names are case insensitive and case preserving,
  as its Up-case Table section says ([exFAT specification][exfat-spec],
  section 7.2).
  Its timestamps are a two-second value plus a 10 ms increment,
  with a UTC offset in 15-minute steps that may be marked invalid ([exFAT specification][exfat-spec],
  sections 7.4.6 to 7.4.10).
- FAT stores times "based on the local time of the computer",
  while NTFS stores UTC;
  FAT write time has a resolution of 2 seconds and create time 10 ms,
  and FAT times also have daylight-saving caveats ([File Times][file-times]).
- APFS preserves a filename's normalization and finds any normalization variant,
  and implements case insensitivity with Unicode 9.0;
  HFS+ "stores the normalized form of the filename on disk" and uses Unicode 3.2 ([APFS FAQ][apfs-faq]).
- At the POSIX layer macOS treats file names as UTF-8,
  expects a filesystem to return decomposed names when reading them,
  and names HFS+ as decomposed and UDF and SMB as precomposed on disk ([QA1173][qa1173]).
  Git's own macOS test helper records that "on MacOS with HFS+ and FAT32,
  NFC paths are converted into NFD",
  while APFS preserves them ([git's fixture][git-unicode-fixture]).
  What macOS does to normalizations on exFAT and on a server's SMB share is a trial.
  **Answered for disk images 2026-12-23**:
  exFAT,
  FAT32 and HFS+ listed accented names decomposed,
  APFS as written.
  A name stored decomposed on FAT32 by Linux was listed and could not be opened
  ([record](../troubleshooting/macos-cannot-open-a-decomposed-file-name-on-fat32.md)).
  SMB was not tried.
- Case is preserved on exFAT ([exFAT specification][exfat-spec],
  section 7.2) and by default on APFS ([APFS FAQ][apfs-faq]),
  so the case of a name usually survives a move from one system to another,
  while the normalization of accented letters can change on macOS (trials 4 and 11).
  FAT's case behavior is recorded by trial 4 rather than assumed here.

### What the player does today

- A track's path below the opened folder is its raw bytes joined with `/`
  (`package/music-player/desktop-app/src/music_folder_library_service/worker_paths.rs:57`).
  The facts map is keyed by those bytes and a fact is found by the same bytes (`package/music-player/truepeak-core/src/facts_of_a_library/look.rs:399`).
  A different spelling of the same name,
  such as NFC from Windows or Linux against NFD from macOS,
  is therefore another track to the facts:
  it is measured again and gets its own record,
  and the old record is marked gone and leaves on a later day (`package/music-player/truepeak-core/src/facts_of_a_library/library.rs:403`).
- Times match as finely as the coarser of the two given:
  whole seconds if either is on a whole second,
  else milliseconds if either is on a millisecond,
  else microseconds,
  else exact (`package/music-player/truepeak-core/src/facts_of_a_library/recognition.rs:372`,
  `:385`).
  If that fails and both times are whole seconds,
  the fallback folds each modulo 15 minutes and adds the file's name (`package/music-player/truepeak-core/src/facts_of_a_library/recognition.rs:441`,
  `package/music-player/truepeak-core/src/cache_derive.rs:160`).
  A FAT time shifted by a whole time zone or daylight saving step is therefore still recognized,
  because such shifts are multiples of 15 minutes in most zones;
  an exFAT time with a nonzero 10 ms part is not a whole second and gets no such fallback.
- On an NTFS drive the first real write fails and the player keeps levels in its private cache in the app folder
  (`package/music-player/desktop-app/src/controller_music_folder_writes.rs:270`,
  `package/music-player/desktop-app/src/music_folder_library_service/desktop_app_folder.rs:31`).
  The failure facts are gathered only on Linux;
  on every other system all signs are empty and the error kind is `Other` (`package/music-player/desktop-app/src/folder_write_failure_facts.rs:772`).
  The texts for a format the system cannot write,
  a read-only shared folder and a read-only connection therefore cannot be chosen on macOS (`package/music-player/desktop-app/src/folder_write_failure.rs:433`).
  The text chosen is the generic one,
  "The app can't add files to this folder."
  with the system's reason (`package/music-player/desktop-app/src/folder_write_failure.rs:147`).
  On macOS it appears only in the Settings line,
  because no system notification is posted off Linux (`package/music-player/desktop-app/src/folder_write_notification.rs:15`,
  `:438`).

### What a person notices

- On a music folder that is a drive used by Windows,
  Linux and the Mac,
  tracks with accented names can be measured again after the name's normalization form changes,
  and the levels file holds both spellings for a while.
  Case-only changes are rare,
  but would cost the same re-measure.
- On NTFS the levels work but stay on that one Mac in the app folder;
  the person is not told why levels are not kept with the music unless they open Settings.
  The same is true for a read-only SMB share and for a full drive.

### What to change, ranked

1.  Make the failure facts work on macOS:
    classify `EROFS`,
    `EIO`,
    `EACCES` and `EPERM`,
    `ENOSPC` and `EDQUOT`,
    and read the filesystem name,
    the read-only mount flag,
    whether the mount is local and whether it is removable from `statfs` or `getattrlist` (`package/music-player/desktop-app/src/folder_write_failure_facts.rs:772`).
    The texts and decisions for a format the system cannot write,
    a read-only share,
    a read-only connection and a full drive already exist (`package/music-player/desktop-app/src/folder_write_failure.rs:58`,
    `:80`,
    `:91`,
    `:114`,
    `:125`,
    `:136`).
    This changes what the person reads about a drive they cannot write,
    which is the first thing they see when levels do not join the music.
2.  Post the folder-write failure and unplayable-track notifications on macOS
    (`package/music-player/desktop-app/src/folder_write_notification.rs:438`,
    `package/music-player/desktop-app/src/analysis_notification.rs:293`).
    D147 and D122 promise a system notification;
    on macOS the people who do not open Settings see nothing.
    The API and its permission prompt are a trial.
3.  Compare two paths for the same track by a normalization-insensitive key
    (NFD of the decoded name,
    plus case folding only on a case-insensitive volume),
    keeping the raw bytes for opening the file and for the record's path.
    This keeps a level across systems and costs no re-measure,
    but it changes matching shared with Android and must wait for trial 4 to show a real difference.
4.  Leave the time rules as they are until trial 4 shows a mismatch that the 15-minute fold does not cover.
    Changing the key format shared with Android for a rare case costs more than it gains.

### What only a trial on a Mac settles

- Trial 4:
  the bytes and times of accented and mixed-case names created on Linux or Windows and read on macOS,
  on exFAT and FAT32,
  and whether a level written by one system is reused by the other.
- Trial 5:
  what NTFS,
  a read-only SMB share and a full drive return on write,
  what the player tells and whether the level is reused on a second start.
- Trial 11 covers a file on a precomposed SMB share and its normalization.

## Pulling out and ejecting

### What macOS does

- A volume with open files cannot be unmounted.
  Apple's own article on `lsof` shows Spotlight's `mds` holding files under `.Spotlight-V100` open on a mounted volume ([Eclectic Light][unmount]),
  and Spotlight indexing "may prevent a volume from being unmounted for many hours" ([Eclectic Light][spotlight-sequoia]).
- Pulling a cable instead of ejecting risks the files and the filesystem itself:
  "you could end up damaging the contents of its files,
  or even the file system on that volume" ([Eclectic Light][unmount]).
- After a pull,
  calls on the volume fail because the volume is gone;
  which error (EIO,
  ENXIO or NotFound) and how long a call takes to return are a trial.
  On a network share whose server stops answering,
  a call can block much longer (trial 7).
- A sleeping drive takes time to spin up on the first call (trial 7);
  Spotlight and the player's own measuring both keep it awake.

### What the player does today

- While a track plays,
  the player holds that file open (`package/music-player/desktop-app/src/decode.rs:529`,
  `package/music-player/desktop-app/src/read_ahead.rs:202`).
  Measuring opens each track in turn and keeps it open while it reads (`package/music-player/desktop-app/src/peakcache_service/actor.rs:669`,
  `package/music-player/truepeak-core/src/cache_content.rs:344`).
  The cache files are opened per write and closed.
  The watcher holds an FSEvents stream,
  not an open file on the volume (trial:
  whether it blocks an eject).
  The player has no code that listens for an eject request or a mount change.
- A read that fails during a walk marks the opened folder as unanswered and keeps the list (`package/music-player/desktop-app/src/folder_listing.rs:227`,
  `:392`,
  `package/music-player/desktop-app/src/drive_answer.rs:143`).
  A live event for a root that no longer answers is `EntryKind::Unanswered` and keeps its tracks (`package/music-player/desktop-app/src/disk_view.rs:553`,
  `package/music-player/desktop-app/src/change_plan.rs:822`).
- A failed facts write marks the folder unwritable and sends new levels to the private cache (`package/music-player/desktop-app/src/controller_music_folder_writes.rs:270`,
  `package/music-player/desktop-app/src/controller_music_folder_writes.rs:290`).
  On macOS the error is `Other`,
  so the texts for a drive that has just become read-only or a folder that could not be written before are not used (`package/music-player/desktop-app/src/folder_write_failure_facts.rs:798`,
  `package/music-player/desktop-app/src/folder_write_failure.rs:474`).
  No system notification is posted on macOS.
- A track that cannot be read is reported through the analysis notifier,
  which is a no-op off Linux (`package/music-player/desktop-app/src/analysis_notification.rs:293`),
  so on macOS the track fails without a system notification.
- After the drive is mounted again at the same path,
  the watch is registered only at an open or a change of the source root (`package/music-player/desktop-app/src/controller_audio_source_installation.rs:124`,
  `package/music-player/desktop-app/src/controller_music_folder_start.rs:40`).
  Whether the old FSEvents stream reports the remounted volume again is settled by trial 8.

### What a person notices

- Clicking eject while the player is measuring a large library fails with "in use",
  and the measuring keeps going for as long as the drive is there.
  Playing a track keeps the drive busy until the track ends or another starts.
  **Corrected 2026-12-23**:
  the refusal while measuring held.
  With measuring ended,
  an eject succeeded while a track played and while it was paused:
  the player held only the folder itself,
  and the track kept playing from memory.
  Tracks longer than fifteen minutes were not tried.
- Pulling the cable leaves the rows in the list,
  so a track can still be clicked and fails silently;
  new levels go into the app's private cache without a notification.
- A sleeping drive delays the first click or the start's list until it spins up (trial 7).

### What to change, ranked

1.  Listen to the system's unmount and mount events (DiskArbitration or `NSWorkspace` notifications):
    on a request to unmount the opened volume,
    pause measuring,
    close the playing file and flush pending facts;
    on mount of the saved volume,
    register the watch and run one look.
    This is the one change that makes an ordinary eject work and a reinsert take effect without a restart,
    and it also tells the player the drive is away instead of leaving a stale list.
2.  Make the write-failure facts work on macOS as in the section **Formats a drive can carry**,
    and add a way to tell a gone drive from a read-only one so a pulled drive does not receive the "just become read-only" text.
    The person learns that levels are now in the app and why.
3.  Post the macOS notifications for both the write failure and an unplayable track (the second is shared with the section **Formats a drive can carry**).
    A failed click and a silently moved cache deserve a sign outside Settings.
4.  Reconsider holding the playing file open across a whole track if a way exists to close and reopen it at the current position.
    It is a smaller gain than the unmount listener and costs a read or a seek on every reopen.

### What only a trial on a Mac settles

- Trial 6:
  who blocks an eject while the player sits idle,
  measures and plays,
  what `diskutil eject` prints,
  and what the player logs and shows when the cable is pulled during a walk,
  a write and a read.
- Trial 7:
  how long a read,
  write or `read_dir` blocks after a pull,
  on a sleeping USB disk and on an SMB share whose server is cut off,
  and whether the window stays responsive.

## File watching on external and network drives

### What macOS does

- The `notify` crate 9.0.1 (pinned in `package/music-player/desktop-app/Cargo.lock:3363`) uses FSEvents on macOS.
  It creates the stream with `kFSEventStreamCreateFlagFileEvents`,
  `kFSEventStreamCreateFlagNoDefer` and `kFSEventStreamCreateFlagWatchRoot`,
  and starts it from `kFSEventStreamEventIdSinceNow`,
  so earlier events are never replayed (`notify-9.0.1/src/fsevent.rs:451`,
  `:876`).
  Its latency is zero (`notify-9.0.1/src/config.rs:277`).
  It registers a path as one stream and does not walk the tree (`notify-9.0.1/src/fsevent.rs:467`).
- Apple's guide warns that directory events are coalesced:
  "you will receive an event with the `kFSEventStreamEventFlagMustScanSubDirs` flag set.
  When you receive such an event,
  you must recursively rescan the path listed in the event";
  and when an event is dropped the same flag is set,
  so "it is not necessary to explicitly check for the dropped event flags when determining whether to perform a full rescan of a path" ([FSEvents guide][fsevents-using]).
  The guide also says that when the watched root is deleted,
  moved or renamed,
  a stream created with `WatchRoot` receives `kFSEventStreamEventFlagRootChanged` with event ID zero,
  and "you must rescan the entire directory because it may not exist" ([FSEvents guide][fsevents-using]).
- A stream starts from the current event ID,
  so changes made while the app was not watching,
  while the drive was away,
  or by another computer on a share are not in the stream.
  FSEvents records events in `.fseventsd` on the volume (source in the section **Extra files macOS writes on drives**);
  on a volume where the daemon cannot keep records,
  or on SMB,
  which events arrive is a trial (trial 8).
- SMB shares are generally not indexed by Spotlight ([Eclectic Light][spotlight-sequoia]),
  which is separate from FSEvents but leaves the same picture:
  the Mac's own view of a share is thinner.

### What the player does today

- The watcher maps a rescan request to "everything",
  which the controller turns into a full rescan (`package/music-player/desktop-app/src/change_set.rs:571`).
  Access events are ignored;
  a plain write is not structural;
  a create,
  remove or rename is (`package/music-player/desktop-app/src/change_set.rs:455`,
  `:560`).
  Events mingle for 500 ms,
  at most 5 s,
  then one change is reported (`package/music-player/desktop-app/src/watch.rs:73`,
  `:81`).
- A change is applied only to the named paths and their folders;
  a folder named as new or changed is read whole with `read_subtree` (`package/music-player/desktop-app/src/change_plan.rs:789`,
  `:825`,
  `:857`).
  A create event for a folder therefore walks that folder;
  a reindexing by Spotlight in a volume-root library gives many such walks.
- The watch is registered at open,
  at a restore and when a source root is installed,
  not on a mount event (`package/music-player/desktop-app/src/controller_audio_source_installation.rs:124`).
  The app nowhere listens to DiskArbitration or another mount notification.
- The same events are used for a volume-root library,
  so changes in `.Spotlight-V100` and `.fseventsd` are paths the plan visits,
  and a folder event there reads the whole index folder (code in the section **Extra files macOS writes on drives**).
- The watch's own filesystem reads do not wake the watcher because FSEvents does not report plain access events in this setup;
  trial 9 confirms it.

### What a person notices

- Files added by another computer on an SMB share,
  or copied while the drive was unplugged,
  do not appear until the app is started again or another event happens to name their folder.
- After an unplug and reinsert,
  the list keeps the old rows and the new files stay missing,
  because no new walk is triggered by the mount and the old stream may have stopped with the old volume (trial 8).
- A large import on a local drive eventually overflows FSEvents and triggers one full walk,
  which on a large library takes minutes and is visible as the list not settling (the imitated storage audit measured 90 s for 100,000 folders).
- A volume-root library does extra work whenever Spotlight writes to its index.

### What to change, ranked

1.  Re-register the watch and run one look when the saved volume mounts or remounts,
    and drop or ignore the old stream when it unmounts (paired with the unmount listener in the section **Pulling out and ejecting**).
    Lost changes on a share and after a reconnect are the main permanent loss here;
    this repairs the reinsert case and costs one look per real mount.
2.  For a volume that is not local (`statfs` says so),
    run a look on window focus or at a slow interval,
    because such a share may not report other computers' changes at all.
    The change is small and bounded to non-local volumes,
    and only this or a restart finds a remote change.
3.  Skip hidden folders in event handling and folder walks (the section **Extra files macOS writes on drives**) so Spotlight's own writes do not trigger index-folder walks.
    This is shared with item 1 of the section **Extra files macOS writes on drives** and costs no extra rule.
4.  Leave the FSEvents flags and the rescan handling as they are;
    they already turn a lost-events condition into one full look.

### What only a trial on a Mac settles

- Trial 8:
  on an exFAT drive and an SMB share,
  which changes reach the watcher from this Mac and from another computer,
  what arrives at unmount and remount,
  and whether a file created while the volume was away appears after the reinsert.
- Trial 9:
  whether the player's own watch or its cache writes cause `.fseventsd` writes and events,
  and what events a Spotlight reindex of the volume produces in the player's log.

## Trash, atomic rename, file locks and forcing writes to the disk

### What macOS does

- Trash is the Finder's and `NSFileManager`'s service:
  with the Finder method of `trash` 5.4.1 the app asks the Finder through `osascript`,
  with the `NSFileManager` method it calls `trashItemAtURL` (`trash-5.4.1/src/macos/mod.rs:44`,
  `:85`,
  `:111`).
  The crate documents extra permissions as needed only for the Finder method.
  On an external volume the Trash is the volume's `.Trashes` folder (source in the section **Extra files macOS writes on drives**).
- `fsync(2)` on macOS "will flush all data from the host to the drive",
  but "the drive itself may not physically write the data to the platters for quite some time";
  for a stricter guarantee macOS provides `F_FULLFSYNC`,
  which "asks the drive to flush all buffered data to permanent storage" ([fsync(2)][fsync]).
  The `fcntl(2)` page lists `F_FULLFSYNC` as implemented "on HFS,
  MS-DOS (FAT),
  and Universal Disk Format (UDF) file systems",
  and warns that some FireWire drives ignore it ([fcntl(2)][fcntl]).
  Apple's later engineer answer in the developer forums names APFS too and says the command is sent to the drive itself ([Apple Developer Forums](https://developer.apple.com/forums/thread/857061)).
  exFAT is named by neither passage;
  whether `F_FULLFSYNC` works on exFAT and on SMB is a trial (trial 10).
- exFAT and FAT have no journal;
  pulling a drive can require repair on the next mount.
  Apple's own support articles do not describe the repair steps in the pages used here;
  trial 10 records what happens.
- File locks on a local disk are advisory and kept by the kernel for that open file ([fcntl(2)][fcntl] describes advisory record locking).
  Whether a share forwards them to the server is a trial.
  The player locks only files in its own folder (`package/music-player/desktop-app/src/music_folder_cache.rs:1049`).

### What the player does today

- Trash:
  calls `trash::delete`,
  which on macOS and by default uses the Finder through `osascript` (`package/music-player/desktop-app/src/ui_files.rs:183`,
  `trash-5.4.1/src/macos/mod.rs:13`,
  `:44`).
  Under the hardened runtime with an empty entitlement set,
  Apple events may be refused or prompted (source in the section **Extra files macOS writes on drives**).
  There is no Undo on macOS (`package/music-player/desktop-app/src/ui_files.rs:295`,
  `:374`).
- Atomic rename:
  a rewritten facts or listening file is written under a temporary name with `create_new(true)`,
  renamed to a fresh name that must not exist,
  and only then is the older file deleted (`package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:188`,
  `:220`,
  `:233`;
  `package/music-player/truepeak-core/src/music_folder_library/rewrite_files.rs:23`).
  The code never relies on `rename` replacing a live file,
  which is the form Android refuses.
  The folder is synced after a facts rename,
  and a failure there is only logged (`package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:252`).
  The session file is replaced by a temporary file and a rename with no sync (`package/music-player/desktop-app/src/session_file_replacement.rs:54`,
  `:70`),
  on the local disk.
- Locks:
  the only locks are the writer-number `File::try_lock` files in the app folder (`package/music-player/desktop-app/src/music_folder_cache.rs:974`,
  `:1061`).
  Nothing locks a file on the drive;
  two writers are prevented by giving each installation its own numbered files and by the app-folder lock.
- Forcing to disk:
  an appended facts batch calls `sync_all`,
  which is `fsync` and not `F_FULLFSYNC` (`package/music-player/truepeak-core/src/music_folder_library/writing.rs:199`,
  `package/music-player/truepeak-core/src/appended_records/record_file.rs:157`).
  A new whole file calls `sync_all` before the rename (`package/music-player/truepeak-core/src/appended_records/writer.rs:298`),
  and the directory sync also calls `sync_all` on an open folder (`package/music-player/truepeak-core/src/cache_store/positioned_io.rs:45`).
  The listening state is written without a forced sync (`package/music-player/truepeak-core/src/music_folder_library/writing.rs:199`).
  After writing,
  the player reads its new file back through the open handle,
  not from the medium (`package/music-player/truepeak-core/src/music_folder_library/writing.rs:259`).

### What a person notices

- Pulling the cable right after measuring can lose the tail of the facts file even though the write reported success,
  because `fsync` did not flush the drive's cache (source:
  **What macOS does** in this section).
  The record format tolerates a torn tail,
  so the loss is the last records,
  not the whole file.
  A lost rename on FAT or exFAT can cost the whole new file and leave only a temporary name,
  which no reader takes (the code comment names this risk at `package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:229`).
- Deleting a track can prompt for control of the Finder or fail,
  and there is no Undo on a Mac.

### What to change, ranked

1.  Call `F_FULLFSYNC` on macOS for the facts append and the new facts file,
    falling back to `fsync` when the format refuses it,
    and log the timing of the call.
    A pulled drive is the owner's case and a lost tail or lost file is permanent data;
    the change is a few lines around `sync_all` and one measured cost on slow media.
    The audit already saw one `fsync` take 3.9 s on a hard disk with exFAT,
    so the forced call belongs on the background thread that already does the write.
2.  Decide the trash method as in the section **Extra files macOS writes on drives**,
    and if the Finder method stays,
    add its entitlement and prompt.
    A delete that fails is user-visible at once;
    a slower safe write is not.
3.  Measure a folder `fsync` on exFAT,
    FAT and SMB and keep the logged failure as is if it is refused;
    do not add another forced call there until trial 10 shows a lost rename.
4.  Leave the lock scheme alone.
    It keeps every lock on the local app folder and needs nothing from the drive's filesystem.

### What only a trial on a Mac settles

- Trial 10:
  on exFAT,
  FAT32,
  NTFS and SMB,
  the error and time of `fsync`,
  `F_FULLFSYNC` and a folder `fsync`;
  the effect of a cable pull right after a facts batch and right after a rename;
  the state of the temporary and final names after remounting.

## Network drives and cloud folders whose files are present only by name

### What macOS does

- A Finder-mounted SMB share is a volume under `/Volumes` like an external disk (the section **The path of a drive**).
  Its changes by other clients,
  its FSEvents delivery and its read time after a network cut are a trial (trials 7 and 8).
  Spotlight is unlikely to index it ([Eclectic Light][spotlight-sequoia]).
- Cloud providers that use a File Provider extension put their folders under `~/Library/CloudStorage`.
  A file there can be dataless:
  "A file that contains only metadata is known as a dataless file";
  accessing it makes the system "materialize" it,
  redownloading its contents ([TN3150][tn3150]).
- Apple's technote warns that "enumerating a directory's contents and checking whether a file exists using `file`" can materialize dataless files,
  and shows a trace where `getattrlistbulk` ends in `apfs_materialize_dataless_file_ext` ([TN3150][tn3150]).
  It names `stat` and `getattrlist` as ways to see `SF_DATALESS`,
  warns that both also materialize dataless intermediate folders,
  and gives `setiopolicy_np` with `IOPOL_MATERIALIZE_DATALESS_FILES_OFF` as the per-thread opt-out,
  with `EDEADLK` as an error to expect when materialization is refused ([TN3150][tn3150]).
- Spotlight on iCloud Drive cannot search an evicted file until it is downloaded again ([Eclectic Light][spotlight-sequoia]).
- Whether a provider syncs a dot-folder such as `.monochromatic-music-player`,
  and whether its file names are normalized differently from a local disk,
  is a trial (trial 11).

### What the player does today

- The walk lists a cloud folder like any folder:
  `read_dir` on each folder and `entry.metadata` (a stat of the entry) for each audio file it finds (`package/music-player/desktop-app/src/folder_listing.rs:225`,
  `:316`,
  `:340`).
  Only a failure that says "nothing is there" is treated as empty;
  a timeout is not (`package/music-player/desktop-app/src/drive_answer.rs:143`).
  The walk runs on a worker thread,
  so the window stays responsive while it waits (the audit says nothing that plays or answers a person waits for the folder,
  except the list itself).
- Measuring reads every file in the background,
  because the owner decided so for a cloud mount (the plan's section "What is measured on a cloud mount or a phone").
  That plan was written about the owner's Google Drive mounted with rclone;
  a dataless File Provider file is read for the first time here and is therefore downloaded,
  unless the player opts out.
- The player does not check `SF_DATALESS` and does not call `setiopolicy_np` anywhere;
  its `stat`,
  `read_dir` and `open` are plain POSIX calls from the Rust standard library (**code**:
  `package/music-player/desktop-app/src/folder_listing.rs:225`,
  `package/music-player/desktop-app/src/decode.rs:529`).
  So whether the first walk materializes files,
  and whether measuring downloads the whole library,
  is settled by the provider's reaction to these calls (trial 11).
- The cache folder is created inside the chosen cloud folder by the first write,
  so the provider sees every appended batch and a rewritten facts file (`package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:107`,
  `package/music-player/desktop-app/src/music_folder_library_service/desktop_cache_folder.rs:188`).
  The plan already counts this for the owner's sync:
  about 850 KB for 5,000 tracks per batch.
  The cache folder's upward search stops at the child of the home folder,
  so for a folder under `~/Library/CloudStorage` the highest folder asked is `~/Library/CloudStorage` (`package/music-player/desktop-app/src/music_folder_cache.rs:542`).
  A stray `.monochromatic-music-player` directly under `~/Library/CloudStorage` would win for every provider's library,
  which is unlikely but is the rule as written **code**.

### What a person notices

- On a Mac with an evicted iCloud Drive or another File Provider library,
  opening the music folder can begin downloading every track before the list settles or before any track is played,
  filling the local disk and using the network.
  If the walk's stat also materializes,
  the first list is as slow as the whole download.
- Measuring then downloads whatever is still dataless,
  even when the person only wanted to browse,
  and every write to the cache uploads the growing facts file through the provider.
- On a provider that does not sync dot-folders the levels stay local while the music syncs,
  so the promised sharing of levels across devices does not happen.
- On an SMB share nothing is local-only;
  every stat and read crosses the network,
  so a server that stops answering can hang a call instead of failing it (trial 7).

### What to change, ranked

1.  During the walk and the refresh,
    check `SF_DATALESS` and turn materialization off with
    `IOPOL_MATERIALIZE_DATALESS_FILES_OFF` for the threads that list and stat the folder,
    so a list never downloads a file that the person did not play or measure yet.
    A first list that downloads a library can fill a disk and a data plan;
    this is the largest visible harm here and the technote gives the two calls that prevent it.
2.  Decide with the owner whether measuring on a File Provider folder that can hold dataless files stays "everything in the background".
    That decision was taken for an rclone cloud mount;
    for a folder that holds only file names,
    "everything" means downloading everything.
    The alternatives are to measure dataless files only when a track is about to play,
    or to ask first when the folder has dataless files;
    the question is left open here because no measurement decides it.
3.  Check that the chosen provider syncs `.monochromatic-music-player` and what it does to the cache file when it uploads it,
    and tell the person in Settings or the help page when levels cannot be shared that way (trial 11).
    This is a smaller loss than a filled disk but breaks the shared-level promise.
4.  On SMB,
    use the non-local look on focus from the section **File watching on external and network drives**,
    and treat a failed or timed-out call as no answer,
    as the code already does for any error it does not read as a refusal or absence (`package/music-player/desktop-app/src/drive_answer.rs:143`).
    Pairs with item 1 of the section **File watching on external and network drives**.

### What only a trial on a Mac settles

- Trial 11:
  on a Mac with an evicted iCloud Drive or File Provider folder,
  whether the first walk materializes files,
  what measuring downloads,
  whether the dot-folder and the facts file sync,
  and whether the per-thread opt-out lets the walk stat a dataless file without downloading it.
- Trials 7 and 8 cover SMB reads,
  blocking and events.

## Trials on a Mac

Each trial uses a build of this branch on the Apple Silicon Mac reached as `ssh m1` (the package's macOS bundle and sign tasks are `//package/music-player/desktop-app:bundle.macos` and `:sign.macos` in `package/music-player/desktop-app/BUILD:455`,
`:472`).
Record for each step the command,
its output,
the app's log lines,
and the path and size of every cache file made.
Stop the app between trials that change a drive's state.

### Trial 1: extra files on exFAT and FAT

1.  Format one USB stick or card as exFAT and one as FAT32.
2.  On the Mac,
    copy a few tracks and a folder with accented names into the drive with the Finder,
    one file with a Finder tag and one with a comment.
3.  List the drive with `ls -la` and `ls -laO`.
    Record every `._` file,
    `.DS_Store`,
    `.Spotlight-V100`,
    `.fseventsd`,
    `.Trashes`,
    `.TemporaryItems`.
4.  Open the drive's root as the library once and a subfolder once.
    Record which folders the app logs as listed (`cannot read dir`,
    `a listed file does not answer`).
5.  Wait for Spotlight to index the drive (`mdutil -s /Volumes/<name>`),
    then repeat step 4.
6.  Settles:
    which files appear,
    which are walked,
    and whether `._Song.flac` ever becomes a row.

### Trial 2: deleting a track on a drive

1.  With the signed hardened build,
    open a drive whose root is the library and delete one track through the player's menu.
    Record whether macOS asks to control the Finder,
    an error text,
    the sound,
    and the new row.
2.  Run `ls -la /Volumes/<name>/.Trashes` and `ls -la /Volumes/<name>/.Trashes/$(id -u)`.
    Record the mode of `.Trashes` and where the track went.
3.  Repeat with a library folder below the drive root.
4.  Watch the app's log for the removal and any re-addition of the path inside `.Trashes`,
    and whether the row returns.
5.  Settles:
    the trash method's permission and outcome,
    whether Undo is absent,
    and whether a deleted row reappears from `.Trashes`.

### Trial 3: mount names and a renamed mount point

1.  Format two drives with the same volume name,
    "Music".
    Mount the first,
    then the second.
    Record `ls -la /Volumes` and the exact mount points.
2.  Save the first as the library,
    play a track,
    quit,
    unmount both,
    and mount the second first.
3.  Start the app.
    Record which folder it opens,
    which drive's `.monochromatic-music-player` it uses,
    whether it says the folder is not there,
    and which track is selected.
4.  Unmount without ejecting while measuring,
    or create a leftover `/Volumes/Music` folder (root),
    restart with no saved track and start the app.
    Record whether it opens the empty folder and creates `.monochromatic-music-player` inside it.
5.  With the same drive mounted at `/Volumes/Music 1`,
    start the app three times.
    After each start record the names and sizes of files in `.monochromatic-music-player` on the drive and in the app folder,
    and the time to the first list.
6.  Settles:
    the suffix rule,
    the wrong-drive open,
    the leftover-folder write,
    and the predicted churn of numbered facts files.

### Trial 4: names and times across systems

1.  On the exFAT and FAT32 drives,
    create files named `Café.flac` and `café.FLAC` (NFC) from Linux or Windows.
    Record `ls | xxd` and `stat -f '%N %m %Sm'` on each system after mounting on the Mac.
2.  Do the same from macOS and read the names back on Linux or Windows.
3.  Copy the folder's `.monochromatic-music-player` and measure the same files with the player on each system in turn.
    After each switch,
    record in the app's log whether each file was measured again,
    and compare the facts records' path bytes and times.
4.  On FAT32,
    change the Mac's time zone by one hour and record the reported modified times before and after,
    with the app started on both.
5.  Settles:
    whether normalized forms differ per system,
    whether case survives,
    whether a 10 ms exFAT time keeps its value across systems,
    and whether a level is reused.

### Trial 5: a write that fails on each format

1.  Mount an NTFS drive,
    a read-only SMB share and a full drive (or a small volume with too little room).
2.  Try `mkdir /Volumes/<name>/.monochromatic-music-player` and record `errno` and the message with `perl -e 'mkdir ... or die $!'` or `python3`.
    Record the format from `diskutil info` and `mount`.
3.  Open the library in the app,
    let it measure a few tracks,
    and record the text in Settings,
    any system notification,
    and the app's log lines about the write failure.
4.  Start a second time and check whether the levels are reused and where the cache files are.
5.  Settles:
    the errno per format,
    the chosen text,
    the missing notification,
    and the fallback to the private cache.

### Trial 6: eject and pull while idle, measuring and playing

1.  With the player idle on an exFAT drive,
    run `diskutil eject /Volumes/<name>` and `sudo lsof /Volumes/<name>`.
    Record who holds files.
2.  Start measuring a large folder and repeat.
    Then play a track and repeat.
    Record the eject output and whether measuring pauses or continues.
3.  Pull the cable while idle,
    during a walk,
    during a facts write and during playback.
    Record each log line with its time,
    any notification,
    and what the list and the clicked track do.
4.  Mount the drive again at the same path and wait two minutes.
    Record whether new files on it appear and whether the watch is registered again.
5.  Settles:
    what blocks an eject,
    how long calls hang after a pull,
    what is shown,
    and whether a reinsert refreshes the list.

### Trial 7: a cut SMB share and a sleeping USB disk

1.  Mount an SMB share from another machine,
    open its music folder,
    and cut the network on the server side (or turn its interface off).
    Time `ls /Volumes/<share>` and a track click;
    record how long each blocks and whether the window still answers keys.
2.  Let a USB hard disk sleep (its own idle timer or the Mac's "put hard disks to sleep" setting),
    then click a track and read the first list.
    Time from click to sound and to the first row.
3.  Settles:
    the block times of `read_dir`,
    `open` and read on SMB and on a sleeping drive,
    and whether a timed-out call returns an error or waits longer.

### Trial 8: what the watcher sees on exFAT and SMB

1.  With the app running on an exFAT library,
    create,
    rename and delete files from the Finder and from a shell on the Mac.
    Record the debounce log line and the time to the row change.
2.  Repeat with files created by another computer on an SMB share.
3.  Unmount and mount the exFAT drive while the app runs.
    Create files while it is away and after it returns.
    Record whether the new files appear and whether any log line names a remount or a watch registration.
4.  Copy many small files at once into the drive and watch for a rescan (the log names the rescan).
5.  Settles:
    local and remote event delivery,
    lost changes while away,
    reinsert behavior,
    and the cost of an overflow.

### Trial 9: the player's own files as events

1.  On a fresh drive with no `.fseventsd`,
    open the library in the app,
    let it measure a few tracks and write a facts batch.
    Record whether `.fseventsd` appears and whether the app's log shows events it dropped for the cache folder.
2.  Run a Spotlight reindex of the drive (`sudo mdutil -E /Volumes/<name>`) while the app runs on its root.
    Record the app's log lines and the walk or folder events.
3.  Settles:
    whether the player's own work causes FSEvents writes or events,
    and what a reindex says to the player.

### Trial 10: forcing writes on each drive

1.  With a small program (C or Python's `fcntl`),
    on exFAT,
    FAT32,
    NTFS and SMB create a file,
    call `fsync`,
    then `fcntl(fd, F_FULLFSYNC)`,
    and call `fsync` on an open folder.
    Record each return value and elapsed time.
2.  Let the app append a facts batch and pull the cable right after the write's log line.
    Remount and check the last records of the facts file and whether `fsck` runs or a repair is asked.
3.  Repeat with a rewrite of the facts file,
    pulling right after the rename's log line.
    Record whether the final name or only a temporary name remains.
4.  Settles:
    whether `F_FULLFSYNC` is supported on exFAT and SMB,
    its time,
    and what a pull loses.

### Trial 11: a cloud folder with evicted files and a precomposed SMB share

1.  On a Mac with an iCloud Drive or File Provider music folder whose files are evicted (`ls -lO` shows `dataless`),
    record the number and total size of files before starting.
2.  Open the folder in the app and record the network and disk activity until the first list.
    Check whether any file is now downloaded before a track was played.
    Then let measuring run and record whether the rest are downloaded.
3.  Check whether `.monochromatic-music-player` and its files arrive on the provider's server,
    and what the provider did with the facts file across two batches.
4.  On an SMB share that writes precomposed names,
    create `Café.flac` on the server,
    read it on the Mac,
    and record its bytes and the level's reuse.
5.  Optionally,
    run a tiny program that sets `IOPOL_MATERIALIZE_DATALESS_FILES_OFF` for a thread before `stat` on a dataless file and records whether the file stays dataless.
6.  Settles:
    whether the walk or measuring materializes files,
    how much a first open downloads,
    whether the cache syncs,
    and whether the per-thread opt-out works.

## What this document did not settle

- No Mac was reached or run in this work.
  Every point marked **trial** has its steps in the section **Trials on a Mac**.
- Permission to read a removable or network drive is outside this document.
- The exact set of filesystems that get `._` sidecars,
  the exact permissions and contents of `.Trashes` on each format,
  the error and hang times of a pulled or cut-off volume,
  and the materialization behavior of a provider are all trial results and not assumed here.
- An open question for the owner:
  should measuring on a cloud folder that holds dataless files stay "everything in the background",
  or only local files and the track about to play (the last point in the section **Network drives and cloud folders whose files are present only by name**)?
- Every behavior claim about the player rests on the code in this worktree,
  not on a run of the macOS build;
  the app's macOS bundle and signing were not built here.

## Sources and references

[fsync]: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fsync.2.html
[fcntl]: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fcntl.2.html
[apfs-faq]: https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html
[qa1173]: https://developer.apple.com/library/archive/qa/qa1173/_index.html
[apple-101830]: https://support.apple.com/en-ie/101830
[apple-101248]: https://support.apple.com/en-ie/101248
[fsevents-overview]: https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/TechnologyOverview/TechnologyOverview.html
[fsevents-using]: https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html
[tn3150]: https://developer.apple.com/documentation/technotes/tn3150-getting-ready-for-data-less-files
[hardened-runtime]: https://developer.apple.com/documentation/security/hardened-runtime
[exfat-spec]: https://learn.microsoft.com/en-us/windows/win32/fileio/exfat-specification
[file-times]: https://learn.microsoft.com/en-us/windows/win32/sysinfo/file-times
[hidden-folders]: https://eclecticlight.co/2018/03/01/what-are-all-those-hidden-folders-then/
[unmount]: https://eclecticlight.co/2025/01/24/what-to-do-when-macos-wont-let-you-unmount-a-volume/
[spotlight-sequoia]: https://eclecticlight.co/2024/11/29/using-and-troubleshooting-spotlight-in-sequoia-summary/
[exclusions]: https://eclecticlight.co/2024/07/09/excluding-folders-and-files-from-time-machine-spotlight-and-icloud-drive/
[appledouble-forum]: https://developer.apple.com/forums/thread/771491
[git-unicode-fixture]: https://raw.githubusercontent.com/git/git/master/t/lib-unicode-nfc-nfd.sh
