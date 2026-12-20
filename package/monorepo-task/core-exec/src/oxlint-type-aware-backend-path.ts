/**
 Pin Oxlint's type-aware backend to `tsrs-lint`.

 Oxlint 1.92.0 and later chooses `tsrs-lint` over `tsgolint` when a `tsrs` package sits beside it.
 The wrapper still names the repository's `tsrs-lint` executable explicitly so the chosen backend does
 not depend on lookup order.
 A caller that already set `OXLINT_TSGOLINT_PATH` keeps their choice.

 @module
 */

import {
  join,
  resolve,
} from 'node:path';

import { pathExists, } from './chromapm-lock-fetch.ts';

//region Constants

/**
 Environment variable that tells Oxlint which type-aware linter executable to spawn.

 Oxlint names the variable `OXLINT_TSGOLINT_PATH`; the value now points at `tsrs-lint`.
 */
export const TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE = 'OXLINT_TSGOLINT_PATH';

/**
 Name of the executable the repository installs for Oxlint's type-aware lint backend.
 */
const TSRS_LINT_EXECUTABLE = 'tsrs-lint';

/**
 Marker file that identifies the repository root above a source or built module.
 */
const REPOSITORY_MARKER = 'pnpm-workspace.yaml';

/**
 How many parent folders the root search checks before giving up.
 */
const MAXIMUM_PARENT_STEPS = 8;

/**
 Sentinel returned when no ancestor holds the repository marker.
 */
const NO_REPOSITORY_ROOT: unique symbol = Symbol('repository root marker missing above this module');

//endregion Constants

//region Path discovery

/**
 Finds the repository root that holds a module, walking up from its folder.

 @param start - absolute folder of the source or built module

 @returns repository root, or its sentinel when no ancestor holds the workspace marker

 @example
 ```ts
 const root = await repositoryRootFrom(import.meta.dirname);
 ```
 */
async function repositoryRootFrom(start: string,): Promise<string | typeof NO_REPOSITORY_ROOT> {
  /**
   Candidate ancestor folders from the start folder upward.
   */
  const ancestors = Array.from(
    { length: MAXIMUM_PARENT_STEPS, },
    function ancestorAt(
      _,
      step,
    ) {
      return resolve(
        start,
        ...Array.from(
          { length: step, },
          function parentDirectory() {
            return '..';
          },
        ),
      );
    },
  );
  /**
   Whether each candidate ancestor holds the repository marker.
   */
  const markers = await Promise.all(ancestors.map(
    function markerIn(ancestor) {
      return pathExists(join(
        ancestor,
        REPOSITORY_MARKER,
      ),);
    },
  ));
  /**
   Index of the nearest ancestor with the marker, or -1 when none has it.
   */
  const markerIndex = markers.indexOf(true,);
  if (markerIndex === (-1))
    return NO_REPOSITORY_ROOT;
  return ancestors[markerIndex] ?? NO_REPOSITORY_ROOT;
}

//endregion Path discovery

//region Environment pinning

/**
 Copies the caller environment and pins Oxlint's type-aware backend to the repository's `tsrs-lint`.

 A value the caller supplied stays untouched, so a deliberate backend switch remains possible.
 Where no repository root stands above this module, the environment passes through unchanged.

 @param environment - environment inherited from the wrapper's caller

 @returns environment for the Oxlint child process
 
 @throws when probing the repository marker fails for a reason other than absence
 
 @example
 ```ts
 spawn('oxlint', args, { env: await pinTypeAwareBackend(process.env) });
 ```
 */
export async function pinTypeAwareBackend(environment: Readonly<NodeJS.ProcessEnv>,): Promise<NodeJS.ProcessEnv> {
  if (environment[TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE] !== undefined)
    return { ...environment, };
  /**
   Repository root found above the running module, when one exists.
   */
  const repositoryRoot = await repositoryRootFrom(import.meta.dirname,);
  if (repositoryRoot === NO_REPOSITORY_ROOT)
    return { ...environment, };
  return {
    ...environment,
    [TYPE_AWARE_BACKEND_ENVIRONMENT_VARIABLE]: resolve(
      repositoryRoot,
      'node_modules',
      '.bin',
      TSRS_LINT_EXECUTABLE,
    ),
  };
}

//endregion Environment pinning
