/**
 Chooses the ReactOS template a create uses, as the owner decided on 2026-12-18
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`):

 - every create looks for the newest nightly build of `master`, and bakes it when
   its template is not here yet;
 - a build that does not install or does not answer is remembered as failed, and
   the build before it is tried once;
 - when both fail, the create stops, naming both, even when an older template is
   here, which is kept;
 - when the build lists cannot be read, the newest template here is used, and the
   create says so.

 After a template is published, templates other than the newest two go, but only
 when no disk under the machines folder names one as its backing file and every
 such disk could be read.

 @module
 */

import {
  readdir,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  IMAGES_DIR,
  VMS_DIR,
} from './config.ts';
import { pathExists, } from './path-exists.ts';
import {
  NO_BACKING_FILE,
  qcow2BackingFileName,
} from './qcow2-backing-file.ts';
import {
  newestReactosBuilds,
  type ReactosBuild,
  ReactosBuildListUnreadableError,
  type ReactosBuildSources,
} from './reactos-builds.ts';
import type { ReactosImageSpec, } from './registry.ts';
import {
  bakeReactosTemplate,
  ReactosBakeError,
} from './template-reactos.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 How many of the newest builds a create tries: the newest, then the one before it.
 */
const BUILDS_TRIED = 2;

/**
 How many installed templates are always kept.
 */
const TEMPLATES_KEPT = 2;

/**
 Start of the name of a failed build's record in the images folder.
 */
const FAILED_RECORD_PREFIX = 'reactos-build-failed-';

/**
 Endings of a failed build's record and of the picture of its screen
 (`reactosFailurePictureName` in `template-reactos.ts`).
 */
const FAILED_RECORD_EXTENSIONS: readonly string[] = [
  '.txt',
  '.png',
];

//region Choice

/**
 The template a create uses, and what the create should say about it.

 @example
 ```ts
 const choice: ReactosTemplateChoice = { notes: ['ReactOS build 0.4.17-dev-1443-ga9f9b6b'], templatePath: '/x.qcow2' };
 ```
 */
export type ReactosTemplateChoice = {
  /**
   Sentences the create prints and an MCP caller is given: the build used, and
   any build that failed or list that could not be read.
   */
  readonly notes: readonly string[];
  /**
   The template's path.
   */
  readonly templatePath: string;
};

/**
 One template in the images folder.
 */
type InstalledTemplate = {
  readonly id: string;
  readonly modifiedMs: number;
  readonly path: string;
};

/**
 The ReactOS templates in the images folder, newest first by when they were
 written.

 @param spec - the ReactOS image

 @returns the templates

 @example
 ```ts
 const installed = await installedReactosTemplates(IMAGES.reactos);
 ```
 */
export async function installedReactosTemplates(spec: ReactosImageSpec,): Promise<readonly InstalledTemplate[]> {
  /**
   Every name in the images folder, or none when it does not exist yet.
   */
  const names = await (async function listed(): Promise<readonly string[]> {
    try {
      return await readdir(IMAGES_DIR,);
    }
    catch (error) {
      if (hasErrorCode({ code: 'ENOENT', error, },)) {
        tagged({ tag: installedReactosTemplates.name, l, },)
          .debug(`no images folder yet: ${String(error,)}`,);
        return [];
      }
      throw error;
    }
  })();
  /**
   The templates, with when each was written.
   */
  const templates = await Promise.all(
    names
      .filter(function isTemplate(name,) {
        return name.startsWith(spec.templateFilePrefix,) && name.endsWith('.qcow2',);
      },)
      .map(async function withTime(name,): Promise<InstalledTemplate> {
        /**
         The template's path.
         */
        const path = join(IMAGES_DIR, name,);
        return {
          id: name.slice(spec.templateFilePrefix.length, -'.qcow2'.length,),
          modifiedMs: (await stat(path,)).mtimeMs,
          path,
        };
      },),
  );
  return templates.toSorted(function newestFirst(a, b,) {
    return b.modifiedMs - a.modifiedMs;
  },);
}

/**
 Path of a failed build's record.

 @param buildId - the build's own name

 @returns the record's path

 @example
 ```ts
 failedRecordPath('0.4.17-dev-1443-ga9f9b6b');
 ```
 */
function failedRecordPath(buildId: string,): string {
  return join(IMAGES_DIR, `${FAILED_RECORD_PREFIX}${buildId}.txt`,);
}

/**
 Why a build failed before, or `undefined` when it is not known to have failed.

 @param buildId - the build's own name

 @returns the recorded reason

 @example
 ```ts
 const reason = await failedBefore('0.4.17-dev-1443-ga9f9b6b');
 ```
 */
async function failedBefore(buildId: string,): Promise<string | undefined> {
  /**
   The record's path.
   */
  const path = failedRecordPath(buildId,);
  if (!(await pathExists(path,)))
    return undefined;
  return (await readFile(path, 'utf8',)).trim();
}

