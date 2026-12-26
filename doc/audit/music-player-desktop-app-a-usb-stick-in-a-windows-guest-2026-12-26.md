# A USB stick in a Windows guest, 2026-12-26

**Written by Claude.**
Unapproved and non-final.
This round ran the Windows x64 file of version 0.2.0,
the artifact `asset-windows-x64` of release run `51922051945`
(commit `6affd809f2f0a975b24e436e196b23dc0b6ad302` on `main`,
sha256 `e71c042a715e884f844aa5253d945b62a02f96589c76b817173b2605f0921887`).
The run published nothing;
its `Desktop (windows-2025)` job had uploaded the artifact while the job was still running.
`music-player.exe --version` in the guest printed `music-player 0.2.0`.

## The machine and the guest

**Written by Claude.**
One rented Google Cloud machine,
`mp-usbwin-1` (`mvm --backend gcloud create --image ubuntu --needs-vm kvm --vcpus 8 --memory 16 --delete-after 6h`),
placed as a `c3-standard-8` SPOT instance in `us-south1-a`.
Inside it a Windows Server 2025 Standard Evaluation desktop guest
(4 vCPUs,
6 GiB,
build 26100.ge_release.240331-1435) named `mp-usbwin-1` ran under libvirt/QEMU
with one `usb-audio` output (`audiodev none`)
and one `usb-storage` stick (`stick.img`,
raw,
4 GiB,
serial `STICK001`).
The stick held 24 invented silent WAV files of 600 seconds each in `E:\Music`.
The host/QMP times below are UTC;
the player's log times are also UTC.
A detach in the guest is a QEMU USB device removal,
not a cable.

## Case 1: ejected in Explorer while the songs are measured

**Written by Claude.**
The Explorer Eject verb was armed before the player started and invoked when
`warming sweep started` appeared in the log.
- Eject script (`09:02`):
  `armed letter=E` at 09:02:22.4312872,
  `trigger seen=True` at 09:02:23.3179014,
  `invoking Eject` at 09:02:24.1771107,
  `invoked Eject after_ms=6` at 09:02:24.1908835,
  `result gone=False exists_now=True total_ms=14014` at 09:02:38.2076417.
- Player log:
  `let go of the drive; answering the system clear=true still_open=0 microseconds=877` at 09:02:24.194881Z;
  `telling tag="driveUnmountNotice" notice=RemovalCancelled { mount_point: "E:\\" }` at 09:02:24.252113Z;
  `the drive stays; going on` at 09:02:24.252321Z.
  The warming sweep went on and finished at 09:02:39.124074Z.
- Window (`case1-after-eject.png`,
  kept in scratch):
  the title bar reads `Music Player`;
  rows 01 to 04 are shown,
  with `10:00 —∞ dBTP` on measured rows,
  the deck is at `0:00` with the Play triangle and no message.
  The last `ui_state` was from 09:02:23.273916Z:
  `playing:false`,
  `position:0.0`,
  `current_index:null`.
- Result:
  the Eject did not succeed.
  The drive letter `E:` stayed present for the whole 14 s
  poll after the player had answered the system with `still_open=0` in 877 µs.
  Windows cancelled the removal 58 ms after that answer.

## Case 2: pulled without ejecting while the songs are measured

**Written by Claude.**
The stick was detached by QMP during the warming sweep.
- `warming sweep started tracks=24 workers=4 generation=2 listed=false` at 09:03:09.948457Z;
  the first sweep finished at 09:03:09.998649Z.
- QMP detach call host time 09:03:10.277Z.
- Player log:
  `telling tag="driveUnmountNotice" notice=Removed { mount_point: "E:\\" }` at 09:03:10.314538Z;
  `the drive is leaving; letting go of it root=E:\Music` at 09:03:10.314788Z.
- Window (`case2-after-pull.png`,
  kept in scratch):
  rows 01 to 05 are shown,
  the line under the track title reads `Folder not there`
  beside the struck-out folder icon,
  the deck is at `0:00` with the Play triangle and no other message.
  The last `ui_state` (09:03:09.828387Z) was `playing:false`,
  `position:0.0`,
  `current_index:null`.
- Result:
  the pull was noticed 38 ms after the host detach call;
  the list stayed and the window said `Folder not there`.

## Case 3: plugged in again at another drive letter

**Written by Claude.**
The player was playing track 02 on `E:\Music`;
the stick was pulled;
a second small USB disk (`block.img`,
serial `BLOCK001`) was attached at `E:`;
then the stick was plugged in again and Windows mounted it at `D:`.
- Before the pull:
  `ui_state` 09:04:01.811182Z had `playing:true`,
  `current_index:1`,
  `position:5.103492063492063`,
  `duration:600.0`;
  window (`case3-before-pull.png`) showed `02`,
  `2 of 24`,
  `0:06` of `10:00`.
- Pull:
  `notice=Removed { mount_point: "E:\\" }` at 09:04:07.244261Z;
  `the drive is leaving; letting go of it root=E:\Music` at 09:04:07.244627Z.
  After the pull the window (`case3-after-pull.png`) still showed the list and
  `2 of 24` with `Folder not there`;
  `ui_state` 09:04:10.453146Z had `playing:true`,
  `current_index:1`,
  `position:11.703492063492064`.
- Replug:
  `letter=D seen=True ms=28` at 09:04:35.7438737;
  volumes `D: MusicStick`,
  `E: Blocker`;
  player log `the music folder is back under another path before=E:\Music now=D:\Music`
  and `folder walk started root=D:\Music`.
- After replug:
  `ui_state` 09:04:37.333022Z had `playing:false`,
  `current_index:1`,
  `position:0.0`,
  `duration:600.0`;
  window (`case3-after-replug.png`) showed the list and `02`,
  `2 of 24`,
  `0:00` of `10:00`,
  with the Play triangle.
- After pressing Play:
  `ui_state` 09:04:52.828463Z had `playing:true`,
  `current_index:1`,
  `position:4.0`;
  window (`case3-after-play.png`) showed `02`,
  `2 of 24`,
  `0:07` of `10:00` with the Pause button.
- Result:
  the list was there under the other path and track 02 was still selected;
  the place in the song was lost:
  it opened at `0:00` and Play went on from the start,
  not from the place it had before the stick left.

## Not shown

**Written by Claude.**
- Case 4 (player started before the stick is plugged in,
  and after it)
  was not valid in this round:
  after case 3 the stick mounted at `D:` while the player was started with
  `E:\Music`,
  and the window said `The folder "Music" is not there right now.`
  for both starts.
  Case 4 with the path the stick really has remains to be run.
- Case 5 (paused on a song:
  eject,
  pull,
  plug in again,
  Play) was not run.
- Case 1 was run once;
  the eject outcome was not repeated with the event log.
- The cause of the place being lost in case 3 was not searched for.
