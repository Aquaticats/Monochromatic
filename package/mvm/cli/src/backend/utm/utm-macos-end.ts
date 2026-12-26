/**
 Ending a macOS machine on the Mac: end the maker's process, shut the guest
 down from inside, let the helper's stop sequence force the stop when the guest
 does not go, remove the attempt folder, and prove process and folder are gone.

 The base bundle is only read; clean-up touches only the attempt folder the
 note carries.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  NO_MAKER_PROCESS,
  readMakerProcess,
  runOnHost,
  type HostEndOutcome,
  type HostNote,
} from '../hosts/index.ts';
import { macAddressFor, } from './utm-bundle.ts';
import {
  ensureMacosBaseKey,
  ensureMacosBasePassword,
  macosMachineKeyPath,
} from './macos-guest-secrets.ts';
import {
  macosGuestAddressFromLease,
} from './macos-guest-address.ts';
import { shutdownMacosGuest, } from './macos-guest-ssh-commands.ts';
import { macosBaseBundle, } from './macos-guest-helper.ts';
import {
  readMacosHelperProcess,
} from './macos-helper-process.ts';
import { assertAttemptFolder, } from './utm-end.ts';
import { removeMachineKeyFolder, } from './utm-ssh-keys.ts';
import { posixQuote, } from './utmctl.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Extra milliseconds a recorded process gets to answer after TERM, beyond its
 tenths-of-a-second wait.
 */
const PROCESS_END_GRACE_MS = 30_000;

/**
 Milliseconds between two process checks while a guest shuts down.
 */
const PROCESS_POLL_PAUSE_MS = 1_000;

//endregion Constants

//region Process records

/**
 Whether a recorded process is still alive, matched by process number and start
 time on the Mac, fenced with `\x1f` because the start time holds spaces.

 @param alias - SSH alias of the Mac
 
 @param pid - process number
 
 @param startedAt - start time as `ps -o lstart=` printed it
 
 @returns whether it is alive

 @example
 ```ts
 const result = await recordedProcessAlive();
 ```
 */
