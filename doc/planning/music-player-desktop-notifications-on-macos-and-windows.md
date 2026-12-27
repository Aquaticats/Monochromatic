# Notifications on macOS and Windows, and the Permissions page for macOS, Windows and plain Linux

## Proposal at 2026-12-24T18:30:00-05:00

This document answers three questions for `package/music-player/desktop-app`:

- how the player can post real notifications on macOS and Windows as D107,
  D122,
  D123,
  D131,
  D147 and D148 require;
- what a person can deny there and on plain Linux for D152's "Permissions" page;
- what macOS does with folders on external and network drives,
  and when only Full Disk Access works.

No product code is part of this work.
The decision,
the checks and the open questions are recorded here so the build can start from one place.

## Scope and branch state

The branch is `docs/music-player-desktop-how-to-post-notifications-on-macos-and-windows`.
Its base,
`83c4a227cbb`,
precedes D151,
D152 and D153,
which are on `main` in `e55d5e60d4b` and `6f5b70a70b9`.
The product code is the same at the base and on `main`:
only `package/music-player/design/decisions.md` differs.
D151,
D152 and D153 are quoted here from `main`.

The D152 part covers macOS,
Windows and a plain Linux installation.
A Flatpak or other sandboxed Linux package is out of scope by owner instruction.
D153 and the separate run `music-player-desktop-what-changes-inside-a-flatpak` cover what a person can deny inside a Linux sandbox.

## Notification behavior the player must reproduce

The requirements come from the recorded decisions:

- D107:
  true-peak analysis is a system notification titled `Analyzing true peak`.
  It carries the count,
  a determinate progress bar,
  no sound,
  low priority,
  a Pause action and removal when analysis ends.
- D122:
  a file that cannot be played is reported by a system notification with default expiry and no buttons.
  One notification covers one engine report,
  and one unchanged file is remembered until it changes or recovers.
- D123:
  an analysis failure is a separate low-importance notification with no sound,
  and a later report replaces an earlier unread one.
- D131:
  a failed playback-driven move is walked past and reported,
  while a tap or explicit play stays on the row.
- D147:
  a folder the player cannot write to produces one persistent-by-situation notification with one **Learn more** action.
  Silent for a lasting state,
  normal weight for the three change messages,
  and no in-app substitute when posting fails.
- D148:
  a self-caused state that lasts is a persistent notification the app withdraws;
  a one-time event is left for the person to clear;
  the person's own waiting message stays in the window.
- D151:
  a permission is asked for once,
  a refusal takes away only what it is needed for,
  and the app holds no permission it does not need.
  For notifications the one ask is at first measuring under D107;
  the player's own music-folder use asks only on a press.

The Linux implementation in `package/music-player/desktop-app/src/analysis_notification.rs`,
`unplayable_notification.rs` and their wire modules already follows these rules.
Off Linux those handles exist and do nothing,
which D122 records for macOS and Windows.

## What the player does with directories today

The code that reads folders is small in number but has one important property:
every failure becomes silence.
The sites are:

- `src/folder_listing.rs:165`:
  `read_folder_listing` calls `std::fs::read_dir`.
  A failure logs `cannot read dir` and returns `None` (line 168),
  so the caller sees the same thing as an empty listing.
  `entry.file_type()` errors are skipped at line 190,
  and metadata errors lose the size and times at lines 204 and 206.
  Every directory entry is pushed as a subfolder at line 190,
  including hidden system folders such as `.Trashes`.
- `src/scan_stream.rs:234`:
  the live folder walk calls `read_folder_listing` and skips the whole subtree when it is `None`.
  There is no separate "unanswered" or "denied" state in this commit.
- `src/restore_walk.rs:113`:
  restore checks `root.is_dir()`.
  `Path::is_dir` turns every metadata error into `false`,
  so a denied root looks like a file rather than a folder.
  `src/restore_folder_walk.rs:68` turns a denied listing into an empty `FolderListing`.
- `src/default_library.rs:63`:
  the first-run Music-folder choice uses `path.is_dir`,
  so a denied folder is skipped as "not a folder".
- `src/disk_view.rs:490`:
  the refresh view calls `std::fs::read_dir` and returns an empty vector on failure.
  Its `kind` lookup at lines 430 to 455 maps every `Err` other than `NotFound` to `EntryKind::Missing`,
  so a permission error reads as a removed path.
- `src/playback.rs:165`:
  `is_audio_file` treats an extensionless or dot-leading name as not audio,
  so hidden files are skipped,
  but hidden subfolders are not skipped by the folder walk.
- `src/watch.rs:577`:
  the recursive watcher registers the root with `notify`.
  Registration failure logs `watch failed` (line 583) and leaves no watcher;
  lost events request a full rescan.
- `src/folder_chooser.rs` and `src/ui_wire/folder_dialog.rs`:
  the chooser reports `Chosen`,
  `Cancelled`,
  `NoChooser` or `Failed`.
  `rfd` provides the native dialog,
  and on Linux `folder_chooser.rs` runs `zenity` itself.

The requested names `folder_question` and "facts folder" do not exist in `package/music-player` on this branch or on `main`.
A `git log --all -S'folder_question'` and `-S'facts_folder'` over the package return nothing,
and no source file name matches either term.
The real reading sites are the ones listed here.

D152 says a denied subfolder reads as "nothing is there" and a denied opened folder reads as "a drive that gives no answer".
In this code both cases are the same `None` or empty result:
no drive-answer state exists yet.
This is a gap between the recorded behavior and the code at this base,
and the Permissions page must not promise a distinction the app does not record.

The code also writes outside the app's own configuration in only a few places:
`src/peakcache.rs` under `identity::config_dir()`,
`src/session.rs:430` for the session file,
`src/peakcache_keystore/windows_dpapi.rs:111` and `src/peakcache_keystore/macos_keychain.rs` for the peak-cache secret.
No network client exists in the package.
`src/identity.rs` fixes `MACOS_BUNDLE_IDENTIFIER` to `dev.monochromatic.musicplayer`,
mirrored in `macos/Info.plist`.
`macos/entitlements.plist` is empty,
and the app is not sandboxed.

