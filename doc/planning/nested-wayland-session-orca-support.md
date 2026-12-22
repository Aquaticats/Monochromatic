# Orca support in the nested Wayland session

Status:
design interview in progress;
nothing here is accepted yet.
The request is to make the Orca screen reader work inside `monochromatic-nested-wayland-session`.

## Measured on 2026-12-22

Orca 51.2,
`at-spi2-core` 2.62.2,
headless session,
release build of the session,
disposable `HOME`,
speech output pointed at a socket that does not exist.

- With `--accessibility` alone,
  Orca cannot list applications:
  `Unknown interface 'org.a11y.atspi.Accessible'`.
- With `/usr/lib/at-spi-bus-launcher` on the private session bus,
  clients got the accessibility bus address `unix:abstract=` and could not connect.
  The cause is not diagnosed.
- With no `org.a11y.Bus` on the session bus,
  Orca raises `The name org.a11y.Bus was not provided by any .service files`.
- With `--accessibility`,
  a separate `dbus-daemon` using `/usr/share/defaults/at-spi2/accessibility.conf`,
  `AT_SPI_BUS_ADDRESS` set to it,
  and `/usr/lib/at-spi2-registryd` started explicitly,
  Orca starts,
  logs `SPEECH OUTPUT: 'Screen reader on.'`,
  and stops cleanly.
  Without the explicit start,
  no registry appeared on that bus.
- In that run Orca logged nothing about the `zenity` dialog.
  Inference,
  not tested:
  GTK asked `org.a11y.Bus` for the address and got the session's own stub.

## Keys

