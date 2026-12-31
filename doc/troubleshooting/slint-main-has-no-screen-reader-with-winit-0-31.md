# Slint main on winit 0.31 tells a screen reader nothing through AT-SPI

Slint's main branch at upstream `master` commit `a7967b37456d3f8ff7cea60d966fe47f87928636`
uses winit 0.31.0-beta.5 and turns AccessKit off,
so a window built with its `accessibility` feature has no AT-SPI application tree.
A screen reader hears no window,
controls,
or changes from that window.

## Symptom

Building a Slint program with the `accessibility` feature prints:

```text
warning: i-slint-backend-winit@1.20.0: Accesskit disabled for winit 0.31 port
```

The window draws normally for a person looking at it.
For a listener,
the accessibility bus has no application registered for the process,
so `Atspi.get_desktop(0)` has no child for it and its tree is empty:

```text
<empty tree: no application registered>
```

A button cannot be pressed through AT-SPI,
a changed text is not announced through `object:property-change:accessible-name`,
and moving focus through AT-SPI does not make a node the focused one.

## Root cause

### Slint turned the feature off while winit 0.31 had no AccessKit adapter

`internal/backends/winit/build.rs` prints the warning and disables the
`enable_accesskit` alias that gates the adapter module:

```rust
// internal/backends/winit/build.rs:7,19, upstream a7967b37
println!("cargo:warning=Accesskit disabled for winit 0.31 port"); // see the cfg_aliases below
enable_accesskit: { false /* all(feature = "accessibility", not(target_arch = "wasm32")) */ },
```

