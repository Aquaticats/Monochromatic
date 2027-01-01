/*
 A small Wayland client that maps one window and, after a pointer click on it,
 opens one 120 by 80 popup at (200, 100), optionally asking the compositor
 for an explicit keyboard grab. It paints the window 320 by 240 (smaller than
 the 400 by 300 screen so a click at the far corner lands on no surface), and
 prints every keyboard, pointer, button and popup event as its own line so a
 test can see which surface received what.

 In TS you'd write (pseudocode):
```ts
// A test client over a Wayland connection that logs input per surface.
```
*/

/* What: `#define _GNU_SOURCE` asks glibc to expose `memfd_create`. */
/* Why:  the client makes its pixel buffer in an anonymous memory file. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // no equivalent needed: Buffer.alloc is always available */
/* ``` */
#define _GNU_SOURCE

/* What: `#include <stdint.h>` brings in fixed-width integer types such as `uint32_t`. */
/* Why:  Wayland protocol fields and pixel values have exact widths. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // Built in: number is enough, but DataView needs explicit widths. */
/* ``` */
#include <stdint.h>
/* What: `#include <stdio.h>` brings in `printf`, `fflush` and `setvbuf`. */
/* Why:  the test reads the client's events from its standard output. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // console.log is built in. */
/* ``` */
#include <stdio.h>
/* What: `#include <stdlib.h>` brings in `strcmp` and `atoi`-style helpers; only `strcmp` is used here. */
/* Why:  the command-line option `--no-grab` chooses between a popping grab and none. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // process.argv is built in. */
/* ``` */
#include <stdlib.h>
/* What: `#include <string.h>` brings in `strcmp`. */
/* Why:  one argument word selects the popup mode. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // String comparison is built in. */
/* ``` */
#include <string.h>
/* What: `#include <unistd.h>` brings in `close`. */
/* Why:  closing the shared-memory file descriptor after the pool is made. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // fs.closeSync(fd) is built in. */
/* ``` */
#include <unistd.h>
/* What: `#include <sys/mman.h>` brings in `mmap` and `MAP_SHARED`. */
/* Why:  the client fills the pixel buffer shared with the compositor. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // Shared memory needs an OS call; Node has no direct mmap. */
/* ``` */
#include <sys/mman.h>
/* What: `#include <wayland-client.h>` brings in the generated Wayland client API and proxy types. */
/* Why:  it speaks the protocol through libwayland-client instead of raw bytes. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* import { Connection } from "wayland-client"; */
/* ``` */
#include <wayland-client.h>
/* What: `#include "xdg-shell-client-protocol.h"` brings in the generated xdg-shell client declarations. */
/* Why:  the window, popup and positioner objects are xdg-shell objects. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* // Generated protocol bindings for xdg-shell. */
/* ``` */
#include "xdg-shell-client-protocol.h"

/* The 400 by 300 screen leaves room below and right of the 320 by 240 window. */
#define WINDOW_WIDTH 320
#define WINDOW_HEIGHT 240
/* The popup is placed at this point of the window and has this pixel size. */
#define POPUP_X 200
#define POPUP_Y 100
#define POPUP_WIDTH 120
#define POPUP_HEIGHT 80
/* Evdev key code of Escape, which closes the popup like a toolkit menu does. */
#define KEY_ESCAPE 1

/* What: each global is a pointer to the client-side proxy object for one Wayland interface. */
/* Why:  every request names the proxy it is sent to, and listeners read the events they carry. */
struct wl_display *display;
struct wl_registry *registry;
struct wl_compositor *compositor;
struct wl_shm *shm;
struct xdg_wm_base *wm_base;
struct wl_seat *seat;
struct wl_keyboard *keyboard;
struct wl_pointer *pointer;
struct wl_surface *window_surface;
struct xdg_surface *window_xdg_surface;
struct xdg_toplevel *toplevel;

