/*
 A small Wayland client for the input-method tests. It maps one xdg-shell window,
 paints a field, and speaks text-input-v3: it enables text input when focused,
 reports a caret rectangle, draws the unfinished preedit letters into the field,
 and records committed text. Every text-input event is printed to stdout so a
 test can read what reached the client without decoding the window.
*/
#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/mman.h>
#include <wayland-client.h>
#include "xdg-shell-client-protocol.h"
#include "text-input-unstable-v3-client-protocol.h"

static struct wl_display *display;
static struct wl_compositor *compositor;
static struct wl_shm *shm;
static struct xdg_wm_base *wm_base;
static struct wl_seat *seat;
static struct zwp_text_input_manager_v3 *text_input_manager;
static struct zwp_text_input_v3 *text_input;
static struct wl_surface *surface;
static struct xdg_surface *xdg_surface;
static int width = 640;
static int height = 360;
static int running = 1;
static int configured = 0;
static int enabled = 0;
static char preedit[512];
static char committed_raw[1024];
static char committed_drawn[1024];

/* A 5x7 bitmap for the lowercase letters a preedit can show. */
static const unsigned char glyphs[26][5] = {
  {0x00,0x00,0x1E,0x01,0x1F}, /* a */
  {0x10,0x10,0x1E,0x11,0x1E}, /* b */
  {0x00,0x00,0x1E,0x10,0x1E}, /* c */
  {0x01,0x01,0x1E,0x11,0x1E}, /* d */
  {0x00,0x00,0x1E,0x15,0x1E}, /* e */
  {0x0E,0x10,0x1C,0x10,0x10}, /* f */
  {0x00,0x00,0x1E,0x11,0x1F}, /* g */
  {0x10,0x10,0x1E,0x11,0x11}, /* h */
  {0x04,0x00,0x0C,0x04,0x0E}, /* i */
  {0x02,0x00,0x06,0x02,0x0E}, /* j */
  {0x10,0x10,0x12,0x1C,0x12}, /* k */
  {0x0C,0x04,0x04,0x04,0x0E}, /* l */
  {0x00,0x00,0x1E,0x15,0x15}, /* m */
  {0x00,0x00,0x1E,0x11,0x11}, /* n */
  {0x00,0x00,0x1E,0x11,0x1E}, /* o */
  {0x00,0x00,0x1E,0x11,0x1F}, /* p */
  {0x00,0x00,0x1E,0x11,0x1F}, /* q */
  {0x00,0x00,0x1E,0x10,0x10}, /* r */
  {0x00,0x00,0x0E,0x1C,0x1E}, /* s */
  {0x08,0x08,0x1C,0x08,0x0E}, /* t */
  {0x00,0x00,0x11,0x11,0x1F}, /* u */
  {0x00,0x00,0x11,0x11,0x0E}, /* v */
  {0x00,0x00,0x15,0x15,0x1E}, /* w */
  {0x00,0x00,0x11,0x0E,0x11}, /* x */
  {0x00,0x00,0x11,0x1F,0x01}, /* y */
  {0x00,0x00,0x1F,0x04,0x1F}, /* z */
};

/* Count the Unicode code points in one UTF-8 string and the byte length of its first n. */
static int utf8_length(const char *text) {
  int count = 0;
  const unsigned char *p = (const unsigned char *)text;
  while (*p) {
    if ((*p & 0xC0) != 0x80) count++;
    p++;
  }
  return count;
}

static void put_pixel(uint32_t *pixels, int x, int y, uint32_t color) {
  if (x < 0 || y < 0 || x >= width || y >= height) return;
  pixels[y * width + x] = color;
}

static void fill_rect(uint32_t *pixels, int x, int y, int w, int h, uint32_t color) {
  for (int row = y; row < y + h; row++) {
    for (int column = x; column < x + w; column++) put_pixel(pixels, column, row, color);
  }
}

static void draw_glyph(uint32_t *pixels, int x, int y, char character, uint32_t color) {
  if (character < 'a' || character > 'z') return;
  const unsigned char *glyph = glyphs[character - 'a'];
  for (int column = 0; column < 5; column++) {
    for (int row = 0; row < 7; row++) {
      if (glyph[column] & (1 << row)) {
        fill_rect(pixels, x + column * 2, y + row * 2, 2, 2, color);
      }
    }
  }
}

