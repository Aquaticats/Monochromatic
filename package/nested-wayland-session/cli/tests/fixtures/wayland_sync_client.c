// What: a small real Wayland client that asks the display for a sync callback
//       and reports, within a timeout, whether the server answered, refused in
//       the protocol, stayed silent or closed without a word.
// Why: the display socket's check must use the real Wayland client library so
//      the server's answer is read by a client that speaks the protocol.
//
// Exit codes:
//   0  the server sent wl_callback.done (it answered)
//   3  the server sent a Wayland protocol error (it refused in the protocol)
//   4  nothing arrived before the timeout (the server stayed silent)
//   5  the connection closed without a protocol error
//   2  connecting to the socket failed before the protocol started
#include <errno.h>
#include <poll.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <wayland-client.h>

struct sync_state {
  int done;
};

static void on_done(void *data, struct wl_callback *callback, uint32_t serial) {
  struct sync_state *state = data;
  (void)serial;
  state->done = 1;
  wl_callback_destroy(callback);
}

static const struct wl_callback_listener callback_listener = {
    .done = on_done,
};

static int64_t now_ms(void) {
  struct timespec ts;
  clock_gettime(CLOCK_MONOTONIC, &ts);
  return (int64_t)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

// Reads the server's error and answers the exit code that names what happened.
static int failure_code(struct wl_display *display) {
  int error = wl_display_get_error(display);
  if (error == EPROTO) {
    return 3;
  }
  return 5;
}

int main(int argc, char **argv) {
  if (argc != 2) {
    fprintf(stderr, "usage: wayland_sync_client <timeout_ms>\n");
    return 2;
  }
  int64_t timeout_ms = strtoll(argv[1], NULL, 10);
  struct wl_display *display = wl_display_connect(NULL);
  if (display == NULL) {
    fprintf(stderr, "wl_display_connect failed\n");
    return 2;
  }
  struct sync_state state = {0};
  struct wl_callback *callback = wl_display_sync(display);
  wl_callback_add_listener(callback, &callback_listener, &state);
  int64_t deadline = now_ms() + timeout_ms;
  while (!state.done) {
    if (wl_display_flush(display) == -1 && errno != EAGAIN) {
      int code = failure_code(display);
      wl_display_disconnect(display);
      return code;
    }
    while (wl_display_prepare_read(display) != 0) {
      if (wl_display_dispatch_pending(display) == -1) {
        int code = failure_code(display);
        wl_display_disconnect(display);
        return code;
      }
    }
    int64_t left = deadline - now_ms();
    if (left <= 0) {
      wl_display_cancel_read(display);
      wl_display_disconnect(display);
      return 4;
    }
    struct pollfd watched = {.fd = wl_display_get_fd(display), .events = POLLIN, .revents = 0};
    int ready = poll(&watched, 1, (int)left);
    if (ready < 0 && errno == EINTR) {
      wl_display_cancel_read(display);
      continue;
    }
    if (ready == 0) {
      wl_display_cancel_read(display);
      wl_display_disconnect(display);
      return 4;
    }
    if (ready < 0) {
      wl_display_cancel_read(display);
      wl_display_disconnect(display);
      return 5;
    }
    if (wl_display_read_events(display) == -1) {
      int code = failure_code(display);
      wl_display_disconnect(display);
      return code;
    }
    if (wl_display_dispatch_pending(display) == -1) {
      int code = failure_code(display);
      wl_display_disconnect(display);
      return code;
    }
  }
  wl_display_disconnect(display);
  return 0;
}
