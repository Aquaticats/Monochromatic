# windows-firewall pop-up

`wfwc-popup.exe`,
the one-question window the wfwc service starts when an outgoing connection of a program is refused.
It reads one question from standard input,
shows the window,
and writes one answer to standard output.
Visitors are not shown here;
they stay in the list that `wfwc` shows,
and `wfwc open <port>` lets them in.
Windows only.

![The pop-up in light mode](https://monochromatic-lfs.aquaticat.workers.dev/bae381da9a6bc5999ee498549719c288f615b23f6e9ba936aa1eb174be6cde4b/package/windows-firewall/pop-up-app/screenshot/pop-up-light.png)

![The pop-up in dark mode](https://monochromatic-lfs.aquaticat.workers.dev/372c64d7ed855592ce8fdb5b1bc22a92751f1681e044c48836f812e87986054d/package/windows-firewall/pop-up-app/screenshot/pop-up-dark.png)

## Use

The service writes one JSON line on standard input:

```json
{"name":"LenovoVantageService.exe","path":"C:\\Program Files (x86)\\Lenovo\\VantageService\\5.1.2610.78\\LenovoVantageService.exe","signer":"Lenovo","connection":{"protocol":"tcp","port":443,"address":"20.42.65.92"}}
```

- `name` and `path` are shown,
  cleaned of control characters,
  line breaks and direction marks.
  A path longer than four lines is shortened in its middle,
  keeping the drive,
  the first folders and the last folder with the file name.
- `signer` is `null` or absent for an unsigned program.
- `connection` is `{"protocol":"tcp"|"udp","port":U16,"address":"..."}`.
  Unknown fields,
  including a removed `waiting` count or an incoming visitor form,
  are refused.
- One question is shown at a time.
  Another program stopped meanwhile stays stopped and is asked about when it tries again,
  so nothing waits behind this window and there is no waiting count.

The answer is one JSON line on standard output:

```json
{"decision":"block","duration":"until-restart","scope":{"kind":"program"},"answered_by":"countdown"}
```

- `decision` is `allow` or `block`.
- `duration` is `30-seconds`,
  `5-minutes`,
  `15-minutes`,
  `30-minutes`,
  `1-hour`,
  `12-hours`,
  `until-restart` or `forever`.
- `scope` is `{"kind":"program"}`,
  `{"kind":"program-port","port":U16,"protocol":"tcp"|"udp"}` or `{"kind":"program-address","address":"..."}`.
- `answered_by` is `person`,
  `countdown` or `needs_permission`.

Exit code `0` means an answer line was written.
Exit code `1` means the window could not start,
including a window that never became visible;
no countdown answer is produced in that case.
Exit code `2` means the standard input line was not a valid question;
the reason is on standard error and no answer is written.

## Behaviour

- The window sits in the bottom-right corner of the main screen,
  above the taskbar and in the topmost band,
  at 100,
  150 and 200 percent scaling.
- It never becomes the active window and never takes the keyboard,
  including while a choice list is open.
- The sentence names the address and port,
  for example `was stopped from reaching 20.42.65.92, port 443.`
  or `was stopped from reaching 2001:db8::1, port 5353 (UDP).`
  UDP is named in the sentence and in the port choice because it changes the rule;
  TCP stays plain.
- The two choice buttons open lists in a separate never-active window,
  anchored to the button:
  the scope list for `this program`,
  `this program, only port 443`
  (or `this program, only UDP port 5353`) and `this program, only 20.42.65.92`,
  and the time list for `30 seconds`,
  `5 minutes`,
  `15 minutes`,
  `30 minutes`,
  `1 hour`,
  `12 hours`,
  `until the PC restarts` and `forever`.
- `Block` counts down from 30 seconds.
  Opening either list stops the countdown for good,
  and the button then reads only `Block`,
  not a frozen number.
  Closing the window answers Block as the countdown's end.
  At zero the window answers Block with the chosen time and scope.
- Allow and Block take a mouse or touchpad click only when the window has been on screen for one second
  and the pointer has rested on that button for 400 ms.
  Until then both buttons look quiet and dimmed,
  and a hovered button stays dim until a click would count.
  The painted look and the click verdict come from the same decision,
  so a hovered button never looks ready while its click is ignored.
  When the window opens under the pointer,
  that button starts dim and ignores clicks until the cursor position changes,
  even a little on the button itself;
  moving starts the 400 ms rest again,
  and a click counts once that rest and the one-second settle are done.
  A click whose release sends the same cursor position does not count as movement,
  and a program moving the pointer changes the position but not the HARDWARE origin.
  Moving away clears the rest,
  moving back starts it again,
  and moving quickly over both buttons leaves neither ready.
  A list that opens over an action button clears its rest;
  after the list closes with the pointer over that button,
  it stays dim and ignored until the pointer moves again.
  A person who never moves the pointer is not left with a dead window:
  the 30-second Block countdown still runs and answers Block at its end,
  because the promise forbids counting an unmoved click on a window that appeared under the hand.
- Touch and pen from a hardware device are direct contact:
  the pointer rest and arrival rules do not apply,
  but the window must have been on screen for one second,
  and for touch the finger must come down on the button after that second,
  not before.
  A pen tip counts the same way.
  A touchpad moves the pointer and stays under the mouse rule.
  Windows can turn touch into mouse messages;
  those messages are still treated as touch from their device kind and HARDWARE origin,
  not as injected.
  Touch and pen never leave a hover rest,
  so a button does not stay dimmed after a finger leaves;
  a touch or pen press clears any mouse rest on that button.
- Only input whose Windows input origin is `HARDWARE` counts.
  A click on `Allow` or `Block` from another source returns the same answer
  marked `needs_permission` instead of `person`.
  A non-hardware click on a choice button or a list row is ignored.
  The pointer must also have reached the button by movement Windows calls `HARDWARE`;
  a program that calls `SetCursorPos` onto `Allow` before a click elsewhere does not make the button ready.
- Touch and pen work on the choice buttons and on both list rows like a mouse click,
  and a list that does not fit scrolls when dragged by finger.
  An injected touch from `InjectTouchInput` is reported by Windows as `INJECTED`,
  so on `Allow` or `Block` it answers `needs_permission` and on the choices it is ignored.
- What stays possible:
  a program that draws over the window can put a look-alike control or an overlay over it and capture a real click;
  the click-source and pointer-arrival checks only see the window's own input and cannot tell that another program drew on top.
- The window follows Windows' light or dark app setting.
  The setting is read from the signed-in person's hive under `HKEY_USERS`,
  found through the session that owns the window process,
  with the current user's hive as fallback and light for a missing value.
  The setting is read at start-up and checked every countdown tick.
- The program is meant to be started by the system account in the signed-in person's session.
  In that start it shows in that session,
  follows that person's theme in both settings and while it changes,
  stays inactive,
  answers real clicks and exchanges the question and answer on standard input and output.

## Build and test

On Linux,
the logic tests run without Windows.
So do the tests that start the built program,
for a line that is no question and for a question it cannot show there:

```sh
# Monochromatic/
pants --no-pantsd export-codegen //package/windows-firewall/pop-up-app:test
pants --no-pantsd export-codegen //package/windows-firewall/pop-up-app:format.rust
```

On Windows,
or with the MinGW GNU target:

```powershell
# Monochromatic/package/windows-firewall/pop-up-app/
cargo build --release --target x86_64-pc-windows-gnu
cargo clippy --all-targets --target x86_64-pc-windows-gnu -- --deny warnings
```

`build.rs` compiles the Slint markups `ui/pop-up.slint` and `ui/empty-window.slint` only for Windows targets.

The speed test in `tests/how_fast_the_popup_shows_its_question.rs`
times a Windows `wfwc-popup` showing its question in turns against an empty Slint window of the same size and renderer built from this package,
counts their processor cycles as Windows reports them,
and holds the pop-up to a bound set from five measurements on GitHub's Windows runner.

## Measurements

On Windows Server 2025 Standard Evaluation in a four-vCPU virtual machine:

- Start to visible:
  84.3 to 94.4 ms over five runs of the earlier ordinary-user measurement,
  and 68.7 to 545.4 ms over twenty launches at 100 percent scaling in the later reliability run;
  all twenty showed within one second.
- Reliability at 200 percent scaling,
  launched as the system account in the signed-in user's session:
  all 80 launches showed the window,
  79 within one second;
  the one exception was the first launch immediately after a reboot at 1390 ms,
  while the first launch after later reboots took 807 ms and 70 ms,
  and the other launches settled at 69 to 288 ms.
- Working set after showing:
  about 19.4 MB,
  private memory about 4.9 MB.

## Limits

- Real touch hardware was not shown in the throwaway Windows Server 2025 virtual machine:
  `virtio-multitouch` attached but its Windows driver failed to start with `CM_PROB_FAILED_START`,
  and a USB Wacom tablet appeared as a HID digitizer but the host pointer events did not produce a contact.
  Windows `InjectTouchInput` was tested instead:
  it is reported as `INJECTED` and needs permission on `Allow` or `Block`.
  A real finger tap is not verified.
- The service starts the window,
  rechecks the program file and applies the answer;
  the window itself writes only the answer line.
- The choice list window is created when a list is first opened.
- On a short screen the time list is capped to the work area and scrolls with the mouse wheel or a drag.
- A program that draws over the window remains possible as described under Behaviour.
