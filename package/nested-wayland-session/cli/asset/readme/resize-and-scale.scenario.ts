/**
 Records a headless session whose screen is resized and whose output scale
 changes while the small Wayland client runs, with a screenshot after each
 change.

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
 Command that waits until the client has painted at the new size after the
 resize.
 */
const WAIT_FOR_RESIZE =
  `until grep -q 'width=480 height=240' ${SESSION_LOG}; do sleep 0.1; done`;

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'resize-and-scale',
  title: 'resizing the screen and switching the output scale change the captured size',
  columns: 100,
  rows: 23,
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
      text: `printf 'screenshot start.png\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the first screenshot',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `printf 'resize 480 240\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after resizing the screen',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: WAIT_FOR_RESIZE,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the client painted at the new size',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `tail -n 1 ${SESSION_LOG}`,
    },
    {
      kind: 'waitFor',
      text: 'painted red=1 green=1 blue=0 width=480 height=240',
      label: 'the client painted at the resized dimensions',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the published resize line',
    },
    {
      kind: 'type',
      text: `printf 'screenshot resized.png\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the resized screenshot',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `printf 'scale 2\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitFor',
      text: 'ok changed',
      label: 'the scale changed',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after switching the output scale',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: `printf 'screenshot scaled.png\\n' | nc -N -U ${SOCKET}`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the scaled screenshot',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: 'file start.png resized.png scaled.png',
    },
    {
      kind: 'waitFor',
      text: 'start.png:   PNG image data, 320 x 200, 8-bit/color RGBA, non-interlaced',
      label: 'the first screenshot has the starting size',
      readingPauseMs: 1,
    },
    {
      kind: 'waitFor',
      text: 'resized.png: PNG image data, 480 x 240, 8-bit/color RGBA, non-interlaced',
      label: 'the second screenshot has the resized dimensions',
      readingPauseMs: 1,
    },
    {
      kind: 'waitFor',
      text: 'scaled.png:  PNG image data, 960 x 480, 8-bit/color RGBA, non-interlaced',
      label: 'the third screenshot has the scaled physical size',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after checking the screenshot sizes',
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
