# A USB stick in a Windows guest, 2026-12-26

This is **written by Claude**.
Unapproved and non-final.
This round ran the Windows x64 file of version 0.2.0,
the artifact `asset-windows-x64` of release run `51922051945`
(commit `6affd809f2f0a975b24e436e196b23dc0b6ad302` on `main`,
sha256 `e71c042a715e884f844aa5253d945b62a02f96589c76b817173b2605f0921887`).
The run published nothing;
its `Desktop (windows-2025)` job had uploaded the artifact while the job was still running.
`music-player.exe --version` in the guest printed `music-player 0.2.0`.

## The machine and the guest

This is **written by Claude**.
One rented Google Cloud machine,
`mp-usbwin-1` (`mvm --backend gcloud create --image ubuntu --needs-vm kvm --vcpus 8 --memory 16 --delete-after 6h`),
placed as a `c3-standard-8` SPOT instance in `us-south1-a`.
Inside it a Windows Server 2025 Standard Evaluation desktop guest
(4 vCPUs,
6 GiB,
build 26100.ge_release.240331-1435) named `mp-usbwin-1` ran under libvirt/QEMU
with one `usb-audio` output (`audiodev none`) and one `usb-storage` stick (`stick.img`,
raw,
4 GiB,
serial `STICK001`).
The stick held 24 invented silent WAV files of 600 seconds each in `E:\Music`.
The host/QMP times below are UTC;
the player's log times are also UTC.
A detach in the guest is a QEMU USB device removal,
not a cable.

This is **written by Claude**.
The machine and its disk were destroyed at 09:34:52Z on 2026-12-26:
`mvm --backend gcloud destroy mp-usbwin-1` ended `mvm-mp-usbwin-1`.
Verified afterwards:
`mvm --backend gcloud list --prefix mp-usbwin-1` said no VM begins the prefix;
`mvm --backend gcloud leftovers` named no usbwin template;
`gcloud compute instances`,
`disks`,
`images`,
`snapshots`,
`addresses`,
`firewall-rules`,
`networks`,
`networks subnets` and `routers` lists,
filtered by `name~usbwin`,
were empty;
and `gcloud storage buckets list` showed no usbwin bucket.

## Case 1: ejected in Explorer while the songs are measured

This is **written by Claude**.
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

### Case 1 again, twice, with the System event log

This is **written by Claude**.
Two further runs of the same case were made on the same guest,
and after each refusal the System event log was read for source `Microsoft-Windows-Kernel-PnP`,
event 225.

- Run 2:
  Eject invoked 09:21:04.0520283 (script time) and answered with `invoked Eject after_ms=5` at 09:21:04.0659589;
  `UnmountRequested { mount_point: "E:\\", system_waits: true, ... }` at 09:21:04.062836Z;
  `let go of the drive; answering the system clear=true still_open=0 microseconds=490` at 09:21:04.063472Z;
  `RemovalCancelled { mount_point: "E:\\" }` at 09:21:04.108310Z;
  `the drive stays; going on` at 09:21:04.108516Z;
  script `result gone=False exists_now=True total_ms=14011` at 09:21:18.0814628.
  Event 225 at 09:21:04.1079173Z:
  `The application System with process id 4 stopped the removal or ejection for the device USB\VID_46F4&PID_0001\STICK001.`
  List of affected devices:
  `STORAGE\Volume\_??_USBSTOR#Disk&Ven_QEMU&Prod_QEMU_HARDDISK&Rev_2.5+#STICK001&0#{53f56307-b6bf-11d0-94f2-00a0c91efb8b}`.
- Run 3:
  Eject invoked 09:22:10.2188892 and answered with `invoked Eject after_ms=5` at 09:22:10.2328165;
  `UnmountRequested` at 09:22:10.229564Z;
  `let go of the drive; answering the system clear=true still_open=0 microseconds=538` at 09:22:10.230191Z;
  `RemovalCancelled` at 09:22:10.281509Z;
  `the drive stays; going on` at 09:22:10.281691Z;
  script `result gone=False exists_now=True total_ms=14043` at 09:22:24.2798230.
  Event 225 at 09:22:10.2811504Z:
  `The application System with process id 4 stopped the removal or ejection for the device USB\VID_46F4&PID_0001\STICK001.`
  List of affected devices:
  the same `STORAGE\Volume\_??_USBSTOR#Disk&Ven_QEMU&Prod_QEMU_HARDDISK&Rev_2.5+#STICK001&0#{53f56307-b6bf-11d0-94f2-00a0c91efb8b}`.

