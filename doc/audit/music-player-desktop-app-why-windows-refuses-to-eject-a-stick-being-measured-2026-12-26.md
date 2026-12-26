# Why Windows refuses to eject a USB stick while the player measures its songs, 2026-12-26

**Written by Claude.**
Unapproved and non-final.
The page records measurements only;
it changes no code,
because the task asked for the cause and the mend to propose,
not the mend itself.

## The machine, the guest, the stick and the player

**Written by Claude.**
One rented Google Cloud machine,
`mp-why-eject-1`
(`mvm --backend gcloud create --image ubuntu --needs-vm kvm --vcpus 8 --memory 16 --delete-after 6h mp-why-eject-1`),
placed as a `c3-standard-8` SPOT instance in `us-south1-a`.
Inside it a Windows Server 2025 Standard Evaluation desktop guest
(4 vCPUs,
6 GiB,
build 26100.ge_release.240331-1435),
with one `usb-audio` output (`audiodev none`)
and one `usb-storage` stick (`stick.img`,
raw,
4 GiB,
serial `STICK001`).
The stick held 24 invented silent WAV files of 600 seconds each in `E:\Music`.
The player was the released Windows x64 file of version 0.2.0,
the artifact `asset-windows-x64` of release run `51922051945`
(commit `6affd809f2f0a975b24e436e196b23dc0b6ad302` on `main`,
sha256 `e71c042a715e884f844aa5253d945b62a02f96589c76b817173b2605f0921887`).
Every trial attached the stick anew,
reset the player's folder in AppData,
and removed the hidden folder in `E:\Music` when the case called for a fresh cache.
Explorer was open at `This PC`;
the Eject verb was invoked from that Shell item,
as the earlier page did.

## Case 1: the control without the player, and the player measuring

**Written by Claude.**
Three control runs without the player alternated with three runs with the player.
In each control run a PowerShell script read all 24 files,
four at once,
each whole file read to its end and its handle closed,
and then asked Explorer's Eject.

- Controls (three of three ejected):
  - run 1:
    read 2,540,161,056 bytes from 10:12:15.899 to 10:12:17.609,
    Eject invoked 10:12:19.715,
    gone in 420 ms;
  - run 2:
    read from 10:13:49.287 to 10:13:49.967,
    Eject invoked 10:13:50.439,
    gone in 469 ms;
  - run 3:
    read from 10:15:06.750 to 10:15:07.413,
    Eject invoked 10:15:07.888,
    gone in 571 ms.
  No `Microsoft-Windows-Kernel-PnP` event 225 was logged at those times.
  In Explorer the `MusicStick (E:)` icon disappeared and a
  `Safe To Remove Hardware` notification appeared.
- Player measuring (three of three refused):
  - run 1:
    `warming sweep started` at 10:12:59.066918Z,
    startup facts write ended at 10:12:59.057197Z,
    Eject invoked 10:12:59.702;
    `UnmountRequested` at 10:12:59.764463Z;
    `let go of the drive; answering the system clear=true still_open=0 microseconds=2762` at 10:12:59.767349Z;
    `RemovalCancelled` at 10:12:59.893416Z;
    event 225 at 10:12:59.8931477Z named `System`,
    process 4;
    the drive stayed.
  - run 2:
    `warming sweep started` at 10:14:17.147370Z,
    startup facts write ended at 10:14:17.146622Z,
    Eject invoked 10:14:17.972;
    `UnmountRequested` at 10:14:17.984912Z;
    `let go ... clear=true still_open=0 microseconds=21294` at 10:14:18.006326Z;
    `RemovalCancelled` at 10:14:18.072026Z;
    event 225 at 10:14:18.0693753Z named `System`,
    process 4;
    the drive stayed.
  - run 3:
    `warming sweep started` at 10:15:35.788502Z,
    startup facts write ended at 10:15:35.749515Z,
    Eject invoked 10:15:36.474;
    `UnmountRequested` at 10:15:36.488147Z;
    `let go ... clear=true still_open=0 microseconds=2977` at 10:15:36.491252Z;
    `RemovalCancelled` at 10:15:36.649881Z;
    event 225 at 10:15:36.6482249Z named `System`,
    process 4;
    the drive stayed.
  In Explorer `MusicStick (E:)` stayed in `This PC`,
    no error dialog appeared,
  and the player window stayed behind it.
  In run 2 one measured track's facts append landed between the Eject call
  and the answer:
  `appended records ... record_count=1 end_offset=1457` at 10:14:17.987441Z
  and `facts write ended ... refused=false` at 10:14:17.991864Z;
  the refusal was the same.

**Written by Claude.**
What this shows:
the refusal is not caused by reading the same files and closing every handle.
It needs the player,
or what the player leaves on the volume while it measures.
The summaries are in `keep/case1/results`;
the player logs and the event 225 outputs are in `keep/case1/logs`,
and the Explorer pictures are in `keep/case1/shots`.
