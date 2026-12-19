import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  DATA_IMAGES_DIR,
  IMAGES_DIR,
} from './config.ts';
import { moveImagesIntoTheCacheFolder, } from './move-images-into-the-cache-folder.ts';
import { pathExists, } from './path-exists.ts';
import { reactosTemplateForCreate, } from './reactos-templates.ts';
import type {
  FixedImageSpec,
  ResolvedImage,
} from './registry.ts';
import { ensureLinuxTemplate, } from './template-linux.ts';
import { ensureWindowsTemplate, } from './template-windows.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

export {
  TEMPLATE_VM_NAME,
  templateVmGuard,
} from './template-shared.ts';

/**
 Ensures a template image exists for the given image spec, creating it
 if not already cached. Dispatches to the appropriate template baking
 pipeline based on the OS family:
 
 - **Linux**: via {@link ensureLinuxTemplate}, creates a temporary VM from
   the cloud image, installs qemu-guest-agent via cloud-init, and captures
   the result
 - **Windows**: via {@link ensureWindowsTemplate}, boots from the evaluation
   ISO with an Autounattend.xml answer file, performs a full unattended
   installation, and captures the result
 
 Each image gets its own template (e.g. `template-ubuntu.qcow2`,
 `template-windows.qcow2`) so multiple distros coexist in the cache.
 
 @param spec - Image specification from the registry
 
 @returns Absolute path to the template qcow2 image
 
 @throws Error when template creation fails
 
 @example
 ```ts
 const linuxTemplate = await ensureTemplate(IMAGES['ubuntu']);
 const windowsTemplate = await ensureTemplate(IMAGES['windows']);
 ```
 */
export async function ensureTemplate(spec: FixedImageSpec,): Promise<string> {
  /**
   Tagged logger so template-baking messages name the call site.
   */
  const rl = tagged({
    tag: ensureTemplate.name,
    l,
  },);

  // The only place a cached image is needed is here and the bake below it, so the
  // images an earlier mvm left in the data folder move once, on the first command
  // that needs one, and no other command touches them.
  await moveImagesIntoTheCacheFolder({
    cacheImagesFolder: IMAGES_DIR,
    dataImagesFolder: DATA_IMAGES_DIR,
  },);

  /**
   Cached template location reused when present, baked when missing.
   */
  const templatePath = join(
    IMAGES_DIR,
    spec.templateFileName,
  );

  if (await pathExists(templatePath,)) {
    rl.info(`using cached template ${templatePath}`,);
    return templatePath;
  }

  return await bakeTemplate(spec,);
}

/**
 Rebuilds a template beside any cached template and renames the replacement
 over the cached name only when the bake is whole, so a failed or interrupted
 bake leaves the cached template that was there working.
 
 @param spec - Image specification from the registry
 
 @returns Absolute path to the refreshed template qcow2 image
 
 @throws Error when template creation fails, leaving any cached template whole
 
 @example
 ```ts
 const linuxTemplate = await refreshTemplate(IMAGES['ubuntu']);
 ```
 */
export async function refreshTemplate(spec: FixedImageSpec,): Promise<string> {
  /**
   Tagged logger so template-baking messages name the call site.
   */
  const rl = tagged({
    tag: refreshTemplate.name,
    l,
  },);

  await moveImagesIntoTheCacheFolder({
    cacheImagesFolder: IMAGES_DIR,
    dataImagesFolder: DATA_IMAGES_DIR,
  },);

  rl.info(`rebuilding template ${spec.templateFileName} beside any cached template`,);
  return await bakeTemplate(spec,);
}

/**
 Bakes one template from its image specification.
 
 @param spec - Image specification from the registry
 
 @returns Absolute path to the baked template qcow2 image
 
 @throws Error when template creation fails
 */
async function bakeTemplate(spec: FixedImageSpec,): Promise<string> {
  if (spec.osFamily
    === 'windows')
    return await ensureWindowsTemplate(spec,);
  return await ensureLinuxTemplate(spec,);
}

/**
 The template a create makes its guest's disk over, and what the create should say
 about it: a registry image's baked template, the ReactOS build a create chose
 (`reactos-templates.ts`), or a person's own template file.

 @param resolved - the image as `resolveImage` answered it

 @returns the template's path and the sentences to print about it

 @throws Error when a template cannot be had

 @example
 ```ts
 const { notes, templatePath } = await templateForCreate(await resolveImage('reactos'));
 ```
 */
export async function templateForCreate(resolved: ResolvedImage,): Promise<{
  readonly notes: readonly string[];
  readonly templatePath: string;
}> {
  if (resolved.kind === 'custom') {
    return {
      notes: [],
      templatePath: resolved.customTemplatePath,
    };
  }
  if (resolved.spec
    .osFamily
    === 'reactos')
    return await reactosTemplateForCreate({ spec: resolved.spec, },);
  return {
    notes: [],
    templatePath: await ensureTemplate(resolved.spec,),
  };
}
