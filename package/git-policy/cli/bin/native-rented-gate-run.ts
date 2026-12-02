/**
 The steps one rented gate's call makes on the machine: the shared preparation, the gate's own pieces, the tree, the gate
 and the files it leaves behind.

 Everything here is the shared rented-machine route (`bin/native-rented-machine.ts`): the same recipe makes and takes the
 machine away, the same detached script streams its own output, the same account runs the work. What is added is what a
 gate is, and each addition is named where it stands.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  HOST_COMMAND_TIMEOUT_MS,
} from './mvm-guest-bounds.ts';
import {
  captureHostCommand,
} from './mvm-guest-step-command.ts';
import {
  RentedMachineError,
} from './native-rented-machine-error.ts';
import {
  rentedMachinePins,
} from './native-rented-machine-pins.ts';
import {
  deleteRequestOf,
} from './native-rented-machine-interrupt-notice.ts';
import {
  runInTheMachine,
} from './native-rented-machine.ts';
import {
  gatePreparationScriptOf,
} from './native-rented-gate-prepare.ts';
import {
  checksScriptOf,
  gateScriptOf,
} from './native-rented-gate-script.ts';
import {
  GATE_SNAPSHOT_ARCHIVE,
} from './native-rented-gate-snapshot.ts';
import {
  recipe as runRecipeStep,
} from './mvm-guest-host-command.ts';

/**
 Milliseconds the gate's own pieces may be installed in, which is the shared preparation's own half hour: the same
 downloads and the same apt work, and every one of them has answered well inside it.
 */
const GATE_PREPARE_TIMEOUT_MS = 1_800_000;

/**
 Milliseconds one whole gate may take inside the machine.

 The gate gives each of its two checks an hour and answers after both, and this run's own steps are those two one after
 the other, so two hours and twenty minutes is the longest a gate can take and still answer. The bound is the machine's
 own `timeout`, which fires a minute before the host's, so an overrun is a line in the log rather than a lost run.
 */
export const GATE_ACTION_TIMEOUT_MS = 8_400_000;

/**
 Milliseconds one checks-only run may take inside the machine, which is the checks' deadline plus the install of the
 workspace's dependencies.
 */
export const CHECKS_ACTION_TIMEOUT_MS = 3_600_000;

/**
 The log the shared follower reads, which the detached launcher writes from the script's own output.
 */
const GATE_STREAM_LOG = 'rented-gate-stream.log';


/**
 Install what a gate needs on top of the shared preparation: the container engine, the Node, the pnpm and the `mise`.

 @param chosen - the machine the call drives and its host-side log folder

 @param backend - the backend this call drives, which every `mvm` and the recipe are given

 @throws RentedMachineError when the preparation exited nonzero, naming the machine and its log

 @example
 ```ts
 await prepareTheGate({ chosen, backend });
 ```
 */
