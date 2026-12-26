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

## Case 2: asking again, partly measured

**Written by Claude.**
The run hit its wall-clock limit before this case had three runs of each delay.
What was measured:

- The first ejection with the player measuring is not always refused.
  In the later runs of the same case,
  first attempts succeeded in 5 of 15 runs
  (`case2-retry1-1`,
  `case2-retry5-1`,
  `case2-retry15-1`,
  `case2b-retry1-1` and `case2b-retry15-1`:
  the drive was gone in 229 to 443 ms).
  Every refused run logged `RemovalCancelled`
  and event 225 naming `System`,
  process 4,
  45 to 170 ms after the player answered `clear=true still_open=0`.
- A second ask 1 s after a refusal worked once (`case2b-retry1-2`):
  `UnmountRequested` at 10:32:29.650519Z,
  two measured levels were appended and synced from 10:32:29.655937Z to
  10:32:29.660017Z (the player waited for that write),
  `let go ... clear=true still_open=0` at 10:32:29.678482Z,
  `Removed` at 10:32:29.867127Z,
  and the drive was gone in 406 ms.
  So neither a write nor a pending append in itself proves the refusal:
  the same player wrote through the second ejection and it worked.
- A second ask 5 s after a refusal was refused twice
  (`case2b-retry5-1`:
  `RemovalCancelled` at 10:31:40.924554Z;
  `case2b-retry5-2`:
  `RemovalCancelled` at 10:32:58.311845Z).
- No 15 s retry completed:
  the time ended while
  `case2b-retry15-2` was waiting for its second ask.
  No second-try condition was run three times.
- In Explorer a refused ejection left `MusicStick (E:)` listed in `This PC`
  and showed no error dialog.
  A successful one removed the icon and Windows showed
  `Safe To Remove Hardware`.

## Case 3: the stick whose folder cannot be written, unfinished

**Written by Claude.**
One attempt was made with `icacls` denying write and delete to
`E:\Music` and its children before the player started.
The player never logged `warming sweep started` in the 30 s the eject script
waited (`case3-deny-1`:
`trigger seen=False matches=0`,
`error=trigger not seen`),
so that run does not test whether a measuring player without writes ejects.
The cause of the missing sweep in that state was not examined,
and no control or repetition was run.
The summary is in `keep/case3-deny-1.log`.

## Case 4: which write, and how long after it, not measured

**Written by Claude.**
Not measured.
The measurements above already show that a facts append and its sync
can land 12 ms before an answer that is followed by a successful removal
(`case2b-retry1-2`),
so the proposed reading that pending data alone is the cause did not hold
for that run.

## Cause as far as it is proven, and a candidate in the code

**Written by Claude.**
Proven:

- Reading all 24 files four at a time,
  whole and with every handle closed,
  does not stop Windows ejecting the stick:
  three of three controls ejected.
- With the player measuring,
  the player answers the system with
  `clear=true still_open=0` in microseconds to milliseconds,
  and Windows can still cancel 45 to 170 ms later,
  naming `System`,
  process 4,
  in event 225.
  This is not an open file the player's own count knows about.
- The same player in the same nominal measuring state is sometimes accepted
  on the first ask and sometimes refused,
  and a second ask 1 s later can be accepted while measuring and writing continue.
  The blocker is therefore transient and in what the system holds at the
  moment the removal is checked,
  not in the player's steady state.

Leading explanation from the code,
not yet proven by a direct handle probe:
`measure_one` in `package/music-player/desktop-app/src/measure/one_track.rs`
calls `shared.sweeps.drive.stamp(path)` at line 59.
`stamp` reaches `peakcache::fingerprint_with_stamp`,
which calls `std::fs::metadata(path)` at `peakcache.rs:167`,
an open and close of a file handle that is not wrapped by
`OpenOnTheDrive` and so is not counted by `wait_until_none_is_open`.
Before that call,
`Turn::wait_to_read` returns `true`
while the drive is leaving (`reading_turns.rs:280`),
intending the read itself to be refused;
but the fingerprint metadata call happens before any refused read.
A sweep worker that had already claimed a track can therefore call
`metadata` on a song after `let_go_of_the_drive` set the gate and
even after the answer thread saw `open_now() == 0`.
The window is small and race-dependent,
which matches the mix of accepted
and refused first asks.
The second candidate,
also not probed,
is the asynchronous `watcher.unwatch()`
in `controller_drive_leaving.rs:247`,
which sends a request to the watcher's registration thread without waiting
for the handle to close (`package/debounced-folder-watch/core-rust/src/watch.rs:251`).

The smallest change that would close the first candidate is one guard before
the fingerprint in `measure_one`:
return early (give the track back) when
`SweepGate::shared().is_drive_leaving()` is true,
so no metadata open starts once the drive is leaving.
Whether that alone lets the first ejection work was not built or tried in
this run,
because the task asked for no mend.

## Round 2: temporary switch built, the arm trial not completed

