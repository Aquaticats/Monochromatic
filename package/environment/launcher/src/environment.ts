/**
 Computes the repository environment from its declarations and the caller's
 inherited environment.

 @module
 */

import {
  findRepositoryRoot,
  readPackageBinDirs,
  readRepositoryDeclaration,
  readToolEnvironment,
} from './declaration.ts';
import {
  buildPathEntries,
  copyDefinedEnvironment,
  resolvePathEntries,
  resolveRepositoryVariables,
} from './environment-helpers.ts';

//region Constants

/**
 Name of the executable search path variable.
 */
const PATH_VARIABLE = 'PATH';

/**
 Separator between executable search path entries.
 */
const PATH_SEPARATOR = ':';

//endregion Constants

//region Types

/**
 Computed environment of one checkout.

 @example
 ```ts
 const computed = await computeEnvironment({ cwd: process.cwd(), env: process.env });
 console.log(computed.environment.PATH);
 ```
 */
export type ComputedEnvironment = {
  /**
   Absolute checkout root the declarations came from.
   */
  readonly root: string;

  /**
   Final executable search path string.
   */
  readonly path: string;

  /**
   Final executable search path entries in order.
   */
  readonly pathEntries: readonly string[];

  /**
   Declared variables placed in the child environment, without `PATH`.
   */
  readonly variables: Readonly<Record<string, string>>;

  /**
   Complete environment handed to a child program.
   */
  readonly environment: Readonly<Record<string, string>>;
};

//endregion Types

//region Computation

/**
 Computes the checkout environment for a child program or shell output.

 @param cwd - working directory from which to find the checkout root

 @param env - inherited environment of the caller

 @param root - explicit checkout root when the caller already knows it

 @returns computed environment, root and declared variables

 @throws EnvironmentDeclarationError when the root or a declaration cannot be read safely

 @example
 ```ts
 const computed = await computeEnvironment({ cwd: process.cwd(), env: process.env });
 ```
 */
export async function computeEnvironment(
  {
    cwd,
    env,
    root: givenRoot,
  }: {
    readonly cwd: string;
    readonly env: Readonly<NodeJS.ProcessEnv>;
    readonly root?: string;
  },
): Promise<ComputedEnvironment> {
  /**
   Absolute checkout root holding the declarations.
   */
  const root = givenRoot ?? await findRepositoryRoot({ cwd, },);
  /**
   Committed repository declaration.
   */
  const declaration = await readRepositoryDeclaration({ root, },);
  await readRepositoryDeclaration({ root, },);
  /**
   Tool variables written by `chromapm install`.
   */
  const toolVariables = await readToolEnvironment({ root, },);
  /**
   Checkout-relative package bin directories written by `file-enforcer`.
   */
  const packageBinDirs = await readPackageBinDirs({ root, },);
  /**
   Repository declaration variables with placeholders resolved.
   */
  const repositoryVariables = await resolveRepositoryVariables({
    variables: declaration.variables,
    root,
    env,
  },);
  /**
   Declared variables with tool variables taking precedence.
   */
  const variables = {
    ...repositoryVariables,
    ...toolVariables,
  };
  /**
   Absolute prefix directories in `PATH` order.
   */
  const prefixes = [
    ...resolvePathEntries({
      root,
      entries: declaration.pathEntries,
    },),
    ...resolvePathEntries({
      root,
      entries: packageBinDirs,
    },),
  ];
  /**
   Final ordered `PATH` entries.
   */
  const pathEntries = buildPathEntries({
    prefixes,
    ...((env.PATH === undefined) ? {} : { inheritedPath: env.PATH, }),
  },);
  /**
   Final `PATH` string.
   */
  const path = pathEntries.join(PATH_SEPARATOR,);
  /**
   Complete child environment map.
   */
  const environment = copyDefinedEnvironment({ env, },);
  for (const [name, value] of Object.entries(variables,))
    environment[name] = value;
  environment[PATH_VARIABLE] = path;
  return {
    root,
    path,
    pathEntries,
    variables,
    environment,
  };
}

//endregion Computation