/* What: the popup's objects while it stands, or NULL when it is closed. */
/* Why:  the pointer click and Escape handlers both destroy them once. */
struct wl_surface *popup_surface;
struct xdg_surface *popup_xdg_surface;
struct xdg_popup *popup;
/* What: whether this run asks for the popup grab (`1`) or not (`0`). */
/* Why:  `--no-grab` keeps the keyboard on the window and proves the grab is what moves it. */
int popup_grab = 1;
/* What: the last pointer and keyboard surface names this client saw focused. */
/* Why:  each event line names the surface that received it. */
const char *pointer_focus = "none";
const char *keyboard_focus = "none";
/* What: whether the popup is already being created or has been painted. */
/* Why:  a click while it stands must not create a second one, and the configure event paints it once. */
int popup_started = 0;
int popup_painted = 0;

/* Print one event line and flush it so the test can read it while the client runs. */
/* What: `say` calls `printf` then `fflush`. */
/* Why:  standard output goes to a file and buffering would hide the line. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* const say = (line: string) => console.log(line); */
/* ``` */
void say(const char *line) {
  printf("%s\n", line);
  fflush(stdout);
}

/* Destroy the popup objects and mark it closed. */
/* What: tears down the xdg_popup, its xdg_surface and its wl_surface, then clears the pointers. */
/* Why:  both a client deciding (Escape) and the compositor dismissing (`popup_done`) go through one place. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* function closePopup() { if (!popup) return; popup.destroy(); xdgSurface.destroy(); surface.destroy(); popup = null; say("popup-closed"); } */
/* ``` */
void close_popup(void) {
  if (popup == NULL) {
    return;
  }
  /* What: `xdg_popup_destroy` and friends free the client proxies; the `NULL`s stop a second close. */
  /* Why:  destroying a proxy twice is a libwayland error. */
  xdg_popup_destroy(popup);
  xdg_surface_destroy(popup_xdg_surface);
  wl_surface_destroy(popup_surface);
  popup = NULL;
  popup_xdg_surface = NULL;
  popup_surface = NULL;
  say("popup-closed");
}

/* Paint one solid colour into a surface of the given size and commit it. */
/* What: makes an anonymous memory file, maps it, fills it with `colour`, wraps it in a shm pool and buffer, attaches it, commits and frees the wrapper objects. */
/* Why:  a Wayland surface becomes visible only after a buffer commit. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* function paint(surface, w, h, colour) { const fd = memfd(); mmap fill; attach; commit; } */
/* ``` */
void paint_surface(struct wl_surface *surface, int width, int height, uint32_t colour) {
  /* What: `stride` is the byte length of one pixel row: four bytes per pixel. */
  /* Why:  wl_shm buffer creation takes the row stride explicitly. */
  int stride = width * 4;
  int size = stride * height;
  /* What: `memfd_create` asks the kernel for an unnamed file descriptor; `ftruncate` sets its length. */
  /* Why:  the compositor reads the pixels from this file. */
  int descriptor = memfd_create("popup-grab-client", 0);
  if (descriptor < 0 || ftruncate(descriptor, size) < 0) {
    perror("shared memory");
    exit(1);
  }
  /* What: `mmap` maps the file into this process as read-write shared memory. */
  /* Why:  filling the mapping writes the pixels the compositor will show. */
  uint32_t *pixels = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, descriptor, 0);
  if (pixels == MAP_FAILED) {
    perror("mmap");
    exit(1);
  }
  /* What: the loop fills every pixel with one 32-bit colour value. */
  /* Why:  the test only needs a distinct solid colour for the window and the popup. */
  for (int index = 0; index < width * height; index++) {
    pixels[index] = colour;
  }
  munmap(pixels, size);
  /* What: `wl_shm_create_pool` wraps the file; `wl_shm_pool_create_buffer` describes a rectangle inside it. */
  /* Why:  wl_surface_attach takes a wl_buffer, not raw memory. */
  struct wl_shm_pool *pool = wl_shm_create_pool(shm, descriptor, size);
  struct wl_buffer *buffer = wl_shm_pool_create_buffer(pool, 0, width, height, stride, WL_SHM_FORMAT_XRGB8888);
  wl_surface_attach(surface, buffer, 0, 0);
  wl_surface_damage_buffer(surface, 0, 0, width, height);
  wl_surface_commit(surface);
  wl_display_flush(display);
  /* What: the compositor holds its own reference to the buffer, so the client can free these proxies and close the file. */
  /* Why:  leaving them open would leak a descriptor per paint. */
  wl_buffer_destroy(buffer);
  wl_shm_pool_destroy(pool);
  close(descriptor);
}

