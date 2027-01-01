# wl-paste 2.2.1 never answers on a KWin without wlr-data-control when another window holds the keyboard

**Written by Claude** on 2027-01-01.

## Symptom

In a hidden KWin session of KWin 6.6.7 on Ubuntu 26.04 with `FocusStealingPreventionLevel=4`,
`wl-paste --no-newline` from `wl-clipboard` 2.2.1 writes nothing to standard output and stays alive.
The song menu test of `package/music-player/desktop-app` ended after its step limit:

```text
# package/music-player/desktop-app/tests/a_song_menu_takes_the_keyboard_in_a_hidden_kwin.rs at commit b91cedf568e
wl-paste did not answer within 60s; it and KWin said:
...
wl_registry#2.global(14, "wl_data_device_manager", 3)
 -> wl_registry#2.bind(14, "wl_data_device_manager", 1, new id [unknown]#7)
wl_registry#2.global(15, "ext_data_control_manager_v1", 1)
...
 -> wl_data_device_manager#7.get_data_device(new id wl_data_device#3, wl_seat#6)
 -> wl_seat#6.get_keyboard(new id wl_keyboard#11)
...
 -> xdg_toplevel#14.set_title("wl-clipboard")
 -> wl_surface#12.commit()
```

The trace ends there.
No `wl_keyboard.enter` arrives on the `wl-clipboard` window,
and no `wl_data_device.selection` event arrives either.
The global `ext_data_control_manager_v1` is announced by KWin and never bound by `wl-paste`.

The same command with no other window in the session receives `wl_keyboard.enter`,
then `wl_data_device.selection(nil)`,
and exits 1 with `Nothing is copied`.
The difference is another window holding the keyboard.

## Root cause

