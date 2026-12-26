# System Tray Two Rows

Stopgap pure-QML KDE Plasma 6.8 helper plasmoid that displays the panel
System Tray (`org.kde.plasma.systemtray`) in two rows on a 48px horizontal
panel without compiling C++ plugins or increasing panel height.

## Stopgap status and removal condition

This package is a temporary workaround for Plasma 6.8,
where `org.kde.plasma.systemtray` hardcodes `smallIconSize` to 22px
(`Kirigami.Units.iconSizes.smallMedium`) and requires at least 52px of usable
height (`floor(gridThickness / (22 + 4)) >= 2`) before wrapping to two rows.

Remove this package once Plasma 6.9 ships native tray row configuration:

```sh
pants --no-pantsd export-codegen //package/plasma/systemtray-two-rows:uninstall
```

## How it works

The widget (`org.monochromatic.plasma.systemtray-two-rows`) is placed on the
same horizontal panel as `org.kde.plasma.systemtray`:

- Sets `Plasmoid.status` to `PlasmaCore.Types.HiddenStatus`,
  so `org.kde.panel` hides its `AppletContainer` (0px width and 0px column spacing) outside Panel Edit Mode
  while keeping a removable icon handle visible in Panel Edit Mode.
- Discovers the sibling `org.kde.plasma.systemtray` item inside the panel's
  `GridLayout` and sets `Plasmoid.CanFillArea` on the tray alone,
  reclaiming its 16px thick vertical margins (48px total height,
  24px per row) without altering margins on Kickoff,
  Task Manager,
  or Digital Clock.
- Rebinds the tray's exported `visibleLayout` (`tasksGrid`) `cellHeight` and
  `implicitWidth` to two rows while keeping native 22px Breeze icons and
  respecting the tray's existing horizontal spacing setting.
- Restores the tray's original `constraintHints` and stock `rowsOrColumns`
  bindings when removed (`Component.onDestruction`).

## What it costs

Status:
unapproved and non-final.
Written by Claude on 2026-12-26;
no review by another vendor has read it.

Measured by the package's speed test on 2026-12-26 on a rented Google Cloud machine
(4 vCPUs,
8 GiB) with stand-in Plasma QML modules and a stand-in panel,
so the figures measure the helper's own code rather than plasmashell.

- The helper runs its code once when the panel loads:
the startup retry timer is stopped and no retry runs while the panel stands still.
Over 2000 ms after the tray had two rows,
a copy of the helper instrumented by the measurement run reported one run and zero retries.
- One fresh run of `applyTwoRowOverrides()` takes about 0.009 ms.
40000 repeated fresh runs took 354 to 360 ms of QML wall time in two measurement runs.
- Starting the QML runtime,
  loading the helper and reaching two rows took 25.3 to 31.1 ms of processor time,
1.03 to 1.07 times the same panel without the helper over five measured runs and the test runs.
The speed test holds that ratio to 2.
- The installer is a manual command,
  not part of the panel's startup:
its first install call took 2.6 ms of process CPU time and an idempotent repeat took 0.074 ms,
and a Node start of the built installer with one install call took 73 ms on the wall clock,
  the median of five runs.
Those figures used a stand-in for the `qdbus6` call to a running plasmashell;
the round trip to a real Plasma session was not measured.

Run the speed test with:

```sh
pants --no-pantsd export-codegen //package/plasma/systemtray-two-rows:test.unit
```

## Limits

- Depends on Plasma 6.8's internal panel layout (`child.applet`) and System Tray (`visibleLayout`,
  `autoSize`,
  `rowsOrColumns`) QML property names.
- Hardcoded to two rows on horizontal panels with no configuration UI.
- Leaves vertical panels and `scaleIconsToFit = true` unchanged.

## Install and uninstall

```sh
# Symlink into ~/.local/share/plasma/plasmoids and add to System Tray panels.
pants --no-pantsd export-codegen //package/plasma/systemtray-two-rows:install

# Remove from all panels and delete the symlink.
pants --no-pantsd export-codegen //package/plasma/systemtray-two-rows:uninstall
```
