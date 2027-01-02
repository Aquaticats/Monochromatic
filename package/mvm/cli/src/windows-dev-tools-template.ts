/**
 The dev-tools layer on the finished Windows templates: a bake starts a guest on
 an overlay of the newest plain Windows template, installs the tools, shuts it
 down cleanly and publishes the standalone result as a dated template whose name
 carries the recipe digest.

 A create never bakes and never waits for a bake. It takes the newest layer
 template that stands, whatever digest it has, and says in one line which
 releases differ from the caller's `chromapm.lock.json`. When no layer template
 stands it uses the plain template at once, says so in one line and starts a
 bake beside it in a background unit of its own. Only `mvm update`, which the
 daily update runs, bakes a new digest in the foreground and removes older
 layer templates.

 Installing Windows is never repeated for a new tool release. The plain
 templates stay reachable as `windows-plain` and `windows-desktop-plain`.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  NO_LOCK_ROOT,
  lockRootOf,
} from './backend/run-commit/run-commit-work-needs.ts';
import { waitForDevToolsTemplateBake, } from './dev-tools-template-bake-lock.ts';
import {
  type WindowsDevToolsBakeStartOutcome,
  startWindowsDevToolsBakeUnit,
} from './windows-dev-tools-bake-start.ts';
import { IMAGES_DIR, } from './config.ts';
import {
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import type { WindowsImageSpec, } from './registry.ts';
import { bakeWindowsDevToolsTemplate, } from './windows-dev-tools-template-bake.ts';
import {
  WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV,
  WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV,
  WINDOWS_DEV_TOOLS_PASSED_ENVIRONMENT_KEYS,
} from './windows-dev-tools-template-background-bake.ts';
import {
  installedWindowsDevToolsTemplates,
  layerSpecOf,
  plainWindowsSpecOf,
  removeOlderWindowsDevToolsTemplates,
  windowsDevToolsBakeUnitOf,
  windowsDevToolsImageKeyOf,
} from './windows-dev-tools-template-definition.ts';
import {
  windowsDevToolsPlainFallbackLine,
  windowsDevToolsPlainWhileBakeLine,
} from './windows-dev-tools-template-lines.ts';
import { plainWindowsTemplateOf, } from './windows-dev-tools-plain-template.ts';
import {
  readWindowsDevToolsReleaseRecord,
  windowsDevToolsReleasesOf,
  windowsDevToolsTemplateUseLine,
} from './windows-dev-tools-release-record.ts';
import { windowsDevToolsRecipeOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-recipe.ts';

export { windowsDevToolsPlainFallbackLine, } from './windows-dev-tools-template-lines.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Create path

/**
 Picks the newest dev-tools layer template that stands for a create and says in
 one line which releases differ from the caller's lock. When none stands it
 uses the plain template at once, says so in one line and starts a bake beside
 the create in a background unit. A missing plain template is installed first,
 because nothing can start without one.

 @param spec - the dev-tools layer image specification

 @param root - folder the lock search starts from

 @returns path of the newest layer template, or of the plain template when none stands

 @throws Error when the plain template must be installed and that fails, or when the lock cannot be read

 @example
 ```ts
 const template = await ensureWindowsDevToolsTemplate({ spec: IMAGES.windows });
 ```
 */
export async function ensureWindowsDevToolsTemplate({
  root = process.cwd(),
  spec,
}: {
  readonly root?: string;
  readonly spec: WindowsImageSpec;
},): Promise<string> {
  /**
   Logger scoped to this call so the messages carry the function name.
   */
  const rl = tagged({
    tag: ensureWindowsDevToolsTemplate.name,
    l,
  },);
  /**
   Plain image specification the layer is built over.
   */
  const plainSpec = plainWindowsSpecOf({ spec, },);
  /**
   Newest plain template the layer starts from, installed first when missing.
   */
  const plainPath = await plainWindowsTemplateOf(plainSpec,);
  /**
   Folder holding the lock, or the sentinel when none is found.
   */
  const lockRoot = await lockRootOf({ root, },);
  if (lockRoot === NO_LOCK_ROOT) {
    rl.info(windowsDevToolsPlainFallbackLine({
      plainTemplatePath: plainPath,
      root,
    },),);
    return plainPath;
  }
  /**
   Recipe built from the caller's lock and the plain template.
   */
  const recipe = await windowsDevToolsRecipeOf({
    plainTemplatePath: plainPath,
    root: lockRoot,
  },);
  /**
   The newest layer template that stands for this image, whatever digest it has.
   */
  const [newest,] = await installedWindowsDevToolsTemplates({ spec, },);
  if (newest !== undefined) {
    rl.info(windowsDevToolsTemplateUseLine({
      lock: windowsDevToolsReleasesOf(recipe.pins,),
      record: await readWindowsDevToolsReleaseRecord(newest.path,),
      templatePath: newest.path,
    },),);
    return newest.path;
  }
  /**
   Unit name one bake of this image runs in.
   */
  const unitName = windowsDevToolsBakeUnitOf({ spec, },);
  /**
   What starting the background bake answered.
   */
  const start = await startWindowsDevToolsBake({
    lockRoot,
    spec,
    unitName,
  },);
  rl.info(windowsDevToolsPlainWhileBakeLine({
    plainTemplatePath: plainPath,
    start,
    unitName,
  },),);
  return plainPath;
}

