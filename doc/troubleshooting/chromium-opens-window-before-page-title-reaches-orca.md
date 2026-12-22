# Chromium opens its window before the page title reaches Orca

## Symptom

In a `--screen-reader orca` session with Chromium on a local `data:` page in the container,
Orca speaks `Screen reader on.` and `Untitled - Chromium`,
then the focused `Speak Target button` and the page content,
but never the page title `Orca Browser Page`.

The recorded transcript contains `Speak%20Target%20button` and lacks `Orca%20Browser%20Page`.
Orca's debug log shows `window:activate` for `[frame: 'Untitled - Chromium']`,
then later `object:property-change:accessible-name` for `[frame: 'Orca Browser Page - Chromium']`
with the line `Not processing object:property-change:accessible-name due to lack of reason`.
No `SPEECH OUTPUT` line carries the page title.

## Root cause

Chromium maps and focuses its window before its page title reaches the accessible frame name.
In a measured container run,
the window mapped with `Untitled - Chromium`,
took keyboard focus,
and the frame name changed to `Orca Browser Page - Chromium` a fraction of a second later.
Orca 51.2 reads the frame name once while processing `window:activate`,
speaks that name,
and ignores the later `object:property-change:accessible-name` event.

Firefox updates its accessible frame name promptly after mapping,
and the session's first-focus delay lets Orca read the updated name.
Electron sets `title: '__PAGE_TITLE__'` in its `BrowserWindow` options,
so its window already carries the page title when it maps.

## Verification

Measured on 2026-12-22 in the `verify.container` image:
Chromium 159.0.8154.112 (Arch package),
Orca 51.2,
nested-wayland-session debug build,
2 CPUs and 2 GiB.

Failing catalog:
with the Chromium test command that passes only the `data:` URL,
the window title list showed `Untitled%20-%20Chromium` changing to `Orca%20Browser%20Page%20-%20Chromium`,
and the speech transcript held `Untitled%20-%20Chromium` and `Speak%20Target%20button`
but no `Orca%20Browser%20Page`.

Working catalog:
adding `--window-name=Orca Browser Page` to the same command
made Chromium's window map with `Orca%20Browser%20Page` as its initial title.
Orca then spoke `Orca Browser Page - Chromium` and `Speak Target button` in the same run.

## Verified workarounds

The Chromium test passes `--window-name=<page title>`
(`package/nested-wayland-session/cli/tests/orca_chromium_browser.rs`),
matching the initial window title Electron sets in its own test.
The page still loads from the `data:` URL with a blocking proxy,
and the focused button still has to arrive through Chromium's accessibility tree.

Tradeoff:
the window opens with the page title as its user title,
so the test checks the page title on the window before the document loads as well as the
focused control from the loaded page.

## What does not work

- Waiting for the title in the compositor's window list is not enough:
  Orca already spoke the initial `Untitled - Chromium` title and does not announce the new one.
- Increasing the session's first-focus delay would delay every screen reader application
  and still depend on page load timing.

## Upstream filing decision

Nothing to file upstream.
Chromium mapping its window before navigation commits is normal browser startup,
and Orca announcing the frame title once on activation is its documented behavior.
The six filing constraints fail at constraint 1 (not upstream's fault);
no draft is kept.
