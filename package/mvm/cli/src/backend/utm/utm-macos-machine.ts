/**
 Making a macOS machine on the Mac from the kept base: copy the base with
 `cp -c -R`, give the copy its own UTM UUID, name, hardware address and macOS
 machine identifier with the helper mvm builds, start it with the helper, wait
 for its DHCP lease and install the machine's own key. The base is only read.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  beginHostMachine,
  type HostAskMachineStates,
  hostsForBackend,
  readHostText,
  runOnHost,
  type HostMadeMachine,
  type HostNoteMaking,
} from '../hosts/index.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import { utmBaseFolder, } from './config.ts';
import {
  bundleName,
  macAddressFor,
  newUtmUuid,
  utmDisplayName,
} from './utm-bundle.ts';
import {
  ensureMacosGuestHelper,
  macosBaseBundle,
} from './macos-guest-helper.ts';
import {
  ensureMacosBaseKey,
  ensureMacosMachineKey,
} from './macos-guest-secrets.ts';
import { waitForMacosGuestAddress, } from './macos-guest-address.ts';
import {
  installMacosMachineKey,
  waitForMacosGuestSsh,
} from './macos-guest-ssh-commands.ts';
import { readMacClockSeconds, } from './utm-delete-after.ts';
import { endMacosMachine, } from './utm-macos-end.ts';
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
 Processors a macOS machine gets when the create names none.
 */
const DEFAULT_MACOS_VCPUS = 2;

/**
 Memory in gibibytes a macOS machine gets when the create names none, the
 restore image's own minimum.
 */
const DEFAULT_MACOS_MEMORY_GIB = 4;

/**
 Mebibytes in one gibibyte, turning the caller's memory size into the MiB
 UTM's plist holds.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

/**
 Milliseconds in one second, turning deadline seconds into a date.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds the DHCP lease and SSH may take to answer.
 */
const GUEST_WAIT_MS = 120_000;

//endregion Constants

//region Folders and notes

/**
 Folder chosen for one macOS attempt, below mvm's folder on the external drive,
 marked with `macos-` so a note tells a macOS machine from a Linux one.
 
 @param name - machine name

 @returns attempt folder path

 @example
 ```ts
 const folder = macosAttemptFolder({ name: 'mac-1' });
 ```
 */
export function macosAttemptFolder({ name, }: { readonly name: string; },): string {
  return `${utmBaseFolder()}/macos-${name}-${randomUUID()}`;
}

/**
 Whether a note names a macOS machine, read from its attempt folder.

 @param note - host note

 @returns whether it is a macOS machine's note

 @example
 ```ts
 isMacosNote({ folder: '/Volumes/MacData/mvm/macos-mac-1-abc' }); // true
 ```
 */
export function isMacosNote(note: { readonly folder: string; },): boolean {
  /**
   Last path part of the attempt folder.
   */
  const base = note.folder
    .slice(note.folder
      .lastIndexOf('/',)
      + 1,);
  return base.startsWith('macos-',);
}

//endregion Folders and notes

//region Creating

/**
 Checks a create's size against the Mac's limits: at most four processors and
 six gibibytes, and no more than the base image's minimum.
 
 @param vcpus - processors asked, or absent
 
 @param memoryGiB - memory asked, or absent
 
 @returns the size to make
 
 @throws Error when the size is over the limit

 @example
 ```ts
 const size = macosMachineSize({ memoryGiB: 4, vcpus: 2 });
 ```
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
  /**
   Memory the machine would take.
   */
  const memory = memoryGiB ?? DEFAULT_MACOS_MEMORY_GIB;
  /**
   Processors the machine would take.
   */
  const cpus = vcpus ?? DEFAULT_MACOS_VCPUS;
  if (cpus > MACOS_MAX_VCPUS) {
    throw new Error(`a macOS machine on the Mac takes at most ${String(MACOS_MAX_VCPUS,)} processors; ${String(cpus,)} was asked`,);
  }
  if (memory > MACOS_MAX_MEMORY_GIB) {
    throw new Error(`a macOS machine on the Mac takes at most ${String(MACOS_MAX_MEMORY_GIB,)} GiB of memory; ${String(memory,)} GiB was asked`,);
  }
  return {
    memoryGiB: memory,
    vcpus: cpus,
  };
}

/**
 Makes one macOS machine on the Mac and answers what it made.

 @param deleteAfter - duration after which the helper stops the machine, or absent

 @param host - SSH alias of the Mac, or absent when only one offers `utm`

 @param memoryGiB - memory wanted, or absent for the default

 @param name - machine name without mvm's prefix

 @param network - network mode asked, or absent

 @param vcpus - processors wanted, or absent for the default

 @returns what the machine was made with

 @throws Error when the base or drive is missing, the size is over the limit, or a build step fails

 @example
 ```ts
 const made = await createMacosMachine({ name: 'mac-1' });
 ```
 */
