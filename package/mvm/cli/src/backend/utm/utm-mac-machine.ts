/**
 Making a macOS or Windows for Arm machine on the Mac from a kept base: copy
 the base with `cp -c -R`, give the copy its own UTM UUID, name, hardware
 address, size and disk serial with mvm's starter of that guest kind, start it
 with the starter, wait for its address, install the machine's own key and wait
 until SSH answers. The base is only read.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  beginHostMachine,
  hostsForBackend,
  readHostText,
  runOnHost,
  type HostMadeMachine,
  type HostNoteMaking,
} from '../hosts/index.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import {
  bundleName,
  macAddressFor,
  newUtmUuid,
  utmDisplayName,
} from './utm-bundle.ts';
import {
  ensureMacStarter,
  type MacGuestKind,
} from './mac-guest-starter.ts';
import {
  macosBaseBundle,
  windowsBaseBundle,
} from './mac-guest-bases.ts';
import {
  ensureMacMachineKey,
  ensureMacosBaseKey,
  ensureWindowsBaseKey,
} from './mac-guest-secrets.ts';
import {
  waitForMacosGuestAddress,
  windowsGuestLoopback,
  windowsGuestPortFor,
} from './mac-guest-address.ts';
import {
  installMacosMachineKey,
  waitForMacosGuestSsh,
} from './macos-guest-ssh-commands.ts';
import {
  installWindowsMachineKey,
  waitForWindowsGuestSsh,
} from './windows-guest-ssh-commands.ts';
import { readMacClockSeconds, } from './utm-delete-after.ts';
import { endMacMachine, } from './utm-mac-end.ts';
import {
  macGuestAttemptFolder,
  macosAttemptFolder,
} from './mac-guest-note-kind.ts';

export { macosAttemptFolder, };
import { posixQuote, } from './utmctl.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Most processors one macOS test machine may take on the Mac.
 */
export const MACOS_MAX_VCPUS = 4;

/**
 Most memory in gibibytes one macOS test machine may take on the Mac.
 */
export const MACOS_MAX_MEMORY_GIB = 6;

/**
 Most processors one Mac guest machine may take on the Mac.
 */
const MAC_GUEST_MAX_VCPUS = MACOS_MAX_VCPUS;

/**
 Most memory in gibibytes one Mac guest machine may take on the Mac.
 */
const MAC_GUEST_MAX_MEMORY_GIB = MACOS_MAX_MEMORY_GIB;

/**
 Processors a Mac guest machine gets when the create names none.
 */
const DEFAULT_MAC_GUEST_VCPUS = 2;

/**
 Memory in gibibytes a Mac guest machine gets when the create names none.
 */
const DEFAULT_MAC_GUEST_MEMORY_GIB = 4;

/**
 Mebibytes in one gibibyte, turning the caller's memory size into the MiB the
 bundle plist holds.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 Milliseconds in one second, turning deadline seconds into a date.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds the guest address and SSH may take to answer.
 */
const GUEST_WAIT_MS = 120_000;

//endregion Constants

//region Folders and notes

/**
 Checks a create's size against the Mac's limits: at most four processors and
 six gibibytes.

 @param vcpus - processors asked, or absent

 @param memoryGiB - memory asked, or absent

 @param kind - guest kind for the refusal

 @returns the size to make

 @throws Error when the size is over the limit

 @example
 ```ts
 const size = macMachineSize({ memoryGiB: 4, vcpus: 2 });
 ```
 */
