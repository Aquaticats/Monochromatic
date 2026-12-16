# Slint 1.19.1 shows the default light palette on the first frame when the settings portal answers after 500 ms

## Symptom

On a dark desktop,
a Slint 1.19.1 application maps its first window with a white background,
then flips to the dark palette when the `org.freedesktop.portal.Settings` color-scheme answer arrives.
In `package/browser-selector/desktop-app`,
issue 6449 reported a white flash while the SSD answered slowly.
With the stand-in portal answering the first `ReadOne` color-scheme call 2 seconds late,
the picker showed 70 white frames at 60 fps
(background RGB 250,250,250,
text pixels 85,85,85),
then 123 dark frames (background RGB 28,28,28,
text pixels 194,194,194).
With a fast portal answering dark,
the same build recorded no white frame.

## Root cause

The winit backend's desktop-settings watcher holds the first windows while its initial portal reads run,
but releases them after a fixed `500ms` timer even when the portal has not answered.
The deciding source is
[`internal/backends/winit/xdg_desktop_settings.rs`](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/xdg_desktop_settings.rs#L15-L17)
at tag `v1.19.1`
(commit `5d235f5fbf237c74d18c1c6af4dd1821fe46acd0`):

```rust
// internal/backends/winit/xdg_desktop_settings.rs:15-17
/// How long the first windows wait for the appearance query before mapping with
/// defaults. Keep it above portal activation time; a missing portal fails fast.
const APPEARANCE_QUERY_TIMEOUT: Duration = Duration::from_millis(500);
```

`spawn()` sets `appearance_pending` before the asynchronous watcher starts:

```rust
// internal/backends/winit/xdg_desktop_settings.rs:301-309
/// Starts the portal watcher and the timeout that releases the first windows if
/// the portal is slow or missing. Returns the task so the backend can abort it.
pub(crate) fn spawn(
    shared_data: &Rc<SharedBackendData>,
    ctx: &SlintContextWeak,
) -> Option<i_slint_core::future::JoinHandle<()>> {
    let strong_ctx = ctx.upgrade().expect("spawn is called while the SlintContext is still alive");
    // Hold back the first windows until the query applies the real appearance.
    shared_data.desktop_settings.appearance_pending.set(true);
```

`watch()` arms one single-shot timer that clears the flag without reading any setting:

```rust
// internal/backends/winit/xdg_desktop_settings.rs:238-245
    // Safety net: create the windows anyway if the portal never answers.
    // After the timer fires, the event loop returns to `about_to_wait`,
    // which then creates any pending inactive windows.
    {
        let shared_weak = shared_data_weak.clone();
        i_slint_core::timers::Timer::single_shot(APPEARANCE_QUERY_TIMEOUT, move || {
            finish_appearance_query(&shared_weak);
        });
    }
```

The event loop skips creating inactive windows while the flag is set,
and creates them as soon as the timer clears it:

```rust
// internal/backends/winit/lib.rs:660-665
        // Wait for the appearance query so windows aren't shown with default colors;
        // the next `about_to_wait` retries once it clears.
        #[cfg(xdg_desktop_settings)]
        if self.desktop_settings.is_appearance_pending() {
            return Ok(());
        }
```

Meanwhile the portal read awaits a slow answer
and only applies the scheme after it returns:

```rust
// internal/backends/winit/xdg_desktop_settings.rs:262-265
    read_all_settings(&settings_proxy, &cx).await;

    // The appearance is known now, so the first windows can be created and shown.
    finish_appearance_query(shared_data_weak);
```

So a portal answer later than `500ms` races the timer:
the timer clears `appearance_pending`,
the window maps while the context still holds `ColorScheme::Unknown`
and the Fluent style paints its default light palette,
then the late answer applies dark through `apply_color_scheme_value`.
The comment at line 238 calls the timer a safety net for a portal that never answers,
but it also releases the first window before any answer exists,
which is the white flash.

An earlier reading in [`slint-nested-color-scheme-portal.md`](slint-nested-color-scheme-portal.md)
said the timeout makes a slow portal delay the first frame rather than flash a default theme.
The 60 fps recording above disproved it:
the first shown frame arrived at the timer,
not when the portal answered,
and carried RGB 250,250,250 on the dark desktop.

## Verification

Version under test:

- `i-slint-backend-winit` 1.19.1,
  checksum `2d170c0918bd38f3afd3dcced2056f8741b8652867ab2554d58a47ad870eab09`.
- `slint` 1.19.1,
  checksum `1c513481458768be8e3521948c1d00d3b90b6a56df93790a77773c69cbda1a60`.
- Upstream tag `v1.19.1` at commit `5d235f5fbf237c74d18c1c6af4dd1821fe46acd0`;
  `xdg_desktop_settings.rs` from the tag matches the cargo registry copy byte for byte.
- Worktree commits `6316534985` (workaround),
  `310d1c79cf` (boundary test),
  and `07ceff6e67` (lint fix).

The regression harness is `package/browser-selector/desktop-app/tests/wayland_boundary.rs`,
run with:

```sh
mise run //package/browser-selector/desktop-app:test:wayland
```

It starts a private session bus,
owns `org.freedesktop.portal.Desktop`,
delays only the first `ReadOne` color-scheme call by 1.5 seconds,
and answers dark.
It drives the release picker inside `package/nested-wayland-session/cli --headless`,
records 60 fps BMP frames,
and asserts the first non-clear frame is dark and no light frame appears later.

### Passing cases

- Fixed browser selector,
  delayed portal:
  the 400x300 recording captured 340 frames,
  clear until frame 147
  (60 fps,
  about 2.45 seconds of startup delay),
  then dark frames only;
  0 white frames.
  The boundary test passed:
  `1 test run: 1 passed, 0 skipped`.
- Fixed browser selector,
  fast portal:
  120 frames,
  clear until frame 55,
  then dark;
  0 white frames.
- Upstream prototype on the unmodified tag:
  264 frames,
  clear until frame 71,
  70 white frames (frames 71 to 140),
  then dark from frame 141.
  The same probe on the patched clone recorded 335 frames,
  clear until frame 142,
  then dark;
  0 white frames.
- Slow stand-ins for `fc-match`,
  `gsettings`,
  and `dbus-send` alone each produced 0 white frames;
  their runs only delayed the picker.
  This isolated the portal `ReadOne` color-scheme answer as the call that matters.

### Failing cases

- Unmodified browser selector,
  delayed portal:
  263 frames,
  clear frames 0 to 69,
  70 white frames (70 to 139),
  then dark from frame 140.
- Boundary test against the unmodified browser selector:
  `the first shown frame ... carried a light ground [250, 250, 250]`,
  `1 test run: 1 failed, 0 skipped`.
- The full logs and measurements are in `~/temp/agent/the-browser-selector-never-flashes-white-scratch/keep/`.

## Verified workarounds

### Consumer-side workaround in the browser selector

`package/browser-selector/desktop-app/src/appearance.rs`
reads `org.freedesktop.appearance` `color-scheme` through `ReadOne`,
falls back to `Read` on `UnknownMethod`,
and accepts either variant wrapping.
`main.rs` applies the result to the Slint context with
`slint::private_unstable_api::ensure_context()?.set_color_scheme(...)`
before `Picker::new()`,
with no timeout on the synchronous portal call.
Slint's later watcher still runs,
but the context already holds dark or light when the window maps.

Tradeoffs:

- A portal that never answers holds startup forever;
  the window is not shown rather than shown in a wrong palette,
  matching the issue's "or not be shown before it can".
- The consumer calls `slint::private_unstable_api::ensure_context`;
  a Slint upgrade may rename it and fail the build,
  which is caught at compile time.
- The fix covers only this application;
  other Slint 1.19.1 applications remain exposed.

### Upstream prototype

Removing the single-shot timer and the now-unused `APPEARANCE_QUERY_TIMEOUT`
makes the first window wait until `watch()` finishes its initial reads or the portal is unavailable.
The patch is in [browser-selector-white-flash-before-color-scheme.patch](browser-selector-white-flash-before-color-scheme.patch);
the verification command and both probe results are under Verification.

Tradeoffs:

- A hung portal delays the first window indefinitely;
  the current timeout was added as a safety net for that case.
  The tradeoff is the same as the consumer workaround.
- The change alters shared startup timing for every winit Slint application,
  not only the picker.

## What does not work

- Delaying `fc-match`,
  `gsettings`,
  or `dbus-send` alone.
  The picker waits for those bounded startup probes,
  but none of them carries the color scheme;
  each run recorded 0 white frames.
- Treating the 500 ms timeout as a safe fallback.
  The timer clears the pending flag at 500 ms and maps the window with the default light palette,
  which is the measured failure.
- Waiting for the portal without setting the Slint context scheme.
  The window maps at the timer,
  after the portal has answered or before it,
  and the queued late answer still paints the wrong first frame if the context is not preset.
- Overriding the picker to a fixed dark palette.
  The desktop appearance must be followed at startup and when it changes,
  not replaced.

## Upstream filing decision

`.out-of-scope/` was checked and has no Slint or xdg-desktop-portal entry.

Searches run on 2026-12-15 against `slint-ui/slint`:

- `gh search issues --state open` and `--state closed` for `color scheme portal timeout`,
  `APPEARANCE_QUERY_TIMEOUT`,
  `default theme flash`,
  and `xdg portal appearance timeout`:
  no results.
- The same searches with `white flash` returned only open issue 2254,
  "Windows:
  Slow start and white window",
  which is about Windows OpenGL startup in `GLWindow::show`,
  not the xdg settings portal;
  it is not a duplicate.
- `gh search prs --state open` for `appearance color scheme`,
  `xdg_desktop_settings`,
  and `white flash`:
  no results.
- `gh search issues` for `vouch` and `blocklist`,
  and `gh search code` for `VOUCHED`:
  no results.
- The default branch still contains `APPEARANCE_QUERY_TIMEOUT` at line 17
  and the timer at line 243 as of 2026-12-15;
  recent commits to `xdg_desktop_settings.rs` do not change the timeout.
- `.github/ISSUE_TEMPLATE/1-bug-report.yaml` requires Bug Description,
  Environment Details,
  and the environment fields;
  `.github/pull_request_template.md` asks for a test and a `Fixes #xxx` or `Closes #xxx` reference.
- `.github/workflows/issue_triage.yaml` adds `need triaging` to new outside issues;
  no auto-close or trust-list workflow was found.

The six constraints:

1. Upstream's fault:
   yes.
   The timeout intentionally clears `appearance_pending` without an answer,
   and the backend then maps the window with the default palette.
2. Upstream can fix it:
   yes.
   The prototype removes the timer and passes the delayed-portal probe;
   the remaining limitation is a hung portal,
   a design choice upstream can make.
3. Supported use case:
   yes.
   The source comment says the flag avoids showing windows with default colors,
   and the backend tests appearance at startup and on `SettingChanged`.
4. Contribution welcome:
   yes.
   `CONTRIBUTING.md` says "Please feel welcome to open GitHub issues or pull requests"
   and points AI coding assistants to `AGENTS.md`;
   the bug template is present and no ban on AI-assisted reports was found.
5. Likely to be fixed:
   no contrary signal.
   The timeout was armed deliberately in commit `471f70462f` as a safety net,
   so upstream may prefer a different tradeoff,
   but no maintainer has declined a comparable fix.
6. Prototype:
   done in a disposable clone at tag `v1.19.1`;
   the patch is recorded beside this file,
   failed pre-patch (70 white frames),
   and passed post-patch (0 white frames).

Do not file as-is:
the draft is kept for the repository owner's decision.
Filing would put the poster's account in front of strangers,
and checking the live tracker and trust list again is the filer's task.

~~~md
Title: winit: first window maps with default light palette when the XDG settings portal answers after 500 ms

Slint 1.19.1,
winit backend,
Linux Wayland/X11 with `org.freedesktop.portal.Desktop` answering slowly.
`APPEARANCE_QUERY_TIMEOUT` clears `appearance_pending` after 500 ms and maps the first window while
`ColorScheme` is still unknown, so a dark desktop sees a white first frame until `ReadOne` returns.

Reproduction: run any winit application using `Palette.background` behind a delayed settings portal.
With the initial `ReadOne(org.freedesktop.appearance, color-scheme)` delayed 2 seconds and returning
dark, the unmodified tag records 70 white frames at 60 fps and then flips dark;
removing the timer records 0 white frames and a dark first frame.
The prototype diff is in [browser-selector-white-flash-before-color-scheme.patch](browser-selector-white-flash-before-color-scheme.patch).

Expected: the window either maps with the portal's dark scheme or stays unmapped until the answer.
Actual: the timer releases it with the default light palette.

Suggested fix: do not clear `appearance_pending` on a fixed timer;
finish the query on the initial read settling or on portal-unavailable errors, accepting that a
hung portal keeps the first window unmapped.
~~~

This draft is prepared with AI assistance;
source reading and the delayed-portal probe were run in this repository,
and the prototype passed against tag `v1.19.1`.