/* Answer the compositor's ping so it does not treat this client as unresponsive. */
/* What: `xdg_wm_base_pong` echoes the serial of the ping. */
/* Why:  the protocol requires every ping to be answered. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* wmBase.onPing((serial) => wmBase.pong(serial)); */
/* ``` */
void wm_ping(void *data, struct xdg_wm_base *base, uint32_t serial) {
  xdg_wm_base_pong(base, serial);
}
struct xdg_wm_base_listener wm_listener = {wm_ping};

/* Acknowledge the window's configure and paint it once. */
/* What: `xdg_surface_ack_configure` answers the serial; then `paint_surface` commits the window's first frame. */
/* Why:  a client must ack a configure before committing its first buffer. */
void window_surface_configure(void *data, struct xdg_surface *surface, uint32_t serial) {
  xdg_surface_ack_configure(surface, serial);
  static int painted = 0;
  if (!painted) {
    painted = 1;
    paint_surface(window_surface, WINDOW_WIDTH, WINDOW_HEIGHT, 0xFF204060u);
    say("window-ready");
  }
}
struct xdg_surface_listener window_surface_listener = {window_surface_configure};

/* Ignore the size the compositor asks for so the window stays smaller than the screen, and stop on close. */
/* What: `toplevel_configure` ignores width and height; `toplevel_close` is a no-op because the test ends the session. */
/* Why:  a 320 by 240 window leaves an empty corner for the dismissal click. */
void toplevel_configure(void *data, struct xdg_toplevel *toplevel, int32_t width, int32_t height, struct wl_array *states) {}
void toplevel_close(void *data, struct xdg_toplevel *toplevel) {}
struct xdg_toplevel_listener toplevel_listener = {toplevel_configure, toplevel_close};

/* Acknowledge the popup's configure and paint it once in yellow. */
/* What: `popup_surface_configure` acks and commits a 120 by 80 yellow buffer, then prints `popup-ready`. */
/* Why:  the test waits for that line before sending keys or clicks to the open popup. */
void popup_surface_configure(void *data, struct xdg_surface *surface, uint32_t serial) {
  xdg_surface_ack_configure(surface, serial);
  if (!popup_painted) {
    popup_painted = 1;
    paint_surface(popup_surface, POPUP_WIDTH, POPUP_HEIGHT, 0xFFE0C040u);
    say("popup-ready");
  }
}
struct xdg_surface_listener popup_surface_listener = {popup_surface_configure};

/* Record the popup's configure geometry (unused) and close on `popup_done`. */
/* What: `popup_configure` does nothing; `popup_done` prints `popup-done` and destroys the popup objects. */
/* Why:  the protocol says a dismissed popup receives `popup_done` and the client must destroy the object. */
void popup_configure(void *data, struct xdg_popup *xdg_popup, int32_t x, int32_t y, int32_t width, int32_t height) {}
void popup_done(void *data, struct xdg_popup *xdg_popup) {
  say("popup-done");
  close_popup();
}
struct xdg_popup_listener popup_listener = {popup_configure, popup_done};

