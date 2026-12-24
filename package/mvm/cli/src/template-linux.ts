/**
 Linux template baking pipeline.
 Creates a template from a cloud image by booting a temporary VM
 with cloud-init configured to install qemu-guest-agent and, for the
 dev-tools image, the repository's dev-tools recipe, then converting the
 result to a standalone qcow2.
 */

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
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
} from './dev-tools-recipe-paths.ts';
import {
  machineTracesRemovalScript,
  type DevToolsRecipe,
} from './dev-tools-recipe.ts';
import { writeDevToolsTemplateReleases, } from './dev-tools-template-releases.ts';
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
  shutdownVm,
  waitForGuestAgent,
  waitForGuestBakeReady,
  waitForShutdown,
} from './virsh-wait.ts';
import {
  defineVm,
  startVm,
} from './virsh.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Timeout for guest agent during a plain Linux template creation.
 Longer than normal because cloud-init needs to install qemu-guest-agent.
 */
const LINUX_TEMPLATE_AGENT_TIMEOUT_MS = 120_000;

/**
 Timeout for guest agent during a dev-tools Linux template creation.
 The recipe builds Git and OpenSSH from source and installs their packages, so
 the agent only starts after those steps; the bound is a deadline for a failed
 bake, never a measured duration.
 */
const DEV_TOOLS_TEMPLATE_AGENT_TIMEOUT_MS = 1_800_000;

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
        recipe,
        root: lockRoot,
        spec: effectiveSpec,
      } = choice);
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
        script: recipe.script,
        scriptPath: DEV_TOOLS_GUEST_SCRIPT_PATH,
      },
    }),
    guest: effectiveSpec,
    machineTraces: {
      script: machineTracesRemovalScript(),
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
  await waitForGuestAgent({
    name,
    timeoutMs: (recipe === NO_DEV_TOOLS_RECIPE)
      ? LINUX_TEMPLATE_AGENT_TIMEOUT_MS
      : DEV_TOOLS_TEMPLATE_AGENT_TIMEOUT_MS,
  },);
  await waitForGuestBakeReady({
    name,
    timeoutMs: (recipe === NO_DEV_TOOLS_RECIPE)
      ? LINUX_TEMPLATE_AGENT_TIMEOUT_MS
      : DEV_TOOLS_TEMPLATE_AGENT_TIMEOUT_MS,
  },);

  rl.info('template bake finished, shutting down template VM...',);
  await shutdownVm({ name, },);
  await waitForShutdown({ name, },);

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