/**
 Tries the newest builds in order until one has a template here or bakes one.

 @param builds - the newest builds of `master`, newest first

 @param spec - the ReactOS image

 @returns the choice

 @throws Error when every build tried failed

 @example
 ```ts
 const choice = await firstWorkingBuild({ builds, spec });
 ```
 */
async function firstWorkingBuild({
  builds,
  spec,
}: {
  readonly builds: readonly ReactosBuild[];
  readonly spec: ReactosImageSpec;
},): Promise<ReactosTemplateChoice> {
  /**
   What went wrong with each build tried, in order.
   */
  const failures: string[] = [];
  for (const build of builds.slice(0, BUILDS_TRIED,)) {
    /**
     Where this build's template is.
     */
    const templatePath = join(IMAGES_DIR, `${spec.templateFilePrefix}${build.id}.qcow2`,);
    /**
     The sentences a create using this build prints.
     */
    const notes = [...failures, `ReactOS build ${build.id}`,];
    // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
    if (await pathExists(templatePath,))
      return { notes, templatePath, };
    // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
    const reason = await failedBefore(build.id,);
    if (reason !== undefined) {
      failures.push(`ReactOS build ${build.id} failed before, so it is not tried again until a newer build appears: ${reason}`,);
      continue;
    }
    try {
      return {
        notes,
        // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
        templatePath: await bakeReactosTemplate({ build, spec, },),
      };
    }
    catch (error) {
      if (!(error instanceof ReactosBakeError))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
      await writeFile(failedRecordPath(build.id,), `${error.message}\n`,);
      failures.push(error.message,);
    }
  }
  throw new Error(
    `no ReactOS guest was made, because the newest builds of master failed: ${failures.join('; ',)}. A ReactOS template already here is kept; \`mvm --backend libvirt create --image reactos\` tries again once a newer build appears`,
  );
}

/**
 Chooses the template for a ReactOS create, baking one when the newest build has
 none here.

 @param sources - where the build lists come from; a test passes a stand-in

 @param spec - the ReactOS image

 @returns the template, and what the create should say about it

 @throws Error when every build tried failed, or the lists cannot be read and no template is here

 @example
 ```ts
 const { notes, templatePath } = await reactosTemplateForCreate({ spec: IMAGES.reactos });
 ```
 */
export async function reactosTemplateForCreate({
  sources,
  spec,
}: {
  readonly sources?: ReactosBuildSources;
  readonly spec: ReactosImageSpec;
},): Promise<ReactosTemplateChoice> {
  /**
   The newest builds, or the failure to read them.
   */
  const builds = await (async function listed(): Promise<readonly ReactosBuild[] | ReactosBuildListUnreadableError> {
    try {
      return await newestReactosBuilds({ flavour: spec.buildFlavour, ...((sources === undefined) ? {} : { sources, }), },);
    }
    catch (error) {
      if (error instanceof ReactosBuildListUnreadableError)
        return error;
      throw error;
    }
  })();
  if (builds instanceof ReactosBuildListUnreadableError)
    return await newestInstalledInstead({ failure: builds, spec, },);
  if (builds.length === 0) {
    throw new Error(
      `the ReactOS build site holds no ${spec.buildFlavour} build of the newest commits of master, so there is no build to make a template from`,
    );
  }
  /**
   The choice.
   */
  const choice = await firstWorkingBuild({ builds, spec, },);
  await removeOldReactosFiles({ builds, spec, },);
  return choice;
}

/**
 The newest template here, used when the build lists cannot be read.

 @param failure - why the lists could not be read

 @param spec - the ReactOS image

 @returns the choice, saying the lists could not be read

 @throws Error when no template is here

 @example
 ```ts
 const choice = await newestInstalledInstead({ failure, spec });
 ```
 */
async function newestInstalledInstead({
  failure,
  spec,
}: {
  readonly failure: ReactosBuildListUnreadableError;
  readonly spec: ReactosImageSpec;
},): Promise<ReactosTemplateChoice> {
  /**
   The newest template here.
   */
  const [newest,] = await installedReactosTemplates(spec,);
  if (newest === undefined) {
    throw new Error(
      `${failure.message}, and no ReactOS template is on this machine to use instead; try again when the ReactOS build site and GitHub answer`,
      { cause: failure, },
    );
  }
  tagged({ tag: newestInstalledInstead.name, l, },)
    .info(`${failure.message}; using the ReactOS build already here, ${newest.id}`,);
  return {
    notes: [`${failure.message}; using the ReactOS build already on this machine, ${newest.id}`,],
    templatePath: newest.path,
  };
}

//endregion Choice

//region Removal

/**
 Every qcow2 disk under the machines folder: each machine's own, and a bake's.

 @returns the disks' paths

 @example
 ```ts
 const disks = await disksUnderMachines();
 ```
 */
