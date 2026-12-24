# The desktop music player on imitated storage

This computer and the cloud machines have enterprise SSDs,
which hide what a slow disk does to the player.
So the release app of commit `067b888a123` ran with its window inside a throwaway virtual machine
whose drives behave like others.
A Claude Sonnet run did it on 2026-12-23;
the session read its report and checked the causes named here in the code.
The command is `package/music-player/desktop-e2e:run.imitated-storage`,
and the package's README gives the source of each figure of a drive.

## How far to trust it

- Each storage had one run of three starts:
  cold,
  cold after a restart,
  and warm.
  The host was busy,
  and `strace` slowed every start alike.
  The control is the host's SSD without any delay.
- The library was four tracks of a minute and 2,000 of a second in 40 folders.
- "Click" is the time from a click on the first row to sound while the measuring runs.

## What a person notices

### The list never came at a million files

The walk of 100,000 folders took 90 s,
and no list came in the three minutes after it.
The look at the folder waits for the private cache (`finish_listing`,
`relock_unit`) before it hands over the list,
and the cache's thread tries the time locks of each folder,
about 100 folders a second.
The private cache is not needed at all while the music folder holds the levels.

### The sound stopped on network folders

Up to 7.3 s on a cloud mount whose network was cut for 12 s,
and 4.0 s on NFS over Wi-Fi without a cut.
The player holds one second of sound ahead and nothing else.

### A start without the drive forgets the folder

Found by reading:
`main.rs` opens the system's music folder when the saved one is not there,
and the next save writes that over the choice,
the last track and the position.
It also asks for the saved folder on the main thread,
so a network folder that does not answer holds back the window.

### Quitting left a process behind on a cloud mount

Two measuring threads waited in `openat` for rclone,
and the process had not ended 120 s after the quit.
The kernel keeps such a process;
whether the window closed at once was not looked at.

### A click just after the list appeared was no fault of the player

At a first start on a fast disk a click 0.3 s after the rows got no reaction,
and one after a second did.
A hundred tries on the same day found why:
all 34 lost clicks came before the window had drawn its first frame,
which the player's log runs ahead of.
The nested compositor sent them to nobody and answered that all was well.
A person cannot click on a window that is not there yet.

### Every track was measured twice at a first start

A second sweep starts while the first goes on:
4,010 measurements for 2,006 tracks,
and half of all bytes read a second time.

## Tried again after the changes, 2026-12-24T01:41Z

The release app of the branch `feat/music-player-cache-in-the-music-folder`,
in which each track is measured once,
what is heard goes first,
what plays is read ahead,
and neither start nor quit waits for the drive.
The network was cut for 12 s while a track played,
and once more at the last quit.
The control was slower than on the day before (3.2 s for the first list),
so the times to the list are compared within this run only.

- Longest gap in the sound:
  210 ms on the cloud mount with `--vfs-cache-mode writes`,
  at the change to another track (7.3 s before);
  140 ms with `full`;
  10 ms on NFS over Wi-Fi (4.0 s before);
  50 ms on the control.
  The recording covers about the first eight of the twelve seconds without a network.
- Quit while the network is cut:
  the window is gone after 46 ms,
  73 ms and 51 ms;
  the process after 20 s,
  105 s and 0.3 s.
- Every track was measured once:
  2,004 measurements for 2,004 tracks on the control.
- Every key was answered,
  at the latest after 69 ms.
- List at the first start:
  7.4 s on the cloud mount,
  6.2 s with `full`,
  4.7 s on NFS,
  3.2 s on the control.
  The list still waits for the whole walk of the folder.
- With `full` a process stayed for more than two minutes after a quit in which nothing was cut.
  The bench renames a file on the server while the player reads it;
  the bench's own `rclone` server then answers with an empty body,
  the mount tries again for ever,
  and each later open of the file waits in the kernel,
  in any program and also after a new start.
  A server that says "not found" ends the read with an error after about two seconds.
  The player's window was gone at once.
  [How it comes about](../troubleshooting/rclone-full-cache-a-read-that-is-never-answered-after-a-rename-elsewhere.md).
- The distant SMB folder could not be tried;
  the bench did not keep the reason.

## The slow clicks on NFS were those of an older build, 2026-12-24T07:40Z

