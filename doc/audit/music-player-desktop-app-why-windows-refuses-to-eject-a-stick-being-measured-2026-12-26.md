# Why Windows refuses to eject a USB stick while the player measures its songs, 2026-12-26

This is **written by Claude**.
Unapproved and non-final.
The cause and counts are first;
the history of the rounds,
with every earlier guess and control,
is below.

## The cause and the counts

This is **written by Claude**.
The measuring sweep looks at a song's size and time with `std::fs::metadata` before decoding it.
That metadata handle was neither counted as open nor refused while the drive was leaving,
and a sweep worker could reach it after the eject question had set the gate,
so the handle could still be open after the player answered `clear=true still_open=0`.
Windows then cancelled the removal 45 to 170 ms later,
naming `System` process 4 in Microsoft-Windows-Kernel-PnP event 225.
Counting that metadata look as open and refusing it once the drive is leaving lets the first ejection work:
the arm with the stamp guard ejected 10 of 10 while the unchanged arm ejected 6 of 10 in round 3,
and the final guest trial with the mend ejected 10 of 10 against 4 of 10 without.

Counts,
ten first ejections each in turns,
each starting from a fresh reset:

- Round 3,
  temporary switch:
  A unchanged 6 ejected and 4 refused;
  B stamp guard 10 ejected and 0 refused;
  C wait for the folder watcher unwatch 0 ejected and 10 refused;
  D skip the write between the question and the answer 6 ejected and 4 refused.
  Positive control without the player before the rounds:
  ejected in 324 ms.
  Control after the rounds:
  refused once,
  then a repeat ejected in 407 ms.
- Round 4,
  final mend against the same build without it:
  without the mend 4 ejected and 6 refused;
  with the mend 10 ejected and 0 refused.
  Control without the player before:
  ejected in 343 ms;
  after:
  ejected in 526 ms.

What was ruled out:

- Reading the same 24 files four at a time and closing every handle does not block Windows:
  three of three controls without the player ejected in case 1,
  the read controls of rounds 2 and 4 ejected,
  and round 3's read control ejected on a repeat after one refusal.
- Waiting for the folder watcher's `unwatch` does not help:
  arm C with that wait ejected 0 of 10 and was refused 10 of 10.
- Skipping the write between the eject question and the answer does not help:
  arm D ejected 6 of 10,
  the same count as unchanged arm A;
  and a second ejection succeeded when the player appended and synced two levels 12 ms before answering (`case2b-retry1-2`).
- Data the file system has not written yet,
  or the cache manager holding a file just closed,
  is not shown as the cause:
  the successful second ejection above waited for an append and its sync.
- An open file that the player counts is not what stopped the removal:
  every refusal recorded in cases 1 and 2 and in round 3 logged `clear=true still_open=0`,
  yet event 225 named `System` process 4.

## Other looks at the music's drive

This is **written by Claude**.
The search was over the threads that measure and every other call that reaches the drive while measuring (metadata,
`exists`,
`canonicalize`,
`read_dir`).
Found and dealt with:

- `peakcache::fingerprint_with_stamp`,
  `peakcache::file_stamp` and `peakcache::listed_from_path` all call `std::fs::metadata`.
  All three now go through `peakcache::metadata_while_the_drive_stays`,
  which holds `OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp` across the call and returns nothing when the drive is leaving.
  This covers `measure/one_track.rs`'s real drive stamp,
  `measure/page_peek.rs`'s `file_stamp` in `report_known_facts`,
  `measure.rs`'s `fingerprint` in `report_unreadable`,
  `peak_swap.rs`'s `file_stamp` and post-measure `fingerprint`,
  `folder_question_walk.rs`'s `drive_now`,
  and the cache actor's `listed_from_path` calls.
- `read_ahead::fresh_for` called `std::fs::metadata` on the drive-answer thread and from `decode::open`'s `read_ahead::join` on measuring threads.
  Both branches now call `peakcache::metadata_while_the_drive_stays`.
- `truepeak_core::inputs::probe_inputs_from_file` calls `std::fs::read` on the drive;
  the selected-track measurement thread reached it through `truepeak::measure_selected`.
  The desktop crate now calls `truepeak::probe_inputs_from_a_drive_file`,
  which opens through `Counted::<File>::open` and reads through the counted reader,
  so the read counts as a file and is refused while the drive is leaving.
