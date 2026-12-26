# The desktop player's notifications in a Windows guest

## What was tried

The player at commit `5dd849bcfbb` (branch `test/music-player-desktop-app-notifications-clicked-in-a-windows-guest`),
built as a debug `x86_64-pc-windows-gnu` executable in a guest made by `mvm` from `windows-desktop`:
Windows Server 2025 Standard Evaluation with Desktop Experience,
version 10.0.26100.1742,
whose desktop shell has the style of Windows 11.
The guest had no sound card,
so VB-CABLE was installed only inside it.
All music,
folders and settings were invented.
No switch that exists only for tests was used.

Written by Claude.
The owner has said nothing about it.
Decisions followed:
D148 (who caused a message decides where it appears),
D152 (the Settings Permissions page) and D180 (a virtual machine for what needs hands).

Times are UTC from the player's log,
whose file was `C:\mp-logs\<case>.log`.
Screenshots were taken from outside the guest at 1024 by 768.

## First notification and the Permissions page

- Fresh profile:
  `the notification permission was read now=NothingToAsk` at 03:01:13.232271.
  The Permissions page opened at 03:00:26.478022 and the row said **Not known yet**.
- After Windows knew the player:
  `the notification permission changed now=Allowed` at 03:02:40.863675.
  The row said **Allowed**.
- Turning Music Player's notifications off in Windows Settings:
  `the notification permission changed now=Refused` at 03:04:26.075641.
  The row said **Not allowed**.
- Turning them back on:
  `the notification permission changed now=Allowed` at 03:05:03.779920.
  The row said **Allowed** again.
- First posted notification (an unplayable invented file):
  `unplayable-file notification posted id=1` at 03:01:48.088218.
  It was listed under Music Player in the notification center.

