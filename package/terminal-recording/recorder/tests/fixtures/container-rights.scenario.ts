import type { Scenario, } from '../../src/index.ts';

/**
 Fixture that requests the named container rights and packages and runs a
 probe proving each one works inside the recording container.
 */
const scenario: Scenario = {
  name: 'container-rights',
  title: 'Named container rights and packages',
  columns: 100,
  rows: 20,
  characterIntervalMs: 5,
  enterPauseMs: 10,
  readingPauseMs: 100,
  endPauseMs: 100,
  container: {
    capabilities: ['NET_ADMIN',],
    sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
    packages: [
      'wireguard-tools',
      'sops',
      'age',
      'ripgrep',
      'mesa',
      'wayland',
      'libxkbcommon',
      'wayland-protocols',
      'openbsd-netcat',
      'rust-nightly',
    ],
    kernelModules: ['wireguard',],
  },
  steps: [
    {
      kind: 'waitFor',
      text: 'recorder@recording:~$ ',
      label: 'invented shell prompt',
    },
    {
      kind: 'type',
      text: 'rights-probe',
    },
    {
      kind: 'waitFor',
      text: 'rights probe ok',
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