- `folder_listing.rs`'s `std::fs::read_dir` and its entry and symlink `metadata` calls sit inside the caller's `OpenOnTheDrive::unless_held_still` guard for the whole folder question
  (`folders_read_ahead_askers.rs` and `folders_read_ahead_how.rs`'s `ask_once_it_may`);
  its direct calls in `restore_folder_read.rs` and `restore_folder_walk.rs` happen only after a walk was closed,
  not in a measuring thread.
- `music_folder_library_service/desktop_cache_folder.rs` uses `std::fs::metadata`,
  `read_dir`,
  `Path::exists` and file opens on the hidden folder on the drive.
  It runs on the library worker;
  the controller's eject path queues its measurement flush before the answer's barrier and waits for `say_when_written`,
  so those worker looks end before the answer.
- `drive_of_the_folder.rs` (`read_to_string`,
  `canonicalize`) and `looking_for_the_saved_drive.rs` (`metadata`,
  `canonicalize`,
  `read_dir`,
  `OpenOptions`) run on the opening and looking threads,
  not the measuring threads.
  No `exists`,
  `canonicalize` or `read_dir` call was found in the measuring threads themselves other than `folder_listing.rs` above.

The red and green test was run on the rented machine `mp-eject-arms-3` in `package/music-player/desktop-app`.
Without the mend (sources reverted to the commit before the stamp guard while keeping the test):
`test measure::drive_in_memory_tests::a_stamp_on_the_drive_is_counted_so_an_eject_waits_and_no_stamp_starts_after_it_leaves ... FAILED`
`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1771 filtered out; finished in 0.10s`
With the mend (commit `8f06c7ce984`):
`test measure::drive_in_memory_tests::a_stamp_on_the_drive_is_counted_so_an_eject_waits_and_no_stamp_starts_after_it_leaves ... ok`
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1771 filtered out; finished in 0.20s`
The logs are in scratch `keep/red-test.log` and `keep/green-test.log`.

## Round 4: the final mend in the Windows guest

This is **written by Claude**.
On the rented machine `mp-eject-arms-3` (a `c3-standard-8` SPOT instance in `us-south1-a`,
destroyed after this round),
a Windows Server 2025 Standard Evaluation guest with the same 24 invented silent WAV files on `E:\Music`,
two Windows x64 programs were built with llvm-mingw release `20261215` for `x86_64-pc-windows-gnullvm`:
- with the mend (commit `8f06c7ce984`),
  sha256 `bea7771aae35de07efedac7a591f0ed6e9333f73e05068c72bc99b6206791a9d`;
- without the mend (the stamp guard reverted),
  sha256 `3c0c02f940b26cf3333ae77391c32c621b70a359718473e12ca2e163ab97aa5a`.
Each trial reset the player's folder in AppData and the stick's hidden folder,
opened Explorer at `This PC`,
started the chosen program on `"E:\Music"`,
and fired the first Explorer Eject when `warming sweep started` first appeared in its log.
Ten first ejections were asked for each program in turns (rounds alternate the order).

Counts:
- Without the mend:
  4 ejected and 6 refused;
  refusals logged `RemovalCancelled` and event 225 `System` process 4,
  with `still_open=0` and answers from 11.679 to 112.63 ms.
- With the mend:
  10 ejected and 0 refused;
  answers from 1.656 to 34.144 ms,
  gone in 88 to 191 ms,
  `still_open=0`,
  and no event 225.
- Control without the player before the ten:
  gone in 343 ms;
  after:
  gone in 526 ms;
  no event 225 at either.
No with-mend run was refused,
  so there was no such case whose open thing had to be named.
Every row is in scratch `keep/round4/results.tsv`;
the guest summaries,
  logs and pictures are under `keep/round4`.

## History

## The machine, the guest, the stick and the player

This is **written by Claude**.
One rented Google Cloud machine,
`mp-why-eject-1`
(`mvm --backend gcloud create --image ubuntu --needs-vm kvm --vcpus 8 --memory 16 --delete-after 6h mp-why-eject-1`),
placed as a `c3-standard-8` SPOT instance in `us-south1-a`.
Inside it a Windows Server 2025 Standard Evaluation desktop guest
(4 vCPUs,
6 GiB,
build 26100.ge_release.240331-1435),
with one `usb-audio` output (`audiodev none`) and one `usb-storage` stick (`stick.img`,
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

This is **written by Claude**.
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
  In Explorer the `MusicStick (E:)` icon disappeared and a `Safe To Remove Hardware` notification appeared.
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

This is **written by Claude**.
What this shows:
the refusal is not caused by reading the same files and closing every handle.
It needs the player,
or what the player leaves on the volume while it measures.
The summaries are in `keep/case1/results`;
the player logs and the event 225 outputs are in `keep/case1/logs`,
and the Explorer pictures are in `keep/case1/shots`.

## Case 2: asking again, partly measured

This is **written by Claude**.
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
  the time ended while `case2b-retry15-2` was waiting for its second ask.
  No second-try condition was run three times.
- In Explorer a refused ejection left `MusicStick (E:)` listed in `This PC`
  and showed no error dialog.
  A successful one removed the icon and Windows showed `Safe To Remove Hardware`.

## Case 3: the stick whose folder cannot be written, unfinished

This is **written by Claude**.
One attempt was made with `icacls` denying write and delete to `E:\Music` and its children before the player started.
The player never logged `warming sweep started` in the 30 s the eject script waited (`case3-deny-1`:
`trigger seen=False matches=0`,
`error=trigger not seen`),
so that run does not test whether a measuring player without writes ejects.
The cause of the missing sweep in that state was not examined,
and no control or repetition was run.
The summary is in `keep/case3-deny-1.log`.

## Case 4: which write, and how long after it, not measured

This is **written by Claude**.
Not measured.
The measurements above already show that a facts append and its sync
can land 12 ms before an answer that is followed by a successful removal
(`case2b-retry1-2`),
so the proposed reading that pending data alone is the cause did not hold
for that run.

## Cause as far as it is proven, and a candidate in the code

This is **written by Claude**.
Proven:

- Reading all 24 files four at a time,
  whole and with every handle closed,
  does not stop Windows ejecting the stick:
  three of three controls ejected.
- With the player measuring,
  the player answers the system with `clear=true still_open=0` in microseconds to milliseconds,
  and Windows can still cancel 45 to 170 ms later,
  naming `System`,
  process 4,
  in event 225.
  This is not an open file the player's own count knows about.
- The same player in the same nominal measuring state is sometimes accepted on the first ask and sometimes refused,
  and a second ask 1 s later can be accepted while measuring and writing continue.
  The blocker is therefore transient and in what the system holds at the moment the removal is checked,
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
`metadata` on a song after `let_go_of_the_drive` set the gate and even after the answer thread saw `open_now() == 0`.
The window is small and race-dependent,
which matches the mix of accepted
and refused first asks.
The second candidate,
also not probed,
is the asynchronous `watcher.unwatch()` in `controller_drive_leaving.rs:247`,
which sends a request to the watcher's registration thread without waiting
for the handle to close (`package/debounced-folder-watch/core-rust/src/watch.rs:251`).

The smallest change that would close the first candidate is one guard before the fingerprint in `measure_one`:
return early (give the track back) when `SweepGate::shared().is_drive_leaving()` is true,
so no metadata open starts once the drive is leaving.
Whether that alone lets the first ejection work was not built or tried in this run,
because the task asked for no mend.

## Round 2: temporary switch built, the arm trial not completed

This is **written by Claude**.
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
  no delete sharing) was refused both times (`while_held gone=False ms=2003` and `ms=2034`),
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
  no red/green test and no mend-side ten-ejection run.
- `package/music-player/desktop-app/README.md` was left unchanged because no new behavior holds afterwards.

The summaries and pictures of this round are in scratch `keep/round2`.
`mp-eject-arms-1` and its transfer bucket `mp-eject-arms-1-ts` were destroyed:
`mvm list --prefix mp-eject-arms-1` said no VM begins the prefix,
`gcloud compute instances` and `disks` filtered by `eject-arms` were empty,
and no bucket with that name was listed.

## Round 3: ten first ejections per arm, and the unfinished mend

This is **written by Claude**.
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
`-ts3`) and the buckets' objects were destroyed at 12:27Z;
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
The control after the rounds was refused once (event 225 `System` process 4) and a repeat ejected in 407 ms;
both rows are in `results.tsv`.
Every refusal logged `let go ... clear=true still_open=0`
(answer after 1.6 to 41.5 ms) and event 225 named `System`,
process 4.
Every ejection reported `gone` between 36 and 385 ms,
with `none` for event 225.

Written by Claude judgement:
B was the only arm with no refusal in ten
(10 of 10 against A 6 of 10 and D 6 of 10;
one-sided Fisher exact 0.043 against A,
0.021 against A and D pooled),
and against C ten of ten against zero of ten.
That is weaker than ten against three,
but B matches the code reading (a metadata stamp that is neither counted
nor refused),
so the mend below was started as the next question.
C's ten refusals of ten say that waiting for the watcher unwatch did not help;
why closing that handle went with every refusal was not examined.
D,
skipping the write,
left the refusal rate where A was.
So the figures rule out the watcher wait and the between-question write
as the single thing that lets the first ejection succeed,
and leave the uncounted metadata stamp as the candidate.

### The mend, not yet tested red and green nor tried in the guest

This is **written by Claude**.
The worktree holds a proposed mend in the place that counts what is open:
`OpenOnTheDrive::unless_the_drive_leaves_for_a_stamp` in `package/music-player/desktop-app/src/files_on_the_drive.rs`
counts a stamp as open without counting it as a file,
and `measure/one_track.rs` holds that guard across
`shared.sweeps.drive.stamp(path)` and gives the track back when refused.
`measure/drive_in_memory_tests.rs` has the test
`a_stamp_on_the_drive_is_counted_so_an_eject_waits_and_no_stamp_starts_after_it_leaves`.
The red run,
the green run and the ten-with-mend against ten-without run were not finished before the hour ended:
the Linux test build was still compiling its dependencies when the machine was destroyed.
Next command:
rent a machine,
rebuild the same gnullvm target from the worktree,
run that test without and with the two source changes,
then build the Windows program with the mend and run ten first ejections with it beside ten without,
in turns,
in the guest.

## Follow-up: the other opens and looks, and two tests

This is **written by Claude**.
The owner's follow-up recorded that the guest proof stands:
10 of 10 with the mend against 4 of 10 without,
red and green.
No guest was run in this follow-up.

One gap the stamp mend opened:
`peakcache_service/actor_writes.rs::put_batch` called `listed_from_path` for each track,
and with the mend `None` also means a refused look,
which dropped the measured decision and the gain.
`put_batch` now holds one open count for the whole batch
through `OpenOnTheDrive::unless_the_drive_is_leaving_for_whole_work`;
when the drive is leaving it returns before touching any gain or listing with a debug line.
A quit still saves its levels,
so the new guard refuses only a leaving drive,
not a closed quit gate.
The two looks and opens inside the batch go through the counted path
(`listed_from_path_while_the_drive_is_counted`,
and `FileReadAt::open` itself) while that one count is held.

Other refusals read as gone or uncounted music-file opens found and mended:

- `peakcache_handle_listing_and_lookup.rs::refresh_listings`:
  a refused look told the actor every watched file vanished and dropped its gain.
  It now skips the whole refresh while the drive is leaving and holds one count through the whole listing pass,
  using the counted look inside.
- `controller_measures.rs::report_unplayable_once`:
  a refused fingerprint was recorded as a new unplayable version.
  It now holds one count for the whole report and skips while the drive is leaving,
  using `fingerprint_while_the_drive_is_counted` inside.
- `measure.rs::report_unreadable`:
  stops before fingerprinting while the drive is leaving,
  so a refusal is not sent as an unreadable version.
- `unplayable_notification_logic.rs::prepare`:
  a refused fingerprint with no version is skipped instead of announced and remembered.
- `folder_listing.rs::read_folder_listing_telling`:
  holds `OpenOnTheDrive::unless_held_still(dir)` for the whole listing;
  a refused folder answers unanswered,
  not empty or gone.
- `disk_view.rs::RealDisk::kind` and `entries`:
  count their looks and answer `Unanswered` or an unanswered folder
  when the drive is leaving,
  so a changed-folder walk drops no track.
- `folder_presence.rs::is_gone`:
  holds a listing count and answers not gone while the drive is leaving.
- `controller_opened_songs_asking.rs::opened_song_presence`:
  holds one count and answers `NoAnswer` while the drive is leaving.
- `ui_file_details.rs` and `ui_menu_size.rs`:
  use `music_player::peakcache::metadata_while_the_drive_stays`,
  which is now public for the window binary.
- `peakcache_service/actor.rs::opaque_ref` and `peakcache_service/actor_listing.rs::run_unlock_fallback`:
  hold a count across their `FileReadAt::open` and content-id read,
  and do nothing while the drive is leaving.
- `truepeak.rs` had two spaces before `streaming scan` in a doc comment;
  now one.

Still found without a mend,
with their reasons:

- `truepeak_core::cache_content::FileReadAt::open` itself stays uncounted by design;
  the desktop app's three music-file callers now hold a count around it.
- `truepeak_core::inputs::probe_inputs_from_file` still reads with `fs::read` uncounted;
  the desktop app no longer calls it (it uses `truepeak::probe_inputs_from_a_drive_file`),
  and other platforms were not changed.
- `peakcache_service/actor_pages.rs` calls `listed_from_path` in one lookup;
  a refusal only skips that row in that one answer,
  stores nothing and drops no gain.
- `peak_swap.rs` and `folder_question_walk.rs::drive_now` read fingerprints and stamps through the counted helper;
  a refusal leaves that result without a version or stamp,
  which costs only a repeat measurement or a repeated check,
  no stored gain.
- `controller_flow.rs::answer_unplayable_choice` remembers a refused fingerprint as `None` for a file the person chose;
  no gain is lost.
- `looking_for_the_saved_drive.rs`,
  `waiting_for_a_folder.rs`,
  `named_paths.rs`,
  `music_folder_cache.rs`,
  `music_folder_library_service/desktop_cache_folder.rs`,
  `folder_presence.rs`'s device look,
  `folder_write_failure_facts.rs`,
  `drive_of_the_folder.rs` and the app-folder and notification-history files keep raw metadata or file opens.
  They are folder,
  hidden-cache or app-config looks or run on opening/looking threads,
  not music-file opens of the measuring threads.
  `desktop_cache_folder.rs` reads and writes the hidden folder on the stick;
  the controller's eject path waits for its worker's write barrier before answering.

Red and green test on the rented machine `mp-eject-fix-1`
(`mvm --backend gcloud run-commit`,
8 vCPUs):
without the mend (`actor_writes.rs` from merge commit `ab07e96d12a`,
tests kept):
`FAIL a_write_while_the_drive_is_leaving_keeps_the_gain_and_stores_nothing`
(`a write while the drive is leaving kept the fresh listing`),
`FAIL a_called_off_eject_goes_on_storing_its_measured_levels`
(`the called-off eject kept the fresh listing`),
`Summary: 2 tests run: 0 passed, 2 failed`.
With the mend (commit `c91214186cb`):
`PASS a_write_while_the_drive_is_leaving_keeps_the_gain_and_stores_nothing`,
`PASS a_called_off_eject_goes_on_storing_its_measured_levels`,
`Summary: 2 tests run: 2 passed`.
The full log of that red and green run is scratch `keep/redgreen.log`;
`keep/fullcheck-one-failed.log` holds the suite run after them.

Checks on that machine (commit `21005fae96b`,
desktop package):
`cargo fmt --check` printed no diff (`FMT_OK`);
`cargo clippy --release --all-targets -- -D warnings` finished (`CLIPPY_OK`);
the full `cargo nextest run --locked --no-fail-fast` ran 2537 tests:
2536 passed,
27 skipped,
and one failed,
`measure::tests::whole_unit::a_quit_leaves_the_levels_and_the_locks_that_were_still_to_be_written`,
because the new batch guard refused writes at a quit.
After the guard was split to refuse only a leaving drive (`21005fae96b`),
the three named tests,
including `a_quit_leaves_the_levels_and_the_locks_that_were_still_to_be_written`,
passed (`Summary: 3 tests run: 3 passed`),
with `cargo fmt --check` and Clippy also green;
that last run's log is scratch `keep/finalcheck.log`.
The full 2537-test suite was not rerun after that last guard split.

Commits in this follow-up:
`d769b4ef894` the gains and counted looks,
`517ce1138ed` rustfmt,
`57b3697ae36` public metadata look for the window binary,
`c91214186cb` the two tests,
`516df4828bd` and `f1686c6f32d` the reading-ahead map,
`ef2e8d1aecc` and `645028ec60f` explicit returns Clippy asked for,
`dd0abeaaf5a` quit fixtures listed without the closed gate,
`21005fae96b` quit guard split.

Scratch `keep/` holds the red and green log,
the full suite log with its one failure,
and the final check log.
The machine `mp-eject-fix-1`,
its template disk
(`mvm --backend gcloud remove-template mp-eject-fix-1`) and its temporary `cargo-shadow` state were removed;
`mvm --backend gcloud list --prefix mp-eject-fix-1` said no VM begins the prefix,
and `gcloud compute disks list` and `instances list` filtered by `eject-fix` were empty.
