# Browser Selector

A Slint picker for links and local web pages on Linux.
It opens one window per request.
The window waits for the desktop portal's color-scheme answer before it opens,
so a slow portal delays the picker instead of showing a white default frame.
Click a browser or profile to open the target.
Use the arrow keys and Enter to choose with the keyboard,
or Escape to close.

## Install and set the defaults

Builds use the system GIO 2.66 or newer and SQLite development libraries,
Rust,
and `pkg-config`.
Installation uses `update-desktop-database` from `desktop-file-utils`.

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:install
```

The install task also makes **Browser Selector** the default handler for every type its desktop entry declares
(`x-scheme-handler/http`,
`x-scheme-handler/https`,
`text/html` and `application/xhtml+xml`),
through `gio mime`,
which writes the `[Default Applications]` group of `~/.config/mimeapps.list` that KDE also reads.
Without a default for `text/html`,
KDE opened a local `.html` file in Calibre,
which declares that type too.
Uninstalling leaves those defaults in place;
pick another handler in KDE System Settings (**Default Applications** and **File Associations**) afterwards.

The install task copies the executable to `~/.local/bin/monochromatic-browser-selector` and
registers `monochromatic.browser-selector.desktop` under the XDG applications directory.
The executable accepts one HTTP URL,
HTTPS URL,
native file URI,
or local path.

## Browser profiles

Plain browser entries use the launchers registered with the desktop.
Automatic profile discovery covers the native Firefox,
Firefox ESR,
Firefox Developer Edition,
and Helium desktop launchers.
Profile choices use standard native desktop commands with a single URL field.
Firefox profiles come from `profiles.ini` and read-only SQLite group databases,
including groups outside the legacy index.
When several Firefox channels are installed,
a profile's compatibility metadata or its group's last-used installation determines which browser can open it.
Helium profiles come from `Local State`.
For Helium wrappers,
the picker keeps the launcher's fixed arguments before the profile flags and target.

## Uninstall

Choose replacement defaults in KDE System Settings,
then remove the installed files.

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:uninstall
```

## Moved from the old handover

From lines 41510 to 41515 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- **Dependency bumps in `package/browser-selector/desktop-app`** on the owner's "Look into the alert",
  "Bump windows too",
  "Bump rustix" and "Bump slint":
  `tar` 0.4.46 for Dependabot alert 85 (`d6809fccfa`),
  `windows-sys` back to 0.61.2 for five dependents and to 0.59.0 for `rustix` 0.38 (`7f3248ebcd`),
  `slint` and `slint-build` 1.19.0 with 45 packages (`7760586f8a`);
  `rustix` is already at its newest (1.1.6;
  0.38.44 is held by `winit` 0.30.13 under `slint` 1.19,
  and `winit` 0.31 is in beta).
  The package's `lint` task (clippy with `--deny warnings`,
  then `desktop-file-validate`) passes on `7760586f8a`.
