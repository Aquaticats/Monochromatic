# Slint 1.20 PopupWindow on Wayland: KWin 6.8.4 routes the song menu's keys after xdg_popup.grab, while nested-wayland-session ignores the grab

## Symptom

Since the desktop player moved to Slint 1.20
(`Aquaticat/slint` revision `0a499eeced5befb255fa4129d2a3e7a8a6afca16`,
package version `1.20.0`),
the nightly run `53140193602` job "Desktop player keyboard end-to-end checks" is red on `main`:
once the song menu is open in `package/nested-wayland-session`,
Down,
Enter,
Escape and the letter D do nothing.
The song menu is a `PopupWindow` at `package/music-player/desktop-app/ui/app_window.slint:1267`,
opened by the Menu key or Alt+Enter on a focused song row
and by a right click (D106 and D114 in `package/music-player/design/decisions.md`).
Shift+F10 is not an opener:
D114 leaves it unbound because JetBrains uses it for Run,
and the player handles it as an unbound key.
The review note that named Shift+F10 as an opener was wrong for this player.

In the built player on a real KWin 6.8.4 (`kwin 6.8.4`) the keyboard works:
the Menu key and a right click both open the menu,
its popup asks KWin for the keyboard with `xdg_popup.grab`,
Down,
Up,
Enter,
Escape and D reach the menu,
a click outside dismisses it,
and the main window gets the keyboard back after every close.
The checked run used a hidden KWin with its own home,
runtime folder and private session bus,
Slint `1.20.0`,
`winit-wayland 0.31.0-beta.5` and the desktop player `0.2.1-alpha.6`.

## Root cause

The player's menu is a native popup window of its own on Wayland.
`package/music-player/desktop-app/ui/app_window.slint:1267-1280`
shows the `PopupWindow` that hosts `TrackMenu`,
and `package/music-player/desktop-app/ui/menu.slint:108-124` gives its own `FocusScope` the keyboard
when the menu is created:

```slint
// package/music-player/desktop-app/ui/menu.slint:108-124
forward-focus: keys;

// A popup does not give itself keyboard focus: the window's focus item is taken away when the popup opens, and nothing
// in the popup receives it unless asked, so the menu asks when it is created.
init => {
    keys.focus();
    root.enter = 1;
}

// Every key goes to the caller: Up, Down and Enter choose a row, Escape closes the menu, and the row chords act on its
// track (D106).
keys := FocusScope {
    key-pressed(event) => {
        if (root.key-down(event.text, event.modifiers.control, event.modifiers.meta, event.modifiers.alt, event.modifiers.shift, event.repeat)) {
            return accept;
        }
        return reject;
    }
```

