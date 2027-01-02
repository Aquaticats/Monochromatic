/**
 Making a macOS or Windows for Arm machine on the Mac from a kept base: copy
 the base with `cp -c -R`, give the copy its own UTM UUID, name, hardware
 address, size and disk serial with mvm's starter of that guest kind, start it
 with the starter, wait for its address, install the machine's own key and wait
 until SSH answers. The base is only read.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from '../../config.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  beginHostMachine,
  hostsForBackend,
  readHostText,
  runOnHost,
  type HostAskMachineStates,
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
} from './mac-guest-note-kind.ts';
import { windowsGuestFirmwareCopyScript, } from './mac-guest-firmware-copy.ts';
import {
  MACOS_MAX_MEMORY_GIB,
  MACOS_MAX_VCPUS,
  macMachineSize,
  macosMachineSize,
} from './mac-guest-size.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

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


/**
 Makes one macOS or Windows for Arm machine on the Mac and answers what it
 made.

 @param askStates - optional ask of the host for machine states to clear gone notes

 @param deleteAfter - optional duration after which the starter ends the machine

 @param host - optional Mac host alias

 @param kind - macOS or Windows for Arm

 @param memoryGiB - optional memory in gibibytes

 @param name - machine name

 @param network - optional network mode

 @param vcpus - optional processor count

 @returns what the machine was made with

 @throws Error when the base or drive is missing, the size is over the limit, or a build step fails

 @example
 ```ts
 const made = await createMacMachine({ kind: 'windows', name: 'win-1' });
 ```
 */
export async function createMacMachine({
  askStates,
  deleteAfter,
  host,
  kind,
  memoryGiB,
  name,
  network,
  vcpus,
}: {
  readonly askStates?: HostAskMachineStates;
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
    throw new Error(`the utm backend does not make a ${kind} machine with --network none yet: ${(kind === 'macos') ? 'its helper gives Apple\'s Virtualization framework the network device, and VZVirtualMachineConfiguration offers a virtio socket device (VZVirtioSocketDevice, header VZVirtioSocketDevice.h) that needs something running in the guest to answer, which no helper does in macOS, so without the network device nothing here can run a command or copy a file inside it' : 'adding UTM\'s own virtio-serial guest-agent device (virtserialport name org.qemu.guest_agent.0) to the QEMU starter broke the start of a fresh copy of the kept Windows base, which came up in Automatic Repair ("Diagnosing your PC") on two runs on 2026-12-26, while the unchanged starter booted the desktop in 34 s; QEMU\'s monitor alone carries only the screen, keys and power-off, not commands or files'}; no machine was made`,);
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
      shellQuote(`if [ -d ${shellQuote(baseBundle,)} ]; then printf YES; else printf NO; fi`,),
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
    ...(askStates === undefined ? {} : { askStates, }),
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
          return shellQuote(word,);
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
          return shellQuote(word,);
        },)
        .join(' ',);
      /**
       Maker script: records its process first, copies the base, rewrites the
       copy's identity, starts the starter and waits for STARTED.
       */
      const script = `set -e
folder=${shellQuote(folder,)}
mkdir -p "$folder"
started="$(ps -p $$ -o lstart= | sed 's/^ *//;s/ *$//')"
if [ -z "$started" ]; then started=UNKNOWN; fi
printf '%s\\t%s\\n' "$$" "$started" > "$folder/maker-process"
${(kind === 'windows') ? windowsGuestFirmwareCopyScript() : ''}
cp -c -R ${shellQuote(baseBundle,)} ${shellQuote(bundle,)}
${shellQuote(helper,)} ${reidWords} > "$folder/identity"
nohup ${shellQuote(helper,)} ${runWords} > "$folder/helper.log" 2>&1 < /dev/null &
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
          shellQuote(script,),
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

//endregion Creating
