# The nested compositor draws no file chooser, so a GTK dialog never maps and `rfd` reports no folder

Unapproved and non-final:
written by an agent,
and the owner has not read it.
Measured on 2026-12-02 in the desktop end-to-end suite
(`package/music-player/desktop-e2e`) and in one probe against a headless nested session.

## Symptom

The check `browse/ctrl-shift-o` fails on every end-to-end run against the nested Wayland compositor:
the app asks for a folder,
a `zenity` dialog returns nothing after about 2.4 s,
and the app reports a cancel.

## What the app asks the session for

The app asks the session's private bus for `org.freedesktop.portal.FileChooser` through `rfd`.
The nested compositor serves an appearance portal on that bus but no file-chooser portal,
so the call ends with `UnknownInterface` and `rfd` falls back to `zenity`.
`zenity` then returns no folder after about 2.4 s,
which is the cancel the app reports.

## The probe: `zenity` draws no window there

At 2026-12-02T23:22-05:00,
`zenity --file-selection --directory` (zenity 4.2.2,
GTK 4.24.2) ran as the only client of a headless nested session.
It stayed alive for the 6 s the session ran,
printed only `gvfs` warnings,
and drew no window:
the screenshot at 6 s is the empty background.
The session's own end printed `Lost connection to Wayland compositor`.

So the fallback cannot answer in this session at all,
which is why no folder arrives.

## Root cause

Not traced.
It is not known why GTK maps no window in the nested session,
and it is not known why the app's `rfd` reported "no folder" after 2.4 s in the suite.
The compositor is this project's own (`package/nested-wayland-session`),
so there is no upstream to file against yet.

## Routes out

- The nested compositor serves an `org.freedesktop.portal.FileChooser` stand-in on its private bus,
  as it already serves the appearance portal.
- Or the check accepts the `zenity` route once a `zenity` window is shown to map in the session.

The round `nested-wayland-session-file-chooser-dialog-maps-2026-12-04` is the one that picks and builds either.
