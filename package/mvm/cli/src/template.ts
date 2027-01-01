import { basename, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  DATA_IMAGES_DIR,
  IMAGES_DIR,
} from './config.ts';
import {
  devToolsImageChoiceOf,
  devToolsLockRoot,
  devToolsSystemOf,
  isDevToolsImage,
  noLockPlainTemplateNoteOf,
} from './dev-tools-image.ts';
import {
  devToolsNoBakeForWorktreeLine,
  devToolsOtherRecipeLine,
  devToolsPlainFallbackLine,
  startDevToolsTemplateBake,
} from './dev-tools-template-bake-start.ts';
import {
  clearDevToolsTemplateBakeFailure,
  readDevToolsTemplateBakeFailedDigest,
} from './dev-tools-template-bake.ts';
import {
  devToolsReleaseDiffLineOf,
  devToolsReleaseRowsFromLock,
  readDevToolsTemplateReleases,
} from './dev-tools-template-releases.ts';
import {
  devToolsDigestOfTemplateName,
  installedFixedImageTemplates,
  newestFixedImageTemplate,
  NO_DEV_TOOLS_DIGEST,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import { removeOldFixedImageTemplates, } from './fixed-image-template-removal.ts';
import { moveImagesIntoTheCacheFolder, } from './move-images-into-the-cache-folder.ts';
import { reactosTemplateForCreate, } from './reactos-templates.ts';
import {
  NO_RECIPE_DIGEST,
  storedImageChoiceOf,
  storedImageRecipeDigestOf,
} from './backend/stored-cloud-images/index.ts';
import { NO_LOCK_ROOT, } from './backend/run-commit/run-commit-work-needs.ts';
import type {
  FixedImageSpec,
  LinuxImageSpec,
  ResolvedImage,
} from './registry.ts';
import { ensureLinuxTemplate, } from './template-linux.ts';
import { ensureWindowsTemplate, } from './template-windows.ts';
import {
  ensureWindowsDevToolsTemplate,
  refreshWindowsDevToolsTemplate,
} from './windows-dev-tools-template.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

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
 
 Each image's templates are dated files (`template-ubuntu-<date>.qcow2`), and a
 create uses the newest; an undated `template-ubuntu.qcow2` an earlier mvm baked
 counts as the oldest. Multiple distros coexist in the cache.
 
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

  if ((spec.osFamily === 'windows') && (spec.devToolsLayer === true))
    return await ensureWindowsDevToolsTemplate({ spec, },);
  if ((spec.osFamily === 'linux') && isDevToolsImage(spec,)) {
    /**
     System the image's dev-tools recipe prepares.
     */
    const system = devToolsSystemOf(spec,);
    /**
     Folder holding the caller's lock, or the sentinel when none is found.
     */
    const root = await devToolsLockRoot();
    if (root === NO_LOCK_ROOT) {
      rl.info(noLockPlainTemplateNoteOf(system,),);
      return await plainTemplateFor({
        rl,
        spec,
      },);
    }
    /**
     Recipe digest this checkout's lock names, with the virtualization tools the
     bake installs.
     */
    const digest = await storedImageRecipeDigestOf({
      addVirtualizationTools: true,
      rl,
      system,
    },);
    if (digest === NO_RECIPE_DIGEST) {
      rl.info(noLockPlainTemplateNoteOf(system,),);
      return await plainTemplateFor({
        rl,
        spec,
      },);
    }
    /**
     Digest of the recipe the branch main holds, equal to this checkout's when
     main cannot be asked.
     */
    const mainDigest = await storedImageRecipeDigestOf({
      addVirtualizationTools: true,
      lockOnMain: true,
      rl,
      system,
    },);
    /**
     Whether this worktree's lock differs from main's, so no bake starts for it.
     */
    const offMain = (mainDigest !== NO_RECIPE_DIGEST) && (mainDigest !== digest);
    /**
     Standing dev-tools templates of this image, newest first.
     */
    const templates = await installedFixedImageTemplates(spec,);
    /**
     Standing templates with the recipe digest each name carries.
     */
    const images = templates.flatMap(function templateWithDigest(template,) {
      /**
       Recipe digest the template's name carries.
       */
      const templateDigest = devToolsDigestOfTemplateName({
        name: template.name,
        spec,
      },);
      return ((typeof templateDigest) === 'string')
        ? [{
          digest: templateDigest,
          path: template.path,
        },]
        : [];
    },);
    /**
     Template this create boots and whether a bake starts beside it.
     */
    const {
      chosen,
      startBake,
    } = storedImageChoiceOf({
      digest,
      images,
    });
    if (chosen !== undefined) {
      /**
       Release rows the caller's lock and the chosen template name.
       */
      const [currentReleases, templateReleases,] = await Promise.all([
        devToolsReleaseRowsFromLock({ root, },),
        readDevToolsTemplateReleases({ templatePath: chosen.path, },),
      ],);
      rl.info(devToolsReleaseDiffLineOf({
        currentReleases,
        lockRoot: root,
        templatePath: chosen.path,
        templateReleases,
      },),);
      if (offMain) {
        if (startBake)
          rl.info(devToolsOtherRecipeLine({
            offMain,
            root,
            started: false,
            system,
            templatePath: chosen.path,
          },),);
        else
          rl.info(devToolsNoBakeForWorktreeLine(),);
      }
      else if (startBake) {
        /**
         Whether an earlier bake of this recipe failed and is not tried again.
         */
        const failedBefore = (await readDevToolsTemplateBakeFailedDigest({ system, },)) === digest;
        /**
         Whether the background dev-tools bake unit started.
         */
        const started = failedBefore
          ? false
          : await startDevToolsTemplateBake({
            rl,
            root,
            system,
          },);
        rl.info(devToolsOtherRecipeLine({
          failedBefore,
          root,
          started,
          system,
          templatePath: chosen.path,
        },),);
      }
      return chosen.path;
    }
    /**
     Plain template the create boots at once while the dev-tools bake runs beside it.
     */
    const plainPath = await plainTemplateFor({
      rl,
      spec,
    },);
    /**
     Whether an earlier bake of this recipe failed and is not tried again.
     */
    const failedBefore = (await readDevToolsTemplateBakeFailedDigest({ system, },)) === digest;
    /**
     Whether the background dev-tools bake unit started.
     */
    const started = (failedBefore || offMain)
      ? false
      : await startDevToolsTemplateBake({
        rl,
        root,
        system,
      },);
    rl.info(devToolsPlainFallbackLine({
      failedBefore,
      offMain,
      plainTemplatePath: plainPath,
      root,
      started,
      system,
    },),);
    return plainPath;
  }

  /**
   Newest cached template of this image, reused when present even when its
   digest is older than the lock's, so a create never waits for a newer bake.
   */
  const templatePath = await newestFixedImageTemplate(spec,);

  if (templatePath !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`using cached template ${templatePath}`,);
    return templatePath;
  }

  return await bakeTemplate(spec,);
}

