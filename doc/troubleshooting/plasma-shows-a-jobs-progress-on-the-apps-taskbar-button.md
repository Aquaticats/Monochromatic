# Plasma 6.8.4 shows the progress of an app's job on its taskbar button, in turn with the app's own progress there

Found on 2026-12-26 with Music Player 0.2.1-alpha.2.
**Written by Claude.**

## Symptom

The owner:
"The progress bar on taskbar icon+text jumps around as I listen to a song?"

The bar on the player's taskbar button changed every few seconds between two values:
where the song is,
and how many of the library's songs are measured.
It happens while the player measures songs,
which it does for the whole library after an update that changes the measuring.

## Root cause

Two programs send `com.canonical.Unity.LauncherEntry` `Update` signals for the same button,
and the last one wins:

- the player,
  with the song's position (`src/launcher.rs` of the desktop app);
- Plasma,
  for each job whose request named the app's desktop entry.

The player reports its measuring as a job through `org.kde.JobViewServerV2.requestView`
and named its desktop entry there.
Plasma keeps that name with the job
([`jobsmodel_p.cpp`, line 256](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/jobsmodel_p.cpp#L256))
and sends the average percent of the app's jobs to the button at each change
([`updateApplicationPercentage`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/jobsmodel_p.cpp#L426-L462)):

```cpp
// libnotificationmanager/jobsmodel_p.cpp
    if (desktopEntry.isEmpty()) {
        return;
    }
...
    const QVariantMap properties = {{QStringLiteral("count-visible"), jobsCount > 0},
                                    {QStringLiteral("count"), jobsCount},
                                    {QStringLiteral("progress-visible"), jobsCount > 0},
                                    {QStringLiteral("progress"), percentage / 100.0},
                                    // so Task Manager knows this is a job progress and can ignore it if disabled in settings
                                    {QStringLiteral("proxied-for"), QStringLiteral("kuiserver")}};
```

## Verification

Version:
`plasma-workspace` 6.8.4 (`v6.8.4`).

45 seconds of the session bus,
only sender,
path and member of the signals,
while the player played and measured:

```sh
# in the desktop session
busctl --user monitor --match "type='signal',interface='com.canonical.Unity.LauncherEntry'"
```

- `/org/monochromatic/MusicPlayer`,
  sent by the player,
  every two to three seconds.
- `/org/kde/notificationmanager/jobs`,
  sent by Plasma,
  every two to six seconds between them.

What sends nothing to the button,
by the code quoted in "Root cause":
a job requested with an empty desktop entry.
The test `a_job_names_the_app_in_its_hints_and_no_desktop_entry`
in `package/desktop-notification/core-rust` holds the request to that.

## Verified workarounds

- Request the job with an empty desktop entry,
  and give the app's name and icon in the hints `application-display-name` and `application-icon-name`.
  Plasma takes both from there before it looks at a desktop entry
  ([`requestView`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/libnotificationmanager/jobsmodel_p.cpp#L242)).
  This is what `package/desktop-notification/core-rust` does since 2026-12-26.
  The cost:
  the button shows no job at all,
  neither its progress nor the number of running jobs.

## What does not work

- Sending the app's own value again after each of Plasma's:
  the two still take turns,
  only faster.
- Leaving out the percent of the job:
  Plasma then sends 0 for it,
  and the job's own bar is lost.

## Upstream filing decision

Do not file.
Plasma means to show jobs there,
marks the signal as a job's (`proxied-for`) and has a setting that turns it off,
so the first of the six constraints fails:
it is not a fault of Plasma's.
No search for an earlier report was made for that reason.