/* Create the popup under the window and, in grab mode, ask for its keyboard grab before the first commit. */
/* What: builds a positioner, creates a wl_surface/xdg_surface/xdg_popup under the window, optionally calls `xdg_popup_grab` with the click serial, then commits the popup surface once without a buffer. */
/* Why:  the protocol allows `xdg_popup.grab` only before the popup is mapped (committed with a buffer), and asks for a user-action serial, which the click supplied. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* function createPopup(serial) { positioner...; surface; xdgSurface; popup; if (popupGrab) popup.grab(seat, serial); surface.commit(); } */
/* ``` */
void create_popup(uint32_t serial) {
  popup_started = 1;
  /* What: `xdg_wm_base_create_positioner` creates the positioner object that describes size and placement. */
  /* Why:  xdg_surface_get_popup requires one and reads its rules at request time. */
  struct xdg_positioner *positioner = xdg_wm_base_create_positioner(wm_base);
  xdg_positioner_set_size(positioner, POPUP_WIDTH, POPUP_HEIGHT);
  xdg_positioner_set_anchor_rect(positioner, POPUP_X, POPUP_Y, 1, 1);
  xdg_positioner_set_anchor(positioner, XDG_POSITIONER_ANCHOR_TOP_LEFT);
  xdg_positioner_set_gravity(positioner, XDG_POSITIONER_GRAVITY_BOTTOM_RIGHT);
  /* What: `wl_compositor_create_surface` makes the popup's surface; `xdg_wm_base_get_xdg_surface` gives it an xdg role. */
  /* Why:  xdg_surface_get_popup turns that xdg_surface into a popup of the window's xdg_surface. */
  popup_surface = wl_compositor_create_surface(compositor);
  popup_xdg_surface = xdg_wm_base_get_xdg_surface(wm_base, popup_surface);
  xdg_surface_add_listener(popup_xdg_surface, &popup_surface_listener, NULL);
  popup = xdg_surface_get_popup(popup_xdg_surface, window_xdg_surface, positioner);
  xdg_popup_add_listener(popup, &popup_listener, NULL);
  /* What: `xdg_positioner_destroy` frees the positioner after `get_popup` copied its data. */
  /* Why:  the positioner is not needed after the popup exists. */
  xdg_positioner_destroy(positioner);
  if (popup_grab) {
    /* What: `xdg_popup_grab` requests the explicit keyboard grab with the pointer click's serial. */
    /* Why:  the compositor routes keys to the popup only while it holds this grab. */
    xdg_popup_grab(popup, seat, serial);
    say("popup-created grab");
  } else {
    say("popup-created no-grab");
  }
  /* What: the first `wl_surface_commit` without a buffer asks the compositor for the popup's initial configure. */
  /* Why:  the compositor sends `xdg_surface.configure` only after that commit. */
  wl_surface_commit(popup_surface);
  wl_display_flush(display);
}

/* Name a surface from the client's point of view. */
/* What: compares a `wl_surface *` with the two known surfaces. */
/* Why:  every keyboard enter, pointer enter and button line names the surface involved. */
/* In TS you'd write (pseudocode): */
/* ```ts */
/* const nameOf = (surface) => surface === popupSurface ? "popup" : surface === windowSurface ? "window" : "other"; */
/* ``` */
const char *surface_name(struct wl_surface *surface) {
  if (surface == popup_surface) {
    return "popup";
  }
  if (surface == window_surface) {
    return "window";
  }
  return "other";
}

/* Remember the pointer or keyboard surface that entered and print the line. */
/* What: `keyboard_enter`/`pointer_enter` update the matching focus name and print `keyboard-enter NAME` or `pointer-enter NAME`. */
/* Why:  the test checks which surface gets the keyboard after the popup opens and after it closes. */
void keyboard_enter(void *data, struct wl_keyboard *kb, uint32_t serial, struct wl_surface *surface, struct wl_array *keys) {
  keyboard_focus = surface_name(surface);
  char line[64];
  snprintf(line, sizeof(line), "keyboard-enter %s", keyboard_focus);
  say(line);
}
void keyboard_leave(void *data, struct wl_keyboard *kb, uint32_t serial, struct wl_surface *surface) {
  char line[64];
  snprintf(line, sizeof(line), "keyboard-leave %s", surface_name(surface));
  say(line);
  keyboard_focus = "none";
}
void pointer_enter(void *data, struct wl_pointer *ptr, uint32_t serial, struct wl_surface *surface, wl_fixed_t x, wl_fixed_t y) {
  pointer_focus = surface_name(surface);
  char line[96];
  snprintf(line, sizeof(line), "pointer-enter %s %d %d", pointer_focus, wl_fixed_to_int(x), wl_fixed_to_int(y));
  say(line);
}
void pointer_leave(void *data, struct wl_pointer *ptr, uint32_t serial, struct wl_surface *surface) {
  char line[64];
  snprintf(line, sizeof(line), "pointer-leave %s", surface_name(surface));
  say(line);
  pointer_focus = "none";
}

