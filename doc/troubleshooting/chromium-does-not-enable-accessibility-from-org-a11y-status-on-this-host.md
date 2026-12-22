# Chromium 159 does not build its renderer accessibility tree without GNOME_ACCESSIBILITY or --force-renderer-accessibility on this host

## Symptom

In a `--screen-reader orca` session the private session bus serves
`org.a11y.Status` with both `IsEnabled` and `ScreenReaderEnabled` true.
Chromium 159 started with a fresh profile and no accessibility switch maps its window.
Orca speaks the window title `Orca Browser Page - Chromium`
but never speaks the focused `Speak Target` button.
`a11y` then answers:

```text
err the application did not answer its accessibility tree:
the application's accessibility tree read did not finish within 5s:
the deadline passed before the future completed
```

The same session with `GNOME_ACCESSIBILITY=1` set for the hosted browser
speaks both the title and `Speak Target button`,
and `a11y` returns the Chromium tree with the document and button.

## Root cause

Chromium's Linux ATK bridge reads environment switches first.
In the current Chromium source at commit
`5871b1d6b8ecf6aa2c29f716adc604151a06e612`,
`ui/accessibility/platform/atk_util_auralinux.cc` checks:

```cpp
// ui/accessibility/platform/atk_util_auralinux.cc:30-35
constexpr auto kAccessibilityEnabledVariables =
    std::to_array<base::cstring_view>({
        "ACCESSIBILITY_ENABLED",
        "GNOME_ACCESSIBILITY",
        "QT_ACCESSIBILITY",
    });
```

```cpp
// ui/accessibility/platform/atk_util_auralinux.cc:125-136
bool AtkUtilAuraLinux::ShouldEnableAccessibility() {
  // Check enabled/disabled accessibility based on env variable
  std::unique_ptr<base::Environment> env(base::Environment::Create());
  for (base::cstring_view variable : kAccessibilityEnabledVariables) {
    std::string enable_accessibility =
        env->GetVar(variable).value_or(std::string());
    if (enable_accessibility == "1")
      return true;
    if (enable_accessibility == "0") {
      return false;
    }
  }
```

The source then has a `USE_GIO` fallback querying
`org.a11y.Status` property `IsEnabled` on the session bus
(`atk_util_auralinux.cc:147-167`).
On this host's Chromium 159 package,
with the session's private `DBUS_SESSION_BUS_ADDRESS` and both status properties true,
the tree was still empty without the environment variable;
the environment check above is the path that enabled it in the measured A/B.
Whether this build omits `USE_GIO` or the fallback fails was not diagnosed further.

## Verification

Versions measured on 2026-12-22:
Chromium 159.0.8154.112 (Arch package),
Helium 0.23.4.1 (Chromium 159.0.8154.112),
Electron 44.11.2,
nested-wayland-session debug build.

Working catalog:
`GNOME_ACCESSIBILITY=1` alone (no Chromium flag) made Chromium speak
`Orca Browser Page - Chromium` and `Speak Target button`,
and `a11y` returned a 241-record tree with the document.
Electron 44 with `GNOME_ACCESSIBILITY=1` alone also spoke
`Orca Browser Page` and `Speak Target button`.
Helium also worked with `--force-renderer-accessibility` in place of the environment variable.

Failing catalog:
the same Chromium command without `GNOME_ACCESSIBILITY`,
`ACCESSIBILITY_ENABLED`,
or `--force-renderer-accessibility` spoke only the window title and failed the `a11y` read above.
The session's `org.a11y.Status` properties were true in both arms.

## Verified workarounds

For accessible sessions the session sets `GNOME_ACCESSIBILITY=1` and
`ACCESSIBILITY_ENABLED=1` in the hosted child environment
(`package/nested-wayland-session/cli/src/child.rs`)
whenever an accessibility bus address is passed,
and removes any inherited `NO_AT_BRIDGE`.

Tradeoff:
Chromium and Electron always build their renderer accessibility tree in an accessible session,
even when an ambient environment tried to disable it;
that is the intended behavior of a session hosting a screen reader.
A Chromium build that ignores the environment can still take
`--force-renderer-accessibility` from the user.

## What does not work

- Relying on the true `org.a11y.Status` properties alone on this Chromium build
  leaves the renderer tree absent and Orca silent about the focused control.
- Polling `a11y` early is not a substitute:
  the tree read timed out before the page exposed its content.

## Upstream filing decision

Nothing to file upstream yet.
Chromium's source already documents the environment check and has a D-Bus fallback;
this host's package did not enable the tree through the fallback,
and the reason was not traced to a Chromium defect.
The six filing constraints fail at constraint 1 (not proven upstream's fault);
no draft is kept.
