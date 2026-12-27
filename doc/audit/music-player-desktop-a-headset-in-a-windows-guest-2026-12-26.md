# A headset pulled and plugged in in a Windows guest, 2026-12-26

This is **written by Claude**.
Unapproved and non-final.
Tried with the built `r4-player.exe`
(sha256 `bb01b527a808873ec1752d76caed14d073f8bc09a4b14d7f132d751d26644945`).
The player and the guest scripts are in the scratch folder,
not in this repository.

## The machine and how the guest was detached

This is **written by Claude**.
A Windows Server 2025 Standard Evaluation desktop guest
(Windows Server 2025 Standard Evaluation,
build 26100.ge_release.240331-1435) named `mp-headset-win-1`,
4 vCPUs and 6 GiB,
run in a rented Google Cloud machine
(`mvm --backend gcloud create --needs-vm kvm --vcpus 8 --memory 16`,
spot `c3-highcpu-8` in `asia-south2-a`),
using the plain `windows-desktop` mvm template,
with `audiodev none` so nothing was heard outside the guest.
Its music is invented silent WAV files in `C:\Music`.
Two QEMU USB sound cards were attached through QMP:
`usbaudio0` is the headset,
`usbaudio1` is the other output.
Before every detach the player's log line `the sound output opens on this device device="..."` was compared with the
endpoint left after a short detach of `usbaudio1`;
only the headset's own endpoint was ever detached.
Times are the guest's UTC log times unless called host time.

A detach in a guest is not a cable:
QMP `device_del` removes the whole USB audio card from the virtual USB bus,
and Windows removes its endpoint and picks a new default.
It cannot show Bluetooth headphones,
a real 3.5 mm jack's jack-presence detection,
or an HDMI screen that plays.

## The four cases, each three times

This is **written by Claude**.

- Case 1,
  headset pulled while playing,
  another output present (three runs):
  the player paused every time at the position it had reached (runs at 9.903 s,
  10.203 s and 8.403 s);
  it stayed paused through the next check (same position,
  `playing` false);
  the output opened again on the other output in 1.034 s,
  1.040 s and 1.012 s
  (`the sound output opens on this device` with the other endpoint),
  and the window showed the play button,
  the stopped position and no message.
  Play went on from the same place on the other output
  (9.903 s,
  10.203 s,
  8.403 s at the press,
  then advancing).
- Case 2,
  headset pulled while playing,
  no other output (three runs):
  the player paused every time (9.903 s,
  7.203 s,
  8.703 s),
  stayed paused,
  and never opened an output (`no default output device` retries only);
  the window showed the play button,
  the same position and no message.
  Pressing Play while there was no output left `playing` true but the position did not move and no output opened.
- Case 3,
  headset pulled while paused,
  another output present (three runs):
  it stayed paused every time (positions 5.133 s,
  5.103 s,
  4.503 s unchanged),
  the output opened on the other output after 1.055 s,
  1.082 s and 1.054 s,
  the window showed the play button,
  the same position and no message.
  Play went on from the same place on the other output.
- Case 4,
  headset plugged in again after each of the three (three runs each):
  - after case 1 and after case 3,
    Windows left the other output as the default;
    the new headset endpoint appeared (`OnDeviceStateChanged state=1`) but the
    player kept its output on the other output,
    stayed paused,
    and Play went on at the paused place on the other output.
  - after case 2,
    the headset was the only output and became the default again;
    the player opened the new headset endpoint 8.168 s,
    0.441 s and 0.308 s after the host's `device_add`,
    stayed paused,
    and Play went on at the paused place
    (9.903 s,
    7.203 s,
    8.703 s) on the new headset endpoint.
  - In every run the window showed the play button and no message until Play.

Screenshots were looked at for one run of each case (kept in scratch `keep/shots`,
not in this repository):
case 1 `pull-other-1-after-pull.png` shows paused at 0:09 with the play triangle;
case 2 `pull-none-1-after-pull.png` shows paused at 0:09,
no sound output line;
case 3 `pull-paused-1-after-pull.png` shows paused at 0:05;
case 4 `pull-other-1-after-replug.png` shows paused at 0:18.
All four show no message.

## Another output chosen in Windows while playing

This is **written by Claude**.
Three runs (default set from the headset endpoint to the other endpoint while playing):
the player did not pause (`playing` true throughout),
no message appeared,
and the new default opened on the other endpoint.
The time without sound,
from `the sound output was lost` to `the sound output is open`,
was 1.445 s,
1.463 s and 1.481 s.
This is not shorter than the 1.1 s measured on the round-3 binary;
the immediate first try added in round 4 was not seen to shorten it.

## What came first on a pull

This is **written by Claude**.
Across all nine pulls a probe (`NotifProbe`,
an `IMMNotificationClient` logging each callback with the active render endpoint list and default read at
that moment,
plus a 20 ms poll) and the player log agree:

- Windows delivered `OnDeviceStateChanged(state=4, NOTPRESENT)` first,
  2.12 s to 2.28 s after the host's QMP `device_del` call;
  inside that callback the active list already lacked the headset endpoint and
  the default had already moved to the other output (or was empty in case 2).
- `OnDefaultDeviceChanged` for the three roles followed 1.7 ms to 4.2 ms later.
- The player logged `what became of the sound output note=1 pulled=true`
  and `paused: the sound output was pulled out` about 4 ms after the first callback.
- The stream's own `cpal stream error` (`Failed to get current padding`)
  followed a further 7 ms to 18 ms after the pause,
  or did not appear before the pause was already logged.

No run showed the player going on loud on the other output.
Microsoft's pages for
[OnDefaultDeviceChanged](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immnotificationclient-ondefaultdevicechanged)
and
[OnDeviceStateChanged](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immnotificationclient-ondevicestatechanged)
say nothing about the order of the two callbacks,
and [Device Events](https://learn.microsoft.com/en-us/windows/win32/coreaudio/device-events) states no order either.

### The smallest safe rule for an unpromised order

This is **written by Claude**.
Round 4 added an immediate first try after a default change:
`ready_new_default` in `output_cpal.rs`,
`take_default_ready` in the output trait and the backend,
`Recovery::starting_ready` in `sound-output-recovery`
and the matching keeper test.
Here the time without sound after a default change while playing was 1.445 s,
1.463 s and 1.481 s,
not shorter than the 1.1 s measured on the round-3 binary before it,
so it saves nothing.
It is also the one path on which a pulled headset could go on loud over the speakers
if Windows reported the new default before the old endpoint left the active list.
It was removed in round 6,
with its tests.

What holds now is the warning in `take_pulled_out`
and one re-check after the settling time:
after a loss the keeper waits `SETTLE_AFTER_LOSS` (1 s),
and just before it opens another output it asks once more whether the old endpoint is still listed
(`old_output_gone_check` on the output,
taken before the lost output is dropped and asked in `OutputKeeper::tend_output` before the attempt starts).
When the old endpoint is gone the player pauses and plays no sound on another output;
when the person changed the default and the old endpoint stays listed,
the new default opens and the music goes on.
The usual order,
old endpoint gone first,
still pauses at once.
`controller_lost_output_pull_order_tests.rs` tests both orders in one settling time
and a default the person changed.

## Destroyed

This is **written by Claude**.
The rented Google Cloud machine `mp-headset-win-1` and its Windows guest were destroyed at the end of the run;
the temporary transfer bucket used to carry the disk image was removed before the guest started.
