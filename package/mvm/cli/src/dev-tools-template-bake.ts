/**
 Baking one local dev-tools template now, in the background unit a create
 starts when no template stands. It never removes an older template and does
 nothing when a dev-tools template already stands, so two creates cannot bake
 in turns over each other's template.
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  cachyosDevToolsImageForHost,
} from './cachyos-server-edition.ts';
import { IMAGES_DIR, } from './config.ts';
import {
  devToolsImageChoiceOf,
  devToolsLockRoot,
  devToolsSystemFromEnvironment,
} from './dev-tools-image.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import {
  devToolsDigestOfTemplateName,
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import {
  localDevToolsTemplateAge,
} from './local-dev-tools-image-age.ts';
import {
  IMAGES,
  type LinuxImageSpec,
} from './registry.ts';
import { ensureLinuxTemplate, } from './template-linux.ts';
import { NO_LOCK_ROOT, } from './backend/run-commit/run-commit-work-needs.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Failed bake marks

/**
 Path of the mark naming the recipe whose last local dev-tools template bake
 failed.

 @param system - system whose bake the mark belongs to

 @returns path of the mark file
 */
function devToolsTemplateBakeFailurePath({
  system,
}: {
  readonly system: DevToolsSystem;
},): string {
  return join(
    IMAGES_DIR,
    `.dev-tools-template-bake-failed-${system}`,
  );
}

/**
 Digest of the recipe whose last local dev-tools template bake failed, or empty
 text when none failed or the mark cannot be read.

 @param system - system whose bake the mark belongs to

 @returns the failed recipe digest, or empty text

 @example
 ```ts
 await readDevToolsTemplateBakeFailedDigest({ system: 'ubuntu' });
 ```
 */
export async function readDevToolsTemplateBakeFailedDigest({
  system,
}: {
  readonly system: DevToolsSystem;
},): Promise<string> {
  try {
    return (await readFile(
      devToolsTemplateBakeFailurePath({ system, },),
      'utf8',
    )).trim();
  }
  catch (error: unknown) {
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      tagged({
        tag: readDevToolsTemplateBakeFailedDigest.name,
        l,
      },)
        .debug(`the failed dev-tools bake mark for ${system} could not be read: ${String(error,)}`,);
    return '';
  }
}

/**
 Records that a local dev-tools template bake of one recipe failed.

 @param digest - digest of the recipe whose bake failed

 @param system - system whose bake failed

 @example
 ```ts
 await recordDevToolsTemplateBakeFailure({ digest, system: 'ubuntu' });
 ```
 */
export async function recordDevToolsTemplateBakeFailure({
  digest,
  system,
}: {
  readonly digest: string;
  readonly system: DevToolsSystem;
},): Promise<void> {
  await mkdir(
    IMAGES_DIR,
    { recursive: true, },
  );
  await writeFile(
    devToolsTemplateBakeFailurePath({ system, },),
    digest,
  );
}

/**
 Clears the mark of a failed local dev-tools template bake.

 @param system - system whose mark is cleared

 @example
 ```ts
 await clearDevToolsTemplateBakeFailure({ system: 'ubuntu' });
 ```
 */
export async function clearDevToolsTemplateBakeFailure({
  system,
}: {
  readonly system: DevToolsSystem;
},): Promise<void> {
  await rm(
    devToolsTemplateBakeFailurePath({ system, },),
    { force: true, },
  );
}

//endregion Failed bake marks

//region Baking

/**
 The registry's dev-tools Ubuntu image specification.

 @returns the Ubuntu specification carrying the dev tools flag

 @throws Error when the registry no longer holds the dev-tools Ubuntu image

 @example
 ```ts
 const spec = devToolsUbuntuSpecification();
 ```
 */
export function devToolsUbuntuSpecification(): LinuxImageSpec {
  /**
   Registry entry for the default Ubuntu image.
   */
  const spec = IMAGES.ubuntu;
  if ((spec === undefined) || (spec.osFamily !== 'linux')
    || (spec.devTools !== true))
    throw new Error('the registry holds no dev-tools ubuntu entry any more',);
  return spec;
}

/**
 The registry's dev-tools image specification for one system, choosing the
 CachyOS level this host runs.

 @param system - system whose dev-tools spec is wanted

 @returns the registry dev-tools specification for that system

 @throws Error when the registry holds no such dev-tools image

 @example
 ```ts
 const spec = await devToolsSpecificationOf({ system: 'cachyos' });
 ```
 */
export async function devToolsSpecificationOf({
  system,
}: {
  readonly system: DevToolsSystem;
},): Promise<LinuxImageSpec> {
  if (system === 'cachyos') {
    /**
     Level and CachyOS dev-tools spec this host's loader report picks.
     */
    const choice = await cachyosDevToolsImageForHost();
    return choice.spec;
  }
  return devToolsUbuntuSpecification();
}

/**
 Bakes the dev-tools template for the lock this process reads, unless one
 already stands.

 A create starts this in a transient user unit when it found no template; the
 daily update bakes the new digest itself. No older template is removed here:
 only `mvm update` does that, after the new template is whole.

 @param system - system the recipe prepares; defaults to the one the starting
 create named in `MVM_DEV_TOOLS_SYSTEM`, Ubuntu when unset

 @throws Error when the lock cannot be read or the bake fails

 @example
 ```ts
 await bakeDevToolsTemplate();
 await bakeDevToolsTemplate({ system: 'cachyos' });
 ```
 */
export async function bakeDevToolsTemplate({
  nowMs = Date.now(),
  system = devToolsSystemFromEnvironment(),
}: {
  readonly nowMs?: number;
  readonly system?: DevToolsSystem;
} = {},): Promise<void> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: bakeDevToolsTemplate.name,
    l,
  },);
  /**
   Folder holding the lock this bake reads, or the sentinel when none is found.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info('no chromapm.lock.json was found, so no dev-tools template is baked',);
    return;
  }
  /**
   The system's dev-tools specification.
   */
  const spec = await devToolsSpecificationOf({ system, },);
  /**
   Recipe and spec this bake installs.
   */
  const choice = await devToolsImageChoiceOf({
    spec,
    system,
  },);
  if (choice.kind === 'plain') {
    rl.info(choice.note,);
    return;
  }
  /**
   Newest dev-tools template already here.
   */
  const newest = await newestFixedImageTemplate(spec,);
  if ((newest !== NO_FIXED_IMAGE_TEMPLATE)
    && (devToolsDigestOfTemplateName({
      name: basename(newest,),
      spec,
    },) === choice.digest)
    && (!(await localDevToolsTemplateAge({
      nowMs,
      templatePath: newest,
    },)).tooOld)) {
    rl.info(`a dev-tools template of this recipe already stands at ${newest}, so no bake runs for ${basename(newest,)}`,);
    return;
  }
  try {
    /**
     New dev-tools template path.
     */
    const templatePath = await ensureLinuxTemplate(spec,);
    await clearDevToolsTemplateBakeFailure({ system, },);
    rl.info(`baked the dev-tools template ${templatePath} for digest ${choice.recipe
      .digest}`,);
  }
  catch (error: unknown) {
    try {
      await recordDevToolsTemplateBakeFailure({
        digest: choice.digest,
        system,
      },);
    }
    catch (recordError: unknown) {
      rl.debug(`the failed dev-tools template bake could not be recorded: ${String(recordError,)}`,);
    }
    throw error;
  }
}

//endregion Baking
