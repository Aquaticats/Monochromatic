/**
 The options `systemd-run` accepts in systemd 262: each short letter, each long name, and
 whether it takes a required value.

 The rows are the `systemd-run` table the driver verifies against the installed tool
 (`package/pi-shared/subagent-driver/src/options-the-system-manager-tools-accept.data.ts`),
 copied here so this package needs no dependency on the driver.

 @module
 */

//region Types

/**
 One option of `systemd-run` as systemd 262 reads it.
 */
export type SystemdRunOption = {
  /**
   Single-letter spelling, when the tool has one.
   */
  readonly short?: string;
  /**
   Long spelling without the leading dashes, when the tool has one.
   */
  readonly long?: string;
  /**
   Whether the option takes a required value.
   */
  readonly required: boolean;
};

//endregion Types

//region Table

/**
 The options `systemd-run` reads in systemd 262.
 */
export const OPTIONS_OF_SYSTEMD_RUN: readonly SystemdRunOption[] = [
  {
    short: 'C',
    long: 'capsule',
    required: true,
  },
  {
    short: 'E',
    long: 'setenv',
    required: true,
  },
  {
    short: 'G',
    long: 'collect',
    required: false,
  },
  {
    short: 'P',
    long: 'pipe',
    required: false,
  },
  {
    short: 'h',
    long: 'help',
    required: false,
  },
  {
    short: 'R',
    long: 'same-root-dir',
    required: false,
  },
  {
    short: 'S',
    long: 'shell',
    required: false,
  },
  {
    short: 'T',
    long: 'pty-late',
    required: false,
  },
  {
    short: 'd',
    long: 'same-dir',
    required: false,
  },
  {
    short: 'p',
    long: 'property',
    required: true,
  },
  {
    short: 'q',
    long: 'quiet',
    required: false,
  },
  {
    short: 'r',
    long: 'remain-after-exit',
    required: false,
  },
  {
    short: 't',
    long: 'pty',
    required: false,
  },
  {
    short: 'u',
    long: 'unit',
    required: true,
  },
  {
    short: 'v',
    long: 'verbose',
    required: false,
  },
  {
    long: 'background',
    required: true,
  },
  {
    long: 'description',
    required: true,
  },
  {
    long: 'expand-environment',
    required: true,
  },
  {
    long: 'gid',
    required: true,
  },
  {
    long: 'host',
    required: true,
  },
  {
    long: 'ignore-failure',
    required: false,
  },
  {
    long: 'introspect-cli',
    required: false,
  },
  {
    long: 'job-mode',
    required: true,
  },
  {
    long: 'json',
    required: true,
  },
  {
    long: 'machine',
    required: true,
  },
  {
    long: 'nice',
    required: true,
  },
  {
    long: 'no-ask-password',
    required: false,
  },
  {
    long: 'no-block',
    required: false,
  },
  {
    long: 'no-pager',
    required: false,
  },
  {
    long: 'on-active',
    required: true,
  },
  {
    long: 'on-boot',
    required: true,
  },
  {
    long: 'on-calendar',
    required: true,
  },
  {
    long: 'on-clock-change',
    required: false,
  },
  {
    long: 'on-startup',
    required: true,
  },
  {
    long: 'on-timezone-change',
    required: false,
  },
  {
    long: 'on-unit-active',
    required: true,
  },
  {
    long: 'on-unit-inactive',
    required: true,
  },
  {
    long: 'output',
    required: true,
  },
  {
    long: 'path-property',
    required: true,
  },
  {
    long: 'root-directory',
    required: true,
  },
  {
    long: 'scope',
    required: false,
  },
  {
    long: 'send-sighup',
    required: false,
  },
  {
    long: 'service-type',
    required: true,
  },
  {
    long: 'slice',
    required: true,
  },
  {
    long: 'slice-inherit',
    required: false,
  },
  {
    long: 'socket-property',
    required: true,
  },
  {
    long: 'system',
    required: false,
  },
  {
    long: 'timer-property',
    required: true,
  },
  {
    long: 'tty',
    required: false,
  },
  {
    long: 'uid',
    required: true,
  },
  {
    long: 'user',
    required: false,
  },
  {
    long: 'version',
    required: false,
  },
  {
    long: 'wait',
    required: false,
  },
  {
    long: 'working-directory',
    required: true,
  },
];

/**
 Long options of `systemd-run`, by the name each is written as.
 */
export const LONG_OPTIONS: ReadonlyMap<string, SystemdRunOption> = new Map(
  OPTIONS_OF_SYSTEMD_RUN
    .flatMap(function longEntry(option,) {
      return option.long === undefined
        ? []
        : [
          [
            option.long,
            option,
          ] as const,
        ];
    },),
);

/**
 Short options of `systemd-run`, by their single letter.
 */
export const SHORT_OPTIONS: ReadonlyMap<string, SystemdRunOption> = new Map(
  OPTIONS_OF_SYSTEMD_RUN
    .flatMap(function shortEntry(option,) {
      return option.short === undefined
        ? []
        : [
          [
            option.short,
            option,
          ] as const,
        ];
    },),
);

//endregion Table