/**
 Starts one dev-tools layer bake beside a create in a transient background unit
 of its own; the fixed unit name gives one bake per image even when several
 creates start together.

 @param lockRoot - folder the bake reads its lock from

 @param spec - the dev-tools layer image specification

 @param unitName - fixed unit name whose name gives one bake per image

 @returns whether the unit start was spawned, or why none started

 @example
 ```ts
 await startWindowsDevToolsBake({ lockRoot: '/repo', spec: IMAGES.windows, unitName: windowsDevToolsBakeUnitOf({ spec: IMAGES.windows }) });
 ```
 */
async function startWindowsDevToolsBake({
  lockRoot,
  spec,
  unitName,
}: {
  readonly lockRoot: string;
  readonly spec: WindowsImageSpec;
  readonly unitName: string;
},): Promise<WindowsDevToolsBakeStartOutcome> {
  /**
   Logger scoped to this start.
   */
  const rl = tagged({
    tag: startWindowsDevToolsBake.name,
    l,
  },);
  /**
   Environment the unit receives through `--setenv=`.
   */
  const environment: Record<string, string> = {
    [WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV]: windowsDevToolsImageKeyOf({ spec, },),
    [WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV]: lockRoot,
  };
  for (const key of WINDOWS_DEV_TOOLS_PASSED_ENVIRONMENT_KEYS) {
    /**
     Current value of the variable, when set.
     */
    const value = process.env[key];
    if ((value !== undefined) && (value !== ''))
      environment[key] = value;
  }
  return await startWindowsDevToolsBakeUnit({
    entryArgs: [
      '--backend',
      'libvirt',
      'bake-windows-dev-tools',
    ],
    environment,
    rl,
    unitName,
  },);
}

//endregion Create path

//region Update path

/**
 Renews the dev-tools template for an update: bakes a new layer only when the
 recipe digest changed, and otherwise keeps the template of this digest whole.
 Uses the plain template and says so in one line when no `chromapm.lock.json` is
 found.

 @param spec - the dev-tools layer image specification

 @param root - folder the lock search starts from

 @returns path of the kept or newly baked dev-tools template, or of the plain template when no lock is found

 @throws Error when the plain template or the layer bake fails; old templates stay whole

 @example
 ```ts
 const template = await refreshWindowsDevToolsTemplate({ spec: IMAGES.windows });
 ```
 */
export async function refreshWindowsDevToolsTemplate({
  root = process.cwd(),
  spec,
}: {
  readonly root?: string;
  readonly spec: WindowsImageSpec;
},): Promise<string> {
  /**
   Logger scoped to this call so the messages carry the function name.
   */
  const rl = tagged({
    tag: refreshWindowsDevToolsTemplate.name,
    l,
  },);
  /**
   Plain image specification the layer is built over.
   */
  const plainSpec = plainWindowsSpecOf({ spec, },);
  /**
   Folder holding the lock, or the sentinel when none is found.
   */
  const lockRoot = await lockRootOf({ root, },);
  if (lockRoot === NO_LOCK_ROOT) {
    /**
     Plain template the fallback uses.
     */
    const plainPath = await plainWindowsTemplateOf(plainSpec,);
    rl.info(windowsDevToolsPlainFallbackLine({
      plainTemplatePath: plainPath,
      root,
    },),);
    return plainPath;
  }
  /**
   Newest plain template the layer starts from.
   */
  const plainPath = await plainWindowsTemplateOf(plainSpec,);
  /**
   Recipe built from the lock and the plain template.
   */
  const recipe = await windowsDevToolsRecipeOf({
    plainTemplatePath: plainPath,
    root: lockRoot,
  },);
  /**
   Existing templates of this digest, newest first.
   */
  const existing = await newestFixedImageTemplate(layerSpecOf({
    digest: recipe.digest,
    spec,
  },),);
  if (existing !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`the Windows dev tools digest is unchanged, keeping ${existing}`,);
    await removeOlderWindowsDevToolsTemplates({
      digest: recipe.digest,
      keepPath: existing,
      spec,
    },);
    return existing;
  }
  /**
   Claim of this image's bake lock, waiting for a create's background bake to
   release it so the two never bake the same image at once.
   */
  /**
   Bake lock held while this update bakes or removes older layers.
   */
  await using _bakeLock = await waitForDevToolsTemplateBake({
    directory: IMAGES_DIR,
    image: windowsDevToolsImageKeyOf({ spec, },),
  },);
  /**
   Templates of this digest that stand now; a create's bake may have finished
   while update waited for the lock.
   */
  const standing = await newestFixedImageTemplate(layerSpecOf({
    digest: recipe.digest,
    spec,
  },),);
  if (standing !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`the Windows dev tools digest is unchanged, keeping ${standing}`,);
    await removeOlderWindowsDevToolsTemplates({
      digest: recipe.digest,
      keepPath: standing,
      spec,
    },);
    return standing;
  }
  /**
   Path of the layer template this update just baked.
   */
  const baked = await bakeWindowsDevToolsTemplate({
    plainTemplatePath: plainPath,
    recipe,
    rl,
    spec,
  },);
  await removeOlderWindowsDevToolsTemplates({
    digest: recipe.digest,
    keepPath: baked,
    spec,
  },);
  return baked;
}

//endregion Update path
