/**
 One UTM base build: writes the helper sources, seed and bundle config, runs
 the Mac's build script, registers and starts the bundle, prepares and shuts
 down the guest, waits for the stop, writes the finished record and removes
 the making note. A failure ends the machine and folder and removes the note
 before rethrowing with what failed first and what clean-up did.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { spawn, } from '../../spawn.ts';
import type { DevToolsRecipe, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import {
  removeHostNote,
  writeHostText,
  type HostNoteMaking,
} from '../hosts/index.ts';
import {
  basePrepareCommand,
  UTM_BASE_IMAGE_NAME,
  utmBaseBuildScript,
} from './utm-base-build-script.ts';
import {
  EFI_ENTITLEMENTS,
  EFI_STORE_SWIFT_SOURCE,
  QEMU_IMG_HELPER_C_SOURCE,
} from './utm-base-helper-sources.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import { UTM_COPY_RESIZE_COMMAND, } from './utm-copy.ts';
import {
  BASE_RECORD_FILE,
  endBaseBuild,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import { utmIpAddress, } from './utm-list.ts';
import {
  runUtmctl,
} from './utmctl.ts';
import { utmConfigPlist, } from './utm-bundle.ts';
import {
  baseKeyDir,
  ensureKeypair,
  guestSshArgs,
  utmSshCommand,
} from './utm-ssh-keys.ts';
import {
  runGuestSsh,
  waitForGuestSsh,
} from './utm-ssh.ts';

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
 Builds the base after its making note stands.

 @param alias - SSH alias of the Mac

 @param note - the making note written before anything of the base stands

 @param uuid - UUID of the base machine recorded in the note

 @param efiSourceSha256 - hash of the EFI helper source

 @param qemuImgSourceSha256 - hash of the qemu-img helper source

 @param folder - base folder on the Mac

 @param bundle - base bundle path

 @param displayName - name UTM lists this base under

 @param recipe - dev-tools recipe the base guest runs before it shuts down

 @returns the finished base record

 @throws Error naming the first failure and what clean-up did

 @example
 ```ts
 const record = await buildBase({ alias: 'm1', bundle, efiSourceSha256, folder, note, qemuImgSourceSha256, uuid });
 ```
 */
export async function buildBase({
  alias,
  bundle,
  displayName,
  efiSourceSha256,
  folder,
  note,
  qemuImgSourceSha256,
  recipe,
  uuid,
}: {
  readonly alias: string;
  readonly bundle: string;
  readonly displayName: string;
  readonly efiSourceSha256: string;
  readonly folder: string;
  readonly note: HostNoteMaking;
  readonly qemuImgSourceSha256: string;
  readonly recipe: DevToolsRecipe;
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
      text: `instance-id: ${displayName}\nlocal-hostname: ${displayName}\n`,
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
        name: displayName,
        network: 'shared',
        seedIsoPath: 'seed.iso',
        uuid,
      },),
    },);
    /**
     Image file name Canonical publishes for Ubuntu 26.04 arm64.
     */
    const imageName = UTM_BASE_IMAGE_NAME;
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
open -g -a /Applications/UTM.app ${shellQuote(bundle,)}`,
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
     The base guest grows its root filesystem to the disk size the recipe needs.
     */
    const grown = await runGuestSsh({
      args: guestSshArgs({
        address,
        alias,
        command: UTM_COPY_RESIZE_COMMAND,
        keyPath: baseKey.privateKeyPath,
      },),
    },);
    if (grown.exitCode !== 0) {
      throw new Error(`growing the root filesystem of the base on host ${alias} failed with status ${String(grown.exitCode,)}: ${grown.stderr
        .trim()}`,);
    }
    /**
     Answer of the dev-tools recipe the guest runs as root before anything
     shapes it for copies.
     */
    const recipeRun = await runGuestSsh({
      args: guestSshArgs({
        address,
        alias,
        command: 'sudo --non-interactive -- sh -s',
        keyPath: baseKey.privateKeyPath,
      },),
      input: recipe.script,
    },);
    if (recipeRun.exitCode !== 0) {
      throw new Error(`the dev-tools recipe on the base guest failed with status ${String(recipeRun.exitCode,)}: ${recipeRun.stderr
        .trim()}`,);
    }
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
      madeAt: new Date()
        .toISOString(),
      qemuImgSourceSha256,
      recipeDigest: recipe.digest,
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
      throw new Error(
        `building the base on host ${alias} failed: ${caughtValueText(error,)}; clean-up ended machine ${uuid} in UTM if it was listed, removed folder ${folder} and removed its record`,
        { cause: error, },
      );
    }
    throw new Error(
      `building the base on host ${alias} failed: ${caughtValueText(error,)}; clean-up left: ${cleanup.left}; the base record stays, so the next create ends it`,
      { cause: error, },
    );
  }
}

//endregion One build
