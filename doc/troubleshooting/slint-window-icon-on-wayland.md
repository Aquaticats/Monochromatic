# Slint's `Window.icon` shows nothing on Wayland

Checked on 2026-12-25 with Slint 1.19.1 and winit 0.30.13,
in `package/system-monitor/app`.

## Symptom

A Slint window with `icon: @image-url("...")` has its icon on X11.
On Wayland the title bar and the task list of KDE Plasma show the icon for unknown programs.

## Cause

`i-slint-backend-winit` hands the image to winit's `Window::set_window_icon`
(`winitwindowadapter.rs`).
winit's Wayland version of that function is empty
(`src/platform_impl/linux/wayland/window/mod.rs:433`):

```rust
pub(crate) fn set_window_icon(&self, _window_icon: Option<PlatformIcon>) {}
```

Its documentation says so too:
"iOS / Android / Web / Wayland / macOS / Orbital:
Unsupported."
A Wayland desktop takes the icon from the menu entry whose file name is the window's app id.

## What works

- Give the window an app id with `slint::set_xdg_app_id("monochromatic.system-monitor")` before the window opens.
- Install a menu entry with the same name and an `Icon=` line:
  `~/.local/share/applications/monochromatic.system-monitor.desktop`.

A program that is started from its build folder has no menu entry,
so it keeps the icon for unknown programs.
That is no fault of the program.

## Not tried

The protocol `xdg-toplevel-icon-v1` lets a program hand over its icon without a menu entry.
winit 0.30.13 does not speak it.
