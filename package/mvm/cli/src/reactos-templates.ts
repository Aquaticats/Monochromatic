/**
 Chooses the ReactOS template a create uses, as the owner decided on 2026-12-18
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`):

 - every create looks for the newest nightly build of `master`, and bakes it when
   its template is not here yet;
 - a build that does not install or does not answer is remembered as failed, and
   the build before it is tried once;
 - when both fail, the newest working template already here is used, in
   `master`'s order, and the create stops only when none is here;
 - when the build lists cannot be read, the newest template here is used, and the
   create says so.

 After a template is published, templates other than the newest two go, but only
 when no disk under the machines folder names one as its backing file and every
 such disk could be read.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { IMAGES_DIR, } from './config.ts';
import { pathExists, } from './path-exists.ts';
import { ReactosBakeError, } from './reactos-bake-failure.ts';
import {
  newestReactosBuilds,
  type ReactosBuild,
  ReactosBuildListUnreadableError,
  type ReactosBuildSources,
} from './reactos-builds.ts';
import {
  failedRecordPath,
  installedReactosTemplates,
  REACTOS_BUILDS_TRIED,
  recordReactosBuildFailure,
} from './reactos-image-files.ts';
import { removeOldReactosFiles, } from './reactos-template-removal.ts';
import type { ReactosImageSpec, } from './registry.ts';
import { bakeReactosTemplate, } from './template-reactos.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);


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
 Stands for a build not known to have failed.
 */
const NEVER_FAILED: unique symbol = Symbol('stands for a build not known to have failed',);

/**
 Why a build failed before, or {@link NEVER_FAILED}.

 @param buildId - the build's own name

 @returns the recorded reason

 @example
 ```ts
 const reason = await failedBefore('0.4.17-dev-1443-ga9f9b6b');
 ```
 */
async function failedBefore(buildId: string,): Promise<string | typeof NEVER_FAILED> {
  /**
   The record's path.
   */
  const path = failedRecordPath(buildId,);
  if (!(await pathExists(path,)))
    return NEVER_FAILED;
  return (await readFile(
    path,
    'utf8',
  )).trim();
}

/**
 A choice, or the failures of every build the create tried.
 */
type FirstBuildOutcome = ReactosTemplateChoice | { readonly failures: readonly string[]; };

/**
 Tries the newest builds in order until one has a template here or bakes one.

 @param bake - what bakes a build's template; a test passes a stand-in

 @param builds - the newest builds of `master`, newest first

 @param spec - the ReactOS image

 @returns the choice, or the failures of every build tried

 @example
 ```ts
 const choice = await firstWorkingBuild({ builds, spec });
 ```
 */
async function firstWorkingBuild({
  bake,
  builds,
  spec,
}: {
  readonly bake: typeof bakeReactosTemplate;
  readonly builds: readonly ReactosBuild[];
  readonly spec: ReactosImageSpec;
},): Promise<FirstBuildOutcome> {
  /**
   What went wrong with each build tried, in order.
   */
  const failures: string[] = [];
  for (const build of builds.slice(
    0,
    REACTOS_BUILDS_TRIED,
  )) {
    /**
     Where this build's template is.
     */
    const templatePath = join(
      IMAGES_DIR,
      `${spec.templateFilePrefix}${build.id}.qcow2`,
    );
    /**
     The sentences a create using this build prints.
     */
    const notes = [
      ...failures,
      `ReactOS build ${build.id}`,
    ];
    // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
    if (await pathExists(templatePath,))
      return {
        notes,
        templatePath,
      };
    /**
     Why this build failed before, when it did.
     */
    // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
    const reason = await failedBefore(build.id,);
    if (reason !== NEVER_FAILED) {
      failures.push(`ReactOS build ${build.id} failed before, so it is not tried again until a newer build appears: ${reason}`,);
      continue;
    }
    try {
      return {
        notes,
        // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
        templatePath: await bake({
          build,
          spec,
        },),
      };
    }
    catch (error) {
      if (!(error instanceof ReactosBakeError))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- the builds are tried one after the other, as the owner decided
      await recordReactosBuildFailure({
        buildId: build.id,
        reason: error.message,
      },);
      failures.push(error.message,);
    }
  }
  return { failures, };
}

