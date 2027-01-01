/**
 The session daemon's command and the settlings `systemd-run` starts it with:
 `virtqemud` derived from the command mvm runs `virsh` with or read from its own
 variable, and the arguments of the transient user unit that runs it.

 `session-daemon.ts` starts the unit with these.

 @module
 */

import { DAEMON_NAME, } from './libvirt-session-policy/unit.ts';
import { SessionDaemonCommandError, } from './libvirt-errors.ts';
import {
  parseToolCommand,
  type ToolCommand,
  VIRTQEMUD_COMMAND_ENV,
} from './libvirt-tools.ts';

//region Environment

/**
 Executable name of systemd's transient unit runner.
 */
export const SYSTEMD_RUN = 'systemd-run';

/**
 Argument with which `systemd-run` prints its version instead of starting a unit.
 */
export const VERSION_ARGUMENT = '--version';

/**
 Environment of the `systemd-run` calls whose answers mvm classifies: the texts
 it matches are systemd's own, so they are asked for in one language.
 */
export const SYSTEMD_RUN_ENV = {
  LC_ALL: 'C',
} as const;

/**
 Milliseconds `systemd-run` may take to start the unit.

 Measured here on 2026-11-21, `systemd-run --user` returned in 8 to 29 ms; a
 user manager that has not answered in thirty seconds is stuck, and waiting
 longer would hide that.
 */
export const SYSTEMD_RUN_DEADLINE_MS = 30_000;

/**
 Name of the tool mvm asks libvirt through, spelled as it appears in a command.
 */
const VIRSH_NAME = 'virsh';
/**
 Example value shown when {@link VIRTQEMUD_COMMAND_ENV} cannot be read.
 */
const VIRTQEMUD_EXAMPLE = `["${DAEMON_NAME}"]`;

//endregion Environment

//region The daemon command

/**
 Builds the command that runs `virtqemud` from the command that runs `virsh`, or
 takes it from its own variable.

 Unset, {@link VIRTQEMUD_COMMAND_ENV} leaves the derivation: `virsh` in each
 argument becomes `virtqemud`, which covers a bare `virsh`, a path such as
 `/usr/bin/virsh`, and the Flatpak's `--command=virsh`.

 @param override - Text of {@link VIRTQEMUD_COMMAND_ENV}, `''` when unset

 @param virsh - Command mvm runs `virsh` with

 @returns Executable that runs `virtqemud`, then its leading arguments

 @throws {@link ToolCommandConfigError} when the override is set and unreadable

 @throws {@link SessionDaemonCommandError} when no argument names `virsh`

 @example
 ```ts
 sessionDaemonCommand({ override: '', virsh: { argv: ['virsh'], origin: 'path' } }); // => ['virtqemud']
 ```
 */
export function sessionDaemonCommand({
  override,
  virsh,
}: {
  readonly override: string;
  readonly virsh: ToolCommand;
},): readonly [
  string,
  ...string[],
] {
  if (override !== '') {
    return parseToolCommand({
      example: VIRTQEMUD_EXAMPLE,
      value: override,
      variable: VIRTQEMUD_COMMAND_ENV,
    },);
  }
  /**
   Whether any argument carries the tool's name, which is what the derivation replaces.
   */
  const namesVirsh = virsh.argv
    .some(function namesTool(argument,) {
      return argument.includes(VIRSH_NAME,);
    },);
  if (!namesVirsh) {
    throw new SessionDaemonCommandError({
      variable: VIRTQEMUD_COMMAND_ENV,
      virsh,
    },);
  }
  /**
   The executable, which carries the tool's name.
   */
  const [first, ...rest] = virsh.argv;
  return [
    first.replaceAll(
      VIRSH_NAME,
      DAEMON_NAME,
    ),
    ...rest.map(function toDaemon(argument,) {
      return argument.replaceAll(
        VIRSH_NAME,
        DAEMON_NAME,
      );
    },),
  ];
}

export { startArguments, } from './libvirt-session-policy/unit.ts';

//endregion The daemon command
