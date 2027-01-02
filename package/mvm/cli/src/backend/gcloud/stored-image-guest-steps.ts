/**
 The guest commands one Google Cloud dev-tools image bake runs over the bake
 machine: the repository's recipe as `run-commit` runs a guest command, and the
 script that clears what belongs to one machine and halts the guest.

 @module
 */

import { constants as osConstants, } from 'node:os';

import { VM_PREFIX, } from '../../config.ts';
import type { DevToolsRecipe, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import { machineTracesRemovalScript, } from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
import { SSH_CONNECTION_FAILED_EXIT_STATUS, } from '../ssh-connection-failed-status.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { streamGcloudCommand, } from './run-commit-stream.ts';
import { CLEARING_STARTED_MARKER, } from './stored-image-clearing-marker.ts';
import { streamGcloudCommandDirectly, } from './stream-gcloud-command-directly.ts';
import { throwIfAborted, } from './stored-image-bake-failure.ts';
import type { GcloudTarget, } from './target.ts';

//region Constants

/**
 Lines of the recipe's own machine trace removal, without its shebang: machine
 identity, SSH host keys, histories, every account's SSH folder, cloud-init
 instance state and logs, and pacman's keyring on a system with pacman.

 @param script - machine trace removal of the bake machine's system

 @returns the script's lines after the shebang
 */
function withoutShebang(script: string,): readonly string[] {
  return script
    .split('\n',)
    .filter(function isNoShebang(line,) {
      return !line.startsWith('#!',);
    },);
}

/**
 Lines of a clearing script with its start marker right after `set -eu`, so the
 host can tell a connection the shutdown closed from one that never reached the
 guest.

 @param script - clearing script's lines from the recipe's trace removal

 @returns the lines with the start marker inserted
 */
function withStartMarker(script: readonly string[],): readonly string[] {
  /**
   First line of the script, `set -eu` when the recipe's trace removal left none.
   */
  const first = script[0] ?? 'set -eu';
  return [
    first,
    `echo '${CLEARING_STARTED_MARKER}'`,
    ...script.slice(1,),
  ];
}

/**
 Lines that end both clearing scripts: cloud-init's own cleanup, then the halt.
 */
const CLEARING_END_LINES: readonly string[] = [
  '# cloud-init logs and seed the generic script leaves',
  'if command -v cloud-init >/dev/null 2>&1; then cloud-init clean --logs --seed || true; fi',
  'sync',
  '# halted, not powered off: Compute Engine then keeps the machine running, with its run limit',
  'systemctl halt',
  '',
];

/**
 Shell script run as root inside the Ubuntu bake machine to clear what belongs
 to one machine, so the next start makes its own. It runs the recipe's own
 machine trace removal first (machine identity, SSH host keys, histories,
 account SSH folders, cloud-init instance state and logs), then adds what Google
 Cloud's guest environment alone leaves: the guest agent's state, cloud-init's
 seed cleanup, and the login account's authorized keys. Its last line halts the
 guest (`stored-image-bake-halt.ts` says why it halts), and stands in this
 script because no further SSH session can be counted on once the keys are gone.
 `set -eu` leaves that line unreached when anything before it fails.
 */
export const MACHINE_CLEARING_SCRIPT: string = [
  ...withStartMarker(
    withoutShebang(machineTracesRemovalScript(),),
  ),
  '# mvm machine reset before taking the image',
  '# Google Cloud guest agent state',
  'rm --recursive --force /var/lib/google-guest-agent /var/lib/google/guest-agent-state',
  '# Google Cloud login account keys the guest agent can rewrite',
  'rm --force /home/ubuntu/.ssh/authorized_keys /home/ubuntu/.ssh/authorized_keys2 /root/.ssh/authorized_keys',
  ...CLEARING_END_LINES,
].join('\n',);

/**
 The same for the CachyOS bake machine. CachyOS Server Edition has no Google
 guest agent (no such package in `mkosi.conf` or `mkosi.profiles/cloud` of
 CachyOS/Server-Edition): cloud-init writes the login keys, into
 `/home/cachyos/.ssh`, which the trace removal takes with every account's SSH
 folder. It has one thing Ubuntu has not: pacman's keyring, which the trace
 removal of a system with pacman takes (`pacman-keyring.ts`), as CachyOS's own
 image build does (`mkosi.postinst.chroot`).
 */
export const CACHYOS_MACHINE_CLEARING_SCRIPT: string = [
  ...withStartMarker(
    withoutShebang(machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service', },),),
  ),
  '# mvm machine reset before taking the image',
  ...CLEARING_END_LINES,
].join('\n',);

/**
 What a shell adds to a signal's number to report a command that signal ended.
 */
const SHELL_SIGNAL_EXIT_BASE = 128;

/**
 Number of the signal the shutdown ends processes with.
 */
const { SIGTERM, } = osConstants.signals;

/**
 Status a shell reports for a command ended by `SIGTERM`, which the shutdown
 sends the clearing command's scope.
 */
const ENDED_BY_SIGTERM_EXIT_STATUS: number = SHELL_SIGNAL_EXIT_BASE + SIGTERM;

/**
 Exit statuses the clearing command may end with once its last line asked for
 the halt. The start marker proves the script reached the guest; the wait for
 the halt proves the guest halted.
 */
const HALTING_EXIT_STATUSES: ReadonlySet<number> = new Set([
  0,
  // The shutdown closes the connection before the command's own status has crossed it.
  SSH_CONNECTION_FAILED_EXIT_STATUS,
  ENDED_BY_SIGTERM_EXIT_STATUS,
],);

//endregion Constants

//region Guest steps

/**
 Runs the repository's recipe over the bake machine as `run-commit` runs a guest
 command: `gcloud compute ssh` through the managed key and route, under the
 root-started disk-weight scope.

 @param recipe - recipe to run

 @param rl - logger

 @param signal - abort signal that stops the command

 @param target - resolved machine and connection facts

 @throws Error when the recipe ends nonzero or the bake is interrupted

 @example
 ```ts
 await runRecipeOnBakeMachine({ recipe, rl, target });
 ```
 */
export async function runRecipeOnBakeMachine({
  recipe,
  rl,
  signal,
  target,
}: {
  readonly recipe: DevToolsRecipe;
  readonly rl: GcloudLog;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
},): Promise<void> {
  rl.info(`running the dev-tools recipe over ${target.machine
    .fullName}`,);
  /**
   Machine name without mvm's prefix.
   */
  const name = target.machine
    .fullName
    .slice(VM_PREFIX.length,);
  /**
   Exit status the guest command ended with.
   */
  const exitCode = await streamGcloudCommand({
    name,
    ...((signal === undefined) ? {} : { signal, }),
    target,
    words: [
      'sh',
      '-c',
      recipe.script,
    ],
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'running the dev-tools recipe',
  },);
  if (exitCode !== 0) {
    throw new Error(`the dev-tools recipe failed on ${target.machine
      .fullName} with exit status ${String(exitCode,)}`,);
  }
  rl.info(`the dev-tools recipe finished on ${target.machine
    .fullName}`,);
}

/**
 Clears one bake machine's machine-specific state so the next start makes its
 own (cloud-init state, host keys, machine identity, the login account's keys
 and log contents), then asks the guest to halt.

 @param rl - logger

 @param signal - abort signal that stops the command

 @param target - resolved machine and connection facts

 @param script - clearing script of the machine's system, Ubuntu's when omitted

 @throws Error when the clearing script never reaches the guest, ends nonzero, or the bake is interrupted

 @example
 ```ts
 await clearBakeMachine({ rl, target });
 ```
 */
export async function clearBakeMachine({
  rl,
  script = MACHINE_CLEARING_SCRIPT,
  signal,
  target,
}: {
  readonly rl: GcloudLog;
  readonly script?: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
},): Promise<void> {
  rl.info(`clearing machine-specific state on ${target.machine
    .fullName}`,);
  /**
   Machine name without mvm's prefix.
   */
  const name = target.machine
    .fullName
    .slice(VM_PREFIX.length,);
  /**
   Exit status the guest command ended with and whether the script's start marker reached the host.
   */
  const {
    exitCode,
    sawMarker,
  } = await streamGcloudCommandDirectly({
    marker: CLEARING_STARTED_MARKER,
    name,
    ...((signal === undefined) ? {} : { signal, }),
    target,
    words: [
      'sh',
      '-c',
      script,
    ],
  },);
  throwIfAborted({
    ...((signal === undefined) ? {} : { signal }),
    step: 'clearing the bake machine',
  },);
  if ((exitCode === 0) || (sawMarker && HALTING_EXIT_STATUSES.has(exitCode,)))
    return;
  if (HALTING_EXIT_STATUSES.has(exitCode,)) {
    throw new Error(
      `the clearing command on ${target.machine
        .fullName} closed with exit status ${String(exitCode,)} before the clearing script reached the guest, so the guest was neither cleared nor told to halt; the bake stops now, and running the bake again starts a new one`,
    );
  }
  throw new Error(`clearing machine-specific state on ${target.machine
    .fullName} failed with exit status ${String(exitCode,)}`,);
}

//endregion Guest steps
