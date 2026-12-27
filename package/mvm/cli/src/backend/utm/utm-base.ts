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

import { repositoryRootFrom, } from '../../repository-root.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { devToolsRecipeOf, } from '../../dev-tools-recipe.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import {
  withHostHold,
  writeHostNoteBeforeMachine,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import {
  EFI_STORE_SWIFT_SOURCE,
  QEMU_IMG_HELPER_C_SOURCE,
} from './utm-base-helper-sources.ts';
import { buildBase, } from './utm-base-build.ts';
import { utmBaseNeedsRebuild, } from './utm-base-freshness.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import {
  BASE_NOTE_NAME,
  deleteBaseRows,
  settleBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import { newUtmUuid, } from './utm-bundle.ts';
import { posixQuote, } from './utmctl.ts';

export type { UtmBaseRecord, } from './utm-base-record.ts';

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
       Folder holding the repository's lock, or the absent sentinel.
       */
      const lockRoot = await devToolsLockRoot();
      if (lockRoot === NO_LOCK_ROOT) {
        throw new Error('the utm base carries the repository dev tools in one folder and needs a chromapm.lock.json; none was found at or above the working folder',);
      }
      /**
       Dev-tools recipe this base holds, for the Arm guest.
       */
      const recipe = await devToolsRecipeOf({
        architecture: 'arm64',
        root: lockRoot,
        system: 'ubuntu',
      },);
      /**
       What earlier base work left on the Mac.
       */
      const settled = await settleBaseRecord({
        alias,
        bundle,
        folder,
      },);
      if (settled.kind === 'ready') {
        /**
         Record of the base that already stands.
         */
        const { record, } = settled;
        if (!utmBaseNeedsRebuild({
          baseRecipeDigest: record.recipeDigest,
          madeAt: record.madeAt,
          nowMs: Date.now(),
          recipeDigest: recipe.digest,
        },))
          return record;
      }
      if (settled.kind === 'ready') {
        // A base older than a day or baked with another recipe is replaced: its UTM row and folder go before the new disk is made.
        await deleteBaseRows({ alias, },);
        await runMacScript({
          alias,
          script: `rm -rf -- ${posixQuote(folder,)}`,
        },);
      }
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
        recipe,
        uuid,
      },);
    },
    os: 'macos',
  },);
}

//endregion The base
