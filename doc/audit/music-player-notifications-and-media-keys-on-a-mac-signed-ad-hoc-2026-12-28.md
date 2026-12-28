# Notifications and media keys of the player on a Mac, without an Apple developer account

This record was **written by Claude** on 2026-12-28.

The owner asked whether notifications on the Mac need a registered Apple developer.
They do not.
Until then our records said that notifications and media keys wait for a signature with such an account.

## How it was tried

On rented Macs of Namespace with macOS 27.3.1 (26C91),
never on the owner's.
Notification Center is switched off there
(`com.apple.notificationcenterui.agent`),
so the first run saw no question on the screen;
the later ones switched it on first.
"Allow" was pressed through the accessibility action of the question.
The programs of the trial are on the branch `ci/desktop-notification-tried-on-a-mac-with-a-free-signature`.

## A small app

An app of one file asks for the permission,
posts a notification and writes down what macOS answers.
It was built twice at the same place,
the second build signed anew,
as an update is
([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52244947641)).

- Signed ad hoc (`codesign --sign -`),
  as our releases are:
  the first build was "not asked yet",
  macOS showed the question,
  after "Allow" the notification appeared.
  The second build,
  whose signature has another hash,
  was "allowed" from the start and its notification appeared without a question.
- Signed with a certificate made for the trial:
  the same.
- When nobody answered the question,
  the next start found "denied" and got `UNErrorDomain` code 1
  ("Notifications are not allowed for this application").
  That is also what others report as a refusal without a question.

## The released player

0.2.1-alpha.6 from its own disk image,
with three invented songs
([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52245465065)):

- It played the song it was started with,
  and macOS asked for the permission.
- A key event for play or pause,
  posted as a keyboard's is (`NSEventTypeSystemDefined`,
  subtype 8),
  paused it,
  a second one played on,
  and one for next started the next song.
- When the playing song was taken out of the folder,
  the notification "Track removed" appeared with
  "03 Paper Harbour.wav was removed from the folder,
  so playback stopped."
- The Dock and the notification showed an empty square for an icon:
  [the reason and its mend](../troubleshooting/png2icns-writes-pictures-macos-27-does-not-show.md).

## What it does not say

- No physical key was pressed,
  and the panel of Now Playing was not looked at.
- Buttons of a notification were not pressed,
  and the notification with a count while songs are measured was not seen.
- Without an account macOS still warns when the app is opened for the first time.
  That is what the account is for.
