# Slint 1.19.1 through AccessKit skips Window.Activated before its accessibility tree exists

## Symptom

A real-Orca session hosting `slint-viewer` can speak Orca's startup message
`Screen reader on.` and then never speak the Slint window title `Browser Selector`.
The control-socket speech read returns `ok 0` after the startup record,
so the test ends with:

```text
Error: expected speech did not arrive; transcript: Screen%20reader%20on.
; last answer: ok 0; session log: .../slint-picker-session.log
```

When the fault fires in one of our Slint programs,
a person hears no window title,
and in the push-check failures no focused control either,
so a window opens without saying which one it is.

This page is about one way to that silence.
The test `a_real_orca_speaks_a_slint_picker_and_its_focus_moves` failed with the same words
in push-check runs 51985617526 and 52003101050 on 2026-12-26,
and the second of them had the fix this page describes:
so those two runs have another cause,
which is not known yet.
In them Orca spoke neither the title nor the focused button,
where the probe of this page speaks the button.

A probe that gives Slint keyboard focus on its initial configure reproduces the missing activation directly:

```text
FAIL [  31.487s] monochromatic-nested-wayland-session::orca_screen_reader_slint a_real_orca_speaks_a_slint_picker_and_its_focus_moves
Error: expected speech did not arrive; transcript: Screen%20reader%20on.
Firefox%20button
; last answer: ok 0; session log: /work/target/tmp/nws-orca-slint-picker-514/slint-picker-session.log
```

In that probe Orca spoke the focused button but no title,
and its debug log had `object:state-changed:focused for [button: 'Firefox']` at `19:28:34.921383`
without any `window:activate` event for `Browser Selector`.

## Root cause

Slint maps a winit `Focused(true)` event to AccessKit's host-focus flag
before AccessKit has built the initial tree.
The code path is in Slint 1.19.1 commit `5d235f5fbf237c74d18c1c6af4dd1821fe46acd0`:

