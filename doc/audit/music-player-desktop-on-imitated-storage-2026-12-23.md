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

## Figures by storage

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