In both runs the event named the program `System` with process id 4,
not `music-player.exe`,
Explorer,
the indexer or the test's tools (the armed Eject script runs in PowerShell,
and its log shows only its own `invoking Eject` and poll).
The player had already answered `clear=true still_open=0` 45 ms (run 2) and 51 ms (run 3) before the cancellation event;
the drive letter stayed present.

## Case 2: pulled without ejecting while the songs are measured

This is **written by Claude**.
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
  the line under the track title reads `Folder not there` beside the struck-out folder icon,
  the deck is at `0:00` with the Play triangle and no other message.
  The last `ui_state` (09:03:09.828387Z) was `playing:false`,
  `position:0.0`,
  `current_index:null`.
- Result:
  the pull was noticed 38 ms after the host detach call;
  the list stayed and the window said `Folder not there`.

## Case 3: plugged in again at another drive letter

This is **written by Claude**.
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
  After the pull the window (`case3-after-pull.png`) still showed the list and `2 of 24` with `Folder not there`;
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

## Case 4: player started before the stick is plugged in, and after it

This is **written by Claude**.
The stick was detached,
and the player was started with `E:\Music` while the folder was absent.
- Before the plug:
  launch host time 09:23:11.708;
  first `ui_state` 09:23:12.302716 had `playing:false`,
  `position:0.0`,
  `current_index:null`;
  snapshot at 09:23:18.400.
  Window (`case4-before-plug.png`):
  `The folder “Music” is not there right now.` `It opens by itself when its drive is back.`
  The deck is at `0:00` with the Play button.
  A Windows toast at the bottom right reads `Music Player` / `Folder not there` /
  `The folder “Music” is not there right now. It opens by itself when its drive is back.`
- Plug and open:
  stick attached at 09:23:18.401;
  `letter=E seen=True ms=34` at 09:23:18.8876162;
  `folder walk started root=E:\Music` at 09:23:21.343059Z;
  `folder walk finished tracks=24 elapsed_ms=0` at 09:23:21.343504Z;
  `warming sweep started tracks=24 workers=4 generation=2` at 09:23:21.364600Z.
  Snapshot at 09:23:29.069,
  last `ui_state` 09:23:21.346946:
  `playing:false`,
  `position:0.0`,
  `current_index:null`,
  `folder:"#"`.
  Window (`case4-after-plug.png`):
  rows 01 to 04 with `10:00 —∞ dBTP`,
  deck `0:00` with Play;
  the `Folder not there` toast is still visible on screen.
  The folder opened by itself,
  paused,
  with the list.
- Started after the plug:
  the player was reset and started again with `E:\Music --start-playing` (launch host time 09:23:31.137);
  `folder walk started root=E:\Music` at 09:23:31.735566Z;
  `now playing emitted name=01.wav` at 09:23:31.783223Z;
  `ui_state` 09:23:32.971121 had `playing:true`,
  `position:1.2034920634920634`,
  `current_index:0`;
  snapshot at 09:23:38.236,
  last `ui_state` 09:23:35.071331 had `playing:true`,
  `position:3.3034920634920635`,
  `current_index:0`,
  `duration:600.0`.
  Window (`case4-started-after.png`):
  row 01 selected,
  `1 of 24`,
  `0:06` of `10:00`,
  Pause button;
  the `Folder not there` toast is still visible on screen.
- Result:
  started before the stick was plugged in,
  the player showed the missing-folder message
  and opened the list by itself,
  paused,
  when the stick appeared at `E:`;
  started after the stick was plugged in,
  it listed and played `01.wav`.

## Case 5: paused on a song, then ejected or pulled, plugged in and Play

This is **written by Claude**.
Both runs used folder `E:\Music` with 24 tracks,
started the player with `E:\Music --start-playing`,
let `01.wav` play past 3 s,
pressed Pause,
waited for the paused state,
and took a snapshot before the drive left.
- Before,
  both runs (`case5a-before.png`,
  `case5b-before.png`):
  window row 01 selected,
  `1 of 24`,
  `0:03` of `10:00`,
  Play button;
  `ui_state` 5a 09:27:40.404042Z and 5b 09:25:19.394095Z had `playing:false`,
  `position:3.9034920634920636`,
  `current_index:0`.
  The `Folder not there` toast from case 4 is still visible at the bottom right.
