/**
 Records a headless session hosting a small Wayland client, a screenshot of
 its window, typed input that recolours it, and a second screenshot.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Control socket path inside the invented home.
 */
const SOCKET = 'nws.sock';

/**
 File holding the session's log and the client's own painted lines.
 */
const SESSION_LOG = 'nws.log';

/**
 Startup of the invented home's `.bashrc`, which generates the xdg-shell
 client code and compiles the small Wayland client before the first prompt.
 */
const HOME_BASHRC = [
  'mkdir --parents wl',
  'wayland-scanner client-header /usr/share/wayland-protocols/stable/xdg-shell/xdg-shell.xml wl/xdg-shell-client-protocol.h',
  'wayland-scanner private-code /usr/share/wayland-protocols/stable/xdg-shell/xdg-shell.xml wl/xdg-shell-protocol.c',
  'gcc -O2 -Wall -Iwl -o tiny-window tiny-window.c wl/xdg-shell-protocol.c -lwayland-client',
  '',
].join('\n',);

/**
 Command that starts the headless session in the background with stderr and
 stdout kept in the log file.
 */
const START_SESSION = [
  '( RUST_LOG=warn monochromatic-nested-wayland-session --headless --gpu software',
  `--size 320x200 --socket ${SOCKET} -- ./tiny-window > ${SESSION_LOG} 2>&1 & )`,
].join(' ',);

/**
 The same start in the shells that have no `( … & )`.
 */
const START_SESSION_IN_SHELL = {
  fish: [
    'RUST_LOG=warn monochromatic-nested-wayland-session --headless --gpu software',
    `--size 320x200 --socket ${SOCKET} -- ./tiny-window > ${SESSION_LOG} 2>&1 & disown`,
  ].join(' ',),
  pwsh: [
    '$env:RUST_LOG = "warn"; Start-Process monochromatic-nested-wayland-session',
    `-RedirectStandardError ${SESSION_LOG} -RedirectStandardOutput nws.out`,
    `-ArgumentList "--headless --gpu software --size 320x200 --socket ${SOCKET} -- ./tiny-window"`,
  ].join(' ',),
} as const;

/**
 Command that waits until the background session has logged the client's first
 paint line.
 */
const WAIT_FOR_FIRST_PAINT =
  `until grep -q '^painted ' ${SESSION_LOG} 2>/dev/null; do sleep 0.1; done`;

/**
 Command that waits until the client has painted after the typed `r` key.
 */
const WAIT_FOR_REPAINT =
  `until grep -q '^painted red=0' ${SESSION_LOG}; do sleep 0.1; done`;

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'headless-screenshot-and-input',
  title: 'A headless session photographs its client and recolours it after typed r',
  columns: 100,
  rows: 26,
  container: {
    packages: [
      'mesa',
      'wayland',
      'libxkbcommon',
      'wayland-protocols',
      'openbsd-netcat',
    ],
  },
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'tiny-window.c',
      from: 'files/tiny-window.c',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt after the client compiled',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'head -n 7 tiny-window.c',
    },
    {
      kind: 'waitFor',
      text: 'red, green and blue bit on the r, g and b keys',
      label: 'summary of the tiny client',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after showing the client source',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: START_SESSION,
      inShell: START_SESSION_IN_SHELL,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after starting the background session',
    },
    {
      kind: 'type',
      text: WAIT_FOR_FIRST_PAINT,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the client first painted',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `bat ${SESSION_LOG}`,
    },
    {
      kind: 'waitFor',
      text: 'painted red=1 green=1 blue=0 width=320 height=200',
      label: 'client paint line in the session log',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the session log',
    },
    {
      kind: 'type',
      text: `printf 'screenshot before.png\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the first screenshot',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `printf 'type r\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after typing r into the client',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: WAIT_FOR_REPAINT,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the client repainted',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `printf 'screenshot after.png\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the second screenshot',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `tail -n 1 ${SESSION_LOG}`,
    },
    {
      kind: 'waitFor',
      text: 'painted red=0 green=1 blue=0 width=320 height=200',
      label: 'client paint line after the typed key',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the last client paint line',
    },
    {
      kind: 'type',
      text: 'file before.png after.png',
    },
    {
      kind: 'waitFor',
      text: 'before.png: PNG image data, 320 x 200, 8-bit/color RGBA, non-interlaced',
      label: 'the first screenshot is a PNG',
      readingPauseMs: 1,
    },
    {
      kind: 'waitFor',
      text: 'after.png:  PNG image data, 320 x 200, 8-bit/color RGBA, non-interlaced',
      label: 'the second screenshot is a PNG',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after checking the screenshot',
    },
    {
      kind: 'type',
      text: `printf 'quit\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after quitting the session',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
