/**
 Records `wg-quicker down` taking a tunnel down and showing its rules gone.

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
 Start notice the process writes to stderr while the logger file sink
 verifies concurrently in the parent and the privileged child.
 */
const CONFIG_NOTICE = 'Config for wg0.conf has no ExemptMark; Ghostty, Steam, Helium, Pale Moon, Firefox, Firefox Nightly, ChatGPT, Interpreter, Qure, OdyTTY and Pi will use the tunnel. So will toolchain update runs. POLICY NOT IN FORCE: process watch: update entry points, toolchain install roots and Pi stay outside the tunnel; clearnet hosts: traffic to the update-host and provider-host lists stays outside the tunnel for every program. No ExemptMark is configured, so the bypass table that carries them does not exist and update and provider traffic uses the tunnel. Add `ExemptMark = 100` under `[Interface]`, then bring this interface down and up again so application exemptions attach.';

/**
 Logger fallback notice both the parent and the privileged child print
 when their file sink probes the same fallback directory.
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Logger error the non-root parent prints after the root child created the
 fallback day directory; the path's changing file name is masked.
 */
const LOGGER_INTERNAL_ERROR =
  "logger internal error: file sink batch append failed: EACCES: permission denied, open '/home/recorder/.local/state/monochromatic/log/<log-file>'";

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'down',
  title: 'wg-quicker takes a WireGuard tunnel down',
  columns: 110,
  rows: 36,
  container: {
    capabilities: ['NET_ADMIN',],
    sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
    packages: ['wireguard-tools',],
    kernelModules: ['wireguard',],
  },
  sampleFiles: [
    {
      path: 'wg0.conf',
      from: 'files/wg0.conf',
    },
  ],
  unorderedLines: [
    CONFIG_NOTICE,
    LOGGER_FALLBACK,
  ],
  knownDefectLines: [
    {
      issue: 7_184,
      text: LOGGER_INTERNAL_ERROR,
      maxOccurrences: 2,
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
      text: 'wg-quicker up wg0.conf',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after up',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'wg-quicker down wg0.conf',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after down',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'ip -4 rule show',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after ip rule',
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