## Notification approaches considered

The candidates are ordered by how completely they can meet the recorded behavior with the least unowned risk.
Lock-file facts come from `package/music-player/desktop-app/Cargo.lock` at this base.

### Direct platform APIs from crates already in the lock file (Recommended)

On macOS,
depend directly on `objc2-user-notifications` 0.2.2 with `objc2` 0.5.3 and `objc2-foundation` 0.2.2.
Those package versions are already in the lock file through other dependencies,
so this adds no package-version entry.
`UNUserNotificationCenter` supplies authorization,
`UNNotificationSettings`,
categories and actions,
delivery and removal,
and the delegate receives clicks and action choices ([requestAuthorization](https://developer.apple.com/documentation/usernotifications/unusernotificationcenter/requestauthorization(options:completionhandler:)),
[UNNotificationSettings](https://developer.apple.com/documentation/usernotifications/unnotificationsettings),
[removeDeliveredNotifications](https://developer.apple.com/documentation/usernotifications/unusernotificationcenter/removedeliverednotifications(withidentifiers:)),
[delegate didReceive](https://developer.apple.com/documentation/usernotifications/unusernotificationcenterdelegate/usernotificationcenter(_:didreceive:withcompletionhandler:))).
It needs an Objective-C delegate class,
main-run-loop delivery and a foreground presentation decision in `willPresent`.
The public `UNNotificationContent` has no progress-bar property ([UNNotificationContent](https://developer.apple.com/documentation/usernotifications/unnotificationcontent)),
which is the platform limit in "What macOS cannot show:
a determinate progress bar".

On Windows,
use the existing direct `windows` 0.101.0 dependency and add the WinRT and Win32 features already available in it.
The lock file already contains that package,
so feature flags add no package entry.
The app must supply four things Windows requires of a desktop toast sender:
an AppUserModelID with a Start-menu shortcut or package identity,
a COM notification activator when buttons and clicks must reach the app,
the toast XML including `AdaptiveProgressBar`,
and the update and history-removal calls.

- Pros:
  every behavior in D107,
  D122,
  D147 and D148 can be built with documented APIs and no shell process.
  No new third-party notification crate is added,
  and the licensing and maintenance surface stay ours.
  The same process can handle Pause,
  **Learn more** and click activation through its existing single-instance handoff.
- Cons:
  this is the largest owned implementation.
  macOS needs a delegate object and careful lifetime and threading work,
  and has no determinate progress bar.
  Windows needs AUMID registration,
  COM class registration and an installer or first-run shortcut,
  plus activation routing when the app is already running.
- Lock-file effect:
  no new package versions.
  `windows` and the `objc2` family are already present.

### mac-usernotifications with direct Windows or win32_notif

`mac-usernotifications` 0.3.1 (MIT OR Apache-2.0,
commit `fc75a619201ef28da21ee596502edd0077a227e3`) wraps the modern UserNotifications API.
It requires a bundle identifier,
provides authorization,
settings,
actions,
replies,
replacement and removal,
and delivers delegate responses on the main run loop.
It has no progress-bar support.
Its lock cost is the 0.3 line of `objc2-user-notifications` plus matching `objc2`,
`objc2-foundation` and `block2` entries,
which are new package-version entries beside the 0.2.2 and 0.5 versions already present.

`win32_notif` 0.16.0 (Apache-2.0,
commit `2594c7c89ae5b47609748a3a927cd2e72309207d`) targets `windows` 0.101 and offers progress,
actions,
updating and AUMID registration.
Its repository still lists COM activation and background activation as incomplete in issues #3 and #4.
`tauri-winrt-notification` 0.9.0 (MIT OR Apache-2.0,
commit `15173c57a99fcdb0dfc1994d0684b571c330b8ce`) uses the `windows` 0.62 line and a new `windows-version` crate,
supports progress and callbacks while the app is running,
but does not register AUMID,
COM or a shortcut or remove history.

- Pros:
  the macOS wrapper removes most Objective-C boilerplate and is proven for actions and authorization.
  A Windows wrapper removes XML construction for progress and buttons.
- Cons:
  neither Windows wrapper completes background activation and COM registration,
  which D122,
  D107 and D147 all need for a button when the window is closed or hidden.
  The macOS wrapper still cannot draw the D107 progress bar.
  Two extra dependencies with young issue histories sit on the critical path.
- Lock-file effect:
  several new entries for the macOS 0.3 line and,
  for `win32_notif`,
  `windows-registry` and possibly `windows-core`.
  This is the largest lock delta of the viable options.

### notify-rust with tauri-winrt-notification

`notify-rust` 4.19.1 (MIT OR Apache-2.0,
commit `8a56f4ad27f7d8f587f25cd392a223f494670f55`) is the common cross-platform choice.
Its default macOS backend is the legacy `NSUserNotification` wrapper `mac-notification-sys` 0.6.16,
which Apple deprecated in macOS 10.14.
The optional `preview-macos-un` feature switches to `mac-usernotifications`.
On Windows it delegates to `tauri-winrt-notification` without action callbacks,
history removal or progress.

- Pros:
  one well-known crate covers Linux,
  macOS and Windows basics.
- Cons:
  the default macOS path uses a deprecated API with no authorization state,
  no removal and no modern actions.
  The Windows path cannot provide D107's Pause button,
  D147's **Learn more** action or activation into a running app.
  Switching to the preview feature adds both crates' dependency graphs anyway.
- Lock-file effect:
  new `notify-rust`,
  `mac-notification-sys`,
  `time`,
  `tauri-winrt-notification` and `windows-version` entries.
  It fails the required behavior on both operating systems.

### win-toast-notify

`win-toast-notify` 0.1.6 (MIT,
commit `16629fcec4c89323a176c9f82355d47cbe0e910f`,
last commit 2025-03-21) builds XML and runs a `powershell` child process to show it.
Its library code calls `Command::new("powershell")` for show,
progress update and completion.
It offers no callbacks,
no AUMID registration and no COM activation;
a PowerShell window can also be visible.

- Pros:
  tiny helper for a one-way notification.
- Cons:
  spawning PowerShell is a security and latency surface,
  produces no activation route,
  and cannot update or remove a notification reliably.
  It fails D107,
  D122 and D147.
- Lock-file effect:
  one small XML crate plus a process dependency outside Rust.

### In-app substitute (excluded)

D122 and D148 rule out an in-window replacement for a notification.
This option would be cheapest to build and is invalid by decision,
so it is not ranked as a candidate.

### Ranking

Ranking:
direct platform APIs > mac-usernotifications with Windows wrappers > notify-rust with tauri-winrt-notification > win-toast-notify.

- Direct beats the wrapper pair because every requirement can be met without adding a crate whose activation path is still open in its issue tracker.
  The macOS wrapper's saved boilerplate does not remove the missing progress bar or the Windows COM work.
- The wrapper pair beats notify-rust because it can produce progress on Windows and modern macOS notifications,
  while notify-rust's default path cannot.
- notify-rust beats win-toast-notify because it is a real library path with a modern macOS option and no PowerShell process,
  even though it still misses requirements.
- win-toast-notify is last among buildable options because it cannot route any button or click back to the app.

## What macOS cannot show: a determinate progress bar

The public `UNNotificationContent` and `UNMutableNotificationContent` classes expose title,
subtitle,
body,
sound,
badge,
attachments,
user info and interruption level.
They expose no progress value or progress view.
Apple's documented local notification path therefore cannot draw the determinate bar D107 asks for.
The notification title,
count line,
Pause action,
low priority and removal can all be implemented;
only the bar itself is absent.

This must not be replaced with an in-app banner,
because D122 and D148 forbid that surface.
The closest obeying behavior is one notification whose body is updated as `412 of 1,218`,
with the Pause action and withdrawal at the end.
The owner should accept that limit explicitly or choose another approved surface (question 1).

Windows does have the required bar.
`AdaptiveProgressBar` needs `Title`,
`Value`,
`ValueStringOverride` and `Status`,
and is supported on Windows 10 build 15063 and later
([progress bar schema](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)).
`ToastNotifier.Update` and `ToastNotificationHistory.Remove` arrived in 10.0.15063.0
([Update](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.update),
[Remove](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotificationhistory.remove)).

## Windows installation and activation requirements

Microsoft's desktop toast path requires a registered AppUserModelID.
Its guide says that without a valid shortcut installed in the Start screen or All Programs,
a desktop app cannot raise a toast
([AppUserModelID and shortcut](https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid)).
The shortcut carries `System.AppUserModel.ID` in its property store.

For a button or click to reach a running app,
the AUMID must also name a COM activator.
The class implements `INotificationActivationCallback`,
and the AUMID registration stores its CLSID in
`System.AppUserModel.ToastActivatorCLSID` ([property](https://learn.microsoft.com/en-us/windows/win32/properties/props-system-appusermodel-toastactivatorclsid),
[interface](https://learn.microsoft.com/en-us/windows/win32/api/notificationactivationcallback/nn-notificationactivationcallback-inotificationactivationcallback)).
A click or action activates that class in the running process,
or starts the process with an activation argument if it is not running.
The toast XML chooses `activationType` for each button and carries `launch` arguments ([toast schema](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-schema)).

The player currently has no installer,
no Start-menu shortcut and no AUMID or COM registration.
`src/launcher/` only drives `ITaskbarList3` for taskbar progress.
Windows binaries are also unsigned today,
which affects SmartScreen on first launch but not the toast registration itself.

## The Permissions page (D152): macOS, Windows and plain Linux

D152 asks for a Settings page that lists each permission a person can give or take.
For each it says what the permission is for,
what goes without it,
and whether it is allowed now;
a press leads to where the setting is changed.
The page is a state,
never a fault,
and nothing else points to it.
D151 adds that the app holds no permission it does not need and asks only at the moment a feature uses it.

This scope is macOS,
Windows and a plain Linux installation.
Flatpak and other sandboxed Linux packages are handled by D153 and the separate Flatpak run.

### macOS permissions

#### Notifications

- What can be denied:
  notifications for this app,
  and within them alerts,
  sound and badge.
- What the app can read:
  `UNUserNotificationCenter.getNotificationSettings(completionHandler:)` returns `authorizationStatus` plus alert,
  sound and badge settings without prompting
  ([method](https://developer.apple.com/documentation/usernotifications/unusernotificationcenter/getnotificationsettings(completionhandler:)),
  [UNNotificationSettings](https://developer.apple.com/documentation/usernotifications/unnotificationsettings)).
- What it can open:
  Apple documents no public URL scheme for the Notifications pane.
  Third-party apps report that `x-apple.systempreferences:com.apple.Notifications-Settings.extension` opens the pane
  ([verification note](https://github.com/apache/maka/pull/7549)),
  and that `?id=<bundleID>` selects the app's page but fails validation before the app has asked for notifications
  ([notifi PR](https://github.com/notifi-it/notifi/pull/256)).
  Treat that as unverified on the target Mac and fall back to System Settings > Notifications.
- What goes without it:
  D107 analysis runs without an indicator;
  D122 and D147 notifications do not appear and no in-window message replaces them.
- What the app does today:
  none of this exists on macOS;
  the notifier handles are no-ops.
- Restart:
  changing notification authorization does not need a relaunch in the documented API;
  changing the pane while the app runs should be retested on the Mac.
- The app asks once,
  when the first measurement starts under D107;
  a denial is not asked again.

#### Files and folders, external drives and Full Disk Access

Apple documents two layers here that are easy to conflate.

##### Two layers, and what each covers

BSD ownership,
mode bits and ACLs apply on every version of macOS.
Mandatory access control (MAC) sits beside them:
TCC is the subsystem that records privacy choices.
Full Disk Access (FDA) arrived in macOS 10.14 and Files and Folders in 10.15
([On File System Permissions](https://developer.apple.com/forums/thread/678819),
[Apple Platform Security](https://support.apple.com/guide/security-pdf/secddd1d86a6/1/web/1)).
Apple's security guide says macOS 10.15 protects Documents,
Downloads,
Desktop,
iCloud Drive and network volumes,
while full storage access and FDA are separate settings (same page).
The guide also says macOS 10.13 requires adding an app for full storage;
the TCC service availability table lists `SystemPolicyAllFiles` from 10.14 and the folder and volume services from 10.15
([PrivacyPreferencesPolicyControl.Services](https://developer.apple.com/documentation/devicemanagement/privacypreferencespolicycontrol/services-data.dictionary)).
The app's minimum is macOS 11,
so the 10.13 wording changes no supported case.

##### Ordinary permission versus FDA

Files and Folders covers Desktop,
Documents,
Downloads,
iCloud Drive,
removable volumes and network volumes.
The service names are `SystemPolicyDesktopFolder`,
`SystemPolicyDocumentsFolder`,
`SystemPolicyDownloadsFolder`,
`SystemPolicyRemovableVolumes` and `SystemPolicyNetworkVolumes`.
FDA is `SystemPolicyAllFiles` and is wider:
it reaches the data that has no ordinary Files and Folders switch.
Apple's WWDC19 security session lists the FDA-protected data from Mojave and says Catalina expanded it to trash
([WWDC19 Session 701](https://developer.apple.com/videos/play/wwdc2019/701/)).

- A folder in the user's home or on a normally mounted external or network volume needs only the narrow Files and Folders grant or user intent.
  The subfolders beneath a user-selected folder inherit that intent,
  but protected content inside still needs its own protection
  (On File System Permissions;
  WWDC19).
  FDA is not required to play music from such a folder.
- The narrow grant still does not override the other layers.
  A permission failure from BSD or an ACL returns `EACCES`,
  while a sandbox or MAC failure returns `EPERM`
  (On File System Permissions).
  Apple Developer Technical Support confirmed that a user-chosen folder or bookmark does not fix BSD ownership on `/Library`
  ([thread 726953](https://developer.apple.com/forums/thread/726953)).
- On a drive used for Time Machine backups,
  Apple Support says the disk can only hold Time Machine backups,
  and the "Ignore ownership on this volume" checkbox does not appear
  ([external drive permissions](https://support.apple.com/guide/mac-help/mchlp1204/mac),
  [external drive saving](https://support.apple.com/en-us/101830),
  [new backup disk](https://support.apple.com/guide/mac-help/mh11430/mac)).
  Reading the backup tree is the case that has no narrower TCC grant.
  `tmutil` is documented by Apple's tooling and by secondary guides as needing root and Full Disk Access
  ([MoreRoom guide](https://moreroom.app/learn/delete-old-time-machine-backups));
  developers also report `Operation not permitted` on the backup volume until Terminal has FDA
  ([TidBITS thread](https://talk.tidbits.com/t/migrating-a-time-machine-backup-to-a-larger-drive/17392/2)).
  Apple's user documentation does not list Time Machine backups among TCC locations,
  so this needs a Mac trial before the app asserts it.
- Trash is FDA-protected for enumeration and content reads.
  WWDC19 says apps need Full Disk Access to enumerate the trash or see its files,
  while moving a file into the trash and reading the URL returned by that move needs no extra grant.
  Each external volume has its own `.Trashes` folder.
  A folder walk that enters `.Trashes` therefore needs FDA and should instead skip the folder:
  D151 forbids holding FDA for music.
- A folder owned by another user on an external volume with ownership enforced fails with `EACCES`;
  ticking "Ignore ownership on this volume" makes every file appear owned by the current user
  ([Apple Support](https://support.apple.com/guide/mac-help/mchlp1204/mac)).
  That fixes BSD ownership only,
  not TCC.
  FDA does not bypass the POSIX check either;
  FDA is one MAC layer among several
  (thread 678819 and thread 726953).
- The volume's file system matters to ownership,
  not to TCC.
  exFAT and FAT have no POSIX owners;
  NTFS is read-only on macOS;
  APFS and HFS+ can enforce ownership.
  A read-only mount still refuses writes,
  and a read-only file still opens if TCC and ownership allow it.
  These are file-system facts the external-drive design run covers further.

##### When a panel choice grants access

Apple's files-and-folders keys say that selecting a file in an Open or Save panel,
dragging it onto the app,
or opening it in Finder gives implied consent to that file,
that the app can access it immediately and later,
and that a file the app creates there needs no consent
([NSRemovableVolumesUsageDescription](https://developer.apple.com/documentation/bundleresources/information-property-list/nsremovablevolumesusagedescription)).
WWDC19 extends the inference to a selected folder and all its contents.
For a non-sandboxed app that access persists across launches and reinstalls,
is stored in the file's extended attributes rather than in TCC.db,
does not appear in System Settings,
and has no supported reset
([thread 124121](https://developer.apple.com/forums/thread/124121),
[thread 125182](https://developer.apple.com/forums/thread/125182)).
A sandboxed app would need a security-scoped bookmark;
this player is not sandboxed,
so its own path keeps working without one.

##### Prompts and remembered choices

Without implied consent,
the first read of a protected location triggers the TCC prompt.
The system shows it once,
remembers the choice and returns the same result later,
and relies on a stable code-signing identity.
An unsigned or ad-hoc signed app cannot prove build N+1 is the same app and can see repeated prompts (thread 678819).
Prompts only appear in a GUI login session;
a background process with no stored choice is denied by default (same thread).
The app cannot add itself to the Files and Folders list in System Settings;
the list gains an entry only after the app triggers the alert
([thread 125438](https://developer.apple.com/forums/thread/125438)).
This is why the app's own macOS Files and Folders row may not appear until the first scan.
The current macOS app is not notarized and carries only an ad-hoc signature,
so grants and prompts can change after an update;
the signing handover already records this.

##### What a refused read returns

BSD or ACL refusal is `EACCES` (13);
sandbox or MAC refusal is `EPERM` (1) (thread 678819).
With Foundation's `FileManager` both appear as a Foundation permission error,
with the POSIX error in `NSUnderlyingErrorKey`.
Rust's `std::fs::read_dir` returns the OS error directly,
so the raw code can tell `EACCES` from `EPERM`.
Rust maps both to `ErrorKind::PermissionDenied`,
and the current code discards even that distinction.
`Path::is_dir()` returns `false` for any metadata error,
so a denied root becomes "not a directory".
`std::fs::symlink_metadata` used in `disk_view.rs` turns any non-`NotFound` error into `Missing`.

##### Can the app tell ordinary permission from FDA?

By error code alone,
it can separate POSIX or ACL denial (`EACCES`) from a TCC or sandbox denial (`EPERM`).
It cannot separate a missing Files and Folders or removable-volume grant from a missing FDA grant:
both return `EPERM`.
The set of locations that require FDA is not documented and changes between releases (thread 678819),
so path inspection is not a reliable substitute.
On a volume with ownership enforced,
a denied folder may be either layer,
and fixing one does not prove the other.

##### Can it learn the state without touching guarded data?

No public API returns whether an app holds a Files and Folders grant or Full Disk Access.
Apple DTS states that TCC has no API surface (thread 678819),
and the only supported way cited to check FDA is to create an Endpoint Security client and handle `ES_NEW_CLIENT_RESULT_ERR_NOT_PERMITTED`
([es_new_client](https://developer.apple.com/documentation/endpointsecurity/es_new_client(_:_:)),
[thread 791996](https://developer.apple.com/forums/thread/791996)).
That client needs the Endpoint Security entitlement and root,
which a music player must not hold.
Apple's WWDC19 session also says an app can test whether a given file is readable or writable without triggering a consent prompt using FileManager or POSIX-level APIs (WWDC19).
That is a readability probe of that path,
not a query of the grant,
and it observes filtered metadata rather than proving which layer refused.
The only non-guarded checks are trying to read a folder the user chose and mapping `EPERM` to "permission missing here".
Current Apple documentation adds no better query.

##### Is there an FDA prompt, and where is the pane?

There is no OS-generated consent prompt for FDA.
A person adds the app by hand in System Settings > Privacy & Security > Full Disk Access
([Apple Support 149699](https://support.apple.com/en-us/149699)).
Apple DTS gives these addresses for the pane:
`x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_AllFiles` on macOS 13 and later,
and `x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles` up to macOS 12
([thread 791996](https://developer.apple.com/forums/thread/791996)).
On macOS 27.3 the old address opens only Privacy & Security,
and a bug was filed;
the new address is the documented one
([thread 858112](https://developer.apple.com/forums/thread/858112)).
A Files and Folders pane anchor is not documented by Apple;
community anchor names have not been verified here.
From macOS 27.3,
when a person turns FDA on,
the system can offer to grant only specific protected folders instead of full FDA,
and Apple tells developers to handle limited access gracefully ([Apple Support 149699](https://support.apple.com/en-us/149699),
[Apple Developer news](https://developer.apple.com/news/?id=oqng0zjk)).
Known apps keep their previous experience for now,
and an entitlement for backup apps keeps the old full-access flow.

##### Restart

System Settings asks a running app to quit and reopen when FDA is granted (an archived Apple Support page for Server states this;
[Apple Support 101745](https://support.apple.com/en-us/101745)).
Apple DTS likewise tells developers "you'll still need to quit the app" after using the FDA link
([thread 124895](https://developer.apple.com/forums/thread/124895)).
The permissions page must say that a changed Full Disk Access takes effect after quitting and reopening the app.
For an ordinary Files and Folders grant the trial must check whether a relaunch is required;
do not promise live pickup.

##### Signing and launch method

TCC keys a choice to the code's designated requirement.
A Developer ID or Apple Development identity gives build N+1 the same requirement;
ad-hoc signing does not,
so prompts repeat (thread 678819).
A script as the main executable breaks TCC tracking;
the app must have a Mach-O main executable under its bundle identifier (same thread).
The current app satisfies this with its native executable and stable `dev.mochromatic.musicplayer` identifier,
but lacks a stable certificate until the signing work is done.

##### Version summary

Files and Folders is enforced from 10.15,
FDA from 10.14,
app-bundle protection from 13,
app-container protection from 14 and app-group container protection from 15,
with Data Vaults acting as an Apple-only entitlement layer since late 10.13 (thread 678819).
The list of MAC-protected locations is explicitly undocumented and changes between releases.

#### Which narrower permission suffices

- A user's music folder under `~/Music`,
  `~/Documents`,
  `~/Desktop` or `~/Downloads`:
  the matching Files and Folders grant,
  or the open-panel implied consent for the chosen folder.
  The former is still preferred because Chosen through the panel needs no standing grant.
- A normally mounted removable or network volume:
  `SystemPolicyRemovableVolumes` or `SystemPolicyNetworkVolumes`,
  or an open-panel choice of the music folder.
  No FDA.
- A Time Machine backup volume:
  no narrower TCC grant found;
  FDA is the only public route to its backup tree.
  The player should refuse a backup volume as a music folder unless the owner approves asking for FDA.
- `.Trashes` on a volume:
  not music;
  skip it rather than ask for FDA.
- A folder owned by another user on a volume with ownership enforced:
  no TCC grant fixes it;
  change ownership or ACL,
  or use "Ignore ownership on this volume" when available.
  FDA does not fix `EACCES`.
- A protected folder the person explicitly chose on macOS 27.3+:
  the new folder-specific FDA selection may cover exactly that folder;
  verify on the target release.

#### Keychain and other macOS permissions

- Keychain:
  the peak-cache secret uses `SecItemCopyMatching` with `kSecUseAuthenticationUIFail` and `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` in `src/peakcache_keystore/macos_keychain.rs`.
  A locked keychain or a refused interaction returns `errSecInteractionNotAllowed`,
  which the app records as `NeedsYou`.
  The person can lock the keychain in Keychain Access;
  there is no per-app notification-style toggle.
  The app can read the state through that lookup,
  and cannot open a documented Settings pane for the item.
  What goes without the secret is the cached peak data,
  not playback.
- Clipboard:
  `arboard` reads and writes the clipboard on an explicit copy or paste action.
  Plain macOS clipboard use has no permission prompt or TCC switch.
- Trash:
  the `trash` crate moves files the app can already access;
  moving an accessible file to the trash needs no FDA,
  while enumerating the trash does (WWDC19).
- File chooser:
  `rfd` opens the system dialog,
  which grants intent for the chosen item.
- File watcher:
  `notify` uses FSEvents or kqueue and is subject to the same TCC checks when it touches protected folders;
  a failure in `watch.rs` logs and leaves the app without a watcher.
- Audio output:
  CoreAudio output needs no TCC grant.
  The app does not use a microphone or camera,
  so it holds no such permission.
- Gatekeeper and notarization are launch gates,
  not privacy permissions,
  and have no row on the Permissions page.

### Windows permissions

#### Notifications

- What can be denied:
  toast notifications for the app,
  the user,
  group policy or the app manifest,
  plus global Do Not Disturb and per-app toggles in Settings.
- What the app can read:
  `ToastNotifier.Setting` returns `NotificationSetting`.
  Its values are `Enabled`,
  `DisabledByManifest`,
  `DisabledByGroupPolicy`,
  `DisabledForUser` and `DisabledForApplication`.
  When several apply,
  the property reports the largest scope in that order
  ([ToastNotifier.Setting](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.setting)).
  It does not include Do Not Disturb or a temporary quiet state.
  Whether `Setting` works before the app has posted its first toast with a newly registered AUMID needs a Windows trial.
- What it can open:
  `ms-settings:notifications` opens System > Notifications & actions
  and `ms-settings:privacy-notifications` opens the privacy page for notifications
  ([Launch Windows Settings](https://learn.microsoft.com/en-us/windows/uwp/launch-resume/launch-settings-app)).
- What goes without it:
  D107 analysis runs without an indicator;
  the other messages do not appear.
- What the app does today:
  no Windows notification code exists;
  the handles do nothing.
- Restart:
  changing `Setting` should be re-read before the next toast;
  no Windows documentation requires an app restart.
  Trial on the guest should confirm.
- Windows has no first-run consent prompt for an unpackaged desktop app.
  The app asks nothing;
  the person turns notifications off in Settings.

#### Files and folders and Controlled Folder Access

- What can be denied:
  NTFS permissions and ACLs on any folder,
  and share permissions on network shares.
  Controlled Folder Access (CFA) guards a fixed default set that includes `C:\Users\<username>\Music`,
  restricts untrusted apps from changing or deleting files there,
  and can add custom folders.
  Its docs describe modification and deletion blocks,
  not reads ([CFA overview](https://learn.microsoft.com/en-us/defender-endpoint/controlled-folders)).
  A read of music is therefore governed by NTFS and share ACLs,
  not by CFA.
- What the app can read:
  no Windows API reports a folder's effective ACL in one call;
  access must be tried.
  For CFA,
  `Get-MpPreference` reports configuration only in an elevated session,
  and allowed apps take effect on next start.
  The app cannot query all ACL layers without trying the read.
- What it can open:
  no Settings URI is documented for an arbitrary folder's ACL;
  Explorer's Security tab is reached by opening the folder's Properties.
  The broad file-system privacy page `ms-settings:privacy-broadfilesystemaccess` covers packaged apps,
  not a Win32 desktop app's NTFS rules.
- What goes without it:
  the denied folder is skipped with a warning today,
  same as on Unix.
  The row mark and the rest of the library still work.
- What the app does today:
  `read_folder_listing` maps any error to `None`;
  nothing tells denied from empty.
- Restart:
  an ACL change applies to the next open,
  no restart required;
  CFA allowed-app changes apply when the app starts.

#### DPAPI and other Windows facilities

- The peak-cache secret uses `CryptProtectData` and `CryptUnprotectData` with `CRYPTPROTECT_UI_FORBIDDEN`
  in `src/peakcache_keystore/windows_dpapi.rs`.
  The person cannot toggle DPAPI in Settings;
  changing or resetting the Windows account password can make protected data undecryptable.
  Passing `CRYPTPROTECT_UI_FORBIDDEN` makes a UI-requiring operation fail with `ERROR_PASSWORD_RESTRICTION`
  ([CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)).
  The failure leaves the cache unlocked or unavailable through the keystore notices,
  not playback.
- Clipboard,
  trash,
  the file chooser and the file watcher have no Windows privacy toggle;
  they use normal user rights.
- Taskbar progress uses `ITaskbarList3`,
  which has no permission prompt.
- SmartScreen is a launch reputation gate,
  not a permission row.

### Plain Linux permissions

Linux as installed by a distribution has no single privacy settings pane like macOS or Windows.
The controls are desktop-environment notifications,
file permissions,
and the session keyring.

#### Notifications

- What can be denied:
  per-application popups,
  Do Not Disturb,
  sounds,
  history and lock-screen display.
  GNOME exposes these in Settings > Notifications ([GNOME help](https://help.gnome.org/users/gnome-help/stable/shell-notifications.html)).
  Plasma exposes notification settings,
  Do Not Disturb and per-application rules in System Settings > Notifications
  ([KDE documentation](https://docs.kde.org/stable_kf6/en/plasma-workspace/kcontrol/notifications/index.html)).
- What the app can read:
  the freedesktop notification service has no D-Bus method that reports whether the app's notifications are enabled.
  `GetCapabilities` describes presentation features,
  not the user's enable state,
  and the specification defines no query for Do Not Disturb.
  The app can only attempt a call and see whether a service answers.
- What it can open:
  there is no portable Settings URI.
  GNOME and Plasma each have their own settings application and panel path;
  `xdg-open` can open a desktop-specific settings URL only if one exists,
  which is not portable.
- What goes without it:
  D107 analysis runs without an indicator if neither Plasma's job service nor `org.freedesktop.Notifications` answers.
  One warning is logged and the bus is not retried for the run.
  D122's report logs a warning and leaves the row mark;
  no in-window fallback.
- What the app does today:
  it tries `org.kde.kuiserver` first for analysis and falls back to one replaced freedesktop notification;
  the unplayable notifier uses the session bus with its own connection and retries on later reports.
  There is no ON/OFF state read.
- Restart:
  no Linux specification requires one;
  the desktop panel usually applies changes to the next notification.

#### Files, folders and the keyring

- Files and folders:
  the deny controls are Unix mode bits and ACLs;
  there is no prompt and no privacy switch.
  The app can read the mode and owner bits,
  but not the effective result of every ACL and mount option without trying access.
  Trying a folder gives `EACCES` or `EPERM`;
  the app cannot open a portable settings page for a folder's permissions.
  Today it maps all errors to `None` and skips the folder with a warning.
- Keyring:
  the Secret Service stores the peak-cache secret.
  A collection can be locked or absent,
  and the app's `SearchItems` sees a locked collection as `NeedsYou` without opening an unlock dialog.
  The Secret Service API provides collections,
  prompts and lock state,
  and no portable "settings page" for the keyring ([specification](https://specifications.freedesktop.org/secret-service/latest/)).
  Locking or unlocking is done in the desktop keyring application (for example GNOME Keyring or KWallet),
  not through a cross-desktop URI.
  What goes without the keyring is the cached peak data,
  not playback.
- Clipboard,
  trash,
  file watcher and file chooser:
  plain user permissions and desktop portals,
  with no extra permission row in a non-sandboxed installation.
  The trash crate and watch backend subject to file permissions;
  denied reads are skipped today.
- Flatpak and sandbox permissions are deliberately not listed here;
  they belong to D153's separate run.

### What the page can state per platform

For each platform the page can always state what a permission is for,
what goes without it,
and where it is changed.
The "allowed now" line has different grounding on each:

- macOS Notifications:
  read from `UNNotificationSettings`.
- macOS keychain:
  read from the `SecItemCopyMatching` result (`NeedsYou` or available).
- macOS Files and Folders and Full Disk Access:
  no query API.
  Only a read attempt gives `EPERM` versus success;
  `EACCES` can be reported separately as an ownership or ACL refusal.
  The page must show the last scan's result rather than claim a current grant (question 5).
- Windows Notifications:
  read from `ToastNotifier.Setting` after AUMID registration works (trial).
- Windows file ACLs:
  only a read attempt;
  CFA is a write guard,
  not a music-read permission.
- Windows DPAPI:
  no state toggle;
  a failed unprotect is the observable state.
- Plain Linux notifications:
  no portable read;
  the app knows only whether a service answered last time.
- Plain Linux files and keyring:
  file errors from a read attempt;
  the keyring's locked state through `SearchItems`.

The app has no implementation of the Permissions page yet on this branch.
D152's requirements and the per-platform rows define what that later page must cover.

## Trials that must run before building

This run had no Mac or Windows execution.
`ssh m1` and `mvm` were excluded by the owner's instruction.
The following trials are therefore required,
and their outcomes must be recorded before the design is treated as proven.

### macOS trial on `ssh m1`

1. Build a signed copy of the existing bundle with `dev.mochromatic.musicplayer` and a stable Development or Developer ID identity,
   and record the identity with `codesign -d -r -`.
2. Fresh user account:
   request notification authorization once,
   deny,
   read `UNNotificationSettings`,
   and confirm `authorizationStatus` and each sub-setting.
   Reset with `tccutil reset UserNotification dev.mochromatic.musicplayer` and retry.
3. Post a normal notification,
   replace it with the same identifier,
   remove it with `removeDeliveredNotifications`,
   and observe the banner.
4. Register a category with a Pause action and a **Learn more** action,
   click each while the app is foreground,
   background and closed,
   and confirm the delegate receives them and foreground `willPresent` presents a banner.
5. Confirm whether updating the body with `412 of 1,218` replaces the delivered notification in place,
   and confirm there is no public progress bar.
6. Try the third-party Notifications pane URL with and without `?id=dev.mochromatic.musicplayer`,
   before and after the first authorization,
   and record whether Apple's System Settings selects the app's page.
7. For folders:
   in a disposable home create files in Desktop,
   Documents and Downloads,
   and on an APFS external volume create user-owned,
   other-user-owned mode 700,
   `.Trashes`,
   and a Time Machine backup volume.
   Grant Files and Folders per location with `tccutil reset SystemPolicyDesktopFolder`,
   `SystemPolicyDocumentsFolder`,
   `SystemPolicyDownloadsFolder`,
   `SystemPolicyRemovableVolumes` and `SystemPolicyNetworkVolumes` as needed.
8. Before any grant,
   read each folder and record the exact errno and Rust `ErrorKind`.
   After clicking Deny record the same;
   after Allow record the same.
   Do this with ownership enforced and ignored,
   and with FDA off.
9. Add the app in Full Disk Access,
   do not relaunch,
   and read the same paths.
   Quit and reopen and repeat.
   Confirm whether a relaunch is required,
   and whether System Settings offers Quit & Reopen.
10. On macOS 27.3 or later,
    turn FDA on and choose a specific folder instead of full access;
    record whether the time-machine or `.Trashes` path opens.
11. Repeat the Time Machine backup read with and without FDA,
    and record `Operation not permitted` and whether `Ignore ownership` is absent.
12. Record whether a readability probe of a protected path shows up in System Settings or logs,
    and what `FileManager.isReadableFile` returns before any prompt.
13. Run a fresh build with the same signing identity and confirm the grants survive;
    rebuild with ad-hoc signing and confirm the repeated prompt behavior.

### Windows trial on a disposable `mvm` guest

1. Register an AUMID through a per-user Start-menu shortcut carrying `System.AppUserModel.ID`,
   and register the COM activator class with `System.AppUserModel.ToastActivatorCLSID`.
   Test both registry-only registration without a shortcut and shortcut plus COM,
   since the shortcut requirement and registry alternative must be settled.
2. Post a title and body toast with no sound,
   then a progress toast using `AdaptiveProgressBar`;
   call `ToastNotifier.Update` with new values.
3. Add a Pause button and a **Learn more** button with `activationType="background"`;
   click each with the app running,
   hidden and closed.
   Confirm the existing window receives the action without a second instance.
4. Click the body and confirm single-instance foregrounding.
5. Remove the notification through `ToastNotificationHistory.Remove` by tag and group,
   and confirm it leaves Action Center.
6. Turn notifications off per app,
   and separately by group policy or manifest if the guest supports it;
   read `ToastNotifier.Setting` before any toast was posted and after.
7. Open `ms-settings:notifications` and `ms-settings:privacy-notifications` and record whether the app's page is selected.
8. Change the notification setting and post again without restarting the app;
   record whether the next toast reflects the change.
9. As a standard user,
   deny read on a test music folder through NTFS,
   and confirm the error code and that the library skips it.
   Turn on CFA for a test folder and confirm reads succeed while writes are blocked.
10. Confirm no PowerShell window opens and no process is spawned per notification.

## Open questions for the owner

These are decisions no measurement or existing record settles.
Each has the options,
their costs and a recommendation.

### 1. macOS progress without a progress bar

macOS UserNotifications has no documented determinate progress bar.

- Option A:
  one system notification with title `Analyzing true peak`,
  body updated as `412 of 1,218`,
  Pause action and removal.
  Pros:
  uses the public API,
  keeps D148's rule and needs no new surface.
  Cons:
  does not draw the bar D107 names literally.
- Option B:
  keep the bar only where the system has one and add a separate menu-bar or Dock progress indicator on macOS.
  Pros:
  gives a visual progress cue.
  Cons:
  it is not the notification,
  adds app-owned chrome,
  and the owner removed in-window progress for D107.
- Option C:
  use a private or unsupported API to paint a bar.
  Pros:
  none that survives an OS update.
  Cons:
  private API,
  brittle,
  unacceptable for shipping.

Ranking:
A > B > C,
because A obeys the decision and the public contract without inventing a new surface;
B adds an unrequested surface and C is unsafe.

### 2. How Windows gets its AUMID and shortcut

Windows needs a Start-menu shortcut or package identity,
and a COM activator for actions.

- Option A:
  create a per-user Start-menu shortcut on first run,
  with the AUMID in its property store,
  and register the COM activator under `HKCU`.
  Pros:
  works for an unpackaged executable without an installer,
  follows Microsoft's documented route,
  and uninstalls cleanly from user data.
  Cons:
  writes a shortcut outside the app's config folder,
  needs cleanup on uninstall,
  and creates a visible Start-menu entry.
- Option B:
  register only the AUMID and COM activator in `HKCU` and test whether toasts work without a shortcut.
  Pros:
  no Start-menu entry and fewer writes.
  Cons:
  Microsoft's documentation says the shortcut is required;
  if it fails,
  the fallback is A anyway.
- Option C:
  add a real per-machine installer that creates the shortcut.
  Pros:
  the Microsoft-recommended deployment and proper uninstall.
  Cons:
  a new installer pipeline is much larger than the notification work.

Ranking:
A > C > B,
because A is documented and small,
C is correct but large,
and B relies on behavior Microsoft documents as unsupported.

### 3. Should the Permissions page show Full Disk Access

D151 says the app holds no permission it does not need;
D152 says the page lists what a person can give or take.

- Option A:
  show Full Disk Access always,
  explaining it is only needed for a Time Machine backup folder or trash and is not requested for music.
  Pros:
  complete for every location the person might choose.
  Cons:
  advertises the broadest permission for a need the app never has,
  against D151's spirit.
- Option B:
  show the row only after a chosen folder read fails with `EPERM`,
  with the explanation and the FDA pane link.
  Pros:
  keeps FDA out of normal use and appears exactly when it could matter.
  Cons:
  the page cannot know before the first failure,
  and D152 says nothing points to the page.
- Option C:
  omit Full Disk Access entirely and only offer the folder chooser or the narrow Files and Folders pane.
  Pros:
  strictly smallest permission set.
  Cons:
  a person who chose a Time Machine backup folder has no route to the cause.

Ranking:
B > C > A,
because B meets a real denial without promoting FDA,
C leaves a real case unexplained,
and A puts a permission the player does not need in front of everyone.

### 4. Should hidden system folders be skipped

The walk currently adds every subdirectory,
including `.Trashes`,
`.Spotlight-V100` and `.Trash`.

- Option A:
  skip every subdirectory whose name begins with a dot.
  Pros:
  removes all system-managed TCC traps and matches the existing rule that dot-leading files are not audio.
  Cons:
  a person's deliberately hidden music folder would be skipped.
- Option B:
  skip only known volume-root system folders (`.Trashes`,
  `.Spotlight-V100`,
  `.fseventsd`,
  `.TemporaryItems`).
  Pros:
  keeps hidden music folders elsewhere.
  Cons:
  a fixed list goes stale and still needs a Mac/Windows test for each folder.
- Option C:
  keep walking all subfolders and report the denied ones.
  Pros:
  no music is ever missed.
  Cons:
  asks for FDA-like access the player must not hold and turns a missing permission into noise.

Ranking:
A > B > C,
because A is one rule consistent with the current dot-file handling,
B needs an unmaintainable list,
and C creates the exact permission need D151 forbids.

### 5. What a files-and-folders row shows before any read

There is no API for a Files and Folders grant.

- Option A:
  show the last scan's outcome for the chosen folder (`readable` or `permission needed`) with its time.
  Pros:
  truthful about current knowledge and useful after a denial.
  Cons:
  stale until the next scan or folder open.
- Option B:
  show "not checked" until a scan runs and then the result.
  Pros:
  never implies a live API state.
  Cons:
  a person opening Settings after a failed scan sees less than the app already knows.
- Option C:
  show "allowed" as soon as the folder opens.
  Pros:
  simple.
  Cons:
  wrong after a person revokes access in System Settings;
  violates D152's "whether it is allowed now".

Ranking:
A > B > C,
because A reports the app's real observation and timestamps it,
B hides a known observation,
and C claims a state the app cannot query.
