/**
 Records `wg-quicker-exempt list-targets` over a sample cgroup and process tree.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 The recorded user's app slice in the sample cgroup tree, and in procfs.
 */
const APP_SLICE =
  '/user.slice/user-1000.slice/user@1000.service/app.slice';

/**
 A Firefox release cgroup whose process runs the Firefox program.
 */
const FIREFOX_CGROUP = `${APP_SLICE}/app-firefox@a.service`;

/**
 A Steam cgroup whose process runs another program, so the name is not believed.
 */
const STEAM_CGROUP = `${APP_SLICE}/app-steam@a.service`;

/**
 Sample process whose executable is Firefox release.
 */
const FIREFOX_PROCESS = '4321';

/**
 Sample process whose executable is not Steam.
 */
const STEAM_PROCESS = '8765';

/**
 Shell start-up that places an invented cgroup tree and procfs tree in the home
 folder, and puts the command of the same name before the real one on `PATH`.
 */
const HOME_BASHRC = [
  'app="$HOME/sample/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice"',
  String.raw`mkdir -p "$app/pi-a.service" "$app/app-monochromatic\x2dupdates.slice" "$app/app-firefox@a.service" "$app/app-steam@a.service"`,
  'ln -s cgroup/user.slice/user-1000.slice/user@1000.service/app.slice "$HOME/sample/app.slice"',
  `mkdir -p "$HOME/sample/proc/${FIREFOX_PROCESS}" "$HOME/sample/proc/${STEAM_PROCESS}"`,
  `ln -s /usr/lib/firefox/firefox "$HOME/sample/proc/${FIREFOX_PROCESS}/exe"`,
  `ln -s /usr/bin/sleep "$HOME/sample/proc/${STEAM_PROCESS}/exe"`,
  `printf "0::${FIREFOX_CGROUP}\\n" > "$HOME/sample/proc/${FIREFOX_PROCESS}/cgroup"`,
  `printf "0::${STEAM_CGROUP}\\n" > "$HOME/sample/proc/${STEAM_PROCESS}/cgroup"`,
  'chmod +x "$HOME/bin/wg-quicker-exempt"',
  'export PATH="$HOME/bin:$PATH"',
  '',
].join('\n',);

/**
 Runs the real command with the sample trees where it reads them, in a private
 user and mount namespace. The shell itself keeps the real `/proc`, which it
 and its prompt need.
 */
const COMMAND_IN_SAMPLE_TREES = [
  '#!/bin/sh',
  "exec unshare --user --map-root-user --mount --propagation private /bin/sh -c '",
  '  mount --bind "$HOME/sample/cgroup" /sys/fs/cgroup',
  '  mount --bind "$HOME/sample/proc" /proc',
  '  exec /recording/input/bin/wg-quicker-exempt "$@"',
  "' sh \"$@\"",
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'list-targets',
  title: 'wg-quicker-exempt lists the cgroups it would mark',
  columns: 100,
  rows: 22,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'bin/wg-quicker-exempt',
      content: COMMAND_IN_SAMPLE_TREES,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      // The slash makes fish's ls list the folder behind the link too.
      text: 'ls -1 --quoting-style=literal ~/sample/app.slice/',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the cgroup names',
    },
    {
      kind: 'type',
      text: 'bat ~/sample/proc/*/cgroup',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the process cgroups',
    },
    {
      kind: 'type',
      text: String.raw`find ~/sample/proc -name exe -printf '%p -> %l\n' | sort`,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the process executables',
    },
    {
      kind: 'type',
      text: 'wg-quicker-exempt list-targets 1000',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the listing',
      readingPauseMs: 1_500,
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