/* Print a key event and close a focused popup on Escape. */
/* What: `keyboard_key` prints `key FOCUS KEY STATE`, and on a pressed Escape with the popup focused destroys the popup. */
/* Why:  the test checks keys reach the popup while grabbed and the window after the popup closes. */
void keyboard_key(void *data, struct wl_keyboard *kb, uint32_t serial, uint32_t time, uint32_t key, uint32_t state) {
  char line[96];
  snprintf(line, sizeof(line), "key %s %u %u", keyboard_focus, key, state);
  say(line);
  if (key == KEY_ESCAPE && state == WL_KEYBOARD_KEY_STATE_PRESSED && popup != NULL && strcmp(keyboard_focus, "popup") == 0) {
    close_popup();
  }
}
void keyboard_keymap(void *data, struct wl_keyboard *kb, uint32_t format, int32_t fd, uint32_t size) {
  if (format == WL_KEYBOARD_KEYMAP_FORMAT_XKB_V1) {
    close(fd);
  }
}
void keyboard_modifiers(void *data, struct wl_keyboard *kb, uint32_t serial, uint32_t depressed, uint32_t latched, uint32_t locked, uint32_t group) {}
void keyboard_repeat_info(void *data, struct wl_keyboard *kb, int32_t rate, int32_t delay) {}
struct wl_keyboard_listener keyboard_listener = {
  keyboard_keymap,
  keyboard_enter,
  keyboard_leave,
  keyboard_key,
  keyboard_modifiers,
  keyboard_repeat_info,
};

/* Print a button event and open the popup on the first window press. */
/* What: `pointer_button` prints `button FOCUS BUTTON STATE`; on a pressed left button on the window it calls `create_popup` with the event serial. */
/* Why:  the protocol wants the grab request in response to a real user button press, and the test performs a real click through the compositor. */
void pointer_button(void *data, struct wl_pointer *ptr, uint32_t serial, uint32_t time, uint32_t button, uint32_t state) {
  char line[96];
  snprintf(line, sizeof(line), "button %s %u %u", pointer_focus, button, state);
  say(line);
  if (button == 272 && state == WL_POINTER_BUTTON_STATE_PRESSED && strcmp(pointer_focus, "window") == 0 && !popup_started) {
    create_popup(serial);
  }
}
void pointer_axis(void *data, struct wl_pointer *ptr, uint32_t time, uint32_t axis, wl_fixed_t value) {}
void pointer_frame(void *data, struct wl_pointer *ptr) {}
void pointer_axis_source(void *data, struct wl_pointer *ptr, uint32_t source) {}
void pointer_axis_stop(void *data, struct wl_pointer *ptr, uint32_t time, uint32_t axis) {}
void pointer_axis_discrete(void *data, struct wl_pointer *ptr, uint32_t axis, int32_t discrete) {}
/* Print the pointer's surface-local position so a test can see where a click landed. */
/* What: `pointer_motion` converts the Wayland fixed-point coordinates with `wl_fixed_to_int` and prints `motion X Y`. */
/* Why:  after a popup closes, a stale pointer grab would restore the old position instead of the real move. */
void pointer_motion(void *data, struct wl_pointer *ptr, uint32_t time, wl_fixed_t x, wl_fixed_t y) {
  char line[96];
  snprintf(line, sizeof(line), "motion %d %d", wl_fixed_to_int(x), wl_fixed_to_int(y));
  say(line);
}
struct wl_pointer_listener pointer_listener = {
  pointer_enter,
  pointer_leave,
  pointer_motion,
  pointer_button,
  pointer_axis,
  pointer_frame,
  pointer_axis_source,
  pointer_axis_stop,
  pointer_axis_discrete,
};