The links are
[build.rs line 7](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/build.rs#L7)
and
[build.rs line 19](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/build.rs#L19).

`internal/backends/winit/Cargo.toml` has the `accesskit_winit` dependency commented out,
keeps it out of the `accessibility` feature,
and pins winit to 0.31.0-beta.5:

```toml
# internal/backends/winit/Cargo.toml:84-86,104,139-140, upstream a7967b37
# accesskit_winit is disabled until it supports winit 0.31, see enable_accesskit in build.rs
# accessibility = ["dep:accesskit", "dep:accesskit_winit", "i-slint-core/accessibility-text"]
accessibility = ["dep:accesskit", "i-slint-core/accessibility-text"]
winit = { version = "=0.31.0-beta.5", default-features = false }
accesskit = { version = "0.25", optional = true }
# accesskit_winit = { version = "0.34", optional = true, default-features = false, features = ["accesskit_unix", "async-io", "rwh_06"] }
```

The links are
[Cargo.toml lines 84 to 86](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/Cargo.toml#L84-L86),
[line 104](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/Cargo.toml#L104),
and
[lines 139 to 140](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/Cargo.toml#L139-L140).

### AccessKit's winit adapter still targets winit 0.30 and a typed user event

AccessKit's main branch at upstream commit
`e3d1bcfb7e71853f182666d8bd9d8c4cdc0bad63` has `accesskit_winit` on winit 0.30.5:

```toml
# adapters/winit/Cargo.toml:23-26, AccessKit main e3d1bcf
accesskit = { version = "0.25.2", path = "../../accesskit" }
winit = { version = "0.30.5", default-features = false }
rwh_05 = { package = "raw-window-handle", version = "0.5", features = ["std"], optional = true }
rwh_06 = { package = "raw-window-handle", version = "0.6.2", features = ["std"], optional = true }
```

The link is
[adapters/winit/Cargo.toml lines 23 to 26](https://github.com/AccessKit/accesskit/blob/e3d1bcfb7e71853f182666d8bd9d8c4cdc0bad63/adapters/winit/Cargo.toml#L23-L26).

Its three handlers send `Event` through a generic `EventLoopProxy<T>`:

```rust
// adapters/winit/src/lib.rs:81-95, AccessKit main e3d1bcf
struct WinitActivationHandler<T: From<Event> + Send + 'static> {
    window_id: WindowId,
    proxy: EventLoopProxy<T>,
}

impl<T: From<Event> + Send + 'static> ActivationHandler for WinitActivationHandler<T> {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        let event = Event {
            window_id: self.window_id,
            window_event: WindowEvent::InitialTreeRequested,
        };
        self.proxy.send_event(event.into()).ok();
        None
    }
}
```

The link is
[adapters/winit/src/lib.rs lines 81 to 95](https://github.com/AccessKit/accesskit/blob/e3d1bcfb7e71853f182666d8bd9d8c4cdc0bad63/adapters/winit/src/lib.rs#L81-L95),
and the constructors `with_event_loop_proxy` and `with_mixed_handlers` take the same proxy at
[lines 149 to 153](https://github.com/AccessKit/accesskit/blob/e3d1bcfb7e71853f182666d8bd9d8c4cdc0bad63/adapters/winit/src/lib.rs#L149-L153)
and
[lines 229 to 234](https://github.com/AccessKit/accesskit/blob/e3d1bcfb7e71853f182666d8bd9d8c4cdc0bad63/adapters/winit/src/lib.rs#L229-L234).

winit 0.31 has no generic user event.
`EventLoopProxy` has no type parameter,
a wake-up arrives in `ApplicationHandler::proxy_wake_up`,
and the application carries the typed request through a queue of its own.
Slint's winit event loop already did that for its own events:
it stores `CustomEvent::Accesskit` in `event_queue`
and drains it in `proxy_wake_up`
([event_loop.rs lines 25 to 33](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/event_loop.rs#L25-L33),
[lines 192 to 238](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/event_loop.rs#L192-L238)).

Slint's `internal/backends/winit/accesskit.rs` was left on the old call shape:

```rust
// internal/backends/winit/accesskit.rs:13,40,43,173-176, upstream a7967b37
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
proxy: EventLoopProxy<SlintEvent>,
inner: accesskit_winit::Adapter::with_event_loop_proxy(
impl From<accesskit_winit::Event> for SlintEvent {
```

The link is
[accesskit.rs lines 13 to 47](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/accesskit.rs#L13-L47)
and
[lines 173 to 177](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/backends/winit/accesskit.rs#L173-L177).
`SlintEvent` is not defined anywhere in that tree,
so the module only compiles while `enable_accesskit` is false.

AccessKit's maintainers stated in
[issue 654](https://github.com/AccessKit/accesskit/issues/654)
and
[pull request 656](https://github.com/AccessKit/accesskit/pull/656)
that they do not want a generic `accesskit_adapter` crate,
nor a parallel prerelease track for winit 0.31 betas.
DataTriny wrote that the subclassing adapters are a hack kept to where they are needed,
that a Rust version bump would be a separate commit,
and that a new `accesskit_winit` will be published once winit 0.31 is released.
A port therefore has to stay inside `accesskit_winit` for winit.

## Verified workarounds: our two forks

### [`Aquaticat/accesskit` branch `winit-0.31`](https://github.com/Aquaticat/accesskit/tree/winit-0.31)

Commit `33dae4db5e03d0139bcdf7067478871eb48e5f59` ports `accesskit_winit` to
winit 0.31.0-beta.5,
following the maintainers' preferences and the earlier prototype from
`mockydevs/accesskit` branch `prototype/winit-031-callback` (commit `a116d6c2`)
and nicoburns' draft pull request 656.

- Only `accesskit_winit` (`adapters/winit`) and the root `Cargo.lock` change.
- The platform crates `accesskit_unix`,
  `accesskit_windows`,
  `accesskit_macos`,
  `accesskit_android`,
  and `accesskit_ios` are unchanged.
- The adapter constructors take a callback
  `Fn(Event) + Send + Sync + 'static` instead of `EventLoopProxy<T>`.
  The examples own a `Vec<Event>` behind a mutex and call `proxy.wake_up()` after pushing.
- The platform implementations use `&dyn ActiveEventLoop` and `&dyn Window`,
  `WindowEvent::SurfaceResized`,
  `Window::surface_size`,
  and `Window::surface_position`.
  The Windows and macOS subclassing adapters remain named in their platform files.
- `rwh_05` is removed because winit 0.31 requires `rwh_06`.
- There is no `EventLoopProxy<T>` imitation,
  no compatibility wrapper,
  no feature or `cfg`
  for winit 0.30,
  and no `accesskit_adapter` or `accesskit_xplat` crate.
- The root `rust-version = "1.89"` already covers winit 0.31.0-beta.5's `1.88`,
  so no MSRV commit was needed.
- AccessKit's MIT or Apache-2.0 notices and copyright headers are kept.

Tradeoff:
Slint pins this git branch through its `Cargo.lock`,
so the fork must be removed when AccessKit publishes the adapter for winit 0.31.

### [`Aquaticat/slint` branch `accesskit-on-winit-0-31`](https://github.com/Aquaticat/slint/tree/accesskit-on-winit-0-31)

Commit `9f2fd94` adds the red probe and example,
and commit `777dbb3` turns AccessKit back on with the fork:

- `internal/backends/winit/Cargo.toml` enables `accesskit_winit` in the `accessibility`
  feature and takes both `accesskit` and `accesskit_winit` from
  `Aquaticat/accesskit` branch `winit-0.31`.
  `internal/core/Cargo.toml` takes the same `accesskit` git source so the two
  `accesskit::TreeUpdate` types are one crate.
- `internal/backends/winit/build.rs` removes the warning and restores
  `enable_accesskit: { all(feature = "accessibility", not(target_arch = "wasm32")) }`.
- `internal/backends/winit/accesskit.rs` passes a callback that pushes
  `CustomEvent::Accesskit(event)` into Slint's `event_queue` and calls `proxy.wake_up()`.
  The obsolete `SlintEvent` conversion is gone.
- The branch is also merged into `Aquaticat/slint` branch `music-player`
  (merge commit `64798ec`,
  with the import repair in `0a499ee`),
  so the player branch carries the port without moving `font-variations`.

Tradeoff:
the Slint fork carries two small edits outside the winit backend (`internal/core/Cargo.toml`
and the git dependency in `internal/backends/winit/Cargo.toml`) until upstream releases the same versions.

## Verification

Tested on Linux on 2026-12-31 in a hidden KWin session (`kwin_wayland --virtual`),
with a private session bus and a private AT-SPI accessibility bus,
by running the example `internal/backends/winit/examples/accesskit_screen_reader.rs`
from the Slint fork and reading it through `at-spi2-registryd` and Python GI `Atspi`.

Reproduction from a checkout of the Slint fork:

```sh
cargo build -p i-slint-backend-winit --example accesskit_screen_reader
python3 internal/backends/winit/tests/accesskit_screen_reader.py \
  target/debug/examples/accesskit_screen_reader
```

The probe needs `kwin_wayland`,
`dbus-daemon`,
`fc-cache`,
`at-spi2-registryd`,
and Python GI with `Gio` and `Atspi`.
It starts its own KWin,
session bus,
accessibility bus,
and home,
then fails if the three controls are missing,
the button cannot be pressed,
the text change is not reported,
or focus does not follow.

### Failing catalog (Slint main `a7967b37`)

The build prints `warning: i-slint-backend-winit@1.20.0: Accesskit disabled for winit 0.31 port`.
The probe times out waiting for the button and prints:

```text
AssertionError: timed out waiting for a push button named 'Press me' in the AT-SPI tree

what the tree held:
<empty tree: no application registered>
```

### Working catalog (fork commit `777dbb3`)

The tree holds the window frame,
label,
button,
and slider with their names and roles:

```text
role='frame' name='AccessKit probe' focused=True path='/org/a11y/atspi/accessible/0/1208925819614629174706176'
  role='label' name='Before' focused=False path='/org/a11y/atspi/accessible/0/1208962713102776593809408'
  role='button' name='Press me' focused=False path='/org/a11y/atspi/accessible/0/1208981159846850303361024'
  role='slider' name='Level' focused=False path='/org/a11y/atspi/accessible/0/1208999606590924012912640'
```

The button's first AT-SPI action is `click`.
Calling `DoAction(0)` changes the label from `Before` to `After`,
emits the accessible-name event,
and `GrabFocus` leaves the button with the AT-SPI `focused` state:

```text
events seen:
  ('object:property-change:accessible-name', None, 'After', '/org/a11y/atspi/accessible/0/1208962713102776593809408')
focus follows: the push button has the AT-SPI focused state
```

### Cross-target compilation

`cargo check` was run for both changed projects on Windows and macOS targets,
and both answered exit code 0:

- `Aquaticat/accesskit` branch `winit-0.31`:
  `cargo check --locked -p accesskit_winit --all-targets --target x86_64-pc-windows-msvc`
  and the same with `--target aarch64-apple-darwin`.
- `Aquaticat/slint` branch `accesskit-on-winit-0-31`:
  `cargo check --locked -p i-slint-backend-winit --example accesskit_screen_reader`
  for both targets.

Those Windows and macOS checks compiled only;
no Windows or macOS screen reader was run.
No GitHub-machine run was started because the fork's existing workflows run only on
the upstream default branch or on pull requests,
and editing workflows or dispatching one is outside this change.
The Linux AT-SPI run is the only runtime verification.

## What does not work

- Waiting for a released `accesskit_winit` for winit 0.31:
  AccessKit issue 654 and pull request 656 show the maintainers will not maintain
  a parallel beta track and reject a generic `accesskit_adapter` crate.
- Reintroducing `EventLoopProxy<T>`,
  a typed-proxy lookalike,
  or code for winit 0.30:
  winit 0.31 removed the generic user event;
  the adapter has to use a callback plus the application's queue and wake-up.
- Taking only `accesskit_winit` from the fork while leaving `accesskit` on crates.io:
  that produces two `accesskit` crate instances and mismatched `TreeUpdate`
  and `ActionRequest` types at compile time.
  Both must come from the same source.
- Keeping `rwh_05`:
  winit 0.31 requires `rwh_06`,
  so the old feature and its code paths cannot stay.

## Upstream filing decision

Nothing was filed,
commented,
or opened at AccessKit or Slint.
The behavior is already tracked by
[AccessKit issue 654](https://github.com/AccessKit/accesskit/issues/654)
and
[pull request 656](https://github.com/AccessKit/accesskit/pull/656).
`.out-of-scope/` was checked and has no entry for AccessKit or Slint.

What has to happen upstream before these forks can go:

- winit 0.31 is released as a final version (tracked by AccessKit issue 654).
- AccessKit publishes `accesskit_winit` for that winit release.
  The port stays inside `accesskit_winit`,
  keeps the Windows and macOS subclassing adapters
  visible where they are used,
  and needs no separate adapter crate.
- Slint's winit backend takes that crate and turns `enable_accesskit` back on,
  and `internal/backends/winit/accesskit.rs` stops using the removed typed proxy.
- Then our `Aquaticat/accesskit` branch,
  the two git dependencies in the Slint fork,
  and the `Aquaticat/slint` branch can be removed.
