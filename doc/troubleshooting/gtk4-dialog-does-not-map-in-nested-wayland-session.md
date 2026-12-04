# A GTK 4 dialog draws no window in nested-wayland-session: zenity 4.2.2 under GTK 4.24.2 and libadwaita 1.10 dies when the private Settings portal answers the deprecated Read one variant short, and a client with no private bus reaches the host session bus through gvfs and draws no window

Two separate causes keep a GTK 4 window out of a nested session,
 and both are on the
compositor's side.
The first is a wire-shape defect of this repository's private appearance portal:
 `org.freedesktop.portal.Settings.Read` answered one variant where
`xdg-desktop-portal` answers two,
 and libadwaita 1.10 unwraps two,
 so the client died before it created a single surface.
The second needs no private bus at all:
 a hosted client that inherits the host session bus
(the tool's documented behaviour without `--color-scheme`,
 `--accent-color`,
 `--notifications`,
 `--launcher-log` or `--accessibility`)
draws no window either,
 and there the client stays alive while gvfs logs that it fell back to that bus.

## Symptom

Three faces of one missing window.

A music-player end-to-end check that presses Ctrl+Shift+O,
 waits for the folder dialog to cover the player and compares screenshots,
 reports:

```txt
no dialog window covered the player (0 pixels differ)
```

In a session whose only client is a zenity run that dies this way,
 the compositor's `windows`
command answers `ok 0` and `screenshot` writes the session's plain background,
 so no toplevel
exists to cover anything.

Run by hand in a headless session with `--color-scheme dark` (the same options the
end-to-end session uses),
 `zenity --file-selection --directory` exits 139 (SIGSEGV) about 2.7 s after
start and writes:

```txt
(zenity:...): GLib-CRITICAL **: ...: the GVariant format string 'v' has a type of 'v' but the given value has a type of 'u'
(zenity:...): GLib-CRITICAL **: ...: g_variant_get: assertion 'valid_format_string (format_string, TRUE, value)' failed
```

With `--accent-color` alone the same pair names `'(ddd)'` instead of `'u'`:
 whichever setting
the portal is asked for,
 the shape of the refusal is the same.

Run with no private-bus option,
 the same zenity stays alive,
 prints only gvfs warnings,
 and draws nothing:

```txt
(zenity:...): GVFS-WARNING **: ...: The peer-to-peer connection failed: Error when getting information for file
"/run/user/<uid>/nested-session/gvfsd": No such file or directory. Falling back to the session bus.
```

## Root cause

### The client dies before its surface becomes a window

The client's Wayland protocol log (`WAYLAND_DEBUG=1`) for the crashing run ends
 about 100 ms in.
It binds the registry's globals,
 binds `xdg_wm_base`,
 gets the pointer and the keyboard,
 and creates
one bare `wl_surface`;
 after that the log holds no `xdg_wm_base.get_xdg_surface`,
 no
`wl_shm.create_pool`,
 no `wl_buffer` and no `wl_surface.attach` or `wl_surface.commit`.
So nothing is wrong with the compositor's protocols,
 globals or buffer formats:
 the client dies
with a surface that is not yet a window,
 before any point of it belongs to anything.
The crash happens while the toolkit applies the desktop settings it read from the private bus.

### Cause 1: the deprecated Settings Read carried one variant, not two

`org.freedesktop.portal.Settings` has two read methods,
 and they answer differently.
Measured on this machine against the host's `xdg-desktop-portal` 1.22.1 with
`busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.Settings <method> ss org.freedesktop.appearance color-scheme`:

```txt
Read     v v u 1
ReadOne  v u 1
accent   Read: v v (ddd) 0.376471 0.376471 0.752941
```

`ReadAll` answers `a{sa{sv}}` with one variant per setting,
 which is inherent in the `sv`
type:
 `a{sa{sv}} 1 "org.freedesktop.appearance" 2 "color-scheme" u 1 "accent-color" (ddd) ...`.

The nested private appearance portal answered `Read` with a single variant,
 `v u 1`,
 the shape `ReadOne` uses.
