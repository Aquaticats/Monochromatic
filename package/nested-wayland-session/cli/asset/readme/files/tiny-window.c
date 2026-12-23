/*
 A tiny Wayland client for the README recordings of the nested session
 compositor. It maps one xdg-shell window, fills it with a colour built from
 three channel bits, draws a contrasting square in the middle, and toggles the
 red, green and blue bit on the r, g and b keys; q or Escape closes the window.
 Every time it paints it prints one line naming the colour and the size.
*/
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/mman.h>
#include <wayland-client.h>
#include "xdg-shell-client-protocol.h"

static struct wl_display *display;
static struct wl_compositor *compositor;
static struct wl_shm *shm;
static struct xdg_wm_base *wm_base;
static struct wl_seat *seat;
static struct wl_surface *surface;
static struct xdg_surface *xdg_surface;
static int channel[3] = {1, 1, 0};
static int width = 320;
static int height = 200;
static int running = 1;

static void paint(void) {
  int stride = width * 4;
  int size = stride * height;
  int fd = memfd_create("tiny-window", 0);
  if (fd < 0 || ftruncate(fd, size) < 0) {
    perror("shared memory");
    exit(1);
  }
  uint32_t *pixels = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
  if (pixels == MAP_FAILED) {
    perror("mmap");
    exit(1);
  }
  uint32_t red = channel[0] ? 0xE0 : 0x20;
  uint32_t green = channel[1] ? 0xC0 : 0x40;
  uint32_t blue = channel[2] ? 0x40 : 0x60;
  uint32_t background = 0xFF000000u | (red << 16) | (green << 8) | blue;
  uint32_t inner = 0xFF000000u | ((0xFF - red) << 16) | ((0xFF - green) << 8) | (0xFF - blue);
  for (int y = 0; y < height; y++) {
    for (int x = 0; x < width; x++) {
      int inside = x >= width / 4 && x < width * 3 / 4 && y >= height / 4 && y < height * 3 / 4;
      pixels[y * width + x] = inside ? inner : background;
    }
  }
  munmap(pixels, size);
  struct wl_shm_pool *pool = wl_shm_create_pool(shm, fd, size);
  struct wl_buffer *buffer = wl_shm_pool_create_buffer(pool, 0, width, height, stride, WL_SHM_FORMAT_XRGB8888);
  wl_surface_attach(surface, buffer, 0, 0);
  wl_surface_damage_buffer(surface, 0, 0, width, height);
  wl_surface_commit(surface);
  wl_display_flush(display);
  printf("painted red=%d green=%d blue=%d width=%d height=%d\n", channel[0], channel[1], channel[2], width, height);
  fflush(stdout);
}

static void wm_ping(void *data, struct xdg_wm_base *base, uint32_t serial) {
  xdg_wm_base_pong(base, serial);
}
static const struct xdg_wm_base_listener wm_listener = {wm_ping};

static void surface_configure(void *data, struct xdg_surface *s, uint32_t serial) {
  xdg_surface_ack_configure(s, serial);
  paint();
}
static const struct xdg_surface_listener surface_listener = {surface_configure};

static void toplevel_configure(void *data, struct xdg_toplevel *t, int32_t w, int32_t h, struct wl_array *states) {
  if (w > 0 && h > 0) {
    width = w;
    height = h;
  }
}
static void toplevel_close(void *data, struct xdg_toplevel *t) {
  running = 0;
}
static const struct xdg_toplevel_listener toplevel_listener = {toplevel_configure, toplevel_close};

static void keymap(void *data, struct wl_keyboard *k, uint32_t format, int32_t fd, uint32_t size) {
  close(fd);
}
static void enter(void *data, struct wl_keyboard *k, uint32_t serial, struct wl_surface *s, struct wl_array *keys) {}
static void leave(void *data, struct wl_keyboard *k, uint32_t serial, struct wl_surface *s) {}
static void modifiers(void *data, struct wl_keyboard *k, uint32_t serial, uint32_t dep, uint32_t lat, uint32_t lock, uint32_t group) {}
static void key(void *data, struct wl_keyboard *k, uint32_t serial, uint32_t time, uint32_t code, uint32_t state) {
  if (state != WL_KEYBOARD_KEY_STATE_PRESSED) return;
  if (code == 16 || code == 1) {
    running = 0;
    return;
  }
  if (code == 19) channel[0] = !channel[0];
  else if (code == 34) channel[1] = !channel[1];
  else if (code == 48) channel[2] = !channel[2];
  else return;
  paint();
}
static const struct wl_keyboard_listener keyboard_listener = {keymap, enter, leave, key, modifiers};

static void seat_capabilities(void *data, struct wl_seat *s, uint32_t caps) {
  if (caps & WL_SEAT_CAPABILITY_KEYBOARD) {
    struct wl_keyboard *keyboard = wl_seat_get_keyboard(s);
    wl_keyboard_add_listener(keyboard, &keyboard_listener, NULL);
  }
}
static void seat_name(void *data, struct wl_seat *s, const char *name) {}
static const struct wl_seat_listener seat_listener = {seat_capabilities, seat_name};

static void registry_global(void *data, struct wl_registry *registry, uint32_t name, const char *interface, uint32_t version) {
  if (strcmp(interface, wl_compositor_interface.name) == 0) {
    compositor = wl_registry_bind(registry, name, &wl_compositor_interface, 4);
  } else if (strcmp(interface, wl_shm_interface.name) == 0) {
    shm = wl_registry_bind(registry, name, &wl_shm_interface, 1);
  } else if (strcmp(interface, xdg_wm_base_interface.name) == 0) {
    wm_base = wl_registry_bind(registry, name, &xdg_wm_base_interface, 1);
    xdg_wm_base_add_listener(wm_base, &wm_listener, NULL);
  } else if (strcmp(interface, wl_seat_interface.name) == 0) {
    seat = wl_registry_bind(registry, name, &wl_seat_interface, 1);
    wl_seat_add_listener(seat, &seat_listener, NULL);
  }
}
static void registry_remove(void *data, struct wl_registry *registry, uint32_t name) {}
static const struct wl_registry_listener registry_listener = {registry_global, registry_remove};

int main(void) {
  display = wl_display_connect(NULL);
  if (!display) {
    fprintf(stderr, "cannot connect to WAYLAND_DISPLAY\n");
    return 1;
  }
  struct wl_registry *registry = wl_display_get_registry(display);
  wl_registry_add_listener(registry, &registry_listener, NULL);
  wl_display_roundtrip(display);
  if (!compositor || !shm || !wm_base) {
    fprintf(stderr, "the compositor lacks wl_compositor, wl_shm or xdg_wm_base\n");
    return 1;
  }
  surface = wl_compositor_create_surface(compositor);
  xdg_surface = xdg_wm_base_get_xdg_surface(wm_base, surface);
  xdg_surface_add_listener(xdg_surface, &surface_listener, NULL);
  struct xdg_toplevel *toplevel = xdg_surface_get_toplevel(xdg_surface);
  xdg_toplevel_add_listener(toplevel, &toplevel_listener, NULL);
  xdg_toplevel_set_title(toplevel, "tiny-window");
  xdg_toplevel_set_app_id(toplevel, "tiny-window");
  wl_surface_commit(surface);
  while (running && wl_display_dispatch(display) != -1) {}
  return 0;
}
