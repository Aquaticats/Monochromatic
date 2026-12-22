/**
 Records `wg-quicker-exempt list-targets` over a sample cgroup and process tree.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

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
 Shell start-up that places an invented cgroup tree and procfs tree, mounts
 them where `list-targets` reads them, and starts an interactive shell in a
 private user and mount namespace before the first prompt.

 @returns `.bashrc` text for the sample file
 */
function bashrcWithSampleTrees(): string {
  return [
    "exec /usr/bin/unshare --user --map-root-user --mount --propagation private /bin/bash --noprofile --norc -c '",
    'set -e',
    String.raw`export PS1="recorder@recording:\w\$ "`,
    'sample="$HOME/sample"',
    'app="$sample/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice"',
    String.raw`mkdir -p "$app/pi-a.service" "$app/app-monochromatic\\x2dupdates.slice" "$app/app-firefox@a.service" "$app/app-steam@a.service"`,
    'ln -s cgroup/user.slice/user-1000.slice/user@1000.service/app.slice "$sample/app.slice"',
    `mkdir -p "$sample/proc/${FIREFOX_PROCESS}" "$sample/proc/${STEAM_PROCESS}"`,
    `ln -s /usr/lib/firefox/firefox "$sample/proc/${FIREFOX_PROCESS}/exe"`,
    `ln -s /usr/bin/sleep "$sample/proc/${STEAM_PROCESS}/exe"`,
    `printf "0::${FIREFOX_CGROUP}\\n" > "$sample/proc/${FIREFOX_PROCESS}/cgroup"`,
    `printf "0::${STEAM_CGROUP}\\n" > "$sample/proc/${STEAM_PROCESS}/cgroup"`,
    'mount --bind "$sample/cgroup" /sys/fs/cgroup',
    'mount --bind "$sample/proc" /proc',
    'exec /bin/bash --noprofile --norc -i',
    "'",
    '',
  ].join('\n',);
}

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
      content: bashrcWithSampleTrees(),
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'ls -1 --quoting-style=literal ~/sample/app.slice',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the cgroup names',
    },
    {
      kind: 'type',
      text: 'cat /proc/*/cgroup',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the process cgroups',
    },
    {
      kind: 'type',
      text: String.raw`find /proc -name exe -printf '%p -> %l\n' | sort`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the process executables',
    },
    {
      kind: 'type',
      text: 'wg-quicker-exempt list-targets 1000',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