![The first notification in the notification center](https://monochromatic-lfs.aquaticat.workers.dev/558dfa7ea69da09242882ddb5be36df47ba886f09c4efa8fdcf13fd3792c206c/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/first-notification-center.png)

![Permissions says Not known yet](https://monochromatic-lfs.aquaticat.workers.dev/924bb60fff35d4a144ad802b310aee6abe1ddf9a1dc1d728f647985a6beacfba/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/permissions-not-known-yet.png)
![Permissions says Allowed](https://monochromatic-lfs.aquaticat.workers.dev/7ad86e3a18e3153edef78ff9b316d525de97ae896cddbcc8dc1c2be77b8959b1/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/permissions-allowed.png)
![Permissions says Not allowed](https://monochromatic-lfs.aquaticat.workers.dev/bcdad75211f3d39f3a08f088d37cd2322444b309bea12258c456951f8d2e5b0c/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/permissions-not-allowed.png)

## Learn more

The folder write notification was made by placing a file where the folder's peak-cache folder belongs.
It showed the title "The app can't add files to this folder."
and a **Learn more** button.
The player was in three window states.

- Front:
  button pressed at 03:15:13.798461,
  `folder write Learn more opened the help page`,
  `help page opener ended status=exit code: 0` at 03:15:14.195024.
- Covered by a maximized console window:
  pressed at 03:18:48.891209,
  `folder write Learn more opened the help page`,
  opener ended `status=exit code: 0` at 03:18:48.963422.
- Minimized:
  pressed at 03:25:04.848713,
  `folder write Learn more opened the help page`,
  opener ended `status=exit code: 0` at 03:25:04.912662.

In all three cases the guest's Edge opened the release-pinned GitHub address.
GitHub showed "File not found" for that address on branch `music-player-v0.1.21` in this tag.
Nothing else was posted anywhere.
The address was not changed.

![Learn more pressed while the window is covered](https://monochromatic-lfs.aquaticat.workers.dev/8f8f970e7f4446e26740c3c648f7556a7ff2e470aef1e3ee0b1907ff9aa3bc89/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/learn-more-covered.png)
![Learn more pressed while the window is minimized opened Edge](https://monochromatic-lfs.aquaticat.workers.dev/b7157441f11df812a16aec8e68c3bc247707d1cb4f667bfd6622a61885e5c81f/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/learn-more-minimized-browser.png)

## A click on the notification body

- Front,
  visible and uncovered:
  clicked at 03:30:15.108515,
  `a notification was clicked`.
  The notification left the center and the window stayed visible.
- Covered by a maximized console window:
  clicked at 03:32:07.282829,
  `a notification was clicked`.
  The window stayed behind the covering window;
  the taskbar button showed the red attention highlight.
- Minimized:
  clicked at 03:35:02.876324,
  `a notification was clicked`.
  The window was restored to normal size and visible;
  the taskbar button showed the attention highlight.

![After a body click while covered, the taskbar button asks for attention](https://monochromatic-lfs.aquaticat.workers.dev/b396362c440ed669646262b08fb34cf4f9f360f5c6e1bb0ac389bf5b5c98f37d/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/body-click-covered-after.png)
![After a body click while minimized, the window is restored](https://monochromatic-lfs.aquaticat.workers.dev/72620d415752736660e3f13e9792180950957fcf34efdf164e0f301729a25f59/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/body-click-minimized-after.png)

## Progress notification

Measuring `Long Measure` (120 invented 45-second WAV files) showed one toast:
"Analyzing true peak",
a progress bar,
"108 of 120",
"90%".
The log showed it moving:
`percent=97 text=117 of 120` at 03:36:37.717428,
`percent=98 text=118 of 120` at 03:36:38.224582,
`percent=100 text=120 of 120` at 03:36:38.331104,
`analysis indicator closes: the sweep finished total=120` at 03:36:38.331128.
The toast was gone from the center afterwards.

![The progress toast while measuring](https://monochromatic-lfs.aquaticat.workers.dev/1cb7cecde916695b87e777afef762e60a263e2a85abb784e6f4aeb85eac23a8e/doc/audit/music-player-desktop-notifications-clicked-in-a-windows-guest-2026-12-25/measuring-progress-card.png)

The expanded toast showed no **Pause** or **Resume** button on this Windows,
so Pause could not be pressed in any window state.
The source builds one with `progress_xml` and a `Buttons` action,
but Windows did not draw it here.

## Unlock

No notification with an **Unlock** button appeared on Windows.
The Windows keystore adapter reads the wrapped secret through DPAPI and returns only
`Opened`,
`Lost` or `Unreachable`:
`package/music-player/desktop-app/src/peakcache_keystore/windows_dpapi.rs`.
The shared notice decision shows the waiting notice only after `Answer::NeedsYou`,
which that adapter never returns on Windows.
The notice therefore could not be pressed in any window state.

## What is not finished

- Dismissing a notification with its close cross or **Clear all** was not exercised.
  Body clicks and Learn more removed the visited notification.
- Turning notifications off in Windows while a notification was standing was not observed.
- Quitting the player while a notification was standing was not observed with its log and picture.
- Pause and Resume,
  and the progress toast's own dismissal,
  were not pressed because no button appeared.

## Still to be seen on a real computer

Windows 11 rather than Server 2025,
a release build rather than this debug GNU build,
and a physical computer's own taskbar and notification center.

## A later round: body clicks through a protocol scheme (2026-12-26)

The COM activator of commits `145d256d4a5` and `e3cd16cb125` was reverted (**Written by Claude**):
Windows did not call it while the player ran.
Every toast body now carries `activationType="protocol"` and the constant launch address `monochromatic-music-player:bring-to-front`.
Microsoft says of `ActivationType`:
"Specifies what activation type will be used when the user clicks the body of this Toast."
and of `Protocol`:
"Launch a different app using protocol activation."
Its Registering an Application to a URI Scheme page says "add a new key,
along with the appropriate subkeys and values,
to HKEY_CLASSES_ROOT"
and "the URL Protocol string value indicates that this key declares a custom pluggable protocol handler.
Without this key,
the handler application will not launch.
The value should be an empty string."
It warns that URI handlers "can receive data from untrusted sources" and must validate it.

The scheme is under `HKCU\Software\Classes\monochromatic-music-player` with `URL Protocol` and `shell\open\command` quoting the player alone,
without `%1`,
written at runtime and by the installer.
Extra words after the scheme open no songs.
In release guest `mp-notif-win-r4`,
the registry held both values;
a direct scheme start and a body click in the notification center both logged `files=0` and `the running player was asked to come forward`.
Covered and minimized clicks,
close cross and Clear all,
notifications switched off while one stands,
a click after quit,
the progress Pause button,
and the final Windows runner checks were unfinished when the hour ended.

## Round 5: scheme handed over by the app (2026-12-26)

**Written by Claude**:
`AppIdentity` now carries an optional `windows_toast_body_scheme`.
The notification crate names no app:
it builds `<scheme>:bring-to-front` from the field and writes the scheme under `HKCU\Software\Classes`.
The player keeps `WINDOWS_TOAST_BODY_SCHEME` in `identity.rs`,
passes it in `AppIdentity`,
and `identity_tests` holds `music-player.iss` to that constant.

In guest `mp-notif-win-r5` a click on a toast body started `music-player.exe` with `arguments=0` (logged by a WMI process watcher,
no text logged).
Both argument-reading helpers and their tests were deleted;
a click is a plain later start.

Pause button on the real analysis progress toast:
hidden in the collapsed card,
shown after the card small arrow expands it.
Both XML orders were tried with the probe and the real toast;
both showed Pause after expanding,
and Pause switched the button to Resume,
and Resume back to Pause.
So the order was not the reason and `<actions>` was put back after `<audio silent="true"/>`.

Guest cases looked at:
- click after the player quit:
  started the player empty,
  plays nothing (`quit-after.png`,
  `arguments=0`).
- Clear all:
  notification center showed `No new notifications` (`clear-all.png`).
- closing with the cross:
  banner disappeared (`cross2-before.png`,
  `cross2-after.png`);
  the center still showed the toast afterwards,
  so this was not proven as a dismissal (`cross2-center.png`).
- notifications switched off while the progress toast stood:
  Windows settings showed Music Player Off (`win-notifs-off.png`),
  the center was empty afterwards (`center-after-off.png`),
  the player logged `the notification permission changed now=Refused`,
  and its Permissions page showed `Not allowed` (`app-permissions-after-off.png`).
- covered and minimized body clicks:
  the running player logged `a later start asked the window to come forward raised=false` and `the running window could not be brought forward; asked for taskbar attention`.
  Minimized was restored above the cover window in the picture (`min-after.png`);
  covered stayed behind the cover window (`cov4-after.png`).
  This foreground refusal is unfinished.

Windows workflow run 51903603057:
desktop Clippy and build passed;
its summary named notification Clippy,
notification tests and desktop tests as failures,
whose logs were not read before the hour ended.
Linux whole check was not run;
the session runs the whole check after this run ends.

## Round 6 and 7: the scheme goes, one covered try, one quit clear (2026-12-26)

**Written by Claude**,
after the owner read the round-5 measurements:
the scheme brought a covered window no further than the in-process click did (both `raised=false` and taskbar attention;
a minimized window returns in both) and only added a start after quit.
So the scheme,
its toast activationType,
its registry entries at run time and in `music-player.iss` with the core-exec checks,
the `AppIdentity` field and their tests were removed;
the click is told in process through `body_clicks` again (commits `ef83099f087`,
`9283736fcf2`).
The earlier click pictures stay in this folder.

On Windows the player now calls `windows::clear_history(id)` while quitting.
In guest `mp-notif-win-r6` one quit with standing Music Player notifications logged `standing notifications were taken back at quit elapsed_ms=5`;
before it the center showed the Music Player group,
after it only other apps (`quit-center.png`,
`quit-center2.png`).

The Pause button stays behind the notification card small arrow;
one sentence in the library README says so.

Attempt (a) for a covered window,
SetForegroundWindow on the thread that heard the click,
was built and clicked once in guest `mp-notif-win-r6`:
the log named `a notification was clicked` and `a notification body click tried SetForegroundWindow on its own thread raised=false`,
and the window stayed covered (`tryA2-after.png`).
That is less than five of five,
so attempt (a) was taken out again;
a Windows body click while another window covers the player leaves the player behind and asks the taskbar button for attention.

Windows checks:
run 51910163810 on commit `11143e865d1` was green (notification and desktop Clippy,
build,
both suites).

Final checks:
Windows run 51915599481 on commit `1005454fc76` passed notification and desktop Clippy,
build and notification tests;
its desktop suite had one failure,
`controller_opened_songs::tests::opening_ten_thousand_songs_is_within_the_stated_bar` (722 ms against 500 ms),
in a file this branch does not touch.
Run 51910163810 was fully green earlier.
Temporary workflow removed in the last commit.
Guest `mp-notif-win-r6` destroyed.