Slint's winit backend turns on native popups when its event loop is Wayland
([winitwindowadapter.rs:722-724](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/backends/winit/winitwindowadapter.rs#L722-L724)):

```rust
// internal/backends/winit/winitwindowadapter.rs:722-724, Aquaticat/slint at 0a499eeced5befb255fa4129d2a3e7a8a6afca16
#[cfg(feature = "wayland")]
if winit_wayland::ActiveEventLoopExtWayland::is_wayland(active_event_loop) {
    self.support_native_popup.set(true);
```

It then creates the `PopupWindow` as a winit `WindowType::Popup` window
that is active unless it is a tooltip
([winitwindowadapter.rs:2969-2984](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/backends/winit/winitwindowadapter.rs#L2969-L2984)):

```rust
// internal/backends/winit/winitwindowadapter.rs:2969-2984, Aquaticat/slint at 0a499eeced5befb255fa4129d2a3e7a8a6afca16
if !self.support_native_popup.get() {
    return None;
}

if let Some(winit_window) = self.winit_window_or_none.borrow().as_window() {
    use crate::winit::window::WindowType;
    use raw_window_handle::HasWindowHandle;

    let mut window_attributes = WindowAttributes::default()
        .with_title("child window")
        .with_decorations(false)
        .with_transparent(true)
        .with_visible(true)
        .with_active(window_kind != WindowKind::ToolTip)
        .with_window_type(WindowType::Popup)
```

`winit-wayland` reads that active flag as the request for a keyboard grab
([popup.rs:58](https://github.com/rust-windowing/winit/blob/v0.31.0-beta.5/winit-wayland/src/popup.rs#L58),
[popup.rs:168-185](https://github.com/rust-windowing/winit/blob/v0.31.0-beta.5/winit-wayland/src/popup.rs#L168-L185)):

```rust
// winit-wayland/src/popup.rs:58, winit v0.31.0-beta.5
let grab_keyboard = attributes.active;

// winit-wayland/src/popup.rs:168-185, winit v0.31.0-beta.5
// Request a keyboard grab so the compositor routes key events to
// this popup rather than the parent window. Must happen before the
// first commit that maps the surface.
if grab_keyboard {
    // Use the seat with the most recent event
    let grab = state
        .seat_state
        .seats()
        .filter_map(|seat| {
            let serial = state.seats.get(&seat.id())?.latest_serial()?;
            Some((seat, serial))
        })
        .max_by_key(|(_, serial)| *serial);

    if let Some((seat, serial)) = grab {
        popup.xdg_popup().grab(&seat, serial);
    }
}
```

The serial comes from the seat's latest input serial
([seat/mod.rs:84-100](https://github.com/rust-windowing/winit/blob/v0.31.0-beta.5/winit-wayland/src/seat/mod.rs#L84-L100)).
winit writes it on a key press or repeat
([keyboard/mod.rs:132-135](https://github.com/rust-windowing/winit/blob/v0.31.0-beta.5/winit-wayland/src/seat/keyboard/mod.rs#L132-L135)),
on a key release
([keyboard/mod.rs:208-211](https://github.com/rust-windowing/winit/blob/v0.31.0-beta.5/winit-wayland/src/seat/keyboard/mod.rs#L208-L211)),
and on a pointer press
([pointer/mod.rs:166-175](https://github.com/rust-windowing/winit/blob/v0.31.0-beta.5/winit-wayland/src/seat/pointer/mod.rs#L166-L175)):

```rust
// winit-wayland/src/seat/keyboard/mod.rs:132-135, winit v0.31.0-beta.5
WlKeyboardEvent::Key { serial, key, state: WEnum::Value(key_state), .. }
    if matches!(key_state, WlKeyState::Repeated | WlKeyState::Pressed) =>
{
    seat_state.latest_input_serial.set(Some(serial));

// winit-wayland/src/seat/pointer/mod.rs:171-175, winit v0.31.0-beta.5
if matches!(kind, PointerEventKind::Press { .. }) {
    // For Gnome (Mutter) and possible others only the Press event serial must
    // be logged!
    seat_state.latest_input_serial.set(Some(serial));
}
```

KWin 6.8.4 honours that request.
In the hidden-KWin run,
opening the menu with the Menu key produced the log line
`-> xdg_popup#68.grab(wl_seat#9, 16)`:
serial 16 was the Menu key press's serial in the same log.
KWin then sent `wl_keyboard` `leave` for the main window's `wl_surface#38`
and `enter` for the popup's own surface.
After Escape,
the popup was destroyed and KWin sent `wl_keyboard` `enter` for the main window again.
A right click on the first track row produced `-> xdg_popup#68.grab(wl_seat#9, 34)`,
with serial 34 matching the right button press serial;
the popup took the keyboard the same way.
A left click on the desktop outside the player window made KWin send `xdg_popup.popup_done`,
and the keyboard returned to the main window.

`package/nested-wayland-session` is different:
its xdg-shell handler deliberately ignores the grab request.
The file says so at `package/nested-wayland-session/cli/src/handler/xdg_shell.rs:10`,
and its `grab` method at `package/nested-wayland-session/cli/src/handler/xdg_shell.rs:339-351` is empty:

```rust
// package/nested-wayland-session/cli/src/handler/xdg_shell.rs:339-351
/// What:
///      `fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}`.
///  The app requests a popup grab (keyboard capture).
/// Why:
///       Not needed for scripted testing;
///  ignore.
fn grab(
    &mut self,
    _surface: PopupSurface,
    _seat: wl_seat::WlSeat,
    _serial: Serial,
) {
}
```

When Slint opens a native popup window it takes the focus item away from the parent window
([window.rs:2862-2870](https://github.com/Aquaticat/slint/blob/0a499eeced5befb255fa4129d2a3e7a8a6afca16/internal/core/window.rs#L2862-L2870)):

```rust
// internal/core/window.rs:2862-2870, Aquaticat/slint at 0a499eeced5befb255fa4129d2a3e7a8a6afca16
// A popup opened from a native popup is shown from that popup's own window.
let shown_from_popup = self.is_popup();
let focus_item = if matches!(window_kind, WindowKind::ToolTip) {
    Default::default()
} else {
    self.take_focus_item(&FocusEvent::FocusOut(FocusReason::PopupActivation))
        .map(|item| item.downgrade())
        .unwrap_or_default()
};
```

In `nested-wayland-session` the main window therefore still has the keyboard surface
while its focus item is gone,
and the popup never gets a `wl_keyboard` `enter`;
keys reach the main window's surface with no focused element to handle them,
so they do nothing.
The `nested-wayland-session` fix belongs to another branch and is not made here.

## Choosing Copy filename with the pointer

`row/menu-copy-pointer` in `package/music-player/desktop-e2e/src/wide-row-copies.ts` right-clicks a track row,
waits for the menu,
then left-clicks the `Copy filename` row and reads the nested display's clipboard.
With the nested compositor's popup grab fixed,
the check still failed:
the clipboard held the name copied by `row/menu-copy-keyboard` before it.

The nested compositor's log shows the click never reached the popup.
The right click opened the popup at `(700, 170)` with size 298 by 341,
and the client committed its first buffer about 30 ms after the check's left click.
The check clicked `(849, 439)` and the client logged
`[3359463.173] wl_pointer@27.motion(15647, 849.00000000, 439.00000000)`;
`nested_wayland_session::input` reported:

```text
sending a click: motion, press and release x=849.0 y=439.0 hit=Some((29, 0.0, 0.0)) windows=1 cursor=default
the click left the seat's pointer focus focus=Some(29)
```

Surface 29 is the main window;
the popup surface 52 committed its first buffer later,
at `[3359493.285] -> wl_surface@52.commit()`.
No `wl_data_device.set_selection` followed the click;
the last one was the keyboard menu's copy at
`[3358670.614] -> wl_data_device@26.set_selection(wl_data_source@61, 375)`.
The main window received the click and Slint closed the popup as an outside click,
so the entry was not chosen.
`row/menu-copy-pointer` asked for a click on the card before the card had been drawn.
An xdg-shell popup grab is an owner-events grab:
it sends pointer events for all surfaces of the owning client as normal,
so a surface that has not committed a buffer is not under the pointer yet.

The player and Slint are not at fault.
In KWin 6.8.4,
`a_song_menu_takes_the_keyboard_in_a_hidden_kwin` now copies `First Tone.wav` with Ctrl+Shift+C,
right-clicks the second row (`Fourth Tone.wav`,
the second name in alphabetical order),
waits for the popup surface's first buffer to be attached and committed,
left-clicks Copy filename,
and reads `Fourth Tone.wav` back from the clipboard with `wl-paste --no-newline` at that time
(the test now reads through the helper's `ext_data_control_manager_v1` client).
Its `WAYLAND_DEBUG` check saw the keyboard on popup surface 53 (main window surface 38),
and `wl_data_device.set_selection` carrying serial 166,
a serial of the pointer button event;
KWin accepted the selection because the clipboard read then returned the new name.

`package/music-player/desktop-e2e/src/menu-popup-frame.ts` reads the app's Wayland debug lines to tell when the newly
created popup surface attached a buffer and committed it.
`row/menu-copy-pointer` waits for that frame before clicking the card.
The nested compositor needs no change:
clicking a popup after its first commit reaches it,
as the `popup_grab` tests and the fixed check show.

## Verification

Tested on 2027-01-01 with:

- KWin `6.8.4`,
  started by `package/hidden-kwin-session/starting-a-program-in-a-test-rust` with `--virtual` and its own `HOME`,
  `XDG_RUNTIME_DIR` and private session bus;
- the desktop player built from this branch (`music-player 0.2.1-alpha.6`,
  debug binary);
- Slint `1.20.0` at `Aquaticat/slint` revision `0a499eeced5befb255fa4129d2a3e7a8a6afca16`;
- `winit-wayland 0.31.0-beta.5`;
- a library of one invented folder,
  `Quiet Tones`,
  with four one-second WAV files and a `session.json` with `app_volume_percent` set to 0.

The harness is the test
`package/music-player/desktop-app/tests/a_song_menu_takes_the_keyboard_in_a_hidden_kwin.rs`,
run through the existing hidden-KWin task:

```sh
# shell, from the repository root
pants --no-pantsd export-codegen //package/music-player/desktop-app:test.wayland
```

It starts one session,
opens the menu with the Menu key and with a right click,
and checks every step through the player's `ui_state` lines and its `WAYLAND_DEBUG=1` messages.
The pattern that works:

- Menu key:
  `menu_open` becomes true with `menu_ring` 0;
  `xdg_popup.grab` carries the key press serial;
  KWin's `wl_keyboard` `enter` moves from the main surface to the popup surface;
  Down moves `menu_ring` to 1,
  Up moves it back to 0,
  Enter on `Shuffle from here` changes `mode` to 2 (`PlaybackMode::ShufflePage`) and closes the menu,
  Escape closes the menu,
  D closes the menu and opens File details with focus on `details-close`,
  and Escape closes File details back to `track-list`.
- Right click on the first track row:
  the menu opens at the click point (`menu_x` 100 and `menu_y` 92 in the folded 480 by 600 window);
  `xdg_popup.grab` carries the pointer button press serial;
  Down,
  Down,
  Up,
  Down,
  Enter and Escape act on the menu;
  a left click on the desktop outside the window sends `xdg_popup.popup_done`,
  and the track list receives Down again after the menu closes.
- After each close KWin sends `wl_keyboard` `enter` for the main window's surface.

The patterns that fail or are not failures:

- In `package/nested-wayland-session`,
  opening the menu and pressing Down,
  Enter,
  Escape or D does nothing,
  because its `grab` handler is empty and never transfers the keyboard to the popup.
- Shift+F10 changes nothing by design (D114):
  `menu_open` stays false and the track ring stays where it was.
  It is not a keyboard failure.
- The first version of the test compared the grab serial with the latest input event including key releases,
  and failed with
  `the grab serial 14 is not the last input event's serial Some(15)`.
  That comparison was wrong:
  the Menu key press has serial 14 and opens the popup,
  while its release has serial 15 and arrives after the grab request.
  KWin accepted serial 14;
  the test now compares with the latest pressed key or pointer button event.

## Verified workarounds

No workaround is needed in the player:
KWin 6.8.4 honours the popup's `xdg_popup.grab`,
so the player keeps its `PopupWindow` and its menu-local `FocusScope`.
A player-side workaround that kept the menu inside the main window would lose the separate Wayland popup surface
and its dismiss-on-click-outside behaviour,
and a workaround that forwarded keys in the main window would still leave the nested compositor
unable to show a real popup keyboard path.

For the test harness,
the hand-written `org_kde_kwin_fake_input` interface in
`package/hidden-kwin-session/starting-a-program-in-a-test-rust/src/fake_input_wayland_protocol.rs`
now carries a C `wl_interface` table rather than `c_ptr: None`.
That is a repair,
not a workaround:
the table is required when `wayland-backend`'s `client_system` feature is enabled,
as `package/music-player/desktop-app/Cargo.toml:184` enables it for the player's own connection.
Without the table the system backend panics at `wayland-backend-0.3.17/src/sys/client_impl/mod.rs:663`
with `Cannot use Interface without c_ptr!`.
The repair changes nothing about the protocol messages or their semantics.

## What does not work

- Ignoring `xdg_popup.grab` in `nested-wayland-session`:
  the popup never learns it has the keyboard,
  so the scripted keyboard checks stay red.
- Keeping the old hand-written fake input interface with `c_ptr: None` in a combined build:
  it panics in the system Wayland backend when it binds the interface.
- Sending `Shift+F10` as a menu opener:
  D114 leaves it unbound,
  and the player treats the key as unbound.
- Comparing a popup grab serial with the newest input event even when that event is a release:
  the release can have a newer serial than the press that opened the menu,
  while the compositor expects the press serial.

## Upstream filing decision

Nothing is filed.
The keyboard failure is in our own `package/nested-wayland-session` compositor,
which deliberately ignores `xdg_popup.grab`;
Slint 1.20 and `winit-wayland` send the grab with a valid pressed-event serial,
and KWin 6.8.4 accepts it.
There is no upstream defect to report,
and the brief asks for nothing to be filed.