libadwaita 1.10 reads the color scheme with the deprecated `Read` and unwraps twice
([`src/adw-settings-impl-portal.c` at libadwaita 1.10.0, lines 87-88](https://github.com/GNOME/libadwaita/blob/c9ab118612eee92324143783c4641c98eaded3f0/src/adw-settings-impl-portal.c#L87-L88)):

```c
  g_variant_get (ret, "(v)", &child);
  g_variant_get (child, "v", &child2);
```

In GLib's format strings an output `v` is the variant's **contents**,
 not the variant
([`glib/gvariant.c` at glib 2.90.2, line 5090](https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/glib/gvariant.c#L5090):
`case 'v': return g_variant_get_variant (value);`),
 and the `@` prefix is what yields the variant itself.
So the first line already gives the setting,
 and the second line
requires that setting to be a variant in turn.
Against the nested portal's single layer that second
call fails ([`glib/gvariant.c` at glib 2.90.2, line 4743](https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/glib/gvariant.c#L4743)
builds the `GLib-CRITICAL` quoted above),
 `child2` is
left unset,
 and libadwaita's next line reads it
(`g_variant_type_equal (g_variant_get_type (child2), out_type)`);
 the run that produced this doc's stack trace instead aborted at the critical,
 because it set
`G_DEBUG=fatal-criticals`,
 and the run without that variable died of SIGSEGV (exit 139).

A backtrace of the crash,
 taken with `gdb --batch -ex run -ex "bt 25"` and
`G_DEBUG=fatal-criticals`,
 names the frame that GLib was called from:

```txt
#3  0x00007ffff6bb0c18 in g_variant_get () from /usr/lib/libglib-2.0.so.0
#4  0x00007ffff7e75055 in ?? () from /usr/lib/libadwaita-1.so.0
#5  0x00007ffff7e5e312 in ?? () from /usr/lib/libadwaita-1.so.0
```

The music player's own notes record an earlier zenity run that wrote
`Failed to measure available space` and never exited.
Whether that line has this cause was not established
here,
and is left as an open question.

### Cause 2: with no private bus, gvfs sends the client to the host session bus and no window appears

The compositor starts a private `dbus-daemon` only when an option asks for one;
 otherwise the hosted
client keeps the address it inherited (the package README says so under
"Isolate dark and light appearance").

What is measured is that the session-bus address alone decides whether the window maps,
 and
that gvfs is the library complaining.
gvfs first tries a peer-to-peer connection to
`$XDG_RUNTIME_DIR/gvfsd`,
 which no daemon serves for the nested session,
 and then falls back to the
session bus it was given,
 which is the host's;
 the fallback is refused or answered by whichever bus
that address names.
The exact frame the client waits in was not traced,
 so this section claims the
trigger and the symptom,
 not the call stack.

The control is the same session with the same client and a session-bus address that cannot
be connected at all:

```sh
# a dead address fails gvfs at once, and the window maps
PROBE_BUS=unix:path=/run/user/<uid>/nested-session/no-such-bus \
  monochromatic-nested-wayland-session --headless --socket ... -- zenity --file-selection --directory
# windows => ok 1 index=0 app-id=zenity title=zenity focused=true
```

gvfs also logs its own refusal when the bus has no gvfs daemon to start,
 which is what the
private bus gives a client,
 and the window maps then too:

```txt
org.gtk.vfs.MountTracker.listMountableInfo call failed: GDBus.Error:org.freedesktop.DBus.Error.ServiceUnknown:
The name org.gtk.vfs.Daemon was not provided by any .service files
```

### An earlier reading that was wrong

The first hypothesis was that `ReadAll`,
 not `Read`,
 was the offender,
 because GTK's Wayland
settings reader takes `ReadAll` and iterates `{sv}`
([`gdk/wayland/gdksettings-wayland.c` at GTK 4.24.2, lines 473-520](https://github.com/GNOME/gtk/blob/2938ffc815387baf7c7894dfe6e345fa35761eaf/gdk/wayland/gdksettings-wayland.c#L473-L520)).
`busctl` disproved it:
 the nested portal's `ReadAll` already answered
`a{sa{sv}}` with one variant per setting,
 which is what that iteration expects,
 and GTK's own
`Gdk-DEBUG` lines showed it applying portal settings from the host's real portal.
The defect was in the deprecated `Read` alone.

## Verification

Versions under test,
 all from the distribution's packages on this machine:
 `zenity` 4.2.2-1.1,
 `gtk4` 1:4.24.2-1.1,
 `libadwaita` 1:1.10.0-1.1,
 `glib2` 2.90.2-1.1,
 `xdg-desktop-portal` 1.22.1-2.1,
 and `monochromatic-nested-wayland-session` 0.6.3
(this branch's release build).

The harness is a headless nested session whose only client is zenity,
 with the compositor's
control socket in a short private runtime directory (a Unix socket path cannot hold the
run's own scratch path):

```sh
# the appearance options are the ones the music player's dialog session passes
monochromatic-nested-wayland-session --headless --socket "$RUNTIME/control.sock" \
  --size 800x600 --color-scheme dark --accent-color 3B82F6 -- zenity --file-selection --directory
# then, over the control socket:
printf 'windows\nscreenshot %s/shot.png\nquit\n' "$EVIDENCE" | nc -U "$RUNTIME/control.sock"
```

Catalogs,
 each run as the only client of its session:

- Fails:
  no private bus (the inherited host bus),
  `windows` answers `ok 0`,
  the screenshot is the empty background,
  and zenity logs the gvfs fallback.
- Fails,
  before the fix:
  `--color-scheme dark` and `--accent-color <RRGGBB>`,
  zenity exits 139 with the two `GLib-CRITICAL` lines,
  `windows` answers `ok 0`.
- Works,
  after the fix:
  `--color-scheme dark --accent-color 3B82F6`,
  `windows` answers `ok 1 index=0 app-id=zenity title=zenity focused=true`,
  the screenshot holds the rendered file chooser (449 distinct colours over 800x600),
  and no `GLib-CRITICAL` line appears.
- Works:
  `--launcher-log` (a private bus with no Settings portal,
  so GTK's portal call fails with
  `ServiceUnknown` and it falls back to GSettings),
  and any session whose session-bus address cannot be connected.

The portal's own wire shapes after the fix,
 read with `busctl --address="$PRIVATE_BUS" call ...`:

```txt
Read color-scheme      v v u 1
Read accent-color      v v (ddd) 0.231373 0.509804 0.964706
ReadOne color-scheme   v u 1
ReadAll                a{sa{sv}} 1 "org.freedesktop.appearance" 2 "color-scheme" u 1 ...
```

## Verified workarounds

The landed fix is in `package/nested-wayland-session/cli/src/appearance_portal.rs`:
 the deprecated
`Read` wraps the setting in a second variant (`Variant::Variant(Box::new(setting_value))`),
 and `ReadOne`,
 `ReadAll` and the `SettingChanged` signal stay as they were.

Tradeoffs,
stated:

- Slint 1.19.1 reads the color scheme through `ReadOne`
  (`i-slint-backend-winit-1.19.1/xdg_desktop_settings.rs`,
  `read_setting`),
  and that method keeps the single layer,
  so a client that never calls the deprecated method sees no change.
- The second variant is what `xdg-desktop-portal` itself sends,
  so a client written against a real desktop sees the shape it expects instead of a
  deviation.
- gvfs and the host bus are untouched:
  the inheritance stays as the package README documents it,
  and a session that wants a GTK
  dialog should pass one of the private-bus options,
  which is what every music-player end-to-end session does.

The regression test is `appearance_portal::tests::deprecated_read_wraps_the_setting_in_a_second_variant`
in `package/nested-wayland-session/cli/src/appearance_portal_tests.rs`.
It fails without the fix (`Read` answered `OwnedVariant(U32(1))` where one wrapper was
expected) and passes with it.

## What does not work

- Serving the host's portals:
  the private bus has no service directories and no includes,
  and the package serves a stand-in on purpose,
  so a client's `FileChooser` call must keep failing there.
- Treating this as a compositor protocol gap:
  the client creates a bare `wl_surface` and then stops,
  without
  `get_xdg_surface`,
  a buffer pool,
  an attach or a commit,
  so no global,
  buffer format or
  configure is involved.
- Removing the inherited session bus from a hosted client when no private-bus option is
  given:
  it would fix the gvfs block,
  but the package documents that inheritance and a test asserts it
  (`child_environment_without_override_keeps_session_bus_inherited`),
  so it is a design question for the owner,
  not a repair.

## Upstream filing decision

Nothing is filed.
 The six checks,
 walked:

1.  Is it upstream's fault?
   No.
   `xdg-desktop-portal` and libadwaita agree with each other,
   and this
   repository's portal was the deviation.
   The gvfs block is gvfs behaving as designed on a bus
   whose daemons belong to another session.
2.  Can upstream fix it?
   Not applicable:
    there is nothing for upstream to fix.
3.  Are they supporting this use case?
   `Read`'s second variant is what both projects ship today,
   and libadwaita's double unwrap
   is written for it.
4.  Would the repo welcome our contribution?
   Not reached:
    the defect is ours.
5.  Will they likely fix it?
   Not reached.
6.  Have we prototyped a minimal fix?
   The fix is landed and tested in this repository.

No duplicate search or trust-system search was needed because no filing is proposed.
