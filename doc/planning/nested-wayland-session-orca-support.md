# Orca support in the nested Wayland session

Status: design interview in progress; nothing here is accepted yet.
The request is to make the Orca screen reader work inside `monochromatic-nested-wayland-session`.

## Measured on 2026-12-22

Orca 51.2, `at-spi2-core` 2.62.2, headless session, release build of the session, disposable `HOME`,
speech output pointed at a socket that does not exist.

- With `--accessibility` alone, Orca cannot list applications:
  `Unknown interface 'org.a11y.atspi.Accessible'`.
- With `/usr/lib/at-spi-bus-launcher` on the private session bus,
  clients got the accessibility bus address `unix:abstract=` and could not connect.
  The cause is not diagnosed.
- With no `org.a11y.Bus` on the session bus, Orca raises
  `The name org.a11y.Bus was not provided by any .service files`.
- With `--accessibility`, a separate `dbus-daemon` using `/usr/share/defaults/at-spi2/accessibility.conf`,
  `AT_SPI_BUS_ADDRESS` set to it, and `/usr/lib/at-spi2-registryd` started explicitly,
  Orca starts, logs `SPEECH OUTPUT: 'Screen reader on.'`, and stops cleanly.
  Without the explicit start, no registry appeared on that bus.
- In that run Orca logged nothing about the `zenity` dialog.
  Inference, not tested: GTK asked `org.a11y.Bus` for the address and got the session's own stub.

## Keys

The installed `libatspi` refers to `org.freedesktop.a11y.KeyboardMonitor`,
which the session does not serve; no Orca shortcut has been pressed in the session.
KWin and Mutter serve it, and let only the owner of `org.gnome.Orca.KeyboardMonitor` call it
([description of both checks](https://linnemanlabs.com/posts/hello-my-name-is-orca/),
[KWin merge request](https://invent.kde.org/plasma/kwin/-/merge_requests/7300)).

## Adopted from precedent, open to veto

Orca, `at-spi2-core` and `dbus-daemon` come from the host and are found at run time,
as the session already does for `dbus-daemon`.

## What automated accessibility testers need (proposed, not accepted)

- Speech tied to the action that caused it: act, wait until Orca is quiet, read only the new utterances.
- Real keys: Orca shortcuts pressed through the session's `key` command, as a user presses them.
- An error when Orca or the app is not connected, so that silence is never read as a pass.
- Speech, accessibility tree and screenshot from one headless session that leaves the host alone.
- The Orca and `at-spi2-core` versions reported with results.

## Settled in the design interview on 2026-12-22

- The accessibility bus is a second private `dbus-daemon` with the system's `at-spi2-registryd`;
  `org.a11y.Bus` answers with its address.
- Speech is captured by a private `speech-dispatcher` with our own output module;
  tests assert only on that record.
- Orca's debug log is kept as a diagnostic file that nothing parses.
- Audible speech is opt-in and off by default:
  the module records each utterance, then passes it to the user's speech service.

- Testers drive Orca with real keys, through the session's `key` command and a compositor-served
  `org.freedesktop.a11y.KeyboardMonitor`, and with a command that calls Orca's D-Bus interface.
- `speech --since N --quiet-ms M` returns the utterances after sequence number `N`
  once nothing new has arrived for `M` milliseconds, or errors at a timeout.
- `--screen-reader orca` starts the buses, registry, speech server and Orca,
  and starts the hosted command only once Orca is ready; any failure is an error.
- Each session gets an empty temporary Orca home with default settings;
  an option loads a settings file.

## Proposed details, not yet reviewed with the owner

- `--screen-reader orca` implies `--accessibility`, and `a11y` reads the new accessibility bus.
- Only the owner of `org.gnome.Orca.KeyboardMonitor` may call `KeyboardMonitor`, as KWin and Mutter do;
  the bus is private to the session.
- Ready means: Orca owns its D-Bus names, the registry lists the app, and the speech module has connected.
- Orca or the registry exiting during a session makes later `speech` and command calls errors.
- Tests are Rust tests under nextest, in the package's container with Orca, `at-spi2-core`
  and `speech-dispatcher` installed; each no-false-pass error has a test that provokes it.
- The first release covers speech and keyboard; braille and the pointer interface
  (`org.freedesktop.a11y.PointerLocator`) are left out.

## Open risks

- **Orca has never spoken app content in the session.**
  With `AT_SPI_BUS_ADDRESS` set, a `zenity` dialog registers, shows as `active` with a focused button,
  and a Python AT-SPI listener receives focus events for `Tab` when Orca is not running.
  With Orca started first, the same listener and Orca receive none. The cause is unknown.
  This supersedes the inference under "Measured" that GTK had asked the session's stub.
  Finding the cause comes first in the build; the design is reopened if it cannot be fixed.
- Events from other toolkits (Slint through AccessKit, browsers) with a real registry are untested.
- The recording output module is untried.

## Precedent

[Guidepup](https://github.com/guidepup/guidepup/tree/main/src/linux/Orca) automates Orca on Linux (read 2026-12-22):
a private `speech-dispatcher` whose module sends each utterance to a socket,
Orca's `org.gnome.Orca1.Service` D-Bus interface for commands,
and AT-SPI `GenerateKeyboardEvent` under an X server for keys.
[AT Driver](https://w3c.github.io/at-driver/) is a W3C draft protocol for driving a screen reader
and receiving its speech as events.

## Not covered by the runs

Window focus, object events, keyboard handling, braille, and any audio.
