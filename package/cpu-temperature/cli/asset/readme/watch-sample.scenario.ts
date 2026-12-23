/**
 Records `setMaxCpuTemp watch` following a target on sample sensor and CPUFreq
 files, then `setMaxCpuTemp release` restoring the hardware maximum.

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
 Shell start-up that mounts the sample runtime, hwmon, CPUFreq and `/proc/stat`
 files over the paths the service reads inside a private user and mount
 namespace.
 */
const HOME_BASHRC = [
  '# Invented shell start-up for the recording: enters a private user and mount',
  '# namespace and mounts the sample runtime, sensor and CPUFreq files over the',
  '# paths the service reads.',
  'if [[ -z "$SAMPLE_SYSTEM_MOUNTED" ]]; then',
  '  export SAMPLE_SYSTEM_MOUNTED=1',
  '  exec unshare --user --map-root-user --mount --propagation private /bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
  'fi',
  String.raw`PS1='recorder@recording:\w$ '`,
  'mount --bind "$HOME/sample-run" /run',
  'mount --bind "$HOME/sample-hwmon" /sys/class/hwmon',
  'mount --bind "$HOME/sample-cpufreq" /sys/devices/system/cpu/cpufreq',
  'mount --bind "$HOME/sample-proc-stat" /proc/stat',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'watch-sample',
  title: 'setMaxCpuTemp watch follows a target on sample CPU sensor files and release restores the ceiling',
  columns: 90,
  rows: 22,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'sample-run/set-max-cpu-temp/target',
      content: '80',
    },
    {
      path: 'sample-hwmon/hwmon0/name',
      content: 'k10temp\n',
    },
    {
      path: 'sample-hwmon/hwmon0/temp1_label',
      content: 'Tctl\n',
    },
    {
      path: 'sample-hwmon/hwmon0/temp1_input',
      content: '86000\n',
    },
    {
      path: 'sample-cpufreq/policy0/scaling_min_freq',
      content: '400000\n',
    },
    {
      path: 'sample-cpufreq/policy0/cpuinfo_max_freq',
      content: '5500000\n',
    },
    {
      path: 'sample-cpufreq/policy0/scaling_max_freq',
      content: '5500000\n',
    },
    {
      path: 'sample-cpufreq/policy0/cpuinfo_avg_freq',
      content: '3000000\n',
    },
    {
      path: 'sample-cpufreq/policy0/scaling_cur_freq',
      content: '3000000\n',
    },
    {
      path: 'sample-cpufreq/policy0/affected_cpus',
      content: '0\n',
    },
    {
      path: 'sample-proc-stat',
      content: 'cpu  100 0 100 1000 0 0 0 0 0 0\ncpu0 100 0 100 1000 0 0 0 0 0 0\n',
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
      text: 'cat sample-run/set-max-cpu-temp/target; echo',
    },
    {
      kind: 'waitFor',
      text: '80',
      label: 'sample target',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the target',
    },
    {
      kind: 'type',
      text: 'head -n 1 sample-hwmon/hwmon0/temp1_input',
    },
    {
      kind: 'waitFor',
      text: '86000',
      label: 'sample sensor reading in millidegrees',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the sensor reading',
    },
    {
      kind: 'type',
      text: 'head -n 1 sample-cpufreq/policy0/scaling_min_freq',
    },
    {
      kind: 'waitFor',
      text: '400000',
      label: 'sample frequency floor in kilohertz',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the frequency floor',
    },
    {
      kind: 'type',
      text: 'head -n 1 sample-cpufreq/policy0/cpuinfo_max_freq',
    },
    {
      kind: 'waitFor',
      text: '5500000',
      label: 'sample hardware maximum in kilohertz',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the hardware maximum',
    },
    {
      kind: 'type',
      text: 'head -n 2 sample-proc-stat',
    },
    {
      kind: 'waitFor',
      text: 'cpu0 100 0 100 1000 0 0 0 0 0 0',
      label: 'sample processor counters',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the processor counters',
    },
    {
      kind: 'type',
      text: 'setMaxCpuTemp watch --sensors k10temp:Tctl',
    },
    {
      kind: 'waitFor',
      text: 'CPU temperature target is 80 °C',
      label: 'service sees the target',
    },
    {
      kind: 'waitFor',
      text: 'CPU temperature control holds the CPUFreq ceilings',
      label: 'service holds the ceilings',
      readingPauseMs: 500,
    },
    {
      kind: 'key',
      key: 'Control-C',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after stopping the watcher',
    },
    {
      kind: 'type',
      text: 'ls sample-run/set-max-cpu-temp/limited',
    },
    {
      kind: 'waitFor',
      text: 'policy0',
      label: 'journal names the limited policy',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the journal listing',
    },
    {
      kind: 'type',
      text: 'setMaxCpuTemp release',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after releasing the ceilings',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'cat sample-cpufreq/policy0/scaling_max_freq; echo',
    },
    {
      kind: 'waitFor',
      text: '5500000',
      label: 'hardware maximum restored',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the released ceiling',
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
