/**
 The options `systemctl` and `systemd-run` accept, whether each takes a value, and the verbs of `systemctl` that only read the
 system manager, so a call can be read the way the tool itself reads it without running the tool.

 Every row was read from systemd's own option table at tag `v262`
 (`src/systemctl/systemctl.c`, the `systemctl` option namespace, and `src/run/run.c`, the `systemd-run` namespace, each opened by
 `OPTION_NAMESPACE(...)`), which is the release this machine runs (`systemd 262 (262.2-1-arch)`).
 A parser that must know which words are options and which are an option's value cannot guess: `systemctl --output --user status x`
 passes `--user` as the value of `--output` and asks the system manager, so a scan for the word alone would let it through.
 The reader of these tables is `reading-the-words-of-a-call-to-the-system-manager.ts`, and
 `the-options-of-the-installed-tools-are-the-ones-this-table-holds.unit.test.ts` probes every row against the installed tool
 (`--user --<name>=1 --version`, which reads the option and prints the version before any request) and fails when a row and the
 tool disagree, which is how a later systemd release shows up here.

 The verbs are the ones whose manager methods call no `bus_verify_*` check, which is what polkit is consulted through
 (`src/core/dbus-manager.c` at v262): `ListUnits`, `ListUnitsFiltered`, `ListUnitFiles`, `GetUnit`, `GetUnitFileState`,
 `GetUnitProcesses`, `ListJobs`, `GetJob`, `GetDefaultTarget`, `GetUnitByPID` and the property reads behind `GetAll` and `Get`.

 @module
 */

//region Types

/**
 How many words one option takes besides itself.
 */
export type OptionArity = 'none' | 'required' | 'optional';

/**
 One option of one tool, by the short letter or the long name the tool accepts it as.
 */
export type OptionOfATool = {
  /**
   The single-letter form, when the tool has one.
   */
  readonly short?: string;

  /**
   The spelled-out form, when the tool has one.
   */
  readonly long?: string;

  /**
   Whether the option takes the rest of its own word, the next word, or nothing.
   */
  readonly arity: OptionArity;
};

//endregion Types

//region The tables

/**
 The options the `systemctl` of systemd 262 reads, in the order of no importance (a call is matched against all of them).

 `-.' ARG` is the tool's own hint form for a unit name that begins with a dash (`OPTION_SHORT_FLAGS(OPTION_OPTIONAL_ARG, '.', "ARG")`),
 which takes its value only when it is attached.
 */