async function disksUnderMachines(): Promise<readonly string[]> {
  /**
   The machines folder's entries, or none when it does not exist yet.
   */
  const folders = await (async function listed(): Promise<readonly string[]> {
    try {
      return await readdir(VMS_DIR,);
    }
    catch (error) {
      if (hasErrorCode({ code: 'ENOENT', error, },)) {
        tagged({ tag: disksUnderMachines.name, l, },)
          .debug(`no machines folder yet: ${String(error,)}`,);
        return [];
      }
      throw error;
    }
  })();
  /**
   Each folder's disks.
   */
  const perFolder = await Promise.all(folders.map(async function disksIn(folder,): Promise<readonly string[]> {
    /**
     The folder's path.
     */
    const path = join(VMS_DIR, folder,);
    if (!(await stat(path,)).isDirectory())
      return [];
    return (await readdir(path,))
      .filter(function isDisk(name,) {
        return name.endsWith('.qcow2',);
      },)
      .map(function inFolder(name,) {
        return join(path, name,);
      },);
  },),);
  return perFolder.flat();
}

/**
 The files whose identity, device and inode, some disk under the machines folder
 names as its backing file; a disk that cannot be read makes the answer unknown.

 @returns the identities as `device:inode`, or `unknown`

 @example
 ```ts
 const named = await backingFilesInUse();
 ```
 */
async function backingFilesInUse(): Promise<ReadonlySet<string> | 'unknown'> {
  /**
   Logger scoped to this check.
   */
  const rl = tagged({ tag: backingFilesInUse.name, l, },);
  /**
   Identities named so far.
   */
  const named = new Set<string>();
  for (const disk of await disksUnderMachines()) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one header read per disk; a disk that cannot be read ends the check
      const backing = await qcow2BackingFileName(disk,);
      if (backing === NO_BACKING_FILE)
        continue;
      /**
       The backing file, relative to the disk's folder when its name is relative.
       */
      // oxlint-disable-next-line no-await-in-loop -- one stat per disk
      const target = await stat(resolve(dirname(disk,), backing,),);
      named.add(`${String(target.dev,)}:${String(target.ino,)}`,);
    }
    catch (error) {
      rl.info(`${disk} could not be read, so no ReactOS template is removed now: ${String(error,)}`,);
      return 'unknown';
    }
  }
  return named;
}

/**
 Removes ReactOS templates other than the newest two that no disk names, and the
 records and pictures of failed builds that are no longer among the newest.

 A removal that fails is logged: the template a create needed is already chosen.

 @param builds - the newest builds of `master`, newest first

 @param spec - the ReactOS image

 @example
 ```ts
 await removeOldReactosFiles({ builds, spec });
 ```
 */
async function removeOldReactosFiles({
  builds,
  spec,
}: {
  readonly builds: readonly ReactosBuild[];
  readonly spec: ReactosImageSpec;
},): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({ tag: removeOldReactosFiles.name, l, },);
  try {
    /**
     The order of each build in `master`, newest first.
     */
    const rank = new Map(builds.map(function rankOf(build, index,) {
      return [build.id, index,] as const;
    },),);
    /**
     Templates here, newest build first; a build no longer listed counts as older
     than every listed one.
     */
    const templates = (await installedReactosTemplates(spec,)).toSorted(function byBuild(a, b,) {
      return (rank.get(a.id,) ?? builds.length) - (rank.get(b.id,) ?? builds.length);
    },);
    /**
     Templates beyond the newest two.
     */
    const older = templates.slice(TEMPLATES_KEPT,);
    if (older.length > 0) {
      /**
       Files some disk names as its backing file.
       */
      const named = await backingFilesInUse();
      if (named !== 'unknown') {
        await Promise.all(older.map(async function removeUnlessNamed(template,) {
          /**
           The template's identity.
           */
          const identity = await stat(template.path,);
          if (named.has(`${String(identity.dev,)}:${String(identity.ino,)}`,))
            return;
          await rm(template.path, { force: true, },);
          rl.info(`removed the ReactOS template ${template.path}: no machine's disk names it, and two newer templates are kept`,);
        },),);
      }
    }
    /**
     Builds whose failure records are still read.
     */
    const current = new Set(builds.slice(0, BUILDS_TRIED,).map(function idOf(build,) {
      return build.id;
    },),);
    await Promise.all(
      (await readdir(IMAGES_DIR,))
        .filter(function isStaleRecord(name,) {
          /**
           The build a record or picture is about, or `undefined` for any other file.
           */
          const id = FAILED_RECORD_EXTENSIONS
            .filter(function endsName(extension,) {
              return name.startsWith(FAILED_RECORD_PREFIX,) && name.endsWith(extension,);
            },)
            .map(function idOf(extension,) {
              return name.slice(FAILED_RECORD_PREFIX.length, -extension.length,);
            },)[0];
          return (id !== undefined) && (!current.has(id,));
        },)
        .map(async function removeRecord(name,) {
          await rm(join(IMAGES_DIR, name,), { force: true, },);
        },),
    );
  }
  catch (error) {
    rl.info(`old ReactOS files could not all be removed; they are tried again after the next new build: ${String(error,)}`,);
  }
}

//endregion Removal
