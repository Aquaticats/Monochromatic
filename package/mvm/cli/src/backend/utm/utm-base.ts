/**
 The base of the UTM backend: one finished Ubuntu 24.04 arm64 cloud image on the
 external drive, checked against Canonical's checksum, turned into a raw disk
 with UTM's own `qemu-img`, given an EFI variable store and a NoCloud seed,
 started once, prepared so a copy gets an address of its own (its netplan names
 no hardware address), shut down cleanly and never started again.

 The two small programs of ours this needs (the EFI variable store and the
 `qemu-img` dlopen helper) carry their source in `utm-base-helper-sources.ts`,
are built on the Mac once, and the hash of each source is kept beside the
built binary.

 Before anything of the base stands on the Mac a host note records the machine
 UUID, folder, computer, process, process start and moment making it; a failed
 build ends its machine and folder itself and leaves no record, and the next
 create ends a killed build's remains and builds anew.

 @module
 */

import { createHash, } from 'node:crypto';
import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { repositoryRootFrom, } from '../../repository-root.ts';
import {
  removeHostNote,
  withHostHold,
  writeHostNoteBeforeMachine,
  writeHostText,
  type HostNoteMaking,
} from '../hosts/index.ts';
import { spawn, } from '../../spawn.ts';
import { utmBaseFolder, } from './config.ts';
import {
  basePrepareCommand,
  utmBaseBuildScript,
} from './utm-base-build-script.ts';
import {
  EFI_ENTITLEMENTS,
  EFI_STORE_SWIFT_SOURCE,
  QEMU_IMG_HELPER_C_SOURCE,
} from './utm-base-helper-sources.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import {
  BASE_NOTE_NAME,
  BASE_RECORD_FILE,
  endBaseBuild,
  settleBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import { utmIpAddress, } from './utm-list.ts';
import {
  posixQuote,
  runUtmctl,
} from './utmctl.ts';
import {
  newUtmUuid,
  utmConfigPlist,
} from './utm-bundle.ts';
import {
  baseKeyDir,
  ensureKeypair,
  guestSshArgs,
  utmSshCommand,
} from './utm-ssh-keys.ts';
import { waitForGuestSsh, } from './utm-ssh.ts';

export type { UtmBaseRecord, } from './utm-base-record.ts';

//region Tunables

/**
 Longest the base's address wait lasts, in milliseconds: the first boot of the
 image answers a while after UTM starts it, and the measured trial of
 2026-12-25 needed about eight seconds.
 */
const BASE_ADDRESS_WAIT_MS = 300_000;

/**
 Longest the base's stop wait lasts, in milliseconds: a clean shutdown asks
 UTM for the status until it answers stopped.
 */
const BASE_STOP_WAIT_MS = 120_000;

/**
 Pause between two questions to UTM while waiting for the base to answer an
 address or report it stopped, in milliseconds.
 */
const BASE_QUESTION_PAUSE_MS = 2_000;

//endregion Tunables

//region One build

/**
 Builds the base after its making note stands: writes the helper sources, seed
 and bundle config, runs the Mac's build script, registers and starts the
 bundle, prepares and shuts down the guest, waits for the stop, writes the
 finished record and removes the making note. A failure anywhere ends the
 machine and folder and removes the note before rethrowing with what failed
 first and what clean-up did.

 @param alias - SSH alias of the Mac

 @param note - the making note written before anything of the base stands

 @param uuid - UUID of the base machine recorded in the note

 @param efiSourceSha256 - hash of the EFI helper source

 @param qemuImgSourceSha256 - hash of the qemu-img helper source

 @param folder - base folder on the Mac

 @param bundle - base bundle path

 @returns the finished base record

 @throws Error naming the first failure and what clean-up did
 */