export const OPTIONS_OF_SYSTEMCTL: readonly OptionOfATool[] = [
  {
    short: '.',
    arity: 'optional',
  },
  {
    short: 'P',
    arity: 'required',
  },
  {
    short: 'a',
    long: 'all',
    arity: 'none',
  },
  {
    short: 'C',
    long: 'capsule',
    arity: 'required',
  },
  {
    short: 'f',
    long: 'force',
    arity: 'none',
  },
  {
    short: 'i',
    arity: 'none',
  },
  {
    short: 'l',
    long: 'full',
    arity: 'none',
  },
  {
    short: 'n',
    long: 'lines',
    arity: 'required',
  },
  {
    short: 'o',
    long: 'output',
    arity: 'required',
  },
  {
    short: 'p',
    long: 'property',
    arity: 'required',
  },
  {
    short: 'q',
    long: 'quiet',
    arity: 'none',
  },
  {
    short: 'r',
    long: 'recursive',
    arity: 'none',
  },
  {
    short: 'h',
    long: 'help',
    arity: 'none',
  },
  {
    short: 's',
    long: 'signal',
    arity: 'required',
  },
  {
    short: 'T',
    long: 'show-transaction',
    arity: 'none',
  },
  {
    short: 't',
    long: 'type',
    arity: 'required',
  },
  {
    short: 'v',
    long: 'verbose',
    arity: 'none',
  },
  {
    long: 'after',
    arity: 'none',
  },
  {
    long: 'before',
    arity: 'none',
  },
  {
    long: 'boot-loader-entry',
    arity: 'required',
  },
  {
    long: 'boot-loader-menu',
    arity: 'required',
  },
  {
    long: 'check-inhibitors',
    arity: 'required',
  },
  {
    long: 'drop-in',
    arity: 'required',
  },
  {
    long: 'dry-run',
    arity: 'none',
  },
  {
    long: 'fail',
    arity: 'none',
  },
  {
    long: 'failed',
    arity: 'none',
  },
  {
    long: 'firmware-setup',
    arity: 'none',
  },
  {
    long: 'global',
    arity: 'none',
  },
  {
    long: 'host',
    arity: 'required',
  },
  {
    long: 'ignore-dependencies',
    arity: 'none',
  },
  {
    long: 'ignore-inhibitors',
    arity: 'none',
  },
  {
    long: 'image',
    arity: 'required',
  },
  {
    long: 'image-policy',
    arity: 'required',
  },
  {
    long: 'introspect-cli',
    arity: 'none',
  },
  {
    long: 'irreversible',
    arity: 'none',
  },
  {
    long: 'job-mode',
    arity: 'required',
  },
  {
    long: 'kernel-cmdline',
    arity: 'required',
  },
  {
    long: 'kernel-cmdline-reuse',
    arity: 'none',
  },
  {
    long: 'kill-subgroup',
    arity: 'required',
  },
  {
    long: 'kill-value',
    arity: 'required',
  },
  {
    long: 'kill-whom',
    arity: 'required',
  },
  {
    long: 'legend',
    arity: 'required',
  },
  {
    long: 'machine',
    arity: 'required',
  },
  {
    long: 'marked',
    arity: 'none',
  },
  {
    long: 'message',
    arity: 'required',
  },
  {
    long: 'mkdir',
    arity: 'none',
  },
  {
    long: 'no-ask-password',
    arity: 'none',
  },
  {
    long: 'no-block',
    arity: 'none',
  },
  {
    long: 'no-legend',
    arity: 'none',
  },
  {
    long: 'no-pager',
    arity: 'none',
  },
  {
    long: 'no-reload',
    arity: 'none',
  },
  {
    long: 'no-wall',
    arity: 'none',
  },
  {
    long: 'no-warn',
    arity: 'none',
  },
  {
    long: 'now',
    arity: 'none',
  },
  {
    long: 'plain',
    arity: 'none',
  },
  {
    long: 'preset-mode',
    arity: 'required',
  },
  {
    long: 'read-only',
    arity: 'none',
  },
  {
    long: 'reboot-argument',
    arity: 'required',
  },
  {
    long: 'reverse',
    arity: 'none',
  },
  {
    long: 'root',
    arity: 'required',
  },
  {
    long: 'runtime',
    arity: 'none',
  },
  {
    long: 'show-types',
    arity: 'none',
  },
  {
    long: 'state',
    arity: 'required',
  },
  {
    long: 'stdin',
    arity: 'none',
  },
  {
    long: 'system',
    arity: 'none',
  },
  {
    long: 'timestamp',
    arity: 'required',
  },
  {
    long: 'user',
    arity: 'none',
  },
  {
    long: 'value',
    arity: 'none',
  },
  {
    long: 'version',
    arity: 'none',
  },
  {
    long: 'wait',
    arity: 'none',
  },
  {
    long: 'what',
    arity: 'required',
  },
  {
    long: 'when',
    arity: 'required',
  },
  {
    long: 'with-dependencies',
    arity: 'none',
  },
];

/**
 The options the `systemd-run` of systemd 262 reads.

 The tool stops reading options at the first word that is not one (`OPTION_PARSER_STOP_AT_FIRST_NONOPTION` in `src/run/run.c`),
 so everything after the command word belongs to the command, which is how `systemd-run systemd-run --user ...` came to ask the
 system manager on 2026-11-29.
 */