- Case 5a,
  eject while paused:
  `eject-armed.cmd` invoked Eject at 09:27:53.5684954,
  `invoked Eject after_ms=5`,
  `first gone wall_ms=431`,
  `result gone=True exists_now=False total_ms=433`.
  Log:
  `UnmountRequested` 09:27:53.579910,
  `let go of the drive; answering the system clear=true still_open=0 microseconds=500` at 09:27:53.580507,
  `Removed` 09:27:54.009890,
  `the opened folder is gone; the list and the music in memory stay` 09:27:54.010126.
  There was no `RemovalCancelled` in this run.
  The script's detach removed the device (`device_del` 09:27:54.152 to .162);
  `blockdev-del` and the orphan node delete answered `Node stick0 is in use`.
  `after_leave` snapshot (`case5a-after-leave.png`):
  rows 01 to 04,
  `1 of 24`,
  `Folder not there`,
  `01`,
  `0:03` of `10:00`,
  Play button;
  `ui_state` was unchanged since 09:27:40.404042Z.
- Case 5b,
  pull while paused:
  `device_del` 09:25:24.484 to .495;
  `blockdev-del` answered `Node stick0 is in use` and the orphan node delete succeeded;
  log `Removed` 09:25:24.502475,
  `the opened folder is gone; the list and the music in memory stay` 09:25:24.504063,
  and no `UnmountRequested`.
  `after_leave` snapshot (`case5b-after-leave.png`):
  rows 01 to 04,
  `1 of 24`,
  `Folder not there`,
  `01`,
  `0:03` of `10:00`,
  Play button;
  `ui_state` was unchanged since 09:25:19.394095Z.
- Plug in again,
  both runs:
  5a attached at 09:28:01.365 to .445;
  Windows saw `E:` in 28 ms at 09:28:01.8508483;
  `Mounted` 09:28:01.662706;
  `folder walk started root=E:\Music` 09:28:03.042309,
  `folder walk finished tracks=24 elapsed_ms=0` 09:28:03.042774.
  5b attached at 09:25:31.707 to .788;
  Windows saw `E:` in 29 ms at 09:25:32.1660678;
  `Mounted` 09:25:32.005854;
  `folder walk started root=E:\Music` 09:25:33.527708,
  `folder walk finished tracks=24 elapsed_ms=0` 09:25:33.527976.
  `after_replug` snapshots (`case5a-after-replug.png`,
  `case5b-after-replug.png`):
  `Folder not there` is gone from the deck,
  rows 01 to 04,
  `1 of 24`,
  `01`,
  `0:03` of `10:00`,
  Play button;
  `ui_state` was still the paused state from before the drive left.
- Play,
  both runs:
  5a pressed 09:28:11.413;
  `ui_state` seq 19 at 09:28:11.907008 had `playing:true`,
  `position:3.9034920634920636`,
  `current_index:0`;
  the next position update,
  seq 20 at 09:28:13.469357,
  was `4.003492063492064`.
  5b pressed 09:25:42.199;
  seq 19 at 09:25:42.685799 had `playing:true`,
  `position:3.9034920634920636`,
  `current_index:0`;
  seq 20 at 09:25:44.256206 was `4.003492063492064`.
  `after_play` snapshots (`case5a-after-play.png`,
  `case5b-after-play.png`):
  window `01`,
  `1 of 24`,
  `0:07` of `10:00`,
  Pause button;
  `ui_state` 5a 09:28:16.169495 and 5b 09:25:46.956176 had `playing:true`,
  `position:6.703492063492064`,
  `current_index:0`.
  The pictures,
  taken after the snapshot,
  show `0:09` and Pause.
- Result:
  paused at `0:03`,
  after eject or pull and plugging in again at `E:`,
the list and the paused place stayed in the window,
and Play resumed `01.wav` from the paused place (`3.903` s) instead of `0:00`.
This differs from case 3,
  where the drive came back at `D:` and the place was lost.

## Not shown

This is **written by Claude**.
- The cause of the place being lost in case 3 was not searched for.
- The toast in the case 4 and case 5 pictures was still visible after the folder was back;
  whether Windows withdrew it in the notification centre was not checked.
- Case 5a's `after_leave` and `after_replug` `ui_state` values were stale,
  because the player only emits that state on change;
  the window text and pictures are the evidence for those steps.