async function buildBase({
  alias,
  bundle,
  efiSourceSha256,
  folder,
  note,
  qemuImgSourceSha256,
  uuid,
}: {
  readonly alias: string;
  readonly bundle: string;
  readonly efiSourceSha256: string;
  readonly folder: string;
  readonly note: HostNoteMaking;
  readonly qemuImgSourceSha256: string;
  readonly uuid: string;
},): Promise<UtmBaseRecord> {
  try {
    /**
     Keypair the base carries, kept on this computer.
     */
    const baseKey = await ensureKeypair({ dir: baseKeyDir(), },);
    /**
     Scripts and seed sources written before the build script runs.
     */
    await writeHostText({
      alias,
      os: 'macos',
      path: `${folder}/efi-store.swift`,
      text: EFI_STORE_SWIFT_SOURCE,
    },);
    await writeHostText({
      alias,
      os: 'macos',
      path: `${folder}/efi-entitlements.plist`,
      text: EFI_ENTITLEMENTS,
    },);
    await writeHostText({
      alias,
      os: 'macos',
      path: `${folder}/qemu-img-helper.c`,
      text: QEMU_IMG_HELPER_C_SOURCE,
    },);
    await writeHostText({
      alias,
      os: 'macos',
      path: `${folder}/seed/user-data`,
      text: `#cloud-config
users:
  - name: mvm
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    lock_passwd: false
    ssh_authorized_keys:
      - ${baseKey.publicKey}
ssh_pwauth: false
package_update: false
`,
    },);
    await writeHostText({
      alias,
      os: 'macos',
      path: `${folder}/seed/meta-data`,
      text: 'instance-id: mvm-base\nlocal-hostname: mvm-base\n',
    },);
    await writeHostText({
      alias,
      os: 'macos',
      path: `${bundle}/config.plist`,
      text: utmConfigPlist({
        cpus: 2,
        diskPath: 'disk.raw',
        efiVariableStorePath: 'efi_vars.fd',
        macAddress: '02:6d:76:6d:00:01',
        memoryMiB: 2_048,
        name: 'mvm-base',
        network: 'shared',
        seedIsoPath: 'seed.iso',
        uuid,
      },),
    },);
    /**
     Image file name Canonical publishes for Ubuntu 24.04 arm64.
     */
    const imageName = 'noble-server-cloudimg-arm64.img';
    /**
     Download, checksum, build helpers once with source hashes, convert and make the bundle data.
     */
    const imageSha256 = (await runMacScript({
      alias,
      deadlineMs: 1_800_000,
      script: utmBaseBuildScript({
        bundle,
        efiSourceSha256,
        folder,
        imageName,
        qemuImgSourceSha256,
      },),
    },)).trim()
      .split('\n',)
      .at(-1,)
      ?.trim()
      ?? '';
    await runMacScript({
      alias,
      script: `set -e
open -g -a /Applications/UTM.app ${posixQuote(bundle,)}`,
    },);
    /**
     Start answer of the base.
     */
    const started = await runUtmctl({
      alias,
      args: [
        'start',
        uuid,
      ],
    },);
    if (started.status !== 0) {
      throw new Error(`starting the base in UTM failed: ${(started.stderr
        .trim()
        || started.stdout
          .trim()
        || 'no output')}`,);
    }
    /**
     Address UTM answers for the base.
     */
    let address = '';
    /**
     When the address wait started.
     */
    const addressStarted = Date.now();
    while ((address === '') && ((Date.now() - addressStarted) < BASE_ADDRESS_WAIT_MS)) {
      // oxlint-disable-next-line no-await-in-loop -- one address question at a time until it answers
      address = await utmIpAddress({
        alias,
        uuid,
      },);
      if (address === '') {
        // oxlint-disable-next-line no-await-in-loop -- wait between questions
        await delay(BASE_QUESTION_PAUSE_MS,);
      }
    }
    if (address === '') {
      throw new Error(`the base on host ${alias} never answered with an address; UTM's list still names ${uuid}`,);
    }
    await waitForGuestSsh({
      address,
      alias,
      deadlineMs: 120_000,
      keyPath: baseKey.privateKeyPath,
    },);
    /**
     Guest command that strips netplan's hardware-address lines so a copy gets
     an address of its own.
     */
    const prepareCommand = basePrepareCommand();
    /**
     Command and leading words of the ssh program.
     */
    const [program, ...leading] = utmSshCommand();
    await spawn({
      args: [
        ...leading,
        ...guestSshArgs({
          address,
          alias,
          command: prepareCommand,
          keyPath: baseKey.privateKeyPath,
        },),
      ],
      command: program,
    },);
    await spawn({
      args: [
        ...leading,
        ...guestSshArgs({
          address,
          alias,
          command: 'sudo shutdown -h now',
          keyPath: baseKey.privateKeyPath,
        },),
      ],
      command: program,
    },);
    /**
     Waits until UTM reports the base stopped, bounded.
     */
    let stopped = false;
    /**
     When the stop wait started.
     */
    const stopStarted = Date.now();
    while ((!stopped) && ((Date.now() - stopStarted) < BASE_STOP_WAIT_MS)) {
      /**
       What one status question answered, asked again until UTM reports the base
       stopped or the wait ends.
       */
      // oxlint-disable-next-line no-await-in-loop -- one status question at a time until stopped
      const status = await runUtmctl({
        alias,
        args: [
          'status',
          uuid,
        ],
      },);
      if ((status.status === 0) && (status.stdout
        .trim()
        === 'stopped'))
        stopped = true;
      else {
        // oxlint-disable-next-line no-await-in-loop -- wait between questions
        await delay(BASE_QUESTION_PAUSE_MS,);
      }
    }
    if (!stopped) {
      throw new Error(`the base on host ${alias} did not shut down within ${String(BASE_STOP_WAIT_MS,)} ms, so it is not used; UTM's list still names ${uuid}`,);
    }
    /**
     Record written to the Mac.
     */
    const record: UtmBaseRecord = {
      bundle,
      efiSourceSha256,
      folder,
      imageSha256,
      qemuImgSourceSha256,
      state: 'ready',
      uuid,
    };
    await writeHostText({
      alias,
      os: 'macos',
      path: `${folder}/${BASE_RECORD_FILE}`,
      text: `${JSON.stringify(
        record,
        null,
        2,
      )}\n`,
    },);
    await removeHostNote({
      alias,
      attempt: note.attempt,
      name: note.name,
      os: 'macos',
    },);
    return record;
  }
  catch (error: unknown) {
    /**
     What clean-up of this failed build proved.
     */
    const cleanup = await endBaseBuild({
      alias,
      note,
    },);
    if (cleanup.gone) {
      throw new Error(`building the base on host ${alias} failed: ${caughtValueText(error,)}; clean-up ended machine ${uuid} in UTM if it was listed, removed folder ${folder} and removed its record`, { cause: error, },);
    }
    throw new Error(`building the base on host ${alias} failed: ${caughtValueText(error,)}; clean-up left: ${cleanup.left}; the base record stays, so the next create ends it`, { cause: error, },);
  }
}

