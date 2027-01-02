/**
 Making a copy of the UTM base: the maker script records its own process first,
 copies the finished base into the attempt folder, rewrites the identity, makes
 the machine's seed with its own key, registers the bundle with UTM, starts it
 without a window and waits until SSH answers.

 The copy replaces the base's `seed.iso` with one carrying the machine's own
 key; `hdiutil` refuses to write over the copied file, so the script removes it
 first and reports a failure of any step.

 @module
 */

import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';
import {
  utmConfigPlist,
  utmDisplayName,
} from './utm-bundle.ts';
import { utmIpAddress, } from './utm-list.ts';
import {
  runUtmctl,
} from './utmctl.ts';
import {
  runGuestSsh,
  waitForGuestSsh,
} from './utm-ssh.ts';
import {
  guestSshArgs,
  UTM_GUEST_USER,
} from './utm-ssh-keys.ts';
import { runOnHost, } from '../hosts/index.ts';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
//region Constants

/**
 Longest the maker script may take on the Mac, in milliseconds: copying the
 base and making its seed took well under a minute in the trial of 2026-12-25.
 */
const COPY_MAKER_DEADLINE_MS = 120_000;

/**
 Longest the wait for UTM to answer the copy's address lasts, in milliseconds:
 a fresh guest answered about eight seconds after its start in the trial of
 2026-12-25.
 */
const COPY_ADDRESS_WAIT_MS = 90_000;

/**
 Pause between two address questions to UTM while a copy boots, in
 milliseconds.
 */
const COPY_ADDRESS_PAUSE_MS = 1_000;

/**
 Longest the wait for SSH to answer inside the copy lasts, in milliseconds.
 */
const COPY_SSH_DEADLINE_MS = 90_000;

/**
 Guest command that grows the copied root partition and its filesystem to the
 copy's disk, which the maker grew to the shared default before the boot. The
 base's own disk is never changed.
 */
export const UTM_COPY_RESIZE_COMMAND = 'sudo growpart /dev/vda 1 || true; sudo resize2fs /dev/vda1';

/**
 Bytes in one gibibyte, turning the shared default disk size into bytes for
 `truncate` and `stat`.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

//endregion Constants

//region Maker script

/**
 Builds the maker script the Mac runs for one copy: its first act writes its own
 process number and start time into the attempt folder, then it copies the base,
 writes the identity and seed, removes the copied seed ISO `hdiutil` refuses to
 overwrite, makes the machine's own seed and registers the bundle with UTM.

 @param bundle - bundle path of the copy inside the attempt folder

 @param baseBundle - bundle path of the finished base

 @param encodedPlist - base64 of the copy's `config.plist`

 @param encodedUserData - base64 of the copy's cloud-init user-data

 @param folder - attempt folder the maker records its process in

 @param name - machine name without mvm's prefix

 @returns shell script text

 @example
 ```ts
 utmCopyMakerScript({ baseBundle, bundle, encodedPlist, encodedUserData, folder, name: 'mac-1' });
 ```
 */
export function utmCopyMakerScript({
  baseBundle,
  bundle,
  diskGiB = DEFAULT_LINUX_DISK_GIB,
  encodedPlist,
  encodedUserData,
  folder,
  name,
}: {
  readonly baseBundle: string;
  readonly bundle: string;
  readonly diskGiB?: number;
  readonly encodedPlist: string;
  readonly encodedUserData: string;
  readonly folder: string;
  readonly name: string;
},): string {
  return `set -e
folder=${shellQuote(folder,)}
mkdir -p "$folder"
printf '%s\\t%s\\n' "$$" "$(ps -p $$ -o lstart= | sed 's/^ *//;s/ *$//')" > "$folder/maker-process"
cp -c -R ${shellQuote(baseBundle,)} ${shellQuote(bundle,)}
disk=${shellQuote(`${bundle}/Data/disk.raw`,)}
wanted_bytes=${String(diskGiB * BYTES_PER_GIBIBYTE,)}
current_bytes="$(stat -f %z "$disk")"
if [ "$current_bytes" -lt "$wanted_bytes" ]; then
  truncate -s "$wanted_bytes" "$disk"
fi
printf %s ${shellQuote(encodedPlist,)} | base64 -d > ${shellQuote(`${bundle}/config.plist`,)}
mkdir -p "$folder/seed"
printf %s ${shellQuote(encodedUserData,)} | base64 -d > "$folder/seed/user-data"
printf 'instance-id: ${utmDisplayName(name,)}\nlocal-hostname: ${utmDisplayName(name,)}\n' > "$folder/seed/meta-data"
rm -f -- ${shellQuote(`${bundle}/Data/seed.iso`,)}
hdiutil makehybrid -iso -joliet -default-volume-name cidata -o ${shellQuote(`${bundle}/Data/seed.iso`,)} "$folder/seed"
open -g -a /Applications/UTM.app ${shellQuote(bundle,)}
`;
}

//endregion Maker script

//region Making a copy