/**
 Chooses the template for a ReactOS create, baking one when the newest build has
 none here.

 @param bake - what bakes a build's template; a test passes a stand-in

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
  bake = bakeReactosTemplate,
  sources,
  spec,
}: {
  readonly bake?: typeof bakeReactosTemplate;
  readonly sources?: ReactosBuildSources;
  readonly spec: ReactosImageSpec;
},): Promise<ReactosTemplateChoice> {
  /**
   The newest builds, or the failure to read them.
   */
  const builds = await (async function listed(): Promise<readonly ReactosBuild[] | ReactosBuildListUnreadableError> {
    try {
      return await newestReactosBuilds({
        flavour: spec.buildFlavour,
        ...((sources === undefined) ? {} : { sources, }),
      },);
    }
    catch (error) {
      if (error instanceof ReactosBuildListUnreadableError)
        return error;
      throw error;
    }
  })();
  if (builds instanceof ReactosBuildListUnreadableError)
    return await newestInstalledInstead({
      failure: builds,
      spec,
    },);
  if (builds.length === 0) {
    throw new Error(
      `the ReactOS build site holds no ${spec.buildFlavour} build of the newest commits of master, so there is no build to make a template from`,
    );
  }
  /**
   What trying the newest builds gave.
   */
  const outcome = await firstWorkingBuild({
    bake,
    builds,
    spec,
  },);
  /**
   The choice.
   */
  const choice = ('templatePath' in outcome)
    ? outcome
    : await workingInstalledInstead({
      builds,
      failures: outcome.failures,
      spec,
    },);
  await removeOldReactosFiles({
    builds,
    spec,
  },);
  return choice;
}

/**
 Uses the newest working ReactOS template already here, in `master`'s own order,
 when every newest build tried failed.

 @param builds - the newest builds of `master`, newest first

 @param failures - what went wrong with each build tried

 @param spec - the ReactOS image

 @returns the choice

 @throws Error when no ReactOS template is here

 @example
 ```ts
 const choice = await workingInstalledInstead({ builds, failures, spec });
 ```
 */
async function workingInstalledInstead({
  builds,
  failures,
  spec,
}: {
  readonly builds: readonly ReactosBuild[];
  readonly failures: readonly string[];
  readonly spec: ReactosImageSpec;
},): Promise<ReactosTemplateChoice> {
  /**
   The order of each build in `master`, newest first.
   */
  const rank = new Map(builds.map(function rankOf(
    build,
    index,
  ) {
    return [
      build.id,
      index,
    ] as const;
  },),);
  /**
   The newest working template here, in `master`'s own order.
   */
  const [newest,] = (await installedReactosTemplates(spec,)).toSorted(function newestWorkingBuild(
    a,
    b,
  ) {
    /**
     Each build's place in `master`.
     */
    const rankA = rank.get(a.id,) ?? builds.length;
    /**
     The other build's place in `master`.
     */
    const rankB = rank.get(b.id,) ?? builds.length;
    if (rankA !== rankB)
      return rankA - rankB;
    return b.modifiedMs - a.modifiedMs;
  },);
  if (newest === undefined) {
    throw new Error(
      `no ReactOS guest was made, because the newest builds of master failed: ${failures.join('; ',)}. No ReactOS template is on this machine to use instead`,
    );
  }
  return {
    notes: [
      ...failures,
      `the newest builds of master failed, so the ReactOS build already on this machine is used, ${newest.id}`,
    ],
    templatePath: newest.path,
  };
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
  tagged({
    tag: newestInstalledInstead.name,
    l,
  },)
    .info(`${failure.message}; using the ReactOS build already here, ${newest.id}`,);
  return {
    notes: [`${failure.message}; using the ReactOS build already on this machine, ${newest.id}`,],
    templatePath: newest.path,
  };
}

//endregion Choice