- [`internal/backends/winit/winitwindowadapter.rs` lines 1486 to 1490](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/winitwindowadapter.rs#L1486-L1490)
  feeds every window event to AccessKit before dispatching it to Slint:

```rust
        self.accesskit_adapter()
            .expect("internal error: accesskit adapter must exist when window exists")
            .borrow_mut()
            .process_event(winit_window, event);
```

- [`internal/backends/winit/winitwindowadapter.rs` lines 1539 to 1543](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/winitwindowadapter.rs#L1539-L1543)
  turns a focused event into `activation_changed(have_focus)`.
- In AccessKit `winit` 0.34.2 at commit `f3026222559c7f5f46d8f25cb7404de68eb149f0`,
  [`adapters/winit/src/platform_impl/unix.rs` lines 71 to 73](https://github.com/AccessKit/accesskit/blob/f3026222559c7f5f46d8f25cb7404de68eb149f0/adapters/winit/src/platform_impl/unix.rs#L71-L73)
  forwards that to `update_window_focus_state`.

- In AccessKit `unix` 0.24.1 at the same commit,
  [`adapters/unix/src/adapter.rs` lines 196 to 216](https://github.com/AccessKit/accesskit/blob/f3026222559c7f5f46d8f25cb7404de68eb149f0/adapters/unix/src/adapter.rs#L196-L216)
  keeps `is_window_focused` in the pending adapter state when the initial tree has not been requested yet:

```rust
            AdapterState::Pending {
                is_window_focused,
                root_window_bounds,
                action_handler,
            } => {
                let initial_state = update_factory();
                let r#impl = AdapterImpl::with_wrapped_action_handler(
                    self.id,
                    get_or_init_app_context(),
                    Callback::new(),
                    initial_state,
                    *is_window_focused,
                    *root_window_bounds,
                    Arc::clone(action_handler),
                );
```

- When Slint later handles `InitialTreeRequested`
  ([`internal/backends/winit/accesskit.rs` lines 111 to 119](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L111-L119)),
  `focus_node` checks `winit_window.has_focus()`
  ([`internal/backends/winit/accesskit.rs` lines 386 to 416](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L386-L416))
  and returns the focused button as the tree focus
  ([`internal/backends/winit/accesskit.rs` lines 678 to 683](https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/backends/winit/accesskit.rs#L678-L683)).
- AccessKit `atspi-common` 0.21.1 builds the tree with that already-true host focus:

```rust
        adapter.register_tree();
        if let Some(id) = focus_id {
            adapter.emit_object_event(id, ObjectEvent::StateChanged(State::Focused, true));
        }
```

That is [`adapters/atspi-common/src/adapter.rs` lines 437 to 440](https://github.com/AccessKit/accesskit/blob/f3026222559c7f5f46d8f25cb7404de68eb149f0/adapters/atspi-common/src/adapter.rs#L437-L440).
`window_activated` is emitted only from `focus_moved` when the focused node changes from `None` to `Some`
([`adapters/atspi-common/src/adapter.rs` lines 324 to 343](https://github.com/AccessKit/accesskit/blob/f3026222559c7f5f46d8f25cb7404de68eb149f0/adapters/atspi-common/src/adapter.rs#L324-L343)).
Because the initial tree is already host-focused,
no `None` to `Some` transition happens,
so no `org.a11y.atspi.Event.Window.Activate` signal is sent.

Orca 51.2 announces a window title from `window:activate` and its active-state handler;
its focused handler only sets the locus of focus and announces the focused control
([`src/orca/scripts/default.py` lines 729 to 755](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/scripts/default.py#L729-L755)).
The session log and Orca debug log in the passing run show the intended order:
`window:activate for [frame: 'Browser Selector']` at `19:06:58.559978`,
then `object:state-changed:focused` for the frame and the button,
then Orca's title speech.

The earlier reading that Orca was not listening yet was checked and rejected.
The session's readiness monitor waits for Orca's `RegisterEvent` and matching
`GetRegisteredEvents` on the same accessibility-bus connection;
in the passing run the Orca debug log says `ORCA: Starting Atspi main event loop` at `19:06:57.801396`,
the session logs `Orca is ready` at `19:06:57.824943`,
spawns `slint-viewer` at `19:06:57.826147`,
and receives `window:activate` at `19:06:58.559978`.

The Slint client can publish its accessibility tree later than the session's
one-second `WINDOW_READINESS_BOUND` fallback,
especially when its font discovery and startup compete with other crate tests
(see [`slint-cold-start-waits-for-system-font-discovery.md`](slint-cold-start-waits-for-system-font-discovery.md)).
When that happens the fallback gives keyboard focus before the tree exists,
and the ordering above loses the window activation.

## Verification

Versions measured on 2026-12-26 in the CachyOS test image:
Slint `1.19.1` (`slint-viewer` from the release archive),
AccessKit `accesskit_winit` 0.34.2,
`accesskit_unix` 0.24.1 and `accesskit_atspi_common` 0.21.1,
Orca `51.2` (rev `41ae4a543`) and at-spi2-core `2.62.2`.

Harness:

```sh
# package/nested-wayland-session/cli/tests/orca_screen_reader_slint.rs
cargo nextest run --test orca_screen_reader_slint --no-capture
```

The session itself starts with:

```sh
monochromatic-nested-wayland-session --headless --gpu software --screen-reader orca \
  --socket /run/user/0/slint-picker.sock \
  -- slint-viewer package/nested-wayland-session/cli/tests/fixtures/slint_browser_picker.slint
```

Failing catalog:

- With first focus given on the initial configure,
  the test fails in 31.487 s with transcript `Screen%20reader%20on.` and `Firefox%20button`,
  no title.
  The Orca debug log at `19:28:34` has `object:children-changed:add` for the
  Slint frame and `object:state-changed:focused` for `Firefox` but no `window:activate`;
  the accessed app root causes `speech` to answer `ok 0`.
  Evidence:
  `diag-early-focus.log` in the worktree scratch record.
- The push-check failures of 2026-12-26 (runs 51985617526 and 52003101050) had the same missing title,
  but no focused button either,
  and the second had the late-recovery change:
  they are not of this cause.

Working catalog:

- Readiness-gated first focus with the existing one-second fallback passed
  10 of 10 runs on a one-CPU container (5.45 s to 7.65 s each;
  output lines `RUN_STATUS=1=0` through `RUN_STATUS=10=0` in `diag-run-1cpu-10.log`).
- A 16-processor package suite run before the late-recovery change passed 446 tests with 1 skipped in 76.418 s.
- The new unit test `a_toplevel_that_appears_after_the_fallback_focus_requests_activation_again`
  in `package/nested-wayland-session/cli/src/toplevel_accessibility_readiness_tests.rs`
  delays the fake dialog accessible object past the fallback,
  then checks
  that `late_activation_is_due` becomes true only after the object appears.
  All 5 readiness tests passed in 0.488 s with `UNIT_STATUS=0 SLINT_STATUS=0`.
- After the late-recovery change,
  10 consecutive runs in a 2-CPU container passed in 7.093 s,
  5.019 s,
  5.043 s,
  5.033 s,
  5.031 s,
  5.047 s,
  5.025 s,
  5.051 s,
  5.039 s and 5.052 s,
  with `RUN_STATUS=1=0` through `RUN_STATUS=10=0`.
- `cargo clippy --release -- -D warnings` in the release container ended with `CLIPPY_STATUS=0` and
  `Finished release profile [optimized] target(s) in 41.66s`.

### In a hidden KWin 6.8.4

On 2026-12-26,
Orca 51.2 announced the title and the focused button of `slint-viewer` running
`package/nested-wayland-session/cli/tests/fixtures/slint_browser_picker.slint`
in ten of ten starts under a hidden KWin 6.8.4,
while Orca was already running.
The fault did not reproduce there.

Harness:
a CachyOS container built from `package/nested-wayland-session/cli/Containerfile`
with the `kwin` package added,
run with `--device /dev/udmabuf` and `--cap-add SYS_NICE` and no `/dev/dri` render node,
so KWin drew in software.
Each start ran in a fresh `dbus-run-session` with its own home and `XDG_RUNTIME_DIR`,
started `kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --socket wayland-hidden-kwin`,
set `org.a11y.Status.IsEnabled` to true on the session's `org.a11y.Bus`,
and started `orca --debug-file <log>` before the client.
The client started only after Orca's log held `Starting Atspi main event loop`
and `registering listener for: window:activate`.
Logs and the per-start measurements are in the run's keep folder.

Control,
`qml6` running `package/nested-wayland-session/cli/tests/fixtures/qt_browser_picker.qml`
in the same software KWin and Orca:
`window:activate for [frame: 'Qt Browser Picker']` at `22:02:26.802647`,
then `SPEECH OUTPUT: 'Qt Browser Picker'` at `22:02:26.843792`.
A GTK 4 `zenity --info` dialog under KWin with `/dev/dri` also announced
`GTK Control Window dialog` and `OK button`.

`slint-viewer` fixture,
ten starts under the software KWin.
In every start the debug log order was the same:
`object:children-changed:add` for the Slint frame,
then `window:activate` for `Browser Selector`,
then `object:state-changed:focused` for the frame,
then `object:state-changed:focused` for `Firefox`,
then speech `Browser Selector`,
then speech `Firefox button`.
Tree to `window:activate` ranged from 84.6 ms to 424.4 ms;
the tree always came first.

- Start 1:
  tree `22:03:44.926222`,
  `window:activate` `22:03:45.350614`,
  frame focus `22:03:45.366848`,
  Firefox focus `22:03:45.368083`,
  speech `Browser Selector` `22:03:45.398713`,
  `Firefox button` `22:03:45.425611`.
- Start 2:
  tree `22:03:52.962679`,
  `window:activate` `22:03:53.047484`,
  frame focus `22:03:53.050872`,
  Firefox focus `22:03:53.052219`,
  speech `Browser Selector` `22:03:53.077393`,
  `Firefox button` `22:03:53.100422`.
- Start 3:
  tree `22:04:02.060326`,
  `window:activate` `22:04:02.151248`,
  frame focus `22:04:02.154645`,
  Firefox focus `22:04:02.156204`,
  speech `Browser Selector` `22:04:02.182359`,
  `Firefox button` `22:04:02.206654`.
- Start 4:
  tree `22:04:11.444539`,
  `window:activate` `22:04:11.529155`,
  frame focus `22:04:11.531955`,
  Firefox focus `22:04:11.532935`,
  speech `Browser Selector` `22:04:11.562318`,
  `Firefox button` `22:04:11.591361`.
- Start 5:
  tree `22:04:20.973434`,
  `window:activate` `22:04:21.085018`,
  frame focus `22:04:21.088283`,
  Firefox focus `22:04:21.089322`,
  speech `Browser Selector` `22:04:21.127649`,
  `Firefox button` `22:04:21.156865`.
- Start 6:
  tree `22:04:30.479385`,
  `window:activate` `22:04:30.570387`,
  frame focus `22:04:30.573852`,
  Firefox focus `22:04:30.574977`,
  speech `Browser Selector` `22:04:30.611595`,
  `Firefox button` `22:04:30.642511`.
- Start 7:
  tree `22:04:39.622301`,
  `window:activate` `22:04:39.721369`,
  frame focus `22:04:39.724912`,
  Firefox focus `22:04:39.726276`,
  speech `Browser Selector` `22:04:39.759802`,
  `Firefox button` `22:04:39.787685`.
- Start 8:
  tree `22:04:49.320770`,
  `window:activate` `22:04:49.415016`,
  frame focus `22:04:49.418809`,
  Firefox focus `22:04:49.420275`,
  speech `Browser Selector` `22:04:49.454875`,
  `Firefox button` `22:04:49.483329`.
- Start 9:
  tree `22:04:59.000978`,
  `window:activate` `22:04:59.088553`,
  frame focus `22:04:59.092102`,
  Firefox focus `22:04:59.094175`,
  speech `Browser Selector` `22:04:59.122165`,
  `Firefox button` `22:04:59.145850`.
- Start 10:
  tree `22:05:08.857885`,
  `window:activate` `22:05:08.957803`,
  frame focus `22:05:08.962188`,
  Firefox focus `22:05:08.964240`,
  speech `Browser Selector` `22:05:09.027217`,
  `Firefox button` `22:05:09.056149`.

One start with `WAYLAND_DEBUG=1` shows what KWin did at its boundary:
client first buffer `wl_surface#30.commit()` at `22:00:54.415330`,
Slint frame tree event at `22:00:54.416639`,
and `wl_keyboard#20.enter` at `22:00:54.557120`.
KWin sent keyboard focus 141.8 ms after the first buffer commit,
after the tree event,
not at mapping.
A start that passed an `XDG_ACTIVATION_TOKEN` from KWin's `xdg_activation_v1`
(`kwin-1`,
applied before the first commit) also got the tree first:
tree `22:16:21.797250`,
`window:activate` `22:16:22.024644`,
speech `Browser Selector` `22:16:22.057169` and `Firefox button` `22:16:22.078914`.

One of our programs,
`monochromatic-browser-selector` and its server built at `fb837729fc6` on Google Cloud
(`cargo build --release --bin monochromatic-browser-selector --bin monochromatic-browser-selector-server`),
run with `https://example.com` under the same software KWin:
tree `22:13:28.465574`,
`window:activate` `22:13:28.655579`,
frame focus `22:13:28.661393`,
speech `Browser Selector` `22:13:28.684663`.
No `object:state-changed:focused` for a child appeared,
so Orca spoke the title and no focused control;
the picker's `forward-focus` is the unnamed `FocusScope keys`,
not an accessible row.
A previously built `music-player` binary (version 0.1.21) under the same KWin
announced `Music Player` at `22:00:06.699539` after tree `22:00:06.510481`
and `window:activate` `22:00:06.667529`.

## Verified workarounds

### Keep probing after the fallback and re-give focus when the toplevel appears

`package/nested-wayland-session/cli/src/focus.rs` keeps the existing
`schedule_mapped_focus` readiness wait and one-second `WINDOW_READINESS_BOUND` fallback,
then retains the probe for up to `LATE_ACCESSIBILITY_RECOVERY_BOUND`
(ten seconds) after the fallback:
`on_initial_focus_timer` marks `focused_before_ready`,
continues polling,
and when `late_activation_is_due` becomes true calls `refocus_surface`.
`refocus_surface` sends `wl_keyboard.leave` by clearing keyboard focus,
then calls `focus_surface` to send `wl_keyboard.enter`.
The second focus-in makes AccessKit's host focus go false and then true,
so `focus_moved` emits `WindowEvent::Activated` and the focused button event
for the now-published tree.

Tradeoffs:
the late recovery window polls the private accessibility bus for up to ten
seconds for an app that never exposes a matching named toplevel,
and re-giving focus sends one leave and enter pair,
so a client can observe `focus-gained` or `WindowActiveChanged` twice.
A window that loses focus to another window during recovery is not refocused.
An unregistered app still gets first keyboard focus at the one-second fallback,
so keyboard input is not blocked.

### Keep the readiness wait on all real-Orca sessions

`package/nested-wayland-session/cli/src/focus.rs` and
`package/nested-wayland-session/cli/src/toplevel_accessibility_readiness.rs`
apply this workaround to every `--screen-reader orca` session,
so the Qt,
GTK 4,
Electron,
Firefox and Chromium tests all keep the readiness gate too.
Slint and any other AccessKit client are the ones that lose
`WindowEvent::Activated` without the second focus transition;
GTK 4 and Qt still have their separate Orca focused-before-active queue
races documented in their own troubleshooting files.
Under KWin 6.8.4 the tree came before `window:activate` in every measured start,
so this workaround was not exercised there;
it stays for our session's earlier fallback.

## What does not work

- Giving first focus at the initial configure or before the accessible tree exists:
  reproduced the missing title and the red test above.
- Relying on the one-second readiness fallback alone with no late probe:
  on a loaded host the tree can appear after the fallback,
  which is the ordering documented here.
- Waiting only for Orca's listener registration or for its event loop:
  the session already does that before spawning the hosted client;
  the missing event is lost inside Slint/AccessKit,
  not during Orca startup.
- Raising the test's 30 s speech deadline or retrying the whole test:
  neither was done.
- Expecting KWin to focus a Slint window before its tree when the client has an activation token:
  in the measured start KWin still sent `window:activate` 227 ms after the tree event.

## Our Slint programs at their side

Under KWin 6.8.4 the fault did not fire,
so our Slint programs opened with their titles announced there;
`browser-selector` announced only its title because no accessible row held focus.
If a compositor does focus a Slint window before its tree,
the fault reaches every program that opens a Slint winit window with Slint's AccessKit
support:
`package/terminal/app`,
`package/ide/app`,
`package/music-player/desktop-app`,
`package/system-monitor/app`,
and `package/browser-selector/desktop-app`.
`package/file-manager/app` is GTK 4 now,
not a Slint window,
so this path does not reach it.

A program cannot repair the loss with Slint 1.19.1's public API:
Slint exposes neither a notification that the initial accessibility tree was requested
nor a call to make the compositor activate the window after it.
Options at a program's side are to switch toolkit,
as `file-manager` did to GTK 4,
use Slint's private unstable API to delay showing the window or replace the adapter,
or make keyboard focus land on an accessible control.
None of the five Slint programs does the private-API workaround today;
the compositor or session boundary still owns the focus order.

## Upstream filing decision

Nothing to file.
No upstream issue,
pull request or comment was opened,
and no draft is kept.

The six-constraint check:

1. **Is it upstream's fault?**
   No.
   Slint and AccessKit preserve the winit host-focus flag in the initial tree
   and emit a focused state for the focused node;
   `WindowEvent::Activated` is defined for a host-focus transition after the tree exists.
   The session's fallback gave focus before the tree was published,
   so the ordering at our boundary produced the loss.
   The hidden KWin 6.8.4 runs did not put focus before the tree,
   so that check does not move the fault upstream.
2. **Can upstream fix it?**
   Not applicable while constraint 1 fails;
   upstream could choose to synthesize an activation on a focused initial tree,
   but that would change the API contract for every client.
3. **Are they supporting this use case?**
   Slint supports AT-SPI through AccessKit and Orca supports Slint windows once a `window:activate` event arrives;
   the supported path is keeping focus ordering at the compositor boundary.
4. **Would the repo welcome our contribution?**
   Not checked,
   because no filing is proposed.
5. **Will they likely fix it?**
   Not checked,
   because no filing is proposed.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   The workaround at our boundary is built and verified in this package;
   no upstream patch is proposed.

No tracker searches were run for this doc,
because the KWin runs were not silent and the filing decision did not change.