export function macMachineSize({
  kind = 'macos',
  memoryGiB,
  vcpus,
}: {
  readonly kind?: MacGuestKind;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryGiB: number;
  readonly vcpus: number
} {
  /**
   Memory the machine would take.
   */
  const memory = memoryGiB ?? DEFAULT_MAC_GUEST_MEMORY_GIB;
  /**
   Processors the machine would take.
   */
  const cpus = vcpus ?? DEFAULT_MAC_GUEST_VCPUS;
  if (cpus > MAC_GUEST_MAX_VCPUS) {
    throw new Error(`a ${kind} machine on the Mac takes at most ${String(MAC_GUEST_MAX_VCPUS,)} processors; ${String(cpus,)} was asked`,);
  }
  if (memory > MAC_GUEST_MAX_MEMORY_GIB) {
    throw new Error(`a ${kind} machine on the Mac takes at most ${String(MAC_GUEST_MAX_MEMORY_GIB,)} GiB of memory; ${String(memory,)} GiB was asked`,);
  }
  return {
    memoryGiB: memory,
    vcpus: cpus,
  };
}

/**
 Checks a macOS create's size against the Mac's limits.

 @param args - processors and memory asked

 @returns the size to make

 @throws Error when the size is over the limit
 */
export function macosMachineSize({
  memoryGiB,
  vcpus,
}: {
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): {
  readonly memoryGiB: number;
  readonly vcpus: number
} {
  return macMachineSize({
    kind: 'macos',
    ...(memoryGiB === undefined ? {} : { memoryGiB, }),
    ...(vcpus === undefined ? {} : { vcpus, }),
  },);
}

/**
 Makes one macOS or Windows for Arm machine on the Mac and answers what it
 made.

 @param args - guest kind, machine name, host alias, size and optional delete-after time

 @returns what the machine was made with

 @throws Error when the base or drive is missing, the size is over the limit, or a build step fails

 @example
 ```ts
 const made = await createMacMachine({ kind: 'windows', name: 'win-1' });
 ```
 */
export async function createMacMachine({
  deleteAfter,
  host,
  kind,
  memoryGiB,
  name,
  network,
  vcpus,
}: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly kind: MacGuestKind;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'shared' | 'user';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  if (network === 'none') {
    throw new Error(`the utm backend cannot make a ${kind} machine with --network none: removing its network device removes SSH, and no serial agent exists yet`,);
  }
  /**
   Size checked against the Mac's limits.
   */
  const size = macMachineSize({
    kind,
    ...(memoryGiB === undefined ? {} : { memoryGiB, }),
    ...(vcpus === undefined ? {} : { vcpus, }),
  },);
  /**
   Base bundle path on the Mac.
   */
  const baseBundle = (kind === 'macos') ? macosBaseBundle() : windowsBaseBundle();
  /**
   Hosts offering utm.
   */
  const foundHosts = await hostsForBackend({
    backend: 'utm',
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   First host.
   */
  const [firstHost,] = foundHosts;
  if (firstHost === undefined)
    throw new Error('no host offers the utm backend',);
  /**
   Alias of the Mac this create works on.
   */
  const {alias} = firstHost;
  /**
   Whether the base bundle stands on the Mac.
   */
  const baseCheck = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(`if [ -d ${posixQuote(baseBundle,)} ]; then printf YES; else printf NO; fi`,),
    ],
  },);
  if ((baseCheck.status !== 0) || (baseCheck.stdout
    .trim()
    !== 'YES')) {
    throw new Error(`the kept ${(kind === 'macos') ? 'macOS' : 'Windows for Arm'} base bundle ${baseBundle} is not on host ${alias}; nothing is made`,);
  }
  /**
   Starter binary path on the Mac, built and signed when missing or older than its source.
   */
  const helper = await ensureMacStarter({
    alias,
    kind,
  },);
  /**
   Identifier known before anything starts.
   */
  const uuid = newUtmUuid();
  /**
   Hardware address of this machine.
   */
  const macAddress = macAddressFor(uuid,);
  /**
   Disk serial of a Windows machine's copied drive, new for each copy.
   */
  const diskSerial = newUtmUuid();
  /**
   Loopback port a Windows machine's QEMU forwards to its SSH.
   */
  const port = (kind === 'windows') ? windowsGuestPortFor(uuid,) : undefined;
  /**
   Folder chosen for this attempt, part of the note before anything runs.
   */
  const folder = macGuestAttemptFolder({
    kind,
    name,
  },);
  /**
   Bundle path inside the attempt folder.
   */
  const bundle = `${folder}/${bundleName(name,)}`;
  /**
   Keypair this machine has of its own, kept on this computer.
   */
  const machineKey = await ensureMacMachineKey({ uuid, },);
  /**
   Base key kept on this computer readable by the account alone.
   */
  const baseKey = (kind === 'macos')
    ? await ensureMacosBaseKey({
      alias,
      baseBundle,
    },)
    : await ensureWindowsBaseKey({
      alias,
      baseBundle,
    },);
  /**
   What the create made.
   */
  const made: HostMadeMachine = await beginHostMachine({
    backend: 'utm',
    endMachine: endMacMachine,
    folder,
    ...(host === undefined ? {} : { host, }),
    machineId: uuid,
    memoryGiB: size.memoryGiB,
    name,
    maker: async function maker(_place: {
      readonly note: HostNoteMaking;
    },) {
      /**
       Display name the bundle carries.
       */
      const displayName = utmDisplayName(name,);
      /**
       Deadline epoch seconds the starter ends the machine at, counted from
       the Mac's own clock inside the maker, when asked.
       */
      const deadlineEpoch = (deleteAfter === undefined)
        ? undefined
        : (await readMacClockSeconds({ alias, },) + durationSeconds(deleteAfter,));
      /**
       Identity rewrite words of the starter.
       */
      const reidWords = [
        'reid',
        bundle,
        uuid,
        displayName,
        macAddress,
        String(size.vcpus,),
        String(size.memoryGiB * MEBIBYTES_PER_GIBIBYTE,),
        ...((kind === 'windows') ? [diskSerial,] : []),
      ]
        .map(function q(word,) {
          return posixQuote(word,);
        },)
        .join(' ',);
      /**
       Start words of the starter.
       */
      const runWords = [
        'run',
        bundle,
        ...((kind === 'windows') ? [String(port ?? 0,),] : []),
        ...((deadlineEpoch === undefined) ? [] : [String(deadlineEpoch,),]),
      ]
        .map(function q(word,) {
          return posixQuote(word,);
        },)
        .join(' ',);
      /**
       Maker script: records its process first, copies the base, rewrites the
       copy's identity, starts the starter and waits for STARTED.
       */
      const script = `set -e
folder=${posixQuote(folder,)}
mkdir -p "$folder"
if [ -f /Applications/UTM.app/Contents/Resources/qemu/edk2-aarch64-code.fd ]; then cp /Applications/UTM.app/Contents/Resources/qemu/edk2-aarch64-code.fd "$folder/edk2-aarch64-code.fd"; fi
started="$(ps -p $$ -o lstart= | sed 's/^ *//;s/ *$//')"
if [ -z "$started" ]; then started=UNKNOWN; fi
printf '%s\\t%s\\n' "$$" "$started" > "$folder/maker-process"
cp -c -R ${posixQuote(baseBundle,)} ${posixQuote(bundle,)}
${posixQuote(helper,)} ${reidWords} > "$folder/identity"
nohup ${posixQuote(helper,)} ${runWords} > "$folder/helper.log" 2>&1 < /dev/null &
hpid=$!
hstarted="$(ps -p "$hpid" -o lstart= | sed 's/^ *//;s/ *$//')"
if [ -z "$hstarted" ]; then hstarted=UNKNOWN; fi
printf '%s\\t%s\\n' "$hpid" "$hstarted" > "$folder/guest-process"
i=0
while [ "$i" -lt 1200 ]; do
  if grep -q '^STARTED$' "$folder/helper.log" 2>/dev/null; then printf STARTED; exit 0; fi
  if grep -q 'START_FAILED' "$folder/helper.log" 2>/dev/null; then cat "$folder/helper.log" >&2; exit 1; fi
  if ! kill -0 "$hpid" 2>/dev/null; then cat "$folder/helper.log" >&2; exit 1; fi
  sleep 0.1
  i=$((i + 1))
done
echo "the ${kind} guest starter did not print STARTED" >&2
exit 1`;
      /**
       What the script answered.
       */
      const madeAnswer = await runOnHost({
        alias,
        deadlineMs: 180_000,
        words: [
          'sh',
          '-c',
          posixQuote(script,),
        ],
      },);
      if (madeAnswer.status !== 0) {
        throw new Error(`making the ${kind} bundle of ${name} on host ${alias} failed with status ${String(madeAnswer.status,)}: ${(madeAnswer.stderr
          .trim()
          || madeAnswer.stdout
            .trim()
          || 'no output')}`,);
      }
      if (kind === 'macos') {
        /**
         Address the Mac's lease file names for this machine's hardware address.
         */
        const address = await waitForMacosGuestAddress({
          alias,
          deadlineMs: GUEST_WAIT_MS,
          macAddress,
          name,
        },);
        await installMacosMachineKey({
          address,
          alias,
          baseKeyPath: baseKey,
          publicKey: machineKey.publicKey,
        },);
        await waitForMacosGuestSsh({
          address,
          alias,
          deadlineMs: GUEST_WAIT_MS,
          keyPath: machineKey.privateKeyPath,
        },);
      }
      else {
        /**
         Loopback address QEMU on the Mac forwards to the guest's SSH.
         */
        const address = windowsGuestLoopback();
        await waitForWindowsGuestSsh({
          address,
          alias,
          deadlineMs: GUEST_WAIT_MS,
          folder,
          keyPath: baseKey,
          port: port ?? 0,
        },);
        await installWindowsMachineKey({
          address,
          alias,
          baseKeyPath: baseKey,
          port: port ?? 0,
          publicKey: machineKey.publicKey,
        },);
        await waitForWindowsGuestSsh({
          address,
          alias,
          deadlineMs: GUEST_WAIT_MS,
          folder,
          keyPath: machineKey.privateKeyPath,
          port: port ?? 0,
        },);
      }
      /**
       Identity file the starter wrote, read so a failed write is seen as one.
       */
      const identity = await readHostText({
        alias,
        os: 'macos',
        path: `${folder}/identity`,
      },);
      if (!identity.includes(uuid,)) {
        throw new Error(`the ${kind} starter did not rewrite the identity of ${name} in ${bundle}`,);
      }
      if (deleteAfter !== undefined) {
        tagged({
          tag: createMacMachine.name,
          l,
        },)
          .info(`the starter runs ${kind} machine ${uuid} with a deadline; at ${new Date((deadlineEpoch ?? 0) * MILLISECONDS_PER_SECOND).toISOString()} it stops the guest and removes its folder after ${deleteAfter}`,);
      }
      return {
        created: {
          machineKind: 'virtual-machine',
          ...((kind === 'windows') ? { osFamily: 'windows' as const, } : {}),
          provider: 'utm',
          providerName: displayName,
          sizeLine: `${String(size.vcpus,)} processors, ${String(size.memoryGiB,)} GiB, a copy of the ${(kind === 'macos') ? 'macOS' : 'Windows for Arm'} base on the Mac's external drive`,
        } satisfies CreatedMachine,
        machineId: uuid,
      };
    },
  },);
  return made.created;
}

/**
 Makes one macOS machine on the Mac and answers what it made.

 @param args - create arguments

 @returns what the machine was made with
 */
export async function createMacosMachine(args: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'shared' | 'user';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  return await createMacMachine({
    kind: 'macos',
    ...args,
  },);
}

/**
 Makes one Windows for Arm machine on the Mac and answers what it made.

 @param args - create arguments

 @returns what the machine was made with
 */
export async function createWindowsMachine(args: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'shared' | 'user';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  return await createMacMachine({
    kind: 'windows',
    ...args,
  },);
}

//endregion Creating