The installed `libatspi` refers to `org.freedesktop.a11y.KeyboardMonitor`,
which the session does not serve;
no Orca shortcut has been pressed in the session.
KWin and Mutter serve it,
and let only the owner of `org.gnome.Orca.KeyboardMonitor` call it
([description of both checks](https://linnemanlabs.com/posts/hello-my-name-is-orca/),
[KWin merge request](https://invent.kde.org/plasma/kwin/-/merge_requests/7300)).

## Adopted from precedent, open to veto

Orca,
`at-spi2-core` and `dbus-daemon` come from the host and are found at run time,
as the session already does for `dbus-daemon`.

## What automated accessibility testers need (proposed, not accepted)

- Speech tied to the action that caused it:
  act,
  wait until Orca is quiet,
  read only the new utterances.
- Real keys:
  Orca shortcuts pressed through the session's `key` command,
  as a user presses them.
- An error when Orca or the app is not connected,
  so that silence is never read as a pass.
- Speech,
  accessibility tree and screenshot from one headless session that leaves the host alone.
- The Orca and `at-spi2-core` versions reported with results.

## Settled in the design interview on 2026-12-22

- The accessibility bus is a second private `dbus-daemon` with the system's `at-spi2-registryd`;
  `org.a11y.Bus` answers with its address.
- Speech is captured by a private `speech-dispatcher` with our own output module;
  tests assert only on that record.
- Orca's debug log is kept as a diagnostic file that nothing parses.
- Audible speech is opt-in and off by default:
  the module records each utterance,
  then passes it to the user's speech service.

- Testers drive Orca with real keys,
  through the session's `key` command and a compositor-served
  `org.freedesktop.a11y.KeyboardMonitor`,
  and with a command that calls Orca's D-Bus interface.
- `speech --since N --quiet-ms M` returns the utterances after sequence number `N`
  once nothing new has arrived for `M` milliseconds,
  or errors at a timeout.
- `--screen-reader orca` starts the buses,
  registry,
  speech server and Orca,
  and starts the hosted command only once Orca is ready;
  any failure is an error.
- Each session gets an empty temporary Orca home with default settings;
  an option loads a settings file.

## Feasibility, measured on 2026-12-22

With the separate accessibility bus,
`at-spi2-registryd` and `AT_SPI_BUS_ADDRESS` set,
Orca 51.2 spoke app content from a `zenity` dialog:
`No button`,
`N`,
`Alt+N` after one `Tab` and `Yes button`,
`Y`,
`Alt+Y` after the next.

This retracts an earlier reading in this interview that a running Orca stops focus events:
in a run with the same environment for both arms,
the arm with Orca got the events and the arm without got none.

### Focus events explained and fixed on 2026-12-22

The cause was in this package's `new_toplevel` handler,
not in GTK or Orca.
`new_toplevel` called `crate::focus::focus_surface` when the client created `xdg_toplevel`,
before the client's first commit made `handle_commit` send the initial configure.
The server therefore queued `wl_keyboard.enter` before the initial configure.
GTK 4 turns `wl_keyboard.enter` into a focus-in event and sets the window active from it;
before the fix that event could be dispatched while the surface had not received its initial configure,
so `gtk_window_handle_focus` never set `is-active` or a focused widget.
The race was whether the client dispatched the keyboard enter before it processed the configure,
which explains why the failure was intermittent and why an unrelated Orca startup changed the outcome.

The probe ran a `zenity --question` dialog in a headless `--accessibility` session,
with a private `at-spi2-registryd` and a listener for `object:state-changed:focused` and `object:state-changed:active`.

- Before the fix,
  the dialog tree had `modal,sensitive,showing,visible` with no `active` state,
  both buttons had no `focused` state,
  and the listener recorded `events []`.
  The client protocol log showed keyboard enter serial 1 and `xdg_surface.configure` serial 2,
  so the keyboard focus serial was allocated before the configure serial.
- After the fix,
  the same probe and dialog tree had `active,modal,sensitive,showing,visible`,
  the Yes button had `focused`,
  and the listener recorded six events,
  including `object:state-changed:active` for the dialog
  and `object:state-changed:focused` for Yes and No.
  The client protocol log showed `xdg_surface.configure` serial 1 and keyboard enter serial 2.

The fix moves first keyboard focus from `new_toplevel` into `handle_commit`,
after `send_configure`,
through `crate::focus::configure_then_focus`.
The unit test `first_configure_is_sent_before_keyboard_focus` checks the ordering helper.

With the focus fix and the session's own accessibility bus,
Orca 51.2 started inside `--headless --accessibility` announced `Question dialogue` when `zenity` opened,
then `Yes button`,
`No button` and `Yes button` as `Tab` moved.
No separate bus or registry was started by hand.

That run also showed `dbus-daemon` refusing replies at its built-in limit of 128 per connection:
the private bus configuration had left out the stock `<limit>` values.
With them restored,
the refusals are gone.

## Design details from the reviews

Reviewed on 2026-12-22 by `claude-fable-5-2` (same vendor,
a second pass)
and by `qwen4-max` through Pi (independent).

- The accessibility bus gets its own configuration with a private socket;
  the stock `accessibility.conf` listens in `/tmp`.
  `at-spi2-registryd` is started explicitly.
- The session keeps serving `org.a11y.Bus` and `org.a11y.Status`;
  its own `org.a11y.atspi.Registry` stub is retired,
  and `a11y` reads the new bus.
- `KeyboardMonitor`:
  name `org.freedesktop.a11y.Manager`,
  path `/org/freedesktop/a11y/Manager`,
  methods `WatchKeyboard`,
  `SetKeyGrabs`,
  `GrabKeyboard`,
  `UngrabKeyboard`,
  signal `KeyEvent` with signature `buuuq`;
  the caller owns `org.gnome.Orca.KeyboardMonitor`.
  The session also checks that the caller is the Orca it started.
- Orca 51 keeps settings in GSettings,
  so defaults and the override file are a per-session GSettings keyfile,
  with sound and braille off.
- Ready means Orca's event listeners are registered,
  not only that its D-Bus names exist.
  The app registering is a separate,
  later condition.
- A speech read waits a minimum time before it may report quiet,
  records interruptions,
  and errors at its timeout.
- The recording module must hold each message for a realistic time,
  or interruptions never show.
- Tests need a new runtime image;
  the package's `Containerfile` only builds.
- The GTK4 runtime test asserts a focused widget in a freshly opened dialog:
  the unit test for the configure-then-focus order checks only the helper,
  and does not fail if `new_toplevel` focuses early again.

## Settled after the reviews, 2026-12-22

- The first release must work with Slint,
  browsers and Electron,
  GTK4 and Qt apps.
- Orca runs in its own process namespace through `bubblewrap`,
  so its one-instance check does not see other sessions or a desktop Orca.
  Untested.
- An app that never registers on the accessibility bus makes speech commands fail after a deadline;
  a flag turns this into a queryable status.

- Browser tests cover Chromium and Firefox;
  Electron is covered as an app toolkit.
- Besides new lines on the control socket,
  the session serves the W3C
  [AT Driver](https://w3c.github.io/at-driver/) draft over WebSocket.

## Proposed in the confirmation round

- The AT Driver endpoint is off unless a flag names a port;
  it listens on `127.0.0.1` only,
  requires a random secret in the URL path,
  and refuses requests that carry a browser `Origin`.
- Build order:
  GTK4 with speech capture and the no-false-pass errors,
  then keys and commands,
  then Slint,
  Qt,
  Chromium,
  Firefox and Electron,
  then AT Driver.

## One-instance check

Orca refuses to start when `pgrep -u <uid> -x orca` finds another copy (`/usr/bin/orca`,
`other_orcas`),
which would limit parallel sessions and use beside a desktop Orca.
Each session's Orca runs in its own process namespace,
so the check finds only itself.
Two sessions at once were measured on 2026-12-22 and are in the real-Orca test.
The session itself searches the host for no Orca:
a host check added during implementation refused the second session.

## Found during implementation on 2026-12-22

- Orca imports `Gdk` and opens the nested Wayland display during startup,
  so the compositor event loop must run while waiting for Orca readiness;
  the hosted command is now queued and spawned by a startup timer once
  `GetRegisteredEvents` from Orca's registering connection is observed.
- GTK 4 emits the dialog active-state event before its accessibility object answers
  when keyboard focus arrives at the first buffer commit;
  Orca marks the event source dead,
  lowers its priority,
  and misses the window title.
  In screen reader sessions,
  first focus was first scheduled once per window,
  100 ms after its first buffer commit,
  and later the same day replaced by a wait for the named accessible toplevel with a
  one-second fallback bound;
  see
  [`doc/troubleshooting/gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md`](../troubleshooting/gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md).
- Orca 51 speaks SSML with its own `<mark name="0:3"/>` index marks,
  which speech-dispatcher forwards to output modules;
  the recording module now removes every `<mark name="..."/>` tag;
  see
  [`doc/troubleshooting/orca-ssml-index-marks-remain-in-recorded-speech.md`](../troubleshooting/orca-ssml-index-marks-remain-in-recorded-speech.md).
- Inside a rootless podman container on kernel 7.3.9,
  bubblewrap `--unshare-user --unshare-pid --proc /proc` is refused with
  `VFS: Mount too revealing.`;
  the session probes that mount and otherwise keeps `--unshare-user` and `--unshare-pid`
  without a private `/proc`;
  see
  [`doc/troubleshooting/bubblewrap-cannot-mount-proc-inside-a-rootless-container.md`](../troubleshooting/bubblewrap-cannot-mount-proc-inside-a-rootless-container.md).
- Slint and Qt 6 real-Orca tests run on 2026-12-22 with a Slint picker fixture derived from
  `package/browser-selector/desktop-app/ui/picker.slint` and a Qt Quick picker fixture derived from
  `package/file-manager/variant-qt/qml/main.qml`.
  Both fixtures expose their controls as accessible buttons with focusable `FocusScope`s or Qt buttons;
  Orca 51.2 speaks each window title,
  the focused control,
  and the following `Tab` moves;
  the accessibility tree shows the focused button on each step.
- Qt 6.12.1 answers `org.freedesktop.DBus.Properties.Get` for `org.a11y.atspi.Accessible.Name`
  but not `GetAll`;
  zbus's default property cache initializes through `GetAll`,
  so the session's `a11y` reader now builds its proxies with `CacheProperties::No`;
  see
  [`doc/troubleshooting/qt6-accessibility-properties-getall-hides-accessible-names.md`](../troubleshooting/qt6-accessibility-properties-getall-hides-accessible-names.md).
- Qt 6.12.1 takes an explicit `AT_SPI_BUS_ADDRESS` as enabling its AT-SPI bridge,
  so the hosted Qt child connects to the session's private accessibility bus without
  `QT_LINUX_ACCESSIBILITY_ALWAYS_ON`.
- On 2026-12-22 a local `data:` page in a real `--screen-reader orca` session worked with
  Chromium 159.0.8154.112 (and Helium 0.23.4.1,
  Chromium 159),
  Electron 44.11.2 and Firefox 162.0.1.
  Orca spoke `Orca Browser Page` and `Speak Target button` in all three.
  Chromium and Electron needed `GNOME_ACCESSIBILITY=1` for the renderer tree without a flag;
  with that environment `--force-renderer-accessibility` was not needed.
  Firefox needed no accessibility switch.
  The session now gives an accessible hosted client `GNOME_ACCESSIBILITY=1`,
  `ACCESSIBILITY_ENABLED=1` and removes `NO_AT_BRIDGE`;
  see
  [`doc/troubleshooting/chromium-does-not-enable-accessibility-from-org-a11y-status-on-this-host.md`](../troubleshooting/chromium-does-not-enable-accessibility-from-org-a11y-status-on-this-host.md).
- Orca 51.2 with automatic language switching on queries the voice list while speech is held,
  which the recording module dropped,
  so Chromium and Electron stalled after the title.
  The recording module now answers `LIST VOICES` during a hold,
  so the default Orca keyfile no longer disables automatic language switching;
  see
  [`doc/troubleshooting/orca-voice-list-request-during-speech-hold.md`](../troubleshooting/orca-voice-list-request-during-speech-hold.md).
- The host's Firefox AppArmor profile only allows profiles below `~/.mozilla` and `~/.config/mozilla`;
  the Firefox test uses a unique throwaway directory below `~/.config/mozilla` and removes it;
  see
  [`doc/troubleshooting/firefox-apparmor-denies-profiles-outside-mozilla-directories.md`](../troubleshooting/firefox-apparmor-denies-profiles-outside-mozilla-directories.md).
- The host's glycin AppArmor profile only allows its temporary image files under `/tmp`,
  so a `TMPDIR` elsewhere aborts GTK browsers with a permission denied error;
  the browser tests remove `TMPDIR` from the session environment;
  see
  [`doc/troubleshooting/glycin-apparmor-tmpdir-blocks-gtk-browser-icon-loading.md`](../troubleshooting/glycin-apparmor-tmpdir-blocks-gtk-browser-icon-loading.md).
- The browser tests are `tests/orca_chromium_browser.rs`,
  `tests/orca_firefox_browser.rs` and `tests/orca_electron_app.rs`,
  sharing `tests/orca_browser_support/mod.rs`;
  the `Containerfile` installs `chromium`,
  `firefox` and `electron44`.
  They were run on the host with the Arch Chromium package extracted into the agent scratch directory
  (the host has no installed `chromium` command).
- Chromium 159 in the container maps its window with `Untitled - Chromium` before the page title reaches the
  accessible frame name,
  and Orca 51.2 speaks the frame title once on activation and ignores the later name change.
  The Chromium test passes `--window-name=<page title>` so the window opens with the page title;
  see
  [`doc/troubleshooting/chromium-opens-window-before-page-title-reaches-orca.md`](../troubleshooting/chromium-opens-window-before-page-title-reaches-orca.md).
- With browser sessions,
  the test container's 2 GiB memory cap and 512-task process cap were too small for nextest's default concurrency:
  concurrent real-Orca tests peaked at 572 tasks on 2026-12-22,
  and Firefox failed to create a thread under 512.
  `verify.container` caps the test step at 8 GiB and 1024 processes,
  and the other container test targets at 1024 processes,
  instead of serializing tests;
  see
  [`doc/troubleshooting/firefox-thread-creation-fails-under-container-pids-limit.md`](../troubleshooting/firefox-thread-creation-fails-under-container-pids-limit.md).
- With automatic language switching restored,
  Orca splits an accessible name and role at the voice change between them,
  so the browser test harness joins adjacent speech records with `%20`
  while keeping the exact phrase assertions;
  see
  [`doc/troubleshooting/orca-automatic-language-switching-splits-a-name-and-role.md`](../troubleshooting/orca-automatic-language-switching-splits-a-name-and-role.md).
