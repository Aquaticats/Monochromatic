/**
 The real host environment: mvm's libvirt guest functions and ffmpeg.
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  create,
  destroy,
  exec,
  list,
  pushFile,
  virsh,
} from '@monochromatic-dev/mvm-cli/ts';
import {
  VM_PREFIX,
} from '@monochromatic-dev/mvm-cli/ts/config.ts';

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import {
  encodeVideo,
} from './ffmpeg.ts';
import {
  SENDKEY_HOLD_MS,
} from './keys.ts';
import {
  GUEST_IMAGE,
  GUEST_MEMORY_GIB,
  GUEST_VCPUS,
  type GuestCommandResult,
  type RecordingEnvironment,
} from './recording-types.ts';

/**
 Milliseconds a failed destroy waits before its next attempt.
 */
const DESTROY_RETRY_PAUSE_MS = 1_000;

/**
 Most destroy attempts one recording makes before reporting the failure.
 */
const DESTROY_ATTEMPTS = 10;

/**
 Lists the guests mvm knows about.

 @returns guest names
 */
async function listGuestNames(): Promise<readonly string[]> {
  /**
   Machines mvm list reports.
   */
  const machines = await list();
  return machines.map(function name(machine,): string {
    return machine.name;
  },);
}

/**
 Creates the recording guest with fixed resources and no network.

 @param name - guest name

 @throws WindowsDesktopVideoError when mvm refuses to create it
 */
async function createGuest(name: string,): Promise<void> {
  await create({
    image: GUEST_IMAGE,
    memoryGiB: GUEST_MEMORY_GIB,
    name,
    network: 'none',
    vcpus: GUEST_VCPUS,
  },);
}

/**
 Destroys a recording guest, retrying while libvirt still reports it.

 @param name - guest name

 @throws WindowsDesktopVideoError when the guest cannot be destroyed
 */
async function destroyWithRetries(name: string,): Promise<void> {
  /**
   Destroy failures collected from earlier attempts.
   */
  const errors: unknown[] = [];
  for (let attempt = 0; attempt < DESTROY_ATTEMPTS; attempt += 1) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- retries run one attempt at a time.
      await destroy({
        by: 'name',
        word: name,
      },);
      return;
    }
    catch (error) {
      errors.push(error,);
      // oxlint-disable-next-line no-await-in-loop -- retry waits before asking again.
      await sleepGuest({ ms: DESTROY_RETRY_PAUSE_MS, },);
    }
  }
  /**
   Last destroy failure, named in the thrown error.
   */
  const lastError = errors.at(-1,);
  throw new WindowsDesktopVideoError({
    cause: lastError,
    detail: `could not destroy guest ${name} after ${String(DESTROY_ATTEMPTS,)} tries: ${caughtValueText(lastError,)}`,
  },);
}

/**
 Destroys a recording guest after a failed or finished run.

 @param name - guest name
 */
async function destroyGuest(name: string,): Promise<void> {
  await destroyWithRetries(name,);
}

/**
 Runs a command in the recording guest.

 @param name - guest name

 @param command - PowerShell command

 @returns command result
 */
async function execGuest({
  command,
  name,
}: {
  readonly command: string;
  readonly name: string;
},): Promise<GuestCommandResult> {
  /**
   Guest command result from mvm exec.
   */
  const result = await exec({
    name,
    words: [command,],
  },);
  return {
    exitCode: result.exitCode,
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

/**
 Copies a host file into the recording guest.

 @param name - guest name

 @param hostPath - host file path

 @param guestPath - guest destination path
 */
async function pushHostFile({
  guestPath,
  hostPath,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<void> {
  await pushFile({
    guestPath,
    hostPath,
    name,
  },);
}

/**
 Sends one QEMU key name to a recording guest's monitor.

 @param name - guest name

 @param qemuKey - QEMU key name
 */
async function sendGuestKey({
  name,
  qemuKey,
}: {
  readonly name: string;
  readonly qemuKey: string;
},): Promise<void> {
  await virsh({
    args: [
      'qemu-monitor-command',
      `${VM_PREFIX}${name}`,
      '--hmp',
      `sendkey ${qemuKey} ${String(SENDKEY_HOLD_MS,)}`,
    ],
  },);
}

/**
 Takes one guest screenshot into a host file.

 @param name - guest name

 @param file - output PNG path
 */
async function takeGuestScreenshot({
  file,
  name,
}: {
  readonly file: string;
  readonly name: string;
},): Promise<void> {
  await virsh({
    args: [
      'screenshot',
      `${VM_PREFIX}${name}`,
      '--file',
      file,
    ],
  },);
}

/**
 Reads the current host time.

 @returns milliseconds since the epoch
 */
function now(): number {
  return Date.now();
}

/**
 Waits a time and stops early when the signal aborts.

 @param ms - milliseconds to wait

 @param signal - abort signal
 */
async function sleepGuest({
  ms,
  signal,
}: {
  readonly ms: number;
  readonly signal?: AbortSignal;
},): Promise<void> {
  if (signal?.aborted === true)
    return;
  /**
   Promise resolved by the timer or the abort listener.
   */
  const {
    promise,
    resolve,
  } = Promise.withResolvers<void>();
  /**
   Timer that ends the wait after the requested delay.
   */
  const timer = setTimeout(
    function elapsed(): void {
      resolve();
    },
    ms,
  );
  /**
   Abort listener that ends the wait early.
   */
  function onAbort(): void {
    resolve();
  }
  signal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  /**
   Scope resource that clears the timer and abort listener after the wait.
   */
  using _cleanup = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
      signal?.removeEventListener(
        'abort',
        onAbort,
      );
    },
  };
  await promise;
}

/**
 Records one video through mvm and ffmpeg on this machine.

 @returns the real recording environment

 @example
 ```ts
 const environment = createRealEnvironment();
 await recordScenarioToVideo({
   scenario,
   scenarioPath,
   outputPath: 'demo.mp4',
   repositoryRoot,
   environment,
 });
 ```
 */
export function createRealEnvironment(): RecordingEnvironment {
  return {
    listGuestNames,
    createGuest,
    destroyGuest,
    exec: execGuest,
    pushFile: pushHostFile,
    sendKey: sendGuestKey,
    screenshot: takeGuestScreenshot,
    encodeVideo,
    now,
    sleep: sleepGuest,
  };
}
