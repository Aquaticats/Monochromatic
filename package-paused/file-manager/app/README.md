# file-manager

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

Native cross-platform file manager.
The interaction model is Niri-like:
an infinite horizontal strip of columns,
each column stacking panes vertically.
Horizontal position is lineage depth;
vertical position accumulates the panes spawned from the previous column.
Single-click spawns a child pane in the next column and focuses it (a directory spawns a listing pane;
a file spawns a preview pane);
Enter activates the focused row the same way.
Panes are deduplicated by location and die only on explicit close.

The full product specification is `doc/planning/file-manager.md`.
This package reclaims the canonical,
function-named `package/file-manager/app/` path from an earlier Slint prototype;
the toolkit is now GTK4 (gtk4-rs),
chosen for native Wayland drag-and-drop on a pure
KWin session (see `doc/handover/file-manager-toolkit-exploration.md` for the decision and
`doc/handover/file-manager-gtk-build.md` for live build state).

## Why GTK4

Native OS drag-and-drop on a pure Wayland session (no XWayland) is a hard constraint.
GTK4's GDK implements drag-and-drop over `wl_data_device`;
the winit-based stacks (Slint,
and friends) do not,
and would need a hand-maintained protocol adapter plus a toolkit fork.
GTK4 also renders on the GPU,
tears down cleanly on every platform,
and keeps the UI in Rust with no separate markup language.

## Status

The interactive shell is built and verified on Linux:
a native Wayland window listing a real directory;
the fixed-canvas column strip that spawns a deduplicated child pane on single-click or Enter (Ctrl forces a duplicate),
with a per-pane close button and Left/Right column keyboard navigation;
off-thread image thumbnail decoding into a byte-bounded evicting cache for preview panes;
off-thread directory reading for listing panes,
where only the latest read for a still-open pane is shown;
and file drag-and-drop (a native inbound drop target,
native outbound drag on Wayland,
with Windows OLE and macOS AppKit shims for outbound elsewhere).
See `doc/handover/file-manager-gtk-build.md` for the build log and exactly what is verified versus still manual.

Deferred (designed,
not yet built):
session-restore persistence,
single-instance IPC,
`fff-core` search,
file operations with an inverse-operation undo stack,
native default-manager registration,
packaging,
assistive-technology semantics,
dragging file-list rows out,
and dropping into a directory as a real copy or move.

## Build and run

Run on the host with Pants (Cargo builds against the system GTK 4.22 via pkg-config):

```sh
# debug build, then run on native Wayland (GDK_BACKEND=wayland, never XWayland)
pants --no-pantsd export-codegen //package/file-manager/app:run
```

The package's other targets are defined in [`BUILD`](BUILD).

## Testing the built program

`pants --no-pantsd export-codegen //package/file-manager/app:test.wayland` starts the built
`monochromatic-file-manager` in the repository's nested Wayland compositor
(`package/nested-wayland-session/cli`),
headless and with software rendering,
so it opens no window on the desktop and needs no graphics card.
[The test](tests/the_built_file_manager_opens_on_the_start_folder_and_quits.rs)
gives the file manager a `HOME` of its own,
`FM_START_DIR` at a fixture folder and `FM_QUIT_MS`,
waits for its window
and expects exit status 0,
its start and quit lines
and no error line.
It sets `GDK_DISABLE=vulkan`,
because GTK's Vulkan renderer picks a graphics card itself.
The plain `test` task leaves this test out.
[The crate that starts a program in the compositor](../../nested-wayland-session/starting-a-program-in-a-test-rust/README.md)
is shared with the other window tests.

The host needs GTK 4's development files,
what the compositor's build needs (`pkg-config` finding `wayland-server`,
`xkbcommon` and `libdrm`),
and at run time Mesa's EGL with its software renderer and `dbus-daemon`.

## Speed

`test.wayland` also times the first window against the smallest GTK 4 window,
taking turns in one compositor,
and fails when the file manager's fastest turn takes more than 1.75 times the control's.
On 2026-12-25 on GitHub's runner it took 1.36 times (110.8 ms against 81.6 ms),
and against itself 1.00.

It counts what a start does to the files of the start folder until the first window:
each entry is looked at once and none is opened.

## Platform notes

- Linux (primary):
   native Wayland window and drag-and-drop,
   no workarounds.
- Windows:
   GTK builds via gvsbuild;
   the app sets `GDK_DEBUG=dcomp` in-process so the GL renderer uses the GPU,
   and outbound file drag uses a native Win32 OLE shim (GDK's Win32 drag source does not deliver files to Explorer).
- macOS:
   inbound drops recover the path with a URI-unescape (GDK's Quartz backend percent-encodes the URI scheme colon),
   and outbound file drag uses a native AppKit shim.
