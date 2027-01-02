/**
 Linux template baking pipeline.
 Creates a template from a cloud image by booting a temporary VM
 with cloud-init configured to install qemu-guest-agent and, for the
 dev-tools image, the repository's dev-tools recipe, then converting the
 result to a standalone qcow2.
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  createSeedIso,
  NO_SEED_ISO,
} from './cloud-init.ts';
import {
  DEFAULT_DISK_SIZE,
} from './config.ts';
import {
  devToolsImageChoiceOf,
  devToolsSystemOf,
  isDevToolsImage,
} from './dev-tools-image.ts';
import {
  COMPILED_PROGRAM_DELIVERY_FILES,
  type DevToolsCompiledFile,
  compiledBaseOfCachyosFileName,
  compiledProgramRecipeEntriesOf,
  devToolsCompiledProgramInputsOf,
  ensureDevToolsCompiledPrograms,
} from './dev-tools-compiled-programs.ts';
import { DEV_TOOLS_GUEST_SCRIPT_PATH, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import { devToolsPinsOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-pins.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import {
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
  machineTracesRemovalScript,
} from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
import { writeDevToolsTemplateReleases, } from './dev-tools-template-releases.ts';
import { withVirtualizationTools, } from './dev-tools-virtualization.ts';
import {
  newDatedTemplatePath,
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import { ensureImage, } from './image.ts';
import { plainTemplateBakeRecipeDigest, } from './plain-template-recipe.ts';
import type {
  ImageDigest,
  LinuxImageSpec,
} from './registry.ts';
import {
  TEMPLATE_BAKE_RECORD_VERSION,
  writeTemplateBakeRecord,
} from './template-bake-record.ts';
import { fileDigest, } from './verify-image-download.ts';
import { qemuImg, } from './qemu-img.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';
import { linuxTemplateDefinition, } from './template-definition.ts';
import {
  TEMPLATE_GUEST_HOSTNAME,
  templateBakeImageOf,
  templateBakeMachine,
} from './template-bake-machine.ts';
import {
  defineVm,
  startVm,
} from './virsh.ts';
import { shutDownVm, } from './wait-for-a-guest-to-shut-down.ts';
import { waitForLinuxTemplateBake, } from './wait-for-a-linux-template-bake.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Outer bound of a dev-tools Linux template bake, whose recipe builds Git and
 OpenSSH from source: a deadline for a failed bake, never a measured duration.
 A plain bake has none, and ends only on what its guest says or stops doing
 (`wait-for-a-linux-template-bake.ts`).
 */
const DEV_TOOLS_TEMPLATE_BAKE_TIMEOUT_MS = 1_800_000;

/**
 Sentinel for a plain bake with no dev-tools recipe.
 */
const NO_DEV_TOOLS_RECIPE: unique symbol = Symbol('a plain bake with no dev-tools recipe',);

/**
 Creates a Linux template from a cloud image by booting a temporary VM
 with cloud-init configured to install qemu-guest-agent and, for an image with
 dev tools, the repository's recipe, then converting the result to a standalone
 qcow2.
 
 @param spec - Linux image specification from the registry
 
 @returns Absolute path to the baked template qcow2
 
 @throws Error when template creation fails
 
 @example
 ```ts
 const path = await ensureLinuxTemplate(IMAGES['ubuntu'] as LinuxImageSpec);
 ```
 */