/**
 Runs the maker script on the Mac, starts the copy through UTM, waits for its
 address and for SSH to answer inside it.

 @param alias - SSH alias of the Mac

 @param baseBundle - bundle path of the finished base

 @param bundle - bundle path of the copy

 @param cpus - processors the copy gets

 @param display - whether the copy's bundle carries one display device

 @param folder - attempt folder the maker records its process in

 @param key - the copy's own keypair, private key path and public key line

 @param macAddress - hardware address of the copy

 @param memoryMiB - memory of the copy in mebibytes

 @param name - machine name without mvm's prefix

 @param network - network mode, `shared` or `none`

 @param uuid - identifier of the copy, known before it starts

 @throws Error when the maker script fails, UTM refuses the start, or no address answers

 @example
 ```ts
 await makeUtmMachine({ alias: 'm1', baseBundle, bundle, cpus: 2, folder, key, macAddress, memoryMiB: 2048, name: 'mac-1', network: 'shared', uuid });
 ```
 */
export async function makeUtmMachine({
  alias,
  baseBundle,
  bundle,
  cpus,
  diskGiB,
  display = false,
  folder,
  key,
  macAddress,
  memoryMiB,
  name,
  network,
  uuid,
}: {
  readonly alias: string;
  readonly baseBundle: string;
  readonly bundle: string;
  readonly cpus: number;
  readonly diskGiB?: number;
  readonly display?: boolean;
  readonly folder: string;
  readonly key: {
    readonly privateKeyPath: string;
    readonly publicKey: string;
  };
  readonly macAddress: string;
  readonly memoryMiB: number;
  readonly name: string;
  readonly network: 'none' | 'shared';
  readonly uuid: string;
},): Promise<void> {
  /**
   Cloud-init user-data carrying this machine's own key.
   */
  const userData = `#cloud-config
users:
  - name: ${UTM_GUEST_USER}
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    lock_passwd: false
    ssh_authorized_keys:
      - ${key.publicKey}
ssh_pwauth: false
`;
  /**
   Config plist of this machine, identity already rewritten.
   */
  const plist = utmConfigPlist({
    cpus,
    diskPath: 'disk.raw',
    display,
    efiVariableStorePath: 'efi_vars.fd',
    macAddress,
    memoryMiB,
    name: utmDisplayName(name,),
    network,
    seedIsoPath: 'seed.iso',
    uuid,
  },);
  /**
   Base64 plists and user-data so no quoting crosses the host shell.
   */
  const encodedPlist = Buffer.from(
    plist,
    'utf8',
  )
    .toString('base64',);
  /**
   Encoded user-data.
   */
  const encodedUserData = Buffer.from(
    userData,
    'utf8',
  )
    .toString('base64',);
  /**
   The maker script that copies the base and registers the bundle.
   */
  const script = utmCopyMakerScript({
    baseBundle,
    bundle,
    ...((diskGiB === undefined) ? {} : { diskGiB, }),
    encodedPlist,
    encodedUserData,
    folder,
    name,
  },);
  /**
   What the maker script answered.
   */
  const made = await runOnHost({
    alias,
    deadlineMs: COPY_MAKER_DEADLINE_MS,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  if (made.status !== 0) {
    throw new Error(`making the bundle of ${name} on host ${alias} failed with status ${String(made.status,)}: ${(made.stderr
      .trim()
      || made.stdout
        .trim()
      || 'no output')}`,);
  }
  /**
   Start answer from UTM.
   */
  const started = await runUtmctl({
    alias,
    args: [
      'start',
      uuid,
    ],
  },);
  if (started.status !== 0) {
    throw new Error(`utmctl start ${uuid} failed: ${(started.stderr
      .trim()
      || started.stdout
        .trim()
      || 'no output')}`,);
  }
  if (network === 'none')
    return;
  /**
   Address UTM answers, polled within the call's bound.
   */
  const address = await (async function askUntilAnswered(): Promise<string> {
    /**
     Latest address UTM answered, empty until one comes.
     */
    let answered = '';
    /**
     When the address wait started.
     */
    const addressStarted = Date.now();
    while ((answered === '') && ((Date.now() - addressStarted) < COPY_ADDRESS_WAIT_MS)) {
      // oxlint-disable-next-line no-await-in-loop -- one address question at a time until it answers
      answered = await utmIpAddress({
        alias,
        uuid,
      },);
      if (answered === '') {
        // oxlint-disable-next-line no-await-in-loop -- wait between questions
        await delay(COPY_ADDRESS_PAUSE_MS,);
      }
    }
    return answered;
  })();
  if (address === '')
    throw new Error(`machine ${name} (UTM ${uuid}) on host ${alias} never answered with an address`,);
  await waitForGuestSsh({
    address,
    alias,
    deadlineMs: COPY_SSH_DEADLINE_MS,
    keyPath: key.privateKeyPath,
  },);
  /**
   The guest grows its copied root partition and filesystem to the copy's disk,
   which the maker gave the shared default size above.
   */
  const resized = await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: UTM_COPY_RESIZE_COMMAND,
      keyPath: key.privateKeyPath,
    },),
  },);
  if (resized.exitCode !== 0) {
    throw new Error(`growing the root filesystem of machine ${name} (UTM ${uuid}) on host ${alias} failed with status ${String(resized.exitCode,)}: ${resized.stderr
      .trim()}`,);
  }
}

//endregion Making a copy