Four runs on NFS over Wi-Fi earlier that night gave 891,
26,747,
808 and 8,490 ms from a click to sound while the library was measured,
and 7,890,
227,
28,664 and 159 ms after a restart.
Their traces show no read-ahead thread:
they measured a release build from before the read-ahead,
which a new worktree held as a copy of another checkout's build folder.
The bench now refuses such a build (`current-build.ts`).

The same guest and storage,
the two builds in turns,
with the host's load average between 13 and 40:

- The build of 2026-12-21,
  three runs:
  384,
  801 and 26,158 ms while measuring,
  and 134,
  157 and 569 ms after a restart.
- A build of this branch (`70725851ffd`),
  seven runs:
  47 to 92 ms while measuring,
  and 154 to 234 ms after a restart.
- The hard disk as a control,
  this branch,
  one run:
  49 and 257 ms.

In the run with 26,158 ms the click reached the window after 2 ms and the walk of the folder ended after 630 ms.
The player then opened no file for the click until the private cache logged
that its listing's unlock had finished,
after 26,090 ms.
It showed the track after 26,112 ms,
and measuring started only after the wait had ended.
The network was not cut during the click,
and the longest single call on the drive was 164 ms.
In a fast run of this branch the click reached the window after 14 ms,
the track showed after 39 ms,
and sound came after 86 ms:
the private cache sleeps while the music folder holds the levels.
The slow case after a restart was not repeated,
so its cause is not shown.

## A folder that cannot be written, 2026-12-24T08:40Z

In a folder that has refused writes the private cache stays awake,
and the end of the walk waited for it to take the listing,
which waits for the keyring.
A press among the rows of that walk was held until then,
or dropped after a restart,
and a saved track waited too.
Tests with a silent,
a locked and a missing keyring showed this and now pass
(`controller_press_during_the_walk_tests.rs`):
the pressed track loads from its own file,
and the walk's list is answered before the cache has it.
A saved track known only by its sealed name still waits for the secret that opens the name.

NFS over Wi-Fi mounted read-only,
the builds in turns,
two runs each,
host load average between 5 and 27,
click to sound while measuring and after a restart:

- before:
  128 and 150 ms,
  130 and 219 ms;
- after:
  140 and 173 ms,
  148 and 150 ms.

The runs do not tell the builds apart:
the guest has no secret service,
so the keyring answers at once,
and the walk ends within a second.
The bench does not imitate a locked or silent keyring.

## Figures by storage

These are from the first run.

### Control, the host's SSD

- List:
  1.7 s cold,
  1.3 s after a restart,
  0.6 s warm.
- Click:
  41 ms.

### Hard disk with exFAT

- List:
  7.9 s,
  7.5 s and 6.4 s.
  About 3.5 s of the warm start went into the shader cache of the software renderer in the home folder,
  which a real graphics card does not need in that way;
  that was not tried.
- Click:
  133 ms.
- One `fsync` took 3.9 s while the list was awaited.
  Those of the private cache and of the listening state are gone since.

### Google Drive through rclone, imitated by a local server

- Without rclone's file cache:
  list 7.9 s,
  2.8 s and 1.1 s;
  click 2.1 s;
  gaps up to 0.6 s.
- With `--vfs-cache-mode writes`:
  list 7.3 s,
  1.6 s and 1.1 s;
  click 0.66 s;
  gaps up to 7.3 s.
- With `--vfs-cache-mode full`:
  list 6.0 s,
  2.1 s and 1.0 s;
  click 0.50 s;
  gaps up to 30 ms.

### USB stick or card with exFAT

- List:
  2.7 s,
  2.8 s and 1.6 s.
- Click:
  566 ms.

### Consumer SSD

- List:
  3.5 s,
  1.4 s and 0.5 s.
- Click:
  52 ms.

### NFS over Wi-Fi

- List:
  2.9 s,
  1.5 s and 0.3 s.
- Click:
  68 ms.

## What held

- The window answered every key,
  the slowest after 240 ms.
- The main thread did none of the walk.
- Levels stood after a restart wherever the measuring had ended,
  and only changed files were measured again.
- The facts file takes about 110 bytes for each track.

## Not tried

- SMB gave no result.
- The disk that sleeps never slept,
  because the measuring went on.
- A phone over MTP was only read about.
  GVfs takes one lock for each operation,
  so the phone does one thing at a time;
  reading at a place and adding to a file work on phones with Android's extension.
  jmtpfs fetches a whole file at each opening and sends it whole after a change.
- The upload of a large facts file by a cloud mount was not measured.