export async function prepareTheGate({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<void> {
  /**
   The releases this repository pins, read from the lockfile that owns them.
   */
  const pins = await rentedMachinePins();
  /**
   The status the preparation exited with.
   */
  const status = await runInTheMachine({
    chosen,
    backend,
    script: gatePreparationScriptOf({ pins, },),
    log: 'rented-gate-prepare.log',
    timeoutMilliseconds: GATE_PREPARE_TIMEOUT_MS,
  },);
  if (status !== 0) {
    throw new RentedMachineError(
      `preparing a gate on '${chosen.name}' exited ${String(status,)}; see rented-gate-prepare.log in the machine's shared folder, or delete the machine with ${deleteRequestOf({
        name: chosen.name,
        removeWords: backend.mvmArgumentWords,
      },)}`,
    );
  }
}

/**
 Run one whole gate in the machine and answer the status it ended with.

 This is the one step of a rented gate that stays root, and the reason is the engine the gate's own steps start. The four
 everyday actions are handed to the account because the crate's controls are written for one; a gate's containers are not,
 and this step keeps the engine rootful because that is the mode whose bounds need nothing else prepared: read back from
 inside a running container, `--memory`, `--cpus`, `--pids-limit` and `--blkio-weight` all land in its own control-group
 files (measured on a rented machine on 2026-12-01). A rootless engine on that machine refuses the gate's
 `--blkio-weight=10` outright (`crun: open io.weight for writing: No such file or directory`), because the image's
 `user@.service` delegates `pids memory cpu` to an account and not `io`: that mode would need a delegated `io` controller
 and a login session of the account's own before it could carry the gate's bounds at all. Its other price is the engine's
 AppArmor confinement of a rootful container, which `bin/native-rented-gate-images.ts` turns off for the gate's containers
 on the grounds measured there. A machine rented for a gate is its own, so nothing but this call reads what it writes.

 @param chosen - the machine the call drives and its host-side log folder

 @param checksDeadlineSeconds - the deadline every TypeScript check is given

 @param backend - the backend this call drives, which every `mvm` and the recipe are given

 @returns the gate's own status, which is zero only when its suite and Clippy passed

 @example
 ```ts
 const status = await runTheGate({ chosen, checksDeadlineSeconds: 900, backend });
 ```
 */
export async function runTheGate({
  chosen,
  checksDeadlineSeconds,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly checksDeadlineSeconds: number;
  readonly backend: GuestBackend;
},): Promise<number> {
  // The gate's steps read the vendored sources out of the machine's own Cargo cache, and they run offline, so the
  // machine's cache is filled once by the script's first step rather than by any step of the gate.
  return await runInTheMachine({
    chosen,
    backend,
    script: gateScriptOf({
      archivePath: `${backend.guestSharedFolder}/${GATE_SNAPSHOT_ARCHIVE}`,
      checksDeadlineSeconds,
    },),
    log: GATE_STREAM_LOG,
    timeoutMilliseconds: GATE_ACTION_TIMEOUT_MS,
  },);
}

/**
 Run only the TypeScript checks in the machine, which is what a round runs while it mends one.

 The script lays the pushed tree down itself, so this is a round's first call on a fresh machine as well as a call on a
 machine a gate has run on.

 @param chosen - the machine the call drives and its host-side log folder

 @param checksDeadlineSeconds - the deadline every check is given

 @param backend - the backend this call drives, which every `mvm` and the recipe are given

 @returns the checks' own status, which is zero only when all three passed

 @example
 ```ts
 const status = await runTheChecks({ chosen, checksDeadlineSeconds: 900, backend });
 ```
 */
export async function runTheChecks({
  chosen,
  checksDeadlineSeconds,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly checksDeadlineSeconds: number;
  readonly backend: GuestBackend;
},): Promise<number> {
  return await runInTheMachine({
    chosen,
    backend,
    script: checksScriptOf({
      archivePath: `${backend.guestSharedFolder}/${GATE_SNAPSHOT_ARCHIVE}`,
      checksDeadlineSeconds,
    },),
    log: GATE_STREAM_LOG,
    timeoutMilliseconds: CHECKS_ACTION_TIMEOUT_MS,
  },);
}

/**
 Take one machine away, through the recipe that made it.

 @param chosen - the machine the call names and its host-side log folder

 @param backend - the backend this call drives, which the recipe's own command line is given

 @throws RentedMachineError when the recipe's removal exited nonzero, or its line says the machine may still stand

 @example
 ```ts
 await runDestroy({ chosen, backend });
 ```
 */
export async function runDestroy({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<void> {
  await runRecipeStep({
    chosen,
    step: 'destroy',
    backend,
  },);
}

/**
 One file of the machine, as the machine wrote it.

 @param chosen - the machine the call drives

 @param path - the file's whole path inside the machine

 @param backend - the backend this call drives, whose words select the machine on every `mvm`

 @returns the file's text, empty when the machine could not read it

 @example
 ```ts
 const text = await readMachineFile({ chosen, path: '/home/ubuntu/x/rented-gate.log', backend });
 ```
 */
export async function readMachineFile({
  chosen,
  path,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly path: string;
  readonly backend: GuestBackend;
},): Promise<string> {
  return await captureHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      'cat',
      path,
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
}