/**
 The plain template of a dev-tools Ubuntu spec: the newest plain template when
 one stands, or a fresh plain bake.

 @param rl - logger the bake reports through

 @param spec - dev-tools Ubuntu image specification

 @returns path of the plain template

 @throws Error when the plain template must be baked and the bake fails
 */
async function plainTemplateFor({
  rl,
  spec,
}: {
  readonly rl: { readonly info: (message: string,) => void };
  readonly spec: LinuxImageSpec;
},): Promise<string> {
  /**
   Plain Ubuntu spec sharing the dev-tools spec's source and digest.
   */
  const plainSpec: LinuxImageSpec = {
    ...spec,
    devTools: false,
  };
  /**
   Newest plain template already here.
   */
  const cached = await newestFixedImageTemplate(plainSpec,);
  if (cached !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`using plain template ${cached}`,);
    return cached;
  }
  return await bakeTemplate(plainSpec,);
}

/**
 Bakes a new dated template beside any cached template and removes older
 templates of the same image that no guest's disk names. A failed or interrupted
 bake leaves every cached template whole and removes none of them.
 
 @param spec - Image specification from the registry
 
 @param force - bake a dev-tools template even when its name already carries
 the current recipe digest, because its base image changed
 
 @returns Absolute path to the new dated template qcow2 image
 
 @throws Error when template creation fails, leaving any cached template whole
 
 @example
 ```ts
 const linuxTemplate = await refreshTemplate({ spec: IMAGES['ubuntu'] });
 ```
 */
export async function refreshTemplate(
  {
    force = false,
    spec,
  }: {
    readonly force?: boolean;
    readonly spec: FixedImageSpec;
  },
): Promise<string> {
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

  if ((spec.osFamily === 'windows') && (spec.devToolsLayer === true))
    return await refreshWindowsDevToolsTemplate({ spec, },);
  if ((spec.osFamily === 'linux') && isDevToolsImage(spec,)) {
    /**
     System the image's dev-tools recipe prepares.
     */
    const system = devToolsSystemOf(spec,);
    /**
     Recipe or the plain fallback for this update.
     */
    const choice = await devToolsImageChoiceOf({
      spec,
      system,
    },);
    if (choice.kind === 'plain') {
      rl.info(choice.note,);
      /**
       Plain template this fallback bake published.
       */
      const templatePath = await bakeTemplate(choice.spec,);
      await removeOldFixedImageTemplates({
        keepPath: templatePath,
        spec: choice.spec,
      },);
      return templatePath;
    }
    /**
     Recipe the lock names.
     */
    const { recipe, } = choice;
    /**
     Recipe digest the lock names.
     */
    const { digest: recipeDigest, } = recipe;
    /**
     Newest template already here, which a same-digest refresh keeps as it is.
     */
    const newest = await newestFixedImageTemplate(spec,);
    if (newest !== NO_FIXED_IMAGE_TEMPLATE) {
      /**
       Digest the newest template's name carries.
       */
      const newestDigest = devToolsDigestOfTemplateName({
        name: basename(newest,),
        spec,
      },);
      if ((!force)
        && (newestDigest !== NO_DEV_TOOLS_DIGEST)
        && (newestDigest === recipeDigest)) {
        rl.info(`template ${newest} already holds dev-tools digest ${recipeDigest}, so update leaves it`,);
        await removeOldFixedImageTemplates({
          keepPath: newest,
          spec,
        },);
        return newest;
      }
    }
    rl.info(`rebuilding dev-tools template ${spec.templateFileName} for digest ${recipeDigest}`,);
    /**
     Path of the new dated template bake just published.
     */
    const templatePath = await ensureLinuxTemplate(spec,);
    await clearDevToolsTemplateBakeFailure({ system, },);
    await removeOldFixedImageTemplates({
      keepPath: templatePath,
      spec,
    },);
    return templatePath;
  }

  rl.info(`rebuilding template ${spec.templateFileName} under a new dated name`,);
  /**
   Path of the new dated template bake just published.
   */
  const templatePath = await bakeTemplate(spec,);
  await removeOldFixedImageTemplates({
    keepPath: templatePath,
    spec,
  },);
  return templatePath;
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