/* Bind the seat's keyboard and pointer when the seat announces them. */
/* What: `seat_capabilities` creates the wl_keyboard and wl_pointer objects once when the capability bits are set. */
/* Why:  input events arrive on these child objects, not on wl_seat itself. */
void seat_capabilities(void *data, struct wl_seat *s, uint32_t capabilities) {
  if ((capabilities & WL_SEAT_CAPABILITY_KEYBOARD) && !keyboard) {
    keyboard = wl_seat_get_keyboard(s);
    wl_keyboard_add_listener(keyboard, &keyboard_listener, NULL);
  }
  if ((capabilities & WL_SEAT_CAPABILITY_POINTER) && !pointer) {
    pointer = wl_seat_get_pointer(s);
    wl_pointer_add_listener(pointer, &pointer_listener, NULL);
  }
}
void seat_name(void *data, struct wl_seat *s, const char *name) {}
struct wl_seat_listener seat_listener = {seat_capabilities, seat_name};

/* Bind each global the client needs by its interface name. */
/* What: `registry_global` binds wl_compositor, wl_shm, xdg_wm_base and wl_seat. */
/* Why:  the client creates surfaces and input objects only after its globals exist. */
void registry_global(void *data, struct wl_registry *reg, uint32_t name, const char *interface, uint32_t version) {
  if (strcmp(interface, wl_compositor_interface.name) == 0) {
    compositor = wl_registry_bind(reg, name, &wl_compositor_interface, 4);
  } else if (strcmp(interface, wl_shm_interface.name) == 0) {
    shm = wl_registry_bind(reg, name, &wl_shm_interface, 1);
  } else if (strcmp(interface, xdg_wm_base_interface.name) == 0) {
    wm_base = wl_registry_bind(reg, name, &xdg_wm_base_interface, 1);
    xdg_wm_base_add_listener(wm_base, &wm_listener, NULL);
  } else if (strcmp(interface, wl_seat_interface.name) == 0) {
    seat = wl_registry_bind(reg, name, &wl_seat_interface, 1);
    wl_seat_add_listener(seat, &seat_listener, NULL);
  }
}
void registry_remove(void *data, struct wl_registry *reg, uint32_t name) {}
struct wl_registry_listener registry_listener = {registry_global, registry_remove};

/* Connect, create the window and dispatch until the connection closes. */
/* What: reads `--no-grab`, connects to WAYLAND_DISPLAY, creates the 320 by 240 window, commits it and loops on `wl_display_dispatch`. */
/* Why:  the compositor closes the connection when the session ends, which ends this loop and the process. */
int main(int argc, char **argv) {
  for (int index = 1; index < argc; index++) {
    if (strcmp(argv[index], "--no-grab") == 0) {
      popup_grab = 0;
    }
  }
  display = wl_display_connect(NULL);
  if (!display) {
    perror("wl_display_connect");
    return 1;
  }
  registry = wl_display_get_registry(display);
  wl_registry_add_listener(registry, &registry_listener, NULL);
  /* What: two round trips deliver the globals and then the seat's capabilities. */
  /* Why:  binding the seat inside the first round trip queues the capability event for the next one. */
  wl_display_roundtrip(display);
  wl_display_roundtrip(display);
  if (!compositor || !shm || !wm_base || !seat) {
    fprintf(stderr, "missing Wayland globals\n");
    return 1;
  }
  window_surface = wl_compositor_create_surface(compositor);
  window_xdg_surface = xdg_wm_base_get_xdg_surface(wm_base, window_surface);
  xdg_surface_add_listener(window_xdg_surface, &window_surface_listener, NULL);
  toplevel = xdg_surface_get_toplevel(window_xdg_surface);
  xdg_toplevel_add_listener(toplevel, &toplevel_listener, NULL);
  xdg_toplevel_set_title(toplevel, "popup-grab-client");
  xdg_toplevel_set_app_id(toplevel, "popup-grab-client");
  wl_surface_commit(window_surface);
  wl_display_flush(display);
  while (wl_display_dispatch(display) != -1) {
  }
  return 0;
}