static void paint(void) {
  if (!configured) return;
  int stride = width * 4;
  int size = stride * height;
  int fd = memfd_create("text-input-client", 0);
  if (fd < 0 || ftruncate(fd, size) < 0) {
    perror("shared memory");
    exit(1);
  }
  uint32_t *pixels = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
  if (pixels == MAP_FAILED) {
    perror("mmap");
    exit(1);
  }
  fill_rect(pixels, 0, 0, width, height, 0xFF204060u);
  fill_rect(pixels, 80, 60, 360, 48, 0xFF305070u);
  fill_rect(pixels, 80, 60, 360, 2, 0xFF000000u);
  fill_rect(pixels, 80, 106, 360, 2, 0xFF000000u);
  /* Draw the unfinished letters in white inside the field. */
  int x = 90;
  for (const char *p = preedit; *p && x < 420; p++) {
    draw_glyph(pixels, x, 74, *p, 0xFFFFFFFFu);
    x += 12;
  }
  /* Draw a green block per committed code point when no preedit is showing. */
  if (preedit[0] == '\0') {
    int count = utf8_length(committed_drawn);
    for (int index = 0; index < count && 90 + index * 16 < 430; index++) {
      fill_rect(pixels, 90 + index * 16, 74, 10, 14, 0xFF40C060u);
    }
  }
  munmap(pixels, size);
  struct wl_shm_pool *pool = wl_shm_create_pool(shm, fd, size);
  struct wl_buffer *buffer = wl_shm_pool_create_buffer(pool, 0, width, height, stride, WL_SHM_FORMAT_XRGB8888);
  wl_surface_attach(surface, buffer, 0, 0);
  wl_surface_damage_buffer(surface, 0, 0, width, height);
  wl_surface_commit(surface);
  wl_display_flush(display);
  wl_buffer_destroy(buffer);
  wl_shm_pool_destroy(pool);
  close(fd);
}

static void wm_ping(void *data, struct xdg_wm_base *base, uint32_t serial) {
  xdg_wm_base_pong(base, serial);
}
static const struct xdg_wm_base_listener wm_listener = {wm_ping};

static void surface_configure(void *data, struct xdg_surface *s, uint32_t serial) {
  xdg_surface_ack_configure(s, serial);
  configured = 1;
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

static void text_input_enter(void *data, struct zwp_text_input_v3 *ti, struct wl_surface *s) {
  enabled = 1;
  zwp_text_input_v3_enable(ti);
  zwp_text_input_v3_set_cursor_rectangle(ti, 100, 104, 2, 24);
  zwp_text_input_v3_commit(ti);
  printf("ENTER\n");
  fflush(stdout);
}

static void text_input_leave(void *data, struct zwp_text_input_v3 *ti, struct wl_surface *s) {
  enabled = 0;
  zwp_text_input_v3_disable(ti);
  zwp_text_input_v3_commit(ti);
  printf("LEAVE\n");
  fflush(stdout);
}

static void text_input_commit_string(void *data, struct zwp_text_input_v3 *ti, const char *text) {
  if (text && text[0]) {
    snprintf(committed_raw, sizeof(committed_raw), "%s", text);
    snprintf(committed_drawn, sizeof(committed_drawn), "%s", text);
    printf("COMMIT %s\n", text);
    fflush(stdout);
  }
}

static void text_input_set_preedit(void *data, struct zwp_text_input_v3 *ti, const char *text, int32_t begin, int32_t end) {
  snprintf(preedit, sizeof(preedit), "%s", text ? text : "");
  printf("PREEDIT %s\n", preedit);
  fflush(stdout);
}

static void text_input_delete_surrounding(void *data, struct zwp_text_input_v3 *ti, uint32_t before, uint32_t after) {
  printf("DELETE %u %u\n", before, after);
  fflush(stdout);
}

static void text_input_done(void *data, struct zwp_text_input_v3 *ti) {
  printf("DONE\n");
  fflush(stdout);
  paint();
}

static const struct zwp_text_input_v3_listener text_input_listener = {
  text_input_enter,
  text_input_leave,
  text_input_commit_string,
  text_input_set_preedit,
  text_input_delete_surrounding,
  text_input_done,
};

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
  } else if (strcmp(interface, zwp_text_input_manager_v3_interface.name) == 0) {
    text_input_manager = wl_registry_bind(registry, name, &zwp_text_input_manager_v3_interface, 1);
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
  if (!compositor || !shm || !wm_base || !seat) {
    fprintf(stderr, "the compositor lacks wl_compositor, wl_shm, xdg_wm_base or wl_seat\n");
    return 1;
  }
  if (!text_input_manager) {
    fprintf(stderr, "the compositor has no zwp_text_input_manager_v3\n");
    return 1;
  }
  text_input = zwp_text_input_manager_v3_get_text_input(text_input_manager, seat);
  zwp_text_input_v3_add_listener(text_input, &text_input_listener, NULL);
  surface = wl_compositor_create_surface(compositor);
  xdg_surface = xdg_wm_base_get_xdg_surface(wm_base, surface);
  xdg_surface_add_listener(xdg_surface, &surface_listener, NULL);
  struct xdg_toplevel *toplevel = xdg_surface_get_toplevel(xdg_surface);
  xdg_toplevel_add_listener(toplevel, &toplevel_listener, NULL);
  xdg_toplevel_set_title(toplevel, "text-input-client");
  xdg_toplevel_set_app_id(toplevel, "text-input-client");
  wl_surface_commit(surface);
  while (running && wl_display_dispatch(display) != -1) {}
  return 0;
}