export async function createMacosMachine({
  askStates,
  deleteAfter,
  host,
  memoryGiB,
  name,
  network,
  vcpus,
}: {
  readonly askStates?: HostAskMachineStates;
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'shared' | 'user';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  if (network === 'none') {
    throw new Error('the utm backend cannot make a macOS machine with --network none: removing its network device removes SSH, and no serial agent exists yet',);
  }
  /**
   Size checked against the Mac's limits.
   */
  const size = macosMachineSize({
    ...(memoryGiB === undefined ? {} : { memoryGiB, }),
    ...(vcpus === undefined ? {} : { vcpus, }),
  },);
  /**
   Base bundle path on the Mac.
   */
  const baseBundle = macosBaseBundle();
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
    throw new Error(`the kept macOS base bundle ${baseBundle} is not on host ${alias}; nothing is made`,);
  }
  /**
   Helper binary path on the Mac, built and signed when missing or older than its source.
   */
  const helper = await ensureMacosGuestHelper({ alias, },);
  /**
   Identifier known before anything starts.
   */
  const uuid = newUtmUuid();
  /**
   Hardware address of this machine.
   */
  const macAddress = macAddressFor(uuid,);
  /**
   Folder chosen for this attempt, part of the note before anything runs.
   */
  const folder = macosAttemptFolder({ name, },);
  /**
   Bundle path inside the attempt folder.
   */
  const bundle = `${folder}/${bundleName(name,)}`;
  /**
   Keypair this machine has of its own, kept on this computer.
   */
  const machineKey = await ensureMacosMachineKey({ uuid, },);
  /**
   Base key kept on this computer readable by the account alone.
   */
  const baseKey = await ensureMacosBaseKey({
    alias,
    baseBundle,
  },);
  /**
   What the create made.
   */
  const made: HostMadeMachine = await beginHostMachine({
    ...(askStates === undefined ? {} : { askStates, }),
    backend: 'utm',
    endMachine: endMacosMachine,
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
       Deadline epoch seconds the helper ends the machine at, counted from the
       Mac's own clock inside the maker, when asked.
       */
      const deadlineEpoch = (deleteAfter === undefined)
        ? undefined
        : (await readMacClockSeconds({ alias, },) + durationSeconds(deleteAfter,));
      /**
       Maker script: records its process first, copies the base, rewrites the
       copy's identity, starts the helper and waits for STARTED.
       */
      const script = `set -e
folder=${posixQuote(folder,)}
mkdir -p "$folder"
started="$(ps -p $$ -o lstart= | sed 's/^ *//;s/ *$//')"
if [ -z "$started" ]; then started=UNKNOWN; fi
printf '%s\\t%s\\n' "$$" "$started" > "$folder/maker-process"
cp -c -R ${posixQuote(baseBundle,)} ${posixQuote(bundle,)}
${posixQuote(helper,)} reid ${posixQuote(bundle,)} ${posixQuote(uuid,)} ${posixQuote(displayName,)} ${posixQuote(macAddress,)} ${String(size.vcpus,)} ${String(size.memoryGiB * MEBIBYTES_PER_GIBIBYTE,)} > "$folder/identity"
nohup ${posixQuote(helper,)} run ${posixQuote(bundle,)}${deadlineEpoch === undefined ? '' : ` ${String(deadlineEpoch,)}`} > "$folder/helper.log" 2>&1 < /dev/null &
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
echo "the macOS guest helper did not print STARTED" >&2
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
        throw new Error(`making the macOS bundle of ${name} on host ${alias} failed with status ${String(madeAnswer.status,)}: ${(madeAnswer.stderr
          .trim()
          || madeAnswer.stdout
            .trim()
          || 'no output')}`,);
      }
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
      /**
       Identity file the helper wrote, read so a failed write is seen as one.
       */
      const identity = await readHostText({
        alias,
        os: 'macos',
        path: `${folder}/identity`,
      },);
      if (!identity.includes(uuid,)) {
        throw new Error(`the macOS helper did not rewrite the identity of ${name} in ${bundle}`,);
      }
      if (deleteAfter !== undefined) {
        tagged({
          tag: createMacosMachine.name,
          l,
        },)
          .info(`the helper runs macOS machine ${uuid} with a deadline; at ${new Date((deadlineEpoch ?? 0) * MILLISECONDS_PER_SECOND).toISOString()} it stops the guest and removes its folder after ${deleteAfter}`,);
      }
      return {
        created: {
          machineKind: 'virtual-machine',
          provider: 'utm',
          providerName: displayName,
          sizeLine: `${String(size.vcpus,)} processors, ${String(size.memoryGiB,)} GiB, a copy of the macOS base on the Mac's external drive`,
        } satisfies CreatedMachine,
        machineId: uuid,
      };
    },
  },);
  return made.created;
}

//endregion Creating
