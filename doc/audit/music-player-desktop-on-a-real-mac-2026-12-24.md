# The desktop music player tried on drives on a real Mac

Status:
trials run on 2026-12-23 between 22:45 and 23:19 (UTC-05:00,
the Mac's clock),
unapproved and non-final.
Run and written by the assistant of the branch `docs/music-player-desktop-tried-on-drives-on-the-real-mac`.
Nobody else has reviewed it,
and it cites no acceptance by the owner.
Nothing in the player was changed.

The trials are those of [the plan for drives macOS mounts](../planning/music-player-desktop-on-external-drives-under-macos.md).

## What was run, and how

- The Mac:
  macOS 27.2.1 on Apple Silicon,
  reached over ssh.
- The player:
  commit `fa848d981f1` of `feat/music-player-cache-in-the-music-folder`,
  built with `cargo build --release --locked --features slint/mcp` and `SLINT_EMIT_DEBUG_INFO=1`.
  It is a plain binary,
  not the signed app bundle.
- It ran with `SLINT_BACKEND=headless` (no window on the screen),
  with `HOME` set to a folder of the trial,
  and was driven through its own MCP server on `127.0.0.1`.
  Clicks and pictures were the player's own;
  no input reached another program.
- Drives were disk images made with `hdiutil`:
  exFAT,
  FAT32,
  APFS,
  HFS+,
  and one FAT32 image written on Linux with `mkfs.fat` and `mcopy`.
- Music was tones made with `ffmpeg`.
  The Mac's output was already muted and stayed muted.

### Where an image may differ from a real drive

- macOS reports each image as `Removable` with protocol `Disk Image`.
  Its privacy permission for removable volumes may treat a real drive otherwise.
- Spotlight indexing was disabled on every image (`mdutil -s`),
  so no trial shows what an indexed drive does.
- The images lie on a fast disk:
  measuring ends sooner than on a slow drive,
  and a sleeping disk's delay never happens.
- Nothing shows the errors or waits of a pulled cable.
  A forced detach stood in for it.

## Findings, by what a person would notice

### A second drive of the same name is opened as the library

Steps:
two exFAT images both named `AgentExfat`;
the player opened the first and played `tone2`;
both were detached;
the other one was attached first,
then the first one;
the player was started with no argument.

- The drive attached first got `/Volumes/AgentExfat`,
  the second `/Volumes/AgentExfat 1`,
  and the second kept that name after the first left.
- The player opened the other drive without a word,
  listed its one file,
  and wrote a `facts-` file with its own installation number into that drive's cache folder.
- With only the right drive attached,
  as `/Volumes/AgentExfat 1`,
  it showed "The folder “AgentExfat” is not there right now.
  It opens by itself when its drive is back."
  and stayed so.

The plan's guess held for both.

One claim did not hold as written:
after the folder was opened by hand at the suffixed name,
the first write of a listening record took one new installation number,
and the next start reused it (`listening-…-0000000000000002`,
then `-0000000000000003`,
same number).
The plan expected a new number at every start.
No facts file was rewritten,
because nothing new had to be measured;
a start that does have to write facts was not tried.

### Moving a track to the trash asks the Finder, and a refusal is shown as a raw error

Deleting was not tried against the real Finder:
for the ssh session `AEDeterminePermissionToAutomateTarget` answered `-1744`
(consent would be required),
so a delete would have left a permission dialog on the person's screen.
Instead a script named `osascript` stood first on the player's `PATH`,
recorded what it was asked,
and either refused or moved the file with `NSFileManager.trashItem`.

- The player asked for `tell application "Finder" to delete { POSIX file "…" }`.
- Refused with the text of error `-1743`,
  the file stayed,
  and a message over the list read "The file could not be moved to the trash:
  Error during a `trash` operation:
  Os { code:
  1,
  description:
  …".
  The message is taller than its box,
  so its first and last lines are cut off.
- Allowed,
  the file went to `/Volumes/<name>/.Trashes/501/`,
  its row left the list,
  and no Undo was offered.
- At the next start the deleted track did not return,
  on exFAT (where the player's user can list `.Trashes`) or on HFS+ (where `.Trashes` is `d-wx--x--t`).

The plan expected the row to come back from `.Trashes`.
That is wrong for this branch,
which carries `49891c4bac7` (songs in a drive's trash are no tracks);
`main` did not carry that commit when this was written.

What a person would be asked on the first real delete,
by the signed app,
is still open.

### A file named with decomposed accents on FAT32 is listed and cannot be opened

Steps:
`mcopy` on Linux wrote `Über NFD.flac` with the letter stored as `U` plus `U+0308` into a FAT32 image,
beside names with precomposed letters.

- macOS listed the file,
  and then `stat` and `open` answered "No such file or directory" for the decomposed and the precomposed spelling.
  `ls -l` failed the same way.
- The precomposed names on the same image opened.
- The player lists the track,
  shows "Can't be played" on its row once chosen,
  and never measures it (`skip: no fingerprint`).

The cause is in macOS's FAT driver,
not in the player:
see [the troubleshooting record](../troubleshooting/macos-cannot-open-a-decomposed-file-name-on-fat32.md).

### A drive the player may not read shows "No audio found", or never finishes reading

A denial for the player alone was imitated with `sandbox-exec` (`deny file-read*`),
which also refuses `stat`.
macOS's privacy refusal is expected to allow `stat` and refuse the listing,
so the second case in particular may not happen that way.

- A denied subfolder:
  its five tracks were missing from the list,
  with no word to the person.
  The log warned `Operation not permitted`.
- The whole drive denied,
  as the saved folder:
  "No audio found in AgentApfs".
- The whole drive denied,
  named on the command line:
  the player opened its **parent**,
  `/Volumes`,
  and after six seconds still showed "Reading your library".

The last case follows `package/music-player/desktop-app/src/cli.rs` `open_target`:
a path for which `is_dir()` is false is treated as a file and its parent is opened.
By reading that code,
a path to a drive that is gone does the same.
In the trial it walked every mounted drive under `/Volumes`,
the person's own included,
and counted 88 audio files before the player was stopped.
No file name was logged,
nothing was measured and nothing was written there.

For the signed app,
the plan for [notifications on macOS and Windows](../planning/music-player-desktop-notifications-on-macos-and-windows.md)
says a person refuses or allows removable volumes in System Settings under Privacy & Security.
That switch was not touched.

### Eject is refused while the player measures, and works afterwards

Sixty tracks of fifteen minutes on exFAT,
`diskutil eject` as the eject,
`lsof` on the player's process only.

- While measuring,
  eight tracks and the root folder were held open,
  and macOS refused the eject and named the player's process.
  A track chosen during that time changed nothing about the refusal.
- With every level measured,
  only the root folder was held open,
  and the eject succeeded while idle,
  while a track played and while it was paused.
- After the eject the playing track kept playing from memory (position `0:04`,
  then `0:08`),
  and the window said nothing.
  Longer tracks than these were not tried.

A forced detach during playback (made while measuring still ran):
the list stayed,
"Next track" went on playing the following tracks from memory,
facts stayed in the private cache,
and the Settings text was the one for a folder that "could be written before".
Attaching the drive again while the player ran was not tried after a real removal.

The plan's guess held for measuring.
It did not hold for playing:
a track being played did not keep the drive busy.

### A read-only drive: the place is not restored and levels are measured again

exFAT image attached with `hdiutil attach -readonly`.

- The tracks were listed and measured.
  Settings said "The app can't add files to this folder."
  with "Learn more".
  The log's full text goes on:
  "Track levels and your place stay in this app,
  on this device."
- At the next start no track was chosen,
  and all four tracks were measured again,
  also when the first run was left thirty seconds after its pause.
  `session.json` held the folder and the position (`4.0`),
  and the app folder held a `peak-cache`.
  Both runs were ended with `SIGTERM`;
  quitting from the menu was not tried.
- The player's log of these runs says that the Keychain did not take the key:
  `macOS Keychain SecItemAdd failed status=-60008`,
  then `sealed_ok=false`.
  The runs came in over `ssh` with `HOME` set to a folder of the trial.
  So this trial does not show what a person's Mac does,
  where the Keychain takes the key;
  it shows what is lost when it does not.
- Moving a track to the trash failed with a raw message of the same shape.
  Its reason came from the stand-in script,
  so it says nothing about what the Finder would answer.

The plan's guess that macOS gets the generic text held.

### Changes made while the player was closed

APFS image;
`tone2` played and paused,
then the player closed,
`tone2` renamed,
`tone1` deleted,
`tone9` added,
`tone4` replaced.

- The next start listed the new state,
  and measured the added and the replaced file only;
  the renamed one kept its level.
- The chosen track was not followed to its new name:
  `tone3` was chosen,
  at `0:00`.

### A folder that stays behind, empty

macOS refused `hdiutil attach -mountpoint` under the trial's folder,
and `/Volumes` belongs to root,
so a real leftover mount folder was not made.
An emptied folder of the trial stood in for it.

- With a saved track,
  the player showed "The folder “Music” is not there right now."
  and wrote nothing into it.
  This held.
- A folder opened by name with no track chosen was not saved at all,
  so the plan's case of a saved folder without a saved place did not come about.

### Extra files macOS writes: none became a row

- Every image got `.fseventsd` when it mounted.
  `.Trashes` appeared after a trash.
  `.Spotlight-V100`,
  `.DS_Store` and `.TemporaryItems` never appeared;
  no Finder window showed any image,
  and indexing was off.
- A file with a Finder comment or a quarantine mark got a `._` file on exFAT and FAT32,
  none on APFS and HFS+.
  The player listed none of them.
- The plan said the player causes no `._` files of its own.
  It does:
  macOS marks what the player creates with `com.apple.provenance`,
  so `._.monochromatic-music-player` and `._facts-…` appear on exFAT.
  The player ignores them.

### Accents: what macOS hands the player

- exFAT,
  FAT32 and HFS+ listed every accented name decomposed,
  also names stored precomposed,
  Linux-written ones included.
  APFS listed each name as it was written.
- The tracks with precomposed names on the Linux-written image played and were measured.
- A facts record is keyed by the name's bytes,
  so by reading the code a level written on Linux for a precomposed name is not found on the Mac.
  No image carried a level written on Linux,
  so this was not observed.

## Identities from `fs-id`

`package/fs-id/cli`,
built from the same commit,
answered `volume-uuid_…` with `stable` for every image:
exFAT,
both FAT32 images,
APFS and HFS+.

- The identity stayed the same after `diskutil rename`,
  after a detach and attach under the new name,
  and under a suffixed mount point (`/Volumes/AgentExfat 1`).
- Two images of one name had two identities.
- Not tried:
  NTFS,
  SMB,
  a cloud folder,
  a byte-for-byte copy of a drive (which by expectation carries the same identity),
  and the Linux-written image after a reattach.

## Not tried

- A Finder copy onto a drive,
  and the Finder's own delete and its dialogs.
- The signed and bundled app.
- A physical drive,
  a pulled cable,
  a sleeping disk,
  NTFS,
  a network share and a cloud folder.
- Trials 6 to 11 of the plan,
  except as said here.
