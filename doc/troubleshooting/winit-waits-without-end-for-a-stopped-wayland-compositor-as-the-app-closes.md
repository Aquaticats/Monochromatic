# winit 0.30.13 never returns from its event loop when the Wayland compositor stops answering

## Symptom

The desktop music player was asked to quit by its media controls (`org.mpris.MediaPlayer2.Quit`)
while its compositor (sway,
stopped with `SIGSTOP`) answered nothing.
The process did not end within ten seconds,
in two runs out of two,
and audio went on playing.
No error was printed.
The media controls answered the call.

## Root cause

The window's thread leaves its event loop,
and `winit` then waits for the compositor once more before `run_on_demand` returns,
in
[`src/platform_impl/linux/wayland/event_loop/mod.rs`, lines 203 to 207](https://github.com/rust-windowing/winit/blob/e9809ef54b18499bb4f2cac945719ecc2a61061b/src/platform_impl/linux/wayland/event_loop/mod.rs#L203-L207):

```rust
// winit 0.30.13, src/platform_impl/linux/wayland/event_loop/mod.rs
// Applications aren't allowed to carry windows between separate
// `run_on_demand` calls but if they have only just dropped their
// windows we need to make sure those last requests are sent to the
// compositor.
let _ = self.roundtrip().map_err(EventLoopError::Os);
```

A round trip waits for the compositor's answer and has no time limit.
The stack of the window's thread,
taken with `gdb` half a second after the quit:
`main`,
Slint's `run_event_loop`,
`run_on_demand`,
`EventLoop::roundtrip`,
`EventQueue::blocking_dispatch`,
`wayland_client::conn::blocking_read`,
`poll`.

The player bounds the rest of its close by a timer armed after `app.run()` returns,
so the timer was never armed.
Before the quit,
with the compositor already stopped,
the same thread sat idle in the event loop.
An earlier guess that drawing a frame (`eglSwapBuffers`) blocked it was wrong.

## Verification

- `winit` 0.30.13 as in the desktop app's `Cargo.lock`,
  Slint 1.19.1.
- sway on Ubuntu 24.04 with `WLR_BACKENDS=headless` and `WLR_RENDERER=pixman`,
  in a container of its own,
  the player in another;
  on a rented machine.
- Play a file,
  run `pkill -STOP -x sway`,
  then call `Quit` on the player's media controls with `gdbus`.

Fails without the workaround:
the process is still running ten seconds after `Quit`.
Works with it:
the process ends 2.0 to 2.1 seconds after `Quit`.
With the compositor running,
a quit ends the process within 0.11 seconds.

## Verified workaround

A media control's quit starts a thread that waits `WINDOW_LEAVE_WAIT` (two seconds).
When the window has not left its event loop by then,
that thread saves the session through the engine and ends the process
(`EngineQuit::end_unless_the_window_leaves` in `package/music-player/desktop-app/src/engine_quit_from_any_thread.rs`).

Tradeoffs:

- The notifiers are not shut down and a move to the trash in progress is not waited for.
- It covers the media controls' quit only.
  A compositor that stops just after Ctrl+Q or the close button still leaves the process running.

## What does not work

Arming the process's deadline after `app.run()` returns,
as the player already did:
`run()` is what does not return.

## Upstream filing decision

Do not file.
No `.out-of-scope/` entry was looked up for `winit`,
and nothing is drafted.

1. Upstream's fault:
   not shown.
   A Wayland client that waits for a compositor which answers nothing is ordinary client behaviour.
2. Can upstream fix it:
   yes,
   by bounding the last round trip.
3. Use case supported:
   a hung compositor is not one `winit` describes.
4. Contributions welcome:
   not checked.
5. Likely to be fixed:
   unknown.
   `winit-wayland/src/event_loop/mod.rs` at commit `367310141f04` of `master` still ends with the same round trip.
   `gh search issues` for `run_on_demand roundtrip hang` and `exit hangs compositor frozen wayland`,
   and `gh search prs` for `run_on_demand roundtrip`,
   returned nothing on 2026-12-25.
6. Prototype:
   none.

Because the first does not hold,
no prototype was made.
The permalink's lines were read through `gh api`;
the link was not opened in a browser.
