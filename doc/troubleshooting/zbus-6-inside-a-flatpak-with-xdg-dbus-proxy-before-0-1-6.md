# zbus 6 reaches no session bus inside a Flatpak with xdg-dbus-proxy before 0.1.6

Seen on 2026-12-24 (UTC) with the desktop music player's Flatpak on Ubuntu 24.04
(flatpak 1.14.6,
xdg-dbus-proxy 0.1.5-1ubuntu0.3),
zbus 6.8.0.

## Symptom

Every session bus connection the player makes itself fails:
`D-Bus handshake failed: Unexpected EOF during handshake`,
with `Invalid message header read` from the proxy on standard error.
The keyring,
notifications,
taskbar progress and the priority request are all lost.
The same binary built natively connects,
and so does the folder chooser,
which goes through zbus 5.
On Fedora 43 (flatpak 1.16.6) the player's own connections worked.

## Cause

zbus 6 pipelines the whole handshake,
`Hello` included,
and dropped its workarounds for xdg-dbus-proxy
(zbus `CHANGELOG.md`:
"Pipeline the whole client-side handshake",
"Drop the xdg-dbus-proxy workarounds").
A proxy before 0.1.6 takes what follows `BEGIN` as a message
when it arrives before the proxy has answered:
described with the same words in
[TypeWhisper pull request 54](https://github.com/TypeWhisper/typewhisper-linux/pull/54).

## Workaround

The Flatpak build patches the vendored zbus to send `BEGIN` and `Hello` after the replies:
`package/music-player/desktop-app/flatpak/zbus-6-send-begin-after-the-replies.patch`.
Native builds are unchanged.
The patch names no version and goes into whichever zbus 6 the lock file has.
When zbus changes the lines it touches,
the test `src/flatpak_patch_of_zbus_tests.rs` of the desktop app fails with the update,
before a release does.
zbus 6.9.0 has the same handshake as 6.8.0
(no difference in `src/connection/handshake/`),
so the patch is needed there too.
Remove it when no supported system has an xdg-dbus-proxy before 0.1.6,
or when zbus sends `BEGIN` late by itself.