//endregion One build

//region The base

/**
 Makes sure the base stands on the Mac, building it once when absent, and
 refuses when the external drive is not there.

 @param alias - SSH alias of the Mac

 @returns the base record

 @throws Error when `/Volumes/MacData` is not there or a step of the build fails

 @example
 ```ts
 const base = await ensureUtmBase({ alias: 'm1' });
 ```
 */
export async function ensureUtmBase({ alias, }: { readonly alias: string; },): Promise<UtmBaseRecord> {
  /**
   Root folder mvm keeps its files in on the Mac.
   */
  const root = utmBaseFolder();
  /**
   Folder holding the base bundle and its build record.
   */
  const folder = `${root}/base`;
  /**
   Bundle path of the base.
   */
  const bundle = `${folder}/mvm-base.utm`;
  /**
   Whether the external drive stands there.
   */
  const driveThere = (await runMacScript({
    alias,
    script: 'if [ -d /Volumes/MacData ]; then printf YES; else printf NO; fi',
  },)).trim()
    === 'YES';
  if (!driveThere) {
    throw new Error(`the external drive /Volumes/MacData is not there on host ${alias}; nothing is made on the internal disk`,);
  }
  return await withHostHold({
    alias,
    fn: async function ensureBase(): Promise<UtmBaseRecord> {
      /**
       What earlier base work left on the Mac.
       */
      const settled = await settleBaseRecord({
        alias,
        bundle,
        folder,
      },);
      if (settled.kind === 'ready')
        return settled.record;
      /**
       Hash of the EFI helper source.
       */
      const efiSourceSha256 = createHash('sha256',)
        .update(EFI_STORE_SWIFT_SOURCE,)
        .digest('hex',);
      /**
       Hash of the qemu-img helper source.
       */
      const qemuImgSourceSha256 = createHash('sha256',)
        .update(QEMU_IMG_HELPER_C_SOURCE,)
        .digest('hex',);
      /**
       UUID of the base bundle.
       */
      const uuid = newUtmUuid();
      /**
       Making note written before anything of the base stands on the Mac.
       */
      const note = await writeHostNoteBeforeMachine({
        alias,
        backend: 'utm',
        checkout: await repositoryRootFrom(process.cwd(),),
        folder,
        machineId: uuid,
        name: BASE_NOTE_NAME,
        os: 'macos',
      },);
      return await buildBase({
        alias,
        bundle,
        efiSourceSha256,
        folder,
        note,
        qemuImgSourceSha256,
        uuid,
      },);
    },
    os: 'macos',
  },);
}

//endregion The base