`wl-clipboard` 2.2.1 speaks only `wl_data_device_manager` and `zwlr_data_control_manager_v1`,
not `ext_data_control_manager_v1`.
Its registry handler binds `wl_data_device_manager` and `zwlr_data_control_manager_v1` only
([`src/types/registry.c:70-84`](https://github.com/bugaevc/wl-clipboard/blob/3eb912c274042cd5deed6b478b39908a12f37498/src/types/registry.c#L70-L84)):

```c
// src/types/registry.c of wl-clipboard 2.2.1
    /* Device managers */

    BIND(wl_data_device_manager, 1)

#ifdef HAVE_GTK_PRIMARY_SELECTION
    BIND(gtk_primary_selection_device_manager, 1)
#endif

#ifdef HAVE_WP_PRIMARY_SELECTION
    BIND(zwp_primary_selection_device_manager_v1, 1)
#endif

#ifdef HAVE_WLR_DATA_CONTROL
    BIND(zwlr_data_control_manager_v1, version > 2 ? 2 : version)
#endif
```

KWin 6.6.7 offers `ext_data_control_manager_v1` but not `zwlr_data_control_manager_v1`,
so the registry lookup falls through to `wl_data_device_manager`
([`src/types/registry.c:152-165`](https://github.com/bugaevc/wl-clipboard/blob/3eb912c274042cd5deed6b478b39908a12f37498/src/types/registry.c#L152-L165)):

```c
// src/types/registry.c of wl-clipboard 2.2.1
    /* For regular selection, we just look at the two supported
     * protocols. We prefer wlr-data-control, as it doesn't require
     * us to use the popup surface hack.
     */

    if (!primary) {
#ifdef HAVE_WLR_DATA_CONTROL
        TRY(zwlr_data_control_manager_v1)
#endif
        TRY(wl_data_device_manager)

        free(device_manager);
        return NULL;
    }
```

`wl_data_device_manager` needs a focused window to receive a selection event.
`device_init_wl_data_device` marks that need,
because `INIT(wl_data_device, 1)` sets `needs_popup_surface`
([`src/types/device.c:97-124`](https://github.com/bugaevc/wl-clipboard/blob/3eb912c274042cd5deed6b478b39908a12f37498/src/types/device.c#L97-L124)):

```c
// src/types/device.c of wl-clipboard 2.2.1
#define INIT(type, needs_surface) \
void device_init_ ## type(struct device *self) { \
    struct type *device = (struct type *) self->proxy; \
    type ## _add_listener(device, &type ## _listener, self); \
    self->supports_selection = device_supports_selection_on_ ## type; \
    self->needs_popup_surface = needs_surface; \
    self->do_set_selection = device_set_selection_on_ ## type; \
}
...
INIT(wl_data_device, 1)
```

`wl-paste` then creates a 1 by 1 `wl-clipboard` popup surface,
and loops in `wl_display_dispatch` until `selection_callback` runs
([`src/wl-paste.c:493-526`](https://github.com/bugaevc/wl-clipboard/blob/3eb912c274042cd5deed6b478b39908a12f37498/src/wl-paste.c#L493-L526)):

```c
// src/wl-paste.c of wl-clipboard 2.2.1
    struct device *device = device_manager_get_device(device_manager, seat);
    device->selection_callback = selection_callback;
...
    if (device->needs_popup_surface) {
...
        popup_surface = calloc(1, sizeof(struct popup_surface));
        popup_surface->registry = registry;
        popup_surface->seat = seat;
        popup_surface_init(popup_surface);
    }

    while (wl_display_dispatch(wl_display) >= 0);
```

That popup surface waits for keyboard focus before it commits its first buffer
([`src/types/popup-surface.c:48-83`](https://github.com/bugaevc/wl-clipboard/blob/3eb912c274042cd5deed6b478b39908a12f37498/src/types/popup-surface.c#L48-L83)
and [`src/types/popup-surface.c:135-163`](https://github.com/bugaevc/wl-clipboard/blob/3eb912c274042cd5deed6b478b39908a12f37498/src/types/popup-surface.c#L135-L163)):

```c
// src/types/popup-surface.c of wl-clipboard 2.2.1
    self->wl_surface = wl_compositor_create_surface(wl_compositor);
    self->shell_surface = shell_create_shell_surface(
        self->shell,
        self->wl_surface
    );
...
    wl_surface_commit(self->wl_surface);
...
    wl_surface_attach(self->wl_surface, wl_buffer, 0, 0);
    wl_surface_damage(self->wl_surface, 0, 0, width, height);
...
    wl_surface_commit(self->wl_surface);
```

KWin keeps the keyboard on the player's first window when `FocusStealingPreventionLevel=4`.
The `wl-clipboard` window never receives `wl_keyboard.enter`,
so `wl_data_device` never sends `selection`,
so `selection_callback` never runs,
and `wl-paste` stays in `wl_display_dispatch` without a timeout.

`wl-clipboard` 2.3.0 added `ext_data_control_manager_v1`
in its merged pull request
[bugaevc/wl-clipboard#255](https://github.com/bugaevc/wl-clipboard/pull/255#:~:text=Add%20support%20for%20ext-data-control-v1)
but Ubuntu 26.04 ships 2.2.1-2build1.

## Verification

Version under test:

- Ubuntu 26.04 with `kwin-wayland` 4:6.6.7-0ubuntu0.1 (`kwin_wayland --version` prints `kwin 6.6.7`);
- `wl-clipboard` 2.2.1-2build1 (`wl-paste --version` prints `wl-clipboard 2.2.1`);
- upstream source at tag v2.2.1,
  commit `3eb912c274042cd5deed6b478b39908a12f37498`.

Harness and failing case:

- The hidden KWin session starts KWin with `--virtual`,
  `FocusStealingPreventionLevel=4`,
  its own home,
  runtime folder and private session bus.
- The song menu test as at commit `b91cedf568e` starts the built player,
  whose window holds the keyboard,
  copies `First Tone.wav`,
  and runs `wl-paste --no-newline` with `WAYLAND_DEBUG=1`:
  `cargo nextest run --test a_song_menu_takes_the_keyboard_in_a_hidden_kwin --run-ignored ignored-only`.
- It failed after 67.78 s at the `wl-paste` step with `wl-paste did not answer within 60s`.
  The `wl-paste` trace bound `wl_data_device_manager` #7,
  ignored `ext_data_control_manager_v1` global #15,
  created `wl-clipboard` toplevel #14,
  and ended at `wl_surface#12.commit()` with no keyboard enter and no selection event.

Working cases on the same KWin 6.6.7:

- `wl-paste --no-newline` with no competing window in the hidden session
  got `wl_keyboard.enter`,
  then `wl_data_device.selection(nil)`,
  and exited 1 with `Nothing is copied`.
  The binary and the display work;
  only the focus-dependent `wl_data_device` path fails when another window holds the keyboard.
- The helper's clipboard reader
  (`HiddenKwin::clipboard_text`,
  `package/hidden-kwin-session/starting-a-program-in-a-test-rust/src/kwin_clipboard.rs`)
  binds `ext_data_control_manager_v1`,
  receives the selection without keyboard focus,
  and answers text another client put on the clipboard,
  including letters beyond ASCII and text longer than one pipe buffer;
  an empty clipboard answers nothing.
  `cargo nextest run --test clipboard --run-ignored ignored-only` passed on this KWin.
- `a_song_menu_takes_the_keyboard_in_a_hidden_kwin` passed on this KWin both without and with the `breeze` package.

## Verified workarounds

Read the selection through `ext_data_control_manager_v1` as the helper does in
`package/hidden-kwin-session/starting-a-program-in-a-test-rust/src/kwin_clipboard.rs`.
That protocol's data device sends the selection without a window or keyboard focus,
so focus stealing prevention does not block it.
Tradeoffs:

- The compositor must offer `ext_data_control_manager_v1`.
  KWin 6.6.7 and KWin 6.8 offer it;
  a compositor offering only `zwlr_data_control_manager_v1` would need the `wlr` protocol instead.
- The reader asks for text MIME types only and returns nothing for a non-text offer.
- The reader reads the regular clipboard selection,
  not the primary selection.

## What does not work

- Waiting longer in `wl-paste`:
  the selection event depends on a keyboard enter that KWin never sends,
  so the wait never ends.
- Keeping `wl-paste` while lowering `FocusStealingPreventionLevel`:
  the test sets level 4 so its first window keeps the keyboard and no test depends on a focus race.
  Lowering it would weaken what the test checks.
- Choosing another protocol flag in `wl-paste`:
  2.2.1 has no `ext_data_control_manager_v1` interface to bind.

## Upstream filing decision

Nothing is filed:
the brief asks for nothing to be filed,
and upstream already merged
[bugaevc/wl-clipboard#255](https://github.com/bugaevc/wl-clipboard/pull/255#:~:text=Add%20support%20for%20ext-data-control-v1)
for `ext_data_control_manager_v1` support in 2.3.0.
A tracker search for `ext_data_control` in issues returned no open issue.