export const OPTIONS_OF_SYSTEMD_RUN: readonly OptionOfATool[] = [
  {
    short: 'C',
    long: 'capsule',
    arity: 'required',
  },
  {
    short: 'E',
    long: 'setenv',
    arity: 'required',
  },
  {
    short: 'G',
    long: 'collect',
    arity: 'none',
  },
  {
    short: 'P',
    long: 'pipe',
    arity: 'none',
  },
  {
    short: 'h',
    long: 'help',
    arity: 'none',
  },
  {
    short: 'R',
    long: 'same-root-dir',
    arity: 'none',
  },
  {
    short: 'S',
    long: 'shell',
    arity: 'none',
  },
  {
    short: 'T',
    long: 'pty-late',
    arity: 'none',
  },
  {
    short: 'd',
    long: 'same-dir',
    arity: 'none',
  },
  {
    short: 'p',
    long: 'property',
    arity: 'required',
  },
  {
    short: 'q',
    long: 'quiet',
    arity: 'none',
  },
  {
    short: 'r',
    long: 'remain-after-exit',
    arity: 'none',
  },
  {
    short: 't',
    long: 'pty',
    arity: 'none',
  },
  {
    short: 'u',
    long: 'unit',
    arity: 'required',
  },
  {
    short: 'v',
    long: 'verbose',
    arity: 'none',
  },
  {
    long: 'background',
    arity: 'required',
  },
  {
    long: 'description',
    arity: 'required',
  },
  {
    long: 'expand-environment',
    arity: 'required',
  },
  {
    long: 'gid',
    arity: 'required',
  },
  {
    long: 'host',
    arity: 'required',
  },
  {
    long: 'ignore-failure',
    arity: 'none',
  },
  {
    long: 'introspect-cli',
    arity: 'none',
  },
  {
    long: 'job-mode',
    arity: 'required',
  },
  {
    long: 'json',
    arity: 'required',
  },
  {
    long: 'machine',
    arity: 'required',
  },
  {
    long: 'nice',
    arity: 'required',
  },
  {
    long: 'no-ask-password',
    arity: 'none',
  },
  {
    long: 'no-block',
    arity: 'none',
  },
  {
    long: 'no-pager',
    arity: 'none',
  },
  {
    long: 'on-active',
    arity: 'required',
  },
  {
    long: 'on-boot',
    arity: 'required',
  },
  {
    long: 'on-calendar',
    arity: 'required',
  },
  {
    long: 'on-clock-change',
    arity: 'none',
  },
  {
    long: 'on-startup',
    arity: 'required',
  },
  {
    long: 'on-timezone-change',
    arity: 'none',
  },
  {
    long: 'on-unit-active',
    arity: 'required',
  },
  {
    long: 'on-unit-inactive',
    arity: 'required',
  },
  {
    long: 'output',
    arity: 'required',
  },
  {
    long: 'path-property',
    arity: 'required',
  },
  {
    long: 'root-directory',
    arity: 'required',
  },
  {
    long: 'scope',
    arity: 'none',
  },
  {
    long: 'send-sighup',
    arity: 'none',
  },
  {
    long: 'service-type',
    arity: 'required',
  },
  {
    long: 'slice',
    arity: 'required',
  },
  {
    long: 'slice-inherit',
    arity: 'none',
  },
  {
    long: 'socket-property',
    arity: 'required',
  },
  {
    long: 'system',
    arity: 'none',
  },
  {
    long: 'timer-property',
    arity: 'required',
  },
  {
    long: 'tty',
    arity: 'none',
  },
  {
    long: 'uid',
    arity: 'required',
  },
  {
    long: 'user',
    arity: 'none',
  },
  {
    long: 'version',
    arity: 'none',
  },
  {
    long: 'wait',
    arity: 'none',
  },
  {
    long: 'working-directory',
    arity: 'required',
  },
];

/**
 The verbs of `systemctl` whose D-Bus methods never consult polkit, from the manager's method table and the handlers behind it
 (`src/core/dbus-manager.c` at v262); `ListUnits` says so itself, in the comment `Anyone can call this method` above it.

 A verb that is not here is refused when the call does not say `--user`, because whether it asks polkit cannot be told for a verb
 this table does not know.
 */
export const VERBS_OF_SYSTEMCTL_THAT_ONLY_READ: readonly string[] = [
  'cat',
  'get-default',
  'help',
  'is-active',
  'is-enabled',
  'is-failed',
  'is-system-running',
  'list-automounts',
  'list-dependencies',
  'list-jobs',
  'list-machines',
  'list-paths',
  'list-sockets',
  'list-timers',
  'list-unit-files',
  'list-units',
  'show',
  'show-environment',
  'status',
  'whoami',
];

//endregion The tables