export async function ensureLinuxTemplate(spec: LinuxImageSpec,): Promise<string> {
  /**
   Logger scoped to this template-bake call so log lines carry the function name.
   */
  const rl = tagged({
    tag: ensureLinuxTemplate.name,
    l,
  },);
  /**
   Image this bake boots; the plain image when a dev-tools spec found no lock.
   */
  let effectiveSpec: LinuxImageSpec = spec;
  /**
   Recipe the bake runs, or {@link NO_DEV_TOOLS_RECIPE} for a plain image.
   */
  let recipe: DevToolsRecipe | typeof NO_DEV_TOOLS_RECIPE = NO_DEV_TOOLS_RECIPE;
  /**
   Folder holding the lock the dev-tools recipe was read from, or empty text
   when the bake runs without a lock.
   */
  let lockRoot = '';
  /**
   Finished archives and their checksums carried by the seed ISO.
   */
  const compiledDelivery: DevToolsCompiledFile[] = [];
  if (isDevToolsImage(spec,)) {
    /**
     Which image the fallback or lock selects for this bake.
     */
    const choice = await devToolsImageChoiceOf({
      spec,
      system: devToolsSystemOf(spec,),
    },);
    if (choice.kind === 'plain') {
      rl.info(choice.note,);
      effectiveSpec = choice.spec;
      /**
       Newest plain template, used without another bake when one is here.
       */
      const cached = await newestFixedImageTemplate(effectiveSpec,);
      if (cached !== NO_FIXED_IMAGE_TEMPLATE) {
        rl.info(`using cached template ${cached}`,);
        return cached;
      }
    }
    else {
      ({
        root: lockRoot,
        spec: effectiveSpec,
      } = choice);
      /**
       Recipe the lock names, with the virtualization tools already in front.
       */
      const baseRecipe = choice.recipe;
      /**
       System the recipe prepares.
       */
      const system = devToolsSystemOf(effectiveSpec,);
      /**
       Base the archived programs must fit: the exact system and, for CachyOS,
       the processor level this bake's image uses.
       */
      const base = (system === 'cachyos')
        ? compiledBaseOfCachyosFileName(effectiveSpec.fileName,)
        : undefined;
      /**
       Pins of the recipe the lock names.
       */
      const pins = await devToolsPinsOf({ root: lockRoot, },);
      /**
       Finished archives of the compiled programs, built in a container of the base only when absent.
       */
      const compiled = await ensureDevToolsCompiledPrograms({
        programs: devToolsCompiledProgramInputsOf({
          ...(base === undefined ? {} : { base, }),
          pins,
          system,
        },),
      },);
      /**
       Recipe installing those archives.
       */
      const compiledRecipe = await devToolsRecipeOf({
        compiledPrograms: compiledProgramRecipeEntriesOf(compiled,),
        root: lockRoot,
        system,
      },);
      /**
       Recipe with the virtualization tools in front, keeping the shared
       recipe's digest for the template's name.
       */
      const virtualizedRecipe = withVirtualizationTools({
        recipe: compiledRecipe,
        system,
      },);
      recipe = {
        digest: baseRecipe.digest,
        script: virtualizedRecipe.script,
      };
      /**
       Bytes of each finished archive and checksum delivered through the seed ISO.
       */
      for (const file of COMPILED_PROGRAM_DELIVERY_FILES) {
        /**
         One finished program archive of this bake.
         */
        const program = compiled.get(file.program,);
        if (program === undefined)
          continue;
        /**
         Bytes of one finished program archive.
         */
        // oxlint-disable-next-line no-await-in-loop -- one archive at a time read into the seed ISO
        const archiveBytes = await readFile(program.archivePath,);
        compiledDelivery.push(
          {
            bytes: archiveBytes,
            isoName: file.isoArchiveName,
            guestName: file.archiveName,
          },
          {
            bytes: new TextEncoder().encode(`${program.sha256}\n`,),
            isoName: file.isoChecksumName,
            guestName: file.checksumName,
          },
        );
      }
    }
  }
  /**
   Final on-disk path for the new dated baked template qcow2; written after the overlay is flattened.
   */
  const templatePath = await newDatedTemplatePath({
    ...(recipe === NO_DEV_TOOLS_RECIPE ? {} : { digest: recipe.digest, }),
    spec: effectiveSpec,
  },);

  rl.info(
    `creating template ${templatePath} with qemu-guest-agent pre-installed...`,
  );

  /**
   Cached cloud image used as the qcow2 backing file during the bake.
   */
  const baseImage = await ensureImage(effectiveSpec,);
  /**
   This bake's own machine, stopped and removed on scope exit, even on early throws.
   */
  await using machine = await templateBakeMachine({
    image: (recipe === NO_DEV_TOOLS_RECIPE)
      ? templateBakeImageOf(effectiveSpec.templateFileName,)
      : `${templateBakeImageOf(effectiveSpec.templateFileName,)}-dev-tools`,
    rl,
  },);
  /**
   The bake machine's name, and the folder holding its overlay disk and seed ISO.
   */
  const {
    folder: vmDir,
    name,
  } = machine;

  /**
   Overlay qcow2 with `baseImage` as its backing file; the bake mutates this overlay.
   */
  const diskPath = join(
    vmDir,
    'disk.qcow2',
  );

  rl.info('creating overlay disk from base image...',);
  await qemuImg({
    args: [
      'create',
      '-f',
      'qcow2',
      '-b',
      baseImage,
      '-F',
      'qcow2',
      diskPath,
      DEFAULT_DISK_SIZE,
    ],
  },);

  /**
   NoCloud seed ISO carrying cloud-init user-data that installs `qemu-guest-agent`
   and, for the dev-tools image, the recipe; {@link NO_SEED_ISO} for Windows.
   */
  const seedIso = await createSeedIso({
    ...(recipe === NO_DEV_TOOLS_RECIPE ? {} : {
      devTools: {
        ...(compiledDelivery.length === 0 ? {} : { compiledFiles: compiledDelivery, }),
        script: recipe.script,
        scriptPath: DEV_TOOLS_GUEST_SCRIPT_PATH,
      },
    }),
    guest: effectiveSpec,
    machineTraces: {
      script: machineTracesRemovalScript(effectiveSpec,),
      scriptPath: DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
    },
    name: TEMPLATE_GUEST_HOSTNAME,
    template: true,
    vmDir,
  },);
  /**
   Libvirt domain XML for the temporary install VM.
   */
  const xml = linuxTemplateDefinition({
    diskPath,
    name,
    ...((seedIso === NO_SEED_ISO) ? {} : { seedIsoPath: seedIso, }),
  },);

  await defineVm({
    vmDir,
    xml,
  },);
  await startVm({ name, },);
  await waitForLinuxTemplateBake({
    ...((recipe === NO_DEV_TOOLS_RECIPE) ? {} : { deadlineMs: DEV_TOOLS_TEMPLATE_BAKE_TIMEOUT_MS, }),
    name,
  },);

  rl.info('template bake finished, shutting down template VM...',);
  await shutDownVm({ name, },);

  rl.info('converting overlay to standalone template image...',);
  await writeCacheFileIntoPlace({
    destPath: templatePath,
    replace: false,
    write: async function convertTemplate(temporaryPath,) {
      await qemuImg({
        args: [
          'convert',
          '-O',
          'qcow2',
          diskPath,
          temporaryPath,
        ],
      },);
    },
  },);

  rl.info(`template image saved to ${templatePath}`,);
  if (lockRoot !== '') {
    await writeDevToolsTemplateReleases({
      root: lockRoot,
      templatePath,
    },);
  }

  /**
   Digest of the base image bytes this bake started from.
   */
  const baseImageDigest: ImageDigest = ((typeof effectiveSpec.integrity) === 'string')
    ? {
      algorithm: 'sha256',
      hex: await fileDigest({
        algorithm: 'sha256',
        path: baseImage,
      },),
    }
    : effectiveSpec.integrity;
  await writeTemplateBakeRecord({
    record: {
      bakeRecipeDigest: (recipe === NO_DEV_TOOLS_RECIPE)
        ? plainTemplateBakeRecipeDigest(effectiveSpec,)
        : recipe.digest,
      bakedAt: new Date().toISOString(),
      baseImageDigest: baseImageDigest.hex,
      version: TEMPLATE_BAKE_RECORD_VERSION,
    },
    templatePath,
  },);

  return templatePath;
}