**Written by Claude.**
The next round rented one Google Cloud machine,
`mp-eject-arms-1` (c3-highcpu-8 SPOT in asia-south2-a),
and ran the same Windows Server 2025 guest and stick.
A temporary Windows x64 program was built on that machine for
`x86_64-pc-windows-gnullvm` with llvm-mingw release 20261215,
because Ubuntu 24.04's MinGW-w64 build dies with `0xC0000005` at start
(as `doc/troubleshooting/windows-exe-cross-built-with-ubuntu-mingw-crashes-at-start.md` records).
It read one switch from `MP_EJECT_ARMS`:
A unchanged;
B guarded the fingerprint stamp with `OpenOnTheDrive::unless_the_drive_leaves()`;
C waited for the folder watcher's registration thread to handle its unwatch
(the Windows notify crate waits on the acknowledgement in `unwatch` itself);
D skipped `flush_before_switch` between the eject question and the answer.
The switch and its edits were never committed and were reverted;
the temporary program is not part of this repository.

What was measured before the wall-clock limit ended the round:

- Positive controls before and after the interleaved run would have started:
  the plain four-reader PowerShell script without the player ejected both times
  (gone in 996 ms and 684 ms);
  a file held open by PowerShell (`FileShare.Read`,
  no delete sharing)
  was refused both times (`while_held gone=False ms=2003` and `ms=2034`),
  and event 225 named `powershell.exe` with the hold-open script's command line
  and also `System`,
  process 4.
- One smoke first ejection with arm A (as main is) while measuring was refused.

Not measured:

- The ten-first-ejection interleaved arms A B C D A B C D ...;
  no arm count exists,
  so no arm is shown to help or to be ruled out.
- No combination of arms,
  no real mend,
  no red/green test and no mend-side
  ten-ejection run.
- `package/music-player/desktop-app/README.md` was left unchanged because
  no new behavior holds afterwards.

The summaries and pictures of this round are in scratch `keep/round2`.
`mp-eject-arms-1` and its transfer bucket `mp-eject-arms-1-ts` were destroyed:
`mvm list --prefix mp-eject-arms-1` said no VM begins the prefix,
`gcloud compute instances` and `disks` filtered by `eject-arms` were empty,
and no bucket with that name was listed.

## Round 3: ten first ejections per arm, and the unfinished mend

**Written by Claude.**
The arm trial ran on a rented `mp-eject-arms-2`
(c3-highcpu-8 SPOT in asia-south2-a),
with the same Windows Server 2025 guest and stick.
The temporary switch program was built from `keep/round2/switch.patch`
for `x86_64-pc-windows-gnullvm` with llvm-mingw release 20261215;
its sha256 is `25d125c69cb54d0013ecb810b722d3ccdd9259b3c365109bfd5e83fc46625aa4`.
It is in scratch `keep/round3/player.exe`;
every row of the trial is in `keep/round3/results.tsv`,
written as each trial ended.
The machine,
the three transfer buckets
(`mp-eject-arms-2-ts`,
`-ts2`,
`-ts3`)
and the buckets' objects were destroyed at 12:27Z;
`mvm list --prefix mp-eject-arms-2` said no VM begins the prefix,
event/instance/disk/image filters by `eject-arms` were empty
and no `mp-eject-arms-2` bucket was listed.

Arms,
ten first ejections each,
in rounds A B C D:

- A,
  as main is:
  6 ejected,
  4 refused.
- B,
  stamp takes the open-on-drive guard and is refused while the drive leaves:
  10 ejected,
  0 refused.
- C,
  answer waits for the folder watcher's unwatch:
  0 ejected,
  10 refused.
- D,
  no write between the question and the answer:
  6 ejected,
  4 refused.

The positive control before the rounds ejected in 324 ms.
The control after the rounds was refused once (event 225 `System` process 4)
and a repeat ejected in 407 ms;
both rows are in `results.tsv`.
Every refusal logged `let go ... clear=true still_open=0`
(answer after 1.6 to 41.5 ms) and event 225 named `System`,
process 4.
Every ejection reported `gone` between 36 and 385 ms,
with `none` for event 225.

**Written by Claude judgement:**
B was the only arm with no refusal in ten
(10 of 10 against A 6 of 10 and D 6 of 10;
one-sided Fisher exact 0.043 against A,
0.021 against A and D pooled),
and against C ten of ten against zero of ten.
That is weaker than ten against three,
but B matches the code reading (a metadata stamp that is neither counted
nor refused),
so the mend below was started as the next question.
C's ten refusals of ten say that waiting for the watcher unwatch
did not help;
why closing that handle went with every refusal was not examined.
D,
skipping the write,
left the refusal rate where A was.
So the figures rule out the watcher wait and the between-question write
as the single thing that lets the first ejection succeed,
and leave the uncounted metadata stamp as the candidate.

### The mend, not yet tested red and green nor tried in the guest

**Written by Claude.**
The worktree holds a proposed mend in the place that counts what is open:
`OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp` in
`package/music-player/desktop-app/src/files_on_the_drive.rs`
counts a stamp as open without counting it as a file,
and `measure/one_track.rs` holds that guard across
`shared.sweeps.drive.stamp(path)` and gives the track back when refused.
`measure/drive_in_memory_tests.rs` has the test
`a_stamp_on_the_drive_is_counted_so_an_eject_waits_and_no_stamp_starts_after_it_leaves`.
The red run,
the green run and the ten-with-mend against ten-without run
were not finished before the hour ended:
the Linux test build was still compiling its dependencies when the machine was destroyed.
Next command:
rent a machine,
rebuild the same gnullvm target from the worktree,
run that test without and with the two source changes,
then build the Windows program with the mend and run ten first ejections
with it beside ten without,
in turns,
in the guest.