export async function recordedProcessAlive({
  alias,
  pid,
  startedAt,
}: {
  readonly alias: string;
  readonly pid: number;
  readonly startedAt: string;
},): Promise<boolean> {
  /**
   Shell script comparing both fields.
   */
  const script = `current="$(ps -p ${String(pid,)} -o lstart= 2>/dev/null | sed 's/^ *//;s/ *$//')"
if kill -0 ${String(pid,)} 2>/dev/null && [ "$current" = ${posixQuote(startedAt,)} ]; then printf ALIVE; else printf GONE; fi`;
  /**
   Answer of the Mac.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  return (answer.status === 0) && (answer.stdout
    .trim()
    === 'ALIVE');
}

/**
 Ends one recorded process: TERM, wait bounded, then KILL, and answers whether
 it is gone.
 
 @param alias - SSH alias of the Mac
 
 @param pid - process number
 
 @param startedAt - start time as `ps -o lstart=` printed it
 
 @param waitTicks - tenths of a second to wait after TERM before KILL
 
 @returns whether it is gone

 @example
 ```ts
 const result = await endRecordedProcess();
 ```
 */
export async function endRecordedProcess({
  alias,
  pid,
  startedAt,
  waitTicks,
}: {
  readonly alias: string;
  readonly pid: number;
  readonly startedAt: string;
  readonly waitTicks: number;
},): Promise<boolean> {
  /**
   Script that checks the start time, sends TERM, waits, then KILL.
   */
  const script = `pid=${String(pid,)}
started=${posixQuote(startedAt,)}
current="$(ps -p "$pid" -o lstart= 2>/dev/null | sed 's/^ *//;s/ *$//')"
if ! kill -0 "$pid" 2>/dev/null || [ "$current" != "$started" ]; then printf GONE; exit 0; fi
kill -TERM "$pid" 2>/dev/null || true
i=0
while kill -0 "$pid" 2>/dev/null && [ "$i" -lt ${String(waitTicks,)} ]; do sleep 0.1; i=$((i + 1)); done
if kill -0 "$pid" 2>/dev/null; then kill -KILL "$pid" 2>/dev/null || true; sleep 0.2; fi
if kill -0 "$pid" 2>/dev/null; then printf LEFT; else printf GONE; fi`;
  /**
   Answer of the Mac.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs: (waitTicks * 100) + PROCESS_END_GRACE_MS,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  return (answer.status === 0) && (answer.stdout
    .trim()
    === 'GONE');
}

/**
 Whether an attempt folder still stands on the Mac.

 @param alias - SSH alias of the Mac
 
 @param folder - attempt folder
 
 @returns whether it exists

 @example
 ```ts
 const result = await folderStands();
 ```
 */
export async function folderStands({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<boolean> {
  /**
   Answer of the check.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(`if [ -e ${posixQuote(folder,)} ]; then printf YES; else printf NO; fi`,),
    ],
  },);
  return (answer.status === 0) && (answer.stdout
    .trim()
    === 'YES');
}

//endregion Process records

//region Shutting the guest down

/**
 Tries a shutdown inside the guest through SSH with the machine's own key and
 the base's password.
 
 @param alias - SSH alias of the Mac
 
 @param note - note of the machine
 */
async function tryGuestShutdown({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
},): Promise<void> {
  /**
   Logger scoped to the shutdown.
   */
  const rl = tagged({
    tag: tryGuestShutdown.name,
    l,
  },);
  if (note.machineId === undefined)
    return;
  try {
    /**
     Address the Mac's leases name for this machine's hardware address.
     */
    const address = await macosGuestAddressFromLease({
      alias,
      macAddress: macAddressFor(note.machineId,),
    },);
    if (address === '')
      return;
    /**
     Local key file the machine reaches its guest with.
     */
    const keyPath = macosMachineKeyPath({ uuid: note.machineId, },);
    await readFile(keyPath,);
    /**
     Base bundle path on the Mac.
     */
    const baseBundle = macosBaseBundle();
    /**
     Local copy of the base key, read by the account alone.
     */
    await ensureMacosBaseKey({
      alias,
      baseBundle,
    },);
    /**
     Local copy of the base's guest password, read by the account alone.
     */
    const passwordPath = await ensureMacosBasePassword({
      alias,
      baseBundle,
    },);
    await shutdownMacosGuest({
      address,
      alias,
      keyPath,
      passwordPath,
    },);
  }
  catch (error: unknown) {
    rl.debug(`the guest shutdown was not tried or did not answer: ${caughtValueText(error,)}`,);
  }
}

//endregion Shutting the guest down

//region Ending one machine

/**
 Ends a macOS machine a note names: the maker's process, the guest by shutdown
 the helper's stop sequence, the helper process, and the attempt folder, and
 proves process and folder are gone.
 
 @param alias - Mac alias
 
 @param note - the note

 @returns proof nothing remains, or what is left

 @example
 ```ts
 const result = await endMacosMachine();
 ```
 */
export async function endMacosMachine({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
  readonly os: 'macos' | 'windows';
},): Promise<HostEndOutcome> {
  /**
   Logger scoped to this end.
   */
  const rl = tagged({
    tag: endMacosMachine.name,
    l,
  },);
  /**
   Attempt folder the note carries, checked to lie under mvm's folder.
   */
  const folder = assertAttemptFolder(note.folder,);
  /**
   Maker process record of a cut-off create, if one stands.
   */
  const maker = await readMakerProcess({
    alias,
    folder,
    os: 'macos',
  },);
  if (maker !== NO_MAKER_PROCESS) {
    /**
     Whether the maker process is gone.
     */
    const gone = await endRecordedProcess({
      alias,
      pid: maker.pid,
      startedAt: maker.startedAt,
      waitTicks: 50,
    },);
    if (!gone) {
      return {
        gone: false,
        left: `the maker process recorded in ${folder} is still running`,
      };
    }
  }
  /**
   Helper process record of the running guest, if one stands.
   */
  const helper = await readMacosHelperProcess({
    alias,
    folder,
  },);
  if (helper !== NO_MAKER_PROCESS) {
    /**
     Whether the helper is alive.
     */
    const alive = await recordedProcessAlive({
      alias,
      pid: helper.pid,
      startedAt: helper.startedAt,
    },);
    if (alive) {
      await tryGuestShutdown({
        alias,
        note,
      },);
      /**
       Whether the guest stopped and the helper exited after the shutdown.
       */
      let stopped = false;
      /**
       Milliseconds to wait for the guest shutdown before asking the helper to stop.
       */
      const shutdownWaitMs = Number((process.env
        .MVM_UTM_MACOS_SHUTDOWN_WAIT_MS
        ?? '').trim() || '20000',);
      /**
       When the wait for the helper to exit started.
       */
      const stoppedAt = Date.now();
      while ((!stopped) && ((Date.now() - stoppedAt) < shutdownWaitMs)) {
        // oxlint-disable-next-line no-await-in-loop -- one process check at a time
        stopped = !await recordedProcessAlive({
          alias,
          pid: helper.pid,
          startedAt: helper.startedAt,
        },);
        if (!stopped) {
          // oxlint-disable-next-line no-await-in-loop -- wait between process checks
          await delay(PROCESS_POLL_PAUSE_MS,);
        }
      }
      if (!stopped) {
        rl.info(`macOS guest of ${note.name} did not stop from inside; asking the helper to stop it, which forces the stop after thirty seconds`,);
        /**
         Whether the helper exited after TERM and its forced stop.
         */
        const gone = await endRecordedProcess({
          alias,
          pid: helper.pid,
          startedAt: helper.startedAt,
          waitTicks: 450,
        },);
        if (!gone) {
          return {
            gone: false,
            left: `the macOS guest helper recorded in ${folder} is still running`,
          };
        }
      }
    }
  }
  if (await folderStands({
    alias,
    folder,
  },)) {
    await runOnHost({
      alias,
      words: [
        'sh',
        '-c',
        posixQuote(`rm -rf -- ${posixQuote(folder,)}`,),
      ],
    },);
  }
  /**
   Folder still standing after removal.
   */
  const folderLeft = await folderStands({
    alias,
    folder,
  },);
  /**
   Helper still alive after the end.
   */
  const helperLeft = (helper === NO_MAKER_PROCESS)
    ? false
    : await recordedProcessAlive({
      alias,
      pid: helper.pid,
      startedAt: helper.startedAt,
    },);
  if (folderLeft || helperLeft) {
    /**
     Sentences naming what remains.
     */
    const left: string[] = [];
    if (helperLeft)
      left.push(`the helper process ${String(helper === NO_MAKER_PROCESS ? '' : helper.pid,)}, recorded in ${folder}, is still running`,);
    if (folderLeft)
      left.push(`the attempt folder ${folder} still stands`,);
    return {
      gone: false,
      left: left.join('; ',),
    };
  }
  if (note.machineId !== undefined) {
    await removeMachineKeyFolder({ uuid: note.machineId, },);
  }
  return { gone: true, };
}

//endregion Ending one machine
